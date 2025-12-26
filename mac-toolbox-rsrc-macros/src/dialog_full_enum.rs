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

use crate::registry;

/// Dialog/Alert positioning constants for System 7+.
/// Mirrors the enum in mac-toolbox-rsrc for use at compile time.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogPosition {
    /// Use explicit rectangle coordinates from the resource.
    NoAutoCenter = 0x0000,
    /// Standard alert position: centered horizontally, 1/5 from top.
    #[default]
    AlertPositionMainScreen = 0x300A,
    /// Center both horizontally and vertically on main screen.
    CenterMainScreen = 0x280A,
    /// Position over the frontmost window.
    AlertPositionParentWindow = 0xB00A,
    /// Position on whichever screen contains the frontmost window.
    AlertPositionParentWindowScreen = 0x700A,
}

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
    pub position: DialogPosition,
    /// Non-clickable items defined in the attribute
    pub items: Vec<DialogItemDef>,
}

/// A dialog item definition from the attribute.
#[derive(Clone)]
pub struct DialogItemDef {
    pub item_type: DialogItemType,
    pub bounds: [i16; 4],
    pub text: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum DialogItemType {
    StaticText,
    UserItem,
    EditText,
    Icon,
    Picture,
}

impl Parse for DialogFullAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;
        let mut bounds = None;
        let mut title = None;
        let mut proc_id = 1i16; // Default: dBoxProc
        let mut visible = true;
        let mut go_away = false;
        let mut position = DialogPosition::CenterMainScreen;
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
                    position = match pos_ident.to_string().as_str() {
                        "NoAutoCenter" => DialogPosition::NoAutoCenter,
                        "AlertPositionMainScreen" => DialogPosition::AlertPositionMainScreen,
                        "CenterMainScreen" => DialogPosition::CenterMainScreen,
                        "AlertPositionParentWindow" => DialogPosition::AlertPositionParentWindow,
                        "AlertPositionParentWindowScreen" => {
                            DialogPosition::AlertPositionParentWindowScreen
                        }
                        other => {
                            return Err(syn::Error::new_spanned(
                                pos_ident,
                                format!(
                                    "Unknown position: {}. Expected NoAutoCenter, AlertPositionMainScreen, \
                                     CenterMainScreen, AlertPositionParentWindow, or AlertPositionParentWindowScreen",
                                    other
                                ),
                            ));
                        }
                    };
                }
                "items" => {
                    items = parse_items_array(input)?;
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        format!("Unknown attribute: {}", other),
                    ));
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
            items,
        })
    }
}

/// Parse bounds array: [top, left, bottom, right]
fn parse_bounds(input: ParseStream) -> syn::Result<[i16; 4]> {
    let content;
    syn::bracketed!(content in input);

    let top: LitInt = content.parse()?;
    content.parse::<Token![,]>()?;
    let left: LitInt = content.parse()?;
    content.parse::<Token![,]>()?;
    let bottom: LitInt = content.parse()?;
    content.parse::<Token![,]>()?;
    let right: LitInt = content.parse()?;

    // Allow trailing comma
    if content.peek(Token![,]) {
        content.parse::<Token![,]>()?;
    }

    Ok([
        top.base10_parse()?,
        left.base10_parse()?,
        bottom.base10_parse()?,
        right.base10_parse()?,
    ])
}

/// Parse the items array in the attribute.
fn parse_items_array(input: ParseStream) -> syn::Result<Vec<DialogItemDef>> {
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

/// Parse a single item definition like `static_text(bounds = [...], "text")`
fn parse_item_def(input: ParseStream) -> syn::Result<DialogItemDef> {
    let item_type_ident: Ident = input.parse()?;

    let item_type = match item_type_ident.to_string().as_str() {
        "static_text" => DialogItemType::StaticText,
        "user_item" => DialogItemType::UserItem,
        "edit_text" => DialogItemType::EditText,
        "icon" => DialogItemType::Icon,
        "picture" => DialogItemType::Picture,
        other => {
            return Err(syn::Error::new_spanned(
                item_type_ident,
                format!("Unknown item type: {}. Expected static_text, user_item, edit_text, icon, or picture", other),
            ));
        }
    };

    let content;
    syn::parenthesized!(content in input);

    let mut bounds = None;
    let mut text = String::new();

    while !content.is_empty() {
        if content.peek(Ident) {
            let ident: Ident = content.parse()?;
            if ident == "bounds" {
                content.parse::<Token![=]>()?;
                bounds = Some(parse_bounds(&content)?);
            } else {
                return Err(syn::Error::new_spanned(ident, "Expected 'bounds'"));
            }
        } else if content.peek(LitStr) {
            let lit: LitStr = content.parse()?;
            text = lit.value();
        }

        if content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
        }
    }

    Ok(DialogItemDef {
        item_type,
        bounds: bounds.ok_or_else(|| input.error("Missing 'bounds' for item"))?,
        text,
    })
}

/// A parsed button variant from the enum.
struct ParsedButton {
    variant_ident: Ident,
    bounds: [i16; 4],
    text: String,
}

