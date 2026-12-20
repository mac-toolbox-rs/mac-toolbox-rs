# The classic Macintosh

This part is the background: what the Macintosh was, what was cut from it to make it affordable, and how each cut shaped the programming interface that every classic Mac application was written against. Each page ends with the C that a programmer of the time wrote, and the mistakes that C made easy. The [next part](../safety/index.md) shows how mac-toolbox-rs handles the same things in Rust.

## The line of descent

<dl class="timeline" markdown>
<dt>1983 · Lisa</dt>
<dd>A 68000 with a memory management unit Apple built itself: protected memory, segment swapping, and a cooperative multitasking office suite. $9,995. [The Lisa](lisa.md)</dd>

<dt>1984 · Macintosh 128K</dt>
<dd>The Lisa's ideas in a quarter of its price: no MMU, 128 KB of RAM, 64 KB of ROM, one program at a time, desk accessories as the only concurrency. [What was left out](macintosh.md)</dd>

<dt>1985 · Switcher, HFS</dt>
<dd>Several applications in memory at once, switched by hand. The Hierarchical File System arrives with the first Apple hard disk for the Mac.</dd>

<dt>1986 · Macintosh Plus</dt>
<dd>128 KB ROM with HFS and SCSI, 1 MB of RAM. The baseline that most of the classic Mac's software assumed for a decade.</dd>

<dt>1987 · Macintosh II, MultiFinder</dt>
<dd>Color QuickDraw, a 68020 and slots; MultiFinder gives cooperative multitasking to every application through `WaitNextEvent`. [Multitasking](multitasking.md)</dd>

<dt>1991 · System 7</dt>
<dd>MultiFinder always on, virtual memory on Macs with an MMU, 32-bit addressing, Apple events.</dd>

<dt>1994 · Power Macintosh, System 7.5</dt>
<dd>A new CPU running the old 68k Toolbox in an emulator; the Code Fragment Manager and shared libraries. The Thread Manager is built into the System. [From 68k to PowerPC](powerpc.md), [Threads](threads.md)</dd>

<dt>1999 · Mac OS 8.6 and 9</dt>
<dd>A new nanokernel and Multiprocessing Services 2.0: preemptive tasks on every PowerPC Mac — but the Toolbox still belongs to one cooperative thread.</dd>
</dl>

## What each page covers

| Page | The constraint | What it produced |
|---|---|---|
| [Before the Mac: the Lisa](lisa.md) | None of note: the Lisa had everything | An MMU, protection, swapping, the office suite |
| [The Macintosh: what was left out](macintosh.md) | Price | No MMU, one address space, one program |
| [The ROM, A-traps and the Toolbox](toolbox-rom.md) | 128 KB of RAM | The Toolbox in ROM, reached through the line-A trap; Pascal calling conventions |
| [Memory: zones, handles and the stack](memory.md) | No MMU, no virtual memory | Relocatable blocks, master pointers, compaction, purging |
| [Files: two forks, MFS and HFS](files.md) | Floppies; one directory | Data and resource forks, type and creator, flat then hierarchical volumes |
| [Resources: applications made of data](resources.md) | Little RAM, localization | Code, menus, windows and dialogs stored as typed resources |
| [Multitasking](multitasking.md) | One program, then many, no preemption | Desk accessories, Switcher, MultiFinder, the event loop that must not block |
| [Threads](threads.md) | A Toolbox that is not reentrant | Cooperative threads, then preemptive tasks that may not touch the Toolbox |
| [From 68k to PowerPC](powerpc.md) | A new CPU, an old OS | An emulator, mixed mode, code fragments, routine descriptors |
| [The pitfalls, side by side](pitfalls.md) | All of the above | The bugs C programs had, next to the same code in Rust |

!!! window "A note on sources"
    The authoritative descriptions are Apple's *Inside Macintosh* volumes I to VI and the later *Inside Macintosh* series (*Memory*, *Files*, *Processes*, *PowerPC System Software*, *More Macintosh Toolbox*), and Apple's Technical Notes. Where this site gives a figure measured by mac-toolbox-rs itself (a heap size, an instruction count), it was measured in the Snow and QEMU emulators, not on real machines.
