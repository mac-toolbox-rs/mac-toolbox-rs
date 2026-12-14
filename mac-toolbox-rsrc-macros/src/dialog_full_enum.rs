//! Implementation of the unified `#[dialog]` attribute macro.
//!
//! This module parses a dialog enum with embedded item definitions and generates:
//! 1. DITL (dialog item list) binary resource
//! 2. DLOG (dialog) binary resource
//! 3. The enum itself with derives
//! 4. `DialogItems` impl for item number ↔ variant mapping

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, ItemEnum, LitInt, LitStr, Meta, Token};

use crate::encode;
use crate::registry::{self, ResMeta};

/// Arguments to the `#[dialog]` attribute.
///
/// Example: `#[dialog(id = 256, bounds = [100, 180, 241, 460], title = "About", position = CenterMainScreen)]`
pub struct DialogFullAttr {
    pub id: i16,
    pub bounds: [i16; 4],
    pub title: String,
    pub proc_id: i16,
    pub visible: bool,
    pub go_away: bool,
    /// Positioning for System 7+ auto-centering
    pub position: u16,
    pub meta: ResMeta,
    /// Non-clickable items defined in the attribute
    pub items: Vec<DialogItemDef>,
}

/// A dialog item definition from the attribute.
#[derive(Clone)]
pub struct DialogItemDef {
    pub item_type: DialogItemType,
    pub bounds: [i16; 4],
    pub text: String,
    /// The resource an icon, picture or control item shows.
    pub id: Option<i16>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum DialogItemType {
    StaticText,
    UserItem,
    EditText,
    Icon,
    Picture,
    Control,
}

impl Parse for DialogFullAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;
        let mut bounds = None;
        let mut title = None;
        let mut proc_id = 1i16; // Default: dBoxProc
        let mut visible = true;
        let mut go_away = false;
        let mut position = encode::position::CENTER_MAIN_SCREEN;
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
                "title" => {
                    let lit: LitStr = input.parse()?;
                    title = Some(lit.value());
                }
                "proc_id" => {
                    let lit: LitInt = input.parse()?;
                    proc_id = lit.base10_parse()?;
                }
                "visible" => {
                    let lit: syn::LitBool = input.parse()?;
                    visible = lit.value();
                }
                "go_away" => {
                    let lit: syn::LitBool = input.parse()?;
                    go_away = lit.value();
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

        Ok(DialogFullAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
            bounds: bounds.ok_or_else(|| input.error("Missing 'bounds' attribute"))?,
            title: title.unwrap_or_default(),
            proc_id,
            visible,
            go_away,
            position,
            meta,
            items,
        })
    }
}

/// Parse the items array in the attribute.
pub(crate) fn parse_items_array(input: ParseStream) -> syn::Result<Vec<DialogItemDef>> {
    let content;
    syn::bracketed!(content in input);

    let mut items = Vec::new();

    while !content.is_empty() {
        let item = parse_item_def(&content)?;
        items.push(item);

        if content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
        }
    }

    Ok(items)
}

/// A parsed button variant from the enum.
pub(crate) struct ParsedButton {
    pub variant_ident: Ident,
    pub bounds: [i16; 4],
    pub text: String,
}

/// Parse the `#[button(bounds = [...], text = "...")]` attribute.
pub(crate) fn parse_button_attr(attr: &Attribute) -> syn::Result<([i16; 4], String)> {
    let mut bounds = None;
    let mut text = String::new();

    if let Meta::List(list) = &attr.meta {
        let tokens = list.tokens.clone();
        let parser = |input: ParseStream| {
            while !input.is_empty() {
                if input.peek(Ident) {
                    let ident: Ident = input.parse()?;
                    input.parse::<Token![=]>()?;

                    match ident.to_string().as_str() {
                        "bounds" => {
                            bounds = Some(parse_bounds(input)?);
                        }
                        "text" => {
                            let lit: LitStr = input.parse()?;
                            text = lit.value();
                        }
                        other => {
                            return Err(syn::Error::new_spanned(
                                ident,
                                format!("Unknown attribute: {}", other),
                            ));
                        }
                    }
                }

                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
            }
            Ok(())
        };

        syn::parse::Parser::parse2(parser, tokens)?;
    }

    let bounds = bounds.ok_or_else(|| syn::Error::new_spanned(attr, "Missing 'bounds' attribute"))?;
    Ok((bounds, text))
}

