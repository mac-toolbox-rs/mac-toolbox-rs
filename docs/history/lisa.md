# Before the Mac: the Lisa

Most of the Macintosh's design comes from the Lisa, with the expensive parts removed. The Lisa, introduced in January 1983 at $9,995, was Apple's first computer with a bitmapped graphical interface, a mouse, overlapping windows and pull-down menus — and, underneath, a design much closer to a minicomputer's than the Mac would have.

## The hardware

| | Lisa (1983) | Macintosh 128K (1984) |
|---|---|---|
| CPU | Motorola 68000, 5 MHz | Motorola 68000, 7.83 MHz |
| Memory | 1 MB | 128 KB |
| Memory management | An MMU Apple built from discrete logic | None |
| Screen | 720 × 364, 1 bit | 512 × 342, 1 bit |
| Storage | Floppy drives and a 5 MB ProFile hard disk | One 400 KB 3½-inch floppy |
| ROM | A small boot ROM; the system loads from disk | 64 KB holding most of the system |
| Price | $9,995 | $2,495 |

The Motorola 68000 has a 24-bit address bus and no memory management of its own. Apple gave the Lisa an MMU built from ordinary logic chips: it translated each process's addresses through a set of segment registers, so every program had its own segments, could not write into another program's memory, and could not overwrite the operating system. Segments could be moved in physical memory without the program noticing, and swapped out to the hard disk.

## The software

The Lisa Office System — later sold as *Lisa 7/7*, after its seven applications: LisaWrite, LisaCalc, LisaDraw, LisaGraph, LisaProject, LisaList and LisaTerminal — ran on the Lisa Operating System, which had:

- **Processes with protected memory.** A crash in LisaDraw did not take down LisaWrite.
- **Virtual memory by segment swapping.** Programs were written in Lisa Pascal and divided into code segments. Segments not in use could be dropped from memory and read back from the ProFile when called again, so the applications together could be larger than the 1 MB of RAM. (The 68000 cannot reliably resume an instruction after a bus error, so this is swapping of whole segments, not the demand paging of later systems.)
- **Cooperative multitasking.** Several documents and applications were open at once. The processes gave up the processor to each other at well-defined points — chiefly while waiting for the user — rather than being interrupted by a timer.
- **A document-centered desktop.** The user opened documents, not programs; "stationery pads" made new documents.

The graphics system that drew all of this, Bill Atkinson's LisaGraf, became the Mac's **QuickDraw**. Lisa Pascal's code segments became the Mac's **Segment Loader** and its `CODE` resources. Much of the Mac's look and the names of its managers come from the Lisa.

## What went wrong

The Lisa was slow — a 5 MHz 68000 driving a large bitmap with a full operating system underneath — and at nearly ten thousand dollars it was priced for corporations that mostly bought IBM PCs. It sold far below Apple's plans. The last ones were sold as the Macintosh XL, running Mac software under an emulation layer called MacWorks.

## Why it matters for the Mac programmer

Everything the Lisa had that the Macintosh did not is a source of a Mac programming rule:

| The Lisa had | The Mac had instead | The rule a Mac programmer learned |
|---|---|---|
| An MMU and separate address spaces | One address space shared by the system and the program | A stray pointer crashes the whole machine |
| Segment swapping to a hard disk | A 400 KB floppy and no virtual memory | Memory is fixed; the program shares it with its own code and data |
| Movable segments behind an MMU | Relocatable blocks moved by software | Hold *handles*, not pointers, and expect blocks to move |
| A multitasking OS | One application, plus desk accessories | Never stop calling the event loop |
| An OS loaded from disk | The Toolbox in ROM | Call the system through traps, in Pascal's calling convention |

The next page, [The Macintosh: what was left out](macintosh.md), goes through these choices one by one.
