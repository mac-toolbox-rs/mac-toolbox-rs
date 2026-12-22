//! Core traits for the zero-cost manager system.
//!
//! This module defines the foundational traits that enable compile-time
//! dependency verification for Toolbox managers.

// Forward declaration for HasSubsystem trait
// The actual AppContext type is defined in context module
use core::marker::PhantomData;

/// A zero-cost manager that initializes a Toolbox subsystem.
///
/// Managers are types, not values - they exist only at compile time and
/// generate no runtime overhead. Each manager represents a Toolbox subsystem
/// that must be initialized before use (e.g., QuickDraw, Font Manager, etc.).
///
/// # Dependencies
///
/// The `Dependencies` associated type specifies which other managers must
/// be initialized before this one. The [`AppBuilder`](crate::AppBuilder) uses
/// this to verify correct initialization order at compile time.
///
/// # Example
///
/// ```rust,ignore
/// pub struct FontManager;
///
/// impl Manager for FontManager {
///     type Dependencies = (QuickDraw, ());
///
///     fn init() {
///         unsafe { sys::InitFonts() };
///     }
/// }
/// ```
pub trait Manager: Sized + 'static {
    /// Other managers that must be initialized before this one.
    ///
    /// Use `()` for managers with no dependencies (like QuickDraw).
    /// Use a cons-list `(M1, (M2, ()))` for multiple dependencies.
    type Dependencies: ManagerSet;

    /// Initialize the Toolbox subsystem.
    ///
    /// This is called once at startup by [`AppBuilder::add_manager`](crate::AppBuilder::add_manager).
    /// The implementation should call the appropriate Toolbox initialization function.
    fn init();

    /// Shut the subsystem down, when the event loop has ended and before the
    /// application quits. Most managers have nothing to do.
    ///
    /// The framework calls this only for the managers in the application's
    /// set, so a program links only the code of the managers it uses (an
    /// application without `OpenTransport`, and every one with std, imports
    /// nothing from the Open Transport libraries).
    #[inline]
    fn shutdown() {}
}

/// A compile-time collection of managers.
///
/// This trait is implemented for `()` (empty set) and cons-list tuples of managers.
/// It provides the mechanism for tracking which managers have been initialized.
///
/// The cons-list structure is: `(Head, Tail)` where Head is a Manager and Tail is a ManagerSet.
/// For example: `(CursorManager, (DialogManager, (TextEdit, ()))))`
///
/// You typically don't implement this trait directly - it's implemented
/// automatically for tuples of managers.
pub trait ManagerSet: Sized + 'static {
    /// Initialize all managers in this set.
    ///
    /// This recursively initializes dependencies first, then each manager.
    fn init_all();

    /// Shut down all managers in this set, the last one initialized first.
    fn shutdown_all();

    /// Check if this set contains a specific manager type.
    ///
    /// This is a compile-time constant that enables dead code elimination.
    fn has<M: Manager>() -> bool;
}

/// Compile-time check: manager set contains manager M.
///
/// This trait is implemented for manager sets that include the specified
/// manager type. It enables compile-time verification that a manager has
/// been initialized before accessing its functionality.
///
/// # Compile-Time Errors
///
/// If you try to use a method that requires a manager you haven't added,
/// you'll get a clear compile error:
///
/// ```text
/// error: the trait bound `...: HasManager<FontManager>` is not satisfied
/// ```
pub trait HasManager<M: Manager>: ManagerSet {}

/// Compile-time check: manager set contains all managers in Required.
///
/// This trait is used by [`AppBuilder::add_manager`](crate::AppBuilder::add_manager)
/// to verify that all dependencies of a manager are satisfied before
/// allowing initialization.
pub trait Contains<Required: ManagerSet>: ManagerSet {}

