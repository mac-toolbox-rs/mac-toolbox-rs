# Files: two forks, MFS and HFS

## Every file has two forks

A Macintosh file is not one stream of bytes but two, under one name:

- The **data fork** is an ordinary stream of bytes: a document's text, a picture, a database. The File Manager reads and writes it.
- The **resource fork** is a small structured database of typed, numbered items — **resources** — managed by the Resource Manager. An application's code, menus, windows, dialogs, icons and strings are resources ([Resources](resources.md)); so are a document's preferences or a font's glyphs.

Either fork may be empty. A 68k application usually has an empty data fork: all of it is in the resource fork. A PowerPC application keeps its code in the data fork and points to it from a `cfrg` resource ([From 68k to PowerPC](powerpc.md)).

Besides the two forks, each file has **Finder information**: a four-character **file type** (`APPL` for an application, `TEXT` for plain text) and **creator** (the application that made it, such as `ttxt` for TeachText), Finder flags, and the icon's position in its window. The Finder opens a document by finding the application whose creator code matches — there are no file name extensions.

### The two forks leave the Mac badly

Other systems have one fork per file. Copied to a UNIX or DOS disk, sent by mail or put in a zip archive, a Mac file loses its resource fork and Finder information — and an application without its resource fork is nothing. The Mac world invented wrappers for the trip: **MacBinary** (one file holding both forks and the Finder info, with a header), **BinHex** (the same as 7-bit text), and **AppleSingle/AppleDouble** (both forks in one file, or the resource fork in a second file beside the first). mac-toolbox-rs's linker writes both a Mac file with a real resource fork and a MacBinary `.bin` copy for this reason.

## MFS: one list of files

The original Macintosh File System (1984) was designed for 400 KB floppies. A volume holds one flat list of files. The folders in the Finder's windows were the Finder's own fiction, kept in its Desktop file; the File Manager knew nothing about them, and two files in different folders could not have the same name. Files are named by name and **volume reference number**.

## HFS: a hierarchy, in 1985

The Hierarchical File System arrived in 1985 with Apple's first hard disk for the Mac, and in ROM with the Macintosh Plus. It has real directories, kept with every file's record in a B-tree (the *catalog*), and extents in a second B-tree. Path names use `:` as the separator (`Hard Disk:Projects:Notes`). Old programs written for MFS keep working through *working directories*, which make a folder look like a volume.

HFS has limits of its time, which every application met sooner or later:

| Limit | Consequence |
|---|---|
| 31 characters per name | File names are short; MacRoman only |
| 65,535 allocation blocks per volume | On a 1 GB disk each block is 16 KB, so every small file takes 16 KB |
| Resource forks addressed with 24-bit offsets | A resource fork holds at most 16 MB |
| A single catalog file for the whole volume | Many small writes and a crash can damage the whole volume's directory |

HFS Plus (Mac OS 8.1, 1998) lifted the block and name limits. Classic applications still call the HFS interfaces.

## The File Manager's calls

There are two layers of calls:

- **High-level calls** such as `FSOpen`, `FSRead`, `FSWrite` and `FSClose` (glue code, not traps), which take a name, a volume or directory reference and a buffer, and wait until they are done.
- **Parameter block calls** such as `PBRead` and `PBHOpen`, in which the program fills in a parameter block and passes its address in A0. Each comes in a **synchronous** form and an **asynchronous** form. The asynchronous form returns at once and calls a **completion routine** at interrupt time when the I/O has finished.

The asynchronous calls exist from the very first ROM. They were the only way for a single-tasking Mac to keep a window live while a floppy was read — and they are what mac-toolbox-rs builds `async`/`await` on ([Async and await](../building/async.md)).

## In C

```c
/* High level: a Pascal-string name, a volume reference number, an error code
   that must be checked by hand. */
short   refNum;
long    count = sizeof(buffer);
OSErr   err;

err = FSOpen("\pNotes", vRefNum, &refNum);
if (err == noErr) {
    err = FSRead(refNum, &count, buffer);
    FSClose(refNum);                /* forgotten on the error path? */
}
```

```c
/* Asynchronous: the parameter block must stay alive, and in place, until the
   completion routine has run; the routine runs at interrupt time, cannot
   allocate memory, and on 68k receives the parameter block in A0. */
static ParamBlockRec pb;            /* static: a local would vanish on return */

pascal void ReadDone(void);         /* plus assembly glue to fetch A0 */

pb.ioParam.ioCompletion = NewIOCompletionProc(ReadDone);
pb.ioParam.ioRefNum     = refNum;
pb.ioParam.ioBuffer     = buffer;   /* must not move: not inside an unlocked handle */
pb.ioParam.ioReqCount   = sizeof(buffer);
pb.ioParam.ioPosMode    = fsFromStart;
pb.ioParam.ioPosOffset  = 0;
PBReadAsync(&pb);
/* ... the event loop goes on; ReadDone sets a flag; the loop sees it ... */
```

What could go wrong: the parameter block or the buffer freed, moved or reused while the call was in flight; a file left open on an error path; the completion routine touching memory or globals it cannot touch at interrupt time; the flag it sets read by a compiler that cached it in a register. In Rust each of those is owned by a future that the program cannot drop too early without the library noticing — see [Async and await](../building/async.md) — and `File` closes itself when it goes out of scope.
