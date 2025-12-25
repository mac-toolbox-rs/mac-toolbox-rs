//! Resource fork generation for Classic Mac OS.
//!
//! This crate provides compile-time macros for defining Classic Mac OS resources
//! that get compiled into `.r` files (Apple Rez format).
//!
//! # Overview
//!
//! Classic Mac OS applications store resources (menus, dialogs, strings, icons, etc.)
//! in a separate "resource fork" of the file. This crate provides Rust-native syntax
//! for defining these resources at compile time.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_rsrc::*;
//!
//! #[resource(MENU, id = 128)]
//! const APPLE_MENU: MenuResource = menu! {
//!     title: "\x14",  // Apple menu mark
//!     items: [
//!         item!("About MyApp...", id: 1),
//!         separator!(),
//!     ]
//! };
//!
//! #[resource(MENU, id = 129)]
//! const FILE_MENU: MenuResource = menu! {
//!     title: "File",
//!     items: [
//!         item!("New", cmd: 'N'),
//!         item!("Open...", cmd: 'O'),
//!         separator!(),
//!         item!("Quit", cmd: 'Q'),
//!     ]
//! };
//!
//! #[resource(DITL, id = 128)]
//! const ABOUT_ITEMS: DialogItemList = dialog! {
//!     items: [
//!         static_text!(bounds: [10, 10, 200, 30], "MyApp version 1.0"),
//!         button!(bounds: [110, 40, 190, 60], "OK", default: true),
//!     ]
//! };
//!
//! #[resource(STR#, id = 128)]
//! const STRINGS: StringListResource = string_list!["Untitled", "Error"];
//! ```

#![no_std]

pub mod encoding;
pub mod id;
pub mod types;

// Re-export proc macros
pub use mac_toolbox_rsrc_macros::resource;

/// Define a menu resource from an enum with exhaustive matching.
///
/// This is the recommended way to define menus. Each variant represents a menu item,
/// and separators are added using the `#[separator]` attribute.
pub use mac_toolbox_rsrc_macros::menu as menu_rsrc;

/// Define a unified menu bar selection enum for exhaustive matching.
///
/// Wraps multiple menu enums into a single selection type for compile-time
/// exhaustive pattern matching over all menu items.
pub use mac_toolbox_rsrc_macros::menu_bar as menu_bar_rsrc;

/// Define typed dialog items from an enum.
///
/// Maps dialog item numbers to enum variants for type-safe dialog handling.
pub use mac_toolbox_rsrc_macros::dialog_items as dialog_items_rsrc;

/// Define a complete modal dialog with typed items.
///
/// Generates both DLOG/DITL resources and the typed enum for exhaustive matching.
pub use mac_toolbox_rsrc_macros::modal_dialog as modal_dialog_rsrc;

/// Define a complete alert with typed button responses.
///
/// Generates ALRT/DITL resources and provides exhaustive matching over button responses.
pub use mac_toolbox_rsrc_macros::alert as alert_rsrc;

/// Define a typed string list with runtime loading from STR# resource.
///
/// Strings are stored in the resource fork and loaded via `GetIndString` at runtime.
/// Only the resource ID and indices are compiled into the binary.
pub use mac_toolbox_rsrc_macros::string_list as string_list_rsrc;

/// Define window templates from WIND resources.
///
/// Each enum variant represents a window template with its bounds, title, and proc type.
/// Windows are created at runtime via `GetNewWindow`/`GetNewCWindow`.
pub use mac_toolbox_rsrc_macros::window as window_rsrc;

// Legacy aliases for backwards compatibility
#[doc(hidden)]
pub use mac_toolbox_rsrc_macros::menu;
#[doc(hidden)]
pub use mac_toolbox_rsrc_macros::menu_bar;
#[doc(hidden)]
pub use mac_toolbox_rsrc_macros::dialog_items;
#[doc(hidden)]
pub use mac_toolbox_rsrc_macros::modal_dialog;

// Re-export types for convenient use
pub use id::*;
pub use types::*;

