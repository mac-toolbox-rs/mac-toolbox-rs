//! QuickDraw graphics types and functions.
//!
//! Re-exports from the QuickDraw Manager (QuickDraw.h).

pub use crate::quickdraw::{set_port, GraphicsPen, Pattern, Point, QuickDraw, RGBColor, Rect};
pub use crate::quickdraw::{cursor_id, get_cursor, random, set_arrow_cursor, set_cursor, CursorHandle};
