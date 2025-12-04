//! Implementation of the `#[menu]` attribute macro.
//!
//! This module parses menu enums with `#[item(...)]` and `#[separator]` attributes
//! and generates:
//! 1. The enum itself (passed through with derives added)
//! 2. `MenuItemLookup` impl for position ↔ variant mapping
//! 3. MENU resource binary data registered with macpak
//! 4. A `ResourceId<Menu>` constant

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, ItemEnum, LitChar, LitStr, Meta, Token};

use crate::registry;

/// Arguments to the `#[menu]` attribute: `#[menu(id = 128, title = "File")]`
pub struct MenuAttr {
    pub id: i16,
    pub title: String,
}

impl Parse for MenuAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;
        let mut title = None;

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            match ident.to_string().as_str() {
                "id" => {
                    let lit: syn::LitInt = input.parse()?;
                    id = Some(lit.base10_parse()?);
                }
                "title" => {
                    let lit: LitStr = input.parse()?;
                    title = Some(lit.value());
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        format!("Unknown attribute: {}. Expected 'id' or 'title'", other),
                    ));
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(MenuAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
            title: title.ok_or_else(|| input.error("Missing 'title' attribute"))?,
        })
    }
}

/// A parsed menu item from an enum variant.
struct ParsedMenuItem {
    /// The variant identifier
    variant_ident: Ident,
    /// The item text (from `#[item("text")]`)
    text: String,
    /// Optional command key (from `#[item("text", cmd = 'X')]`)
    cmd_key: Option<char>,
    /// Whether there's a separator BEFORE this item
    has_separator_before: bool,
}

