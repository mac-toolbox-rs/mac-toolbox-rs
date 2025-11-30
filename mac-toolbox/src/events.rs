//! Event Manager support for Classic Mac OS.
//!
//! This module provides safe wrappers for Event Manager functions, enabling
//! both manual event polling and high-level event loop abstractions.
//!
//! # Quick Start
//!
//! For manual event polling:
//!
//! ```rust,ignore
//! use mac_toolbox::events::{EventRecord, event_mask, wait_next_event};
//!
//! let mut event = EventRecord::new();
//! loop {
//!     if wait_next_event(event_mask::EVERY_EVENT, &mut event, 0) {
//!         match event.what() {
//!             event_kind::MOUSE_DOWN => break,
//!             _ => {}
//!         }
//!     }
//! }
//! ```

use crate::quickdraw::Point;
use crate::sys;
use crate::windows::WindowRef;
use core::ptr;

// ============================================================================
// Event Kind Constants
// ============================================================================

/// Event type codes returned in `EventRecord::what()`.
pub mod event_kind {
    /// No event available (null event).
    pub const NULL_EVENT: u16 = 0;
    /// Mouse button pressed.
    pub const MOUSE_DOWN: u16 = 1;
    /// Mouse button released.
    pub const MOUSE_UP: u16 = 2;
    /// Key pressed.
    pub const KEY_DOWN: u16 = 3;
    /// Key released.
    pub const KEY_UP: u16 = 4;
    /// Key auto-repeat.
    pub const AUTO_KEY: u16 = 5;
    /// Window needs to be redrawn.
    pub const UPDATE_EVT: u16 = 6;
    /// Disk inserted.
    pub const DISK_EVT: u16 = 7;
    /// Window activated or deactivated.
    pub const ACTIVATE_EVT: u16 = 8;
    /// Operating system event (suspend, resume, mouse-moved).
    pub const OS_EVT: u16 = 15;
    /// High-level event (Apple Events).
    pub const HIGH_LEVEL_EVT: u16 = 23;
}

// ============================================================================
// Event Mask Constants
// ============================================================================

/// Event mask bits for filtering which events to receive.
///
/// These can be combined with bitwise OR to create a custom mask.
pub mod event_mask {
    /// Accept all events.
    pub const EVERY_EVENT: u16 = 0xFFFF;
    /// Accept no events.
    pub const NO_EVENT: u16 = 0;
    /// Mouse button down events.
    pub const MOUSE_DOWN_MASK: u16 = 1 << 1;
    /// Mouse button up events.
    pub const MOUSE_UP_MASK: u16 = 1 << 2;
    /// Key down events.
    pub const KEY_DOWN_MASK: u16 = 1 << 3;
    /// Key up events.
    pub const KEY_UP_MASK: u16 = 1 << 4;
    /// Auto-repeat key events.
    pub const AUTO_KEY_MASK: u16 = 1 << 5;
    /// Window update events.
    pub const UPDATE_MASK: u16 = 1 << 6;
    /// Disk inserted events.
    pub const DISK_MASK: u16 = 1 << 7;
    /// Window activate/deactivate events.
    pub const ACTIVATE_MASK: u16 = 1 << 8;
    /// High-level events (Apple Events).
    pub const HIGH_LEVEL_MASK: u16 = 1 << 10;
    /// Operating system events (suspend, resume, mouse-moved).
    pub const OS_EVT_MASK: u16 = 1 << 15;
}

// ============================================================================
// Modifier Key Constants
// ============================================================================

/// Modifier key bit flags in `EventRecord::modifiers()`.
mod modifier_bits {
    /// Activate event flag (used with activate events).
    pub const ACTIVE_FLAG: u16 = 1 << 0;
    /// Mouse button state (1 = button up).
    pub const BTN_STATE: u16 = 1 << 7;
    /// Command key (Apple/Clover key).
    pub const CMD_KEY: u16 = 1 << 8;
    /// Shift key.
    pub const SHIFT_KEY: u16 = 1 << 9;
    /// Caps Lock.
    pub const ALPHA_LOCK: u16 = 1 << 10;
    /// Option key.
    pub const OPTION_KEY: u16 = 1 << 11;
    /// Control key.
    pub const CONTROL_KEY: u16 = 1 << 12;
}

// ============================================================================
// Modifiers
// ============================================================================

