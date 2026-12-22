//! Application builder with compile-time manager tracking.
//!
//! The [`AppBuilder`] type provides a builder pattern for initializing
//! Toolbox managers with compile-time dependency verification.

use crate::manager::{
    AppContext, Contains, CursorManager, HasManager, Manager, ManagerSet, MinimalManagers,
    StandardManagers, WindowManager,
};
use crate::runtime::{run_app, Application};
use core::marker::PhantomData;

/// Flag to ensure AppBuilder is only created once.
/// Uses a simple static mut since Classic Mac OS is single-threaded.
static mut APP_BUILDER_CREATED: bool = false;

/// Application builder with compile-time manager tracking.
///
/// `AppBuilder` uses the type system to track which managers have been
/// initialized. The type parameter `Managers` is a tuple of all initialized
/// managers.
///
/// # Zero-Cost
///
/// `AppBuilder` is a zero-sized type - it generates no runtime overhead.
/// All manager tracking happens at compile time through the type system.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox_app::{AppBuilder, Application};
/// use mac_toolbox_app::manager::*;
///
/// // Add managers one at a time (compile-time dependency checking)
/// AppBuilder::new()
///     .add_manager::<QuickDraw>()
///     .add_manager::<FontManager>()
///     .add_manager::<WindowManager>()
///     .add_manager::<MenuManager>()
///     .add_manager::<TextEdit>()
///     .add_manager::<DialogManager>()
///     .add_manager::<CursorManager>()
///     .run::<MyApp>();
///
/// // Or use convenience methods
/// AppBuilder::new()
///     .standard()  // All standard managers
///     .run::<MyApp>();
/// ```
pub struct AppBuilder<Managers: ManagerSet = ()> {
    _managers: PhantomData<Managers>,
    // Neither `Send` nor `Sync`: it starts the Toolbox, on the main thread.
    _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
}

impl AppBuilder<()> {
    /// Create a new application builder.
    ///
    /// This initializes the builder with no managers. Use [`add_manager`](Self::add_manager)
    /// or convenience methods like [`standard`](Self::standard) to add managers.
    ///
    /// # Panics
    ///
    /// Panics if an `AppBuilder` has already been created. Only one application
    /// instance can exist per program.
    #[inline]
    pub fn new() -> Self {
        mac_toolbox_core::main_thread::assert_main("AppBuilder::new");
        // Ensure only one AppBuilder is ever created.
        // Safety: Classic Mac OS is single-threaded, so no synchronization needed.
        unsafe {
            if APP_BUILDER_CREATED {
                // Double initialization - exit rather than panic
                // to avoid pulling in core::fmt infrastructure
                mac_toolbox_core::sys::ExitToShell();
            }
            APP_BUILDER_CREATED = true;
        }

        AppBuilder {
            _managers: PhantomData,
            _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
        }
    }
}

impl Default for AppBuilder<()> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: ManagerSet> AppBuilder<M> {
    /// Add a manager to the builder.
    ///
    /// This initializes the specified manager and adds it to the type-level
    /// set of initialized managers.
    ///
    /// # Compile-Time Dependency Checking
    ///
    /// The compiler will reject this call if the manager's dependencies
    /// haven't been initialized yet. For example, `FontManager` requires
    /// `QuickDraw`, so this won't compile:
    ///
    /// ```rust,ignore
    /// AppBuilder::new()
    ///     .add_manager::<FontManager>()  // Error: QuickDraw not initialized
    ///     .run::<MyApp>();
    /// ```
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// AppBuilder::new()
    ///     .add_manager::<QuickDraw>()
    ///     .add_manager::<FontManager>()  // OK: QuickDraw is initialized
    ///     .run::<MyApp>();
    /// ```
    #[inline]
    pub fn add_manager<N: Manager>(self) -> AppBuilder<(N, M)>
    where
        M: Contains<N::Dependencies>,
    {
        N::init();
        AppBuilder {
            _managers: PhantomData,
            _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
        }
    }

