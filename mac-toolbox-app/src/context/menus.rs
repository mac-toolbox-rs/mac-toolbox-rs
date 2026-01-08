//! Menus subsystem - menu bar setup.
//!
//! Access via `ctx.get::<MenuManager>()`.

use crate::manager::{AppContextBase, HasSubsystem, MenuManager};
use mac_toolbox_core::menus::{MenuBar, MenuBarSetup};

/// Menus subsystem for menu bar management.
///
/// Access via `ctx.get::<MenuManager>()`.
///
/// # Example
///
/// ```rust,ignore
/// // Set up the menu bar from a typed enum
/// ctx.get::<MenuManager>().setup::<MenuSelection>();
///
/// // Or access the menu bar directly
/// let bar = ctx.get::<MenuManager>().bar();
/// ```
pub struct Menus<'a> {
    _ctx: &'a AppContextBase,
}

impl<'a> Menus<'a> {
    pub(crate) fn new(ctx: &'a mut AppContextBase) -> Self {
        Self { _ctx: ctx }
    }

    /// Get the menu bar handle.
    #[inline]
    pub fn bar(&self) -> MenuBar {
        MenuBar::new()
    }

    /// Set up the menu bar for a typed menu selection enum.
    ///
    /// This loads and installs all menus defined in the `#[menu_bar_rsrc]` enum,
    /// then draws the menu bar to display them.
    #[inline]
    pub fn setup<T: MenuBarSetup>(&self) {
        let bar = self.bar();
        T::setup(&bar);
        bar.draw();
    }
}

impl HasSubsystem for MenuManager {
    type Subsystem<'a> = Menus<'a>;

    fn subsystem(ctx: &mut AppContextBase) -> Menus<'_> {
        Menus::new(ctx)
    }
}