/// Keyboard modifier key state.
///
/// Extracted from an event record's modifier flags.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers(u16);

impl Modifiers {
    /// Create from raw modifier bits.
    #[inline]
    pub const fn from_raw(bits: u16) -> Self {
        Self(bits)
    }

    /// Get the raw modifier bits.
    #[inline]
    pub const fn to_raw(&self) -> u16 {
        self.0
    }

    /// Command key (Apple/Clover key) is pressed.
    #[inline]
    pub const fn command(&self) -> bool {
        self.0 & modifier_bits::CMD_KEY != 0
    }

    /// Shift key is pressed.
    #[inline]
    pub const fn shift(&self) -> bool {
        self.0 & modifier_bits::SHIFT_KEY != 0
    }

    /// Caps Lock is active.
    #[inline]
    pub const fn caps_lock(&self) -> bool {
        self.0 & modifier_bits::ALPHA_LOCK != 0
    }

    /// Option key is pressed.
    #[inline]
    pub const fn option(&self) -> bool {
        self.0 & modifier_bits::OPTION_KEY != 0
    }

    /// Control key is pressed.
    #[inline]
    pub const fn control(&self) -> bool {
        self.0 & modifier_bits::CONTROL_KEY != 0
    }

    /// Mouse button state (true = button is up).
    #[inline]
    pub const fn button_up(&self) -> bool {
        self.0 & modifier_bits::BTN_STATE != 0
    }
}

impl core::fmt::Debug for Modifiers {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Modifiers")
            .field("command", &self.command())
            .field("shift", &self.shift())
            .field("option", &self.option())
            .field("control", &self.control())
            .field("caps_lock", &self.caps_lock())
            .finish()
    }
}

// ============================================================================
// EventRecord
// ============================================================================

/// Safe wrapper around the Classic Mac OS EventRecord.
///
/// An event record contains all information about a single event from the
/// Event Manager queue.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::events::{EventRecord, event_kind, event_mask, wait_next_event};
///
/// let mut event = EventRecord::new();
/// while wait_next_event(event_mask::EVERY_EVENT, &mut event, 1) {
///     match event.what() {
///         event_kind::MOUSE_DOWN => {
///             let location = event.where_();
///             let mods = event.modifiers();
///             // Handle mouse click...
///         }
///         event_kind::KEY_DOWN => {
///             let (char_code, key_code) = event.key_codes();
///             // Handle key press...
///         }
///         _ => {}
///     }
/// }
/// ```
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct EventRecord(sys::EventRecord);

impl EventRecord {
    /// Create a new empty event record.
    ///
    /// Used to receive events from `get_next_event` or `wait_next_event`.
    #[inline]
    pub const fn new() -> Self {
        Self(sys::EventRecord {
            what: 0,
            message: 0,
            when: 0,
            where_: 0, // Point is now u32: (v << 16) | h
            modifiers: 0,
        })
    }

    /// Get the event kind/type.
    ///
    /// Compare against constants in `event_kind` module.
    #[inline]
    pub const fn what(&self) -> u16 {
        self.0.what
    }

    /// Get the event message.
    ///
    /// The meaning depends on the event type:
    /// - Mouse events: unused
    /// - Key events: character code (low byte), key code (high byte of low word)
    /// - Update/activate events: WindowRef pointer
    /// - Disk events: drive number (high word), result code (low word)
    #[inline]
    pub const fn message(&self) -> u32 {
        self.0.message
    }

    /// Get the event timestamp in ticks (1/60th second).
    #[inline]
    pub const fn when(&self) -> u32 {
        self.0.when
    }

    /// Get the mouse location in global coordinates.
    #[inline]
    pub fn where_(&self) -> Point {
        Point::from_sys(self.0.where_)
    }

    /// Get the raw modifier flags.
    ///
    /// For a more convenient interface, use `modifiers()`.
    #[inline]
    pub const fn modifiers_raw(&self) -> u16 {
        self.0.modifiers
    }

    /// Get the modifier key state.
    #[inline]
    pub const fn modifiers(&self) -> Modifiers {
        Modifiers(self.0.modifiers)
    }

    /// Check if this is a null (no event) event.
    #[inline]
    pub const fn is_null(&self) -> bool {
        self.0.what == event_kind::NULL_EVENT
    }

