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
use crate::windows::WindowId;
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
        self.0.what as u16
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
        self.0.message as u32
    }

    /// Get the event timestamp in ticks (1/60th second).
    #[inline]
    pub const fn when(&self) -> u32 {
        self.0.when as u32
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
        self.0.modifiers as u16
    }

    /// Get the modifier key state.
    #[inline]
    pub const fn modifiers(&self) -> Modifiers {
        Modifiers(self.0.modifiers as u16)
    }

    /// Check if this is a null (no event) event.
    #[inline]
    pub const fn is_null(&self) -> bool {
        self.0.what as u16 == event_kind::NULL_EVENT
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
        self.0.modifiers as u16 & modifier_bits::ACTIVE_FLAG != 0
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
    crate::main_thread::assert_main("events::get_next_event");
    // With std: the console window's text has been seen (see `console`).
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    crate::console::mark_seen();
    // The memory reserve back, when the heap has the room (`mem`).
    crate::mem::restore_reserve();
    unsafe { sys::GetNextEvent(mask as i16, event.as_mut_ptr()) != 0 }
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
    crate::main_thread::assert_main("events::wait_next_event");
    unsafe { wait_next_event_raw(mask, event, sleep, ptr::null_mut()) }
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
    wait_next_event_raw(mask, event, sleep, mouse_rgn)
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
    crate::main_thread::assert_main("events::event_avail");
    unsafe { sys::EventAvail(mask as i16, event.as_mut_ptr()) != 0 }
}

/// Remove events from the event queue.
///
/// # Arguments
///
/// * `which_mask` - Event types to remove.
/// * `stop_mask` - Event types to stop flushing at (0 to flush all matching).
#[inline]
pub fn flush_events(which_mask: u16, stop_mask: u16) {
    crate::main_thread::assert_main("events::flush_events");
    unsafe { sys::FlushEvents(which_mask as i16, stop_mask as i16) }
}

// ============================================================================
// Timing Functions
// ============================================================================

/// Get the double-click time threshold in ticks.
///
/// Two clicks within this interval are considered a double-click.
#[inline]
pub fn get_double_click_time() -> u32 {
    crate::main_thread::assert_main("events::get_double_click_time");
    unsafe { sys::GetDblTime() as u32 }
}

/// Get the caret blink time in ticks.
///
/// Use this as the sleep time when editing text to ensure proper cursor blinking.
#[inline]
pub fn get_caret_time() -> u32 {
    crate::main_thread::assert_main("events::get_caret_time");
    unsafe { sys::GetCaretTime() as u32 }
}

// ============================================================================
// Mouse Functions (existing, kept for compatibility)
// ============================================================================

/// Check if the mouse button is currently pressed.
///
/// Returns `true` if the mouse button is down.
#[inline]
pub fn button() -> bool {
    crate::main_thread::assert_main("events::button");
    unsafe { sys::Button() != 0 }
}

/// Check if the mouse button is still down.
///
/// Returns `true` if the mouse button is still pressed since the last event.
#[inline]
pub fn still_down() -> bool {
    crate::main_thread::assert_main("events::still_down");
    unsafe { sys::StillDown() != 0 }
}

/// Wait for the mouse button to be released.
///
/// Returns `true` if the mouse button was released before the call returned.
#[inline]
pub fn wait_mouse_up() -> bool {
    crate::main_thread::assert_main("events::wait_mouse_up");
    unsafe { sys::WaitMouseUp() != 0 }
}

/// Get the current mouse position in global coordinates.
#[inline]
pub fn get_mouse() -> Point {
    crate::main_thread::assert_main("events::get_mouse");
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
///             println!("Click at ({}, {})", e.location().h(), e.location().v());
///         }
///         Event::KeyDown(e) => {
///             if e.modifiers().command() && e.char_code() == b'q' {
///                 break;
///             }
///         }
///         Event::Update(id) => {
///             // id is a WindowId - compare with your handles
///             if self.main_window == id {
///                 self.draw_main(ctx);
///             }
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
    Update(WindowId),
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
    location: Point,
    when: u32,
    modifiers: Modifiers,
}