/// Dialog/Alert positioning constants for System 7+.
///
/// These are appended as a 2-byte extension to ALRT/DLOG resources to enable
/// automatic positioning by the Dialog Manager. When using auto-positioning,
/// the bounds rectangle specifies dimensions only (top/left are ignored).
///
/// # Resource Format
///
/// For ALRT resources (extended format is 14 bytes instead of 12):
/// - Standard ALRT: 12 bytes (bounds, DITL ID, stages)
/// - Extended ALRT: 14 bytes (standard + 2-byte position code)
///
/// For DLOG resources:
/// - Position code is appended after the title Pascal string
///
/// # Example
///
/// ```rust,ignore
/// #[alert_rsrc(
///     id = 128,
///     bounds = [0, 0, 130, 360],  // Height and width only
///     style = Stop,
///     position = AlertPositionMainScreen,
/// )]
/// enum MyAlert { ... }
/// ```
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogPosition {
    /// Use explicit rectangle coordinates from the resource (no auto-centering).
    NoAutoCenter = 0x0000,
    /// Standard alert position: centered horizontally, 1/5 from top of main screen.
    /// This is the recommended position for alerts.
    #[default]
    AlertPositionMainScreen = 0x300A,
    /// Center both horizontally and vertically on main screen.
    CenterMainScreen = 0x280A,
    /// Position over the frontmost window.
    AlertPositionParentWindow = 0xB00A,
    /// Position on whichever screen contains the frontmost window.
    AlertPositionParentWindowScreen = 0x700A,
}

// ============================================================================
// Declarative Macros
// ============================================================================

/// Create a menu resource definition (legacy API).
///
/// **Note**: For new code, prefer the `#[menu_rsrc]` attribute macro instead,
/// which provides exhaustive matching via Rust's pattern matching.
///
/// # Example (Legacy API)
///
/// ```rust,ignore
/// const FILE_MENU: MenuResource = menu_def! {
///     title: "File",
///     items: [
///         item!("New", cmd: 'N'),
///         item!("Open...", cmd: 'O'),
///         separator!(),
///         item!("Quit", cmd: 'Q'),
///     ]
/// };
/// ```
///
/// # New API
///
/// ```rust,ignore
/// #[menu_rsrc(id = 129, title = "File")]
/// pub enum FileMenu {
///     #[item("New", cmd = 'N')]
///     New,
///     #[item("Open...", cmd = 'O')]
///     Open,
///     #[separator]
///     #[item("Quit", cmd = 'Q')]
///     Quit,
/// }
/// ```
#[macro_export]
macro_rules! menu_def {
    {
        title: $title:expr,
        items: [$($item:expr),* $(,)?]
    } => {
        $crate::types::MenuResource {
            title: $title,
            items: &[$($item),*],
            enabled_mask: 0x7FFF_FFFF,
        }
    };
    {
        title: $title:expr,
        items: [$($item:expr),* $(,)?],
        enabled: $mask:expr
    } => {
        $crate::types::MenuResource {
            title: $title,
            items: &[$($item),*],
            enabled_mask: $mask,
        }
    };
}

/// Create a menu item.
///
/// # Examples
///
/// ```rust,ignore
/// // Simple item
/// item!("About...")
///
/// // Item with command key
/// item!("New", cmd: 'N')
///
/// // Item with command key and style
/// item!("Bold", cmd: 'B', style: TextStyle::BOLD)
///
/// // Item with submenu
/// item!("Recent Files", submenu: 200)
/// ```
#[macro_export]
macro_rules! item {
    // Basic item with just text
    ($text:expr) => {
        $crate::types::MenuItem {
            text: $text,
            icon: 0,
            cmd_key: None,
            mark: None,
            style: $crate::types::TextStyle::PLAIN,
            submenu: 0,
        }
    };
    // Item with command key
    ($text:expr, cmd: $key:expr) => {
        $crate::types::MenuItem {
            text: $text,
            icon: 0,
            cmd_key: Some($key),
            mark: None,
            style: $crate::types::TextStyle::PLAIN,
            submenu: 0,
        }
    };
    // Item with command key and style
    ($text:expr, cmd: $key:expr, style: $style:expr) => {
        $crate::types::MenuItem {
            text: $text,
            icon: 0,
            cmd_key: Some($key),
            mark: None,
            style: $style,
            submenu: 0,
        }
    };
    // Item with submenu
    ($text:expr, submenu: $id:expr) => {
        $crate::types::MenuItem {
            text: $text,
            icon: 0,
            cmd_key: None,
            mark: None,
            style: $crate::types::TextStyle::PLAIN,
            submenu: $id,
        }
    };
    // Item with icon
    ($text:expr, icon: $icon:expr) => {
        $crate::types::MenuItem {
            text: $text,
            icon: $icon,
            cmd_key: None,
            mark: None,
            style: $crate::types::TextStyle::PLAIN,
            submenu: 0,
        }
    };
    // Item with mark
    ($text:expr, mark: $mark:expr) => {
        $crate::types::MenuItem {
            text: $text,
            icon: 0,
            cmd_key: None,
            mark: Some($mark),
            style: $crate::types::TextStyle::PLAIN,
            submenu: 0,
        }
    };
}