    /// Extract character code and key code from a key event.
    ///
    /// Returns `(char_code, key_code)` where:
    /// - `char_code` is the ASCII/MacRoman character
    /// - `key_code` is the virtual key code
    ///
    /// Only meaningful for key-down, key-up, and auto-key events.
    #[inline]
    pub const fn key_codes(&self) -> (u8, u8) {
        let char_code = (self.0.message & 0xFF) as u8;
        let key_code = ((self.0.message >> 8) & 0xFF) as u8;
        (char_code, key_code)
    }

    /// Get the WindowRef from an update or activate event.
    ///
    /// Only meaningful for update and activate events.
    #[inline]
    pub fn window(&self) -> sys::WindowRef {
        self.0.message as sys::WindowRef
    }

    /// Check if an activate event is activating (vs deactivating).
    ///
    /// Only meaningful for activate events.
    #[inline]
    pub const fn is_activating(&self) -> bool {
        self.0.modifiers & modifier_bits::ACTIVE_FLAG != 0
    }

    /// Get a pointer to the underlying sys::EventRecord for FFI calls.
    #[inline]
    pub fn as_ptr(&self) -> *const sys::EventRecord {
        &self.0
    }

    /// Get a mutable pointer to the underlying sys::EventRecord for FFI calls.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut sys::EventRecord {
        &mut self.0
    }
}

impl Default for EventRecord {
    fn default() -> Self {
        Self::new()
    }
}

impl core::fmt::Debug for EventRecord {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let what_name = match self.what() {
            event_kind::NULL_EVENT => "Null",
            event_kind::MOUSE_DOWN => "MouseDown",
            event_kind::MOUSE_UP => "MouseUp",
            event_kind::KEY_DOWN => "KeyDown",
            event_kind::KEY_UP => "KeyUp",
            event_kind::AUTO_KEY => "AutoKey",
            event_kind::UPDATE_EVT => "Update",
            event_kind::DISK_EVT => "Disk",
            event_kind::ACTIVATE_EVT => "Activate",
            event_kind::OS_EVT => "OS",
            event_kind::HIGH_LEVEL_EVT => "HighLevel",
            other => return write!(f, "EventRecord {{ what: {}, ... }}", other),
        };
        f.debug_struct("EventRecord")
            .field("what", &what_name)
            .field("message", &self.message())
            .field("when", &self.when())
            .field("where_", &self.where_())
            .field("modifiers", &self.modifiers())
            .finish()
    }
}

// ============================================================================
// Event Polling Functions
// ============================================================================

/// Poll for the next event without waiting.
///
/// Retrieves the next event from the queue if one is available.
/// This is a non-blocking call.
///
/// # Arguments
///
/// * `mask` - Event mask specifying which event types to accept.
///            Use `event_mask::EVERY_EVENT` for all events.
/// * `event` - Event record to receive the event data.
///
/// # Returns
///
/// `true` if an event was retrieved, `false` if no matching event was available.
///
/// # Example
///
/// ```rust,ignore
/// let mut event = EventRecord::new();
/// if get_next_event(event_mask::MOUSE_DOWN_MASK, &mut event) {
///     // Handle mouse down event
/// }
/// ```
#[inline]
pub fn get_next_event(mask: u16, event: &mut EventRecord) -> bool {
    unsafe { sys::GetNextEvent(mask, event.as_mut_ptr()) != 0 }
}

/// Wait for the next event with optional sleep.
///
/// This is the primary event-fetching function for MultiFinder-aware
/// applications. It yields CPU time to other applications when no events
/// are pending.
///
/// # Arguments
///
/// * `mask` - Event mask specifying which event types to accept.
/// * `event` - Event record to receive the event data.
/// * `sleep` - Number of ticks (1/60th second) to sleep if no events pending.
///             Use 0 for immediate return, or a small value like 1-6 for
///             responsive applications.
///
/// # Returns
///
/// `true` if an event was retrieved, `false` for null events (timeout/idle).
///
/// # Example
///
/// ```rust,ignore
/// let mut event = EventRecord::new();
/// loop {
///     let got_event = wait_next_event(event_mask::EVERY_EVENT, &mut event, 1);
///     if got_event {
///         // Handle the event
///     } else {
///         // Null event - do idle processing
///     }
/// }
/// ```
#[inline]
pub fn wait_next_event(mask: u16, event: &mut EventRecord, sleep: u32) -> bool {
    unsafe { sys::WaitNextEvent(mask, event.as_mut_ptr(), sleep, ptr::null_mut()) != 0 }
}

