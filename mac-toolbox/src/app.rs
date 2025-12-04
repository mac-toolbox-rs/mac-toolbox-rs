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
//! use mac_toolbox::app::MacApp;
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

use crate::menus::{FromRawMenuSelection, MenuBar, RawMenuSelection};
use crate::quickdraw::port::{BWGraphicsPen, GraphicsPen};
use crate::quickdraw::{init_graf, qd_globals_mut_ptr, qd_rand_seed_ptr, Point, QuickDraw, Rect};
use crate::strings::pstr;
use crate::sys;
use crate::windows::{proc_id, AsBWWindow, AsWindow, BWWindow, Window};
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
    pub fn init_menus_with<M: crate::menus::MenuBarSetup>(self) -> MacApp<WithMenus<M>> {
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
    /// use mac_toolbox::windows::Window;
    ///
    /// let mut app = MacApp::new().init_all();
    /// let window = app.new_window(&bounds, p!("Simple App"), true);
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
    ///         Event::Update(window) => {
    ///             window.begin_update();
    ///             let port = ctx.set_port(&window);
    ///             port.erase_rect(&content);
    ///             // ... draw ...
    ///             window.end_update();
    ///         }
    ///         _ => {}
    ///     }
    ///     ControlFlow::Continue
    /// });
    /// ```
    pub fn run_with<F>(self, sleep_ticks: u32, mut handler: F) -> !
    where
        F: FnMut(crate::events::Event, &mut EventContext) -> ControlFlow,
    {
        use crate::events::{event_mask, wait_next_event, EventRecord};

        let mut ctx = EventContext::new();
        let mut event = EventRecord::new();
        loop {
            wait_next_event(event_mask::EVERY_EVENT, &mut event, sleep_ticks);
            let parsed = event.parse();

            if let ControlFlow::Exit = handler(parsed, &mut ctx) {
                break;
            }
        }

        crate::processes::exit_to_shell()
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
/// use mac_toolbox::windows::Window;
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
///     window: Option<Window>,
///     running: bool,
/// }
///
/// impl Application<MenuSelection> for MyApp {
///     fn started(&mut self, ctx: &mut EventContext) {
///         setup_menu_bar(ctx);  // Generated by #[menu_bar]
///         let bounds = ctx.screen_bounds().inset_by(50, 50);
///         self.window = Some(ctx.new_window(&bounds, p!("My App"), true));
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
    fn mouse_down(&mut self, event: crate::events::MouseEvent, ctx: &mut EventContext) {}

    /// Called when the mouse button is released.
    #[allow(unused_variables)]
    fn mouse_up(&mut self, event: crate::events::MouseEvent, ctx: &mut EventContext) {}

    /// Called when the mouse moves outside the cursor region.
    #[allow(unused_variables)]
    fn mouse_moved(&mut self, event: crate::events::MouseMovedEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // Keyboard Events
    // ========================================================================

    /// Called when a key is pressed.
    #[allow(unused_variables)]
    fn key_down(&mut self, event: crate::events::KeyEvent, ctx: &mut EventContext) {}

    /// Called when a key is released.
    #[allow(unused_variables)]
    fn key_up(&mut self, event: crate::events::KeyEvent, ctx: &mut EventContext) {}

    /// Called when a key auto-repeats.
    #[allow(unused_variables)]
    fn auto_key(&mut self, event: crate::events::KeyEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // Window Events
    // ========================================================================

    /// Called when a window needs to be redrawn.
    ///
    /// The runtime automatically calls `begin_update()` before and `end_update()` after
    /// this method, so you only need to perform drawing operations.
    #[allow(unused_variables)]
    fn update(&mut self, window: crate::windows::WindowRef, ctx: &mut EventContext) {}

    /// Called when a window is activated or deactivated.
    #[allow(unused_variables)]
    fn activate(&mut self, event: crate::events::ActivateEvent, ctx: &mut EventContext) {}

    // ========================================================================
    // System Events
    // ========================================================================

    /// Called when the application is moved to the background.
    #[allow(unused_variables)]
    fn suspend(&mut self, ctx: &mut EventContext) {}

    /// Called when the application is brought to the foreground.
    #[allow(unused_variables)]
    fn resume(&mut self, event: crate::events::ResumeEvent, ctx: &mut EventContext) {}

    /// Called when a disk is inserted.
    #[allow(unused_variables)]
    fn disk_inserted(&mut self, event: crate::events::DiskEvent, ctx: &mut EventContext) {}

    /// Called when a high-level event (Apple Event) is received.
    #[allow(unused_variables)]
    fn high_level_event(&mut self, event: crate::events::HighLevelEvent, ctx: &mut EventContext) {}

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
pub struct EventContext {
    in_background: bool,
    screen_bounds: Rect,
}

impl EventContext {
    /// Create a new EventContext.
    pub(crate) fn new() -> Self {
        Self {
            in_background: false,
            screen_bounds: QuickDraw::new().screen_bounds(),
        }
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
    /// Returns a non-owning [`WindowRef`] since the caller doesn't own the window.
    pub fn front_window(&self) -> Option<crate::windows::WindowRef> {
        crate::windows::front_window()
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
    pub fn setup_menu_bar<M: crate::menus::MenuBarSetup>(&self) {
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

    /// Create a new window.
    #[inline]
    pub fn new_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> Window {
        Window::new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Create a new black-and-white window (legacy).
    #[inline]
    pub fn new_bw_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> BWWindow {
        BWWindow::new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Create a new window from a typed window template.
    ///
    /// This loads the WIND resource for the given template and creates
    /// a color window. Returns `None` if the window could not be created.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use mac_toolbox::windows::WindowTemplate;
    /// use mac_toolbox_rsrc::*;
    ///
    /// #[window_rsrc(base_id = 128)]
    /// enum AppWindows {
    ///     #[wind(bounds = [50, 50, 350, 500], title = "Main")]
    ///     Main,
    ///     #[wind(bounds = [100, 100, 200, 300], title = "Tools", proc = NoGrowDoc)]
    ///     Palette,
    /// }
    ///
    /// // In your Application impl:
    /// fn started(&mut self, ctx: &mut EventContext) {
    ///     if let Some(window) = ctx.new_window_from_template(AppWindows::Main) {
    ///         window.show();
    ///         self.main_window = Some(window);
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn new_window_from_template<T: crate::windows::WindowTemplate>(
        &self,
        template: T,
    ) -> Option<Window> {
        template.create()
    }

    /// Create a new black-and-white window from a typed window template.
    ///
    /// This loads the WIND resource for the given template and creates
    /// a legacy B&W window. Returns `None` if the window could not be created.
    #[inline]
    pub fn new_bw_window_from_template<T: crate::windows::WindowTemplate>(
        &self,
        template: T,
    ) -> Option<BWWindow> {
        template.create_bw()
    }

    // ========================================================================
    // Window Operations
    // ========================================================================

    /// Find which window part contains a point.
    #[inline]
    pub fn find_window(&self, point: crate::quickdraw::Point) -> crate::events::WindowPart {
        crate::events::find_window(point)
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
    // Dialogs
    // ========================================================================

    /// Show a typed modal dialog with exhaustive matching.
    ///
    /// The dialog is defined by a type implementing [`DialogItems`](crate::dialogs::DialogItems),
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
    pub fn modal_dialog<T: crate::dialogs::DialogItems>(&mut self) -> Option<T> {
        crate::dialogs::modal_dialog_typed::<T>()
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
    pub fn alert<T: crate::dialogs::AlertItems>(&mut self) -> Option<T> {
        crate::dialogs::alert_typed::<T>()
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
    pub fn note_alert<T: crate::dialogs::AlertItems>(&mut self) -> Option<T> {
        crate::dialogs::note_alert_typed::<T>()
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
    pub fn caution_alert<T: crate::dialogs::AlertItems>(&mut self) -> Option<T> {
        crate::dialogs::caution_alert_typed::<T>()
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
    pub fn stop_alert<T: crate::dialogs::AlertItems>(&mut self) -> Option<T> {
        crate::dialogs::stop_alert_typed::<T>()
    }

    // ========================================================================
    // Timing
    // ========================================================================

    /// Get the caret blink time in ticks.
    ///
    /// Use this as your sleep time when editing text.
    #[inline]
    pub fn caret_time(&self) -> u32 {
        crate::events::get_caret_time()
    }

    /// Get the double-click threshold in ticks.
    #[inline]
    pub fn double_click_time(&self) -> u32 {
        crate::events::get_double_click_time()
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
        crate::events::button()
    }

    /// Check if the mouse button is still down.
    #[inline]
    pub fn still_down(&self) -> bool {
        crate::events::still_down()
    }

    /// Get the current mouse position.
    #[inline]
    pub fn mouse_position(&self) -> crate::quickdraw::Point {
        crate::events::get_mouse()
    }

    // ========================================================================
    // Graphics Port
    // ========================================================================

    /// Set a window as the current graphics port and return a port for drawing.
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// Accepts any type implementing [`AsWindow`](crate::windows::AsWindow), including
    /// both owned [`Window`](crate::windows::Window) and borrowed [`WindowRef`](crate::windows::WindowRef).
    ///
    /// The returned [`GraphicsPen`] provides both standard QuickDraw methods
    /// and color-specific operations like [`rgb_fore_color`](GraphicsPen::rgb_fore_color).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// app.run_with(1, |event, ctx| {
    ///     if let Event::Update(window) = event {
    ///         window.begin_update();
    ///         let port = ctx.set_port(window);
    ///         port.erase_rect(&content);
    ///         window.end_update();
    ///     }
    ///     ControlFlow::Continue
    /// });
    /// ```
    #[inline]
    pub fn set_port(&mut self, window: impl crate::windows::AsWindow) -> GraphicsPen<'_> {
        window.as_window().set_port_internal();
        unsafe { GraphicsPen::new() }
    }

    /// Set a black-and-white window as the current graphics port and return a port for drawing (legacy).
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// Accepts any type implementing [`AsBWWindow`](crate::windows::AsBWWindow).
    ///
    /// For most Mac OS 8/9 applications, use [`set_port`](Self::set_port) with a
    /// [`Window`](crate::windows::Window) instead for Color QuickDraw support.
    #[inline]
    pub fn set_bw_port(&mut self, window: impl crate::windows::AsBWWindow) -> BWGraphicsPen<'_> {
        window.as_bw_window().set_port_internal();
        unsafe { BWGraphicsPen::new() }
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
        use crate::events::{event_mask, wait_next_event, Event, EventRecord, WindowPart};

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
                Event::Null => app.idle(&mut ctx),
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
                            crate::menus::RawMenuSelection::from_menu_select(result as i32)
                        {
                            if let Some(selection) = M::from_raw(raw) {
                                app.menu_command(selection, &mut ctx);
                            }
                        }
                    } else {
                        // Non-menu-bar click - dispatch to app
                        app.mouse_down(e, &mut ctx);
                    }
                }
                Event::MouseUp(e) => app.mouse_up(e, &mut ctx),
                Event::KeyDown(e) => app.key_down(e, &mut ctx),
                Event::KeyUp(e) => app.key_up(e, &mut ctx),
                Event::AutoKey(e) => app.auto_key(e, &mut ctx),
                Event::Update(w) => {
                    w.begin_update();
                    app.update(w, &mut ctx);
                    w.end_update();
                }
                Event::Activate(e) => app.activate(e, &mut ctx),
                Event::Disk(e) => app.disk_inserted(e, &mut ctx),
                Event::Suspend => {
                    ctx.set_in_background(true);
                    app.suspend(&mut ctx);
                }
                Event::Resume(e) => {
                    ctx.set_in_background(false);
                    app.resume(e, &mut ctx);
                }
                Event::MouseMoved(e) => app.mouse_moved(e, &mut ctx),
                Event::HighLevel(e) => app.high_level_event(e, &mut ctx),
                Event::Unknown { .. } => {}
            }
        }

        crate::processes::exit_to_shell()
    }
}

// ============================================================================
// Window creation methods (available after Window Manager is initialized)
// ============================================================================

impl<State: WindowsInitialized> MacApp<State> {
    /// Create a new window.
    ///
    /// This is a convenience method that creates a standard color document window
    /// with reasonable defaults. For more control, use [`Window::new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Panics
    /// Panics if window creation fails.
    #[inline]
    pub fn new_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> Window {
        Window::new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Try to create a new window.
    ///
    /// This is a convenience method that creates a standard color document window
    /// with reasonable defaults. For more control, use [`Window::try_new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Returns
    /// `Some(Window)` on success, `None` if window creation failed.
    #[inline]
    pub fn try_new_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> Option<Window> {
        Window::try_new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Create a new black-and-white window (legacy).
    ///
    /// This is a convenience method that creates a B&W document window
    /// with reasonable defaults. For more control, use [`BWWindow::new`] directly.
    ///
    /// For most Mac OS 8/9 applications, use [`new_window`](Self::new_window) instead
    /// for Color QuickDraw support.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Panics
    /// Panics if window creation fails.
    #[inline]
    pub fn new_bw_window(&self, bounds: &Rect, title: &pstr, go_away: bool) -> BWWindow {
        BWWindow::new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Try to create a new black-and-white window (legacy).
    ///
    /// This is a convenience method that creates a B&W document window
    /// with reasonable defaults. For more control, use [`BWWindow::try_new`] directly.
    ///
    /// # Arguments
    /// * `bounds` - The window's content region bounds in global coordinates
    /// * `title` - The window title (Pascal string)
    /// * `go_away` - Whether the window has a close box
    ///
    /// # Returns
    /// `Some(BWWindow)` on success, `None` if window creation failed.
    #[inline]
    pub fn try_new_bw_window(
        &self,
        bounds: &Rect,
        title: &pstr,
        go_away: bool,
    ) -> Option<BWWindow> {
        BWWindow::try_new(bounds, title, true, proc_id::DOCUMENT_PROC, go_away)
    }

    /// Get the QuickDraw API for accessing globals.
    ///
    /// This returns a [`QuickDraw`] handle that provides access to QuickDraw
    /// globals like screen bounds and standard patterns. This can be called
    /// multiple times without restriction.
    ///
    /// For drawing operations, use [`set_port()`](Self::set_port) which enforces
    /// single-port exclusivity.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// let black = app.qd().black();
    /// ```
    #[inline]
    pub fn qd(&self) -> QuickDraw {
        QuickDraw::new()
    }

    /// Set a window as the current graphics port and return a port for drawing.
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// Accepts any type implementing [`AsWindow`](crate::windows::AsWindow), including
    /// both owned [`Window`](crate::windows::Window) and borrowed [`WindowRef`](crate::windows::WindowRef).
    ///
    /// The returned [`GraphicsPen`] provides both standard QuickDraw methods
    /// and color-specific operations like [`rgb_fore_color`](GraphicsPen::rgb_fore_color).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// let window = app.new_window(&bounds, p!("My Window"), true);
    ///
    /// let port = app.set_port(&window);
    /// port.rgb_fore_color(&RGBColor::RED);
    /// port.paint_oval(&bounds.to_local());
    /// // port is dropped here, releasing the borrow on app
    /// ```
    #[inline]
    pub fn set_port(&mut self, window: impl AsWindow) -> GraphicsPen<'_> {
        window.as_window().set_port_internal();
        unsafe { GraphicsPen::new() }
    }

    /// Set a black-and-white window as the current graphics port and return a port for drawing (legacy).
    ///
    /// Takes `&mut self` to ensure only one graphics port exists at a time,
    /// matching Classic Mac OS's single "current port" (`thePort`) model.
    ///
    /// Accepts any type implementing [`AsBWWindow`](crate::windows::AsBWWindow).
    ///
    /// For most Mac OS 8/9 applications, use [`set_port`](Self::set_port) with a
    /// [`Window`](crate::windows::Window) instead for Color QuickDraw support.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let mut app = MacApp::new().init_all();
    /// let bounds = app.qd().screen_bounds().inset_by(50, 50);
    /// let window = app.new_bw_window(&bounds, p!("My Window"), true);
    ///
    /// let port = app.set_bw_port(&window);
    /// port.paint_oval(&bounds.to_local());
    /// // port is dropped here, releasing the borrow on app
    /// ```
    #[inline]
    pub fn set_bw_port(&mut self, window: impl AsBWWindow) -> BWGraphicsPen<'_> {
        window.as_bw_window().set_port_internal();
        unsafe { BWGraphicsPen::new() }
    }
}