/// Create a menu separator.
#[macro_export]
macro_rules! separator {
    () => {
        $crate::types::MenuItem::SEPARATOR
    };
}

/// Create a menu bar resource (legacy API).
///
/// **Note**: For new code, prefer the `#[menu_bar_rsrc]` attribute macro instead,
/// which provides exhaustive matching via Rust's pattern matching.
///
/// # Example
///
/// ```rust,ignore
/// const MY_MBAR: MenuBarResource = mbar_def![128, 129, 130];
/// ```
#[macro_export]
macro_rules! mbar_def {
    [$($id:expr),* $(,)?] => {
        $crate::types::MenuBarResource {
            menus: &[$($id),*],
        }
    };
}

/// Create a dialog item list (DITL).
///
/// # Example
///
/// ```rust,ignore
/// const ABOUT_ITEMS: DialogItemList = dialog! {
///     items: [
///         static_text!(bounds: [10, 10, 200, 30], "Welcome!"),
///         button!(bounds: [110, 40, 190, 60], "OK"),
///     ]
/// };
/// ```
#[macro_export]
macro_rules! dialog {
    {
        items: [$($item:expr),* $(,)?]
    } => {
        $crate::types::DialogItemList {
            items: &[$($item),*],
        }
    };
}

/// Create a button dialog item.
///
/// # Examples
///
/// ```rust,ignore
/// button!(bounds: [10, 10, 30, 80], "OK")
/// button!(bounds: [10, 10, 30, 80], "OK", default: true)
/// button!(bounds: [10, 10, 30, 80], "Cancel", enabled: false)
/// ```
#[macro_export]
macro_rules! button {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr) => {
        $crate::types::DialogItem::Button {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: true,
        }
    };
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr, default: true) => {
        $crate::types::DialogItem::Button {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: true,
        }
    };
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr, enabled: $en:expr) => {
        $crate::types::DialogItem::Button {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: $en,
        }
    };
}

/// Create a static text dialog item.
///
/// # Example
///
/// ```rust,ignore
/// static_text!(bounds: [10, 10, 30, 200], "Hello, World!")
/// ```
#[macro_export]
macro_rules! static_text {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $text:expr) => {
        $crate::types::DialogItem::StaticText {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            text: $text,
        }
    };
}

/// Create an editable text dialog item.
///
/// # Example
///
/// ```rust,ignore
/// edit_text!(bounds: [10, 10, 30, 200], "")  // Empty text field
/// edit_text!(bounds: [10, 10, 30, 200], "Default value")
/// ```
#[macro_export]
macro_rules! edit_text {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $text:expr) => {
        $crate::types::DialogItem::EditText {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            text: $text,
        }
    };
}

/// Create a checkbox dialog item.
///
/// # Example
///
/// ```rust,ignore
/// checkbox!(bounds: [10, 10, 30, 150], "Enable feature")
/// ```
#[macro_export]
macro_rules! checkbox {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr) => {
        $crate::types::DialogItem::CheckBox {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: true,
        }
    };
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr, enabled: $en:expr) => {
        $crate::types::DialogItem::CheckBox {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: $en,
        }
    };
}

/// Create a radio button dialog item.
///
/// # Example
///
/// ```rust,ignore
/// radio!(bounds: [10, 10, 30, 150], "Option A")
/// ```
#[macro_export]
macro_rules! radio {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr) => {
        $crate::types::DialogItem::RadioButton {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: true,
        }
    };
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], $title:expr, enabled: $en:expr) => {
        $crate::types::DialogItem::RadioButton {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            enabled: $en,
        }
    };
}

/// Create an icon dialog item.
///
/// # Example
///
/// ```rust,ignore
/// icon!(bounds: [10, 10, 42, 42], id: 128)
/// ```
#[macro_export]
macro_rules! icon {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], id: $id:expr) => {
        $crate::types::DialogItem::Icon {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            icon_id: $id,
            enabled: false,
        }
    };
}

