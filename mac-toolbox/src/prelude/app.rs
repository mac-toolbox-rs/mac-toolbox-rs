//! Application framework types (opt-in).
//!
//! This module is NOT included in `prelude::*`. Import explicitly when
//! building event-driven applications:
//!
//! ```rust,ignore
//! use mac_toolbox::prelude::*;
//! use mac_toolbox::prelude::app::*;
//! ```
//!
//! For simple applications that don't need the event loop framework,
//! you can use the Toolbox APIs directly without importing this module.

pub use crate::app::{Application, ControlFlow, EventContext, MacApp};
