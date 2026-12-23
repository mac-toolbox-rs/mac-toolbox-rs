//! Dialog Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Dialog Manager functions.
//! Note: Dialog Manager initialization is handled by [`mac_toolbox_app::MacApp`].
//!
//! # Alerts
//!
//! Alerts are simple modal dialogs defined by ALRT and DITL resources.
//! Use the `note_alert`, `caution_alert`, or `stop_alert` functions
//! to display alerts with the appropriate icon.
//!
//! ```rust,ignore
//! use mac_toolbox::dialogs::note_alert;
//!
//! // Show a simple note alert (requires ALRT + DITL resources)
//! note_alert(MY_ALERT);
//! ```
//!
//! # Modal Dialogs
//!
//! For typed modal dialogs with exhaustive matching, define an enum for your
//! dialog items and implement [`DialogItems`]:
//!
//! ```rust,ignore
//! use mac_toolbox::dialogs::DialogItems;
//!
//! #[derive(Debug, Clone, Copy)]
//! enum AboutItem {
//!     Ok,
//! }
//!
//! impl DialogItems for AboutItem {
//!     const DIALOG_ID: i16 = 256;
//!
//!     fn from_item(item: i16) -> Option<Self> {
//!         match item {
//!             1 => Some(Self::Ok),
//!             _ => None,
//!         }
//!     }
//! }
//!
//! // In your menu_command:
//! fn menu_command(&mut self, sel: MenuSelection, ctx: &mut EventContext) {
//!     match sel {
//!         MenuSelection::Apple(AppleMenu::About) => {
//!             match ctx.modal_dialog::<AboutItem>() {
//!                 Some(AboutItem::Ok) => { /* dismissed */ }
//!                 None => { /* dialog failed to load */ }
//!             }
//!         }
//!         // ...
//!     }
//! }
//! ```

use crate::sys;
use core::ptr;
use mac_toolbox_rsrc::id::{Alert as AlertMarker, Dialog as DialogMarker, ResourceId};
use mac_toolbox_sys::{Alert, CautionAlert, DisposeDialog, GetNewDialog, ModalDialog, NoteAlert, StopAlert};

// ============================================================================
// DialogItems Trait
// ============================================================================

/// The filter for `ModalDialog` and the alerts: none, unless the program runs
/// threads (std) or has started async tasks, which it keeps going (see
/// `main_thread::modal_filter`).
#[inline(always)]
fn modal_filter() -> sys::ModalFilterUPP {
    crate::main_thread::modal_filter(false)
}

/// Trait for typed dialog item enums.
///
/// Implement this trait on an enum to get type-safe, exhaustive matching
/// for modal dialog results.
///
/// # Example
///
/// ```rust,ignore
/// #[derive(Debug, Clone, Copy)]
/// enum SaveDialogItem {
///     Save,
///     DontSave,
///     Cancel,
/// }
///
/// impl DialogItems for SaveDialogItem {
///     const DIALOG_ID: i16 = 200;
///
///     fn from_item(item: i16) -> Option<Self> {
///         match item {
///             1 => Some(Self::Save),
///             2 => Some(Self::DontSave),
///             3 => Some(Self::Cancel),
///             _ => None,
///         }
///     }
/// }
/// ```
pub trait DialogItems: Sized + Copy {
    /// The DLOG resource ID this enum is associated with.
    const DIALOG_ID: i16;

    /// Convert a 1-based item number to an enum variant.
    ///
    /// Returns `None` if the item number doesn't correspond to a variant
    /// (e.g., clicking a non-button item).
    fn from_item(item: i16) -> Option<Self>;
}

/// Trait for typed alert item enums.
///
/// This trait is similar to [`DialogItems`] but for alerts (ALRT resources).
/// Implement this on an enum to get type-safe, exhaustive matching for alert results.
///
/// # Example
///
/// ```rust,ignore
/// #[derive(Debug, Clone, Copy)]
/// enum SaveAlert {
///     Save,
///     DontSave,
///     Cancel,
/// }
///
/// impl AlertItems for SaveAlert {
///     const ALERT_ID: i16 = 128;
///
///     fn from_item(item: i16) -> Option<Self> {
///         match item {
///             1 => Some(Self::Save),
///             2 => Some(Self::DontSave),
///             3 => Some(Self::Cancel),
///             _ => None,
///         }
///     }
/// }
/// ```
pub trait AlertItems: Sized + Copy {
    /// The ALRT resource ID this enum is associated with.
    const ALERT_ID: i16;

    /// Convert a 1-based item number to an enum variant.
    ///
    /// Returns `None` if the item number doesn't correspond to a variant.
    fn from_item(item: i16) -> Option<Self>;
}

// ============================================================================
// Alert Functions
// ============================================================================

