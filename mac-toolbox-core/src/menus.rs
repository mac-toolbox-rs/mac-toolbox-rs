//! Menu Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Menu Manager functions.
//! Note: Menu Manager initialization is handled by [`mac_toolbox_app::MacApp`].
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
    /// Returns `None` if the resource could not be found, or the heap has no
    /// room for the menu and its `MDEF` (the Menu Manager does not check:
    /// `GetMenu` measures the menu with the `MDEF`), or in the low-space
    /// state (`mem::low_space`).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // FILE_MENU is ResourceId<Menu> from #[resource(MENU, id = 129)]
    /// let file_menu = Menu::from_resource(FILE_MENU).expect("Missing File menu resource");
    /// ```
    #[inline]
    pub fn from_resource(id: ResourceId<MenuMarker>) -> Option<Self> {
        crate::main_thread::assert_main("menus::Menu::from_resource");
        let handle = load_menu(id.get());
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
    ///
    /// `false`, and nothing inserted, when the heap has no room for the
    /// menu list to grow (or in the low-space state).
    #[inline]
    pub fn insert(&self, before_id: i16) -> bool {
        insert_menu(self.handle, before_id)
    }

    /// Add this menu to the menu list without putting it in the menu bar, as
    /// a pop-up menu or a submenu needs before it is used.
    ///
    /// ```rust,ignore
    /// // The menu a pop-up control shows
    /// if let Some(colors) = Menu::from_resource(COLOR_MENU) {
    ///     colors.insert_as_popup();
    /// }
    /// ```
    ///
    /// `false`, and nothing inserted, when the heap has no room for it.
    #[inline]
    pub fn insert_as_popup(&self) -> bool {
        insert_menu(self.handle, -1)
    }

    /// The number of items in the menu.
    #[inline]
    pub fn item_count(&self) -> i16 {
        unsafe { sys::CountMItems(self.handle) }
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
/// Obtain an instance via [`EventContext::menu_bar()`](mac_toolbox_app::EventContext::menu_bar).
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
pub struct MenuBar(crate::main_thread::MainThreadOnly);

impl MenuBar {
    /// Create a new MenuBar handle.
    ///
    /// Typically obtained via `EventContext::menu_bar()` rather than directly.
    #[inline]
    pub fn new() -> Self {
        crate::main_thread::assert_main("menus::MenuBar::new");
        Self(crate::main_thread::MainThreadOnly)
    }

    /// Append a menu to the end of the menu bar.
    ///
    /// Returns the loaded Menu if successful, or `None` if the resource
    /// could not be found or there is no room for it (see
    /// [`Menu::from_resource`]).
    #[inline]
    pub fn append(&self, menu_id: ResourceId<MenuMarker>) -> Option<Menu> {
        let menu = Menu::from_resource(menu_id)?;
        insert_menu(menu.handle, 0).then_some(menu)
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
        insert_menu(menu.handle, before.get()).then_some(menu)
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
/// This struct enables compile-time exhaustive matching of menu items.
/// The `#[menu_bar]` macro generates a `from_raw()` method on your
/// selection enum that converts this to typed variants.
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

// ============================================================================
// Item text, and a menu of the menu bar by its ID
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
mod interop_impls {
    use super::*;

    impl MenuBar {
        /// A menu that is in the menu bar (or in the menu list, as a pop-up), by
        /// its ID: `None` when there is none.
        #[inline]
        pub fn menu(&self, menu_id: ResourceId<MenuMarker>) -> Option<Menu> {
            let handle = unsafe { sys::GetMenuHandle(menu_id.get()) };
            // A purged one (a purgeable `MENU` the program's file put in the
            // menu bar) is not given out.
            if handle.is_null() || unsafe { (*handle).is_null() } {
                None
            } else {
                Some(Menu { handle })
            }
        }
    }

    impl Menu {
        /// Sets the text of item `item` (1 is the first). Text from Rust becomes a
        /// Pascal string first, on the main thread: `Pstr255::try_from(text)`.
        /// The text is taken as it is (`(`, `;` and the other characters that
        /// `AppendMenu` reads as an item's properties are plain text here). An
        /// empty text is set as one space: the Menu Manager's items must not
        /// have an empty text. `false`, and the text unchanged, when the heap
        /// has no room for it (the menu grows and is measured again with its
        /// `MDEF`), or in the low-space state.
        #[inline]
        pub fn set_item_text(&self, item: i16, text: &crate::strings::pstr) -> bool {
            const SPACE: [u8; 2] = [1, b' '];
            if !menu_room(text.len() + 64) {
                return false;
            }
            let text = if text.is_empty() { SPACE.as_ptr() } else { text.as_ptr() };
            unsafe { sys::SetMenuItemText(self.handle, item, text) };
            true
        }

        /// The text of item `item` (1 is the first); for Rust's side,
        /// `String::from(&*menu.item_text(1))` (feature `std`).
        #[inline]
        pub fn item_text(&self, item: i16) -> crate::strings::Pstr255 {
            let mut text = crate::strings::Pstr255::new();
            unsafe { sys::GetMenuItemText(self.handle, item, text.as_mut_ptr()) };
            text
        }
    }
}

// ============================================================================
// Menu tracking for a program's own event loop (at the end).
// ============================================================================

/// Tracks a click in the menu bar until the button is released
/// (`MenuSelect`); the menu and item chosen, or `None`. The chosen menu's
/// title stays highlighted until [`MenuBar::unhighlight`].
#[inline]
pub fn menu_select(start: crate::quickdraw::Point) -> Option<MenuSelection> {
    crate::main_thread::assert_main("menus::menu_select");
    MenuSelection::from_raw(unsafe { sys::MenuSelect(start.to_sys()) })
}

/// The menu item that has the Command-key equivalent `key` (`MenuKey`), or
/// `None`. The menu's title is highlighted as for [`menu_select`].
#[inline]
pub fn menu_key(key: u8) -> Option<MenuSelection> {
    crate::main_thread::assert_main("menus::menu_key");
    MenuSelection::from_raw(unsafe { sys::MenuKey(key as i16) })
}

impl Menu {
    /// Adds the names of every resource of a type as items (`AddResMenu`):
    /// `*b"DRVR"` for the desk accessories of the Apple menu. `false`, and
    /// nothing added, when the heap has no room for the names (32 bytes and
    /// the item's 5 for each resource of the type), or in the low-space
    /// state.
    #[inline]
    pub fn add_resource_names(&self, res_type: [u8; 4]) -> bool {
        let count = unsafe { sys::CountResources(u32::from_be_bytes(res_type)) }.max(0) as usize;
        if !menu_room(count * 37 + 64) {
            return false;
        }
        unsafe { sys::AppendResMenu(self.handle, u32::from_be_bytes(res_type)) };
        true
    }
}

/// Whether the Menu Manager can grow a menu by `bytes` and measure it again:
/// the bytes and the standard `MDEF` 0 (loaded when it is not in memory),
/// with the memory reserve in place (`mem::has_room_for`).
#[inline]
fn menu_room(bytes: usize) -> bool {
    crate::mem::has_room_for(bytes, 1, &[(u32::from_be_bytes(*b"MDEF"), 0)])
}

/// `GetMenu` after a room check: the `MENU` resource, its handle, and the
/// `MDEF` that measures it (`GetMenu` does not check its allocations).
/// Null when there is no room or no such menu.
///
/// The menu's handle is the `MENU` resource's, which the Resource Manager
/// may purge (a purgeable `MENU`) or dispose of (its file closed), while a
/// `Menu` is `Copy` and the Menu Manager keeps the handle in the menu list:
/// seen in Snow (2026-12-19), a purged one read through and drawn gave
/// system error 84, one of a closed document was read and drawn from freed
/// memory. So it is made unpurgeable, and one from a file other than the
/// program's own and the System (a `ResFile`, which can be closed) is
/// detached from its file (`DetachResource`): it is then the program's, as
/// a menu from `NewMenu`, and stays until the program ends.
#[inline]
pub(crate) fn load_menu(id: i16) -> sys::MenuRef {
    if !crate::mem::has_room_for(256, 2, &[(u32::from_be_bytes(*b"MENU"), id), (u32::from_be_bytes(*b"MDEF"), 0)]) {
        return core::ptr::null_mut();
    }
    let menu = crate::mem::program_alloc(core::ptr::null_mut(), || unsafe { sys::GetMenu(id) });
    if !menu.is_null() {
        unsafe {
            let handle = menu as sys::Handle;
            sys::HNoPurge(handle);
            let file = sys::HomeResFile(handle);
            if file > 0 && file != sys::LMGetSysMap() && file != sys::LMGetCurApRefNum() {
                sys::DetachResource(handle);
            }
        }
    }
    menu
}

/// `InsertMenu` after a room check (the menu list grows by 6 bytes).
#[inline]
pub(crate) fn insert_menu(menu: sys::MenuRef, before: i16) -> bool {
    if !crate::mem::has_room(64) {
        return false;
    }
    unsafe { sys::InsertMenu(menu, before) };
    true
}

mod enable_impls {
    use super::*;

    impl Menu {
        /// Enable or dim item `item` (1 is the first; 0 is the whole menu,
        /// whose title changes at the next [`MenuBar::draw`]). A dimmed item
        /// cannot be chosen, by the mouse or by its Command key.
        #[inline]
        pub fn set_enabled(&self, item: i16, enabled: bool) {
            // Safety: a menu in the menu list; the calls set a bit in its record.
            unsafe {
                if enabled {
                    sys::EnableItem(self.as_raw(), item as _)
                } else {
                    sys::DisableItem(self.as_raw(), item as _)
                }
            }
        }
    }

    impl MenuBar {
        /// Enable or dim the whole menu `M`, an enum from `#[menu_rsrc]`, and
        /// draw the menu bar when that changes: `bar.set_menu_enabled::<EditMenu>(false)`.
        /// Nothing happens when the menu is not in the menu bar.
        pub fn set_menu_enabled<M: MenuItemLookup>(&self, enabled: bool) {
            let menu = unsafe { sys::GetMenuHandle(M::MENU_ID) };
            // Safety: a menu in the menu list, read at once.
            if menu.is_null() || unsafe { (*menu).is_null() } {
                return;
            }
            let was = unsafe { (**menu).enableFlags } & 1 != 0;
            if was != enabled {
                Menu { handle: menu }.set_enabled(0, enabled);
                self.draw();
            }
        }
    }
}

mod check_impls {
    use super::*;

    impl Menu {
        /// Put a check mark beside item `item` (1 is the first), or take it
        /// away.
        #[inline]
        pub fn set_checked(&self, item: i16, checked: bool) {
            // Safety: a menu in the menu list; the call sets a byte in its record.
            unsafe { sys::CheckItem(self.as_raw(), item, checked as _) }
        }

        /// Whether item `item` has a mark beside it.
        #[inline]
        pub fn is_checked(&self, item: i16) -> bool {
            let mut mark = 0;
            unsafe { sys::GetItemMark(self.as_raw(), item, &mut mark) };
            mark as u8 != 0
        }
    }
}

mod popup_impls {
    use super::*;

    const POP_UP_MENU_SELECT: u16 = 0xA80B;

    impl Menu {
        /// Makes a menu without items (`NewMenu`), for one whose items the
        /// program knows only when it runs: add them with
        /// [`append_item`](Self::append_item). `id` is one that no other menu
        /// has. The menu stays until the program ends. `None` when the heap
        /// has no room for it.
        pub fn create(id: i16, title: &crate::strings::pstr) -> Option<Self> {
            crate::main_thread::assert_main("menus::Menu::create");
            // It is measured with the `MDEF`.
            if !crate::mem::has_room_for(256 + title.len(), 2, &[(u32::from_be_bytes(*b"MDEF"), 0)]) {
                return None;
            }
            // Safety: a Pascal string, which the menu's record has a copy of.
            let handle = crate::mem::program_alloc(core::ptr::null_mut(), || unsafe { sys::NewMenu(id, title.as_ptr()) });
            (!handle.is_null()).then_some(Self { handle })
        }

        /// Shows the menu at a place of its own (`PopUpMenuSelect`) for a
        /// mouse button that is down, and gives the item chosen, or `None`.
        /// Item `item` (1 is the first) comes to `at`, a point of the screen:
        /// the item that is in force now, over the text that names it.
        ///
        /// Where the menu does not fit, the Menu Manager scrolls it, which
        /// leaves a part of it empty: give item 1 and a place further up,
        /// found with [`size`](Self::size).
        ///
        /// The menu need not be in the menu list, and one menu can serve any
        /// number of places: set its marks first. `None` also when the heap
        /// has no room for it, and before System 4.1, which has no pop-up
        /// menus ([`can_pop_up`](Self::can_pop_up)).
        pub fn pop_up(&self, at: crate::quickdraw::Point, item: i16) -> Option<i16> {
            if !Self::can_pop_up() {
                return None;
            }
            let id = self.id();
            // Safety: a menu that is loaded. It is in the menu list while the
            // Menu Manager looks for it there, and is taken out again only if
            // it was not in it.
            unsafe {
                let listed = !sys::GetMenuHandle(id).is_null();
                if !listed && !insert_menu(self.as_raw(), -1) {
                    return None;
                }
                let chosen = sys::PopUpMenuSelect(self.as_raw(), at.v(), at.h(), item);
                if !listed {
                    sys::DeleteMenu(id);
                }
                MenuSelection::from_raw(chosen).filter(|chosen| chosen.menu_id == id && chosen.item > 0).map(|chosen| chosen.item)
            }
        }

        /// The width and the height of the menu when it shows, without its
        /// frame (`CalcMenuSize`): to see whether a pop-up menu fits between a
        /// place and the end of the screen.
        pub fn size(&self) -> (i16, i16) {
            crate::main_thread::assert_main("menus::Menu::size");
            // Safety: a menu that is loaded, and its record read at once.
            unsafe {
                sys::CalcMenuSize(self.as_raw());
                ((**self.as_raw()).menuWidth, (**self.as_raw()).menuHeight)
            }
        }

        /// Whether this Mac has pop-up menus.
        pub fn can_pop_up() -> bool {
            crate::main_thread::assert_main("menus::Menu::can_pop_up");
            crate::compat::trap_available(POP_UP_MENU_SELECT)
        }
    }
}

/// Open the desk accessory named `name`, or since System 7 whatever the Apple
/// menu's item of that name is (`OpenDeskAcc`): for a choice among the items
/// that [`Menu::add_resource_names`] put in the Apple menu, whose name is
/// [`Menu::item_text`]. The current port is kept.
#[inline]
pub fn open_desk_accessory(name: &crate::strings::pstr) {
    crate::main_thread::assert_main("menus::open_desk_accessory");
    let mut port: sys::GrafPtr = core::ptr::null_mut();
    unsafe {
        sys::GetPort(&mut port);
        sys::OpenDeskAcc(name.as_ptr());
        sys::SetPort(port);
    }
}

mod item_impls {
    use super::*;

    impl Menu {
        /// Adds an item at the end, for a menu whose items change while the
        /// program runs. The text is taken as it is, but `-` alone is a line
        /// between items. `false` when the heap has no room for it.
        pub fn append_item(&self, text: &crate::strings::pstr) -> bool {
            let line = text.as_bytes() == b"-";
            if !menu_room(text.len() + 64) {
                return false;
            }
            // `AppendMenu` reads some characters as an item's properties;
            // `SetMenuItemText` does not.
            let first = [1, if line { b'-' } else { b' ' }];
            // Safety: a menu that is loaded, and a Pascal string.
            unsafe { sys::AppendMenu(self.as_raw(), first.as_ptr()) };
            line || self.set_item_text(self.item_count(), text)
        }

        /// Takes item `item` (1 is the first) away. `false` when there is no
        /// such item, and on the 64K ROM, which cannot.
        pub fn remove_item(&self, item: i16) -> bool {
            const DELETE_MENU_ITEM: u16 = 0xA952;
            if item < 1 || item > self.item_count() || !crate::compat::trap_available(DELETE_MENU_ITEM) {
                return false;
            }
            // Safety: a menu that is loaded, and an item it has.
            unsafe { sys::DeleteMenuItem(self.as_raw(), item) };
            true
        }

        /// Puts a mark of the system font beside item `item`: [`DIAMOND`] in
        /// place of the check mark of [`set_checked`](Self::set_checked),
        /// for one. 0 takes it away.
        ///
        /// [`DIAMOND`]: Self::DIAMOND
        #[inline]
        pub fn set_mark(&self, item: i16, mark: u8) {
            // Safety: a menu that is loaded; the call sets a byte in its record.
            unsafe { sys::SetItemMark(self.as_raw(), item, mark as _) }
        }

        /// The diamond, which says that something wants attention.
        pub const DIAMOND: u8 = 0x13;
    }
}
