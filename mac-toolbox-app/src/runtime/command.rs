//! Command type for application update responses.
//!
//! Commands are returned from [`Application::update`](super::Application::update)
//! to indicate what action the framework should take.

/// Command returned from [`Application::update`](super::Application::update).
///
/// Commands tell the framework what action to take after processing an event.
/// The most common commands are `None` (do nothing) and `Quit` (exit the app).
///
/// # Example
///
/// ```rust,ignore
/// fn update(&mut self, event: Event, ctx: &mut AppContext) -> Command {
///     match event {
///         Event::KeyDown(e) if e.modifiers().command() && e.char_code() == b'q' => {
///             Command::Quit
///         }
///         Event::MenuSelect(sel) if sel.menu_id == FILE_MENU && sel.item == QUIT_ITEM => {
///             Command::Quit
///         }
///         _ => Command::None,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Do nothing - continue running the event loop.
    None,

    /// Quit the application.
    ///
    /// This causes the event loop to exit cleanly, shutting down
    /// OpenTransport if networking was initialized (without std).
    Quit,
}

impl Default for Command {
    fn default() -> Self {
        Self::None
    }
}
