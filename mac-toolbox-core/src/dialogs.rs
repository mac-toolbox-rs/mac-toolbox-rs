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

/// The filter for `ModalDialog` and the alerts: none without std; with std,
/// the one that keeps the program's threads going while it runs any (see
/// `main_thread::modal_filter`).
#[inline(always)]
fn modal_filter() -> sys::ModalFilterUPP {
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    {
        crate::main_thread::modal_filter(false)
    }
    #[cfg(not(all(feature = "std", not(target_os = "aux"))))]
    {
        ptr::null_mut()
    }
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
