//! Implementation of the `#[dialog]` attribute macro.
//!
//! This module parses dialog item enums with `#[button]` attributes
//! and generates:
//! 1. The enum itself (passed through with derives added)
//! 2. `DialogItems` impl for item number ↔ variant mapping

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, ItemEnum, LitInt, Meta, Token};

/// Arguments to the `#[dialog]` attribute: `#[dialog(id = 256)]`
pub struct DialogAttr {
    pub id: i16,
}

impl Parse for DialogAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            match ident.to_string().as_str() {
                "id" => {
                    let lit: LitInt = input.parse()?;
                    id = Some(lit.base10_parse()?);
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        format!("Unknown attribute: {}. Expected 'id'", other),
                    ));
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(DialogAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
        })
    }
}

/// A parsed dialog item from an enum variant.
struct ParsedDialogItem {
    /// The variant identifier
    variant_ident: Ident,
    /// The 1-based item number (from `#[button(1)]` or `#[item(1)]`)
    item_number: i16,
}

/// Parse the `#[button(N)]` or `#[item(N)]` attribute.
fn parse_item_attr(attr: &Attribute) -> syn::Result<i16> {
    if let Meta::List(list) = &attr.meta {
        let tokens = list.tokens.clone();
        let item_number: LitInt = syn::parse2(tokens)?;
        return Ok(item_number.base10_parse()?);
    }

    Err(syn::Error::new_spanned(
        attr,
        "Expected #[button(N)] or #[item(N)] where N is the item number",
    ))
}

/// Process the `#[dialog]` attribute macro.
pub fn process_dialog_enum(attr: DialogAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;

    // Parse each variant to extract dialog items
    let mut dialog_items = Vec::new();

    for variant in &item.variants {
        let variant_ident = &variant.ident;
        let mut item_number = None;

        for attr in &variant.attrs {
            if attr.path().is_ident("button") || attr.path().is_ident("item") {
                item_number = Some(parse_item_attr(attr)?);
            }
        }

        // Every variant must have a #[button(N)] or #[item(N)] attribute
        let item_number = item_number.ok_or_else(|| {
            syn::Error::new_spanned(
                variant,
                format!(
                    "Variant '{}' is missing #[button(N)] or #[item(N)]. All variants must specify their item number.",
                    variant_ident
                ),
            )
        })?;

        dialog_items.push(ParsedDialogItem {
            variant_ident: variant_ident.clone(),
            item_number,
        });
    }

    let dialog_id = attr.id;

    // Generate from_item match arms
    let from_arms: Vec<_> = dialog_items
        .iter()
        .map(|item| {
            let num = item.item_number;
            let ident = &item.variant_ident;
            quote! {
                #num => ::core::option::Option::Some(Self::#ident),
            }
        })
        .collect();

    // Strip #[button(...)] and #[item(...)] from variant attributes for the output enum
    let variants: Vec<_> = item
        .variants
        .iter()
        .map(|v| {
            let mut v = v.clone();
            v.attrs
                .retain(|a| !a.path().is_ident("button") && !a.path().is_ident("item"));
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