/// Wait for the next event with cursor region tracking.
///
/// Like `wait_next_event`, but also generates mouse-moved events when the
/// cursor leaves the specified region.
///
/// # Arguments
///
/// * `mask` - Event mask specifying which event types to accept.
/// * `event` - Event record to receive the event data.
/// * `sleep` - Number of ticks to sleep if no events pending.
/// * `mouse_rgn` - Region handle for cursor tracking, or null for no tracking.
///
/// # Returns
///
/// `true` if an event was retrieved, `false` for null events.
///
/// # Safety
///
/// The `mouse_rgn` must be a valid region handle or null.
#[inline]
pub unsafe fn wait_next_event_rgn(
    mask: u16,
    event: &mut EventRecord,
    sleep: u32,
    mouse_rgn: sys::RgnHandle,
) -> bool {
    sys::WaitNextEvent(mask, event.as_mut_ptr(), sleep, mouse_rgn) != 0
}

/// Check if an event is available without removing it.
///
/// Peeks at the event queue to see if a matching event exists.
///
/// # Arguments
///
/// * `mask` - Event mask specifying which event types to check for.
/// * `event` - Event record to receive the event data (if found).
///
/// # Returns
///
/// `true` if a matching event is available, `false` otherwise.
#[inline]
pub fn event_avail(mask: u16, event: &mut EventRecord) -> bool {
    unsafe { sys::EventAvail(mask, event.as_mut_ptr()) != 0 }
}

/// Remove events from the event queue.
///
/// # Arguments
///
/// * `which_mask` - Event types to remove.
/// * `stop_mask` - Event types to stop flushing at (0 to flush all matching).
#[inline]
pub fn flush_events(which_mask: u16, stop_mask: u16) {
    unsafe { sys::FlushEvents(which_mask, stop_mask) }
}

// ============================================================================
// Timing Functions
// ============================================================================

/// Get the double-click time threshold in ticks.
///
/// Two clicks within this interval are considered a double-click.
#[inline]
pub fn get_double_click_time() -> u32 {
    unsafe { sys::GetDblTime() }
}

/// Get the caret blink time in ticks.
///
/// Use this as the sleep time when editing text to ensure proper cursor blinking.
#[inline]
pub fn get_caret_time() -> u32 {
    unsafe { sys::GetCaretTime() }
}

// ============================================================================
// Mouse Functions (existing, kept for compatibility)
// ============================================================================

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

/// Get the current mouse position in global coordinates.
#[inline]
pub fn get_mouse() -> Point {
    let mut pt = Point::new(0, 0);
    unsafe { sys::GetMouse(pt.as_mut_ptr()) };
    pt
}

// ============================================================================
// Parsed Event Types
// ============================================================================

/// A parsed event for Rust-idiomatic pattern matching.
///
/// This enum provides a higher-level representation of Classic Mac OS events,
/// with type-safe variants for each event type. Use `EventRecord::parse()` to
/// convert a raw event record into this type.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::events::{Event, EventRecord, event_mask, wait_next_event};
///
/// let mut raw = EventRecord::new();
/// loop {
///     wait_next_event(event_mask::EVERY_EVENT, &mut raw, 1);
///     match raw.parse() {
///         Event::MouseDown(e) => {
///             println!("Click at ({}, {})", e.where_.h(), e.where_.v());
///         }
///         Event::KeyDown(e) => {
///             if e.modifiers.command() && e.char_code == b'q' {
///                 break;
///             }
///         }
///         Event::Update(window) => {
///             // Handle update
///         }
///         _ => {}
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// No event available (null event). Use this for idle processing.
    Null,
    /// Mouse button pressed.
    MouseDown(MouseEvent),
    /// Mouse button released.
    MouseUp(MouseEvent),
    /// Key pressed.
    KeyDown(KeyEvent),
    /// Key released.
    KeyUp(KeyEvent),
    /// Key auto-repeat (held down).
    AutoKey(KeyEvent),
    /// Window needs to be redrawn.
    Update(WindowRef),
    /// Disk inserted.
    Disk(DiskEvent),
    /// Window activated or deactivated.
    Activate(ActivateEvent),
    /// Application suspended (switched to background).
    Suspend,
    /// Application resumed (switched to foreground).
    Resume(ResumeEvent),
    /// Mouse moved outside the cursor region.
    MouseMoved(MouseMovedEvent),
    /// High-level event (Apple Event).
    HighLevel(HighLevelEvent),
    /// Unknown or unrecognized event.
    Unknown { what: u16, message: u32 },
}

