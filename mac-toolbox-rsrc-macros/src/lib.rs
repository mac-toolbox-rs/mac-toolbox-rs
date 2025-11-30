//! Procedural macros for Classic Mac OS resource fork generation.
//!
//! This crate provides the `#[resource]` attribute macro that transforms
//! const definitions into type-safe resource IDs and generates Rez output
//! for resource fork compilation.

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, Ident, ItemConst, LitInt, Token};

mod parsers;
mod registry;
mod rez_emitter;

/// Arguments to the `#[resource]` attribute.
struct ResourceAttr {
    /// Resource type (e.g., MENU, DITL, STR#)
    res_type: Ident,
    /// Resource ID
    id: i16,
}

impl Parse for ResourceAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // Parse: MENU, id = 128
        // or: STR#, id = 128 (we accept STRn as an alias)
        let res_type: Ident = input.parse()?;
        input.parse::<Token![,]>()?;

        // Parse: id = 128
        let id_ident: Ident = input.parse()?;
        if id_ident != "id" {
            return Err(syn::Error::new_spanned(id_ident, "expected 'id'"));
        }
        input.parse::<Token![=]>()?;
        let id_lit: LitInt = input.parse()?;
        let id: i16 = id_lit.base10_parse()?;

        Ok(ResourceAttr { res_type, id })
    }
}

/// Mark a const as a resource and register it for .r file generation.
///
/// This attribute macro:
/// 1. Transforms the const value into a type-safe `ResourceId<T>`
/// 2. Generates Rez format output for the resource data
/// 3. Registers the resource in a file-based registry for collection
///
/// # Syntax
///
/// ```rust,ignore
/// #[resource(TYPE, id = ID)]
/// const NAME: ResourceType = macro! { ... };
/// ```
///
/// # Supported Resource Types
///
/// | Attribute Type | Const Type | Marker Type |
/// |---------------|------------|-------------|
/// | `MENU` | `MenuResource` | `Menu` |
/// | `MBAR` | `MenuBarResource` | `MenuBar` |
/// | `WIND` | `WindowResource` | `Window` |
/// | `DLOG` | `DialogResource` | `Dialog` |
/// | `DITL` | `DialogItemList` | `DialogItems` |
/// | `ALRT` | `AlertResource` | `Alert` |
/// | `STRn` / `STR#` | `StringListResource` | `StringList` |
/// | `vers` | `VersionResource` | `Version` |
/// | `ICON` | `IconResource` | `Icon` |
/// | `ICNn` / `ICN#` | `IconMaskResource` | `IconMask` |
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
///
/// #[resource(MENU, id = 128)]
/// const APPLE_MENU: MenuResource = menu! {
///     title: "\x14",
///     items: [
///         item!("About MyApp..."),
///         separator!(),
///     ]
/// };
///
/// fn main() {
///     // APPLE_MENU is now a ResourceId<Menu> with value 128
///     let id: ResourceId<Menu> = APPLE_MENU;
///     assert_eq!(id.get(), 128);
/// }
/// ```
#[proc_macro_attribute]
pub fn resource(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as ResourceAttr);
    let item_const = parse_macro_input!(item as ItemConst);

    let const_name = &item_const.ident;
    let vis = &item_const.vis;
    let const_expr = &item_const.expr;

    let res_type_str = attr_args.res_type.to_string();
    let res_id = attr_args.id;

    // Map resource type to marker type
    let (marker_type, type_code) = match res_type_str.as_str() {
        "MENU" => (quote!(::mac_toolbox_rsrc::id::Menu), "MENU"),
        "MBAR" => (quote!(::mac_toolbox_rsrc::id::MenuBar), "MBAR"),
        "WIND" => (quote!(::mac_toolbox_rsrc::id::Window), "WIND"),
        "DLOG" => (quote!(::mac_toolbox_rsrc::id::Dialog), "DLOG"),
        "DITL" => (quote!(::mac_toolbox_rsrc::id::DialogItems), "DITL"),
        "ALRT" => (quote!(::mac_toolbox_rsrc::id::Alert), "ALRT"),
        "STRn" | "STR" => (quote!(::mac_toolbox_rsrc::id::StringList), "STR#"),
        "vers" => (quote!(::mac_toolbox_rsrc::id::Version), "vers"),
        "ICON" => (quote!(::mac_toolbox_rsrc::id::Icon), "ICON"),
        "ICNn" | "ICN" => (quote!(::mac_toolbox_rsrc::id::IconMask), "ICN#"),
        "icl8" => (quote!(::mac_toolbox_rsrc::id::IconColor8), "icl8"),
        "icsn" | "ics" => (quote!(::mac_toolbox_rsrc::id::SmallIcon), "ics#"),
        _ => {
            return syn::Error::new_spanned(
                &attr_args.res_type,
                format!("Unknown resource type: {}. Supported: MENU, MBAR, WIND, DLOG, DITL, ALRT, STRn, vers, ICON, ICNn, icl8, icsn", res_type_str)
            ).to_compile_error().into();
        }
    };

    // Generate Rez output from the expression
    let rez_output = match rez_emitter::generate_rez(type_code, res_id, const_expr) {
        Ok(rez) => rez,
        Err(e) => {
            return syn::Error::new_spanned(const_expr, e)
                .to_compile_error()
                .into();
        }
    };

    // Write to registry (for build.rs to collect)
    if let Err(e) =
        registry::register_resource(type_code, res_id, const_name.to_string(), &rez_output)
    {
        // Non-fatal: just emit a warning via the generated code
        eprintln!("Warning: Failed to register resource: {}", e);
    }

    // Generate the output:
    // - A const with the ResourceId type
    // - A hidden const with the Rez output (for debugging/inspection)
    let rez_const_name = quote::format_ident!("__{}_REZ", const_name);

    let output = quote! {
        /// Resource ID for this resource.
        #vis const #const_name: ::mac_toolbox_rsrc::ResourceId<#marker_type> =
            ::mac_toolbox_rsrc::ResourceId::new(#res_id);

        #[doc(hidden)]
        #[allow(dead_code)]
        const #rez_const_name: &str = #rez_output;
    };

    output.into()
}