/// Shows a generic alert dialog.
///
/// The alert is defined by ALRT and DITL resources with the given ID.
/// Returns the item number that was clicked (1-based), or -1 when the heap
/// has no room for the alert ([`crate::mem::has_room`]; nothing is shown).
#[inline]
pub fn alert(alert_id: ResourceId<AlertMarker>) -> i16 {
    crate::main_thread::assert_main("dialogs::alert");
    if !crate::mem::has_room_for_alert(alert_id.get(), -1) {
        return -1;
    }
    unsafe { Alert(alert_id.get(), modal_filter()) }
}

/// Shows a note alert (information icon).
///
/// Use for informational messages that don't indicate a problem.
/// Returns the item number that was clicked (1-based), or -1 when the heap
/// has no room for the alert (nothing is shown).
#[inline]
pub fn note_alert(alert_id: ResourceId<AlertMarker>) -> i16 {
    crate::main_thread::assert_main("dialogs::note_alert");
    if !crate::mem::has_room_for_alert(alert_id.get(), 1) {
        return -1;
    }
    unsafe { NoteAlert(alert_id.get(), modal_filter()) }
}

/// Shows a caution alert (warning icon).
///
/// Use to warn the user about a potentially dangerous action.
/// Returns the item number that was clicked (1-based), or -1 when the heap
/// has no room for the alert (nothing is shown).
#[inline]
pub fn caution_alert(alert_id: ResourceId<AlertMarker>) -> i16 {
    crate::main_thread::assert_main("dialogs::caution_alert");
    if !crate::mem::has_room_for_alert(alert_id.get(), 2) {
        return -1;
    }
    unsafe { CautionAlert(alert_id.get(), modal_filter()) }
}

/// Shows a stop alert (error icon).
///
/// Use to indicate a serious problem or error condition.
/// Returns the item number that was clicked (1-based), or -1 when the heap
/// has no room for the alert (nothing is shown).
#[inline]
pub fn stop_alert(alert_id: ResourceId<AlertMarker>) -> i16 {
    crate::main_thread::assert_main("dialogs::stop_alert");
    if !crate::mem::has_room_for_alert(alert_id.get(), 0) {
        return -1;
    }
    unsafe { StopAlert(alert_id.get(), modal_filter()) }
}

/// Shows a typed alert with exhaustive matching.
///
/// **Note**: Prefer using [`EventContext::alert`](mac_toolbox_app::EventContext::alert)
/// for consistency with other dialog methods.
///
/// The alert is defined by a type implementing [`AlertItems`], which
/// specifies the ALRT resource ID and maps item numbers to enum variants.
///
/// Returns `Some(variant)` for recognized item clicks, `None` if an
/// unrecognized item was clicked.
///
/// # Example
///
/// ```rust,ignore
/// // Prefer using ctx.alert::<SaveAlert>() instead
/// match ctx.alert::<SaveAlert>() {
///     Some(SaveAlert::Save) => { /* save and continue */ }
///     Some(SaveAlert::DontSave) => { /* discard and continue */ }
///     Some(SaveAlert::Cancel) => { /* cancel operation */ }
///     None => { /* unexpected item */ }
/// }
/// ```
#[inline]
pub fn alert_typed<T: AlertItems>() -> Option<T> {
    crate::main_thread::assert_main("dialogs::alert_typed");
    let item = alert(ResourceId::new(T::ALERT_ID));
    T::from_item(item)
}

/// Shows a typed note alert with exhaustive matching.
///
/// **Note**: Prefer using [`EventContext::note_alert`](mac_toolbox_app::EventContext::note_alert)
/// for consistency.
///
/// Like [`alert_typed`] but displays the note (information) icon.
#[inline]
pub fn note_alert_typed<T: AlertItems>() -> Option<T> {
    crate::main_thread::assert_main("dialogs::note_alert_typed");
    let item = note_alert(ResourceId::new(T::ALERT_ID));
    T::from_item(item)
}

/// Shows a typed caution alert with exhaustive matching.
///
/// **Note**: Prefer using [`EventContext::caution_alert`](mac_toolbox_app::EventContext::caution_alert)
/// for consistency.
///
/// Like [`alert_typed`] but displays the caution (warning) icon.
#[inline]
pub fn caution_alert_typed<T: AlertItems>() -> Option<T> {
    crate::main_thread::assert_main("dialogs::caution_alert_typed");
    let item = caution_alert(ResourceId::new(T::ALERT_ID));
    T::from_item(item)
}

/// Shows a typed stop alert with exhaustive matching.
///
/// **Note**: Prefer using [`EventContext::stop_alert`](mac_toolbox_app::EventContext::stop_alert)
/// for consistency.
///
/// Like [`alert_typed`] but displays the stop (error) icon.
#[inline]
pub fn stop_alert_typed<T: AlertItems>() -> Option<T> {
    crate::main_thread::assert_main("dialogs::stop_alert_typed");
    let item = stop_alert(ResourceId::new(T::ALERT_ID));
    T::from_item(item)
}