impl MouseEvent {
    /// Create a new mouse event (internal use only).
    pub(crate) fn new(location: Point, when: u32, modifiers: Modifiers) -> Self {
        Self {
            location,
            when,
            modifiers,
        }
    }

    /// Get the mouse location in global coordinates.
    #[inline]
    pub fn location(&self) -> Point {
        self.location
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }

    /// Get the modifier keys held during the event.
    #[inline]
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// Find which window (and which part) the mouse click occurred in.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// match event {
    ///     Event::MouseDown(mouse) => {
    ///         match mouse.find_window() {
    ///             WindowPart::Content(id) => {
    ///                 id.select();
    ///             }
    ///             WindowPart::Drag(id) => {
    ///                 id.drag(mouse.location(), &drag_bounds);
    ///             }
    ///             WindowPart::GoAway(id) => {
    ///                 if id.track_go_away(mouse.location()) {
    ///                     // Close the matching window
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
        find_window(self.location)
    }
}

/// Keyboard event data (for KeyDown, KeyUp, and AutoKey).
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    char_code: u8,
    key_code: u8,
    when: u32,
    modifiers: Modifiers,
}

impl KeyEvent {
    /// Create a new key event (internal use only).
    pub(crate) fn new(char_code: u8, key_code: u8, when: u32, modifiers: Modifiers) -> Self {
        Self {
            char_code,
            key_code,
            when,
            modifiers,
        }
    }

    /// Get the character code (ASCII/MacRoman).
    #[inline]
    pub fn char_code(&self) -> u8 {
        self.char_code
    }

    /// Get the virtual key code.
    #[inline]
    pub fn key_code(&self) -> u8 {
        self.key_code
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }

    /// Get the modifier keys held during the event.
    #[inline]
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// Check if this is a printable character (not a control key).
    #[inline]
    pub fn is_printable(&self) -> bool {
        self.char_code >= 0x20 && self.char_code < 0x7F
    }

    /// Check if this is Return or Enter.
    #[inline]
    pub fn is_return_or_enter(&self) -> bool {
        self.char_code == 0x0D || self.char_code == 0x03
    }

    /// Check if this is Tab.
    #[inline]
    pub fn is_tab(&self) -> bool {
        self.char_code == 0x09
    }

    /// Check if this is Escape.
    #[inline]
    pub fn is_escape(&self) -> bool {
        self.char_code == 0x1B
    }

    /// Check if this is Backspace/Delete.
    #[inline]
    pub fn is_backspace(&self) -> bool {
        self.char_code == 0x08
    }
}

/// Disk inserted event data.
#[derive(Clone, Copy, Debug)]
pub struct DiskEvent {
    drive_number: i16,
    result: i16,
    when: u32,
}

impl DiskEvent {
    /// Create a new disk event (internal use only).
    pub(crate) fn new(drive_number: i16, result: i16, when: u32) -> Self {
        Self {
            drive_number,
            result,
            when,
        }
    }

    /// Get the drive number.
    #[inline]
    pub fn drive_number(&self) -> i16 {
        self.drive_number
    }

    /// Get the result code (0 = success, negative = error).
    #[inline]
    pub fn result(&self) -> i16 {
        self.result
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }
}

/// Window activate/deactivate event data.
#[derive(Clone, Copy, Debug)]
pub struct ActivateEvent {
    window: WindowId,
    activating: bool,
    when: u32,
    modifiers: Modifiers,
}

impl ActivateEvent {
    /// Create a new activate event (internal use only).
    pub(crate) fn new(window: WindowId, activating: bool, when: u32, modifiers: Modifiers) -> Self {
        Self {
            window,
            activating,
            when,
            modifiers,
        }
    }

    /// Get the window being activated or deactivated.
    #[inline]
    pub fn window(&self) -> WindowId {
        self.window
    }

