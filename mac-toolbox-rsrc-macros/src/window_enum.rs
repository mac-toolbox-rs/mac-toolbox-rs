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
use crate::encode;
use crate::registry::{self, ResMeta};

/// Arguments to the `#[window]` attribute at the enum level.
/// Can be empty, or contain base_id for auto-assigning IDs.
pub struct WindowEnumAttr {
    pub base_id: Option<i16>,
    /// For every window of the enum (a name is given per window).
    pub meta: ResMeta,
}

impl Parse for WindowEnumAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut base_id = None;
        let mut meta = ResMeta::default();

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            match ident.to_string().as_str() {
                "base_id" => {
                    let lit: LitInt = input.parse()?;
                    base_id = Some(lit.base10_parse()?);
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

        Ok(WindowEnumAttr { base_id, meta })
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
    /// Where System 7 and later place the window (0: at its bounds)
    position: u16,
    /// The resource's name
    name: Option<String>,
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
    let mut position = encode::position::NO_AUTO_CENTER;
    let mut name = None;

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
                    &mut position,
                    &mut name,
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
        position,
        name,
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
    position: &mut u16,
    res_name: &mut Option<String>,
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
                            *proc_id = encode::window_proc_by_name(&name).ok_or_else(|| {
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
                "position" => {
                    if let Some(proc_macro2::TokenTree::Ident(pos)) = iter.next() {
                        *position = encode::position::by_name(&pos.to_string()).ok_or_else(|| {
                            syn::Error::new(pos.span(), format!("Unknown position: {}", pos))
                        })?;
                    }
                }
                "name" => {
                    if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                        let lit_str: LitStr = syn::parse2(quote! { #lit })?;
                        *res_name = Some(lit_str.value());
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
            // The WIND resource
            let meta = ResMeta { name: window.name.clone(), attrs: attr.meta.attrs };
            let data = encode::Window {
                bounds: [window.bounds.0, window.bounds.1, window.bounds.2, window.bounds.3],
                proc_id: window.proc_id,
                visible: window.visible,
                go_away: window.go_away,
                ref_con: window.ref_con as u32,
                title: window.title.clone(),
                position: window.position,
            };
            encode::wind(&data)
                .and_then(|data| registry::define("WIND", window.resource_id, &meta, &data, Vec::new()))
                .map_err(|e| syn::Error::new_spanned(&variant.ident, e))?;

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
