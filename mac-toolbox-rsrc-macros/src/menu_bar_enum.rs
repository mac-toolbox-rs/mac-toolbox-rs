//! Implementation of the `#[menu_bar]` attribute macro.
//!
//! This module parses a unified menu selection enum and generates:
//! 1. The enum itself (passed through with derives added)
//! 2. `FromRawMenuSelection` impl for converting raw selections to typed variants
//! 3. `MenuBarSetup` impl for loading and installing menus via `ctx.setup_menu_bar::<T>()`

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Fields, Ident, ItemEnum, Type};

/// Arguments to the `#[menu_bar]` attribute (currently none).
pub struct MenuBarAttr;

impl Parse for MenuBarAttr {
    fn parse(_input: ParseStream) -> syn::Result<Self> {
        // No attributes currently - could add options later
        Ok(MenuBarAttr)
    }
}

/// A parsed variant from the menu bar enum.
struct ParsedVariant {
    /// The variant identifier (e.g., `File`)
    variant_ident: Ident,
    /// The inner menu type (e.g., `FileMenu`)
    inner_type: Ident,
}

/// Process the `#[menu_bar]` attribute macro.
pub fn process_menu_bar_enum(_attr: MenuBarAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;

    // Parse each variant to extract the inner menu type
    let mut variants_info = Vec::new();

    for variant in &item.variants {
        let variant_ident = &variant.ident;

        // Each variant must be a tuple variant with a single field
        let inner_type = match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                let field = fields.unnamed.first().unwrap();
                match &field.ty {
                    Type::Path(type_path) => {
                        if let Some(ident) = type_path.path.get_ident() {
                            ident.clone()
                        } else {
                            return Err(syn::Error::new_spanned(
                                &field.ty,
                                "Expected a simple type identifier",
                            ));
                        }
                    }
                    _ => {
                        return Err(syn::Error::new_spanned(
                            &field.ty,
                            "Expected a type path",
                        ));
                    }
                }
            }
            Fields::Unnamed(fields) => {
                return Err(syn::Error::new_spanned(
                    fields,
                    "Menu bar variants must have exactly one field",
                ));
            }
            Fields::Named(_) => {
                return Err(syn::Error::new_spanned(
                    variant,
                    "Menu bar variants must be tuple variants, e.g., `File(FileMenu)`",
                ));
            }
            Fields::Unit => {
                return Err(syn::Error::new_spanned(
                    variant,
                    "Menu bar variants must wrap a menu type, e.g., `File(FileMenu)`",
                ));
            }
        };

        variants_info.push(ParsedVariant {
            variant_ident: variant_ident.clone(),
            inner_type,
        });
    }

    // Generate from_raw match arms
    // Each arm checks if the menu_id matches the inner type's MENU_ID
    // Use fully qualified trait method call syntax
    let from_raw_arms: Vec<_> = variants_info
        .iter()
        .map(|v| {
            let variant = &v.variant_ident;
            let inner = &v.inner_type;
            quote! {
                if raw.menu_id == <#inner as ::mac_toolbox_core::menus::MenuItemLookup>::MENU_ID {
                    return <#inner as ::mac_toolbox_core::menus::MenuItemLookup>::from_item_position(raw.item)
                        .map(#enum_name::#variant);
                }
            }
        })
        .collect();

    // Generate MenuBarSetup impl
    // This loads each menu from resources and appends to the menu bar
    let setup_calls: Vec<_> = variants_info
        .iter()
        .map(|v| {
            // Convert inner type name to constant name (e.g., FileMenu -> FILE_MENU)
            let const_name = format_ident!("{}", to_screaming_snake_case(&v.inner_type.to_string()));
            quote! {
                menu_bar.append(#const_name);
            }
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
    // Note: menu_bar enums have tuple variants, but we still use repr(i16)
    // for consistency and to save memory on discriminants
    let has_repr = attrs.iter().any(|a| a.path().is_ident("repr"));
    let repr_attr = if has_repr {
        quote! {}
    } else {
        // Use i16 to match Classic Mac OS resource ID types and save memory
        quote! { #[repr(i16)] }
    };

    // Collect just the variant definitions (without modification)
    let variants: Vec<_> = item.variants.iter().collect();

    Ok(quote! {
        #derive_attr
        #repr_attr
        #(#attrs)*
        #vis enum #enum_name {
            #(#variants),*
        }

        impl ::mac_toolbox_core::menus::FromRawMenuSelection for #enum_name {
            fn from_raw(raw: ::mac_toolbox_core::menus::RawMenuSelection) -> ::core::option::Option<Self> {
                #(#from_raw_arms)*
                ::core::option::Option::None
            }
        }

        impl ::mac_toolbox_core::menus::MenuBarSetup for #enum_name {
            fn setup(menu_bar: &::mac_toolbox_core::menus::MenuBar) {
                #(#setup_calls)*
            }
        }
    })
}

/// Convert a CamelCase name to SCREAMING_SNAKE_CASE.
fn to_screaming_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(c.to_ascii_uppercase());
    }
    result
}
