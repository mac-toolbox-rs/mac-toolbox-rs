//! Event types for the application framework.
//!
//! This module re-exports event types from `mac_toolbox_core::events` for
//! convenient use with the application framework.
//!
//! # Core Event Types
//!
//! - [`Event`] - The parsed event enum for pattern matching
//! - [`EventRecord`] - Raw event record from the Event Manager
//! - [`MouseEvent`] - Mouse button events
//! - [`KeyEvent`] - Keyboard events
//! - [`ActivateEvent`] - Window activate/deactivate events
//! - [`WindowPart`] - Window part identification from `find_window()`
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_app::prelude::*;
//!
//! impl Application<MyMenu> for MyApp {
//!     fn mouse_down(&mut self, event: MouseEvent, ctx: &mut EventContext) {
//!         match event.find_window().default_behavior(&event, &ctx.drag_bounds()) {
//!             DefaultBehaviorResult::CloseRequested(id) => {
//!                 if self.main_window == id {
//!                     ctx.close_window(self.main_window.take().unwrap());
//!                 }
//!             }
//!             DefaultBehaviorResult::None => {}
//!         }
//!     }
//!
//!     fn key_down(&mut self, event: KeyEvent, ctx: &mut EventContext) {
//!         if event.modifiers().command() && event.char_code() == b'q' {
//!             ctx.quit();
//!         }
//!     }
//! }
//! ```

// Re-export all event types from core
pub use mac_toolbox_core::events::{
    // Parsed event types
    ActivateEvent, DiskEvent, Event, HighLevelEvent, KeyEvent, Modifiers, MouseEvent,
    MouseMovedEvent, ResumeEvent,
    // Raw event handling
    EventRecord,
    // Window part detection
    find_window, DefaultBehaviorResult, WindowPart,
    // Event constants
    event_kind, event_mask, window_part_code,
    // Polling functions
    event_avail, flush_events, get_next_event, wait_next_event,
    // Timing
    get_caret_time, get_double_click_time,
    // Mouse state
    button, get_mouse, still_down, wait_mouse_up,
};