/// Process the `#[dialog]` attribute macro.
pub fn process_dialog_full_enum(attr: DialogFullAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;
    let dialog_id = attr.id;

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

    // The DITL and DLOG resources. The name is the dialog's.
    let item_meta = ResMeta { name: None, attrs: attr.meta.attrs };
    ditl_items(&buttons, &attr.items)
        .and_then(|items| encode::ditl(&items))
        .and_then(|data| registry::define("DITL", dialog_id, &item_meta, &data, Vec::new()))
        .map_err(|e| syn::Error::new_spanned(enum_name, e))?;
    let dialog = encode::Dialog {
        bounds: attr.bounds,
        proc_id: attr.proc_id,
        visible: attr.visible,
        go_away: attr.go_away,
        ref_con: 0,
        ditl_id: dialog_id,
        title: attr.title.clone(),
        position: attr.position,
    };
    encode::dlog(&dialog)
        .and_then(|data| registry::define("DLOG", dialog_id, &attr.meta, &data, Vec::new()))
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
            /// The dialog resource ID.
            pub const DIALOG_ID: i16 = #dialog_id;
        }

        impl ::mac_toolbox_core::dialogs::DialogItems for #enum_name {
            const DIALOG_ID: i16 = #dialog_id;

            fn from_item(item: i16) -> ::core::option::Option<Self> {
                match item {
                    #(#from_arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    })
}

/// One number of a rectangle, which may be negative.
fn parse_i16(input: ParseStream) -> syn::Result<i16> {
    let negative = input.parse::<Option<Token![-]>>()?.is_some();
    let lit: LitInt = input.parse()?;
    let value: i32 = lit.base10_parse()?;
    i16::try_from(if negative { -value } else { value })
        .map_err(|_| syn::Error::new_spanned(lit, "does not fit in 16 bits"))
}

/// Parse bounds array: [top, left, bottom, right]
pub(crate) fn parse_bounds(input: ParseStream) -> syn::Result<[i16; 4]> {
    let content;
    syn::bracketed!(content in input);
    let mut values = [0i16; 4];
    for (n, value) in values.iter_mut().enumerate() {
        if n > 0 {
            content.parse::<Token![,]>()?;
        }
        *value = parse_i16(&content)?;
    }
    content.parse::<Option<Token![,]>>()?;
    if !content.is_empty() {
        return Err(content.error("bounds are 4 numbers: [top, left, bottom, right]"));
    }
    Ok(values)
}

/// Parse a single item definition: `static_text(bounds = [...], "text")`,
/// `edit_text(bounds = [...], "initial text")`, `user_item(bounds = [...])`,
/// or `icon`, `picture` or `control` with `(bounds = [...], id = 128)`.
pub(crate) fn parse_item_def(input: ParseStream) -> syn::Result<DialogItemDef> {
    let item_type_ident: Ident = input.parse()?;

    let item_type = match item_type_ident.to_string().as_str() {
        "static_text" => DialogItemType::StaticText,
        "user_item" => DialogItemType::UserItem,
        "edit_text" => DialogItemType::EditText,
        "icon" => DialogItemType::Icon,
        "picture" => DialogItemType::Picture,
        "control" => DialogItemType::Control,
        other => {
            return Err(syn::Error::new_spanned(
                item_type_ident,
                format!(
                    "Unknown item type: {}. Expected static_text, user_item, edit_text, icon, picture, or control",
                    other
                ),
            ));
        }
    };

    let content;
    syn::parenthesized!(content in input);

    let mut bounds = None;
    let mut text = String::new();
    let mut id = None;

    while !content.is_empty() {
        if content.peek(Ident) {
            let ident: Ident = content.parse()?;
            content.parse::<Token![=]>()?;
            if ident == "bounds" {
                bounds = Some(parse_bounds(&content)?);
            } else if ident == "id" {
                id = Some(parse_i16(&content)?);
            } else {
                return Err(syn::Error::new_spanned(ident, "Expected 'bounds' or 'id'"));
            }
        } else if content.peek(LitStr) {
            let lit: LitStr = content.parse()?;
            text = lit.value();
        } else {
            return Err(content.error("Expected 'bounds = [...]', 'id = ...' or a string"));
        }

        if content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
        }
    }

    let needs_id = matches!(
        item_type,
        DialogItemType::Icon | DialogItemType::Picture | DialogItemType::Control
    );
    if needs_id && id.is_none() {
        return Err(syn::Error::new_spanned(
            item_type_ident,
            "this item shows a resource: give its ID, as in (bounds = [...], id = 128)",
        ));
    }
    if !needs_id && id.is_some() {
        return Err(syn::Error::new_spanned(item_type_ident, "this item takes no 'id'"));
    }

    Ok(DialogItemDef {
        item_type,
        bounds: bounds.ok_or_else(|| input.error("Missing 'bounds' for item"))?,
        text,
        id,
    })
}

/// The items of a dialog or alert: the buttons first (items 1, 2, 3, ...),
/// then the others. Only buttons, edit text and controls report clicks.
pub(crate) fn ditl_items(
    buttons: &[ParsedButton],
    extra_items: &[DialogItemDef],
) -> Result<Vec<encode::DialogItem>, String> {
    let mut items = Vec::new();
    for button in buttons {
        items.push(encode::DialogItem {
            bounds: button.bounds,
            kind: encode::ItemKind::Button(button.text.clone()),
            enabled: true,
        });
    }
    for item in extra_items {
        let id = item.id.unwrap_or(0);
        let (kind, enabled) = match item.item_type {
            DialogItemType::StaticText => (encode::ItemKind::StaticText(item.text.clone()), false),
            DialogItemType::UserItem => (encode::ItemKind::UserItem, false),
            DialogItemType::EditText => (encode::ItemKind::EditText(item.text.clone()), true),
            DialogItemType::Icon => (encode::ItemKind::Icon(id), false),
            DialogItemType::Picture => (encode::ItemKind::Picture(id), false),
            DialogItemType::Control => (encode::ItemKind::Control(id), true),
        };
        items.push(encode::DialogItem { bounds: item.bounds, kind, enabled });
    }
    Ok(items)
}
