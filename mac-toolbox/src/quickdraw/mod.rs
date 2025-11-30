//! QuickDraw graphics support for Classic Mac OS.
//!
//! QuickDraw is the graphics system used by Classic Mac OS. It requires
//! applications to provide storage for [`QDGlobals`] and call [`init_graf`]
//! before using any QuickDraw functions.
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::quickdraw::{QDGlobals, init_graf, Pattern};
//! use mac_toolbox_macros::mac_main;
//!
//! // Global storage for QuickDraw
//! static mut QD: QDGlobals = QDGlobals::new();
//!
//! #[mac_main]
//! fn main() {
//!     unsafe {
//!         // Initialize QuickDraw - required before any graphics operations
//!         init_graf(&mut QD);
//!
//!         // Access initialized patterns from globals
//!         let black = QD.black();
//!
//!         // Or use compile-time pattern constants
//!         let white = Pattern::WHITE;
//!     }
//! }
//! ```

mod globals;
mod types;

pub use globals::{init_graf, QDGlobals};
pub use types::Pattern;
