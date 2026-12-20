# Bindings: traps, imports and callbacks

`mac-toolbox-sys` is the bottom layer: every Toolbox call, type and constant that the [clang-retro Mac SDK](https://clang-retro.github.io/mac-sdk/) describes, as Rust. Its `src/generated.rs` is written by `gen/gen_bindings.py` from the SDK's YAML definitions (`defs/*.yaml`), not by hand and not by `bindgen` over Apple's headers. The generator knows, for each call, its trap word, how it passes arguments on the 68k, and which PowerPC shared library exports it.

## One call, two instruction sets

`SysBeep` is trap `$A9C8`, a Toolbox trap taking one Pascal `INTEGER` on the stack. The generator writes it twice:

=== "68k"

    ```rust
    /// `SysBeep` (trap `0xA9C8`), from the SDK's `OSUtil`.
    #[cfg(target_arch = "m68k")]
    #[inline(always)]
    pub unsafe fn SysBeep(i: INTEGER) {
        ::core::arch::asm!(
            "move.w {a0}, -(%sp)",          // push the argument, Pascal style
            ".short 0xA9C8",                // the trap: two bytes of code
            a0 = in(reg) i as u16,
            lateout("d0") _,
            lateout("a0") _,
            lateout("d1") _, lateout("d2") _, lateout("a1") _,
        );
    }
    ```

=== "PowerPC"

    ```rust
    #[cfg(not(target_arch = "m68k"))]
    extern "C" {
        /// `SysBeep` (trap `0xA9C8`), from the SDK's `OSUtil`.
        #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysBeep")]
        pub fn SysBeep(i: INTEGER);
    }
    ```

On the 68k every call is **inline assembly**: the arguments go where the trap expects them, and the registers the ROM may change are declared clobbered, so the compiler keeps nothing in them across the call. No library, no glue, two bytes for the trap. On PowerPC every call is an **import** that the PEF linker resolves against the list of what InterfaceLib and the other shared libraries export; the Code Fragment Manager binds it when the program loads.

OS traps take their arguments in registers. `HLock` gets its handle in A0, and the generator also stores D0 in the low-memory global `MemErr` (`$0220`) after the trap, as Apple's glue did, so `MemError()` works afterwards:

```rust
pub unsafe fn HLock(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA029, 0x31C0, 0x0220",    // _HLock; move.w d0,$0220
        inout("a0") h as usize as u32 => _,
        lateout("a1") _, lateout("d0") _, lateout("d1") _, lateout("d2") _,
    );
}
```

### Calls with no trap

About 400 calls in *Inside Macintosh* are glue code, not traps: the File Manager's high-level calls (`FSOpen`, `GetVInfo`), the C-string variants, Open Transport on the 68k. For these the generator writes a C wrapper into `src/glue68k.c`, which `build.rs` compiles with clang-retro's clang against the SDK's own glue. Every wrapper takes and returns 32-bit integers (a structure by address), so Rust and C cannot disagree about the calling convention. A prebuilt copy of the library ships with the crate for users who have no clang-retro.

```rust
/// `Environs`, from the SDK's `OSUtil`. On 68k this is the SDK's C code for the call.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Environs(rom: *mut INTEGER, machine: *mut INTEGER) {
    extern "C" { fn __mtb_Environs(_a0: u32, _a1: u32); }
    __mtb_Environs(rom as usize as u32, machine as usize as u32);
}
```

### Types

Records are `#[repr(C, packed(2))]`: the 68k's two-byte alignment, which the system's own records have on both CPUs. Constants are in `consts::`. `Point` is a `u32` (two `i16`s packed as the Toolbox passes them by value), and `Boolean`, `OSType` and `ResType` are unsigned. `gen/left-out.txt` lists what each CPU does not have, and why.

## Callbacks: `extern "pascal"`

A function the Toolbox calls back must use the Toolbox's calling convention. mac-toolbox-rs's compiler adds one to Rust: **`extern "pascal"`** — the Pascal convention on the 68k (arguments pushed left to right, the callee pops them), the C convention on PowerPC.

A callback type in the bindings is an `Option` of such a function, and the Toolbox takes a UPP made from it:

```rust
#![feature(abi_pascal)]

unsafe extern "pascal" fn action(control: sys::ControlHandle, part: i16) {
    // called from inside TrackControl while the mouse is held down
}

let upp = sys::NewControlActionUPP(Some(action));  // 68k: the function itself
                                                   // PowerPC: a routine descriptor
sys::TrackControl(control, start, upp);
```

The generator writes each `New…UPP` to build a routine descriptor on PowerPC, from a `upp…ProcInfo` constant it computes from the callback's signature, and to return the function's address on 68k. A callback type that takes arguments in registers, floating point or a large result is left as a plain `ProcPtr` rather than given a wrong signature.

## Callbacks as closures

An application should not need any of that. The Control Manager's action procedure is the one callback ordinary programs meet, and `mac-toolbox-core` turns it into a closure:

```rust
// The closure borrows the program's own state; it runs inside TrackControl.
let steps = &mut self.scroll_steps;
hit.track_scroll(at, 1, 10, |_value| *steps += 1);

// Or the general form: called with the control and the part under the mouse.
control.track_with(at, |control, part| { /* … */ });
```

Behind it is one `extern "pascal"` trampoline and one UPP, made the first time:

```rust
mod action {
    type Action = *mut (dyn FnMut(ControlId, i16) + 'static);

    /// The closure of the `track_with` call in progress. The action procedure
    /// is only called from inside `TrackControl`, so this needs no lock.
    static mut CURRENT: Option<Action> = None;
    static mut UPP: sys::ControlActionUPP = ptr::null_mut();

    unsafe extern "pascal" fn trampoline(control: sys::ControlHandle, part: i16) {
        let slot = addr_of_mut!(CURRENT);
        if let Some(action) = (*slot).take() {         // taken out while it runs, so a
            (*action)(ControlId::from_raw(control), part);  // nested track cannot share it
            *slot = Some(action);
        }
    }

    pub(super) fn track(control: sys::ControlHandle, start: Point,
                        action: &mut dyn FnMut(ControlId, i16)) -> i16 {
        unsafe {
            if (*addr_of_mut!(UPP)).is_null() {
                *addr_of_mut!(UPP) = sys::NewControlActionUPP(Some(trampoline));
            }
            // Only the lifetime changes: the pointer is used during TrackControl
            // and forgotten (by Restore's drop) before this returns.
            let action: Action = core::mem::transmute(action as *mut dyn FnMut(ControlId, i16));
            let _restore = Restore(ptr::replace(addr_of_mut!(CURRENT), Some(action)));
            sys::TrackControl(control, start.to_sys(), *addr_of_mut!(UPP))
        }
    }
}
```

The lifetime erasure is sound for one reason the Toolbox guarantees: `TrackControl` calls the action procedure only before it returns. The closure is therefore never called after `track` has returned and the borrow it holds has ended. That reasoning lives in one place in the library, written once, instead of in every program that has a scroll bar.

A panic inside a closure called from the Toolbox aborts there ("panic in a function that cannot unwind"), so an unwinding panic never tries to walk through ROM frames.
