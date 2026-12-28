//! Application trait and extended Event enum.
//!
//! This module provides the [`Application`] trait for building event-driven
//! Mac applications, and an extended [`Event`] enum that includes menu selections.

use super::Command;
use crate::manager::{AppContext, ManagerSet, StandardManagers};
use mac_toolbox_core::events::{
    ActivateEvent, DiskEvent, HighLevelEvent, KeyEvent, MouseEvent, MouseMovedEvent, ResumeEvent,
};
use mac_toolbox_core::windows::WindowId;

// Re-export menu types from core
pub use mac_toolbox_core::menus::{FromRawMenuSelection, RawMenuSelection};

/// Extension trait to add `as_menu` method to RawMenuSelection.
///
/// This trait provides a convenient method for converting raw menu selections
/// to typed menu enums.
pub trait RawMenuSelectionExt {
    /// Convert to a typed menu enum if desired.
    ///
    /// Returns `None` if the selection doesn't match the enum.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// if let Some(sel) = raw.as_menu::<MenuSelection>() {
    ///     match sel {
    ///         MenuSelection::File(FileMenu::Quit) => return Command::Quit,
    ///         _ => {}
    ///     }
    /// }
    /// ```
    fn as_menu<M: FromRawMenuSelection>(&self) -> Option<M>;
}

impl RawMenuSelectionExt for RawMenuSelection {
    #[inline]
    fn as_menu<M: FromRawMenuSelection>(&self) -> Option<M> {
        M::from_raw(*self)
    }
}

// ============================================================================
// Extended Event Enum
// ============================================================================

/// Extended event enum including menu selections.
///
/// This enum wraps the core [`mac_toolbox_core::events::Event`] variants
/// and adds a `MenuSelect` variant for menu selections. This enables
/// handling all events (including menus) in a single `update()` method.
///
/// # Example
///
/// ```rust,ignore
/// fn update(&mut self, event: Event, ctx: &mut AppContext) -> Command {
///     match event {
///         Event::MouseDown(e) => {
///             // Handle mouse click
///             Command::None
///         }
///         Event::KeyDown(e) if e.modifiers().command() && e.char_code() == b'q' => {
///             Command::Quit
///         }
///         Event::MenuSelect(raw) => {
///             // Handle with raw values or convert to typed enum
///             if let Some(sel) = raw.as_menu::<MenuSelection>() {
///                 match sel {
///                     MenuSelection::File(FileMenu::Quit) => return Command::Quit,
///                     _ => {}
///                 }
///             }
///             Command::None
///         }
///         Event::Update(id) if id == self.window => {
///             // Redraw window
///             Command::None
///         }
///         _ => Command::None,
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
    Unknown {
        /// Event type code.
        what: u16,
        /// Event message.
        message: u32,
    },

    /// Menu selection event.
    ///
    /// This variant is only generated when the Menu Manager is installed
    /// and the user selects a menu item.
    MenuSelect(RawMenuSelection),
}

impl Event {
    /// Convert from core Event to extended Event.
    #[inline]
    pub(crate) fn from_core(event: mac_toolbox_core::events::Event) -> Self {
        match event {
            mac_toolbox_core::events::Event::Null => Event::Null,
            mac_toolbox_core::events::Event::MouseDown(e) => Event::MouseDown(e),
            mac_toolbox_core::events::Event::MouseUp(e) => Event::MouseUp(e),
            mac_toolbox_core::events::Event::KeyDown(e) => Event::KeyDown(e),
            mac_toolbox_core::events::Event::KeyUp(e) => Event::KeyUp(e),
            mac_toolbox_core::events::Event::AutoKey(e) => Event::AutoKey(e),
            mac_toolbox_core::events::Event::Update(id) => Event::Update(id),
            mac_toolbox_core::events::Event::Disk(e) => Event::Disk(e),
            mac_toolbox_core::events::Event::Activate(e) => Event::Activate(e),
            mac_toolbox_core::events::Event::Suspend => Event::Suspend,
            mac_toolbox_core::events::Event::Resume(e) => Event::Resume(e),
            mac_toolbox_core::events::Event::MouseMoved(e) => Event::MouseMoved(e),
            mac_toolbox_core::events::Event::HighLevel(e) => Event::HighLevel(e),
            mac_toolbox_core::events::Event::Unknown { what, message } => {
                Event::Unknown { what, message }
            }
        }
    }
}

// ============================================================================
// Application Trait
// ============================================================================

