//! Implementation of the `#[window]` attribute macro.
//!
//! This module parses a window enum with variant attributes and generates:
//! 1. WIND (window template) binary resource(s)
//! 2. The enum itself with derives
//! 3. `resource_id()` method returning the resource ID
//! 4. `create()` method to create the window from the resource
//! 5. A constant `ENUM_NAME: ResourceId<Window>` for each window

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, ItemEnum, LitInt, LitStr, Meta, Token};

use crate::menu_enum::to_screaming_snake_case;
use crate::registry;

/// Arguments to the `#[window]` attribute at the enum level.
/// Can be empty, or contain base_id for auto-assigning IDs.
pub struct WindowEnumAttr {
    pub base_id: Option<i16>,
}

impl Parse for WindowEnumAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut base_id = None;

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            match ident.to_string().as_str() {
                "base_id" => {
                    let lit: LitInt = input.parse()?;
                    base_id = Some(lit.base10_parse()?);
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        ident,
                        format!("Unknown attribute: {}. Expected 'base_id'", other),
                    ));
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(WindowEnumAttr { base_id })
    }
}

/// A parsed window definition from an enum variant.
struct ParsedWindow {
    /// The variant identifier
    variant_ident: Ident,
    /// Resource ID for this window
    resource_id: i16,
    /// Window bounds [top, left, bottom, right]
    bounds: (i16, i16, i16, i16),
    /// Window title
    title: String,
    /// Window proc ID (0 = documentProc, etc.)
    proc_id: i16,
    /// Initially visible
    visible: bool,
    /// Has close box
    go_away: bool,
    /// Reference constant (user data)
    ref_con: i32,
}

/// Window proc types (matching WindowProc enum in types.rs)
fn parse_proc_name(name: &str) -> Option<i16> {
    match name.to_lowercase().as_str() {
        "document" | "documentproc" => Some(0),
        "dbox" | "dboxproc" => Some(1),
        "plaindbox" | "plaindboxproc" => Some(2),
        "altdbox" | "altdboxproc" => Some(3),
        "nogrowdoc" | "nogrowdocproc" => Some(4),
        "movabledbox" | "movabledboxproc" => Some(5),
        "zoomdoc" | "zoomdocproc" => Some(8),
        "zoomnogrow" | "zoomnogrowproc" => Some(12),
        "rdoc" | "rdocproc" => Some(16),
        _ => None,
    }
}

/// Parse a window variant's attributes.
fn parse_window_attrs(
    variant_ident: &Ident,
    attrs: &[Attribute],
    default_id: Option<i16>,
) -> syn::Result<Option<ParsedWindow>> {
    let mut resource_id = None;
    let mut bounds = None;
    let mut title = None;
    let mut proc_id = 0i16; // documentProc by default
    let mut visible = true;
    let mut go_away = true;
    let mut ref_con = 0i32;

    for attr in attrs {
        if attr.path().is_ident("wind") || attr.path().is_ident("window") {
            if let Meta::List(list) = &attr.meta {
                let tokens = list.tokens.clone();
                parse_wind_params(
                    &tokens,
                    &mut resource_id,
                    &mut bounds,
                    &mut title,
                    &mut proc_id,
                    &mut visible,
                    &mut go_away,
                    &mut ref_con,
                )?;
            }
        }
    }

    // If no #[wind(...)] attribute, skip this variant
    if bounds.is_none() && title.is_none() && resource_id.is_none() {
        return Ok(None);
    }

    // Bounds are required
    let bounds = bounds.ok_or_else(|| {
        syn::Error::new_spanned(
            variant_ident,
            "Window variant requires 'bounds' attribute (e.g., bounds = [50, 50, 300, 400])",
        )
    })?;

    // Title defaults to variant name if not specified
    let title = title.unwrap_or_else(|| variant_ident.to_string());

    // Resource ID is either specified or auto-assigned from base_id
    let resource_id = resource_id.or(default_id).ok_or_else(|| {
        syn::Error::new_spanned(
            variant_ident,
            "Window variant requires 'id' attribute or enum-level 'base_id'",
        )
    })?;

    Ok(Some(ParsedWindow {
        variant_ident: variant_ident.clone(),
        resource_id,
        bounds,
        title,
        proc_id,
        visible,
        go_away,
        ref_con,
    }))
}

