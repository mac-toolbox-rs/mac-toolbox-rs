//! Procedural macros for Classic Mac OS resource fork generation.
//!
//! This crate provides the `#[resource]` attribute macro that transforms
//! const definitions into type-safe resource IDs and generates binary
//! resource data for macpak to compile into resource forks.

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{parse_macro_input, Ident, ItemConst, LitInt, Token};

mod alert_enum;
mod binary_emitter;
mod dialog_enum;
mod dialog_full_enum;
mod encode;
mod macroman;
mod menu_bar_enum;
mod menu_enum;
mod registry;
#[allow(dead_code)]
mod root;
mod string_list_enum;
mod window_enum;

/// Arguments to the `#[resource]` attribute.
struct ResourceAttr {
    /// Resource type (e.g., MENU, DITL, STR#)
    res_type: Ident,
    /// Resource ID
    id: i16,
    /// The resource's name and attributes
    meta: registry::ResMeta,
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
        let negative = input.parse::<Option<Token![-]>>()?.is_some();
        let id_lit: LitInt = input.parse()?;
        let id: i16 = id_lit.base10_parse()?;
        let id = if negative { -id } else { id };

        // Then: name = "...", purgeable = true, ...
        let mut meta = registry::ResMeta::default();
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            if !meta.parse_value(&key, input)? {
                return Err(syn::Error::new_spanned(
                    &key,
                    format!("Unknown attribute: {}. Expected {}", key, registry::ResMeta::KEYS),
                ));
            }
        }

        Ok(ResourceAttr { res_type, id, meta })
    }
}