// ============================================================================
// Modal Dialog Functions
// ============================================================================

/// Shows a modal dialog and runs the event loop until an item is clicked.
///
/// The dialog is defined by DLOG and DITL resources with the given ID.
/// Returns the item number that was clicked (1-based).
/// Item 1 is typically the OK or default button.
///
/// This is the low-level API. For type-safe dialogs with exhaustive matching,
/// use [`modal_dialog_typed`] or [`EventContext::modal_dialog`].
#[inline]
pub fn modal_dialog(dialog_id: ResourceId<DialogMarker>) -> i16 {
    crate::main_thread::assert_main("dialogs::modal_dialog");
    if !crate::mem::has_room_for_dialog(dialog_id.get()) {
        return 0;
    }
    unsafe {
        let dialog = GetNewDialog(dialog_id.get(), ptr::null_mut(), -1isize as *mut _);
        if dialog.is_null() {
            return 0;
        }

        let mut item_hit: i16 = 0;
        // With std: the console window's text has been seen.
        #[cfg(all(feature = "std", not(target_os = "aux")))]
        crate::console::mark_seen();
        crate::mem::restore_reserve();
        ModalDialog(modal_filter(), &mut item_hit);

        crate::mem::__before_dispose();
        DisposeDialog(dialog);
        item_hit
    }
}

/// Shows a typed modal dialog with exhaustive matching.
///
/// The dialog is defined by a type implementing [`DialogItems`], which
/// specifies the DLOG resource ID and maps item numbers to enum variants.
///
/// Returns `Some(variant)` for recognized item clicks, `None` if the dialog
/// failed to load or an unrecognized item was clicked.
///
/// # Example
///
/// ```rust,ignore
/// #[derive(Debug, Clone, Copy)]
/// enum AboutItem {
///     Ok,
/// }
///
/// impl DialogItems for AboutItem {
///     const DIALOG_ID: i16 = 256;
///     fn from_item(item: i16) -> Option<Self> {
///         match item { 1 => Some(Self::Ok), _ => None }
///     }
/// }
///
/// // Show the dialog with type-safe result
/// if let Some(AboutItem::Ok) = modal_dialog_typed::<AboutItem>() {
///     // User clicked OK
/// }
/// ```
#[inline]
pub fn modal_dialog_typed<T: DialogItems>() -> Option<T> {
    crate::main_thread::assert_main("dialogs::modal_dialog_typed");
    let item = modal_dialog(ResourceId::new(T::DIALOG_ID));
    if item == 0 {
        None
    } else {
        T::from_item(item)
    }
}

// ============================================================================
// A dialog that stays
// ============================================================================

/// A dialog made from its `DLOG` and `DITL` resources that stays on the
/// screen (or hidden, if its resource says so) until this value is dropped.
///
/// The functions above show a dialog, wait for one click and remove it. Use
/// this when the dialog should remain while the program does other things.
pub struct DialogBox(sys::DialogPtr);

impl DialogBox {
    /// Makes the dialog, in front of all windows. `None` if a resource is
    /// missing or there is no memory for it.
    pub fn from_resource(dialog_id: ResourceId<DialogMarker>) -> Option<Self> {
        crate::main_thread::assert_main("dialogs::DialogBox::from_resource");
        if !crate::mem::has_room_for_dialog(dialog_id.get()) {
            return None;
        }
        let dialog = unsafe { GetNewDialog(dialog_id.get(), ptr::null_mut(), -1isize as *mut _) };
        if dialog.is_null() {
            None
        } else {
            Some(Self(dialog))
        }
    }

    /// Handles events until an enabled item is clicked, and returns its
    /// number (from 1). The dialog must be visible and in front.
    pub fn wait_for_item(&self) -> i16 {
        let mut item_hit: i16 = 0;
        // With std: the console window's text has been seen.
        #[cfg(all(feature = "std", not(target_os = "aux")))]
        crate::console::mark_seen();
        crate::mem::restore_reserve();
        unsafe { ModalDialog(modal_filter(), &mut item_hit) };
        item_hit
    }

    /// The dialog for Toolbox calls this crate does not wrap.
    #[inline]
    pub fn as_raw(&self) -> sys::DialogPtr {
        self.0
    }
}

impl Drop for DialogBox {
    fn drop(&mut self) {
        crate::mem::__before_dispose();
        unsafe { DisposeDialog(self.0) };
    }
}

