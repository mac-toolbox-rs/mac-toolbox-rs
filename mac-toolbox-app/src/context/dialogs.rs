//! Dialogs subsystem - modal dialogs and alerts.
//!
//! Access via `ctx.get::<DialogManager>()`.

use crate::manager::{AppContextBase, DialogManager, HasSubsystem};
use mac_toolbox_core::dialogs::{AlertItems, DialogItems};

/// Dialogs subsystem for modal dialogs and alerts.
///
/// Access via `ctx.get::<DialogManager>()`.
///
/// # Example
///
/// ```rust,ignore
/// // Show a modal dialog with typed result
/// match ctx.get::<DialogManager>().modal::<AboutDialog>() {
///     Some(AboutDialog::Ok) => { /* user clicked OK */ }
///     None => { /* dialog failed to load */ }
/// }
///
/// // Show a stop alert
/// ctx.get::<DialogManager>().stop::<ErrorAlert>();
/// ```
pub struct Dialogs<'a> {
    _ctx: &'a mut AppContextBase,
}

impl<'a> Dialogs<'a> {
    pub(crate) fn new(ctx: &'a mut AppContextBase) -> Self {
        Self { _ctx: ctx }
    }

    /// Show a typed modal dialog with exhaustive matching.
    #[inline]
    pub fn modal<T: DialogItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::modal_dialog_typed::<T>()
    }

    /// Show a typed alert with exhaustive matching.
    #[inline]
    pub fn alert<T: AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::alert_typed::<T>()
    }

    /// Show a typed note alert (information icon).
    #[inline]
    pub fn note<T: AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::note_alert_typed::<T>()
    }

    /// Show a typed caution alert (warning icon).
    #[inline]
    pub fn caution<T: AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::caution_alert_typed::<T>()
    }

    /// Show a typed stop alert (error icon).
    #[inline]
    pub fn stop<T: AlertItems>(&mut self) -> Option<T> {
        mac_toolbox_core::dialogs::stop_alert_typed::<T>()
    }
}

impl HasSubsystem for DialogManager {
    type Subsystem<'a> = Dialogs<'a>;

    fn subsystem(ctx: &mut AppContextBase) -> Dialogs<'_> {
        Dialogs::new(ctx)
    }
}
