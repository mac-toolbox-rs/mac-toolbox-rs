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
use crate::registry;

/// Arguments to the `#[string_list]` attribute: `#[string_list(id = 128)]`
pub struct StringListAttr {
    pub id: i16,
}

impl Parse for StringListAttr {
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

        Ok(StringListAttr {
            id: id.ok_or_else(|| input.error("Missing 'id' attribute"))?,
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

/// Generate STR# binary resource data.
///
/// STR# format:
/// - Count (2 bytes, big-endian): number of strings
/// - For each string:
///   - Pascal string: length byte + character bytes (MacRoman)
fn generate_strn_binary(strings: &[ParsedString]) -> Vec<u8> {
    let mut data = Vec::new();

    // String count (2 bytes, big-endian)
    data.extend_from_slice(&(strings.len() as i16).to_be_bytes());

    // Each string as Pascal string
    for s in strings {
        let text_bytes = string_to_macroman(&s.text);
        let len = text_bytes.len().min(255) as u8;
        data.push(len);
        data.extend_from_slice(&text_bytes[..len as usize]);
    }

    data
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

    // Generate the binary resource data
    let binary_data = generate_strn_binary(&strings);

    // Register the resource with macpak
    let const_name = format!(
        "{}_STR_LIST",
        to_screaming_snake_case(&enum_name.to_string())
    );
    if let Err(e) =
        registry::register_resource_binary("STR#", resource_id, &const_name, &binary_data)
    {
        eprintln!("Warning: Failed to register STR# resource: {}", e);
    }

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