/// Sets the texts that an alert's or a dialog's static text shows in place
/// of `^0`, `^1`, `^2` and `^3` (`ParamText`), for the next alert or
/// dialog: `texts[0]` is `^0`, and so on; a missing one is empty, and a
/// fifth or later is left out. Text from Rust becomes a Pascal string first,
/// on the main thread (`Pstr255::try_from(text)` or `from_str_lossy`).
///
/// ```rust,ignore
/// let name = Pstr255::from_str_lossy(&file_name);
/// dialogs::param_text(&[&name]);
/// dialogs::note_alert(SAVED_ALERT);
/// ```
///
/// The texts are copied into handles of the Dialog Manager's: `false`, and
/// nothing changed, when the heap has no room for them or in the low-space
/// state (`mem::low_space`).
#[inline]
pub fn param_text(texts: &[&crate::strings::pstr]) -> bool {
    crate::main_thread::assert_main("dialogs::param_text");
    let empty = crate::strings::EMPTY;
    let text = |i: usize| texts.get(i).copied().unwrap_or(empty).as_ptr();
    let bytes: usize = texts.iter().take(4).map(|t| t.len() + 16).sum();
    if !crate::mem::has_room(bytes + 64) {
        return false;
    }
    unsafe { sys::ParamText(text(0), text(1), text(2), text(3)) };
    true
}

// ============================================================================
// A dialog's items (at the end).
// ============================================================================

mod item_impls {
    use super::*;

    impl DialogBox {
        /// The text of an edit-text or static-text item (`GetDItem`,
        /// `GetIText`).
        #[inline]
        pub fn item_text(&self, item: i16) -> crate::strings::Pstr255 {
            let mut text = crate::strings::Pstr255::new();
            let (mut kind, mut handle, mut bounds) = (0i16, ptr::null_mut(), sys::Rect::default());
            unsafe {
                sys::GetDialogItem(self.0, item, &mut kind, &mut handle, &mut bounds);
                handle = user_items::text_handle(self.0, item, handle);
                if !handle.is_null() {
                    sys::GetDialogItemText(handle, text.as_mut_ptr());
                }
            }
            text
        }

        /// Sets the text of an edit-text or static-text item (`SetIText`).
        /// `false`, and nothing changed, when the item has no text, or the
        /// heap has no room for the text and for drawing it (`TextBox`
        /// makes a TextEdit record), or in the low-space state.
        #[inline]
        pub fn set_item_text(&self, item: i16, text: &crate::strings::pstr) -> bool {
            let (mut kind, mut handle, mut bounds) = (0i16, ptr::null_mut(), sys::Rect::default());
            unsafe {
                sys::GetDialogItem(self.0, item, &mut kind, &mut handle, &mut bounds);
                handle = user_items::text_handle(self.0, item, handle);
                if handle.is_null() || !crate::mem::has_room(text.len() + crate::mem::ROOM_TEXT_EDIT) {
                    return false;
                }
                sys::SetDialogItemText(handle, text.as_ptr());
            }
            true
        }

        /// The kind of an item (`GetDItem`: 4 a button, 5 a check box, 8
        /// static text, 16 edit text, plus 128 when disabled).
        #[inline]
        pub fn item_kind(&self, item: i16) -> i16 {
            let (mut kind, mut handle, mut bounds) = (0i16, ptr::null_mut(), sys::Rect::default());
            unsafe { sys::GetDialogItem(self.0, item, &mut kind, &mut handle, &mut bounds) };
            kind
        }

        /// Draws the dialog's items (`DrawDialog`).
        #[inline]
        pub fn draw(&self) {
            unsafe { sys::DrawDialog(self.0) };
        }
    }
}

// ============================================================================
// The keys that stand for a dialog's buttons, and its controls (at the end:
// see the crate's note on panic locations).
// ============================================================================

mod keys {
    use super::*;
    use core::sync::atomic::{AtomicBool, AtomicI16, AtomicPtr, Ordering::Relaxed};

