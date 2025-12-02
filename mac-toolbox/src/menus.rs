//! Menu Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Menu Manager functions.
//! Note: Menu Manager initialization is handled by [`crate::app::MacApp`].
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::app::{Application, EventContext};
//! use mac_toolbox::menus::MenuSelection;
//!
//! // Define your menu item enums
//! #[derive(Clone, Copy)]
//! enum FileItem { New, Open, Quit }
//!
//! impl Application for MyApp {
//!     fn started(&mut self, ctx: &mut EventContext) {
//!         let menus = ctx.menu_bar();
//!         menus.append(FILE_MENU);  // FILE_MENU is a ResourceId<Menu>
//!         menus.draw();
//!     }
//!
//!     fn menu_command(&mut self, sel: MenuSelection, _ctx: &mut EventContext) {
//!         if let Some(item) = sel.as_item::<FileItem>() {
//!             match item {
//!                 FileItem::Quit => self.running = false,
//!                 _ => {}
//!             }
//!         }
//!     }
//! }
//! ```

use crate::sys;
use mac_toolbox_rsrc::id::{Menu as MenuMarker, ResourceId};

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
    /// Load a menu from a type-safe resource ID.
    ///
    /// Returns `None` if the resource could not be found.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // FILE_MENU is ResourceId<Menu> from #[resource(MENU, id = 129)]
    /// let file_menu = Menu::from_resource(FILE_MENU).expect("Missing File menu resource");
    /// ```
    #[inline]
    pub fn from_resource(id: ResourceId<MenuMarker>) -> Option<Self> {
        let handle = unsafe { sys::GetMenu(id.get()) };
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


// ============================================================================
// MenuBar - Type-safe menu bar handle
// ============================================================================

/// A handle to the menu bar for type-safe menu operations.
///
/// Obtain an instance via [`EventContext::menu_bar()`](crate::app::EventContext::menu_bar).
///
/// # Example
///
/// ```rust,ignore
/// fn started(&mut self, ctx: &mut EventContext) {
///     let menus = ctx.menu_bar();
///     menus.append(APPLE_MENU);
///     menus.append(FILE_MENU);
///     menus.append(EDIT_MENU);
///     menus.draw();
/// }
/// ```
pub struct MenuBar;

impl MenuBar {
    /// Create a new MenuBar handle.
    ///
    /// Typically obtained via `EventContext::menu_bar()` rather than directly.
    #[inline]
    pub(crate) fn new() -> Self {
        Self
    }

    /// Append a menu to the end of the menu bar.
    ///
    /// Returns the loaded Menu if successful, or `None` if the resource
    /// could not be found.
    #[inline]
    pub fn append(&self, menu_id: ResourceId<MenuMarker>) -> Option<Menu> {
        let menu = Menu::from_resource(menu_id)?;
        unsafe { sys::InsertMenu(menu.handle, 0) };
        Some(menu)
    }

    /// Insert a menu before another menu.
    ///
    /// The `menu_id` is inserted before the menu with `before` ID.
    #[inline]
    pub fn insert_before(
        &self,
        menu_id: ResourceId<MenuMarker>,
        before: ResourceId<MenuMarker>,
    ) -> Option<Menu> {
        let menu = Menu::from_resource(menu_id)?;
        unsafe { sys::InsertMenu(menu.handle, before.get()) };
        Some(menu)
    }

    /// Draw the menu bar to reflect any changes.
    #[inline]
    pub fn draw(&self) {
        unsafe { sys::DrawMenuBar() };
    }

    /// Unhighlight all menu titles.
    ///
    /// Call this after handling a menu selection.
    #[inline]
    pub fn unhighlight(&self) {
        unsafe { sys::HiliteMenu(0) };
    }

    /// Highlight a specific menu title.
    #[inline]
    pub fn highlight(&self, menu_id: ResourceId<MenuMarker>) {
        unsafe { sys::HiliteMenu(menu_id.get()) };
    }
}

// ============================================================================
// MenuItemLookup - Trait for type-safe menu item enums
// ============================================================================

/// Trait for converting between menu item positions and typed enum variants.
///
/// This trait is implemented automatically by the `#[resource(MENU, ...)]` macro
/// for user-defined enums associated with menu items.
///
/// # Example
///
/// The macro generates this implementation:
///
/// ```rust,ignore
/// #[derive(Clone, Copy)]
/// enum FileItem { New, Open, Close, Quit }
///
/// #[resource(MENU, id = 129)]
/// const FILE_MENU: MenuResource = menu! {
///     title: "File",
///     items: [
///         item!("New", cmd: 'N') => FileItem::New,
///         item!("Open...", cmd: 'O') => FileItem::Open,
///         separator!(),
///         item!("Close", cmd: 'W') => FileItem::Close,
///         separator!(),
///         item!("Quit", cmd: 'Q') => FileItem::Quit,
///     ]
/// };
///
/// // Generated implementation:
/// impl MenuItemLookup for FileItem {
///     const MENU_ID: i16 = 129;
///     fn from_item_position(pos: i16) -> Option<Self> { ... }
///     fn to_item_position(self) -> i16 { ... }
/// }
/// ```
pub trait MenuItemLookup: Sized + Copy {
    /// The menu resource ID this enum is associated with.
    const MENU_ID: i16;

    /// Convert a 1-based menu item position to an enum variant.
    ///
    /// Returns `None` if the position doesn't correspond to a variant
    /// (e.g., it's a separator).
    fn from_item_position(pos: i16) -> Option<Self>;

    /// Convert an enum variant to its 1-based menu item position.
    fn to_item_position(self) -> i16;
}

impl MenuSelection {
    /// Try to interpret this selection as a typed menu item.
    ///
    /// Returns `Some(variant)` if the menu ID matches and the item position
    /// corresponds to a variant in the enum. Returns `None` otherwise.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn menu_command(&mut self, sel: MenuSelection, _ctx: &mut EventContext) {
    ///     if let Some(item) = sel.as_item::<FileItem>() {
    ///         match item {
    ///             FileItem::New => self.new_document(),
    ///             FileItem::Open => self.open_document(),
    ///             FileItem::Close => self.close_document(),
    ///             FileItem::Quit => self.running = false,
    ///         }
    ///     } else if let Some(item) = sel.as_item::<EditItem>() {
    ///         // Handle edit menu...
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn as_item<T: MenuItemLookup>(&self) -> Option<T> {
        if self.menu_id == T::MENU_ID {
            T::from_item_position(self.item)
        } else {
            None
        }
    }
}

// ============================================================================
// RawMenuSelection - Low-level menu selection for exhaustive matching
// ============================================================================

/// Raw menu selection from the Menu Manager.
///
/// This struct is used with the [`MenuHandler`] trait to enable compile-time
/// exhaustive matching of menu items. The `#[menu_bar]` macro generates a
/// `from_raw()` method on your selection enum that converts this to typed variants.
///
/// # Example
///
/// ```rust,ignore
/// // The #[menu_bar] macro generates:
/// impl MenuSelection {
///     pub fn from_raw(raw: RawMenuSelection) -> Option<Self> {
///         if raw.menu_id == FileMenu::MENU_ID {
///             FileMenu::from_item_position(raw.item).map(MenuSelection::File)
///         } else {
///             None
///         }
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawMenuSelection {
    /// The ID of the menu that was selected.
    pub menu_id: i16,
    /// The item number within the menu (1-based).
    pub item: i16,
}

impl RawMenuSelection {
    /// Parse the result of MenuSelect into a raw selection.
    ///
    /// Returns `None` if no menu was selected (menu_id is 0).
    #[inline]
    pub fn from_menu_select(result: i32) -> Option<Self> {
        let menu_id = (result >> 16) as i16;
        let item = (result & 0xFFFF) as i16;
        if menu_id == 0 {
            None
        } else {
            Some(Self { menu_id, item })
        }
    }
}

// ============================================================================
// MenuHandler - Trait for exhaustive menu handling
// ============================================================================

/// Trait for applications that handle menus via exhaustive matching.
///
/// This trait enables compile-time verification that all menu items are handled.
/// The associated `Selection` type is generated by the `#[menu_bar]` macro and
/// wraps all menu enums, ensuring exhaustive matching.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::app::EventContext;
/// use mac_toolbox::menus::MenuHandler;
///
/// #[menu_bar]
/// pub enum MenuSelection {
///     Apple(AppleMenu),
///     File(FileMenu),
///     Edit(EditMenu),
/// }
///
/// struct MyApp { running: bool }
///
/// impl MenuHandler for MyApp {
///     type Selection = MenuSelection;
///
///     fn handle_menu(&mut self, sel: MenuSelection, ctx: &mut EventContext) {
///         match sel {
///             MenuSelection::Apple(item) => match item {
///                 AppleMenu::About => { /* show about dialog */ }
///                 AppleMenu::_DAs => {}
///             },
///             MenuSelection::File(item) => match item {
///                 FileMenu::New => { /* new document */ }
///                 FileMenu::Open => { /* open document */ }
///                 FileMenu::Close => { /* close document */ }
///                 FileMenu::Quit => self.running = false,
///             },
///             MenuSelection::Edit(item) => match item {
///                 // Compiler ERROR if any variant is missing!
///                 EditMenu::Undo => { /* undo */ }
///                 EditMenu::Cut => { /* cut */ }
///                 EditMenu::Copy => { /* copy */ }
///                 EditMenu::Paste => { /* paste */ }
///                 EditMenu::Clear => { /* clear */ }
///                 EditMenu::SelectAll => { /* select all */ }
///             },
///         }
///     }
/// }
/// ```
pub trait MenuHandler {
    /// The unified selection enum generated by `#[menu_bar]`.
    type Selection;

    /// Handle a menu selection with exhaustive matching.
    ///
    /// This method is called by the event loop when the user selects a menu item.
    fn handle_menu(&mut self, selection: Self::Selection, ctx: &mut crate::app::EventContext);
}

/// Trait for types that can be constructed from a raw menu selection.
///
/// This trait is automatically implemented by the `#[menu_bar]` macro on the
/// unified selection enum.
pub trait FromRawMenuSelection: Sized {
    /// Convert a raw menu selection to the typed selection enum.
    ///
    /// Returns `None` if the menu ID doesn't match any known menu.
    fn from_raw(raw: RawMenuSelection) -> Option<Self>;
}

/// Default implementation for applications without menus.
///
/// This allows `Application<()>` for apps that don't use the menu system.
impl FromRawMenuSelection for () {
    fn from_raw(_raw: RawMenuSelection) -> Option<Self> {
        None
    }
}

// ============================================================================
// MenuBarSetup - Trait for menu bar initialization
// ============================================================================

/// Trait for setting up the menu bar from a unified selection type.
///
/// This trait is automatically implemented by the `#[menu_bar]` macro on the
/// unified selection enum. It provides a way to load and install all menus
/// defined in the menu bar.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::menus::MenuBarSetup;
///
/// // In your Application::started():
/// fn started(&mut self, ctx: &mut EventContext) {
///     ctx.setup_menu_bar::<MenuSelection>();
///     // ... create windows, etc.
/// }
/// ```
pub trait MenuBarSetup {
    /// Load and install all menus for this menu bar.
    ///
    /// This method is called by `EventContext::setup_menu_bar()` to set up
    /// the menu bar. It loads each menu resource and appends it to the menu bar.
    fn setup(menu_bar: &MenuBar);
}

/// Default implementation for applications without menus.
impl MenuBarSetup for () {
    fn setup(_menu_bar: &MenuBar) {
        // No menus to set up
    }
}
