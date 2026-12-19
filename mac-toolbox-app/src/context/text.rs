//! Text subsystem - TextEdit field creation.
//!
//! Access via `ctx.get::<TextEdit>()`.

use crate::manager::{AppContextBase, HasSubsystem, TextEdit};
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::strings::{mstr, pstr};
use mac_toolbox_core::sys;
use mac_toolbox_core::textedit::TextEditHandle;
use mac_toolbox_core::windows::Window;

/// Text subsystem for TextEdit field creation.
///
/// Access via `ctx.get::<TextEdit>()`.
///
/// # Example
///
/// ```rust,ignore
/// // Create a single-line text field
/// let field = ctx.get::<TextEdit>().create_field(&window, &bounds, p!("Initial text"));
///
/// // Create a rich text (styled) field
/// let rich = ctx.get::<TextEdit>().create_rich_field(&window, &bounds, m!(""));
/// ```
pub struct Text<'a> {
    _ctx: &'a mut AppContextBase,
}

impl<'a> Text<'a> {
    pub(crate) fn new(ctx: &'a mut AppContextBase) -> Self {
        Self { _ctx: ctx }
    }

    /// Create a text field (TextEdit record) in a window.
    #[inline]
    pub fn create_field(
        &mut self,
        window: &impl Window,
        bounds: &Rect,
        initial_text: &pstr,
    ) -> Option<TextEditHandle> {
        // Set port to the window
        unsafe { sys::SetPort(window.as_ptr()) };

        if !mac_toolbox_core::mem::has_room_for_text_edit() {
            return None;
        }
        let handle = unsafe { sys::TENew(&bounds.0, &bounds.0) };
        if handle.is_null() {
            return None;
        }

        // Safety: a record `TENew` just made, owned by nothing else.
        let te = unsafe { TextEditHandle::new(handle) };
        te.set_single_line();
        te.set_auto_view(true);

        if !initial_text.is_empty() {
            te.set_text_pstr(initial_text);
        }

        te.activate();
        Some(te)
    }

    /// Create a styled (rich text) TextEdit field.
    #[inline]
    pub fn create_rich_field(
        &mut self,
        window: &impl Window,
        bounds: &Rect,
        initial_text: &mstr,
    ) -> Option<TextEditHandle> {
        // Set port to the window
        unsafe { sys::SetPort(window.as_ptr()) };

        // Plain TextEdit where there is no styled TextEdit (TEStyleNew,
        // A83E: System 4.1 and later); the style calls then do nothing.
        if !mac_toolbox_core::mem::has_room_for_text_edit() {
            return None;
        }
        let handle = if mac_toolbox_core::compat::has_styled_text() {
            unsafe { sys::TEStyleNew(&bounds.0, &bounds.0) }
        } else {
            unsafe { sys::TENew(&bounds.0, &bounds.0) }
        };
        if handle.is_null() {
            return None;
        }

        // Safety: a record `TENew` just made, owned by nothing else.
        let te = unsafe { TextEditHandle::new(handle) };
        te.set_auto_view(true);

        if !initial_text.is_empty() {
            te.set_text(initial_text);
        }

        te.activate();
        Some(te)
    }
}

impl HasSubsystem for TextEdit {
    type Subsystem<'a> = Text<'a>;

    fn subsystem(ctx: &mut AppContextBase) -> Text<'_> {
        Text::new(ctx)
    }
}