/// Parse the `#[button(bounds = [...], text = "...")]` attribute.
fn parse_button_attr(attr: &Attribute) -> syn::Result<([i16; 4], String)> {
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

/// Generate DITL binary data.
fn generate_ditl_binary(buttons: &[ParsedButton], extra_items: &[DialogItemDef]) -> Vec<u8> {
    let mut data = Vec::new();

    // Count total items: buttons come first, then extra items
    let total_items = buttons.len() + extra_items.len();
    data.extend_from_slice(&(total_items as i16 - 1).to_be_bytes()); // Item count is 0-based

    // Emit buttons first (they become items 1, 2, 3, ...)
    for button in buttons {
        // Placeholder for handle (4 bytes)
        data.extend_from_slice(&[0, 0, 0, 0]);
        // Bounds
        data.extend_from_slice(&button.bounds[0].to_be_bytes()); // top
        data.extend_from_slice(&button.bounds[1].to_be_bytes()); // left
        data.extend_from_slice(&button.bounds[2].to_be_bytes()); // bottom
        data.extend_from_slice(&button.bounds[3].to_be_bytes()); // right
        // Item type: button = 4
        data.push(4);
        // Text (Pascal string)
        let text_bytes = button.text.as_bytes();
        data.push(text_bytes.len() as u8);
        data.extend_from_slice(text_bytes);
        // DITL items require word alignment after the item data.
        // If the string length (not including length byte) is odd, add padding.
        if text_bytes.len() % 2 == 1 {
            data.push(0);
        }
    }

    // Emit extra items
    for item in extra_items {
        // Placeholder for handle (4 bytes)
        data.extend_from_slice(&[0, 0, 0, 0]);
        // Bounds
        data.extend_from_slice(&item.bounds[0].to_be_bytes()); // top
        data.extend_from_slice(&item.bounds[1].to_be_bytes()); // left
        data.extend_from_slice(&item.bounds[2].to_be_bytes()); // bottom
        data.extend_from_slice(&item.bounds[3].to_be_bytes()); // right
        // Item type (non-clickable items are disabled with +128)
        let item_type_byte = match item.item_type {
            DialogItemType::StaticText => 8 + 128,  // statText (disabled)
            DialogItemType::UserItem => 0 + 128,    // userItem (disabled)
            DialogItemType::EditText => 16,         // editText (enabled for input)
            DialogItemType::Icon => 32 + 128,       // iconItem (disabled)
            DialogItemType::Picture => 64 + 128,    // picItem (disabled)
        };
        data.push(item_type_byte);
        // Text (Pascal string)
        let text_bytes = item.text.as_bytes();
        data.push(text_bytes.len() as u8);
        data.extend_from_slice(text_bytes);
        // DITL items require word alignment after the item data.
        // If the string length (not including length byte) is odd, add padding.
        if text_bytes.len() % 2 == 1 {
            data.push(0);
        }
    }

    data
}

/// Generate DLOG binary data (extended format with positioning).
///
/// Extended DLOG resource format:
/// - Bounds rectangle (8 bytes)
/// - procID (2 bytes)
/// - visible (2 bytes)
/// - goAwayFlag (2 bytes)
/// - refCon (4 bytes)
/// - DITL ID (2 bytes)
/// - Title (Pascal string)
/// - Position code (2 bytes): System 7+ auto-positioning (extended format)
fn generate_dlog_binary(attr: &DialogFullAttr) -> Vec<u8> {
    let mut data = Vec::new();

    // Bounds (8 bytes)
    data.extend_from_slice(&attr.bounds[0].to_be_bytes()); // top
    data.extend_from_slice(&attr.bounds[1].to_be_bytes()); // left
    data.extend_from_slice(&attr.bounds[2].to_be_bytes()); // bottom
    data.extend_from_slice(&attr.bounds[3].to_be_bytes()); // right

    // procID (2 bytes)
    data.extend_from_slice(&attr.proc_id.to_be_bytes());

    // visible (2 bytes) - 0xFF00 for visible, 0 for hidden
    data.extend_from_slice(&(if attr.visible { 0xFF00u16 } else { 0u16 }).to_be_bytes());

    // goAwayFlag (2 bytes) - 0x0100 for go-away, 0 for none
    data.extend_from_slice(&(if attr.go_away { 0x0100u16 } else { 0u16 }).to_be_bytes());

    // refCon (4 bytes)
    data.extend_from_slice(&[0, 0, 0, 0]);

    // DITL resource ID (2 bytes) - same as DLOG ID
    data.extend_from_slice(&attr.id.to_be_bytes());

    // Title (Pascal string)
    let title_bytes = attr.title.as_bytes();
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(title_bytes);

    // Extended DLOG: positioning code (System 7+)
    // Appended after title for extended format
    data.extend_from_slice(&(attr.position as u16).to_be_bytes());

    data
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

    // Generate DITL binary
    let ditl_binary = generate_ditl_binary(&buttons, &attr.items);

    // Register DITL resource
    if let Err(e) = registry::register_resource_binary(
        "DITL",
        dialog_id,
        &format!("{}_DITL", enum_name),
        &ditl_binary,
    ) {
        eprintln!("Warning: Failed to register DITL resource: {}", e);
    }

    // Generate DLOG binary
    let dlog_binary = generate_dlog_binary(&attr);

    // Register DLOG resource
    if let Err(e) = registry::register_resource_binary(
        "DLOG",
        dialog_id,
        &format!("{}_DLOG", enum_name),
        &dlog_binary,
    ) {
        eprintln!("Warning: Failed to register DLOG resource: {}", e);
    }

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