/// Mouse event data (for MouseDown and MouseUp).
#[derive(Clone, Copy, Debug)]
pub struct MouseEvent {
    /// Mouse location in global coordinates.
    pub where_: Point,
    /// Event timestamp in ticks.
    pub when: u32,
    /// Modifier keys held during the event.
    pub modifiers: Modifiers,
}

impl MouseEvent {
    /// Find which window (and which part) the mouse click occurred in.
    ///
    /// This is a convenience method that calls [`find_window`] with the
    /// event's location.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// match event {
    ///     Event::MouseDown(mouse) => {
    ///         match mouse.find_window() {
    ///             WindowPart::Content(window) => {
    ///                 window.select();
    ///             }
    ///             WindowPart::Drag(window) => {
    ///                 window.drag(mouse.where_, &drag_bounds);
    ///             }
    ///             WindowPart::GoAway(window) => {
    ///                 if window.track_go_away(mouse.where_) {
    ///                     running = false;
    ///                 }
    ///             }
    ///             _ => {}
    ///         }
    ///     }
    ///     _ => {}
    /// }
    /// ```
    #[inline]
    pub fn find_window(&self) -> WindowPart {
        find_window(self.where_)
    }
}

/// Keyboard event data (for KeyDown, KeyUp, and AutoKey).
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    /// The character code (ASCII/MacRoman).
    pub char_code: u8,
    /// The virtual key code.
    pub key_code: u8,
    /// Event timestamp in ticks.
    pub when: u32,
    /// Modifier keys held during the event.
    pub modifiers: Modifiers,
}

impl KeyEvent {
    /// Check if this is a printable character (not a control key).
    pub fn is_printable(&self) -> bool {
        self.char_code >= 0x20 && self.char_code < 0x7F
    }

    /// Check if this is Return or Enter.
    pub fn is_return_or_enter(&self) -> bool {
        self.char_code == 0x0D || self.char_code == 0x03
    }

    /// Check if this is Tab.
    pub fn is_tab(&self) -> bool {
        self.char_code == 0x09
    }

    /// Check if this is Escape.
    pub fn is_escape(&self) -> bool {
        self.char_code == 0x1B
    }

    /// Check if this is Backspace/Delete.
    pub fn is_backspace(&self) -> bool {
        self.char_code == 0x08
    }
}

/// Disk inserted event data.
#[derive(Clone, Copy, Debug)]
pub struct DiskEvent {
    /// Drive number.
    pub drive_number: i16,
    /// Result code (0 = success, negative = error).
    pub result: i16,
    /// Event timestamp in ticks.
    pub when: u32,
}

/// Window activate/deactivate event data.
#[derive(Clone, Copy, Debug)]
pub struct ActivateEvent {
    /// The window being activated or deactivated.
    pub window: WindowRef,
    /// True if activating, false if deactivating.
    pub activating: bool,
    /// Event timestamp in ticks.
    pub when: u32,
    /// Modifier keys at the time of the event.
    pub modifiers: Modifiers,
}

/// Resume event data (application returning to foreground).
#[derive(Clone, Copy, Debug)]
pub struct ResumeEvent {
    /// Whether the clipboard may have changed while in background.
    pub clipboard_changed: bool,
    /// Event timestamp in ticks.
    pub when: u32,
}

/// Mouse moved event data.
#[derive(Clone, Copy, Debug)]
pub struct MouseMovedEvent {
    /// New mouse location in global coordinates.
    pub where_: Point,
    /// Event timestamp in ticks.
    pub when: u32,
    /// Modifier keys held during the event.
    pub modifiers: Modifiers,
}

/// High-level event data (Apple Events).
#[derive(Clone, Copy, Debug)]
pub struct HighLevelEvent {
    /// Event class (e.g., 'aevt' for Apple Events).
    pub event_class: u32,
    /// Event ID.
    pub event_id: u32,
    /// Event timestamp in ticks.
    pub when: u32,
}