    /// Returns true if the window is being activated, false if deactivating.
    #[inline]
    pub fn is_activating(&self) -> bool {
        self.activating
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }

    /// Get the modifier keys at the time of the event.
    #[inline]
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }
}

/// Resume event data (application returning to foreground).
#[derive(Clone, Copy, Debug)]
pub struct ResumeEvent {
    clipboard_changed: bool,
    when: u32,
}

impl ResumeEvent {
    /// Create a new resume event (internal use only).
    pub(crate) fn new(clipboard_changed: bool, when: u32) -> Self {
        Self {
            clipboard_changed,
            when,
        }
    }

    /// Returns true if the clipboard may have changed while in background.
    #[inline]
    pub fn clipboard_changed(&self) -> bool {
        self.clipboard_changed
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }
}

/// Mouse moved event data.
#[derive(Clone, Copy, Debug)]
pub struct MouseMovedEvent {
    location: Point,
    when: u32,
    modifiers: Modifiers,
}

impl MouseMovedEvent {
    /// Create a new mouse moved event (internal use only).
    pub(crate) fn new(location: Point, when: u32, modifiers: Modifiers) -> Self {
        Self {
            location,
            when,
            modifiers,
        }
    }

    /// Get the mouse location in global coordinates.
    #[inline]
    pub fn location(&self) -> Point {
        self.location
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }

    /// Get the modifier keys held during the event.
    #[inline]
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }
}

/// High-level event data (Apple Events).
#[derive(Clone, Copy, Debug)]
pub struct HighLevelEvent {
    event_class: u32,
    event_id: u32,
    when: u32,
}

impl HighLevelEvent {
    /// Create a new high-level event (internal use only).
    pub(crate) fn new(event_class: u32, event_id: u32, when: u32) -> Self {
        Self {
            event_class,
            event_id,
            when,
        }
    }

    /// Get the event class (e.g., 'aevt' for Apple Events).
    #[inline]
    pub fn event_class(&self) -> u32 {
        self.event_class
    }

    /// Get the event ID.
    #[inline]
    pub fn event_id(&self) -> u32 {
        self.event_id
    }

