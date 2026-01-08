//! Application runtime and event handling.
//!
//! This module provides the runtime components for the new manager-based
//! framework:
//!
//! - [`Application`] - Trait for building event-driven applications
//! - [`Event`] - Extended event enum including menu selections
//! - [`Command`] - Return type for event handlers
//! - [`RawMenuSelection`] - Raw menu selection data

mod application;
mod command;
mod event_loop;

pub use application::{
    Application, Event, FromRawMenuSelection, RawMenuSelection, RawMenuSelectionExt,
};
pub use command::Command;
pub use event_loop::run_app;
