# How Rust solves it

Rust cannot change the Macintosh. A handle still points to a block that moves, the Toolbox still takes Pascal strings, the event loop still has to run, and a preemptive task still must not touch QuickDraw. What Rust can do is put each of those rules into a type, so that the compiler checks it instead of the programmer.

mac-toolbox-rs is built in layers. At the bottom, [`mac-toolbox-sys`](bindings.md) is every Toolbox call as an `unsafe fn`, generated from the clang-retro SDK's API definitions: as powerful and as dangerous as C. Every layer above wraps those calls in types whose methods cannot be misused from safe code, and every example program starts with `#![forbid(unsafe_code)]`.

## The rules and the types

Each row is one rule of the Toolbox, the mistake C allows, and what mac-toolbox-rs does instead.

| The system's rule | The mistake in C | In mac-toolbox-rs |
|---|---|---|
| A relocatable block (handle) can move whenever memory is allocated | A pointer into the block is kept across a call that moves it, then used | Borrowing a handle's contents locks the block for as long as the borrow lives, and resizing or freeing it needs `&mut`. The borrow checker rejects both while a reference exists. [Handles](handles.md) |
| A handle is disposed of exactly once | Double dispose, or use after dispose | The handle is an owned value: `Drop` disposes of it, and a moved or dropped value cannot be used. [Handles](handles.md) |
| Toolbox strings are Pascal strings: a length byte, at most 255 bytes, MacRoman | A C string passed where a Pascal string is expected, an overflow past 255, a character MacRoman lacks | `p!("...")` builds the string at compile time and rejects a string that is too long or not MacRoman. String types carry their capacity. [Pascal strings](strings.md) |
| Only the main thread may call the Toolbox (Multiprocessing Services tasks are preemptive) | A task draws, allocates a handle or calls the File Manager, and corrupts the system at random | Windows, handles and other Toolbox types are not `Send`, so moving one to another thread does not compile. [The main thread](main-thread.md) |
| A callback is called with the Toolbox's calling convention, through a routine descriptor on PowerPC | A function of the wrong convention, or a bare function pointer on PowerPC, crashes when called | A callback is a Rust closure. The framework writes the `extern "pascal"` function and makes the descriptor. [Bindings](bindings.md) |
| An event's fields mean different things for each event type | Reading `message` as a key code in a mouse event | An event is a Rust `enum`; each variant has only its own fields. [The event loop](event-loop.md) |
| Menus, dialogs and alerts are resources found by number | An ID or item number that no longer matches the resource after an edit | Resources are defined in Rust and encoded at compile time. A dialog names its item list by a typed constant, and a menu's items are enum variants that a `match` must cover. [Resources](../building/resources.md) |

## The ideas, one per page

[Bindings: traps, imports and callbacks](bindings.md)
:   One source, two instruction sets: a call is an inline A-line trap on 68k and an import from InterfaceLib on PowerPC. A Toolbox callback becomes an ordinary closure that may borrow the program's state.

[Handles and the borrow checker](handles.md)
:   `Handle<T>`, `HVec<T>` and `HHashMap<K, V>` own relocatable blocks. Borrowing the contents locks the block, and the borrow checker forbids anything that could move or free it until the borrow ends.

[Pascal strings and MacRoman](strings.md)
:   `&pstr` is to Pascal strings what `&str` is to UTF-8. `p!("...")` builds one at compile time and rejects text that is too long or not MacRoman.

[The event loop](event-loop.md)
:   Written once, in the framework: the program implements `Application` and returns a `Command`. Events are an `enum`, menus are `enum`s, and a `match` must cover them.

[The Toolbox belongs to the main thread](main-thread.md)
:   Windows, handles and the app's context are not `Send`, so the compiler refuses to give them to a thread. Calls that take no such value check at run time.

## What "no unsafe in applications" means

The framework's rule is that an application never needs `unsafe`, `sys::` calls or a `static mut`. When an example needed one, the fix went into the framework as a safe API, not into the example:

| What C programs did by hand | The safe API |
|---|---|
| A `pascal` callback and its UPP | `ControlHit::track_scroll(point, line, page, |value| …)`, `ControlId::track_with(…)` |
| A string built at run time in a `Str255` | `Pstr255::try_from(&str)`, `write!(buffer, …)`, `push` |
| A resource read with `GetResource` and dereferenced | `Resource::get(…)?.with_data(|bytes| …)`, `string_from_list(id, index)` |
| `GetVInfo` with a parameter block | `files::volume_stats(0)` |
| A global buffer for the window's text | A field of the struct that draws it |
| A heap-allocated `Vec` without std | `Vec::new_in(MacAllocator)`, or `HVec` |

The library itself has `unsafe` code — it is where the Toolbox is called — and its job is to make each such block correct for every caller.

## What the types do not cover

- **Code that uses `unsafe`.** These checks apply to safe Rust. Every example program starts with `#![forbid(unsafe_code)]`. The framework itself uses `unsafe` to call the Toolbox, and a bug there is a bug in every program. The [Status](../reference/status.md) page lists the ones known.
- **Logic errors.** A program that never returns to its event loop still freezes the Mac. The framework writes the event loop once, and long work goes to [async tasks](../building/async.md) or [threads](../building/threads.md), but the compiler cannot tell how long a computation takes.
- **Calls the types cannot see.** Some Toolbox calls take no value that shows which thread made them. The framework checks those at run time ([The main thread](main-thread.md)).
