//! Menu Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Menu Manager functions.
//! Note: Menu Manager initialization is handled by [`crate::app::MacApp`].
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::menus::{Menu, draw_menu_bar, menu_select, hilite_menu};
//!
//! // Load menus from resources
//! let apple_menu = Menu::from_resource(128).unwrap();
//! let file_menu = Menu::from_resource(129).unwrap();
//!
//! // Install in the menu bar
//! apple_menu.insert(0);  // 0 means append to end
//! file_menu.insert(0);
//!
//! // Draw the menu bar
//! draw_menu_bar();
//!
//! // Handle menu clicks in event loop
//! if let Some(sel) = menu_select(click_point) {
//!     match (sel.menu_id, sel.item) {
//!         (129, 4) => quit(),  // File > Quit
//!         _ => {}
//!     }
//!     hilite_menu(0);  // Unhighlight after handling
//! }
//! ```

use crate::quickdraw::Point;
use crate::sys;

/// A menu loaded from a resource.
///
/// This is a non-owning wrapper around a `MenuRef`. The menu is owned by
/// the Menu Manager and should not be disposed by the caller after inserting
/// it into the menu bar.
#[derive(Clone, Copy, Debug)]
pub struct Menu {
    handle: sys::MenuRef,
}

impl Menu {
    /// Load a menu from a resource ID.
    ///
    /// Returns `None` if the resource could not be found.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let file_menu = Menu::from_resource(129).expect("Missing File menu resource");
    /// ```
    #[inline]
    pub fn from_resource(id: i16) -> Option<Self> {
        let handle = unsafe { sys::GetMenu(id) };
        if handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    /// Create a Menu wrapper from a raw MenuRef.
    ///
    /// # Safety
    ///
    /// The caller must ensure the handle is valid and will remain valid
    /// for the lifetime of this wrapper.
    #[inline]
    pub unsafe fn from_raw(handle: sys::MenuRef) -> Self {
        Self { handle }
    }

    /// Get the raw MenuRef handle.
    #[inline]
    pub fn as_raw(&self) -> sys::MenuRef {
        self.handle
    }

    /// Insert this menu into the menu bar.
    ///
    /// # Arguments
    ///
    /// * `before_id` - The ID of the menu to insert before. Use 0 to append
    ///   to the end of the menu bar.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Insert menus in order (they appear left-to-right)
    /// apple_menu.insert(0);
    /// file_menu.insert(0);
    /// edit_menu.insert(0);
    /// ```
    #[inline]
    pub fn insert(&self, before_id: i16) {
        unsafe { sys::InsertMenu(self.handle, before_id) };
    }

    /// Get the menu ID.
    #[inline]
    pub fn id(&self) -> i16 {
        // Safety: The handle is valid as guaranteed by construction.
        // MenuRef -> MenuHandle -> MenuPtr -> MenuInfo
        unsafe { (**self.handle).menuID }
    }
}

/// Result of MenuSelect - identifies the selected menu and item.
///
/// When the user selects a menu item, MenuSelect returns a packed value
/// with the menu ID in the high word and item number in the low word.
/// This struct provides convenient access to both values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSelection {
    /// The ID of the menu that was selected.
    pub menu_id: i16,
    /// The item number within the menu (1-based).
    pub item: i16,
}

impl MenuSelection {
    /// Parse the result of MenuSelect into menu ID and item number.
    ///
    /// Returns `None` if no menu was selected (menu_id is 0).
    #[inline]
    pub fn from_raw(result: i32) -> Option<Self> {
        let menu_id = (result >> 16) as i16;
        let item = (result & 0xFFFF) as i16;
        if menu_id == 0 {
            None
        } else {
            Some(Self { menu_id, item })
        }
    }
}

/// Handle a click in the menu bar area.
///
/// Call this when `find_window` returns `WindowPart::MenuBar`. This function
/// tracks the mouse through the menus and returns the selection when the
/// user releases the mouse button.
///
/// Returns `None` if the user released without selecting an item.
///
/// # Example
///
/// ```rust,ignore
/// match event.find_window() {
///     WindowPart::MenuBar => {
///         if let Some(sel) = menu_select(event.where_global()) {
///             handle_menu_selection(sel.menu_id, sel.item);
///         }
///         hilite_menu(0);  // Always unhighlight after handling
///     }
///     // ...
/// }
/// ```
#[inline]
pub fn menu_select(point: Point) -> Option<MenuSelection> {
    let result = unsafe { sys::MenuSelect(point.to_sys()) };
    MenuSelection::from_raw(result as i32)
}

/// Redraw the menu bar.
///
/// Call this after making changes to the menu bar, such as inserting or
/// deleting menus, to update the display.
#[inline]
pub fn draw_menu_bar() {
    unsafe { sys::DrawMenuBar() };
}

/// Highlight or unhighlight a menu title.
///
/// After processing a menu selection, call `hilite_menu(0)` to unhighlight
/// the currently highlighted menu title.
///
/// # Arguments
///
/// * `menu_id` - The ID of the menu to highlight, or 0 to unhighlight all.
#[inline]
pub fn hilite_menu(menu_id: i16) {
    unsafe { sys::HiliteMenu(menu_id) };
}
