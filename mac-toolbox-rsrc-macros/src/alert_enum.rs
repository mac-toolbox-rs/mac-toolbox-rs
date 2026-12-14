//! Implementation of the unified `#[alert]` attribute macro.
//!
//! This module parses an alert enum with embedded item definitions and generates:
//! 1. DITL (dialog item list) binary resource
//! 2. ALRT (alert) binary resource
//! 3. The enum itself with derives
//! 4. `AlertItems` impl for item number ↔ variant mapping

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, ItemEnum, LitInt, Token};

use crate::dialog_full_enum::{
    ditl_items, parse_bounds, parse_button_attr, parse_items_array, DialogItemDef, ParsedButton,
};
use crate::encode;
use crate::registry::{self, ResMeta};

/// Alert style/icon type.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum AlertStyle {
    /// Stop alert (hand icon) - serious errors
    Stop,
    /// Note alert (speaking face) - informational
    #[default]
    Note,
    /// Caution alert (triangle) - warnings
    Caution,
    /// Plain alert (no icon)
    Plain,
}

/// Arguments to the `#[alert]` attribute.
///
/// Example: `#[alert(id = 128, bounds = [100, 150, 200, 400], style = Note, position = AlertPositionMainScreen)]`
pub struct AlertAttr {
    pub id: i16,
    pub bounds: [i16; 4],
    pub style: AlertStyle,
    /// Positioning for System 7+ auto-centering
    pub position: u16,
    pub meta: ResMeta,
    /// Non-clickable items defined in the attribute
    pub items: Vec<DialogItemDef>,
}

impl Parse for AlertAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;
        let mut bounds = None;
        let mut style = AlertStyle::Note;
        let mut position = encode::position::ALERT_POSITION_MAIN_SCREEN;
        let mut meta = ResMeta::default();
        let mut items = Vec::new();

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            match ident.to_string().as_str() {
                "id" => {
                    let lit: LitInt = input.parse()?;
                    id = Some(lit.base10_parse()?);
                }
                "bounds" => {
                    bounds = Some(parse_bounds(input)?);
                }
                "style" => {
                    let style_ident: Ident = input.parse()?;
                    style = match style_ident.to_string().as_str() {
                        "Stop" => AlertStyle::Stop,
                        "Note" => AlertStyle::Note,
                        "Caution" => AlertStyle::Caution,
                        "Plain" => AlertStyle::Plain,
                        other => {
                            return Err(syn::Error::new_spanned(
                                style_ident,
                                format!(
                                    "Unknown alert style: {}. Expected Stop, Note, Caution, or Plain",
                                    other
                                ),
                            ));
                        }
                    };
                }
                "position" => {
                    let pos_ident: Ident = input.parse()?;
                    position = encode::position::by_name(&pos_ident.to_string()).ok_or_else(|| {
                        syn::Error::new_spanned(
                            &pos_ident,
                            format!(
                                "Unknown position: {}. Expected NoAutoCenter, CenterMainScreen, AlertPositionMainScreen, \
                                 StaggerMainScreen, or the same with ParentWindow or ParentWindowScreen",
                                pos_ident
                            ),
                        )
                    })?;
                }
                "items" => {
                    items = parse_items_array(input)?;
                }
                other => {
                    if !meta.parse_value(&ident, input)? {
                        return Err(syn::Error::new_spanned(
                            ident,
                            format!(
                                "Unknown attribute: {}. This macro also takes {}",
                                other,
                                ResMeta::KEYS
                            ),
                        ));
                    }
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(AlertAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
            bounds: bounds.ok_or_else(|| input.error("Missing 'bounds' attribute"))?,
            style,
            position,
            meta,
            items,
        })
    }
}


/// Process the `#[alert]` attribute macro.
pub fn process_alert_enum(attr: AlertAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;
    let alert_id = attr.id;

    // Parse button variants from the enum
    let mut buttons = Vec::new();

    for variant in &item.variants {
        let variant_ident = &variant.ident;

        for attr in &variant.attrs {
            if attr.path().is_ident("button") {
                let (bounds, text) = parse_button_attr(attr)?;
                buttons.push(ParsedButton {
                    variant_ident: variant_ident.clone(),
                    bounds,
                    text,
                });
            }
        }
    }

    // The DITL and ALRT resources. The name is the alert's.
    let item_meta = ResMeta { name: None, attrs: attr.meta.attrs };
    ditl_items(&buttons, &attr.items)
        .and_then(|items| encode::ditl(&items))
        .and_then(|data| registry::define("DITL", alert_id, &item_meta, &data, Vec::new()))
        .map_err(|e| syn::Error::new_spanned(enum_name, e))?;
    // A stop alert beeps every time it is shown; the others are silent.
    // Return chooses item 1, the first button.
    let stage = match attr.style {
        AlertStyle::Stop => encode::AlertStage::BEEP,
        AlertStyle::Note | AlertStyle::Caution | AlertStyle::Plain => encode::AlertStage::SILENT,
    };
    let data = encode::alrt(attr.bounds, alert_id, [stage; 4], attr.position);
    registry::define("ALRT", alert_id, &attr.meta, &data, Vec::new())
        .map_err(|e| syn::Error::new_spanned(enum_name, e))?;

    // Generate from_item match arms (buttons are items 1, 2, 3, ...)
    let from_arms: Vec<_> = buttons
        .iter()
        .enumerate()
        .map(|(i, button)| {
            let item_num = (i + 1) as i16;
            let ident = &button.variant_ident;
            quote! {
                #item_num => ::core::option::Option::Some(Self::#ident),
            }
        })
        .collect();

    // Strip #[button(...)] from variant attributes for the output enum
    let variants: Vec<_> = item
        .variants
        .iter()
        .map(|v| {
            let mut v = v.clone();
            v.attrs.retain(|a| !a.path().is_ident("button"));
            v
        })
        .collect();

    // Check if enum already has derive attributes
    let has_derive = attrs.iter().any(|a| a.path().is_ident("derive"));

    let derive_attr = if has_derive {
        quote! {}
    } else {
        quote! { #[derive(Debug, Clone, Copy, PartialEq, Eq)] }
    };

    // Check if enum already has repr attribute
    let has_repr = attrs.iter().any(|a| a.path().is_ident("repr"));
    let repr_attr = if has_repr {
        quote! {}
    } else {
        // Use i16 to match Classic Mac OS resource ID types and save memory
        quote! { #[repr(i16)] }
    };

    Ok(quote! {
        #derive_attr
        #repr_attr
        #(#attrs)*
        #vis enum #enum_name {
            #(#variants),*
        }

        impl #enum_name {
            /// The alert resource ID.
            pub const ALERT_ID: i16 = #alert_id;
        }

        impl ::mac_toolbox_core::dialogs::AlertItems for #enum_name {
            const ALERT_ID: i16 = #alert_id;

            fn from_item(item: i16) -> ::core::option::Option<Self> {
                match item {
                    #(#from_arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    })
}