/// Parse the parameters inside #[wind(...)]
fn parse_wind_params(
    tokens: &proc_macro2::TokenStream,
    resource_id: &mut Option<i16>,
    bounds: &mut Option<(i16, i16, i16, i16)>,
    title: &mut Option<String>,
    proc_id: &mut i16,
    visible: &mut bool,
    go_away: &mut bool,
    ref_con: &mut i32,
) -> syn::Result<()> {
    let content: proc_macro2::TokenStream = tokens.clone();
    let mut iter = content.into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = token {
            let name = ident.to_string();

            // Expect '='
            match iter.next() {
                Some(proc_macro2::TokenTree::Punct(p)) if p.as_char() == '=' => {}
                _ => {
                    return Err(syn::Error::new(ident.span(), "Expected '=' after attribute name"));
                }
            }

            match name.as_str() {
                "id" => {
                    if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                        let lit_int: LitInt = syn::parse2(quote! { #lit })?;
                        *resource_id = Some(lit_int.base10_parse()?);
                    }
                }
                "bounds" => {
                    // Parse [top, left, bottom, right]
                    if let Some(proc_macro2::TokenTree::Group(g)) = iter.next() {
                        let inner = g.stream();
                        let nums: Vec<i16> = parse_i16_array(&inner)?;
                        if nums.len() != 4 {
                            return Err(syn::Error::new(
                                g.span(),
                                "bounds requires exactly 4 values: [top, left, bottom, right]",
                            ));
                        }
                        *bounds = Some((nums[0], nums[1], nums[2], nums[3]));
                    }
                }
                "title" => {
                    if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                        let lit_str: LitStr = syn::parse2(quote! { #lit })?;
                        *title = Some(lit_str.value());
                    }
                }
                "proc" | "proc_id" => {
                    match iter.next() {
                        Some(proc_macro2::TokenTree::Literal(lit)) => {
                            let lit_int: LitInt = syn::parse2(quote! { #lit })?;
                            *proc_id = lit_int.base10_parse()?;
                        }
                        Some(proc_macro2::TokenTree::Ident(proc_name)) => {
                            // Parse symbolic name like "Document" or "ZoomDoc"
                            let name = proc_name.to_string();
                            *proc_id = parse_proc_name(&name).ok_or_else(|| {
                                syn::Error::new(
                                    proc_name.span(),
                                    format!(
                                        "Unknown window proc: {}. Expected Document, DBox, PlainDBox, AltDBox, NoGrowDoc, MovableDBox, ZoomDoc, ZoomNoGrow, or RDoc",
                                        name
                                    ),
                                )
                            })?;
                        }
                        _ => {}
                    }
                }
                "visible" => {
                    if let Some(proc_macro2::TokenTree::Ident(val)) = iter.next() {
                        *visible = val.to_string() == "true";
                    }
                }
                "go_away" | "close_box" => {
                    if let Some(proc_macro2::TokenTree::Ident(val)) = iter.next() {
                        *go_away = val.to_string() == "true";
                    }
                }
                "ref_con" => {
                    if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                        let lit_int: LitInt = syn::parse2(quote! { #lit })?;
                        *ref_con = lit_int.base10_parse()?;
                    }
                }
                _ => {
                    return Err(syn::Error::new(
                        ident.span(),
                        format!("Unknown window attribute: {}", name),
                    ));
                }
            }

            // Skip comma if present
            if let Some(proc_macro2::TokenTree::Punct(p)) = iter.peek() {
                if p.as_char() == ',' {
                    iter.next();
                }
            }
        }
    }

    Ok(())
}

/// Parse an array of i16 values from a token stream like "50, 50, 300, 400"
fn parse_i16_array(tokens: &proc_macro2::TokenStream) -> syn::Result<Vec<i16>> {
    let mut result = Vec::new();
    let mut iter = tokens.clone().into_iter();

    while let Some(token) = iter.next() {
        match token {
            proc_macro2::TokenTree::Literal(lit) => {
                let lit_int: LitInt = syn::parse2(quote! { #lit })?;
                result.push(lit_int.base10_parse()?);
            }
            proc_macro2::TokenTree::Punct(p) if p.as_char() == '-' => {
                // Handle negative numbers
                if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                    let lit_int: LitInt = syn::parse2(quote! { #lit })?;
                    let val: i16 = lit_int.base10_parse()?;
                    result.push(-val);
                }
            }
            proc_macro2::TokenTree::Punct(p) if p.as_char() == ',' => {
                // Skip commas
            }
            _ => {}
        }
    }

    Ok(result)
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

/// Generate WIND binary resource data.
///
/// WIND format:
/// - bounds (8 bytes): top, left, bottom, right (4 × i16, big-endian)
/// - procID (2 bytes): window definition procedure ID
/// - visible (2 bytes): 0 or 0xFFFF (-1 means visible)
/// - goAwayFlag (2 bytes): 0 or 0xFFFF
/// - refCon (4 bytes): reference constant
/// - title (Pascal string): length byte + characters
fn generate_wind_binary(window: &ParsedWindow) -> Vec<u8> {
    let mut data = Vec::new();

    // Bounds: top, left, bottom, right
    data.extend_from_slice(&window.bounds.0.to_be_bytes());
    data.extend_from_slice(&window.bounds.1.to_be_bytes());
    data.extend_from_slice(&window.bounds.2.to_be_bytes());
    data.extend_from_slice(&window.bounds.3.to_be_bytes());

    // procID
    data.extend_from_slice(&window.proc_id.to_be_bytes());

    // visible: 0xFFFF for true, 0x0000 for false
    let visible_val: i16 = if window.visible { -1 } else { 0 };
    data.extend_from_slice(&visible_val.to_be_bytes());

    // goAwayFlag: 0xFFFF for true, 0x0000 for false
    let go_away_val: i16 = if window.go_away { -1 } else { 0 };
    data.extend_from_slice(&go_away_val.to_be_bytes());

    // refCon
    data.extend_from_slice(&window.ref_con.to_be_bytes());

    // Title as Pascal string
    let title_bytes = string_to_macroman(&window.title);
    let len = title_bytes.len().min(255) as u8;
    data.push(len);
    data.extend_from_slice(&title_bytes[..len as usize]);

    data
}

/// Process the `#[window]` attribute macro.
pub fn process_window_enum(attr: WindowEnumAttr, item: ItemEnum) -> syn::Result<TokenStream> {
    let enum_name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;

    // Parse each variant to extract window definitions
    let mut windows = Vec::new();
    let mut next_id = attr.base_id;

    for variant in &item.variants {
        let parsed = parse_window_attrs(&variant.ident, &variant.attrs, next_id)?;

        if let Some(window) = parsed {
            // Register the WIND resource
            let binary_data = generate_wind_binary(&window);
            let const_name = format!(
                "{}_WIND",
                to_screaming_snake_case(&window.variant_ident.to_string())
            );
            if let Err(e) =
                registry::register_resource_binary("WIND", window.resource_id, &const_name, &binary_data)
            {
                eprintln!("Warning: Failed to register WIND resource: {}", e);
            }

            // Increment next_id for auto-assignment
            if let Some(id) = next_id {
                next_id = Some(id + 1);
            }

            windows.push(window);
        }
    }

    if windows.is_empty() {
        return Err(syn::Error::new_spanned(
            &item,
            "Window enum must have at least one variant with #[wind(...)] attribute",
        ));
    }

    // Generate resource_id() match arms
    let id_arms: Vec<_> = windows
        .iter()
        .map(|w| {
            let ident = &w.variant_ident;
            let id = w.resource_id;
            quote! {
                #enum_name::#ident => #id,
            }
        })
        .collect();

    // Generate constant declarations for each window
    let const_decls: Vec<_> = windows
        .iter()
        .map(|w| {
            let const_ident =
                format_ident!("{}", to_screaming_snake_case(&w.variant_ident.to_string()));
            let id = w.resource_id;
            quote! {
                #vis const #const_ident: ::mac_toolbox_rsrc::ResourceId<::mac_toolbox_rsrc::id::Window> =
                    ::mac_toolbox_rsrc::ResourceId::new(#id);
            }
        })
        .collect();

    // Strip #[wind(...)] and #[window(...)] from variant attributes for the output enum
    let variants: Vec<_> = item
        .variants
        .iter()
        .map(|v| {
            let mut v = v.clone();
            v.attrs
                .retain(|a| !a.path().is_ident("wind") && !a.path().is_ident("window"));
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
            /// Returns the WIND resource ID for this window.
            #[inline]
            pub fn resource_id(self) -> i16 {
                match self {
                    #(#id_arms)*
                }
            }
        }

        impl ::mac_toolbox_core::windows::WindowTemplate for #enum_name {
            #[inline]
            fn resource_id(self) -> i16 {
                self.resource_id()
            }
        }

        #(#const_decls)*
    })
}
