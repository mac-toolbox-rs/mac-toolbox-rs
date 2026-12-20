# Pascal strings and MacRoman

The Toolbox's text is not Rust's text in two ways at once:

- **Layout.** A Toolbox string is a **Pascal string**: one length byte, then up to 255 bytes. No terminating zero, and nothing longer.
- **Encoding.** The bytes are **Mac OS Roman**: ASCII below 128, and 128 more characters above it — accented letters, `•`, `…`, `“ ”`, `π`, `∞`, `fi` and the Apple logo. Rust's `str` is UTF-8, where `é` takes two bytes and `→` three, and where `→` has no MacRoman byte at all.

mac-toolbox-rs gives Pascal strings the same shape Rust gives UTF-8 text: an unsized slice type, owned buffers, and a macro for literals.

| Rust | Pascal string | Holds |
|---|---|---|
| `str` | `pstr` | A borrowed slice: length byte plus characters, MacRoman |
| `&'static str` literal | `p!("…")` | Built at compile time |
| `String` | `Pstr255`, `Pstr63`, `Pstr32`, `Pstr31`, `Pstr27`, `Pstr15` | Owned, fixed-capacity buffers (`Str255`, `Str63`, … in C) |
| — | `mstr`, `m!("…")` | MacRoman without the length byte and its limit, for TextEdit |
| — | `MacString`, `StringHandle` | Growable MacRoman text in a handle |

## Literals: `p!`

```rust
use mac_toolbox::prelude::*;

const APP_NAME: &pstr = p!("Salt Road");
window.set_title(p!("Untitled"));
port.draw_string(p!("Café • 3 “items”"));      // é, •, “ ” are MacRoman bytes
```

`p!` converts its argument to MacRoman and writes the length byte when the program is compiled. Text that cannot be a Pascal string is a compile error at the literal:

```text
error: Pascal string exceeds 255 characters (got 312)
```

```text
error: Character '→' (U+2192) at position 5 cannot be represented in MacRoman
  |
  |     port.draw_string(p!("Next → Done"));
  |                         ^^^^^^^^^^^^^
```

In C both mistakes compile: an over-long `"\p…"` literal wraps its length byte, and a character the editor saved in another encoding shows as some other glyph.

## Strings made at run time

```rust
use core::fmt::Write;
use mac_toolbox::strings::Pstr255;

let mut line = Pstr255::new();
write!(line, "Clicks: {}   last at ({}, {})", clicks, at.h(), at.v())?;
port.draw_string(&line);                        // Pstr255 derefs to &pstr

let mut name = Pstr255::from(p!("Copy of "));
let fitted = name.push_bytes(original.as_bytes());   // stops at 255, returns how many fitted
```

`write!` into a buffer stores MacRoman, writing `?` for a character MacRoman lacks; `push` returns `false` and `push_bytes` the number of bytes that fitted, instead of overwriting what follows the buffer. There is no way, in safe code, to produce a `pstr` whose length byte disagrees with its contents.

## Converting from and to `String`

With the feature `utf8` (on with `std`), conversions are explicit and can fail:

```rust
let title = Pstr255::try_from(name.as_str())?;     // Err: too long, or not MacRoman
let lossy = Pstr255::from_str_lossy(&name);        // '?' for what MacRoman lacks
let back: String = String::from(&*title);          // MacRoman to UTF-8, always works

let bytes: Vec<u8> = strings::to_macroman(text)?;  // any length, for TextEdit and files (std)
```

None of the conversions touches ASCII. Line ends are a separate choice: the Mac ends lines with `\r`, so `strings::to_mac_line_ends` turns `\n` and `\r\n` into `\r` and `from_mac_line_ends` goes back. (A `\n` in TextEdit is drawn as a box.)

One table serves every place that converts — `p!`, `m!`, the resource macros, the GUI macros and the run-time conversions — so a character that compiles in a literal converts to the same byte at run time. Host tests check all 128 high characters in both directions. The euro sign `€` is byte `0xDB`, as Apple defined it in Mac OS 8.5; earlier systems draw that byte differently (System 7.6.1 shows a box).

## Displaying

`pstr`, `mstr` and the buffers implement `Display` (converting to UTF-8) and `Debug`, so they print with `println!` and `write!` like any Rust string.

## Strings in resources

Text the user sees can live in `STR#` resources, as Mac applications always kept it for translation:

```rust
#[string_list_rsrc(id = 128)]
pub enum ErrorStrings {
    #[string("File not found")]
    FileNotFound,
    #[string("Disk is full")]
    DiskFull,
}

let mut message = Pstr255::new();
ErrorStrings::DiskFull.load_into(&mut message);    // GetIndString, with the right index
```

The GUI library's `p_rsrc!("Saving")` goes one step further: the text is written to a purgeable `STR ` resource at compile time, and the program holds only its ID ([The GUI library](../building/gui.md#text)).
