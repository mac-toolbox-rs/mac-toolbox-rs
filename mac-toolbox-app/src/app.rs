//! Mac application initialization with typestate safety.
//!
//! This module provides the [`MacApp`] type which manages Toolbox initialization
//! with compile-time safety guarantees. The typestate pattern ensures that
//! managers are initialized in the correct order.
//!
//! # Initialization Order
//!
//! The Mac Toolbox requires managers to be initialized in a specific order:
//! 1. InitGraf (QuickDraw) - always first, done in `MacApp::new()`
//! 2. InitFonts (Font Manager)
//! 3. InitWindows (Window Manager)
//! 4. InitMenus (Menu Manager)
//! 5. TEInit (TextEdit)
//! 6. InitDialogs (Dialog Manager)
//! 7. InitCursor
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox_app::MacApp;
//!
//! // Full initialization
//! let app = MacApp::new()
//!     .init_fonts()
//!     .init_windows()
//!     .init_menus()
//!     .init_textedit()
//!     .init_dialogs()
//!     .init_cursor();
//!
//! // Or use the convenience method
//! let app = MacApp::new().init_all();
//!
//! // Partial initialization (e.g., for graphics-only app)
//! let app = MacApp::new()
//!     .init_fonts()
//!     .init_windows();  // Stop here - no menus, dialogs, etc.
//! ```

use mac_toolbox_core::menus::{FromRawMenuSelection, MenuBar, RawMenuSelection};
use mac_toolbox_core::quickdraw::port::{BWGraphicsPen, GraphicsPen};
use mac_toolbox_core::quickdraw::{init_graf, qd_globals_mut_ptr, qd_rand_seed_ptr, Point, QuickDraw, Rect};
use mac_toolbox_core::strings::pstr;
use mac_toolbox_core::sys;
use mac_toolbox_core::windows::proc_id;
use core::marker::PhantomData;

/// Flag to ensure MacApp is only created once.
/// Uses a simple static mut since Classic Mac OS is single-threaded.
static mut MAC_APP_CREATED: bool = false;

// ============================================================================
// State markers - represent what has been initialized
// ============================================================================

/// Only QuickDraw initialized.
pub struct WithQuickDraw;

/// Fonts initialized (implies QuickDraw).
pub struct WithFonts;

/// Windows initialized (implies Fonts).
pub struct WithWindows;

/// Menus initialized (implies Windows).
///
/// The type parameter `M` is the menu selection type from `#[menu_bar]`.
/// Use `()` for applications without menus.
pub struct WithMenus<M = ()>(PhantomData<M>);

/// TextEdit initialized (implies Menus).
pub struct WithTextEdit<M = ()>(PhantomData<M>);

/// Dialogs initialized (implies TextEdit).
pub struct WithDialogs<M = ()>(PhantomData<M>);

/// Fully initialized including cursor.
///
/// The type parameter `M` is the menu selection type from `#[menu_bar]`.
/// Use `()` for applications without menus.
pub struct Ready<M = ()>(PhantomData<M>);

/// Fully initialized with OpenTransport networking enabled.
///
/// This state indicates that both the standard Toolbox managers AND
/// OpenTransport have been initialized. Apps in this state can use
/// networking APIs through [`EventContext`].
///
/// The type parameter `M` is the menu selection type from `#[menu_bar]`.
/// Use `()` for applications without menus.
pub struct WithNetwork<M = ()>(PhantomData<M>);

/// Framework-managed OpenTransport instance.
///
/// This is stored here so the framework can automatically shut down
/// OpenTransport in the correct order (before `exit_to_shell`).
///
/// # Safety
/// Classic Mac OS is single-threaded, so this static is safe.
/// Only the framework should access this - users access networking
/// through [`EventContext`] methods.
static mut OPEN_TRANSPORT: Option<mac_toolbox_core::net::OpenTransport> = None;

/// Marker trait for states where the Window Manager is initialized.
///
/// This trait is implemented for `WithWindows`, `WithMenus`, `WithTextEdit`,
/// `WithDialogs`, and `Ready` - all states after `init_windows()` has been called.
pub trait WindowsInitialized {}

impl WindowsInitialized for WithWindows {}
impl<M> WindowsInitialized for WithMenus<M> {}
impl<M> WindowsInitialized for WithTextEdit<M> {}
impl<M> WindowsInitialized for WithDialogs<M> {}
impl<M> WindowsInitialized for Ready<M> {}
impl<M> WindowsInitialized for WithNetwork<M> {}

// ============================================================================
// MacApp - the application state machine
// ============================================================================

/// The Mac application manager - ensures proper initialization sequence.
///
/// MacApp manages QuickDraw globals in static storage (required by Classic Mac OS)
/// and uses the typestate pattern to ensure proper initialization order at compile time.
///
/// # Single Instance
///
/// Only one MacApp can exist at a time. Attempting to create a second one will panic.
///
/// # Initialization Order
///
/// The Mac Toolbox requires managers to be initialized in a specific order.
/// MacApp enforces this at compile time - you can only call methods in order:
///
/// ```rust,ignore
/// // Full initialization
/// let app = MacApp::new()      // InitGraf
///     .init_fonts()            // InitFonts
///     .init_windows()          // InitWindows
///     .init_menus()            // InitMenus
///     .init_textedit()         // TEInit
///     .init_dialogs()          // InitDialogs
///     .init_cursor();          // InitCursor -> Ready
///
/// // Partial initialization (e.g., for graphics-only app)
/// let app = MacApp::new()
///     .init_fonts()
///     .init_windows();         // Stop here - no menus, dialogs, etc.
/// ```
pub struct MacApp<State = WithQuickDraw> {
    _state: PhantomData<State>,
}

impl MacApp<WithQuickDraw> {
    /// Create a new MacApp and initialize QuickDraw.
    ///
    /// # Safety
    ///
    /// If MacApp has already been created, the program will exit via ExitToShell.
    /// Only one MacApp instance can exist per program.
    pub fn new() -> Self {
        // Ensure only one MacApp is ever created.
        // Safety: Classic Mac OS is single-threaded, so no synchronization needed.
        unsafe {
            if MAC_APP_CREATED {
                // Double initialization - exit rather than panic
                // to avoid pulling in core::fmt infrastructure
                sys::ExitToShell();
            }
            MAC_APP_CREATED = true;
        }

        // Safety: We've ensured single initialization via the static flag,
        // and QD_GLOBALS is in static storage as required by Classic Mac OS.
        unsafe { init_graf(qd_globals_mut_ptr()) };

        MacApp {
            _state: PhantomData,
        }
    }

    /// Initialize the Font Manager (step 2).
    #[inline]
    pub fn init_fonts(self) -> MacApp<WithFonts> {
        unsafe { sys::InitFonts() };
        MacApp {
            _state: PhantomData,
        }
    }

    /// Initialize all standard Toolbox managers in the correct order.
    ///
    /// This is equivalent to calling each init method in sequence, using
    /// `init_menus()` for applications without menus (menu type `()`).
    ///
    /// For applications with typed menus, use the explicit chain:
    /// ```rust,ignore
    /// MacApp::new()
    ///     .init_fonts()
    ///     .init_windows()
    ///     .init_menus_with::<MenuSelection>()
    ///     .init_textedit()
    ///     .init_dialogs()
    ///     .init_cursor()
    /// ```
    #[inline]
    pub fn init_all(self) -> MacApp<Ready<()>> {
        self.init_fonts()
            .init_windows()
            .init_menus()
            .init_textedit()
            .init_dialogs()
            .init_cursor()
    }
}

impl Default for MacApp<WithQuickDraw> {
    fn default() -> Self {
        Self::new()
    }
}