    /// Get the event timestamp in ticks.
    #[inline]
    pub fn when(&self) -> u32 {
        self.when
    }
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
            event_kind::MOUSE_DOWN => Event::MouseDown(MouseEvent::new(
                self.where_(),
                self.when(),
                self.modifiers(),
            )),
            event_kind::MOUSE_UP => Event::MouseUp(MouseEvent::new(
                self.where_(),
                self.when(),
                self.modifiers(),
            )),
            event_kind::KEY_DOWN => {
                let (char_code, key_code) = self.key_codes();
                Event::KeyDown(KeyEvent::new(
                    char_code,
                    key_code,
                    self.when(),
                    self.modifiers(),
                ))
            }
            event_kind::KEY_UP => {
                let (char_code, key_code) = self.key_codes();
                Event::KeyUp(KeyEvent::new(
                    char_code,
                    key_code,
                    self.when(),
                    self.modifiers(),
                ))
            }
            event_kind::AUTO_KEY => {
                let (char_code, key_code) = self.key_codes();
                Event::AutoKey(KeyEvent::new(
                    char_code,
                    key_code,
                    self.when(),
                    self.modifiers(),
                ))
            }
            // Safety: an update or activate event from the Toolbox names an
            // open window (an `EventRecord` is only filled by the Toolbox).
            event_kind::UPDATE_EVT => Event::Update(unsafe { WindowId::from_ptr(self.window()) }),
            event_kind::DISK_EVT => {
                let message = self.message();
                Event::Disk(DiskEvent::new(
                    (message >> 16) as i16,
                    message as i16,
                    self.when(),
                ))
            }
            event_kind::ACTIVATE_EVT => Event::Activate(ActivateEvent::new(
                unsafe { WindowId::from_ptr(self.window()) },
                self.is_activating(),
                self.when(),
                self.modifiers(),
            )),
            event_kind::OS_EVT => {
                // OS events encode the sub-type in the high byte of message
                let message = self.message();
                let sub_type = ((message >> 24) & 0xFF) as u8;
                match sub_type {
                    os_evt_type::SUSPEND_RESUME_MESSAGE => {
                        if message & suspend_resume_flags::RESUME_FLAG != 0 {
                            Event::Resume(ResumeEvent::new(
                                message & suspend_resume_flags::CONVERT_CLIPBOARD_FLAG != 0,
                                self.when(),
                            ))
                        } else {
                            Event::Suspend
                        }
                    }
                    os_evt_type::MOUSE_MOVED_MESSAGE => Event::MouseMoved(MouseMovedEvent::new(
                        self.where_(),
                        self.when(),
                        self.modifiers(),
                    )),
                    _ => Event::Unknown {
                        what: self.what(),
                        message,
                    },
                }
            }
            event_kind::HIGH_LEVEL_EVT => Event::HighLevel(HighLevelEvent::new(
                self.message(),
                0, // Would need to look at the Apple Event itself
                self.when(),
            )),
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
pub mod window_part_code {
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
///     WindowPart::Content(id) => {
///         // Compare id to your handles
///         if self.main_window == id {
///             id.select();
///         }
///     }
///     WindowPart::GoAway(id) => {
///         // Handle close box click
///         if id.track_go_away(click_point) {
///             // Window should be closed
///         }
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
    SystemWindow(WindowId),
    /// Click in window content area.
    Content(WindowId),
    /// Click in window drag region (title bar).
    Drag(WindowId),
    /// Click in window grow box (resize corner).
    Grow(WindowId),
    /// Click in window close box.
    GoAway(WindowId),
    /// Click in window zoom-in box.
    ZoomIn(WindowId),
    /// Click in window zoom-out box.
    ZoomOut(WindowId),
}

/// Result of calling [`WindowPart::default_behavior`].
#[derive(Clone, Copy, Debug)]
pub enum DefaultBehaviorResult {
    /// No special action needed.
    None,
    /// The close box was clicked and confirmed - application should close this window.
    /// The `WindowId` identifies which window should be closed.
    CloseRequested(WindowId),
}

impl WindowPart {
    /// Get the associated window id, if any.
    ///
    /// Returns `None` for `Desktop` and `MenuBar`.
    pub fn window(&self) -> Option<WindowId> {
        match self {
            Self::Desktop | Self::MenuBar => None,
            Self::SystemWindow(id)
            | Self::Content(id)
            | Self::Drag(id)
            | Self::Grow(id)
            | Self::GoAway(id)
            | Self::ZoomIn(id)
            | Self::ZoomOut(id) => Some(*id),
        }
    }

    /// Check if the click was in a window (not desktop or menu bar).
    pub fn is_in_window(&self) -> bool {
        self.window().is_some()
    }

