# The event loop

Every classic Mac application has the same `for (;;)` loop at its heart, and every one of them has to get the same dozen details right: start the managers in order, call `SystemTask` where there is no `WaitNextEvent`, bracket every update with `BeginUpdate` and `EndUpdate` (forget, and the update event comes back forever), track menus, drag windows, pass desk accessories their events, handle suspend and resume, and never stop for long. mac-toolbox-rs writes that loop once.

## The `Application` trait

A program built on [the application framework](../building/app.md) describes its state as a struct and its behavior as four methods:

```rust
pub trait Application<M: ManagerSet = StandardManagers>: Sized {
    fn new() -> Self;                                            // no Toolbox yet
    fn init(&mut self, ctx: &mut AppContext<M>);                 // windows, menus
    fn update(&mut self, event: Event, ctx: &mut AppContext<M>) -> Command;
    fn idle(&mut self, ctx: &mut AppContext<M>) {}               // null events
    fn exit(&mut self, ctx: &mut AppContext<M>) {}               // before the managers close
}
```

`update` returns a `Command` — `Command::None` to go on, `Command::Quit` to leave — rather than setting a global flag that the loop tests.

## What the framework's loop does

```rust
loop {
    wait_next_event(EVERY_EVENT, &mut raw, sleep);  // WaitNextEvent, or GetNextEvent + SystemTask
    let event = parse_event(&raw);                  // menus tracked here: MenuSelect → Event::MenuSelect

    let cmd = match event {
        Event::Null => { app.idle(&mut ctx); Command::None }
        Event::Update(id) => {
            id.begin_update();                      // always paired: no update storm
            let cmd = app.update(event, &mut ctx);
            id.end_update();
            cmd
        }
        event => app.update(event, &mut ctx),
    };
    if let Command::Quit = cmd { break }
}
app.exit(&mut ctx);
M::shutdown_all();                                  // only the managers the program used
exit_to_shell()                                     // runs the at_exit hooks first
```

`wait_next_event` decides at run time: on a system with `WaitNextEvent` (MultiFinder and System 7) it sleeps up to the given number of ticks; on a Macintosh 128K with System 1, which has no such trap, it calls `SystemTask` and `GetNextEvent`. The same 68k binary is a good citizen on both.

With the features `std` and `async` the same loop also gives threads their turn (`yield_to_threads`), sleeps less while threads or tasks are running, and polls the `async` tasks that are ready before it waits ([Async and await](../building/async.md)).

## Events are an enum

```rust
pub enum Event {
    Null,
    MouseDown(MouseEvent),
    MouseUp(MouseEvent),
    KeyDown(KeyEvent),
    KeyUp(KeyEvent),
    AutoKey(KeyEvent),
    Update(WindowId),
    Disk(DiskEvent),
    Activate(ActivateEvent),
    Suspend,
    Resume(ResumeEvent),
    MouseMoved(MouseMovedEvent),
    HighLevel(HighLevelEvent),
    Unknown { what: u16, message: u32 },
    MenuSelect(RawMenuSelection),
}
```

In C an `EventRecord`'s `message` field means something different for each `what`: a character code and key code packed into one `long` for a key, a `WindowPtr` for an update, a drive number for a disk event. Reading the wrong one is a cast away. Here each kind carries its own typed record — `KeyEvent::char_code()`, `MouseEvent::location()`, `modifiers().command()` — and there is nothing to misread.

## Menus are enums too

A menu defined with `#[menu_rsrc]` is an enum whose variants are its items, and `#[menu_bar_rsrc]` combines them. The raw selection becomes a typed one, and a `match` must cover every item:

```rust
#[menu_rsrc(id = 129, title = "File")]
pub enum FileMenu {
    #[item("New", cmd = 'N')]  New,
    #[item("Open…", cmd = 'O')] Open,
    #[separator]
    #[item("Quit", cmd = 'Q')] Quit,
}

#[menu_bar_rsrc]
pub enum MenuSelection {
    Apple(AppleMenu),
    File(FileMenu),
}

fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
    match event {
        Event::MenuSelect(raw) => match raw.as_menu::<MenuSelection>() {
            Some(MenuSelection::File(FileMenu::Quit)) => Command::Quit,
            Some(MenuSelection::File(FileMenu::New)) => { self.new_document(ctx); Command::None }
            Some(MenuSelection::File(FileMenu::Open)) => { self.open(ctx); Command::None }
            Some(MenuSelection::Apple(AppleMenu::About)) => { self.about(ctx); Command::None }
            None => Command::None,
        },
        _ => Command::None,
    }
}
```

The separator takes an item number in the `MENU` resource; the macro numbers the items, so the variants always match the resource. Add an item to the enum and every `match` that does not handle it is a compile error, where C's `switch` on `item` silently ignored it.

## Window parts

A click is located with `MouseEvent::find_window()`, which returns a `WindowPart` (`MenuBar`, `Drag`, `Content`, `GoAway`, `Grow`, `ZoomIn`, `ZoomOut`, `Desktop`, `SystemWindow` for a desk accessory). `part.default_behavior(&event, &ctx.drag_bounds())` does what every Mac application does with it — brings a window to the front, drags it, tracks the close box and the zoom box — and reports a click in the close box back to the program:

```rust
Event::MouseDown(event) => {
    let part = event.find_window();
    if let DefaultBehaviorResult::CloseRequested(id) =
        part.default_behavior(&event, &ctx.drag_bounds())
    {
        return self.close(id, ctx);
    }
    if let WindowPart::Content(_) = part {
        self.click(event, ctx);
    }
    Command::None
}
```

## The loop must not stop

The framework's loop is only as live as the methods it calls. A long computation in `update` still freezes the Mac, as it always did. The answers are the next part's subject: [`async` tasks](../building/async.md), which run between events in the same loop, and [threads](../building/threads.md), whose results come back to `idle`.
