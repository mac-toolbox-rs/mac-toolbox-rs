//! Event Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for basic Event Manager functions.

use crate::sys;

/// Check if the mouse button is currently pressed.
///
/// Returns `true` if the mouse button is down.
#[inline]
pub fn button() -> bool {
    unsafe { sys::Button() != 0 }
}

/// Check if the mouse button is still down.
///
/// Returns `true` if the mouse button is still pressed since the last event.
#[inline]
pub fn still_down() -> bool {
    unsafe { sys::StillDown() != 0 }
}

/// Wait for the mouse button to be released.
///
/// Returns `true` if the mouse button was released before the call returned.
#[inline]
pub fn wait_mouse_up() -> bool {
    unsafe { sys::WaitMouseUp() != 0 }
}