/// Trait for managers that provide a subsystem API.
///
/// This trait enables the `ctx.get::<Manager>()` pattern, where each manager
/// defines its own subsystem type that provides access to its functionality.
///
/// # Lifetime Design
///
/// The subsystem type uses a GAT (Generic Associated Type) `Subsystem<'a>` to
/// properly track the borrow of `AppContext`. This enables patterns like:
///
/// ```rust,ignore
/// // Setting the graphics port returns a pen that borrows ctx
/// let port = ctx.get::<WindowManager>().set_port(&window);
/// port.draw_string(p!("Hello"));
/// // port dropped here, ctx can be used again
/// ```
///
/// # Example Implementation
///
/// ```rust,ignore
/// impl HasSubsystem for WindowManager {
///     type Subsystem<'a> = Windows<'a>;
///
///     fn subsystem(ctx: &mut AppContextBase) -> Windows<'_> {
///         Windows::new(ctx)
///     }
/// }
/// ```
pub trait HasSubsystem: Manager {
    /// The subsystem API type for this manager.
    ///
    /// This is typically a struct that borrows `AppContext` and provides
    /// methods specific to this manager's functionality.
    type Subsystem<'a>;

    /// Create the subsystem API from an AppContext reference.
    ///
    /// This is called by `AppContext::get::<M>()` to construct the subsystem.
    /// The lifetime `'a` flows from the `&'a mut AppContext` borrow, ensuring
    /// proper lifetime tracking for graphics port patterns.
    fn subsystem(ctx: &mut AppContextBase) -> Self::Subsystem<'_>;
}

/// Base AppContext without generic parameter.
///
/// This is the actual storage for `AppContext<M>`. The generic `AppContext<M>`
/// wraps this and adds manager-dependent API access.
pub struct AppContextBase {
    pub(crate) in_background: bool,
    pub(crate) screen_bounds: mac_toolbox_core::quickdraw::Rect,
    /// Reserved for future network availability tracking.
    pub(crate) _network_available: bool,
    pub(crate) _main_only: mac_toolbox_core::main_thread::MainThreadOnly,
    /// What tasks have for the application (a `Rc<Posts<A, M>>`): see `tasks`.
    #[cfg(feature = "async")]
    pub(crate) posts: Option<alloc::rc::Rc<dyn core::any::Any>>,
}

/// Generic AppContext that tracks installed managers at the type level.
///
/// The `M` type parameter is a `ManagerSet` representing which managers
/// have been initialized. This enables compile-time checking that you
/// only access subsystems for which the manager has been installed.
///
/// # Accessing Subsystems
///
/// Use `ctx.get::<ManagerType>()` to access a manager's subsystem:
///
/// ```rust,ignore
/// // Only compiles if WindowManager is installed
/// let windows = ctx.get::<WindowManager>();
/// let handle = windows.create(&bounds, title, true);
///
/// // Only compiles if MenuManager is installed
/// ctx.get::<MenuManager>().setup::<MenuSelection>();
/// ```
pub struct AppContext<M: ManagerSet> {
    pub(crate) base: AppContextBase,
    pub(crate) _managers: PhantomData<M>,
}

impl<M: ManagerSet> AppContext<M> {
    /// Access a manager's subsystem API.
    ///
    /// This method is only available when the manager `Mgr` is installed in
    /// this context (verified at compile time via `HasManager<Mgr>` bound).
    ///
    /// The borrow of `self` flows through to the returned subsystem, enabling
    /// patterns like graphics port scoping where the port holds a borrow.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // Access window creation API
    /// let handle = ctx.get::<WindowManager>().create(&bounds, p!("Title"), true);
    ///
    /// // Access menu API
    /// ctx.get::<MenuManager>().setup::<MenuSelection>();
    ///
    /// // Access dialog API
    /// ctx.get::<DialogManager>().modal::<AboutDialog>();
    ///
    /// // Graphics port with proper lifetime tracking
    /// let port = ctx.get::<WindowManager>().set_port(&window);
    /// port.draw_string(p!("Hello"));
    /// // port dropped, ctx usable again
    /// ```
    #[inline]
    pub fn get<Mgr: HasSubsystem>(&mut self) -> Mgr::Subsystem<'_>
    where
        M: HasManager<Mgr>,
    {
        Mgr::subsystem(&mut self.base)
    }

}
