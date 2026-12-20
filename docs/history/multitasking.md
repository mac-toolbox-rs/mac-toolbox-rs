# Multitasking: from desk accessories to System 7

The Mac never got preemptive multitasking for its applications. What it got, in steps, was **cooperative** multitasking: each program runs until it chooses to give the processor back, and it gives it back by asking the Event Manager for the next event.

## 1984: one application and its desk accessories

As [the previous pages](macintosh.md#one-program-at-a-time) describe, the first Macs run one application. Desk accessories run inside it, when the application calls `SystemTask` and passes them their events.

## 1985: Switcher

Andy Hertzfeld's **Switcher** divided memory into several fixed slots and loaded an application into each. Only one ran at a time; clicking an arrow in the menu bar saved one application's low-memory state and swapped in another's. It showed that Mac applications could share a machine if each had its own contiguous partition and its own A5 world — the model MultiFinder adopted.

## 1987: MultiFinder

**MultiFinder** (System Software 5.0) kept several applications open, each in its own partition, all visible at once. It switched between them only at three calls: `WaitNextEvent`, `GetNextEvent` and `EventAvail`. A new call, **`WaitNextEvent`**, told the system how long the application could sleep — how many ticks (sixtieths of a second) it could do without control — and in which region of the screen mouse movement mattered to it.

```c
Boolean WaitNextEvent(EventMask mask, EventRecord *event,
                      UInt32 sleep, RgnHandle mouseRgn);
```

Applications that wanted to keep working while another was in front set a flag in their `SIZE` resource ("can background") and received **null events** while in the background. They learned of being switched in and out through **suspend and resume events** (`osEvt`), and could borrow memory outside their partition as **temporary memory**.

## 1991: System 7

System 7 made MultiFinder permanent, renamed its machinery the **Process Manager**, and added **Apple events** so that programs could ask each other to do things (the Finder asks every application to quit at shutdown with one). The model did not change: an application gets the processor back only when it calls `WaitNextEvent`, and so does every other application.

## The rule: the event loop must not stop

Under cooperative multitasking a long operation in one program stops *everything*: its own windows cannot redraw or respond, other applications' windows freeze too, the menu bar does not open, the mouse still moves but nothing answers. Printing, copying a big file, a long computation, a network connection that waits for a host that does not answer — each one freezes the Mac until it ends.

There was no system-wide way out. Programs had to choose among:

- **Chunking.** Cut the work into pieces and do one piece per null event, keeping the state between pieces in globals: a hand-written state machine.
- **Calling the event loop from inside the work.** A long loop calls `WaitNextEvent` every so often, handles update events and Command-period, and goes on — which re-enters the application's event handling from the middle of an operation, with all the bugs that brings.
- **Asynchronous I/O.** File Manager, Device Manager and network calls in their `Async` forms, with completion routines that run at interrupt time and set flags the event loop looks at ([Files](files.md#the-file-managers-calls)).
- **Interrupt-time tasks.** VBL tasks and the Time Manager run code on a timer, but at interrupt level: no memory allocation, no Toolbox calls, A5 not guaranteed.
- **Threads**, from 1993 on ([Threads](threads.md)).

Every modal dialog is its own event loop too (`ModalDialog`), and so are `TrackControl`, `MenuSelect` and `DragWindow` while the mouse is held down — during which the application's main loop does not run.

## In C

The work that freezes the Mac:

```c
void CountWords(Handle text)
{
    long n = GetHandleSize(text), i, words = 0;
    for (i = 0; i < n; i++) {       /* 2 MB of text: seconds with nothing else running */
        if ((*text)[i] == ' ')
            words++;
    }
    ShowResult(words);
}
```

The same work cut into pieces, driven from the event loop:

```c
static Handle gText;                /* the state of the job, kept between events */
static long   gPos, gWords;
static Boolean gCounting;

void StartCount(Handle text) { gText = text; gPos = gWords = 0; gCounting = true; }

void ContinueCount(void)            /* called on every null event */
{
    long n = GetHandleSize(gText), end = gPos + 4096;
    if (end > n) end = n;
    for (; gPos < end; gPos++)
        if ((*gText)[gPos] == ' ')  /* gText may have moved since the last piece */
            gWords++;
    if (gPos == n) { gCounting = false; ShowResult(gWords); }
}

for (;;) {
    WaitNextEvent(everyEvent, &event, gCounting ? 0 : 30, nil);
    if (event.what == nullEvent && gCounting)
        ContinueCount();
    else
        HandleEvent(&event);
}
```

Every long operation in an application became a state machine like this, written by hand, with its state in globals, its cancel button handled in the main loop, and its own chances to leave a handle locked or a file open.

In Rust that state machine is what the compiler writes for an `async fn`. mac-toolbox-rs runs `async` tasks between events, over the Mac's own asynchronous calls, from a Macintosh 128K to Mac OS 9: see [Async and await](../building/async.md).
