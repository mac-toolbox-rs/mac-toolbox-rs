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

mod drawing;
mod globals;
mod types;

pub use drawing::{
    clip_rect, erase_oval, erase_rect, erase_round_rect, fill_oval, fill_round_rect, frame_oval,
    frame_rect, frame_round_rect, get_pen, inset_rect, invert_oval, invert_round_rect, line,
    line_to, move_by, move_to, offset_rect, paint_oval, paint_rect, paint_round_rect, pen_mode,
    pen_normal, pen_pat, pen_size, set_rect, Point, Rect, PAT_BIC, PAT_COPY, PAT_OR, PAT_XOR,
    SRC_BIC, SRC_COPY, SRC_OR, SRC_XOR,
};
pub use globals::{init_graf, QDGlobals};
pub use types::Pattern;
