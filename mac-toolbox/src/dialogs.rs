//! Dialog Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Dialog Manager functions.
//! Note: Dialog Manager initialization is handled by [`crate::app::MacApp`].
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
//! note_alert(128);
//! ```
//!
//! # Modal Dialogs
//!
//! For more control, use `modal_dialog` with a DLOG resource:
//!
//! ```rust,ignore
//! use mac_toolbox::dialogs::modal_dialog;
//!
//! // Show a modal dialog and wait for button click
//! let item = modal_dialog(256);
//! ```

use core::ptr;
use mac_toolbox_sys::{Alert, CautionAlert, DisposeDialog, GetNewDialog, ModalDialog, NoteAlert, StopAlert};

/// Shows a generic alert dialog.
///
/// The alert is defined by ALRT and DITL resources with the given ID.
/// Returns the item number that was clicked (1-based).
#[inline]
pub fn alert(alert_id: i16) -> i16 {
    unsafe { Alert(alert_id, ptr::null_mut()) }
}

/// Shows a note alert (information icon).
///
/// Use for informational messages that don't indicate a problem.
/// Returns the item number that was clicked (1-based).
#[inline]
pub fn note_alert(alert_id: i16) -> i16 {
    unsafe { NoteAlert(alert_id, ptr::null_mut()) }
}

/// Shows a caution alert (warning icon).
///
/// Use to warn the user about a potentially dangerous action.
/// Returns the item number that was clicked (1-based).
#[inline]
pub fn caution_alert(alert_id: i16) -> i16 {
    unsafe { CautionAlert(alert_id, ptr::null_mut()) }
}

/// Shows a stop alert (error icon).
///
/// Use to indicate a serious problem or error condition.
/// Returns the item number that was clicked (1-based).
#[inline]
pub fn stop_alert(alert_id: i16) -> i16 {
    unsafe { StopAlert(alert_id, ptr::null_mut()) }
}

/// Shows a modal dialog and runs the event loop until an item is clicked.
///
/// The dialog is defined by DLOG and DITL resources with the given ID.
/// Returns the item number that was clicked (1-based).
/// Item 1 is typically the OK or default button.
///
/// This is the standard way to show an About dialog or other simple
/// modal dialogs. Unlike alerts, this doesn't play sounds or show icons.
#[inline]
pub fn modal_dialog(dialog_id: i16) -> i16 {
    unsafe {
        let dialog = GetNewDialog(dialog_id, ptr::null_mut(), -1isize as *mut _);
        if dialog.is_null() {
            return 0;
        }

        let mut item_hit: i16 = 0;
        ModalDialog(ptr::null_mut(), &mut item_hit);

        DisposeDialog(dialog);
        item_hit
    }
}