    /// Perform the default behavior for this window part click.
    ///
    /// This handles the standard window management operations:
    /// - **Content**: Selects (brings to front) the window
    /// - **Drag**: Drags the window within the given bounds
    /// - **GoAway**: Tracks the close box and returns `CloseRequested` if confirmed
    ///
    /// For other window parts (Desktop, MenuBar, Grow, Zoom, etc.), this does nothing
    /// and returns `None` - you should handle those cases yourself.
    ///
    /// **Note**: Menu bar clicks are handled automatically by the event loop when using
    /// `MacApp::run()` with the `Application` trait. They are dispatched to your
    /// `menu_command()` method with the typed selection.
    ///
    /// # Arguments
    ///
    /// * `mouse` - The mouse event that triggered this click
    /// * `drag_bounds` - The rectangle limiting window dragging (typically screen bounds with menu bar excluded)
    ///
    /// # Returns
    ///
    /// - `DefaultBehaviorResult::None` for most cases
    /// - `DefaultBehaviorResult::CloseRequested(id)` when the close box was clicked and confirmed
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
    ///     match event.find_window().default_behavior(&event, &ctx.drag_bounds()) {
    ///         DefaultBehaviorResult::CloseRequested(id) => {
    ///             // Find and close the matching window
    ///             if self.main_window == id {
    ///                 ctx.close_window(self.main_window.take().unwrap());
    ///             }
    ///         }
    ///         DefaultBehaviorResult::None => {}
    ///     }
    /// }
    /// ```
    pub fn default_behavior(
        self,
        mouse: &MouseEvent,
        drag_bounds: &crate::quickdraw::Rect,
    ) -> DefaultBehaviorResult {
        match self {
            Self::Content(id) => {
                id.select();
                DefaultBehaviorResult::None
            }
            Self::Drag(id) => {
                id.drag(mouse.location(), drag_bounds);
                DefaultBehaviorResult::None
            }
            Self::GoAway(id) => {
                if id.track_go_away(mouse.location()) {
                    DefaultBehaviorResult::CloseRequested(id)
                } else {
                    DefaultBehaviorResult::None
                }
            }
            Self::ZoomIn(id) => {
                if id.track_box(mouse.location(), window_part_code::IN_ZOOM_IN) {
                    id.zoom(window_part_code::IN_ZOOM_IN, true);
                }
                DefaultBehaviorResult::None
            }
            Self::ZoomOut(id) => {
                if id.track_box(mouse.location(), window_part_code::IN_ZOOM_OUT) {
                    id.zoom(window_part_code::IN_ZOOM_OUT, true);
                }
                DefaultBehaviorResult::None
            }
            // Other cases (Desktop, MenuBar, Grow, etc.) - do nothing
            _ => DefaultBehaviorResult::None,
        }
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
///             // Menu bar clicks are handled automatically by MacApp::run()
///             // via the menu_command() trait method
///         }
///         WindowPart::Content(id) => {
///             // Compare id to your handles
///             if self.main_window == id {
///                 id.select();
///             }
///         }
///         WindowPart::Drag(id) => {
///             id.drag(event.where_(), &drag_bounds);
///         }
///         WindowPart::GoAway(id) => {
///             if id.track_go_away(event.where_()) {
///                 // Close the matching window handle
///             }
///         }
///         _ => {}
///     }
/// }
/// ```
pub fn find_window(point: Point) -> WindowPart {
    crate::main_thread::assert_main("events::find_window");
    let mut window_ref: sys::WindowRef = ptr::null_mut();
    let part_code = unsafe { sys::FindWindow(point.to_sys(), &mut window_ref) };
    // Safety (`WindowId::from_ptr` below): `FindWindow` names an open window.

    match part_code {
        window_part_code::IN_DESK => WindowPart::Desktop,
        window_part_code::IN_MENU_BAR => WindowPart::MenuBar,
        window_part_code::IN_SYS_WINDOW => WindowPart::SystemWindow(unsafe { WindowId::from_ptr(window_ref) }),
        window_part_code::IN_CONTENT => WindowPart::Content(unsafe { WindowId::from_ptr(window_ref) }),
        window_part_code::IN_DRAG => WindowPart::Drag(unsafe { WindowId::from_ptr(window_ref) }),
        window_part_code::IN_GROW => WindowPart::Grow(unsafe { WindowId::from_ptr(window_ref) }),
        window_part_code::IN_GO_AWAY => WindowPart::GoAway(unsafe { WindowId::from_ptr(window_ref) }),
        window_part_code::IN_ZOOM_IN => WindowPart::ZoomIn(unsafe { WindowId::from_ptr(window_ref) }),
        window_part_code::IN_ZOOM_OUT => WindowPart::ZoomOut(unsafe { WindowId::from_ptr(window_ref) }),
        _ => WindowPart::Desktop, // Unknown part code, treat as desktop
    }
}

/// `WaitNextEvent`, or on a system without it (see [`crate::compat`]) what
/// programs did before: `SystemTask` and `GetNextEvent`.
#[inline]
unsafe fn wait_next_event_raw(
    mask: u16,
    event: &mut EventRecord,
    sleep: u32,
    mouse_rgn: sys::RgnHandle,
) -> bool {
    // With std: the console window's text has been seen (see `console`).
    #[cfg(all(feature = "std", not(target_os = "aux")))]
    crate::console::mark_seen();
    // The memory reserve back, when the heap has the room (`mem`).
    crate::mem::restore_reserve();
    if crate::compat::has_wait_next_event() {
        sys::WaitNextEvent(mask as i16, event.as_mut_ptr(), sleep as i32, mouse_rgn) != 0
    } else {
        sys::SystemTask();
        sys::GetNextEvent(mask as i16, event.as_mut_ptr()) != 0
    }
}

/// Let the program's other threads run until each has waited once (feature
/// `std`). std's threads are the Thread Manager's cooperative threads: they
/// run only when the running thread waits, and `WaitNextEvent` does not let
/// them. An event loop calls this before it asks for the next event, as the
/// framework's do. Where there is no Thread Manager (before System 7, or a
/// Macintosh Plus) it returns at once, and so it does where std's threads
/// are Multiprocessing Services tasks (PowerPC, MPLibrary): they run beside
/// the main thread, and a yield would only wait out their time slices (it
/// doubled the longest UI freeze of e2e_window).
#[cfg(feature = "std")]
#[inline]
pub fn yield_to_threads() {
    crate::main_thread::assert_main("events::yield_to_threads");
    // The program is about to ask for an event (see `console::mark_seen`).
    #[cfg(not(target_os = "aux"))]
    crate::console::mark_seen();
    // Preemptive threads (Multiprocessing Services) run without it; the
    // main thread's MPYield would only wait out their time slices.
    #[cfg(not(target_os = "aux"))]
    if crate::main_thread::__mac_thread_mode() == 2 {
        return;
    }
    std::thread::yield_now()
}

/// Post an application-defined event (`app1Evt`, `app2Evt` or `app3Evt` for
/// `number` 1, 2 or 3) with `message`. It comes back from the event loop as
/// `Event::Unknown { what: 11 + number, message }`, which lets code that has
/// no event of its own (an idle handler, a timer) act where events are
/// handled. False when `number` is not 1 to 3 or the event queue is full.
pub fn post_app_event(number: u8, message: u32) -> bool {
    crate::main_thread::assert_main("events::post_app_event");
    if !(1..=3).contains(&number) {
        return false;
    }
    unsafe { sys::PostEvent(11 + number as i16, message) == 0 }
}

// Not Send and not Sync: an update or activate event names a window, and
// `parse` hands it out as a `WindowId`, which is the main thread's (see
// crate::main_thread).
impl !Send for EventRecord {}
impl !Sync for EventRecord {}

/// Has the program get this key as if the user had typed it: a character of
/// Mac OS Roman (`b'\r'` for Return), without modifiers. For a test, or to
/// answer a dialog that is about to open. `false` when the event queue is
/// full.
pub fn post_key(character: u8) -> bool {
    crate::main_thread::assert_main("events::post_key");
    const KEY_DOWN: i16 = 3;
    // Dialogs tell Escape from Clear, which has the same character, by the key.
    let key: u32 = match character {
        b'\r' => 0x24,
        b'\t' => 0x30,
        0x08 => 0x33,
        0x1B => 0x35,
        0x03 => 0x4C,
        _ => 0,
    };
    // SAFETY: an event without pointers.
    unsafe { sys::PostEvent(KEY_DOWN, (key << 8 | character as u32) as _) == 0 }
}

/// Whether Command-period is held down at this moment, which means stop, also
/// while another program gets the keys.
#[inline]
pub fn command_period() -> bool {
    crate::main_thread::assert_main("events::command_period");
    let mut keys = [0u8; 16];
    // SAFETY: room for the 128 bits of a KeyMap.
    unsafe { sys::GetKeys(keys.as_mut_ptr()) };
    let down = |code: usize| keys[code / 8] >> (code % 8) & 1 != 0;
    down(0x37) && down(0x2F)
}