    /// Initialize minimal managers for simple graphics applications.
    ///
    /// This adds QuickDraw, Font Manager, and Window Manager.
    /// Use this for applications that don't need menus, dialogs, or text editing.
    ///
    /// The application names the set, as [`Application`]'s default is
    /// [`StandardManagers`] (`examples/minimal.rs`):
    ///
    /// ```rust,ignore
    /// impl Application<MinimalManagers> for MySimpleApp { /* ... */ }
    ///
    /// AppBuilder::new()
    ///     .minimal()
    ///     .run::<MySimpleApp>();
    /// ```
    #[inline]
    pub fn minimal(self) -> AppBuilder<MinimalManagers> {
        MinimalManagers::init_all();
        AppBuilder {
            _managers: PhantomData,
            _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
        }
    }

    /// Initialize all standard managers.
    ///
    /// This adds all core managers in the correct order: QuickDraw,
    /// Font Manager, Window Manager, Menu Manager, TextEdit, Dialog Manager,
    /// and Cursor Manager.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// AppBuilder::new()
    ///     .standard()
    ///     .run::<MyApp>();
    /// ```
    #[inline]
    pub fn standard(self) -> AppBuilder<StandardManagers> {
        StandardManagers::init_all();
        AppBuilder {
            _managers: PhantomData,
            _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
        }
    }

    mac_toolbox_core::__with_net! {
        /// Initialize all standard managers plus networking.
        ///
        /// This adds all core managers plus OpenTransport for TCP, UDP,
        /// and DNS networking. Only without std: a program with the feature
        /// `std` uses `std::net` and builds with [`standard`](Self::standard).
        ///
        /// # Example
        ///
        /// ```rust,ignore
        /// AppBuilder::new()
        ///     .network()
        ///     .run::<MyNetworkApp>();
        /// ```
        #[inline]
        pub fn network(self) -> AppBuilder<crate::manager::NetworkManagers> {
            <crate::manager::NetworkManagers as ManagerSet>::init_all();
            AppBuilder {
                _managers: PhantomData,
                _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
            }
        }
    }
}

// Only allow running with windows (and so QuickDraw, which the arrow needs)
impl<M: ManagerSet + HasManager<WindowManager>> AppBuilder<M> {
    /// Run the application with the specified handler.
    ///
    /// This starts the event loop and dispatches events to your
    /// [`Application`] implementation.
    ///
    /// # Two-Phase Initialization
    ///
    /// The application is created in two phases:
    /// 1. [`Application::new()`] - Creates the struct with initial values
    /// 2. [`Application::init()`] - Initializes with access to the context
    ///
    /// # Requirements
    ///
    /// The `WindowManager` must be initialized: with
    /// [`minimal()`](Self::minimal), with [`standard()`](Self::standard), or
    /// one manager at a time. A set without the `CursorManager` still starts
    /// with the arrow cursor (not the watch the Finder leaves).
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// struct MyApp { /* ... */ }
    ///
    /// impl Application for MyApp {
    ///     fn new() -> Self {
    ///         MyApp { /* initial values */ }
    ///     }
    ///
    ///     fn init(&mut self, ctx: &mut Ctx) {
    ///         // Setup with context access
    ///     }
    ///
    ///     fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
    ///         // Handle events
    ///         Command::None
    ///     }
    /// }
    ///
    /// AppBuilder::new()
    ///     .standard()
    ///     .run::<MyApp>();
    /// ```
    #[inline]
    pub fn run<A: Application<M>>(self) -> ! {
        if !M::has::<CursorManager>() {
            // InitCursor, which needs only QuickDraw, and the random seed.
            <CursorManager as Manager>::init();
        }
        let has_networking = has_networking::<M>();
        let mut ctx: AppContext<M> = AppContext::from_network_available(has_networking);

        #[cfg(feature = "async")]
        crate::tasks::install::<A, M>(&mut ctx);

        // Two-phase initialization: new() then init()
        let mut app = A::new();
        app.init(&mut ctx);

        run_app(app, ctx, M::has::<crate::manager::MenuManager>())
    }
}

/// Whether the set has Open Transport (always false with std, which has no
/// such manager).
#[inline]
#[allow(unused_mut, unused_assignments)]
fn has_networking<M: ManagerSet>() -> bool {
    let mut has = false;
    mac_toolbox_core::__with_net! {
        has = M::has::<crate::manager::OpenTransport>();
    }
    has
}