/// Parse the `#[item("text", cmd = 'X')]` attribute.
fn parse_item_attr(attr: &Attribute) -> syn::Result<(String, Option<char>)> {
    let mut text = String::new();
    let mut cmd_key = None;

    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("cmd") {
            meta.input.parse::<Token![=]>()?;
            let lit: LitChar = meta.input.parse()?;
            cmd_key = Some(lit.value());
            Ok(())
        } else {
            Err(meta.error("expected `cmd`"))
        }
    })
    .ok(); // Ignore errors from nested meta - we'll parse the text separately

    // Parse the attribute arguments manually for the text
    // Format: #[item("text")] or #[item("text", cmd = 'X')]
    if let Meta::List(list) = &attr.meta {
        let tokens = list.tokens.clone();
        let mut iter = tokens.into_iter().peekable();

        // First token should be a string literal
        if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
            let lit_str = lit.to_string();
            if lit_str.starts_with('"') && lit_str.ends_with('"') {
                text = unescape_string(&lit_str[1..lit_str.len() - 1]);
            }
        }

        // Look for cmd = 'X'
        while let Some(token) = iter.next() {
            if let proc_macro2::TokenTree::Ident(ident) = &token {
                if ident.to_string() == "cmd" {
                    // Skip '='
                    if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                        if p.as_char() == '=' {
                            // Get the char literal
                            if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                                let lit_str = lit.to_string();
                                if lit_str.starts_with('\'')
                                    && lit_str.ends_with('\'')
                                    && lit_str.len() >= 3
                                {
                                    cmd_key = lit_str.chars().nth(1);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok((text, cmd_key))
}

/// Unescape a string literal (handle \n, \t, \x14, etc.)
fn unescape_string(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some('\\') => result.push('\\'),
                Some('"') => result.push('"'),
                Some('x') => {
                    let mut hex = String::new();
                    if let Some(h1) = chars.next() {
                        hex.push(h1);
                    }
                    if let Some(h2) = chars.next() {
                        hex.push(h2);
                    }
                    if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                        result.push(byte as char);
                    }
                }
                Some(other) => {
                    result.push('\\');
                    result.push(other);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }

    result
}

/// Convert a Unicode character to MacRoman encoding.
fn char_to_macroman(c: char) -> Option<u8> {
    let code = c as u32;
    if code < 0x80 {
        return Some(code as u8);
    }

    const UNICODE_TO_MACROMAN: &[(char, u8)] = &[
        ('\u{00A0}', 0xCA),
        ('¡', 0xC1),
        ('¢', 0xA2),
        ('£', 0xA3),
        ('¥', 0xB4),
        ('§', 0xA4),
        ('¨', 0xAC),
        ('©', 0xA9),
        ('ª', 0xBB),
        ('«', 0xC7),
        ('¬', 0xC2),
        ('®', 0xA8),
        ('°', 0xA1),
        ('±', 0xB1),
        ('µ', 0xB5),
        ('¶', 0xA6),
        ('»', 0xC8),
        ('¿', 0xC0),
        ('Ä', 0x80),
        ('Å', 0x81),
        ('Æ', 0xAE),
        ('Ç', 0x82),
        ('É', 0x83),
        ('Ñ', 0x84),
        ('Ö', 0x85),
        ('Ü', 0x86),
        ('ß', 0xA7),
        ('à', 0x88),
        ('á', 0x87),
        ('â', 0x89),
        ('ã', 0x8B),
        ('ä', 0x8A),
        ('å', 0x8C),
        ('æ', 0xBE),
        ('ç', 0x8D),
        ('è', 0x8F),
        ('é', 0x8E),
        ('ê', 0x90),
        ('ë', 0x91),
        ('ì', 0x93),
        ('í', 0x92),
        ('î', 0x94),
        ('ï', 0x95),
        ('ñ', 0x96),
        ('ò', 0x98),
        ('ó', 0x97),
        ('ô', 0x99),
        ('õ', 0x9B),
        ('ö', 0x9A),
        ('ù', 0x9D),
        ('ú', 0x9C),
        ('û', 0x9E),
        ('ü', 0x9F),
        ('†', 0xA0),
        ('•', 0xA5),
        ('™', 0xAA),
        ('…', 0xC9),
        ('–', 0xD0),
        ('—', 0xD1),
        ('"', 0xD2),
        ('"', 0xD3),
        ('\u{2018}', 0xD4),
        ('\u{2019}', 0xD5),
        ('\u{F8FF}', 0xF0), // Apple logo
    ];

    for &(ch, byte) in UNICODE_TO_MACROMAN {
        if ch == c {
            return Some(byte);
        }
    }
    None
}

/// Convert a string to MacRoman bytes.
fn string_to_macroman(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect()
}

/// Generate the MENU binary resource data.
fn generate_menu_binary(id: i16, title: &str, items: &[ParsedMenuItem]) -> Vec<u8> {
    let mut data = Vec::new();

    // Menu header
    data.extend_from_slice(&id.to_be_bytes()); // Menu ID
    data.extend_from_slice(&[0, 0, 0, 0]); // Width, Height (calculated by system)
    data.extend_from_slice(&[0, 0]); // defProc
    data.extend_from_slice(&[0, 0]); // reserved
    data.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes()); // enableFlags (all enabled)

    // Title (Pascal string)
    let title_bytes = string_to_macroman(title);
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    // Items (with separators inserted where needed)
    for item in items {
        // If this item has a separator before it, emit the separator first
        if item.has_separator_before {
            // Separator is a single dash
            data.push(1); // Length = 1
            data.push(b'-'); // The dash character
            data.push(0); // Icon
            data.push(0); // Command key
            data.push(0); // Mark
            data.push(0); // Style
        }

        // Emit the actual item
        let text_bytes = string_to_macroman(&item.text);
        data.push(text_bytes.len() as u8);
        data.extend_from_slice(&text_bytes);
        data.push(0); // Icon
        data.push(item.cmd_key.map(|c| c as u8).unwrap_or(0)); // Command key
        data.push(0); // Mark
        data.push(0); // Style
    }

    // End of items marker
    data.push(0);

    data
}

/// Process the `#[menu]` attribute macro.
pub fn process_menu_enum(attr: MenuAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;

    // Parse each variant to extract menu items
    let mut menu_items = Vec::new();

    for variant in &item.variants {
        let variant_ident = &variant.ident;
        let mut text = None;
        let mut cmd_key = None;
        let mut has_separator_before = false;

        for attr in &variant.attrs {
            if attr.path().is_ident("item") {
                let (t, c) = parse_item_attr(attr)?;
                text = Some(t);
                cmd_key = c;
            } else if attr.path().is_ident("separator") {
                has_separator_before = true;
            }
        }

        // Every variant must have an #[item(...)] attribute
        let text = text.ok_or_else(|| {
            syn::Error::new_spanned(
                variant,
                format!(
                    "Variant '{}' is missing #[item(\"...\")]. All variants must have an #[item] attribute.",
                    variant_ident
                ),
            )
        })?;

        menu_items.push(ParsedMenuItem {
            variant_ident: variant_ident.clone(),
            text,
            cmd_key,
            has_separator_before,
        });
    }

    // Generate the binary resource data
    let binary_data = generate_menu_binary(attr.id, &attr.title, &menu_items);

    // Register the resource with macpak
    let const_name = format!("{}_MENU", to_screaming_snake_case(&enum_name.to_string()));
    if let Err(e) = registry::register_resource_binary("MENU", attr.id, &const_name, &binary_data) {
        eprintln!("Warning: Failed to register menu resource: {}", e);
    }

    // Calculate 1-based menu positions (accounting for separators)
    // Position increments for each separator AND each item
    let mut position_mappings: Vec<(i16, &Ident)> = Vec::new();
    let mut position: i16 = 1;

    for item in &menu_items {
        if item.has_separator_before {
            position += 1; // Separator takes a position
        }
        position_mappings.push((position, &item.variant_ident));
        position += 1;
    }

    // Generate from_item_position match arms
    let from_arms: Vec<_> = position_mappings
        .iter()
        .map(|(pos, ident)| {
            quote! {
                #pos => ::core::option::Option::Some(#enum_name::#ident),
            }
        })
        .collect();

    // Generate to_item_position match arms
    let to_arms: Vec<_> = position_mappings
        .iter()
        .map(|(pos, ident)| {
            quote! {
                #enum_name::#ident => #pos,
            }
        })
        .collect();

    let menu_id = attr.id;

    // Generate the constant name from enum name
    // e.g., FileMenu -> FILE_MENU
    let const_ident = format_ident!("{}", to_screaming_snake_case(&enum_name.to_string()));

    // Strip #[item(...)] and #[separator] from variant attributes for the output enum
    let variants: Vec<_> = item
        .variants
        .iter()
        .map(|v| {
            let mut v = v.clone();
            v.attrs.retain(|a| !a.path().is_ident("item") && !a.path().is_ident("separator"));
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
            /// The menu resource ID.
            pub const MENU_ID: i16 = #menu_id;
        }

        impl ::mac_toolbox::menus::MenuItemLookup for #enum_name {
            const MENU_ID: i16 = #menu_id;

            fn from_item_position(pos: i16) -> ::core::option::Option<Self> {
                match pos {
                    #(#from_arms)*
                    _ => ::core::option::Option::None,
                }
            }

            fn to_item_position(self) -> i16 {
                match self {
                    #(#to_arms)*
                }
            }
        }

        /// Resource ID for this menu.
        #vis const #const_ident: ::mac_toolbox_rsrc::ResourceId<::mac_toolbox_rsrc::id::Menu> =
            ::mac_toolbox_rsrc::ResourceId::new(#menu_id);
    })
}

/// Convert a CamelCase name to SCREAMING_SNAKE_CASE.
pub fn to_screaming_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(c.to_ascii_uppercase());
    }
    result
}

/// Convert a CamelCase name to snake_case.
pub fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(c.to_ascii_lowercase());
    }
    result
}