/// Create a picture dialog item.
///
/// # Example
///
/// ```rust,ignore
/// picture!(bounds: [10, 10, 110, 110], id: 128)
/// ```
#[macro_export]
macro_rules! picture {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], id: $id:expr) => {
        $crate::types::DialogItem::Picture {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            pict_id: $id,
            enabled: false,
        }
    };
}

/// Create a user item (for custom drawing).
///
/// # Example
///
/// ```rust,ignore
/// user_item!(bounds: [10, 10, 110, 110])
/// ```
#[macro_export]
macro_rules! user_item {
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr]) => {
        $crate::types::DialogItem::UserItem {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            enabled: false,
        }
    };
    (bounds: [$t:expr, $l:expr, $b:expr, $r:expr], enabled: $en:expr) => {
        $crate::types::DialogItem::UserItem {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            enabled: $en,
        }
    };
}

/// Create a string list resource (STR#).
///
/// # Example
///
/// ```rust,ignore
/// const STRINGS: StringListResource = string_list![
///     "Untitled",
///     "Save changes?",
///     "An error occurred.",
/// ];
/// ```
#[macro_export]
macro_rules! string_list {
    [$($string:expr),* $(,)?] => {
        $crate::types::StringListResource {
            strings: &[$($string),*],
        }
    };
}

/// Create a window resource.
///
/// # Example
///
/// ```rust,ignore
/// const MAIN_WINDOW: WindowResource = window! {
///     bounds: [50, 50, 300, 500],
///     title: "My Window",
///     proc_id: WindowProc::Document,
///     visible: true,
///     go_away: true,
/// };
/// ```
#[macro_export]
macro_rules! window {
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        title: $title:expr,
        proc_id: $proc:expr,
        visible: $vis:expr,
        go_away: $go:expr $(,)?
    } => {
        $crate::types::WindowResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            proc_id: $proc,
            visible: $vis,
            go_away: $go,
            ref_con: 0,
        }
    };
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        title: $title:expr,
        proc_id: $proc:expr,
        visible: $vis:expr,
        go_away: $go:expr,
        ref_con: $rc:expr $(,)?
    } => {
        $crate::types::WindowResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            proc_id: $proc,
            visible: $vis,
            go_away: $go,
            ref_con: $rc,
        }
    };
}

/// Create a dialog resource (DLOG).
///
/// # Examples
///
/// ```rust,ignore
/// // Using a type-safe DITL reference (recommended)
/// #[resource(DITL, id = 256)]
/// const ABOUT_ITEMS: DialogItemList = dialog! { ... };
///
/// #[resource(DLOG, id = 256)]
/// const ABOUT_DIALOG: DialogResource = dlog! {
///     bounds: [100, 100, 250, 400],
///     title: "About",
///     proc_id: 1,  // dBoxProc
///     visible: true,
///     go_away: false,
///     ditl: ABOUT_ITEMS,  // Type-safe reference to DITL
/// };
///
/// // Or using a raw ID (legacy)
/// const OTHER_DIALOG: DialogResource = dlog! {
///     bounds: [100, 100, 250, 400],
///     title: "Other",
///     proc_id: 1,
///     visible: true,
///     go_away: false,
///     ditl_id: 128,
/// };
/// ```
#[macro_export]
macro_rules! dlog {
    // Type-safe DITL reference (recommended)
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        title: $title:expr,
        proc_id: $proc:expr,
        visible: $vis:expr,
        go_away: $go:expr,
        ditl: $ditl:ident $(,)?
    } => {
        $crate::types::DialogResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            proc_id: $proc,
            visible: $vis,
            go_away: $go,
            ditl_id: $ditl.get(),
            ref_con: 0,
        }
    };
    // Raw ID (legacy, for backwards compatibility)
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        title: $title:expr,
        proc_id: $proc:expr,
        visible: $vis:expr,
        go_away: $go:expr,
        ditl_id: $ditl:expr $(,)?
    } => {
        $crate::types::DialogResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            title: $title,
            proc_id: $proc,
            visible: $vis,
            go_away: $go,
            ditl_id: $ditl,
            ref_con: 0,
        }
    };
}

