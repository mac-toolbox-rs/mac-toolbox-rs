# Threads: Thread Manager and Multiprocessing Services

The Toolbox was written for one program with one flow of control. Its managers keep their state in low-memory globals, and none of them expects to be interrupted halfway through a call and called again. Threads came to the Mac late, and in two very different forms.

## The Thread Manager (1993, built into System 7.5)

The **Thread Manager** shipped as an extension for System 7.1 and became part of the System in System 7.5 (1994). It gives an application several threads in its own partition, each with its own stack:

- **Cooperative threads** run only when the running thread gives way: `YieldToAnyThread`, or a Thread Manager call that waits. Since they never interrupt each other, they may call the Toolbox — but a thread that computes without yielding stops every other thread *and*, because the main thread is the one that calls `WaitNextEvent`, every other application.
- **Preemptive threads** exist only for 68k code. They are interrupted on a timer, so they may not call the Toolbox or allocate memory: in practice they could do arithmetic and little else. PowerPC native code has no preemptive Thread Manager threads.

```c
pascal void *CountThread(void *param)
{
    long i;
    for (i = 0; i < gLength; i++) {
        if ((*gText)[i] == ' ') gWords++;
        if ((i & 4095) == 0)
            YieldToAnyThread();     /* forget this, and the Mac freezes */
    }
    return nil;
}

ThreadID id;
NewThread(kCooperativeThread, CountThread, nil, 0, kCreateIfNeeded, nil, &id);

/* in the event loop: give the threads their turns */
YieldToAnyThread();
```

## Multiprocessing Services (1996, and Mac OS 8.6 in 1999)

Apple's **Multiprocessing Services** (the MP API) first appeared for the multiprocessor Power Macs of 1995–96: a program could create **tasks** that ran preemptively on the other processors. With **Mac OS 8.6** (1999) Apple rebuilt the bottom of the system on a new nanokernel and shipped Multiprocessing Services 2.0 with it, so that preemptive tasks run on *every* PowerPC Mac, one processor or several, and are scheduled by the nanokernel with real preemption.

The catch is the same as before, only stricter: the whole Mac OS — the Toolbox, the File Manager, the Memory Manager — still runs as **one cooperative task**. An MP task may call the MP API itself (queues, semaphores, critical regions, `MPAllocateAligned`) and a short list of calls Apple marked as safe. Anything else — drawing, a window, a handle, most file calls — must be sent to the main thread to do, usually through an MP queue the event loop polls. (Mac OS 9 let tasks make some File Manager calls themselves.)

```c
OSStatus CountTask(void *param)     /* runs preemptively, any processor */
{
    long i, words = 0;
    for (i = 0; i < gLength; i++)
        if (gTextPtr[i] == ' ') words++;   /* gTextPtr: a locked block, never a handle */
    MPNotifyQueue(gResultQueue, (void *) words, nil, nil);
    return noErr;
}

MPCreateQueue(&gResultQueue);
MPCreateTask(CountTask, nil, 0, gResultQueue, nil, nil, 0, &task);

/* in the event loop, on null events */
void *words;
if (MPWaitOnQueue(gResultQueue, &words, nil, nil, kDurationImmediate) == noErr)
    ShowResult((long) words);
```

## What went wrong

The rules were simple to state and impossible for a C compiler to check:

- **A task called the Toolbox.** `DrawString` from an MP task, or `NewHandle`, works in testing and corrupts the heap under load.
- **A task held a pointer into a handle.** The main thread compacts the heap, the block moves, the task writes into the old place. Locking it first means remembering to unlock it after the task is done — from the main thread.
- **Shared globals without synchronization.** `gWords++` from two threads loses counts; under the Thread Manager's cooperative threads it works, under MP it does not, so a program "tested on a Quadra" breaks on a G4.
- **A cooperative thread that never yields** freezes the machine.

mac-toolbox-rs makes the first three compile errors and keeps one rule on every system — **only the main thread calls the Toolbox** — so that a program tested with cooperative threads on a 68k behaves the same under preemption on Mac OS 9. See [The Toolbox belongs to the main thread](../safety/main-thread.md) and [Threads](../building/threads.md).
