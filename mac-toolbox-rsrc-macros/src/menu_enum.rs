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

use crate::encode;
use crate::registry::{self, ResMeta};

/// Arguments to the `#[menu]` attribute: `#[menu(id = 128, title = "File")]`
pub struct MenuAttr {
    pub id: i16,
    pub title: String,
    pub meta: ResMeta,
}

impl Parse for MenuAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;
        let mut title = None;
        let mut meta = ResMeta::default();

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

        Ok(MenuAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
            title: title.ok_or_else(|| input.error("Missing 'title' attribute"))?,
            meta,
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
            let lit_str: LitStr = syn::parse2(quote! { #lit })?;
            text = lit_str.value();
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

    // The MENU resource: a dividing line goes before an item marked
    // #[separator].
    let mut entries = Vec::new();
    for item in &menu_items {
        if item.has_separator_before {
            entries.push(encode::MenuItem::separator());
        }
        entries.push(encode::MenuItem { key: item.cmd_key, ..encode::MenuItem::text(&item.text) });
    }
    encode::menu(attr.id, &attr.title, &entries)
        .and_then(|data| registry::define("MENU", attr.id, &attr.meta, &data, Vec::new()))
        .map_err(|e| syn::Error::new_spanned(enum_name, e))?;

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
            v.attrs
                .retain(|a| !a.path().is_ident("item") && !a.path().is_ident("separator"));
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

        impl ::mac_toolbox_core::menus::MenuItemLookup for #enum_name {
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
