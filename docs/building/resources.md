# Resources at compile time

A classic Mac application keeps its menus, windows, dialogs and strings as [resources](../history/resources.md), traditionally written in Rez or ResEdit beside the code and kept in step with it by hand. mac-toolbox-rs defines them in Rust, encodes them when the program is compiled, and has the linker write them into the resource fork. There is no `.r` file, no Rez step, and no ID that lives in two places.

## Two ways to write one

**Typed enums**, for resources the program talks to — the variants are the items, so a `match` on the user's choice is checked against the resource:

```rust
#[menu_rsrc(id = 129, title = "File")]
pub enum FileMenu {
    #[item("New", cmd = 'N')]
    New,
    #[item("Open…", cmd = 'O')]
    Open,
    #[separator]
    #[item("Quit", cmd = 'Q')]
    Quit,
}

#[string_list_rsrc(id = 128)]
pub enum ErrorStrings {
    #[string("File not found")]
    FileNotFound,
    #[string("Disk is full")]
    DiskFull,
}

#[window_rsrc(base_id = 128)]
pub enum AppWindows {
    #[wind(bounds = [50, 20, 350, 500], title = "Main Document", proc = ZoomDoc)]
    Main,
    #[wind(bounds = [100, 510, 300, 600], title = "Tools", proc = NoGrowDoc, go_away = true)]
    Palette,
}
```

`#[menu_bar_rsrc]`, `#[modal_dialog_rsrc]` and `#[alert_rsrc]` complete the set ([The application framework](app.md#dialogs-and-alerts) shows the last two).

**Constants**, for any resource type, field by field, as Rez would describe it:

```rust
#[resource(DLOG, id = 256, name = "Check dialog", purgeable = true)]
const CHECK_DIALOG: DialogResource = dlog! {
    bounds: [100, 100, 220, 380],
    title: "Check",
    proc_id: 1,
    visible: false,
    go_away: false,
    ditl: CHECK_ITEMS,               // a constant, defined below
};

#[resource(DITL, id = 257, purgeable = true)]
const CHECK_ITEMS: DialogItemList = dialog! {
    items: [
        button!(bounds: [90, 200, 110, 270], "OK"),
        static_text!(bounds: [10, 60, 42, 270], "Items of a dialog."),
        edit_text!(bounds: [50, 60, 66, 270], "Text"),
        checkbox!(bounds: [70, 60, 86, 160], "Check"),
        icon!(bounds: [10, 10, 42, 42], id: 128),
    ]
};

#[resource(STRn, id = 128, name = "Messages")]
const MESSAGES: StringListResource = string_list!["File not found", "Ready", "Café"];
```

`ditl: CHECK_ITEMS` names the item list by its Rust constant — in this crate or another, before or after. A constant of the wrong resource type is a type error, and renumbering the `DITL` updates the `DLOG` that refers to it.

Every macro takes a `name` and the Resource Manager's attributes: `purgeable`, `preload`, `locked`, `protected`, `sys_heap`.

## From macro to resource fork

```text
  #[menu_rsrc] enum FileMenu          (your crate)
        │  the macro encodes MENU 129 at compile time
        ▼
  a static in the section .mac_rsrc   (your crate's object file)
        │  nothing refers to it, so the code linker leaves it out of the program
        ▼
  tools/mac_link.py, rustc's linker   reads .mac_rsrc from every object it links
        │
        ▼
  hello      data fork + resource fork  (MENU 129 · SIZE -1 · CODE or cfrg · …)
  hello.bin  the same, as MacBinary
```

**1. The macro encodes.** Each macro builds the resource's bytes — big-endian, MacRoman, laid out as the Toolbox reads them — and emits them as a static in the object-file section `.mac_rsrc`, behind a small header (`"MacRsrc"`, version, type, ID, attributes, name, length):

```rust
const _: () = {
    const BYTES: [u8; 58] = {
        let mut bytes = *b"MacRsrc\x02MENU\x00\x81...";
        // an ID named by a constant is written here, when rustc evaluates it:
        // let id: i16 = /* the constant's ID */; bytes[N] = (id >> 8) as u8; bytes[N + 1] = id as u8;
        bytes
    };
    #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
    #[used]
    #[link_section = ".mac_rsrc"]
    static MAC_RESOURCE: [u8; 58] = BYTES;
};
```

All layouts are in one encoder (`mac-toolbox-rsrc-macros/src/encode.rs`), shared by the resource macros and the GUI library's `#[window]`. Its tests compare its output with bytes that Apple's Rez produced. A field it does not know, a value it cannot read or a character MacRoman lacks is a compile error, not a default.

**2. The code linker ignores it.** Nothing in the program refers to those statics, so the PEF and CODE linkers do not put them in the program's code or data.

**3. `mac_link.py` collects it.** rustc calls `tools/mac_link.py` as its linker. It runs the SDK's code linker, then reads `.mac_rsrc` from every object file it was given — the program and every crate it links — and writes the resource fork itself, with names and attributes. It adds a `SIZE` resource when the program defines none (from `--mac-size`), and on PowerPC the `cfrg` that points the Code Fragment Manager at the PEF fragment in the data fork; on 68k the code itself becomes `CODE` resources.

## What follows from it

- **An application gets the resources of exactly the code it is made of** — its own and those of every crate it links, built with the same features for the same CPU. There is no shared file that could be stale, and plain `cargo build` is all it takes.
- **A library crate can ship resources.** The GUI library's stock alerts (`ALRT` 20000 and 20001) and the panic alert (`ALRT` 32100) come with the crate whenever it is linked.
- **Two definitions of one type and ID**: the one earlier on the link line wins (the program's own objects come first), and the link warns if the bytes differ.
- **Host builds are unaffected.** On the development computer the static is only a constant, so rust-analyzer and host tests see the same types and errors without an object section.

## Before System 7

Alerts and dialogs end with the System 7 position word, which older systems ignore — there the bounds are used as they are, so give real screen coordinates (`[80, 100, 200, 400]`), not `[0, 0, h, w]`. An `alert` without stages is silent.

## Checking a resource fork

`just check-resources [name]` (`tools/check-resources.py`) checks a built application on the host: the fork's structure, that Apple's **DeRez** decodes every resource with Apple's own templates, and that **Rez** compiles that text back to the same bytes, names and attributes. On the Mac, `examples/resource_check.rs` defines every type and lists what the Resource Manager finds.
