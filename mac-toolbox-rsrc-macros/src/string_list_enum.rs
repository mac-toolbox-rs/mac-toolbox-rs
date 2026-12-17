//! Implementation of the `#[string_list]` attribute macro.
//!
//! This module parses a string list enum with `#[string("...")]` attributes
//! and generates:
//! 1. STR# (string list) binary resource
//! 2. The enum itself with derives
//! 3. `index()` method returning 1-based string index
//! 4. `load_into()` method that loads a string into a caller-provided `Pstr255` buffer
//! 5. A constant `ENUM_NAME: ResourceId<StringList>`

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, ItemEnum, LitInt, LitStr, Meta, Token};

use crate::menu_enum::to_screaming_snake_case;
use crate::encode;
use crate::registry::{self, ResMeta};

/// Arguments to the `#[string_list]` attribute: `#[string_list(id = 128)]`
pub struct StringListAttr {
    pub id: i16,
    pub meta: ResMeta,
}

impl Parse for StringListAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut id = None;
        let mut meta = ResMeta::default();

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            match ident.to_string().as_str() {
                "id" => {
                    let lit: LitInt = input.parse()?;
                    id = Some(lit.base10_parse()?);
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

        Ok(StringListAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
            meta,
        })
    }
}

/// A parsed string item from an enum variant.
struct ParsedString {
    /// The variant identifier
    variant_ident: Ident,
    /// The string text (from `#[string("text")]`)
    text: String,
}

/// Parse the `#[string("text")]` attribute.
fn parse_string_attr(attr: &Attribute) -> syn::Result<String> {
    if let Meta::List(list) = &attr.meta {
        let tokens = list.tokens.clone();
        let lit: LitStr = syn::parse2(tokens)?;
        return Ok(lit.value());
    }

    Err(syn::Error::new_spanned(
        attr,
        "Expected #[string(\"text\")]",
    ))
}

/// Process the `#[string_list]` attribute macro.
pub fn process_string_list_enum(attr: StringListAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;
    let resource_id = attr.id;

    // Parse each variant to extract string items
    let mut strings = Vec::new();

    for variant in &item.variants {
        let variant_ident = &variant.ident;
        let mut text = None;

        for attr in &variant.attrs {
            if attr.path().is_ident("string") {
                text = Some(parse_string_attr(attr)?);
            }
        }

        // Every variant must have a #[string("...")] attribute
        let text = text.ok_or_else(|| {
            syn::Error::new_spanned(
                variant,
                format!(
                    "Variant '{}' is missing #[string(\"...\")]. All variants must have a #[string] attribute.",
                    variant_ident
                ),
            )
        })?;

        strings.push(ParsedString {
            variant_ident: variant_ident.clone(),
            text,
        });
    }

    // The STR# resource
    let texts: Vec<String> = strings.iter().map(|s| s.text.clone()).collect();
    encode::strn(&texts)
        .and_then(|data| registry::define("STR#", resource_id, &attr.meta, &data, Vec::new()))
        .map_err(|e| syn::Error::new_spanned(enum_name, e))?;

    // Generate index() match arms (1-based indices)
    let index_arms: Vec<_> = strings
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let idx = (i + 1) as i16;
            let ident = &s.variant_ident;
            quote! {
                #enum_name::#ident => #idx,
            }
        })
        .collect();

    // Generate the constant name from enum name
    // e.g., ErrorStrings -> ERROR_STRINGS
    let const_ident = format_ident!("{}", to_screaming_snake_case(&enum_name.to_string()));

    // Strip #[string(...)] from variant attributes for the output enum
    let variants: Vec<_> = item
        .variants
        .iter()
        .map(|v| {
            let mut v = v.clone();
            v.attrs.retain(|a| !a.path().is_ident("string"));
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
            /// The STR# resource ID.
            pub const RESOURCE_ID: i16 = #resource_id;

            /// Returns the 1-based index of this string in the STR# resource.
            #[inline]
            pub fn index(self) -> i16 {
                match self {
                    #(#index_arms)*
                }
            }

            /// Loads this string from the resource fork into the provided buffer.
            ///
            /// Returns a reference to the Pascal string in the buffer.
            /// The caller must provide a `Pstr255` buffer as recommended by the
            /// Macintosh Toolbox documentation for `GetIndString`.
            ///
            /// # Example
            ///
            /// ```rust,ignore
            /// let mut buf = Pstr255::new();
            /// let msg = ErrorStrings::FileNotFound.load_into(&mut buf);
            /// port.draw_string(msg);
            /// ```
            #[inline]
            pub fn load_into<'a>(self, buf: &'a mut ::mac_toolbox_core::strings::Pstr255) -> &'a ::mac_toolbox_core::strings::pstr {
                ::mac_toolbox_core::main_thread::assert_main("string list: load_into");
                unsafe {
                    ::mac_toolbox_sys::GetIndString(
                        buf.as_mut_ptr(),
                        Self::RESOURCE_ID,
                        self.index(),
                    );
                }
                buf.as_pstr()
            }

            /// Loads this string from the resource fork and returns an owned `Pstr255`.
            ///
            /// This is a convenience method that creates a new buffer, loads the string,
            /// and returns the buffer. For repeated loads, prefer `load_into()` with a
            /// reusable buffer.
            ///
            /// # Example
            ///
            /// ```rust,ignore
            /// let msg = ErrorStrings::FileNotFound.get_pstr();
            /// port.draw_string(&msg);
            /// ```
            #[inline]
            pub fn get_pstr(self) -> ::mac_toolbox_core::strings::Pstr255 {
                let mut buf = ::mac_toolbox_core::strings::Pstr255::new();
                ::mac_toolbox_core::main_thread::assert_main("string list: get_pstr");
                unsafe {
                    ::mac_toolbox_sys::GetIndString(
                        buf.as_mut_ptr(),
                        Self::RESOURCE_ID,
                        self.index(),
                    );
                }
                buf
            }
        }

        impl ::mac_toolbox_core::strings::StringListItem for #enum_name {
            const RESOURCE_ID: i16 = #resource_id;

            #[inline]
            fn index(self) -> i16 {
                self.index()
            }
        }

        /// Resource ID for this string list.
        #vis const #const_ident: ::mac_toolbox_rsrc::ResourceId<::mac_toolbox_rsrc::id::StringList> =
            ::mac_toolbox_rsrc::ResourceId::new(#resource_id);
    })
}
