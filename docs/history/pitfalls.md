# The pitfalls, side by side

The previous pages each ended with the C that went with them. Here are the worst of those mistakes in one place, each written three ways: in C, in Rust on the raw bindings (`mac-toolbox-sys`, all `unsafe`, as dangerous as the C), and in Rust on mac-toolbox-rs (no `unsafe`).

| The mistake | In C | In mac-toolbox-rs |
|---|---|---|
| A pointer into a handle kept across a call that moves memory | Works until the heap is full | The contents are borrowed from a guard that keeps the block locked; the borrow checker ends the borrow first |
| Unlocking a handle someone else locked | Silent | `lend()` saves and restores the handle's state |
| Using a handle after `DisposeHandle` | Reads someone else's block | The handle is moved into the drop; using it after is a compile error |
| A C string where a Pascal string is wanted | The first character becomes the length | `&str` is not `&pstr`; `p!` makes one at compile time |
| A Pascal string longer than 255 | Overwrites the next variable | `p!` refuses it; a `Pstr255` stops at 255 |
| A character MacRoman cannot hold | The wrong glyph | A compile error in `p!` and in resources |
| A callback without `pascal`, or without a UPP | Stack corruption, or 68k code run as PowerPC | A closure; the library owns the one `extern "pascal"` function |
| Menu and dialog item numbers out of step with the resource | The wrong command | Items are enum variants generated from the same definition as the resource |
| A long operation in the event loop | The whole Mac freezes | `async` tasks between events, or a worker thread |
| The Toolbox called from a thread | Heap corruption under preemption | A compile error (a window or handle cannot be sent) or a panic with the call's location |

## A pointer into a handle

=== "C"

    ```c
    typedef struct { short count; Handle text; } Doc, **DocHandle;

    DocHandle doc = (DocHandle) NewHandle(sizeof(Doc));
    Doc *d = *doc;
    d->count = 0;
    d->text = NewHandle(1024);   /* may move *doc */
    d->count++;                  /* writes to where it used to be */
    ```

=== "Rust, raw bindings"

    ```rust
    use mac_toolbox_sys as sys;

    unsafe {
        let doc = sys::NewHandle(core::mem::size_of::<Doc>() as i32);
        let d = *doc as *mut Doc;
        (*d).count = 0;
        (*d).text = sys::NewHandle(1024);   // the same bug: unsafe means "trust me"
        (*d).count += 1;
    }
    ```

=== "Rust, mac-toolbox-rs"

    ```rust
    use mac_toolbox::handle::Handle;
    use mac_toolbox::collections::HVec;

    struct Doc { count: i16, text: HVec<u8> }

    let mut doc = Handle::new(Doc { count: 0, text: HVec::new() });
    {
        let mut d = doc.lend_mut();          // moved high and locked
        d.count = 0;
        d.text = HVec::with_capacity(1024);  // may compact the heap: doc cannot move
        d.count += 1;
    }                                        // its previous state restored
    ```

    The guard borrows `doc` mutably, so while it lives nothing else can resize, unlock or free it:

    ```text
    error[E0505]: cannot move out of `doc` because it is borrowed
    ```

## A Pascal string

=== "C"

    ```c
    Str255 title;
    strcpy((char *) title + 1, name);    /* name longer than 254? */
    title[0] = strlen(name);             /* 300 % 256 = 44 */
    SetWTitle(window, title);

    SetWTitle(window, (ConstStr255Param) "Untitled");   /* 'U' = 85 characters */
    ```

=== "Rust, raw bindings"

    ```rust
    let mut title = [0u8; 256];
    title[0] = name.len() as u8;         // silently truncates the length
    title[1..=name.len()].copy_from_slice(name.as_bytes());   // panics past 255
    unsafe { sys::SetWTitle(window, title.as_ptr()) };        // and UTF-8 is not MacRoman
    ```

=== "Rust, mac-toolbox-rs"

    ```rust
    window.set_title(p!("Untitled"));          // made at compile time, MacRoman

    let title = Pstr255::try_from(name)?;      // Err if too long or not MacRoman
    window.set_title(&title);
    ```

    ```text
    error: Character '→' (U+2192) at position 4 cannot be represented in MacRoman
     --> src/main.rs:12:24
      |
    12 |     window.set_title(p!("Next → Done"));
    ```

## A callback

=== "C"

    ```c
    static short gSteps;

    pascal void ScrollAction(ControlHandle c, short part)  /* must be pascal */
    {
        gSteps++;                            /* state in a global */
    }

    static ControlActionUPP gUPP;            /* made once, never freed */
    if (!gUPP) gUPP = NewControlActionUPP(ScrollAction);
    TrackControl(control, where, gUPP);
    ```

=== "Rust, mac-toolbox-rs"

    ```rust
    let steps = &mut self.scroll_steps;      // a borrow of the program's own state
    hit.track_scroll(at, 1, 10, |_value| *steps += 1);
    ```

    `track_scroll` moves the value by 1 for the arrows and 10 for the page areas while the button is held, and calls the closure each time. The `extern "pascal"` function and its routine descriptor are in the library, made once.

## A long operation

=== "C"

    ```c
    /* Either this, which freezes every application on the Mac: */
    CopyFile(src, dst);

    /* or a state machine driven from null events, with its state in globals,
       as in "Multitasking". */
    ```

=== "Rust, mac-toolbox-rs"

    ```rust
    async fn copy(src: &str, dst: &str) -> io::Result<u32> {
        let mut from = File::open_read(src).await?;
        let mut to = File::create(dst).await?;
        let mut buf = vec![0u8; 8192];
        let mut at = 0;
        loop {
            let n = from.read_at(at, &mut buf).await?;   // the event loop runs meanwhile
            if n == 0 { return Ok(at) }
            to.write_all_at(at, &buf[..n]).await?;
            at += n as u32;
        }
    }

    self.job = ui.spawn(copy("Disk:Big", "Disk:Big copy"));   // dropping the task cancels it
    ```

    The compiler writes the state machine. Its state is in the future, not in globals, and the File Manager's asynchronous calls run underneath — on a Macintosh 128K as on Mac OS 9.

## The Toolbox from another thread

=== "C"

    ```c
    OSStatus Task(void *window)
    {
        SetWTitle((WindowPtr) window, "\pDone");   /* from a preemptive task */
        return noErr;
    }
    MPCreateTask(Task, window, 0, nil, nil, nil, 0, &task);
    ```

=== "Rust, mac-toolbox-rs"

    ```rust
    let window = windows.create(&bounds, p!("Working"), true).unwrap();
    std::thread::spawn(move || {
        window.set_title(p!("Done"));
    });
    ```

    ```text
    error[E0277]: `*mut GrafPort` cannot be sent between threads safely
    ```

    The worker sends its result through a `std::sync::mpsc` channel instead, and the main thread sets the title.

The [next part](../safety/index.md) explains how each of these works.