/// Create an alert resource (ALRT).
///
/// # Examples
///
/// ```rust,ignore
/// // Using a type-safe DITL reference (recommended)
/// #[resource(DITL, id = 128)]
/// const ERROR_ITEMS: DialogItemList = dialog! { ... };
///
/// #[resource(ALRT, id = 128)]
/// const ERROR_ALERT: AlertResource = alert! {
///     bounds: [100, 100, 200, 400],
///     ditl: ERROR_ITEMS,
/// };
///
/// // Or using a raw ID (legacy)
/// const OTHER_ALERT: AlertResource = alert! {
///     bounds: [100, 100, 200, 400],
///     ditl_id: 128,
/// };
/// ```
#[macro_export]
macro_rules! alert {
    // Type-safe DITL reference (recommended)
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        ditl: $ditl:ident $(,)?
    } => {
        $crate::types::AlertResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            ditl_id: $ditl.get(),
            stages: $crate::types::AlertStages::DEFAULT,
        }
    };
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        ditl: $ditl:ident,
        stages: $stages:expr $(,)?
    } => {
        $crate::types::AlertResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            ditl_id: $ditl.get(),
            stages: $stages,
        }
    };
    // Raw ID (legacy, for backwards compatibility)
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        ditl_id: $ditl:expr $(,)?
    } => {
        $crate::types::AlertResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            ditl_id: $ditl,
            stages: $crate::types::AlertStages::DEFAULT,
        }
    };
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        ditl_id: $ditl:expr,
        stages: $stages:expr $(,)?
    } => {
        $crate::types::AlertResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            ditl_id: $ditl,
            stages: $stages,
        }
    };
}

/// Create a version resource (vers).
///
/// # Example
///
/// ```rust,ignore
/// const APP_VERSION: VersionResource = version! {
///     major: 1,
///     minor: 0,
///     patch: 0,
///     stage: ReleaseStage::Release,
///     short: "1.0",
///     long: "1.0, Mac OS PowerPC Application",
/// };
/// ```
#[macro_export]
macro_rules! version {
    {
        major: $maj:expr,
        minor: $min:expr,
        patch: $patch:expr,
        stage: $stage:expr,
        short: $short:expr,
        long: $long:expr $(,)?
    } => {
        $crate::types::VersionResource {
            major: $maj,
            minor: $min,
            patch: $patch,
            stage: $stage,
            non_release: 0,
            region: 0,
            short_string: $short,
            long_string: $long,
        }
    };
    {
        major: $maj:expr,
        minor: $min:expr,
        patch: $patch:expr,
        stage: $stage:expr,
        non_release: $nr:expr,
        region: $reg:expr,
        short: $short:expr,
        long: $long:expr $(,)?
    } => {
        $crate::types::VersionResource {
            major: $maj,
            minor: $min,
            patch: $patch,
            stage: $stage,
            non_release: $nr,
            region: $reg,
            short_string: $short,
            long_string: $long,
        }
    };
}

/// Create a control resource (CNTL).
///
/// This is primarily used for popup menu controls, which require resource-based
/// creation via `GetNewControl` rather than programmatic `NewControl`.
///
/// # Example
///
/// ```rust,ignore
/// // Popup menu control - uses the ColorPopup menu (ID 200)
/// #[resource(CNTL, id = 128)]
/// const COLOR_POPUP_CNTL: ControlResource = control! {
///     bounds: [180, 300, 200, 460],
///     value: 1,                          // Initial selection (1-based)
///     visible: true,
///     max: 0,                            // Title width (0 = variable)
///     min: 200,                          // Menu resource ID
///     proc_id: 1008,                     // popupMenuProc
///     ref_con: 0x00C80000,               // (menu_id << 16) = (200 << 16)
///     title: "Color:",                   // Popup title
/// };
/// ```
///
/// # Popup Menu Details
///
/// For popup menu controls (proc_id = 1008):
/// - `value`: Initially selected menu item (1-based)
/// - `min`: Menu resource ID (the MENU resource to display)
/// - `max`: Title width in pixels (0 for variable width based on title)
/// - `ref_con`: Usually `(menu_id << 16)`, but can include style flags
/// - `title`: Text displayed to the left of the popup triangle
#[macro_export]
macro_rules! control {
    {
        bounds: [$t:expr, $l:expr, $b:expr, $r:expr],
        value: $val:expr,
        visible: $vis:expr,
        max: $max:expr,
        min: $min:expr,
        proc_id: $proc:expr,
        ref_con: $refcon:expr,
        title: $title:expr $(,)?
    } => {
        $crate::types::ControlResource {
            bounds: $crate::types::Rect::new($t, $l, $b, $r),
            value: $val,
            visible: $vis,
            max: $max,
            min: $min,
            proc_id: $proc,
            ref_con: $refcon,
            title: $title,
        }
    };
}