/// Trait for building event-driven Mac applications.
///
/// Implement this trait to create an application with the new manager-based
/// framework. Unlike the old `Application` trait with many handler methods,
/// this trait uses a single [`update`](Self::update) method that receives
/// all events including menu selections.
///
/// The `M` type parameter is the set of managers installed via `AppBuilder`.
/// In most cases, you can use `StandardManagers` or (without std) `NetworkManagers`:
///
/// # Two-Phase Initialization
///
/// Applications are created in two phases:
/// 1. [`new()`](Self::new) - Create the application struct with initial values
/// 2. [`init()`](Self::init) - Initialize with access to the application context
///
/// This separation allows you to construct the struct with default values first,
/// then perform setup that requires system services (windows, menus, etc.) in `init()`.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_app::prelude::*;
///
/// struct MyApp {
///     window: Option<WindowHandle>,
/// }
///
/// impl Application for MyApp {
///     fn new() -> Self {
///         // Create struct with initial/default values
///         MyApp { window: None }
///     }
///
///     fn init(&mut self, ctx: &mut Ctx) {
///         // Now we have access to the context for setup
///         let bounds = ctx.screen_bounds().inset_by(50, 50);
///         let handle = ctx.get::<WindowManager>().create(&bounds, p!("My App"), true);
///         if let Some(ref h) = handle {
///             h.show();
///         }
///         self.window = handle;
///     }
///
///     fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
///         match event {
///             Event::MenuSelect(raw) => {
///                 if let Some(sel) = raw.as_menu::<MenuSelection>() {
///                     match sel {
///                         MenuSelection::File(FileMenu::Quit) => return Command::Quit,
///                         _ => {}
///                     }
///                 }
///                 Command::None
///             }
///             _ => Command::None,
///         }
///     }
/// }
///
/// #[mac_main]
/// fn main() {
///     AppBuilder::new()
///         .standard()
///         .run::<MyApp>();
/// }
/// ```
pub trait Application<M: ManagerSet = StandardManagers>: Sized + 'static {
    /// Create a new application instance with initial values.
    ///
    /// This is the first phase of initialization. Create your struct
    /// with default or initial values here. No system services are
    /// available at this point.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn new() -> Self {
    ///     MyApp {
    ///         window: None,
    ///         counter: 0,
    ///         status: p!("Ready"),
    ///     }
    /// }
    /// ```
    fn new() -> Self;

    /// Initialize the application with access to the context.
    ///
    /// This is the second phase of initialization, called immediately
    /// after [`new()`](Self::new). Use it to create windows, set up menus,
    /// and perform any setup that requires system services.
    ///
    /// The provided [`AppContext`] gives access to system services via
    /// `ctx.get::<Manager>()`. Only managers that are installed in `M`
    /// can be accessed.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn init(&mut self, ctx: &mut Ctx) {
    ///     // Set up menus
    ///     ctx.get::<MenuManager>().setup::<MenuSelection>();
    ///
    ///     // Create main window
    ///     let bounds = ctx.screen_bounds().inset_by(50, 50);
    ///     self.window = ctx.get::<WindowManager>().create(&bounds, p!("My App"), true);
    /// }
    /// ```
    fn init(&mut self, ctx: &mut AppContext<M>);

    /// Handle an event and return a command.
    ///
    /// This is the main event handler. All events (including menu selections)
    /// are dispatched through this single method.
    ///
    /// # Return Value
    ///
    /// - [`Command::None`] - Continue running
    /// - [`Command::Quit`] - Exit the application
    fn update(&mut self, event: Event, ctx: &mut AppContext<M>) -> Command;

    /// Called when there are no events to process.
    ///
    /// Use this for background tasks like cursor blinking, auto-save, etc.
    /// The default implementation does nothing.
    ///
    /// The loop sleeps one tick at most, so this runs about 60 times a
    /// second when nothing else happens. With std it is also where results
    /// from worker threads are read: keep the `std::sync::mpsc::Receiver` in
    /// the application and empty it here with `try_iter()` (a worker may call
    /// `main_thread::wake()` after sending, so that the loop does not sleep
    /// before its next look).
    #[allow(unused_variables)]
    fn idle(&mut self, ctx: &mut AppContext<M>) {}

    /// How long the event loop may sleep before the next pass, in ticks, when
    /// no event comes: 1 by default, so that `idle` runs about 60 times a
    /// second. A program that has little to do gives the processor to others
    /// with a longer sleep; an event, or
    /// `main_thread::wake` from a thread, still ends it.
    fn idle_ticks(&mut self) -> u32 {
        1
    }

    /// Called during application shutdown for cleanup.
    ///
    /// This method is called after the event loop exits but before
    /// system resources (like OpenTransport) are shut down. Use it to:
    ///
    /// - Close network connections gracefully
    /// - Save application state
    /// - Release resources that need explicit cleanup
    ///
    /// The default implementation does nothing.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn exit(&mut self, ctx: &mut Ctx) {
    ///     // Close any open network connections
    ///     if let Some(stream) = self.connection.take() {
    ///         let _ = stream.shutdown();
    ///     }
    ///
    ///     // Close windows (optional - they're cleaned up anyway)
    ///     if let Some(window) = self.window.take() {
    ///         ctx.get::<WindowManager>().close(window);
    ///     }
    /// }
    /// ```
    #[allow(unused_variables)]
    fn exit(&mut self, ctx: &mut AppContext<M>) {}
}