    static UPP: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());
    /// The default item of the wait in progress, and its cancel item (0 for
    /// none).
    static DEFAULT: AtomicI16 = AtomicI16::new(0);
    static CANCEL: AtomicI16 = AtomicI16::new(0);
    /// `StdFilterProc` and what goes with it are there (System 7 on).
    static STANDARD: AtomicBool = AtomicBool::new(false);

    /// The selector trap of `StdFilterProc`, `SetDialogDefaultItem` and
    /// `SetDialogCancelItem`.
    const DIALOG_DISPATCH: u16 = 0xAA68;

    const KEY_DOWN: i16 = 3;
    const AUTO_KEY: i16 = 5;
    const COMMAND: u16 = 0x0100;

    /// The control of a dialog's item, if the item is one.
    #[inline]
    pub(super) fn control(dialog: sys::DialogPtr, item: i16) -> Option<sys::ControlHandle> {
        let (mut kind, mut handle, mut bounds) = (0i16, ptr::null_mut(), sys::Rect::default());
        unsafe { sys::GetDialogItem(dialog, item, &mut kind, &mut handle, &mut bounds) };
        // ctrlItem (4) with btnCtrl, chkCtrl, radCtrl or resCtrl; 128 is itemDisable.
        if kind & 0x7C == 4 && !handle.is_null() { Some(handle as sys::ControlHandle) } else { None }
    }

    #[inline]
    unsafe extern "pascal" fn filter(
        dialog: sys::DialogPtr,
        event: *mut sys::EventRecord,
        item: *mut i16,
    ) -> sys::Boolean {
        let what = (*event).what;
        // The threads' and the tasks' turn, as in `main_thread::modal_filter`:
        // also on an update event for another window, which comes in place of
        // null events for as long as nothing draws that window.
        if what == 0 || (what == 6 && (*event).message as usize != dialog as usize) {
            crate::main_thread::modal_turn();
        }
        if matches!(what, 0 | 6 | 8) {
            crate::main_thread::tell_behind(dialog as sys::WindowRef, event);
        }
        if what != KEY_DOWN && what != AUTO_KEY {
            return if STANDARD.load(Relaxed) { sys::StdFilterProc(dialog, event, item) } else { 0 };
        }
        let hit = match (*event).message as u8 {
            0x0D | 0x03 => DEFAULT.load(Relaxed),
            0x1B => CANCEL.load(Relaxed),
            b'.' if (*event).modifiers as u16 & COMMAND != 0 => CANCEL.load(Relaxed),
            _ => return if STANDARD.load(Relaxed) { sys::StdFilterProc(dialog, event, item) } else { 0 },
        };
        // With no such button, or a dimmed one, the key does nothing. (Left
        // to itself, System 7.5.3's filter presses the dimmed button, and Mac
        // OS 9's types the key into the dialog's text field.)
        let button = if hit > 0 { control(dialog, hit) } else { None };
        if button.is_none_or(|c| (**c).contrlHilite == 255) {
            (*event).what = 0;
            return 0;
        }
        if STANDARD.load(Relaxed) {
            return sys::StdFilterProc(dialog, event, item);
        }
        if what == KEY_DOWN && button.is_some_and(|c| crate::ControlId::from_raw(c).flash()) {
            *item = hit;
            return 1;
        }
        (*event).what = 0;
        0
    }

    /// The two items of the wait in progress.
    #[inline]
    pub(super) fn items() -> (i16, i16) {
        (DEFAULT.load(Relaxed), CANCEL.load(Relaxed))
    }

    /// Puts back the items of the wait that this one interrupted: a task that
    /// ran inside a dialog's filter waited for a dialog of its own.
    #[inline]
    pub(super) fn end((default, cancel): (i16, i16)) {
        DEFAULT.store(default, Relaxed);
        CANCEL.store(cancel, Relaxed);
    }

    /// Tells the Dialog Manager the two items; gives the filter to wait with.
    #[inline]
    pub(super) fn begin(dialog: sys::DialogPtr, default: i16, cancel: i16) -> sys::ModalFilterUPP {
        let standard = crate::compat::trap_available(DIALOG_DISPATCH);
        STANDARD.store(standard, Relaxed);
        DEFAULT.store(default, Relaxed);
        CANCEL.store(cancel, Relaxed);
        unsafe {
            if standard {
                sys::SetDialogDefaultItem(dialog, default);
                sys::SetDialogCancelItem(dialog, cancel);
            } else {
                (*(dialog as sys::DialogPeek)).aDefItem = default;
            }
            let mut upp = UPP.load(Relaxed);
            if upp.is_null() {
                upp = sys::NewModalFilterUPP(Some(filter)) as *mut _;
                UPP.store(upp, Relaxed);
            }
            upp as _
        }
    }
}

mod key_impls {
    use super::*;

    impl DialogBox {
        /// As [`wait_for_item`](Self::wait_for_item), with keys for two of
        /// the buttons: Return and Enter press the item `default`, Escape
        /// and Command-period the item `cancel` (`None`: no such button).
        /// The button is shown pressed; the key of a dimmed one does nothing,
        /// and is not typed into a text field either.
        ///
        /// From System 7 on this is the system's own filter
        /// (`StdFilterProc`), which also outlines the default button; before
        /// it the keys work the same, without the outline. The program's
        /// threads (std) and async tasks go on while the dialog waits, and a
        /// task may wait for another dialog meanwhile. A task must not leave
        /// a window in front of the dialog: the dialog gets no events then.
        /// `main_thread::with_behind` lets the program answer the events of
        /// the windows behind the dialog.
        ///
        /// ```rust,ignore
        /// const OK: i16 = 1;
        /// const CANCEL: i16 = 2;
        /// loop {
        ///     match dialog.wait_for_item_or_key(OK, Some(CANCEL)) {
        ///         OK => break save(&dialog.item_text(NAME)),
        ///         CANCEL => break,
        ///         LOUD => { dialog.item_control(LOUD).map(|c| c.toggle()); }
        ///         _ => {}
        ///     }
        /// }
        /// ```
        #[inline]
        pub fn wait_for_item_or_key(&self, default: i16, cancel: Option<i16>) -> i16 {
            let mut item_hit: i16 = 0;
            #[cfg(all(feature = "std", not(target_os = "aux")))]
            crate::console::mark_seen();
            crate::mem::restore_reserve();
            let outer = keys::items();
            let filter = keys::begin(self.0, default, cancel.unwrap_or(0));
            unsafe { ModalDialog(filter, &mut item_hit) };
            keys::end(outer);
            item_hit
        }