impl MacApp<WithFonts> {
    /// Initialize the Window Manager (step 3).
    #[inline]
    pub fn init_windows(self) -> MacApp<WithWindows> {
        unsafe { sys::InitWindows() };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl MacApp<WithWindows> {
    /// Initialize the Menu Manager without menus (step 4).
    ///
    /// Use this for applications that don't need menus. For applications
    /// with menus, use [`init_menus_with`](Self::init_menus_with) instead.
    #[inline]
    pub fn init_menus(self) -> MacApp<WithMenus<()>> {
        unsafe { sys::InitMenus() };
        MacApp {
            _state: PhantomData,
        }
    }

    /// Initialize the Menu Manager with a typed menu bar (step 4).
    ///
    /// This initializes the Menu Manager and sets up the menu bar using the
    /// provided menu selection type from `#[menu_bar]`.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox_rsrc::*;
    ///
    /// #[menu(id = 128, title = "\x14")]
    /// pub enum AppleMenu { /* ... */ }
    ///
    /// #[menu(id = 129, title = "File")]
    /// pub enum FileMenu { /* ... */ }
    ///
    /// #[menu_bar]
    /// pub enum MenuSelection {
    ///     Apple(AppleMenu),
    ///     File(FileMenu),
    /// }
    ///
    /// let app = MacApp::new()
    ///     .init_fonts()
    ///     .init_windows()
    ///     .init_menus_with::<MenuSelection>()  // Loads and displays menus
    ///     .init_textedit()
    ///     .init_dialogs()
    ///     .init_cursor();
    /// ```
    #[inline]
    pub fn init_menus_with<M: mac_toolbox_core::menus::MenuBarSetup>(self) -> MacApp<WithMenus<M>> {
        unsafe { sys::InitMenus() };
        // Load and install all menus from the menu bar type
        let menu_bar = MenuBar::new();
        M::setup(&menu_bar);
        menu_bar.draw();
        MacApp {
            _state: PhantomData,
        }
    }
}

impl<M> MacApp<WithMenus<M>> {
    /// Initialize TextEdit (step 5).
    #[inline]
    pub fn init_textedit(self) -> MacApp<WithTextEdit<M>> {
        unsafe { sys::TEInit() };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl<M> MacApp<WithTextEdit<M>> {
    /// Initialize the Dialog Manager (step 6).
    #[inline]
    pub fn init_dialogs(self) -> MacApp<WithDialogs<M>> {
        unsafe { sys::InitDialogs(core::ptr::null_mut()) };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl<M> MacApp<WithDialogs<M>> {
    /// Initialize the cursor (step 7) - returns Ready state.
    ///
    /// This also seeds the random number generator from the current time.
    #[inline]
    pub fn init_cursor(self) -> MacApp<Ready<M>> {
        unsafe { sys::InitCursor() };
        // Seed random number generator from current time
        unsafe { sys::GetDateTime(qd_rand_seed_ptr(qd_globals_mut_ptr())) };
        MacApp {
            _state: PhantomData,
        }
    }
}

impl<M> MacApp<Ready<M>> {
    /// Re-seed the random number generator from current time.
    #[inline]
    pub fn reseed_random(&mut self) {
        // Safety: QD_GLOBALS was initialized in MacApp::new()
        unsafe { sys::GetDateTime(qd_rand_seed_ptr(qd_globals_mut_ptr())) };
    }

    /// Run a simple closure-based event loop.
    ///
    /// This provides a convenient way to write simple event-driven applications
    /// without implementing the full [`Application`] trait. The closure is called
    /// for each event with an [`EventContext`] providing system services,
    /// and should return [`ControlFlow::Continue`] to keep running or
    /// [`ControlFlow::Exit`] to quit.
    ///
    /// # Arguments
    ///
    /// * `sleep_ticks` - How long to sleep (in ticks, 1/60th second) when no events
    ///   are pending. Use a small value like 1-6 for responsive apps, or
    ///   `get_caret_time()` for text editing apps.
    /// * `handler` - A closure that receives each [`Event`] and an `&mut EventContext`,
    ///   returning a [`ControlFlow`].
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::app::{MacApp, ControlFlow};
    /// use mac_toolbox::events::{Event, find_window, WindowPart};
    /// use mac_toolbox::windows::WindowHandle;
    ///
    /// let mut app = MacApp::new().init_all();
    /// let handle = app.create_window(&bounds, p!("Simple App"), true).unwrap();
    /// app.window(handle).show();
    ///
    /// app.run_with(1, |event, ctx| {
    ///     match event {
    ///         Event::MouseDown(mouse) => {
    ///             if let WindowPart::GoAway(_) = find_window(mouse.where_) {
    ///                 return ControlFlow::Exit;
    ///             }
    ///         }
    ///         Event::KeyDown(key) if key.modifiers.command() && key.char_code == b'q' => {
    ///             return ControlFlow::Exit;
    ///         }
    ///         Event::Update(window_ref) => {
    ///             window_ref.begin_update();
    ///             let port = ctx.set_port(window_ref.clone());
    ///             port.erase_rect(&content);
    ///             // ... draw ...
    ///             window_ref.end_update();
    ///         }
    ///         _ => {}
    ///     }
    ///     ControlFlow::Continue
    /// });
    /// ```
    pub fn run_with<F>(self, sleep_ticks: u32, mut handler: F) -> !
    where
        F: FnMut(mac_toolbox_core::events::Event, &mut EventContext) -> ControlFlow,
    {
        use mac_toolbox_core::events::{event_mask, wait_next_event, EventRecord};

        let mut ctx = EventContext::new();
        let mut event = EventRecord::new();
        loop {
            wait_next_event(event_mask::EVERY_EVENT, &mut event, sleep_ticks);
            let parsed = event.parse();

            if let ControlFlow::Exit = handler(parsed, &mut ctx) {
                break;
            }
        }

        mac_toolbox_core::processes::exit_to_shell()
    }

    /// Initialize OpenTransport for networking.
    ///
    /// This enables TCP, UDP, and DNS networking through [`EventContext`] methods.
    /// OpenTransport will be automatically shut down in the correct order when
    /// the event loop exits.
    ///
    /// # Errors
    ///
    /// Returns `Err` if OpenTransport is not available on this system.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// MacApp::new()
    ///     .init_all()
    ///     .init_network()?
    ///     .run(MyNetworkApp::new());
    /// ```
    pub fn init_network(self) -> Result<MacApp<WithNetwork<M>>, mac_toolbox_core::net::OTError> {
        match mac_toolbox_core::net::OpenTransport::init() {
            Ok(ot) => {
                // Safety: Single-threaded Mac OS, framework controls lifecycle
                unsafe {
                    OPEN_TRANSPORT = Some(ot);
                }
                Ok(MacApp {
                    _state: PhantomData,
                })
            }
            Err(e) => Err(e),
        }
    }
}

/// Control flow directive for event loops.
///
/// Returned from event handlers to indicate whether the event loop should
/// continue or exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlFlow {
    /// Continue running the event loop.
    Continue,
    /// Exit the event loop and terminate the application.
    Exit,
}

// ============================================================================
// Application Trait
// ============================================================================

/// Trait for handling Classic Mac OS application events.
///
/// Implement this trait to create an event-driven Mac application. The event loop
/// calls these methods as events arrive from the system.
///
/// The trait is generic over the menu selection type `M`, which should be the
/// unified enum generated by the `#[menu_bar]` macro. This enables compile-time
/// exhaustive matching of all menu items.
///
/// All methods have default no-op implementations, so you only need to implement
/// the events you care about.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::app::{Application, EventContext, MacApp};
/// use mac_toolbox::events::{MouseEvent, KeyEvent};
/// use mac_toolbox::windows::WindowHandle;
/// use mac_toolbox_rsrc::*;
///
/// // Define menus with #[menu] and #[menu_bar]
/// #[menu(id = 129, title = "File")]
/// pub enum FileMenu {
///     #[item("Quit", cmd = 'Q')]
///     Quit,
/// }
///
/// #[menu_bar]
/// pub enum MenuSelection {
///     File(FileMenu),
/// }
///
/// struct MyApp {
///     window: Option<WindowHandle>,
///     running: bool,
/// }
///
/// impl Application<MenuSelection> for MyApp {
///     fn started(&mut self, ctx: &mut EventContext) {
///         setup_menu_bar(ctx);  // Generated by #[menu_bar]
///         let bounds = ctx.screen_bounds().inset_by(50, 50);
///         let handle = ctx.create_window(&bounds, p!("My App"), true).unwrap();
///         ctx.window(handle).show();
///         self.window = Some(handle);
///         self.running = true;
///     }
///
///     fn menu_command(&mut self, sel: MenuSelection, _ctx: &mut EventContext) {
///         match sel {
///             MenuSelection::File(item) => match item {
///                 FileMenu::Quit => self.running = false,
///             },
///         }
///     }
///
///     fn should_quit(&self) -> bool {
///         !self.running
///     }
/// }
///
/// #[mac_main]
/// fn main() {
///     MacApp::new().init_all().run(MyApp { window: None, running: false });
/// }
/// ```
pub trait Application<M: FromRawMenuSelection = ()> {
    // ========================================================================
    // Lifecycle
    // ========================================================================

    /// Called once when the event loop starts, before processing any events.
    ///
    /// Use this to create windows and perform initial setup.
    #[allow(unused_variables)]
    fn started(&mut self, ctx: &mut EventContext) {}

    /// Called when the application should quit.
    ///
    /// Return `true` to exit the event loop, `false` to continue running.
    fn should_quit(&self) -> bool {
        false
    }

    // ========================================================================
    // Mouse Events
    // ========================================================================

    /// Called when the mouse button is pressed.
    #[allow(unused_variables)]
    fn mouse_down(&mut self, event: mac_toolbox_core::events::MouseEvent, ctx: &mut EventContext) {}

    /// Called when the mouse button is released.
    #[allow(unused_variables)]
    fn mouse_up(&mut self, event: mac_toolbox_core::events::MouseEvent, ctx: &mut EventContext) {}

    /// Called when the mouse moves outside the cursor region.
    #[allow(unused_variables)]
    fn mouse_moved(&mut self, event: mac_toolbox_core::events::MouseMovedEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // Keyboard Events
    // ========================================================================

    /// Called when a key is pressed.
    #[allow(unused_variables)]
    fn key_down(&mut self, event: mac_toolbox_core::events::KeyEvent, ctx: &mut EventContext) {}

    /// Called when a key is released.
    #[allow(unused_variables)]
    fn key_up(&mut self, event: mac_toolbox_core::events::KeyEvent, ctx: &mut EventContext) {}

    /// Called when a key auto-repeats.
    #[allow(unused_variables)]
    fn auto_key(&mut self, event: mac_toolbox_core::events::KeyEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // Window Events
    // ========================================================================

    /// Called when a window needs to be redrawn.
    ///
    /// The runtime automatically calls `begin_update()` before and `end_update()` after
    /// this method, so you only need to perform drawing operations.
    ///
    /// The `id` is a [`WindowId`](mac_toolbox_core::windows::WindowId) that identifies which window
    /// needs updating. Compare it to your stored `WindowHandle`s using `==`.
    #[allow(unused_variables)]
    fn update(&mut self, id: mac_toolbox_core::windows::WindowId, ctx: &mut EventContext) {}

    /// Called when a window is activated or deactivated.
    #[allow(unused_variables)]
    fn activate(&mut self, event: mac_toolbox_core::events::ActivateEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // System Events
    // ========================================================================

    /// Called when the application is moved to the background.
    #[allow(unused_variables)]
    fn suspend(&mut self, ctx: &mut EventContext) {}

    /// Called when the application is brought to the foreground.
    #[allow(unused_variables)]
    fn resume(&mut self, event: mac_toolbox_core::events::ResumeEvent, ctx: &mut EventContext) {}

    /// Called when a disk is inserted.
    #[allow(unused_variables)]
    fn disk_inserted(&mut self, event: mac_toolbox_core::events::DiskEvent, ctx: &mut EventContext) {}

    /// Called when a high-level event (Apple Event) is received.
    #[allow(unused_variables)]
    fn high_level_event(&mut self, event: mac_toolbox_core::events::HighLevelEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // Menu Events
    // ========================================================================

    /// Called when a menu item is selected.
    ///
    /// This method is called automatically by the event loop when the user
    /// selects a menu item. The selection is your typed `MenuSelection` enum
    /// generated by `#[menu_bar]`, enabling exhaustive pattern matching.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn menu_command(&mut self, sel: MenuSelection, _ctx: &mut EventContext) {
    ///     match sel {
    ///         MenuSelection::File(item) => match item {
    ///             FileMenu::New => self.new_document(),
    ///             FileMenu::Quit => self.running = false,
    ///         },
    ///         MenuSelection::Edit(item) => match item {
    ///             EditMenu::Cut => self.cut(),
    ///             EditMenu::Copy => self.copy(),
    ///             EditMenu::Paste => self.paste(),
    ///         },
    ///     }
    /// }
    /// ```
    #[allow(unused_variables)]
    fn menu_command(&mut self, selection: M, ctx: &mut EventContext) {}

    // ========================================================================
    // Idle Processing
    // ========================================================================

    /// Called when there are no events to process (null event).
    ///
    /// Use this for background tasks like cursor blinking, auto-save, etc.
    #[allow(unused_variables)]
    fn idle(&mut self, ctx: &mut EventContext) {}

    // ========================================================================
    // Configuration
    // ========================================================================

    /// Return the sleep time in ticks when waiting for events.
    ///
    /// Default: 1 tick (~16ms). Use `ctx.caret_time()` for text editing apps.
    #[allow(unused_variables)]
    fn sleep_time(&self, ctx: &EventContext) -> u32 {
        1
    }
}

// ============================================================================
// EventContext
// ============================================================================

/// Context providing system services during event handling.
///
/// `EventContext` is passed to all [`Application`] trait methods and provides
/// access to system services, timing information, and window operations.
///
/// When networking is enabled via [`MacApp::init_network()`], this context
/// also provides access to TCP, UDP, and DNS operations.
pub struct EventContext {
    in_background: bool,
    screen_bounds: Rect,
    network_available: bool,
}

impl EventContext {
    /// Create a new EventContext.
    pub(crate) fn new() -> Self {
        Self {
            in_background: false,
            screen_bounds: QuickDraw::new().screen_bounds(),
            network_available: false,
        }
    }

    /// Set whether networking is available (called by the framework).
    pub(crate) fn set_network_available(&mut self, available: bool) {
        self.network_available = available;
    }

    // ========================================================================
    // Application State
    // ========================================================================

    /// Returns `true` if the application is in the background.
    #[inline]
    pub fn in_background(&self) -> bool {
        self.in_background
    }

    /// Set the background state (called by the event loop).
    pub(crate) fn set_in_background(&mut self, background: bool) {
        self.in_background = background;
    }

    /// Get the frontmost window, if any.
    ///
    /// Returns a [`WindowId`] since the caller doesn't own the window.
    pub fn front_window(&self) -> Option<mac_toolbox_core::windows::WindowId> {
        mac_toolbox_core::windows::front_window()
    }

    // ========================================================================
    // Menu Operations
    // ========================================================================

    /// Get a handle to the menu bar for type-safe menu operations.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn started(&mut self, ctx: &mut EventContext) {
    ///     let menus = ctx.menu_bar();
    ///     menus.append(APPLE_MENU);
    ///     menus.append(FILE_MENU);
    ///     menus.draw();
    /// }
    /// ```
    #[inline]
    pub fn menu_bar(&self) -> MenuBar {
        MenuBar::new()
    }

    /// Set up the menu bar for a typed menu selection enum.
    ///
    /// This loads and installs all menus defined in the `#[menu_bar]` enum,
    /// then draws the menu bar to display them.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox_rsrc::*;
    ///
    /// #[menu(id = 128, title = "\x14")]
    /// pub enum AppleMenu { /* ... */ }
    ///
    /// #[menu(id = 129, title = "File")]
    /// pub enum FileMenu { /* ... */ }
    ///
    /// #[menu_bar]
    /// pub enum MenuSelection {
    ///     Apple(AppleMenu),
    ///     File(FileMenu),
    /// }
    ///
    /// // In Application::started():
    /// fn started(&mut self, ctx: &mut EventContext) {
    ///     ctx.setup_menu_bar::<MenuSelection>();
    ///     // ... create windows, etc.
    /// }
    /// ```
    #[inline]
    pub fn setup_menu_bar<M: mac_toolbox_core::menus::MenuBarSetup>(&self) {
        let menu_bar = self.menu_bar();
        M::setup(&menu_bar);
        menu_bar.draw();
    }

    /// Handle a menu bar click and return a raw selection.
    ///
    /// This tracks the mouse through the menus until the user releases.
    /// The returned `RawMenuSelection` can be converted to your typed `MenuSelection` enum
    /// using `FromRawMenuSelection::from_raw()`.
    ///
    /// Note: This is typically called automatically by the event loop. You only need
    /// to call it directly if implementing custom menu handling.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::menus::{RawMenuSelection, FromRawMenuSelection};
    ///
    /// // In your event handler:
    /// if let Some(raw) = ctx.handle_menu_click_raw(event.location()) {
    ///     if let Some(sel) = MenuSelection::from_raw(raw) {
    ///         // Handle with exhaustive match...
    ///     }
    /// }
    /// ctx.menu_bar().unhighlight();
    /// ```
    #[inline]
    pub fn handle_menu_click_raw(&self, point: Point) -> Option<RawMenuSelection> {
        let result = unsafe { sys::MenuSelect(point.to_sys()) };
        RawMenuSelection::from_menu_select(result as i32)
    }

    // ========================================================================
    // Screen and Drawing
    // ========================================================================

    /// Get the screen bounds.
    #[inline]
    pub fn screen_bounds(&self) -> Rect {
        self.screen_bounds
    }

    /// Get a reasonable drag bounds rectangle.
    ///
    /// Returns screen bounds inset to leave room for the menu bar.
    pub fn drag_bounds(&self) -> Rect {
        Rect::new(
            20, // Leave room for menu bar
            4,
            self.screen_bounds.bottom() - 4,
            self.screen_bounds.right() - 4,
        )
    }

    /// Get the QuickDraw API.
    #[inline]
    pub fn qd(&self) -> QuickDraw {
        QuickDraw::new()
    }

    // ========================================================================
    // Window Creation
    // ========================================================================

    /// Create a new window, returning a handle.
    ///
    /// The window is owned by the Toolbox. Use [`close_window`](Self::close_window)
    /// to dispose it explicitly, or it will be cleaned up when the application exits.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn started(&mut self, ctx: &mut EventContext) {
    ///     let handle = ctx.create_window(&bounds, p!("My Window"), true).unwrap();
    ///     ctx.window(handle).show();
    ///     self.main_window = Some(handle);
    /// }
    /// ```
    #[inline]
    pub fn create_window(
        &self,
        bounds: &Rect,
        title: &pstr,
        go_away: bool,
    ) -> Option<mac_toolbox_core::windows::WindowHandle> {
        let ptr = unsafe {
            sys::NewCWindow(
                core::ptr::null_mut(),
                &bounds.0,
                title.as_ptr(),
                0, // initially invisible
                proc_id::DOCUMENT_PROC,
                -1i32 as sys::WindowRef,
                if go_away { 1 } else { 0 },
                0,
            )
        };
        if ptr.is_null() {
            None
        } else {
            Some(mac_toolbox_core::windows::WindowHandle::new(ptr))
        }
    }

    /// Create a new window from a typed window template, returning a handle.
    ///
    /// The window is owned by the Toolbox. Use [`close_window`](Self::close_window)
    /// to dispose it explicitly, or it will be cleaned up when the application exits.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// fn started(&mut self, ctx: &mut EventContext) {
    ///     let handle = ctx.create_window_from_template(AppWindows::Main).unwrap();
    ///     ctx.window(handle).show();
    ///     self.main_window = Some(handle);
    /// }
    /// ```
    #[inline]
    pub fn create_window_from_template<T: mac_toolbox_core::windows::WindowTemplate>(
        &self,
        template: T,
    ) -> Option<mac_toolbox_core::windows::WindowHandle> {
        let ptr = unsafe {
            sys::GetNewCWindow(
                template.resource_id(),
                core::ptr::null_mut(),
                -1i32 as sys::WindowRef,
            )
        };
        if ptr.is_null() {
            None
        } else {
            Some(mac_toolbox_core::windows::WindowHandle::new(ptr))
        }
    }

    // ========================================================================
    // Window Operations (Lifetime-Safe)
    // ========================================================================

    /// Close a window, consuming the handle.
    ///
    /// This takes the `WindowHandle` by value, ensuring it cannot be used after closing.
    /// This provides compile-time safety against use-after-free.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// struct MyApp {
    ///     main_window: Option<WindowHandle>,
    /// }
    ///
    /// fn close_requested(&mut self, id: WindowId, ctx: &mut EventContext) {
    ///     // Compare the event's window id to our stored handle
    ///     if self.main_window == id {
    ///         // Take the handle out of Option and close it
    ///         ctx.close_window(self.main_window.take().unwrap());
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn close_window(&mut self, handle: mac_toolbox_core::windows::WindowHandle) {
        unsafe { sys::DisposeWindow(handle.as_ptr()) }
    }

    /// Find which window part contains a point.
    #[inline]
    pub fn find_window(&self, point: mac_toolbox_core::quickdraw::Point) -> mac_toolbox_core::events::WindowPart {
        mac_toolbox_core::events::find_window(point)
    }

    /// Begin updating a window.
    #[inline]
    pub fn begin_update(&self, window: sys::WindowRef) {
        unsafe { sys::BeginUpdate(window) }
    }

    /// End updating a window.
    #[inline]
    pub fn end_update(&self, window: sys::WindowRef) {
        unsafe { sys::EndUpdate(window) }
    }

    // ========================================================================
    // Control Creation
    // ========================================================================

    /// Create a new control in a window.
    ///
    /// # Arguments
    ///
    /// * `window` - The window that will own this control
    /// * `bounds` - Control's bounding rectangle in local coordinates
    /// * `title` - Control title (for buttons, checkboxes, etc.)
    /// * `visible` - Whether control is initially visible
    /// * `value` - Initial value
    /// * `min` - Minimum value
    /// * `max` - Maximum value
    /// * `proc_id` - Control definition procedure ID
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Create an OK button
    /// let btn_bounds = Rect::new(100, 20, 120, 80);
    /// let ok_button = ctx.create_control(
    ///     &self.window.as_ref().unwrap(),
    ///     &btn_bounds,
    ///     p!("OK"),
    ///     true, 0, 0, 1,
    ///     controls::proc_id::PUSH_BUTTON,
    /// );
    /// ```
    #[inline]
    pub fn create_control(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        title: &pstr,
        visible: bool,
        value: i16,
        min: i16,
        max: i16,
        proc_id: i16,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        let handle = unsafe {
            sys::NewControl(
                window.as_ptr(),
                &bounds.0,
                title.as_ptr(),
                if visible { 1 } else { 0 },
                value,
                min,
                max,
                proc_id,
                0,
            )
        };
        if handle.is_null() {
            None
        } else {
            Some(mac_toolbox_core::controls::ControlHandle::new(handle))
        }
    }

    /// Create a push button control.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let ok_button = ctx.create_button(&window, &bounds, p!("OK"));
    /// ```
    #[inline]
    pub fn create_button(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        title: &pstr,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        self.create_control(
            window,
            bounds,
            title,
            true,
            0,
            0,
            1,
            mac_toolbox_core::controls::proc_id::PUSH_BUTTON,
        )
    }

    /// Create a checkbox control.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let check = ctx.create_checkbox(&window, &bounds, p!("Enable"), false);
    /// ```
    #[inline]
    pub fn create_checkbox(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        title: &pstr,
        checked: bool,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        self.create_control(
            window,
            bounds,
            title,
            true,
            if checked { 1 } else { 0 },
            0,
            1,
            mac_toolbox_core::controls::proc_id::CHECK_BOX,
        )
    }

    /// Create a radio button control.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let radio1 = ctx.create_radio_button(&window, &bounds1, p!("Option 1"), true);
    /// let radio2 = ctx.create_radio_button(&window, &bounds2, p!("Option 2"), false);
    /// ```
    #[inline]
    pub fn create_radio_button(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        title: &pstr,
        selected: bool,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        self.create_control(
            window,
            bounds,
            title,
            true,
            if selected { 1 } else { 0 },
            0,
            1,
            mac_toolbox_core::controls::proc_id::RADIO_BUTTON,
        )
    }

    /// Create a scroll bar control.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let scrollbar = ctx.create_scroll_bar(&window, &bounds, 0, 0, 100);
    /// ```
    #[inline]
    pub fn create_scroll_bar(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        value: i16,
        min: i16,
        max: i16,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        self.create_control(
            window,
            bounds,
            mac_toolbox_core::strings::EMPTY,
            true,
            value,
            min,
            max,
            mac_toolbox_core::controls::proc_id::SCROLL_BAR,
        )
    }

    /// Create a popup menu control.
    ///
    /// The popup menu displays a drop-down menu when clicked. The menu must be
    /// a MENU resource that has been loaded. The control's value represents the
    /// currently selected item (1-based).
    ///
    /// # Arguments
    ///
    /// * `window` - The window that will own this control
    /// * `bounds` - Control's bounding rectangle (includes title area + popup)
    /// * `title` - Label shown to the left of the popup
    /// * `menu_id` - Resource ID of the MENU to display
    /// * `initial_item` - Initially selected item (1-based)
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Define a popup menu resource (id = 200)
    /// // then create the control:
    /// let popup_bounds = Rect::new(100, 20, 120, 200);
    /// let popup = ctx.create_popup_menu(&window, &popup_bounds, p!("Color:"), 200, 1);
    /// ```
    #[inline]
    pub fn create_popup_menu(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        title: &pstr,
        menu_id: i16,
        initial_item: i16,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        // Load the menu resource
        let menu_handle = unsafe { sys::GetMenu(menu_id) };
        if menu_handle.is_null() {
            return None;
        }

        // Insert as a hierarchical menu (not in menu bar) with beforeID = -1
        unsafe { sys::InsertMenu(menu_handle, -1) };

        // Popup menu control encoding (System 7+):
        // - procID = popupMenuProc (1008) + variation code
        // - value = currently selected item (1-based)
        // - min = menu resource ID
        // - max = popup title width in pixels (0 = variable width based on title)
        // - refCon = (menu_id << 16) | flags
        //   where flags include popupTitleLeftJust (0) and popupTitleNoStyle (0x8000)
        //
        // The refCon encodes: high word = menu ID, low word = style flags
        // popupTitleNoStyle (0x8000) means use plain text for title
        let ref_con: i32 = ((menu_id as i32) << 16) | 0x8000; // menu ID in high word, noStyle flag

        let handle = unsafe {
            sys::NewControl(
                window.as_ptr(),
                &bounds.0,
                title.as_ptr(),
                1, // visible
                initial_item,
                menu_id,
                0, // max = 0 for variable width
                mac_toolbox_core::controls::proc_id::POPUP_MENU,
                ref_con,
            )
        };
        if handle.is_null() {
            None
        } else {
            Some(mac_toolbox_core::controls::ControlHandle::new(handle))
        }
    }

    /// Create a control from a CNTL resource.
    ///
    /// This is the proper way to create popup menu controls and other controls
    /// that require resource-based initialization. The control is loaded from
    /// a CNTL resource created with `#[resource(CNTL, id = ...)]`.
    ///
    /// # Arguments
    ///
    /// * `resource_id` - The CNTL resource ID
    /// * `window` - The window to create the control in
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Define the CNTL resource (popup menu)
    /// #[resource(CNTL, id = 128)]
    /// const COLOR_POPUP_CNTL: ControlResource = control! {
    ///     bounds: [180, 300, 200, 460],
    ///     value: 1,
    ///     visible: true,
    ///     max: 0,
    ///     min: 200,  // Menu resource ID
    ///     proc_id: 1008,  // popupMenuProc
    ///     ref_con: 0x00C80000,
    ///     title: "Color:",
    /// };
    ///
    /// // Create the control from the resource
    /// let popup = ctx.create_control_from_resource(COLOR_POPUP_CNTL, &window);
    /// ```
    #[inline]
    pub fn create_control_from_resource(
        &self,
        resource_id: mac_toolbox_rsrc::id::ResourceId<mac_toolbox_rsrc::id::Control>,
        window: &impl mac_toolbox_core::windows::Window,
    ) -> Option<mac_toolbox_core::controls::ControlHandle> {
        let handle = unsafe { sys::GetNewControl(resource_id.get(), window.as_ptr()) };
        if handle.is_null() {
            None
        } else {
            Some(mac_toolbox_core::controls::ControlHandle::new(handle))
        }
    }

    // ========================================================================
    // Control Finding
    // ========================================================================

    /// Find which control (if any) contains a point.
    ///
    /// The point should be in local coordinates for the window.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// if let Some(hit) = ctx.find_control(&window, local_pt) {
    ///     let part = hit.track(local_pt);
    ///     if part != 0 {
    ///         // Control was clicked and released inside
    ///         if self.ok_button == hit.control {
    ///             // OK button clicked
    ///         }
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn find_control(
        &self,
        window: &impl mac_toolbox_core::windows::Window,
        point: Point,
    ) -> Option<mac_toolbox_core::controls::ControlHit> {
        let mut control: sys::ControlHandle = core::ptr::null_mut();
        let part = unsafe { sys::FindControl(point.to_sys(), window.as_ptr(), &mut control) };
        if part == 0 || control.is_null() {
            None
        } else {
            Some(mac_toolbox_core::controls::ControlHit {
                control: mac_toolbox_core::controls::ControlId::from_raw(control),
                part,
            })
        }
    }

    // ========================================================================
    // Control Drawing
    // ========================================================================

    /// Draw all controls in a window.
    ///
    /// Call this during update events to redraw controls.
    #[inline]
    pub fn draw_controls(&self, window: &impl mac_toolbox_core::windows::Window) {
        unsafe { sys::DrawControls(window.as_ptr()) }
    }

    // ========================================================================
    // Control Disposal
    // ========================================================================

    /// Dispose a control explicitly.
    ///
    /// **Note**: Controls are automatically disposed when their window closes.
    /// You only need to call this if you want to remove a control from a
    /// window while the window remains open.
    #[inline]
    pub fn dispose_control(&mut self, handle: mac_toolbox_core::controls::ControlHandle) {
        unsafe { sys::DisposeControl(handle.as_raw()) }
    }

    // ========================================================================
    // TextEdit / Text Fields
    // ========================================================================

    /// Create a text field (TextEdit record) in a window.
    ///
    /// The text field uses the window's port for drawing. You must:
    /// - Call `idle()` regularly for cursor blinking
    /// - Call `key()` to process keyboard input
    /// - Call `click()` to handle mouse clicks
    /// - Call `update()` during update events
    ///
    /// # Parameters
    ///
    /// * `window` - The window to create the text field in
    /// * `bounds` - The text field bounds (view and destination rects are the same)
    /// * `initial_text` - Initial text content as a Pascal string
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::p;
    /// use mac_toolbox::strings::EMPTY;
    ///
    /// let bounds = Rect::new(100, 20, 120, 200);
    /// let name_field = ctx.create_text_field(&window, &bounds, EMPTY);
    /// // Or with initial text:
    /// let name_field = ctx.create_text_field(&window, &bounds, p!("Name:"));
    /// ```
    #[inline]
    pub fn create_text_field(
        &mut self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        initial_text: &mac_toolbox_core::strings::pstr,
    ) -> Option<mac_toolbox_core::textedit::TextEditHandle> {
        // Set port to the window before creating the TextEdit
        let _saved = self.set_port(window);

        let handle = unsafe { sys::TENew(&bounds.0, &bounds.0) };
        if handle.is_null() {
            return None;
        }

        let te = mac_toolbox_core::textedit::TextEditHandle::new(handle);

        // Configure for single-line input (no word wrap, horizontal scrolling)
        te.set_single_line();

        // Enable auto-scroll to keep insertion point visible when typing
        te.set_auto_view(true);

        // Set initial text if provided
        if !initial_text.is_empty() {
            te.set_text_pstr(initial_text);
        }

        // Activate for immediate editing
        te.activate();

        Some(te)
    }

    /// Create a styled (rich text) TextEdit field.
    ///
    /// Unlike [`create_text_field()`](Self::create_text_field), this creates a styled TextEdit
    /// that supports bold, italic, underline, fonts, sizes, and colors.
    ///
    /// The `initial_text` parameter accepts a MacRoman string. Use the [`m!`](mac_toolbox_core::m)
    /// macro for compile-time UTF-8 to MacRoman conversion.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::m;
    ///
    /// let bounds = Rect::new(20, 20, 300, 400);
    /// let editor = ctx.create_rich_text_field(&window, &bounds,
    ///     m!("Welcome to the Rich Text Editor!\r\r\
    ///         Try Cmd+B for bold, Cmd+I for italic."));
    /// ```
    #[inline]
    pub fn create_rich_text_field(
        &mut self,
        window: &impl mac_toolbox_core::windows::Window,
        bounds: &Rect,
        initial_text: &mac_toolbox_core::strings::mstr,
    ) -> Option<mac_toolbox_core::textedit::TextEditHandle> {
        // Set port to the window before creating the TextEdit
        let _saved = self.set_port(window);

        // Use TEStyleNew instead of TENew for styled text support
        let handle = unsafe { sys::TEStyleNew(&bounds.0, &bounds.0) };
        if handle.is_null() {
            return None;
        }

        let te = mac_toolbox_core::textedit::TextEditHandle::new(handle);

        // Enable auto-scroll to keep insertion point visible
        te.set_auto_view(true);

        // Set initial text if provided
        if !initial_text.is_empty() {
            te.set_text(initial_text);
        }

        // Activate for immediate editing
        te.activate();

        Some(te)
    }

    // ========================================================================
    // Dialogs
    // ========================================================================

    /// Show a typed modal dialog with exhaustive matching.
    ///
    /// The dialog is defined by a type implementing [`DialogItems`](mac_toolbox_core::dialogs::DialogItems),
    /// which specifies the DLOG resource ID and maps item numbers to enum variants.
    ///
    /// Returns `Some(variant)` for recognized item clicks, `None` if the dialog
    /// failed to load or an unrecognized item was clicked.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::dialogs::DialogItems;
    ///
    /// #[derive(Debug, Clone, Copy)]
    /// enum AboutItem { Ok }
    ///
    /// impl DialogItems for AboutItem {
    ///     const DIALOG_ID: i16 = 256;
    ///     fn from_item(item: i16) -> Option<Self> {
    ///         match item { 1 => Some(Self::Ok), _ => None }
    ///     }
    /// }
    ///
    /// fn menu_command(&mut self, sel: MenuSelection, ctx: &mut EventContext) {
    ///     match sel {
    ///         MenuSelection::Apple(AppleMenu::About) => {
    ///             match ctx.modal_dialog::<AboutItem>() {
    ///                 Some(AboutItem::Ok) => { /* dismissed */ }
    ///                 None => { /* dialog failed */ }
    ///             }
    ///         }
    ///         // ...
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn modal_dialog<T: mac_toolbox_core::dialogs::DialogItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::modal_dialog_typed::<T>()
    }

    /// Show a typed alert with exhaustive matching.
    ///
    /// The alert is defined by a type implementing [`AlertItems`], which
    /// specifies the ALRT resource ID and maps item numbers to enum variants.
    ///
    /// Returns `Some(variant)` for recognized item clicks, `None` if an
    /// unrecognized item was clicked.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// #[alert_rsrc(
    ///     id = 128,
    ///     bounds = [100, 150, 200, 400],
    ///     items = [static_text(bounds = [10, 50, 60, 240], "Save changes?")]
    /// )]
    /// enum SaveAlert {
    ///     #[button(bounds = [70, 20, 90, 80], text = "Save")]
    ///     Save,
    ///     #[button(bounds = [70, 90, 90, 160], text = "Don't Save")]
    ///     DontSave,
    ///     #[button(bounds = [70, 170, 90, 240], text = "Cancel")]
    ///     Cancel,
    /// }
    ///
    /// // Show the alert with type-safe result
    /// match ctx.alert::<SaveAlert>() {
    ///     Some(SaveAlert::Save) => { /* save and continue */ }
    ///     Some(SaveAlert::DontSave) => { /* discard and continue */ }
    ///     Some(SaveAlert::Cancel) => { /* cancel operation */ }
    ///     None => { /* unexpected item */ }
    /// }
    /// ```
    #[inline]
    pub fn alert<T: mac_toolbox_core::dialogs::AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::alert_typed::<T>()
    }

    /// Show a typed note alert (information icon) with exhaustive matching.
    ///
    /// Like [`alert`](Self::alert) but displays the note (information) icon.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// match ctx.note_alert::<InfoAlert>() {
    ///     Some(InfoAlert::Ok) => { /* acknowledged */ }
    ///     None => { /* unexpected item */ }
    /// }
    /// ```
    #[inline]
    pub fn note_alert<T: mac_toolbox_core::dialogs::AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::note_alert_typed::<T>()
    }

    /// Show a typed caution alert (warning icon) with exhaustive matching.
    ///
    /// Like [`alert`](Self::alert) but displays the caution (warning) icon.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// match ctx.caution_alert::<WarningAlert>() {
    ///     Some(WarningAlert::Proceed) => { /* continue with action */ }
    ///     Some(WarningAlert::Cancel) => { /* cancel action */ }
    ///     None => { /* unexpected item */ }
    /// }
    /// ```
    #[inline]
    pub fn caution_alert<T: mac_toolbox_core::dialogs::AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::caution_alert_typed::<T>()
    }

    /// Show a typed stop alert (error icon) with exhaustive matching.
    ///
    /// Like [`alert`](Self::alert) but displays the stop (error) icon.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// match ctx.stop_alert::<ErrorAlert>() {
    ///     Some(ErrorAlert::Ok) => { /* error acknowledged */ }
    ///     None => { /* unexpected item */ }
    /// }
    /// ```
    #[inline]
    pub fn stop_alert<T: mac_toolbox_core::dialogs::AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::stop_alert_typed::<T>()
    }

    // ========================================================================
    // Timing
    // ========================================================================

    /// Get the caret blink time in ticks.
    ///
    /// Use this as your sleep time when editing text.
    #[inline]
    pub fn caret_time(&self) -> u32 {
        mac_toolbox_core::events::get_caret_time()
    }

    /// Get the double-click threshold in ticks.
    #[inline]
    pub fn double_click_time(&self) -> u32 {
        mac_toolbox_core::events::get_double_click_time()
    }

    /// Get the current tick count.
    #[inline]
    pub fn tick_count(&self) -> u32 {
        unsafe { sys::TickCount() }
    }

    // ========================================================================
    // Mouse State
    // ========================================================================

    /// Check if the mouse button is currently pressed.
    #[inline]
    pub fn button(&self) -> bool {
        mac_toolbox_core::events::button()
    }

    /// Check if the mouse button is still down.
    #[inline]
    pub fn still_down(&self) -> bool {
        mac_toolbox_core::events::still_down()
    }

    /// Get the current mouse position.
    #[inline]
    pub fn mouse_position(&self) -> mac_toolbox_core::quickdraw::Point {
        mac_toolbox_core::events::get_mouse()
    }

    // ========================================================================
    // Graphics Port
    // ========================================================================

    /// Set a window as the current graphics port and return a port for drawing.
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// Accepts any type implementing [`AsWindow`](mac_toolbox_core::windows::AsWindow), including
    /// [`WindowHandle`](mac_toolbox_core::windows::WindowHandle) and [`WindowRef`](mac_toolbox_core::windows::WindowRef).
    ///
    /// The returned [`GraphicsPen`] provides both standard QuickDraw methods
    /// and color-specific operations like [`rgb_fore_color`](GraphicsPen::rgb_fore_color).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// app.run_with(1, |event, ctx| {
    ///     if let Event::Update(id) = event {
    ///         id.begin_update();
    ///         let port = ctx.set_port(&id);
    ///         port.erase_rect(&content);
    ///         id.end_update();
    ///     }
    ///     ControlFlow::Continue
    /// });
    /// ```
    #[inline]
    pub fn set_port(&mut self, window: &impl mac_toolbox_core::windows::Window) -> GraphicsPen<'_> {
        unsafe { sys::SetPort(window.as_ptr()) };
        unsafe { GraphicsPen::new() }
    }

    /// Set a black-and-white window as the current graphics port and return a port for drawing (legacy).
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// Accepts any type implementing [`AsBWWindow`](mac_toolbox_core::windows::AsBWWindow).
    ///
    /// For most Mac OS 8/9 applications, use [`set_port`](Self::set_port) with a
    /// [`WindowHandle`](mac_toolbox_core::windows::WindowHandle) instead for Color QuickDraw support.
    #[inline]
    pub fn set_bw_port(&mut self, window: impl mac_toolbox_core::windows::BWWindow) -> BWGraphicsPen<'_> {
        window.as_ref().set_port_internal();
        unsafe { BWGraphicsPen::new() }
    }

    // ========================================================================
    // Networking
    // ========================================================================

    /// Returns `true` if networking was initialized with [`MacApp::init_network()`].
    ///
    /// If this returns `false`, the networking methods (`tcp_connect`, `udp_bind`,
    /// `tcp_listen`, `dns_lookup`) will panic.
    #[inline]
    pub fn network_available(&self) -> bool {
        self.network_available
    }

    /// Create a TCP connection to a remote address.
    ///
    /// # Panics
    ///
    /// Panics if [`MacApp::init_network()`] was not called.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);
    /// let stream = ctx.tcp_connect(server_addr)?;
    /// ```
    #[inline]
    pub fn tcp_connect(
        &self,
        addr: mac_toolbox_core::net::SocketAddrV4,
    ) -> mac_toolbox_core::net::OTResult<mac_toolbox_core::net::TcpStream> {
        assert!(
            self.network_available,
            "networking not initialized - call init_network()"
        );
        mac_toolbox_core::net::TcpStream::connect(addr)
    }

    /// Create a UDP socket bound to a local address.
    ///
    /// Use [`Ipv4Addr::UNSPECIFIED`](mac_toolbox_core::net::Ipv4Addr::UNSPECIFIED) with port 0
    /// to let the system choose a local address and port.
    ///
    /// # Panics
    ///
    /// Panics if [`MacApp::init_network()`] was not called.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Bind to any available local address/port
    /// let local_addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0);
    /// let socket = ctx.udp_bind(local_addr)?;
    /// ```
    #[inline]
    pub fn udp_bind(
        &self,
        addr: mac_toolbox_core::net::SocketAddrV4,
    ) -> mac_toolbox_core::net::OTResult<mac_toolbox_core::net::UdpSocket> {
        assert!(
            self.network_available,
            "networking not initialized - call init_network()"
        );
        mac_toolbox_core::net::UdpSocket::bind(addr)
    }

    /// Create a TCP listener bound to a local address.
    ///
    /// # Panics
    ///
    /// Panics if [`MacApp::init_network()`] was not called.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let local_addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 8080);
    /// let listener = ctx.tcp_listen(local_addr)?;
    /// ```
    #[inline]
    pub fn tcp_listen(
        &self,
        addr: mac_toolbox_core::net::SocketAddrV4,
    ) -> mac_toolbox_core::net::OTResult<mac_toolbox_core::net::TcpListener> {
        assert!(
            self.network_available,
            "networking not initialized - call init_network()"
        );
        mac_toolbox_core::net::TcpListener::bind(addr)
    }

    /// Resolve a hostname to an IP address using DNS.
    ///
    /// The hostname should be an ASCII byte slice without a trailing dot
    /// (e.g., `b"example.com"`).
    ///
    /// # Panics
    ///
    /// Panics if [`MacApp::init_network()`] was not called.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let ip = ctx.dns_lookup("example.com")?;
    /// ```
    #[inline]
    pub fn dns_lookup(
        &self,
        hostname: &str,
    ) -> mac_toolbox_core::net::OTResult<mac_toolbox_core::net::Ipv4Addr> {
        assert!(
            self.network_available,
            "networking not initialized - call init_network()"
        );
        mac_toolbox_core::net::DnsResolver::new()?.resolve_one(hostname)
    }
}

// ============================================================================
// MacApp::run - Run with Application trait
// ============================================================================

impl<M: FromRawMenuSelection> MacApp<Ready<M>> {
    /// Run the application's main event loop with an Application handler.
    ///
    /// This method takes an [`Application`] implementor and runs the Classic Mac OS
    /// event loop, dispatching events to the appropriate handler methods.
    ///
    /// The menu type `M` is determined by the initialization chain - if you used
    /// `init_menus_with::<MenuSelection>()`, then your `Application` impl must use
    /// `MenuSelection` as its menu type.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::app::{Application, EventContext, MacApp};
    /// use mac_toolbox_macros::mac_main;
    ///
    /// struct MyApp { running: bool }
    ///
    /// impl Application for MyApp {
    ///     fn started(&mut self, _ctx: &mut EventContext) {
    ///         self.running = true;
    ///     }
    ///     fn should_quit(&self) -> bool { !self.running }
    /// }
    ///
    /// #[mac_main]
    /// fn main() {
    ///     MacApp::new().init_all().run(MyApp { running: false });
    /// }
    /// ```
    pub fn run<A: Application<M>>(self, mut app: A) -> ! {
        use mac_toolbox_core::events::{event_mask, wait_next_event, Event, EventRecord, WindowPart};

        let mut ctx = EventContext::new();

        // Notify app that we're starting
        app.started(&mut ctx);

        let mut event = EventRecord::new();
        loop {
            // Check for quit
            if app.should_quit() {
                break;
            }

            // Get sleep time from app
            let sleep = app.sleep_time(&ctx);

            // Poll for next event
            wait_next_event(event_mask::EVERY_EVENT, &mut event, sleep);

            // Parse and dispatch
            match event.parse() {
                Event::Null => {
                    app.idle(&mut ctx);
                    if app.should_quit() { break; }
                }
                Event::MouseDown(e) => {
                    // Check if click is in menu bar - handle automatically
                    let part = e.find_window();
                    if let WindowPart::MenuBar = part {
                        // Track through menus until user releases
                        let result = unsafe { sys::MenuSelect(e.location().to_sys()) };
                        // Unhighlight the menu title
                        unsafe { sys::HiliteMenu(0) };
                        // Convert to typed selection and dispatch
                        if let Some(raw) =
                            mac_toolbox_core::menus::RawMenuSelection::from_menu_select(result as i32)
                        {
                            if let Some(selection) = M::from_raw(raw) {
                                app.menu_command(selection, &mut ctx);
                                if app.should_quit() { break; }
                            }
                        }
                    } else {
                        // Non-menu-bar click - dispatch to app
                        app.mouse_down(e, &mut ctx);
                        if app.should_quit() { break; }
                    }
                }
                Event::MouseUp(e) => {
                    app.mouse_up(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::KeyDown(e) => {
                    app.key_down(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::KeyUp(e) => {
                    app.key_up(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::AutoKey(e) => {
                    app.auto_key(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::Update(id) => {
                    // Check if quitting BEFORE touching the window
                    if app.should_quit() { break; }
                    id.begin_update();
                    app.update(id, &mut ctx);
                    id.end_update();
                }
                Event::Activate(e) => {
                    // Check if quitting BEFORE processing window activation
                    if app.should_quit() { break; }
                    app.activate(e, &mut ctx);
                }
                Event::Disk(e) => {
                    app.disk_inserted(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::Suspend => {
                    ctx.set_in_background(true);
                    app.suspend(&mut ctx);
                    if app.should_quit() { break; }
                }
                Event::Resume(e) => {
                    ctx.set_in_background(false);
                    app.resume(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::MouseMoved(e) => {
                    app.mouse_moved(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::HighLevel(e) => {
                    app.high_level_event(e, &mut ctx);
                    if app.should_quit() { break; }
                }
                Event::Unknown { .. } => {}
            }
        }

        mac_toolbox_core::processes::exit_to_shell()
    }
}

// ============================================================================
// MacApp::run for WithNetwork - Run with automatic OT shutdown
// ============================================================================

impl<M: FromRawMenuSelection> MacApp<WithNetwork<M>> {
    /// Run the application's main event loop with automatic OpenTransport shutdown.
    ///
    /// This is the networking-aware version of [`MacApp<Ready>::run()`]. It provides
    /// the same event dispatching but automatically shuts down OpenTransport in the
    /// correct order (before `exit_to_shell`) to prevent crashes.
    ///
    /// When using this version, your [`Application`] implementation can access
    /// networking through [`EventContext`] methods like `tcp_connect()` and
    /// `udp_bind()`.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::app::{Application, EventContext, MacApp};
    /// use mac_toolbox_macros::mac_main;
    ///
    /// struct MyNetApp {
    ///     stream: Option<TcpStream>,
    ///     running: bool,
    /// }
    ///
    /// impl Application for MyNetApp {
    ///     fn started(&mut self, ctx: &mut EventContext) {
    ///         // Access networking through EventContext
    ///         let addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);
    ///         self.stream = ctx.tcp_connect(addr).ok();
    ///         self.running = true;
    ///     }
    ///
    ///     fn should_quit(&self) -> bool { !self.running }
    /// }
    ///
    /// #[mac_main]
    /// fn main() {
    ///     MacApp::new()
    ///         .init_all()
    ///         .init_network()
    ///         .expect("OpenTransport not available")
    ///         .run(MyNetApp { stream: None, running: false });
    /// }
    /// ```
    pub fn run<A: Application<M>>(self, mut app: A) -> ! {
        use mac_toolbox_core::events::{event_mask, wait_next_event, Event, EventRecord, WindowPart};

        let mut ctx = EventContext::new();

        // Enable networking APIs in the context
        ctx.set_network_available(true);

        // Notify app that we're starting
        app.started(&mut ctx);

        let mut event = EventRecord::new();
        loop {
            // Check for quit
            if app.should_quit() {
                break;
            }

            // Get sleep time from app
            let sleep = app.sleep_time(&ctx);

            // Poll for next event
            wait_next_event(event_mask::EVERY_EVENT, &mut event, sleep);

            // Parse and dispatch
            match event.parse() {
                Event::Null => {
                    app.idle(&mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::MouseDown(e) => {
                    // Check if click is in menu bar - handle automatically
                    let part = e.find_window();
                    if let WindowPart::MenuBar = part {
                        // Track through menus until user releases
                        let result = unsafe { sys::MenuSelect(e.location().to_sys()) };
                        // Unhighlight the menu title
                        unsafe { sys::HiliteMenu(0) };
                        // Convert to typed selection and dispatch
                        if let Some(raw) =
                            mac_toolbox_core::menus::RawMenuSelection::from_menu_select(result as i32)
                        {
                            if let Some(selection) = M::from_raw(raw) {
                                app.menu_command(selection, &mut ctx);
                                if app.should_quit() {
                                    break;
                                }
                            }
                        }
                    } else {
                        // Non-menu-bar click - dispatch to app
                        app.mouse_down(e, &mut ctx);
                        if app.should_quit() {
                            break;
                        }
                    }
                }
                Event::MouseUp(e) => {
                    app.mouse_up(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::KeyDown(e) => {
                    app.key_down(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::KeyUp(e) => {
                    app.key_up(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::AutoKey(e) => {
                    app.auto_key(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::Update(id) => {
                    // Check if quitting BEFORE touching the window
                    if app.should_quit() {
                        break;
                    }
                    id.begin_update();
                    app.update(id, &mut ctx);
                    id.end_update();
                }
                Event::Activate(e) => {
                    // Check if quitting BEFORE processing window activation
                    if app.should_quit() {
                        break;
                    }
                    app.activate(e, &mut ctx);
                }
                Event::Disk(e) => {
                    app.disk_inserted(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::Suspend => {
                    ctx.set_in_background(true);
                    app.suspend(&mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::Resume(e) => {
                    ctx.set_in_background(false);
                    app.resume(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::MouseMoved(e) => {
                    app.mouse_moved(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::HighLevel(e) => {
                    app.high_level_event(e, &mut ctx);
                    if app.should_quit() {
                        break;
                    }
                }
                Event::Unknown { .. } => {}
            }
        }

        // CRITICAL: Shut down OpenTransport BEFORE exit_to_shell
        // This prevents crashes caused by OT cleanup during event loop teardown
        // Safety: We own OPEN_TRANSPORT and Classic Mac OS is single-threaded
        unsafe {
            if let Some(ot) = OPEN_TRANSPORT.take() {
                ot.shutdown();
            }
        }

        mac_toolbox_core::processes::exit_to_shell()
    }
}

// ============================================================================
// Helper methods (available after Window Manager is initialized)
// ============================================================================

impl<State: WindowsInitialized> MacApp<State> {
    /// Get the QuickDraw API for accessing globals.
    ///
    /// This returns a [`QuickDraw`] handle that provides access to QuickDraw
    /// globals like screen bounds and standard patterns.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// ```
    #[inline]
    pub fn qd(&self) -> QuickDraw {
        QuickDraw::new()
    }

    /// Consume this MacApp and return an EventContext for manual event handling.
    ///
    /// Use this for custom event loops where you don't want to use `run()` or `run_with()`.
    /// The returned [`EventContext`] provides all window creation, drawing, and menu APIs.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    ///
    /// // Convert to EventContext for manual event handling
    /// let mut ctx = app.into_context();
    ///
    /// // Create window using context
    /// let handle = ctx.create_window(&bounds, p!("My Window"), true).unwrap();
    /// ctx.window(handle).show();
    ///
    /// // Manual event loop
    /// let mut event = EventRecord::new();
    /// loop {
    ///     wait_next_event(event_mask::EVERY_EVENT, &mut event, 1);
    ///     // ... handle events using ctx ...
    /// }
    /// ```
    #[inline]
    pub fn into_context(self) -> EventContext {
        EventContext::new()
    }
}