// OS event sub-types (high byte of message)
mod os_evt_type {
    pub const SUSPEND_RESUME_MESSAGE: u8 = 0x01;
    pub const MOUSE_MOVED_MESSAGE: u8 = 0xFA;
}

// Suspend/resume flags (low byte of message for suspend/resume events)
mod suspend_resume_flags {
    pub const RESUME_FLAG: u32 = 1;
    pub const CONVERT_CLIPBOARD_FLAG: u32 = 2;
}

impl EventRecord {
    /// Parse the raw event record into a typed [`Event`].
    ///
    /// This converts the low-level EventRecord into a Rust-friendly enum
    /// that can be matched against with pattern matching.
    pub fn parse(&self) -> Event {
        match self.what() {
            event_kind::NULL_EVENT => Event::Null,
            event_kind::MOUSE_DOWN => Event::MouseDown(MouseEvent {
                where_: self.where_(),
                when: self.when(),
                modifiers: self.modifiers(),
            }),
            event_kind::MOUSE_UP => Event::MouseUp(MouseEvent {
                where_: self.where_(),
                when: self.when(),
                modifiers: self.modifiers(),
            }),
            event_kind::KEY_DOWN => {
                let (char_code, key_code) = self.key_codes();
                Event::KeyDown(KeyEvent {
                    char_code,
                    key_code,
                    when: self.when(),
                    modifiers: self.modifiers(),
                })
            }
            event_kind::KEY_UP => {
                let (char_code, key_code) = self.key_codes();
                Event::KeyUp(KeyEvent {
                    char_code,
                    key_code,
                    when: self.when(),
                    modifiers: self.modifiers(),
                })
            }
            event_kind::AUTO_KEY => {
                let (char_code, key_code) = self.key_codes();
                Event::AutoKey(KeyEvent {
                    char_code,
                    key_code,
                    when: self.when(),
                    modifiers: self.modifiers(),
                })
            }
            event_kind::UPDATE_EVT => Event::Update(WindowRef::from_ptr(self.window())),
            event_kind::DISK_EVT => {
                let message = self.message();
                Event::Disk(DiskEvent {
                    drive_number: (message >> 16) as i16,
                    result: message as i16,
                    when: self.when(),
                })
            }
            event_kind::ACTIVATE_EVT => Event::Activate(ActivateEvent {
                window: WindowRef::from_ptr(self.window()),
                activating: self.is_activating(),
                when: self.when(),
                modifiers: self.modifiers(),
            }),
            event_kind::OS_EVT => {
                // OS events encode the sub-type in the high byte of message
                let message = self.message();
                let sub_type = ((message >> 24) & 0xFF) as u8;
                match sub_type {
                    os_evt_type::SUSPEND_RESUME_MESSAGE => {
                        if message & suspend_resume_flags::RESUME_FLAG != 0 {
                            Event::Resume(ResumeEvent {
                                clipboard_changed: message
                                    & suspend_resume_flags::CONVERT_CLIPBOARD_FLAG
                                    != 0,
                                when: self.when(),
                            })
                        } else {
                            Event::Suspend
                        }
                    }
                    os_evt_type::MOUSE_MOVED_MESSAGE => Event::MouseMoved(MouseMovedEvent {
                        where_: self.where_(),
                        when: self.when(),
                        modifiers: self.modifiers(),
                    }),
                    _ => Event::Unknown {
                        what: self.what(),
                        message,
                    },
                }
            }
            event_kind::HIGH_LEVEL_EVT => Event::HighLevel(HighLevelEvent {
                // For high-level events, the event class and ID are stored differently
                event_class: self.message(),
                event_id: 0, // Would need to look at the Apple Event itself
                when: self.when(),
            }),
            _ => Event::Unknown {
                what: self.what(),
                message: self.message(),
            },
        }
    }
}

// ============================================================================
// Window Part Detection
// ============================================================================

/// Window part codes returned by [`find_window`].
mod window_part_code {
    /// Click on desktop (not in any window).
    pub const IN_DESK: i16 = 0;
    /// Click in menu bar.
    pub const IN_MENU_BAR: i16 = 1;
    /// Click in a system window (desk accessory).
    pub const IN_SYS_WINDOW: i16 = 2;
    /// Click in window content area.
    pub const IN_CONTENT: i16 = 3;
    /// Click in window drag region (title bar).
    pub const IN_DRAG: i16 = 4;
    /// Click in window grow box (resize).
    pub const IN_GROW: i16 = 5;
    /// Click in window close box.
    pub const IN_GO_AWAY: i16 = 6;
    /// Click in window zoom-in box.
    pub const IN_ZOOM_IN: i16 = 7;
    /// Click in window zoom-out box.
    pub const IN_ZOOM_OUT: i16 = 8;
}