/// Mark a const as a resource.
///
/// This attribute macro:
/// 1. Transforms the const value into a type-safe `ResourceId<T>`
/// 2. Generates the resource's binary data
/// 3. Puts the data in the compiled code, in a static the link step collects
///    into the application's resource fork (see `registry.rs`)
///
/// # Syntax
///
/// ```rust,ignore
/// #[resource(TYPE, id = ID)]
/// const NAME: ResourceType = macro! { ... };
///
/// // With a name and attributes in the resource fork
/// #[resource(WIND, id = 128, name = "Main window", purgeable = true)]
/// const MAIN: WindowResource = window! { ... };
/// ```
///
/// `name` is the resource's name (for `GetNamedResource`); `purgeable`,
/// `preload`, `locked`, `protected` and `sys_heap` are its attributes. The
/// enum macros (`#[menu_rsrc]` and the others) take the same keys.
///
/// The value is read by this macro, not compiled: numbers, strings and
/// rectangles are literals. An ID may be any constant expression, and a
/// dialog or alert names its item list by the constant of the `DITL`
/// (`ditl: ABOUT_ITEMS`), in this crate or another, before or after it.
/// A field the type does not have is an error.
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
/// | `icl8` | `IconColor8Resource` | `IconColor8` |
/// | `icl4` | `IconColor4Resource` | `IconColor4` |
/// | `icsn` / `ics#` | `SmallIconResource` | `SmallIcon` |
/// | `ics8` | `SmallIconColor8Resource` | `SmallIconColor8` |
/// | `ics4` | `SmallIconColor4Resource` | `SmallIconColor4` |
/// | `BNDL` | `BundleResource` | `Bundle` |
/// | `CNTL` | `ControlResource` | `Control` |
///
/// An icon can also come from a file with the resource's bytes, which has to
/// be as long as the type is: `= include_bytes!("large.icl8")`. A `BNDL`
/// brings the `FREF`s and the signature resource it needs with it.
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
        "icl4" => (quote!(::mac_toolbox_rsrc::id::IconColor4), "icl4"),
        "ics8" => (quote!(::mac_toolbox_rsrc::id::SmallIconColor8), "ics8"),
        "ics4" => (quote!(::mac_toolbox_rsrc::id::SmallIconColor4), "ics4"),
        "BNDL" => (quote!(::mac_toolbox_rsrc::id::Bundle), "BNDL"),
        "icsn" | "ics" => (quote!(::mac_toolbox_rsrc::id::SmallIcon), "ics#"),
        "CNTL" => (quote!(::mac_toolbox_rsrc::id::Control), "CNTL"),
        _ => {
            return syn::Error::new_spanned(
                &attr_args.res_type,
                format!("Unknown resource type: {}. Supported: MENU, MBAR, WIND, DLOG, DITL, ALRT, STRn, vers, ICON, ICNn, icl8, icl4, icsn, ics8, ics4, BNDL, CNTL", res_type_str)
            ).to_compile_error().into();
        }
    };

    // The resource's bytes, from the expression. They go into the output
    // below, in a static.
    let defined = binary_emitter::generate_binary(type_code, res_id, const_expr).and_then(|encoded| {
        for (kind, id, data) in encoded.more {
            registry::define(&kind, id, &registry::ResMeta::default(), &data, Vec::new())?;
        }
        registry::define(type_code, res_id, &attr_args.meta, &encoded.data, encoded.patches)
    });
    if let Err(e) = defined {
        return failed(syn::Error::new_spanned(const_expr, e));
    }

    // Generate MenuItemLookup impl for MENU resources with enum variants
    let menu_lookup_impl = if type_code == "MENU" {
        generate_menu_item_lookup(res_id, const_expr)
    } else {
        None
    };

    // Generate the output:
    // - A const with the ResourceId type
    // - For MENU: optionally a MenuItemLookup impl if variants are specified
    let output = if let Some(lookup_impl) = menu_lookup_impl {
        quote! {
            /// Resource ID for this resource.
            #vis const #const_name: ::mac_toolbox_rsrc::ResourceId<#marker_type> =
                ::mac_toolbox_rsrc::ResourceId::new(#res_id);

            #lookup_impl
        }
    } else {
        quote! {
            /// Resource ID for this resource.
            #vis const #const_name: ::mac_toolbox_rsrc::ResourceId<#marker_type> =
                ::mac_toolbox_rsrc::ResourceId::new(#res_id);
        }
    };

    with_resources(output)
}

/// A macro's output, with the resources it defined (see `registry`).
fn with_resources(tokens: proc_macro2::TokenStream) -> TokenStream {
    let embedded = registry::take_embedded();
    quote!(#tokens #embedded).into()
}

/// A macro's error. Resources it defined before failing are dropped.
fn failed(error: syn::Error) -> TokenStream {
    let _ = registry::take_embedded();
    error.to_compile_error().into()
}

/// Generate a `MenuItemLookup` impl for a menu with enum variant associations.
///
/// Returns `None` if no items have enum variants specified.
fn generate_menu_item_lookup(menu_id: i16, expr: &syn::Expr) -> Option<proc_macro2::TokenStream> {
    // Extract menu items with their enum variants
    let items = match binary_emitter::extract_menu_items_from_macro(expr) {
        Ok(items) => items,
        Err(_) => return None,
    };

    // Collect items that have enum variants, tracking their 1-based positions
    let mut variant_mappings: Vec<(i16, String)> = Vec::new();
    let mut position: i16 = 1;

    for item in &items {
        if let Some(variant) = &item.enum_variant {
            variant_mappings.push((position, variant.clone()));
        }
        position += 1;
    }

    // No variants specified - don't generate impl
    if variant_mappings.is_empty() {
        return None;
    }

    // Extract the enum type from the first variant (e.g., "FileItem" from "FileItem::New")
    let first_variant = &variant_mappings[0].1;
    let enum_type = first_variant
        .split("::")
        .next()
        .expect("variant should have :: separator");

    // Convert enum_type to an identifier
    let enum_ident: proc_macro2::TokenStream = enum_type.parse().ok()?;

    // Generate match arms for from_item_position
    let from_arms: Vec<proc_macro2::TokenStream> = variant_mappings
        .iter()
        .filter_map(|(pos, variant)| {
            let variant_path: proc_macro2::TokenStream = variant.parse().ok()?;
            Some(quote! {
                #pos => ::core::option::Option::Some(#variant_path),
            })
        })
        .collect();

    // Generate match arms for to_item_position
    let to_arms: Vec<proc_macro2::TokenStream> = variant_mappings
        .iter()
        .filter_map(|(pos, variant)| {
            let variant_path: proc_macro2::TokenStream = variant.parse().ok()?;
            Some(quote! {
                #variant_path => #pos,
            })
        })
        .collect();

    Some(quote! {
        impl ::mac_toolbox_core::menus::MenuItemLookup for #enum_ident {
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
    })
}

/// Define a menu resource from an enum.
///
/// This attribute macro transforms an enum into a type-safe menu definition.
/// Each variant represents a menu item, and separators are added using the
/// `#[separator]` attribute on a variant (meaning "separator BEFORE this item").
///
/// # Generated Code
///
/// The macro generates:
/// 1. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives (if not present)
/// 2. A `MENU_ID` associated constant on the enum
/// 3. A `MenuItemLookup` impl for converting between positions and variants
/// 4. A `ENUM_NAME` constant of type `ResourceId<Menu>` (e.g., `FILE_MENU`)
/// 5. Binary MENU resource data registered with macpak
///
/// # Syntax
///
/// ```rust,ignore
/// #[menu_rsrc(id = 129, title = "File")]
/// pub enum FileMenu {
///     #[item("New", cmd = 'N')]
///     New,
///     #[item("Open...", cmd = 'O')]
///     Open,
///     #[separator]  // Separator inserted BEFORE Close
///     #[item("Close", cmd = 'W')]
///     Close,
///     #[separator]  // Separator inserted BEFORE Quit
///     #[item("Quit", cmd = 'Q')]
///     Quit,
/// }
/// ```
///
/// # Attributes
///
/// - `#[menu_rsrc(id = N, title = "...")]` - Required. Specifies the menu resource ID and title.
/// - `#[item("text")]` - Required on each variant. Specifies the menu item text.
/// - `#[item("text", cmd = 'X')]` - Optional command key equivalent.
/// - `#[separator]` - Optional. Adds a separator line BEFORE this menu item.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
///
/// #[menu_rsrc(id = 128, title = "\x14")]  // Apple logo character
/// pub enum AppleMenu {
///     #[item("About MyApp...")]
///     About,
///     #[separator]  // Separator before the DA placeholder
///     #[item("")]   // Placeholder for DAs (required for trailing separator)
///     _DAs,
/// }
///
/// // The macro generates:
/// // - AppleMenu enum with derives
/// // - AppleMenu::MENU_ID = 128
/// // - impl MenuItemLookup for AppleMenu
/// // - const APPLE_MENU: ResourceId<Menu> = ResourceId::new(128)
/// ```
#[proc_macro_attribute]
pub fn menu(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as menu_enum::MenuAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match menu_enum::process_menu_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

/// Define a unified menu selection enum for exhaustive matching.
///
/// This attribute macro transforms an enum into a unified menu selection type
/// that provides compile-time exhaustive matching over all menu items.
///
/// # Generated Code
///
/// The macro generates:
/// 1. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives (if not present)
/// 2. A `FromRawMenuSelection` impl for converting raw selections to typed variants
/// 3. A `MenuBarSetup` impl for loading menus via `ctx.setup_menu_bar::<T>()`
///
/// # Syntax
///
/// ```rust,ignore
/// #[menu_bar_rsrc]
/// pub enum MenuSelection {
///     Apple(AppleMenu),
///     File(FileMenu),
///     Edit(EditMenu),
/// }
/// ```
///
/// Each variant must:
/// - Be a tuple variant with exactly one field
/// - Wrap a type that was defined with `#[menu_rsrc]`
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
/// use mac_toolbox_core::app::{Application, EventContext};
/// use mac_toolbox_core::events::DefaultBehaviorResult;
/// use mac_toolbox_core::menus::FromRawMenuSelection;
///
/// // Define menu enums with #[menu_rsrc]
/// #[menu_rsrc(id = 128, title = "\x14")]
/// pub enum AppleMenu {
///     #[item("About...")]
///     About,
/// }
///
/// #[menu_rsrc(id = 129, title = "File")]
/// pub enum FileMenu {
///     #[item("Quit", cmd = 'Q')]
///     Quit,
/// }
///
/// // Define unified selection enum
/// #[menu_bar_rsrc]
/// pub enum MenuSelection {
///     Apple(AppleMenu),
///     File(FileMenu),
/// }
///
/// impl Application for MyApp {
///     fn started(&mut self, ctx: &mut EventContext) {
///         // Set up menus via the context
///         ctx.setup_menu_bar::<MenuSelection>();
///     }
///
///     fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
///         match event.find_window().default_behavior(&event, &ctx.drag_bounds()) {
///             DefaultBehaviorResult::MenuSelected(raw) => {
///                 if let Some(sel) = MenuSelection::from_raw(raw) {
///                     self.handle_menu(sel);
///                 }
///             }
///             // ... handle other results
///         }
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn menu_bar(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as menu_bar_enum::MenuBarAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match menu_bar_enum::process_menu_bar_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

/// Define typed dialog items from an enum.
///
/// This attribute macro transforms an enum into a type-safe dialog item definition.
/// Each variant represents a dialog item (button, etc.) with its 1-based item number.
///
/// # Generated Code
///
/// The macro generates:
/// 1. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives (if not present)
/// 2. A `DIALOG_ID` associated constant on the enum
/// 3. A `DialogItems` impl for converting item numbers to variants
///
/// # Syntax
///
/// ```rust,ignore
/// #[dialog_items_rsrc(id = 256)]
/// pub enum AboutDialogItem {
///     #[button(1)]
///     Ok,
/// }
/// ```
///
/// # Attributes
///
/// - `#[dialog_items_rsrc(id = N)]` - Required. Specifies the DLOG resource ID.
/// - `#[button(N)]` - Required on each variant. Specifies the 1-based item number.
/// - `#[item(N)]` - Alias for `#[button(N)]` for non-button items.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
/// use mac_toolbox_core::dialogs::DialogItems;
///
/// #[dialog_items_rsrc(id = 256)]
/// pub enum AboutDialogItem {
///     #[button(1)]
///     Ok,
/// }
///
/// #[dialog_items_rsrc(id = 200)]
/// pub enum SaveDialogItem {
///     #[button(1)]
///     Save,
///     #[button(2)]
///     DontSave,
///     #[button(3)]
///     Cancel,
/// }
///
/// // Usage in menu_command:
/// fn menu_command(&mut self, sel: MenuSelection, ctx: &mut EventContext) {
///     match sel {
///         MenuSelection::Apple(AppleMenu::About) => {
///             match ctx.modal_dialog::<AboutDialogItem>() {
///                 Some(AboutDialogItem::Ok) => { /* dismissed */ }
///                 None => { /* dialog failed */ }
///             }
///         }
///         // ...
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn dialog_items(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as dialog_enum::DialogAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match dialog_enum::process_dialog_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

/// Define a complete modal dialog with typed items from an enum.
///
/// This attribute macro transforms an enum into a complete dialog definition,
/// generating both the DLOG/DITL resources and the typed enum for exhaustive matching.
///
/// # Generated Code
///
/// The macro generates:
/// 1. DITL (dialog item list) binary resource
/// 2. DLOG (dialog) binary resource
/// 3. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives
/// 4. A `DIALOG_ID` associated constant on the enum
/// 5. A `DialogItems` impl for converting item numbers to variants
///
/// # Syntax
///
/// ```rust,ignore
/// #[modal_dialog_rsrc(
///     id = 256,
///     bounds = [100, 180, 241, 460],
///     title = "About My App",
///     items = [
///         static_text(bounds = [30, 52, 47, 191], "Version 2.0"),
///         static_text(bounds = [10, 52, 26, 191], "My App"),
///         user_item(bounds = [12, 10, 44, 42]),
///     ]
/// )]
/// enum AboutDialog {
///     #[button(bounds = [110, 120, 130, 178], text = "OK")]
///     Ok,
/// }
/// ```
///
/// # Attributes
///
/// ## On the enum
/// - `id = N` - Required. The DLOG/DITL resource ID.
/// - `bounds = [top, left, bottom, right]` - Required. Dialog window bounds.
/// - `title = "..."` - Optional. Dialog window title.
/// - `proc_id = N` - Optional. Dialog proc ID (default: 1 = dBoxProc).
/// - `visible = bool` - Optional. Initially visible (default: true).
/// - `go_away = bool` - Optional. Has close box (default: false).
/// - `items = [...]` - Optional. Non-clickable items (static text, icons, etc.).
///
/// ## On variants
/// - `#[button(bounds = [...], text = "...")]` - Required. Defines a button item.
///
/// ## Item types for `items = [...]`
/// - `static_text(bounds = [...], "text")` - Static text label
/// - `user_item(bounds = [...])` - User-drawn item
/// - `edit_text(bounds = [...], "default")` - Editable text field
/// - `icon(bounds = [...])` - Icon item
/// - `picture(bounds = [...])` - Picture item
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
///
/// #[modal_dialog_rsrc(
///     id = 256,
///     bounds = [100, 180, 241, 460],
///     title = "About Menu Bar Demo",
///     items = [
///         static_text(bounds = [30, 52, 47, 191], "Version 2.0"),
///         static_text(bounds = [10, 52, 26, 191], "Menu Bar Demo"),
///         user_item(bounds = [12, 10, 44, 42]),
///         static_text(bounds = [60, 10, 96, 270], "A Rust application for Mac OS 9"),
///     ]
/// )]
/// enum AboutDialog {
///     #[button(bounds = [110, 120, 130, 178], text = "OK")]
///     Ok,
/// }
///
/// // Usage:
/// match ctx.modal_dialog::<AboutDialog>() {
///     Some(AboutDialog::Ok) => { /* dismissed */ }
///     None => { /* dialog failed */ }
/// }
/// ```
#[proc_macro_attribute]
pub fn modal_dialog(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as dialog_full_enum::DialogFullAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match dialog_full_enum::process_dialog_full_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

/// Define a complete modal alert with typed items from an enum.
///
/// This attribute macro is similar to [`modal_dialog`] but generates an
/// ALRT resource instead of a DLOG resource. Alerts are simpler dialogs
/// typically used for displaying messages with OK/Cancel buttons.
///
/// # Generated Code
///
/// The macro generates:
/// 1. DITL (dialog item list) binary resource
/// 2. ALRT (alert) binary resource
/// 3. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives
/// 4. An `ALERT_ID` associated constant on the enum
/// 5. An `AlertItems` impl for converting item numbers to variants
///
/// # Syntax
///
/// ```rust,ignore
/// #[alert_rsrc(
///     id = 128,
///     bounds = [100, 150, 200, 400],
///     style = Note,  // Note, Caution, Stop, or Plain
///     items = [
///         static_text(bounds = [10, 50, 60, 240], "Save changes before closing?"),
///     ]
/// )]
/// enum SaveAlert {
///     #[button(bounds = [70, 20, 90, 80], text = "Save")]
///     Save,
///     #[button(bounds = [70, 90, 90, 160], text = "Don't Save")]
///     DontSave,
///     #[button(bounds = [70, 170, 90, 240], text = "Cancel")]
///     Cancel,
/// }
/// ```
///
/// # Attributes
///
/// ## On the enum
/// - `id = N` - Required. The ALRT/DITL resource ID.
/// - `bounds = [top, left, bottom, right]` - Required. Alert window bounds.
/// - `style = Style` - Optional. Alert style: `Stop`, `Note`, `Caution`, or `Plain` (default: Note).
/// - `items = [...]` - Optional. Non-clickable items (static text, icons, etc.).
///
/// ## On variants
/// - `#[button(bounds = [...], text = "...")]` - Required. Defines a button item.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
///
/// #[alert_rsrc(
///     id = 128,
///     bounds = [100, 150, 200, 400],
///     style = Note,
///     items = [
///         static_text(bounds = [10, 50, 60, 240], "Save changes before closing?"),
///     ]
/// )]
/// enum SaveAlert {
///     #[button(bounds = [70, 20, 90, 80], text = "Save")]
///     Save,
///     #[button(bounds = [70, 90, 90, 160], text = "Don't Save")]
///     DontSave,
///     #[button(bounds = [70, 170, 90, 240], text = "Cancel")]
///     Cancel,
/// }
///
/// // Usage via EventContext:
/// match ctx.note_alert::<SaveAlert>() {
///     Some(SaveAlert::Save) => { /* save and close */ }
///     Some(SaveAlert::DontSave) => { /* close without saving */ }
///     Some(SaveAlert::Cancel) => { /* cancel close */ }
///     None => { /* unexpected item */ }
/// }
/// ```
#[proc_macro_attribute]
pub fn alert(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as alert_enum::AlertAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match alert_enum::process_alert_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

/// Define a typed string list from an enum.
///
/// This attribute macro transforms an enum into a type-safe interface to a STR# resource.
/// Each variant represents a string that is stored in the resource fork and loaded at runtime.
///
/// **Important**: Strings are NOT embedded in the binary - they are stored in the STR# resource
/// and loaded via `GetIndString` at runtime. Only the resource ID and string indices are compiled
/// into the code.
///
/// # Generated Code
///
/// The macro generates:
/// 1. STR# (string list) binary resource
/// 2. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives
/// 3. `RESOURCE_ID` associated constant
/// 4. `index(&self) -> i16` method returning 1-based string index
/// 5. `load_into(&self, buf: &mut Pstr255) -> &pstr` method to load string into caller-provided buffer
/// 6. `StringListItem` trait impl
/// 7. A constant `ENUM_NAME: ResourceId<StringList>`
///
/// # Syntax
///
/// ```rust,ignore
/// #[string_list_rsrc(id = 128)]
/// enum ErrorStrings {
///     #[string("File not found")]
///     FileNotFound,
///     #[string("Permission denied")]
///     PermissionDenied,
///     #[string("Disk is full")]
///     DiskFull,
/// }
/// ```
///
/// # Attributes
///
/// - `id = N` - Required. The STR# resource ID.
/// - `#[string("text")]` - Required on each variant. The string text.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_rsrc::*;
/// use mac_toolbox_core::Pstr255;
///
/// #[string_list_rsrc(id = 128)]
/// enum ErrorStrings {
///     #[string("File not found")]
///     FileNotFound,
///     #[string("Permission denied")]
///     PermissionDenied,
/// }
///
/// // Load string into a caller-provided buffer
/// let mut buf = Pstr255::new();
/// let msg = ErrorStrings::FileNotFound.load_into(&mut buf);
/// port.draw_string(msg);
///
/// // Reuse the buffer for multiple strings
/// ErrorStrings::PermissionDenied.load_into(&mut buf);
/// port.draw_string(&buf);
///
/// // Get the 1-based index for manual GetIndString calls
/// let idx = ErrorStrings::FileNotFound.index(); // Returns 1
/// ```
#[proc_macro_attribute]
pub fn string_list(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as string_list_enum::StringListAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match string_list_enum::process_string_list_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

/// Define window templates from an enum.
///
/// This attribute macro transforms an enum into a type-safe interface for creating
/// windows from WIND resources. Each variant represents a window template.
///
/// # Generated Code
///
/// The macro generates:
/// 1. WIND (window template) binary resource for each variant
/// 2. The enum with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` derives
/// 3. `resource_id(&self) -> i16` method returning the WIND resource ID
/// 4. `WindowTemplate` trait impl with `create()` and `create_bw()` methods
/// 5. Constants `VARIANT_NAME: ResourceId<Window>` for each variant
///
/// # Syntax
///
/// ```rust,ignore
/// #[window_rsrc(base_id = 128)]
/// enum AppWindows {
///     #[wind(bounds = [50, 50, 300, 400], title = "Main Window")]
///     Main,
///     #[wind(bounds = [100, 100, 250, 350], title = "Settings", proc = NoGrowDoc)]
///     Settings,
/// }
/// ```
///
/// # Enum-level Attributes
///
/// - `base_id = N` - Optional. Base resource ID; variants get IDs N, N+1, etc.
///
/// # Variant Attributes
///
/// - `id = N` - Resource ID for this window (overrides base_id).
/// - `bounds = [top, left, bottom, right]` - Required. Window bounds.
/// - `title = "..."` - Window title (defaults to variant name).
/// - `proc = ProcType` or `proc_id = N` - Window proc ID. Symbolic names:
///   `Document`, `DBox`, `PlainDBox`, `AltDBox`, `NoGrowDoc`, `MovableDBox`,
///   `ZoomDoc`, `ZoomNoGrow`, `RDoc`. Default: `Document` (0).
/// - `visible = bool` - Initially visible (default: true).
/// - `go_away = bool` or `close_box = bool` - Has close box (default: true).
/// - `ref_con = N` - Reference constant (default: 0).
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_core::windows::WindowTemplate;
/// use mac_toolbox_rsrc::*;
///
/// #[window_rsrc(base_id = 128)]
/// enum AppWindows {
///     #[wind(bounds = [50, 50, 350, 500], title = "Document")]
///     Main,
///     #[wind(
///         id = 200,  // Override base_id
///         bounds = [100, 100, 200, 300],
///         title = "Preferences",
///         proc = MovableDBox,
///         go_away = false
///     )]
///     Preferences,
/// }
///
/// // Create a color window from the template (returns owned Window)
/// if let Some(window) = AppWindows::Main.create() {
///     window.show();
///     // window is automatically disposed when dropped
/// }
///
/// // Or create a B&W window (returns owned BWWindow)
/// if let Some(bw_window) = AppWindows::Main.create_bw() {
///     bw_window.show();
/// }
///
/// // Access the resource ID
/// let id = AppWindows::Main.resource_id();  // Returns 128
///
/// // Use the generated constants
/// let main_id: ResourceId<Window> = MAIN;  // = 128
/// ```
#[proc_macro_attribute]
pub fn window(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr_args = parse_macro_input!(attr as window_enum::WindowEnumAttr);
    let item_enum = parse_macro_input!(item as syn::ItemEnum);

    match window_enum::process_window_enum(attr_args, item_enum) {
        Ok(tokens) => with_resources(tokens),
        Err(e) => failed(e),
    }
}

// ============================================================================
// Entry points for the `mac-toolbox` facade
// ============================================================================

/// Each attribute above again, for a program that depends on the `mac-toolbox`
/// facade alone: the same macro, with its paths rewritten to the facade's
/// (see `root.rs`). An optional first argument `crate = <path>` names the
/// facade when the dependency is renamed. The facade re-exports these under
/// the ordinary names; they are not for use by name.
macro_rules! facade_attributes {
    ($($facade:ident => $legacy:ident),* $(,)?) => {$(
        #[doc(hidden)]
        #[proc_macro_attribute]
        pub fn $facade(attr: TokenStream, item: TokenStream) -> TokenStream {
            root::facade_attribute(attr.into(), item.into(), |_, attr, item| {
                $legacy(attr.into(), item.into()).into()
            })
            .into()
        }
    )*};
}

facade_attributes! {
    __facade_resource => resource,
    __facade_menu => menu,
    __facade_menu_bar => menu_bar,
    __facade_dialog_items => dialog_items,
    __facade_modal_dialog => modal_dialog,
    __facade_alert => alert,
    __facade_string_list => string_list,
    __facade_window => window,
}
