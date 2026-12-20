# Handles and the borrow checker

[Memory](../history/memory.md) listed six ways C programs misused handles. Rust's ownership rules map onto the Memory Manager's almost one to one:

| Memory Manager rule | Rust rule |
|---|---|
| A handle must be disposed of exactly once | A value is dropped exactly once; `Drop` calls `DisposeHandle` |
| Don't use a handle after disposing of it | A moved-from value cannot be used |
| A pointer into a block is valid only while the block is locked | A reference borrowed from a guard is valid only while the guard lives |
| Don't resize or free a block while something points into it | Don't take `&mut` of a value while it is borrowed |
| Restore a handle's state, don't just unlock it | The guard's `Drop` restores what it found |

## The handle types

| Type | What it holds | Like |
|---|---|---|
| `RawHandle` | Bytes, of any size | `Box<[u8]>` |
| `Handle<T>` | One `T` | `Box<T>` |
| `HVec<T>` | A growable list of `T` | `Vec<T>` |
| `HHashMap<K, V>` | A hash map, growing into a second handle when full | `HashMap<K, V>` |
| `Hrc<T>` | A shared, reference-counted `T` | `Rc<T>` |
| `MacString`, `StringHandle` | MacRoman text | `String` |

Each owns one relocatable block (an `HHashMap` may own two). Dropping it disposes of the block — after dropping the contents, for a `Handle<T>` of a type with its own `Drop`. Because the block is relocatable, holding one costs the heap nothing: the Memory Manager is free to move it to keep free space in one piece. That is the point of a handle, and the reason these types exist beside the `Vec` and `Box` of an allocator.

Every allocating constructor comes in two forms: `new` panics when memory runs out, `try_new` returns `Err(HandleError::OutOfMemory)`. On a 128 KB Mac the `try_` forms are the ones to use.

```rust
use mac_toolbox::handle::Handle;
use mac_toolbox::collections::HVec;

let mut scores: HVec<u16> = HVec::new();
scores.push(120);
scores.try_push(95)?;                      // Err when the heap is full

let doc = Handle::new(Document::default());
```

## Lending: borrowing the contents

To read or change what is in a block, borrow it. `lend()` and `lend_mut()` lock the block and return a guard that dereferences to the contents: a `T` for `Handle<T>`, a slice for `HVec<T>` and `RawHandle`.

```rust
let mut doc = Handle::new(Document::default());

{
    let mut d = doc.lend_mut();       // HGetState, MoveHHi, HLock
    d.title = Pstr255::try_from("Untitled")?;
    d.lines = HVec::with_capacity(64);// allocates: may compact the heap, but doc is locked
    d.count += 1;
}                                     // HSetState: back as it was
```

What the guard does:

1. **Takes the handle by `&mut`.** While the guard lives, no other method of the handle can be called — not `resize`, `push`, `unlock`, `make_purgeable`, a second `lend_mut`, nor its `drop`.
2. **Saves the state** (`HGetState`), moves the block to the top of the heap (`MoveHHi`, so it is not an island in the middle) and locks it (`HLock`). A locked block is neither moved nor purged, whatever else the program allocates.
3. **Restores the state** (`HSetState`) when dropped. A block that was already locked stays locked; one that was purgeable becomes purgeable again. Nested lends are safe.

The guard is the only way to reach the contents, and every reference into the block is borrowed from it. So each of C's handle bugs becomes a compile error:

```rust
let mut list: HVec<u32> = HVec::new();
list.push(1);

let items = list.lend();              // &[u32] into the locked block
list.push(2);                         // would grow the block, which may move it
println!("{}", items[0]);
```

```text
error[E0502]: cannot borrow `list` as mutable because it is also borrowed as immutable
  |
  |     let items = list.lend();
  |                 ---- immutable borrow occurs here
  |     list.push(2);
  |     ^^^^^^^^^^^^ mutable borrow occurs here
  |     println!("{}", items[0]);
  |                    ----- immutable borrow later used here
```

```rust
let mut doc = Handle::new(Document::default());
let d = doc.lend();
drop(doc);                            // dispose while borrowed
d.count;
```

```text
error[E0505]: cannot move out of `doc` because it is borrowed
```

```rust
let first = &doc.lend().title;        // a reference that outlives its guard
port.draw_string(first);
```

```text
error[E0716]: temporary value dropped while borrowed
```

And the bug that the C compiler produced on its own — computing the address of `(**doc).text` before calling `NewHandle` — cannot be written: the assignment `d.text = HVec::with_capacity(…)` happens through a guard that keeps the block locked for the whole statement.

### Closures

For a short job, `with` and `with_mut` lock, call a closure and unlock:

```rust
let total: u32 = scores.with(|s| s.iter().map(|&x| x as u32).sum());
```

## Purgeable blocks

A purgeable block may be thrown away by the Memory Manager when memory is short. Its handle then has a `nil` master pointer and no contents:

```rust
cache.make_purgeable();
// … later, after other allocations …
match cache.try_lend() {
    Ok(bytes) => use_cached(&bytes),
    Err(HandleError::NilHandle) => rebuild_cache(),     // it was purged
    Err(e) => return Err(e),
}
```

`lend` (without `try_`) panics with "the handle was purged" rather than reading address zero.

## Resources

A resource's handle belongs to the Resource Manager, which may purge or release it. `Resource` is `Copy`, so it cannot hand out a guard that keeps a borrow alive. Its data is reached through a closure that runs while the resource is loaded and locked, or copied into a handle the program owns:

```rust
use mac_toolbox::resources::{Resource, ResType};

let size = Resource::get(ResType::new(b"STR#"), 128)
    .map(|r| r.with_data(|bytes| bytes.len()));

let copy = Resource::get(ResType::new(b"snd "), 1).and_then(|r| r.to_handle());   // a RawHandle
```

## Running out of memory

On the smallest Macs the Toolbox's own constructors do not check their allocations: `NewWindow` with no room for its record is a system error, not `nil`. The framework asks first. `mem::has_room_for_window`, `has_room_for_control`, `has_room_for_dialog` and the others count the master pointers and blocks the Toolbox will make, and the definition procedures (`WDEF`, `CDEF`) it will load, and the framework's constructors return `None` when the room is not there. [The smallest Macs](../building/early-macs.md) has the measured figures.

## An allocator, too

Where a program wants the standard collections, `MacAllocator` is an `Allocator` over `NewPtr`:

```rust
use mac_toolbox::alloc::MacAllocator;

let mut lines: Vec<u8, MacAllocator> = Vec::new_in(MacAllocator);
```

With the feature `alloc` it is also the global allocator, so `Vec`, `Box` and `String` work without the standard library. With `std`, the standard library's allocator (the C library's `malloc`, in the same application heap) takes that role. Handles and nonrelocatable blocks then live side by side; prefer handles for anything large and long-lived, so the heap can stay compact.

## Handles and threads

Handles are never `Send`: the Memory Manager belongs to the main thread. To let worker threads work on a block's contents, lend it and use scoped threads, which the borrow checker ends before the guard drops; or `pin()` it, which hands the block over as a `Send` value until it comes back. See [Threads](../building/threads.md#handles-and-threads).

!!! warning "The older `lock` guards"
    `Handle<T>` and `HVec<T>` also have `lock()`, `lock_mut()`, `lock_high()` and the `with` closures, which predate `lend`. Their guards take the handle by `&self` and call `HUnlock` when dropped, whatever the state was before, so nesting them, or holding two of `Handle::lock_mut`'s guards at once, is not caught by the compiler. Prefer `lend` and `lend_mut` in new code.