/// Result of [`find_window`] - identifies where a mouse click occurred.
///
/// This enum provides a Rust-idiomatic way to handle the result of the
/// Window Manager's `FindWindow` function.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::events::{find_window, WindowPart};
///
/// match find_window(click_point) {
///     WindowPart::MenuBar => {
///         // Handle menu bar click
///     }
///     WindowPart::Content(window) => {
///         // Handle click in window content
///     }
///     WindowPart::GoAway(window) => {
///         // Handle close box click
///     }
///     _ => {}
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub enum WindowPart {
    /// Click on desktop (not in any window or menu bar).
    Desktop,
    /// Click in menu bar.
    MenuBar,
    /// Click in a system window (desk accessory).
    SystemWindow(WindowRef),
    /// Click in window content area.
    Content(WindowRef),
    /// Click in window drag region (title bar).
    Drag(WindowRef),
    /// Click in window grow box (resize corner).
    Grow(WindowRef),
    /// Click in window close box.
    GoAway(WindowRef),
    /// Click in window zoom-in box.
    ZoomIn(WindowRef),
    /// Click in window zoom-out box.
    ZoomOut(WindowRef),
}

impl WindowPart {
    /// Get the associated window, if any.
    ///
    /// Returns `None` for `Desktop` and `MenuBar`.
    pub fn window(&self) -> Option<WindowRef> {
        match *self {
            Self::Desktop | Self::MenuBar => None,
            Self::SystemWindow(w)
            | Self::Content(w)
            | Self::Drag(w)
            | Self::Grow(w)
            | Self::GoAway(w)
            | Self::ZoomIn(w)
            | Self::ZoomOut(w) => Some(w),
        }
    }

    /// Check if the click was in a window (not desktop or menu bar).
    pub fn is_in_window(&self) -> bool {
        self.window().is_some()
    }
}

/// Find which window and part contains the given point.
///
/// This is the primary function for dispatching mouse-down events. Given a
/// point in global coordinates (from `EventRecord::where_()`), it returns
/// which window part was clicked.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::events::{find_window, WindowPart, EventRecord, event_kind};
///
/// // In your event loop:
/// if event.what() == event_kind::MOUSE_DOWN {
///     match find_window(event.where_()) {
///         WindowPart::MenuBar => {
///             let selection = menu_select(event.where_());
///             handle_menu(selection);
///         }
///         WindowPart::Content(window) => {
///             // Handle content click
///         }
///         WindowPart::Drag(window) => {
///             window.drag(event.where_(), &drag_bounds);
///         }
///         WindowPart::GoAway(window) => {
///             if window.track_go_away(event.where_()) {
///                 window.dispose();
///             }
///         }
///         _ => {}
///     }
/// }
/// ```
pub fn find_window(point: Point) -> WindowPart {
    let mut window_ref: sys::WindowRef = ptr::null_mut();
    let part_code = unsafe { sys::FindWindow(point.to_sys(), &mut window_ref) };

    match part_code {
        window_part_code::IN_DESK => WindowPart::Desktop,
        window_part_code::IN_MENU_BAR => WindowPart::MenuBar,
        window_part_code::IN_SYS_WINDOW => WindowPart::SystemWindow(WindowRef::from_ptr(window_ref)),
        window_part_code::IN_CONTENT => WindowPart::Content(WindowRef::from_ptr(window_ref)),
        window_part_code::IN_DRAG => WindowPart::Drag(WindowRef::from_ptr(window_ref)),
        window_part_code::IN_GROW => WindowPart::Grow(WindowRef::from_ptr(window_ref)),
        window_part_code::IN_GO_AWAY => WindowPart::GoAway(WindowRef::from_ptr(window_ref)),
        window_part_code::IN_ZOOM_IN => WindowPart::ZoomIn(WindowRef::from_ptr(window_ref)),
        window_part_code::IN_ZOOM_OUT => WindowPart::ZoomOut(WindowRef::from_ptr(window_ref)),
        _ => WindowPart::Desktop, // Unknown part code, treat as desktop
    }
}
