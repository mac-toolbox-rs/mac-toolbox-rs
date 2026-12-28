//! Event loop with zero-cost dispatch.
//!
//! This module provides the main event loop that dispatches events to
//! the [`Application`] trait implementation.

use super::{Application, Command, Event, RawMenuSelection};
use crate::manager::{AppContext, AppContextBase, ManagerSet};
use mac_toolbox_core::events::{event_mask, wait_next_event, EventRecord, WindowPart};
use mac_toolbox_core::processes::__exit_to_shell as exit_to_shell;
use mac_toolbox_core::sys;

/// Run the application event loop.
///
/// This is the main entry point for applications using the new manager-based
/// framework. It:
///
/// 1. Calls [`Application::new`] to create the application instance
/// 2. Runs the event loop, dispatching events to [`Application::update`]
/// 3. Handles menu bar clicks and Command-key equivalents automatically (if MenuManager is installed)
/// 4. Calls [`Application::exit`] for application cleanup on quit
/// 5. Shuts down OpenTransport cleanly (if networking is installed; without std)
/// 6. Calls `exit_to_shell()` when the application quits
///
/// # Arguments
///
/// * `app` - The application instance
/// * `ctx` - The application context
/// * `has_menus` - Whether the MenuManager is installed (compile-time constant)
pub fn run_app<M: ManagerSet, A: Application<M>>(mut app: A, mut ctx: AppContext<M>, has_menus: bool) -> ! {
    let mut raw_event = EventRecord::new();
    #[cfg(feature = "async")]
    let tasks = crate::tasks::Pump::new(&ctx);

    loop {
        // std's threads are cooperative: they run only while this one waits,
        // and WaitNextEvent does not let them.
        #[cfg(feature = "std")]
        mac_toolbox_core::events::yield_to_threads();
        // One tick, so `idle` runs about 60 times a second; none after a
        // worker's `main_thread::wake`, so `idle` reads what it sent at once.
        #[cfg(feature = "std")]
        let sleep = mac_toolbox_core::main_thread::loop_sleep_ticks(app.idle_ticks());
        #[cfg(not(feature = "std"))]
        let sleep = app.idle_ticks();
        // With tasks: a pass (completions wake their tasks, woken tasks are
        // polled, and what they have for the application runs), then no sleep
        // if it did anything, else none past the next timer.
        #[cfg(feature = "async")]
        let sleep = match tasks.pass(&mut app, &mut ctx, sleep) {
            crate::tasks::Pass::Sleep(ticks) => ticks,
            crate::tasks::Pass::Quit => break,
        };
        wait_next_event(event_mask::EVERY_EVENT, &mut raw_event, sleep);
        #[cfg(feature = "std")]
        mac_toolbox_core::main_thread::take_wake();

        // Apple events go to their handlers (`apple_events::install`) first.
        mac_toolbox_core::apple_events::process(&mut raw_event);

        // Convert raw event to our extended Event enum
        let event = parse_event(&raw_event, has_menus, &mut ctx.base);

        let cmd = match event {
            Event::Null => {
                app.idle(&mut ctx);
                Command::None
            }
            Event::Update(id) => {
                // Automatically handle begin_update/end_update
                id.begin_update();
                // The console window (std) draws itself.
                #[cfg(all(feature = "std", not(target_os = "aux")))]
                if mac_toolbox_core::console::update(id) {
                    id.end_update();
                    continue;
                }
                let cmd = app.update(event, &mut ctx);
                id.end_update();
                cmd
            }
            event => app.update(event, &mut ctx),
        };

        if let Command::Quit = cmd {
            break;
        }
    }

    // Give the application a chance to clean up (close connections, save state, etc.)
    app.exit(&mut ctx);

    // The tasks: dropped, their timers taken out, their calls in flight waited for.
    #[cfg(feature = "async")]
    tasks.shutdown();

    // Shut down the managers that need it (Open Transport, if the application uses it)
    M::shutdown_all();

    exit_to_shell()
}

/// Parse raw event, handling menu bar clicks specially.
fn parse_event(raw: &EventRecord, has_menus: bool, ctx: &mut AppContextBase) -> Event {
    let core_event = raw.parse();

    // Intercept menu bar clicks when MenuManager is installed
    if has_menus {
        if let mac_toolbox_core::events::Event::MouseDown(e) = &core_event {
            if let WindowPart::MenuBar = e.find_window() {
                let result = unsafe { sys::MenuSelect(e.location().to_sys()) };
                unsafe { sys::HiliteMenu(0) };
                if result != 0 {
                    return Event::MenuSelect(RawMenuSelection {
                        menu_id: (result >> 16) as i16,
                        item: (result & 0xFFFF) as i16,
                    });
                }
                return Event::Null; // Menu cancelled
            }
        }
        // Command-key equivalents (the `cmd = 'Q'` of a menu item): the item's selection, as a
        // click on it would give; a key no item has stays a key-down event for the application.
        if let mac_toolbox_core::events::Event::KeyDown(k) = &core_event {
            if k.modifiers().command() {
                let result = unsafe { sys::MenuKey(k.char_code() as i16) };
                if (result >> 16) != 0 {
                    unsafe { sys::HiliteMenu(0) };
                    return Event::MenuSelect(RawMenuSelection {
                        menu_id: (result >> 16) as i16,
                        item: (result & 0xFFFF) as i16,
                    });
                }
            }
        }
    }

    // Handle suspend/resume to track background state
    match &core_event {
        mac_toolbox_core::events::Event::Suspend => {
            ctx.in_background = true;
        }
        mac_toolbox_core::events::Event::Resume(_) => {
            ctx.in_background = false;
        }
        _ => {}
    }

    // Convert core::Event to our extended Event
    Event::from_core(core_event)
}