        /// The control of an item that is one (a button, check box, radio
        /// button or `CNTL`), to read and change it; `None` for any other
        /// item. It goes with the dialog: once that is dropped, its methods
        /// do nothing.
        #[inline]
        pub fn item_control(&self, item: i16) -> Option<crate::ControlId> {
            // Safety: a control of this dialog, which is open.
            keys::control(self.0, item).map(|c| unsafe { crate::ControlId::from_raw(c) })
        }

        /// Puts the insertion point in an edit-text item and selects all of
        /// its text (`SelIText`), so that typing replaces it. Nothing
        /// happens for any other item.
        #[inline]
        pub fn select_item_text(&self, item: i16) {
            const EDIT_TEXT: i16 = 16;
            if self.item_kind(item) & 0x7F == EDIT_TEXT {
                unsafe { sys::SelectDialogItemText(self.0, item, 0, i16::MAX) };
            }
        }
    }
}

// ============================================================================
// Items that the program draws, and the background (at the end: see the
// crate's note on panic locations).
// ============================================================================

mod user_items {
    use super::*;
    use crate::quickdraw::{set_port, GraphicsPen, Rect};
    use crate::windows::Window;
    use core::sync::atomic::{AtomicPtr, Ordering::Relaxed};

    type Draw<'a> = &'a mut dyn FnMut(&GraphicsPen<'_>, i16, &Rect);

    /// What draws them: a pointer to a [`Draw`] in the frame of the innermost
    /// wait that has one; null while there is none, and while it runs.
    static DRAW: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());
    /// The dialog of that wait.
    static DIALOG: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());
    static UPP: AtomicPtr<sys::RoutineDescriptor> = AtomicPtr::new(ptr::null_mut());

    /// userItem; 128 is itemDisable.
    const USER_ITEM: i16 = 0;

    /// Puts the ones before back, also when something panics.
    struct Restore(*mut (), *mut ());

    impl Drop for Restore {
        fn drop(&mut self) {
            DRAW.store(self.0, Relaxed);
            DIALOG.store(self.1, Relaxed);
        }
    }

    struct Port(sys::DialogPtr);

    impl Window for Port {
        fn as_ptr(&self) -> sys::WindowRef {
            self.0 as sys::WindowRef
        }
    }

    unsafe extern "pascal" fn draw_item(dialog: sys::DialogPtr, item: i16) {
        if DIALOG.load(Relaxed) != dialog.cast() {
            return;
        }
        let restore = Restore(DRAW.swap(ptr::null_mut(), Relaxed), dialog.cast());
        if restore.0.is_null() {
            return;
        }
        let (mut kind, mut handle, mut bounds) = (0i16, ptr::null_mut(), sys::Rect::default());
        // Safety: the dialog that is being drawn. The pointer is into the
        // frame of a wait that is still running, and nobody else has it while
        // it is out of `DRAW`.
        unsafe {
            sys::GetDialogItem(dialog, item, &mut kind, &mut handle, &mut bounds);
            let bounds = Rect::new(bounds.top, bounds.left, bounds.bottom, bounds.right);
            (*restore.0.cast::<Draw>())(&set_port(&Port(dialog)), item, &bounds);
        }
    }

    mac_toolbox_base::__shared_calls! {
        Calls from b"\x0DAppearanceLib" {
            new_dialog = b"\x11NewFeaturesDialog": fn(*mut core::ffi::c_void, *const sys::Rect, *const u8, sys::Boolean, i16, sys::WindowRef, sys::Boolean, i32, sys::Handle, u32) -> sys::DialogPtr;
            as_control = b"\x16GetDialogItemAsControl": fn(sys::DialogPtr, i16, *mut sys::ControlHandle) -> u32;
        }
    }

    fn has_appearance() -> bool {
        /// gestaltAppearanceExists
        const EXISTS: i32 = 1;
        crate::os::gestalt(*b"appr").is_some_and(|has| has & EXISTS != 0)
    }

    /// What the text calls take for an item: its control in a dialog of the
    /// Appearance Manager's (`NewFeaturesDialog`), where every item is one,
    /// or else `handle`, which `GetDialogItem` gave.
    ///
    /// # Safety
    ///
    /// An open dialog.
    pub(super) unsafe fn text_handle(dialog: sys::DialogPtr, item: i16, handle: sys::Handle) -> sys::Handle {
        if !has_appearance() {
            return handle;
        }
        let mut control: sys::ControlHandle = ptr::null_mut();
        #[cfg(not(target_arch = "m68k"))]
        let error = Calls::get().map_or(-1, |calls| (calls.as_control)(dialog, item, &mut control) as i16);
        #[cfg(target_arch = "m68k")]
        let error = sys::GetDialogItemAsControl(dialog, item, &mut control);
        if error == 0 && !control.is_null() { control as sys::Handle } else { handle }
    }

    /// `NewFeaturesDialog` with everything the theme has for a dialog; null
    /// without the Appearance Manager. Hidden, and in front.
    ///
    /// # Safety
    ///
    /// As `NewColorDialog`: the dialog, if there is one, owns `items`.
    unsafe fn new_themed(bounds: &sys::Rect, title: &[u8; 256], proc_id: i16, go_away: bool, items: sys::Handle) -> sys::DialogPtr {
        /// kDialogFlagsUseThemeBackground, kDialogFlagsUseControlHierarchy
        /// and kDialogFlagsUseThemeControls
        const FLAGS: u32 = 1 | 2 | 8;
        if !has_appearance() {
            return ptr::null_mut();
        }
        #[cfg(not(target_arch = "m68k"))]
        return Calls::get().map_or(ptr::null_mut(), |calls| {
            (calls.new_dialog)(ptr::null_mut(), bounds, title.as_ptr(), 0, proc_id, -1isize as *mut _, go_away as sys::Boolean, 0, items, FLAGS)
        });
        #[cfg(target_arch = "m68k")]
        {
            let _ = Calls::get;
            // The SDK's bindings do not have it: the arguments as
            // `NewColorDialog` takes them, and the flags.
            let args: [u32; 6] = [bounds as *const _ as u32, title.as_ptr() as u32, proc_id as u16 as u32, go_away as u32, items as u32, FLAGS];
            let dialog: u32;
            core::arch::asm!(
                "clr.l -(%sp)",
                "clr.l -(%sp)",
                "move.l (0,%a0), -(%sp)",
                "move.l (4,%a0), -(%sp)",
                "clr.b -(%sp)",
                "move.w (10,%a0), -(%sp)",
                "moveq #-1, %d0",
                "move.l %d0, -(%sp)",
                "move.b (15,%a0), -(%sp)",
                "clr.l -(%sp)",
                "move.l (16,%a0), -(%sp)",
                "move.l (20,%a0), -(%sp)",
                ".short 0x303C, 0x110C, 0xAA68",
                "move.l (%sp)+, %d0",
                lateout("d0") dialog,
                inout("a0") args.as_ptr() => _,
                lateout("d1") _, lateout("d2") _, lateout("a1") _,
            );
            dialog as usize as sys::DialogPtr
        }
    }

    /// Moves the bounds of a dialog to where its resource's position says, on
    /// the main screen; one that is staggered, or has none, stays.
    ///
    /// # Safety
    ///
    /// Only with Color QuickDraw.
    unsafe fn center(bounds: &mut sys::Rect, position: u16) {
        // The bits that say how, without those for the screen or the window.
        let part = match position & 0x3FFF {
            0x280A => 2,
            0x300A => 5,
            _ => return,
        };
        let device = sys::LMGetMainDevice();
        if device.is_null() || (*device).is_null() {
            return;
        }
        let screen = (**device).gdRect;
        let (width, height) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        let top = screen.top + sys::LMGetMBarHeight();
        bounds.left = screen.left + ((screen.right - screen.left - width) / 2).max(0);
        bounds.top = top + ((screen.bottom - top - height) / part).max(0);
        (bounds.right, bounds.bottom) = (bounds.left + width, bounds.top + height);
    }

    impl DialogBox {
        /// How many items the dialog has.
        pub fn item_count(&self) -> i16 {
            // Safety: an open dialog; its item list begins with the number of
            // items less one.
            unsafe {
                let items = (*(self.0 as sys::DialogPeek)).items;
                if items.is_null() || (*items).is_null() { 0 } else { (*items).cast::<i16>().read() + 1 }
            }
        }

        /// As [`wait_for_item_or_key`](Self::wait_for_item_or_key), with
        /// `draw` for the dialog's `user_item!`s: it is given the number of an
        /// item and its bounds whenever that has to be drawn. An enabled one
        /// ends the wait when it is clicked, as a button does.
        ///
        /// ```rust,ignore
        /// let item = dialog.wait_and_draw(OK, Some(CANCEL), &mut |pen, item, bounds| {
        ///     pen.frame_rect(bounds);
        /// });
        /// ```
        pub fn wait_and_draw(&self, default: i16, cancel: Option<i16>, draw: &mut dyn FnMut(&GraphicsPen<'_>, i16, &Rect)) -> i16 {
            crate::main_thread::assert_main("dialogs::DialogBox::wait_and_draw");
            let mut upp = UPP.load(Relaxed);
            if upp.is_null() {
                // Safety: a procedure of the kind that it says.
                upp = unsafe { sys::NewUserItemUPP(Some(draw_item)) } as *mut _;
                UPP.store(upp, Relaxed);
            }
            for item in 1..=self.item_count() {
                let (mut kind, mut handle, mut bounds) = (0i16, ptr::null_mut(), sys::Rect::default());
                // Safety: an item of an open dialog. What stands where other
                // items have a handle is a user item's procedure.
                unsafe {
                    sys::GetDialogItem(self.0, item, &mut kind, &mut handle, &mut bounds);
                    if kind & 0x7F == USER_ITEM && handle as usize != upp as usize {
                        sys::SetDialogItem(self.0, item, kind, upp as sys::Handle, &bounds);
                    }
                }
            }
            let mut draw: Draw = draw;
            let _restore = Restore(DRAW.swap((&raw mut draw).cast(), Relaxed), DIALOG.swap(self.0.cast(), Relaxed));
            self.wait_for_item_or_key(default, cancel)
        }

        /// As [`from_resource`](Self::from_resource), in color and with the
        /// background and the text fields that dialogs have in the user's
        /// theme (`NewFeaturesDialog`): gray in Platinum. (`GetNewDialog` makes a black and white port, in which
        /// every color of `wait_and_draw` would be black or white.) A dialog
        /// whose resource says to center it is in the middle of the main
        /// screen, or at the place of an alert there. Without
        /// the Appearance Manager (before Mac OS 8) they are as ever,
        /// and without Color QuickDraw it is `from_resource`.
        pub fn from_resource_themed(dialog_id: ResourceId<DialogMarker>) -> Option<Self> {
            const DLOG: u32 = u32::from_be_bytes(*b"DLOG");
            const DITL: u32 = u32::from_be_bytes(*b"DITL");
            /// A `DLOG` up to its title, which is a Pascal string.
            const TITLE: usize = 20;
            if !crate::compat::has_color_quickdraw() {
                return Self::from_resource(dialog_id);
            }
            crate::main_thread::assert_main("dialogs::DialogBox::from_resource_themed");
            if !crate::mem::has_room_for_dialog(dialog_id.get()) {
                return None;
            }
            // Safety: the fields of a `DLOG` are read out of it before
            // anything can move or purge it. The dialog gets a copy of the
            // item list, which goes with it.
            let dialog = unsafe {
                let template = sys::GetResource(DLOG as _, dialog_id.get());
                if !template.is_null() {
                    // As the file has it: `GetNewDialog` of System 7.5.3
                    // leaves other numbers in place of the bounds of one that
                    // it centered.
                    sys::EmptyHandle(template);
                    sys::LoadResource(template);
                }
                if template.is_null() || (*template).is_null() || (sys::GetHandleSize(template) as usize) <= TITLE {
                    return None;
                }
                let bytes = core::slice::from_raw_parts((*template).cast::<u8>(), sys::GetHandleSize(template) as usize);
                let word = |at: usize| i16::from_be_bytes([bytes[at], bytes[at + 1]]);
                let mut bounds = sys::Rect { top: word(0), left: word(2), bottom: word(4), right: word(6) };
                let (proc_id, visible, go_away, items_id) = (word(8), bytes[10] != 0, bytes[12] != 0, word(18));
                let mut title = [0u8; 256];
                let length = (bytes[TITLE] as usize).min(bytes.len() - TITLE - 1);
                title[0] = length as u8;
                title[1..=length].copy_from_slice(&bytes[TITLE + 1..][..length]);
                // `GetNewDialog` alone looks at the place, which is at an even
                // offset after the title (System 7).
                let place = (TITLE + 1 + bytes[TITLE] as usize).next_multiple_of(2);
                if bytes.len() >= place + 2 {
                    center(&mut bounds, word(place) as u16);
                }
                let mut items = sys::GetResource(DITL as _, items_id);
                if items.is_null() || sys::HandToHand(&mut items) != 0 {
                    return None;
                }
                let dialog = crate::mem::program_alloc(ptr::null_mut(), || {
                    let dialog = new_themed(&bounds, &title, proc_id, go_away, items);
                    if !dialog.is_null() || has_appearance() {
                        return dialog;
                    }
                    sys::NewColorDialog(ptr::null_mut(), &bounds, title.as_ptr(), 0, proc_id, -1isize as *mut _, go_away as sys::Boolean, 0, items)
                });
                if dialog.is_null() {
                    sys::DisposeHandle(items);
                    return None;
                }
                if visible {
                    sys::ShowWindow(dialog as sys::WindowRef);
                }
                dialog
            };
            Some(Self(dialog))
        }
    }
}
