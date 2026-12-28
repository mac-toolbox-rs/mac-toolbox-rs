/// `UTAddFCBToSearchList`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTAddFCBToSearchList(fileCtrlBlockPtr: FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7039, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckFCB(fileCtrlBlockPtr: FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckFCB")] fn UTCheckFCB(fileCtrlBlockPtr: FCBRecPtr) -> u32; }
    let __r = UTCheckFCB(fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTCheckFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckFCB(fileCtrlBlockPtr: FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7037, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckForkPermissions`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckForkPermissions(volCtrlBlockPtr: VCBPtr, fileNum: UInt32, forkID: UInt32, fileLocked: Boolean, permissions: SInt8, useSearchList: Boolean, fcbFlags: *mut SInt8, openForkRefNum: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckForkPermissions")] fn UTCheckForkPermissions(volCtrlBlockPtr: VCBPtr, fileNum: UInt32, forkID: UInt32, fileLocked: Boolean, permissions: SInt8, useSearchList: Boolean, fcbFlags: *mut SInt8, openForkRefNum: *mut SInt16) -> u32; }
    let __r = UTCheckForkPermissions(volCtrlBlockPtr, fileNum, forkID, fileLocked, permissions, useSearchList, fcbFlags, openForkRefNum);
    __r as OSErr
}
/// `UTCheckForkPermissions`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckForkPermissions(volCtrlBlockPtr: VCBPtr, fileNum: UInt32, forkID: UInt32, fileLocked: Boolean, permissions: SInt8, useSearchList: Boolean, fcbFlags: *mut SInt8, openForkRefNum: *mut SInt16) -> OSErr {
    let __a: [u32; 8] = [volCtrlBlockPtr as usize as u32, fileNum as u32, forkID as u32, fileLocked as u32, permissions as i32 as u32, useSearchList as u32, fcbFlags as usize as u32, openForkRefNum as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.b (19,%a0), -(%sp)",
        "move.b (23,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x7038, 0xA824",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTGetForkControlBlockSize`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTGetForkControlBlockSize(fcbSize: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTGetForkControlBlockSize")] fn UTGetForkControlBlockSize(fcbSize: *mut UInt32) -> u32; }
    let __r = UTGetForkControlBlockSize(fcbSize);
    __r as OSErr
}
/// `UTGetForkControlBlockSize`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTGetForkControlBlockSize(fcbSize: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x703C, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fcbSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTLocateFCBInSearchList`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTLocateFCBInSearchList(volCtrlBlockPtr: VCBPtr, fileNum: UInt32, fileRefNum: *mut SInt16, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTLocateFCBInSearchList")] fn UTLocateFCBInSearchList(volCtrlBlockPtr: VCBPtr, fileNum: UInt32, fileRefNum: *mut SInt16, fileCtrlBlockPtr: *mut FCBRecPtr) -> u32; }
    let __r = UTLocateFCBInSearchList(volCtrlBlockPtr, fileNum, fileRefNum, fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTLocateFCBInSearchList`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTLocateFCBInSearchList(volCtrlBlockPtr: VCBPtr, fileNum: UInt32, fileRefNum: *mut SInt16, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x703B, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) fileNum as u32,
        a2 = in(reg) fileRefNum as usize as u32,
        a3 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTRemoveFCBFromSearchList`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTRemoveFCBFromSearchList(fileCtrlBlockPtr: FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTRemoveFCBFromSearchList")] fn UTRemoveFCBFromSearchList(fileCtrlBlockPtr: FCBRecPtr) -> u32; }
    let __r = UTRemoveFCBFromSearchList(fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTRemoveFCBFromSearchList`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTRemoveFCBFromSearchList(fileCtrlBlockPtr: FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x703A, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTResolveFileRefNum`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTResolveFileRefNum(fileCtrlBlockPtr: FCBRecPtr, fileRefNum: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTResolveFileRefNum")] fn UTResolveFileRefNum(fileCtrlBlockPtr: FCBRecPtr, fileRefNum: *mut SInt16) -> u32; }
    let __r = UTResolveFileRefNum(fileCtrlBlockPtr, fileRefNum);
    __r as OSErr
}
/// `UTResolveFileRefNum`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTResolveFileRefNum(fileCtrlBlockPtr: FCBRecPtr, fileRefNum: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7036, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileCtrlBlockPtr as usize as u32,
        a1 = in(reg) fileRefNum as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTVolCacheReadIP`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTVolCacheReadIP(volCtrlBlockPtr: VCBPtr, blockPosition: UInt32, ioBuffer: Ptr, reqCount: UInt32, actCount: *mut UInt32, cacheOption: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTVolCacheReadIP")] fn UTVolCacheReadIP(volCtrlBlockPtr: VCBPtr, blockPosition: UInt32, ioBuffer: Ptr, reqCount: UInt32, actCount: *mut UInt32, cacheOption: SInt16) -> u32; }
    let __r = UTVolCacheReadIP(volCtrlBlockPtr, blockPosition, ioBuffer, reqCount, actCount, cacheOption);
    __r as OSErr
}
/// `UTVolCacheReadIP`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTVolCacheReadIP(volCtrlBlockPtr: VCBPtr, blockPosition: UInt32, ioBuffer: Ptr, reqCount: UInt32, actCount: *mut UInt32, cacheOption: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.w {a5}, -(%sp)",
        ".short 0x7034, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) blockPosition as u32,
        a2 = in(reg) ioBuffer as usize as u32,
        a3 = in(reg) reqCount as u32,
        a4 = in(reg) actCount as usize as u32,
        a5 = in(reg) cacheOption as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTVolCacheWriteIP`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTVolCacheWriteIP(volCtrlBlockPtr: VCBPtr, blockPosition: UInt32, ioBuffer: Ptr, reqCount: UInt32, actCount: *mut UInt32, cacheOption: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTVolCacheWriteIP")] fn UTVolCacheWriteIP(volCtrlBlockPtr: VCBPtr, blockPosition: UInt32, ioBuffer: Ptr, reqCount: UInt32, actCount: *mut UInt32, cacheOption: SInt16) -> u32; }
    let __r = UTVolCacheWriteIP(volCtrlBlockPtr, blockPosition, ioBuffer, reqCount, actCount, cacheOption);
    __r as OSErr
}
/// `UTVolCacheWriteIP`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTVolCacheWriteIP(volCtrlBlockPtr: VCBPtr, blockPosition: UInt32, ioBuffer: Ptr, reqCount: UInt32, actCount: *mut UInt32, cacheOption: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.w {a5}, -(%sp)",
        ".short 0x7035, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) blockPosition as u32,
        a2 = in(reg) ioBuffer as usize as u32,
        a3 = in(reg) reqCount as u32,
        a4 = in(reg) actCount as usize as u32,
        a5 = in(reg) cacheOption as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSOpen`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSOpen(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSOpen")] fn FSOpen(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> u32; }
    let __r = FSOpen(filen, vrn, rn);
    __r as OSErr
}
/// `FSOpen`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSOpen(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_FSOpen(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSOpen(filen as usize as u32, vrn as i32 as u32, rn as usize as u32);
    (__r as u16) as OSErr
}

/// `OpenRF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenRF(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenRF")] fn OpenRF(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> u32; }
    let __r = OpenRF(filen, vrn, rn);
    __r as OSErr
}
/// `OpenRF`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OpenRF(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_OpenRF(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OpenRF(filen as usize as u32, vrn as i32 as u32, rn as usize as u32);
    (__r as u16) as OSErr
}

/// `OpenDF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenDF(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenDF")] fn OpenDF(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> u32; }
    let __r = OpenDF(filen, vrn, rn);
    __r as OSErr
}
/// `OpenDF`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OpenDF(filen: ConstStringPtr, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_OpenDF(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OpenDF(filen as usize as u32, vrn as i32 as u32, rn as usize as u32);
    (__r as u16) as OSErr
}

/// `FSRead`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSRead(rn: INTEGER, count: *mut LONGINT, buffp: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSRead")] fn FSRead(rn: INTEGER, count: *mut LONGINT, buffp: *mut c_void) -> u32; }
    let __r = FSRead(rn, count, buffp);
    __r as OSErr
}
/// `FSRead`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSRead(rn: INTEGER, count: *mut LONGINT, buffp: *mut c_void) -> OSErr {
    extern "C" { fn __mtb_FSRead(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSRead(rn as i32 as u32, count as usize as u32, buffp as usize as u32);
    (__r as u16) as OSErr
}

/// `FSWrite`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSWrite(rn: INTEGER, count: *mut LONGINT, buffp: *const c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSWrite")] fn FSWrite(rn: INTEGER, count: *mut LONGINT, buffp: *const c_void) -> u32; }
    let __r = FSWrite(rn, count, buffp);
    __r as OSErr
}
/// `FSWrite`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSWrite(rn: INTEGER, count: *mut LONGINT, buffp: *const c_void) -> OSErr {
    extern "C" { fn __mtb_FSWrite(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSWrite(rn as i32 as u32, count as usize as u32, buffp as usize as u32);
    (__r as u16) as OSErr
}

/// `GetFPos`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFPos(rn: INTEGER, filep: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFPos")] fn GetFPos(rn: INTEGER, filep: *mut LONGINT) -> u32; }
    let __r = GetFPos(rn, filep);
    __r as OSErr
}
/// `GetFPos`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetFPos(rn: INTEGER, filep: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_GetFPos(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetFPos(rn as i32 as u32, filep as usize as u32);
    (__r as u16) as OSErr
}

/// `SetFPos`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetFPos(rn: INTEGER, posmode: INTEGER, possoff: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFPos")] fn SetFPos(rn: INTEGER, posmode: INTEGER, possoff: LONGINT) -> u32; }
    let __r = SetFPos(rn, posmode, possoff);
    __r as OSErr
}
/// `SetFPos`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetFPos(rn: INTEGER, posmode: INTEGER, possoff: LONGINT) -> OSErr {
    extern "C" { fn __mtb_SetFPos(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_SetFPos(rn as i32 as u32, posmode as i32 as u32, possoff as u32);
    (__r as u16) as OSErr
}

/// `GetEOF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetEOF(rn: INTEGER, eof: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEOF")] fn GetEOF(rn: INTEGER, eof: *mut LONGINT) -> u32; }
    let __r = GetEOF(rn, eof);
    __r as OSErr
}
/// `GetEOF`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetEOF(rn: INTEGER, eof: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_GetEOF(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetEOF(rn as i32 as u32, eof as usize as u32);
    (__r as u16) as OSErr
}

/// `SetEOF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetEOF(rn: INTEGER, eof: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEOF")] fn SetEOF(rn: INTEGER, eof: LONGINT) -> u32; }
    let __r = SetEOF(rn, eof);
    __r as OSErr
}
/// `SetEOF`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetEOF(rn: INTEGER, eof: LONGINT) -> OSErr {
    extern "C" { fn __mtb_SetEOF(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetEOF(rn as i32 as u32, eof as u32);
    (__r as u16) as OSErr
}

/// `Allocate`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Allocate(rn: INTEGER, count: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Allocate")] fn Allocate(rn: INTEGER, count: *mut LONGINT) -> u32; }
    let __r = Allocate(rn, count);
    __r as OSErr
}
/// `Allocate`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Allocate(rn: INTEGER, count: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_Allocate(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_Allocate(rn as i32 as u32, count as usize as u32);
    (__r as u16) as OSErr
}

/// `AllocContig`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AllocContig(rn: INTEGER, count: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AllocContig")] fn AllocContig(rn: INTEGER, count: *mut LONGINT) -> u32; }
    let __r = AllocContig(rn, count);
    __r as OSErr
}
/// `AllocContig`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn AllocContig(rn: INTEGER, count: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_AllocContig(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_AllocContig(rn as i32 as u32, count as usize as u32);
    (__r as u16) as OSErr
}

/// `FSClose`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSClose(rn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSClose")] fn FSClose(rn: INTEGER) -> u32; }
    let __r = FSClose(rn);
    __r as OSErr
}
/// `FSClose`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSClose(rn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_FSClose(_a0: u32) -> u32; }
    let __r = __mtb_FSClose(rn as i32 as u32);
    (__r as u16) as OSErr
}

/// `Create`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Create(filen: ConstStringPtr, vrn: INTEGER, creator: OSType, filtyp: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Create")] fn Create(filen: ConstStringPtr, vrn: INTEGER, creator: OSType, filtyp: OSType) -> u32; }
    let __r = Create(filen, vrn, creator, filtyp);
    __r as OSErr
}
/// `Create`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Create(filen: ConstStringPtr, vrn: INTEGER, creator: OSType, filtyp: OSType) -> OSErr {
    extern "C" { fn __mtb_Create(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_Create(filen as usize as u32, vrn as i32 as u32, creator as u32, filtyp as u32);
    (__r as u16) as OSErr
}

/// `FSDelete`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSDelete(filen: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSDelete")] fn FSDelete(filen: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = FSDelete(filen, vrn);
    __r as OSErr
}
/// `FSDelete`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSDelete(filen: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_FSDelete(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FSDelete(filen as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `GetFInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFInfo(filen: ConstStringPtr, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFInfo")] fn GetFInfo(filen: ConstStringPtr, vrn: INTEGER, fndrinfo: *mut FInfo) -> u32; }
    let __r = GetFInfo(filen, vrn, fndrinfo);
    __r as OSErr
}
/// `GetFInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetFInfo(filen: ConstStringPtr, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { fn __mtb_GetFInfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_GetFInfo(filen as usize as u32, vrn as i32 as u32, fndrinfo as usize as u32);
    (__r as u16) as OSErr
}

/// `HGetFInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HGetFInfo(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HGetFInfo")] fn HGetFInfo(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, fndrinfo: *mut FInfo) -> u32; }
    let __r = HGetFInfo(vref, dirid, name, fndrinfo);
    __r as OSErr
}
/// `HGetFInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HGetFInfo(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { fn __mtb_HGetFInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_HGetFInfo(vref as i32 as u32, dirid as u32, name as usize as u32, fndrinfo as usize as u32);
    (__r as u16) as OSErr
}

/// `SetFInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetFInfo(filen: ConstStringPtr, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFInfo")] fn SetFInfo(filen: ConstStringPtr, vrn: INTEGER, fndrinfo: *mut FInfo) -> u32; }
    let __r = SetFInfo(filen, vrn, fndrinfo);
    __r as OSErr
}
/// `SetFInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetFInfo(filen: ConstStringPtr, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { fn __mtb_SetFInfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_SetFInfo(filen as usize as u32, vrn as i32 as u32, fndrinfo as usize as u32);
    (__r as u16) as OSErr
}

/// `SetFLock`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetFLock(filen: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFLock")] fn SetFLock(filen: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = SetFLock(filen, vrn);
    __r as OSErr
}
/// `SetFLock`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetFLock(filen: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_SetFLock(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetFLock(filen as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `RstFLock`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RstFLock(filen: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RstFLock")] fn RstFLock(filen: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = RstFLock(filen, vrn);
    __r as OSErr
}
/// `RstFLock`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn RstFLock(filen: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_RstFLock(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_RstFLock(filen as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `Rename`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Rename(filen: ConstStringPtr, vrn: INTEGER, newf: ConstStringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Rename")] fn Rename(filen: ConstStringPtr, vrn: INTEGER, newf: ConstStringPtr) -> u32; }
    let __r = Rename(filen, vrn, newf);
    __r as OSErr
}
/// `Rename`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Rename(filen: ConstStringPtr, vrn: INTEGER, newf: ConstStringPtr) -> OSErr {
    extern "C" { fn __mtb_Rename(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_Rename(filen as usize as u32, vrn as i32 as u32, newf as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FInitQueue` (trap `0xA016`), from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FInitQueue")] pub fn FInitQueue();
}
/// `FInitQueue` (trap `0xA016`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FInitQueue() {
    ::core::arch::asm!(
        ".short 0xA016",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetFSQHdr`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFSQHdr")] pub fn GetFSQHdr() -> QHdrPtr;
}
/// `GetFSQHdr`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetFSQHdr() -> QHdrPtr {
    extern "C" { fn __mtb_GetFSQHdr() -> u32; }
    let __r = __mtb_GetFSQHdr();
    __r as usize as QHdrPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetVCBQHdr`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVCBQHdr")] pub fn GetVCBQHdr() -> QHdrPtr;
}
/// `GetVCBQHdr`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetVCBQHdr() -> QHdrPtr {
    extern "C" { fn __mtb_GetVCBQHdr() -> u32; }
    let __r = __mtb_GetVCBQHdr();
    __r as usize as QHdrPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDrvQHdr`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDrvQHdr")] pub fn GetDrvQHdr() -> QHdrPtr;
}
/// `GetDrvQHdr`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetDrvQHdr() -> QHdrPtr {
    extern "C" { fn __mtb_GetDrvQHdr() -> u32; }
    let __r = __mtb_GetDrvQHdr();
    __r as usize as QHdrPtr
}

/// `GetVInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetVInfo(drv: INTEGER, voln: StringPtr, vrn: *mut INTEGER, freeb: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVInfo")] fn GetVInfo(drv: INTEGER, voln: StringPtr, vrn: *mut INTEGER, freeb: *mut LONGINT) -> u32; }
    let __r = GetVInfo(drv, voln, vrn, freeb);
    __r as OSErr
}
/// `GetVInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetVInfo(drv: INTEGER, voln: StringPtr, vrn: *mut INTEGER, freeb: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_GetVInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_GetVInfo(drv as i32 as u32, voln as usize as u32, vrn as usize as u32, freeb as usize as u32);
    (__r as u16) as OSErr
}

/// `GetVRefNum`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetVRefNum(prn: INTEGER, vrn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVRefNum")] fn GetVRefNum(prn: INTEGER, vrn: *mut INTEGER) -> u32; }
    let __r = GetVRefNum(prn, vrn);
    __r as OSErr
}
/// `GetVRefNum`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetVRefNum(prn: INTEGER, vrn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_GetVRefNum(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetVRefNum(prn as i32 as u32, vrn as usize as u32);
    (__r as u16) as OSErr
}

/// `GetVol`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetVol(voln: StringPtr, vrn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVol")] fn GetVol(voln: StringPtr, vrn: *mut INTEGER) -> u32; }
    let __r = GetVol(voln, vrn);
    __r as OSErr
}
/// `GetVol`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetVol(voln: StringPtr, vrn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_GetVol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetVol(voln as usize as u32, vrn as usize as u32);
    (__r as u16) as OSErr
}

/// `SetVol`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetVol(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetVol")] fn SetVol(voln: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = SetVol(voln, vrn);
    __r as OSErr
}
/// `SetVol`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetVol(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_SetVol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetVol(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `FlushVol`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlushVol(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushVol")] fn FlushVol(voln: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = FlushVol(voln, vrn);
    __r as OSErr
}
/// `FlushVol`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FlushVol(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_FlushVol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FlushVol(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `UnmountVol`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnmountVol(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnmountVol")] fn UnmountVol(voln: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = UnmountVol(voln, vrn);
    __r as OSErr
}
/// `UnmountVol`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn UnmountVol(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_UnmountVol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_UnmountVol(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `Eject`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Eject(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Eject")] fn Eject(voln: ConstStringPtr, vrn: INTEGER) -> u32; }
    let __r = Eject(voln, vrn);
    __r as OSErr
}
/// `Eject`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Eject(voln: ConstStringPtr, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_Eject(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_Eject(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `PBAllocContigSync` (trap `0xA210`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBAllocContigSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBAllocContigSync")] fn PBAllocContigSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBAllocContigSync(pb);
    __r as OSErr
}
/// `PBAllocContigSync` (trap `0xA210`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBAllocContigSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA210",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBAllocContigAsync` (trap `0xA610`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBAllocContigAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBAllocContigAsync")] fn PBAllocContigAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBAllocContigAsync(pb);
    __r as OSErr
}
/// `PBAllocContigAsync` (trap `0xA610`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBAllocContigAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA610",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenSync` (trap `0xA000`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenSync")] fn PBOpenSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBOpenSync(pb);
    __r as OSErr
}
/// `PBOpenSync` (trap `0xA000`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA000",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenAsync` (trap `0xA400`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenAsync")] fn PBOpenAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBOpenAsync(pb);
    __r as OSErr
}
/// `PBOpenAsync` (trap `0xA400`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA400",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenSync` (trap `0xA200`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenSync")] fn PBHOpenSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenSync(pb);
    __r as OSErr
}
/// `PBHOpenSync` (trap `0xA200`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA200",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenAsync` (trap `0xA600`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenAsync")] fn PBHOpenAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenAsync(pb);
    __r as OSErr
}
/// `PBHOpenAsync` (trap `0xA600`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA600",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCloseSync` (trap `0xA001`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseSync")] fn PBCloseSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCloseSync(pb);
    __r as OSErr
}
/// `PBCloseSync` (trap `0xA001`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA001",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCloseAsync` (trap `0xA401`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseAsync")] fn PBCloseAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCloseAsync(pb);
    __r as OSErr
}
/// `PBCloseAsync` (trap `0xA401`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA401",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBReadSync` (trap `0xA002`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBReadSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBReadSync")] fn PBReadSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBReadSync(pb);
    __r as OSErr
}
/// `PBReadSync` (trap `0xA002`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBReadSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA002",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBReadAsync` (trap `0xA402`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBReadAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBReadAsync")] fn PBReadAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBReadAsync(pb);
    __r as OSErr
}
/// `PBReadAsync` (trap `0xA402`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBReadAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA402",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBWriteSync` (trap `0xA003`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBWriteSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBWriteSync")] fn PBWriteSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBWriteSync(pb);
    __r as OSErr
}
/// `PBWriteSync` (trap `0xA003`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBWriteSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA003",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBWriteAsync` (trap `0xA403`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBWriteAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBWriteAsync")] fn PBWriteAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBWriteAsync(pb);
    __r as OSErr
}
/// `PBWriteAsync` (trap `0xA403`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBWriteAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA403",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetVInfoSync` (trap `0xA007`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVInfoSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVInfoSync")] fn PBGetVInfoSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetVInfoSync(pb);
    __r as OSErr
}
/// `PBGetVInfoSync` (trap `0xA007`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVInfoSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA007",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetVInfoAsync` (trap `0xA407`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVInfoAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVInfoAsync")] fn PBGetVInfoAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetVInfoAsync(pb);
    __r as OSErr
}
/// `PBGetVInfoAsync` (trap `0xA407`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVInfoAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA407",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetVInfoSync` (trap `0xA207`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetVInfoSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetVInfoSync")] fn PBHGetVInfoSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetVInfoSync(pb);
    __r as OSErr
}
/// `PBHGetVInfoSync` (trap `0xA207`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetVInfoSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA207",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetVInfoAsync` (trap `0xA607`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetVInfoAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetVInfoAsync")] fn PBHGetVInfoAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetVInfoAsync(pb);
    __r as OSErr
}
/// `PBHGetVInfoAsync` (trap `0xA607`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetVInfoAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA607",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCreateSync` (trap `0xA008`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateSync")] fn PBCreateSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCreateSync(pb);
    __r as OSErr
}
/// `PBCreateSync` (trap `0xA008`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA008",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCreateAsync` (trap `0xA408`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateAsync")] fn PBCreateAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCreateAsync(pb);
    __r as OSErr
}
/// `PBCreateAsync` (trap `0xA408`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA408",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHCreateSync` (trap `0xA208`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHCreateSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHCreateSync")] fn PBHCreateSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHCreateSync(pb);
    __r as OSErr
}
/// `PBHCreateSync` (trap `0xA208`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHCreateSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA208",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHCreateAsync` (trap `0xA608`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHCreateAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHCreateAsync")] fn PBHCreateAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHCreateAsync(pb);
    __r as OSErr
}
/// `PBHCreateAsync` (trap `0xA608`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHCreateAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA608",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDeleteSync` (trap `0xA009`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDeleteSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteSync")] fn PBDeleteSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBDeleteSync(pb);
    __r as OSErr
}
/// `PBDeleteSync` (trap `0xA009`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA009",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDeleteAsync` (trap `0xA409`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDeleteAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteAsync")] fn PBDeleteAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBDeleteAsync(pb);
    __r as OSErr
}
/// `PBDeleteAsync` (trap `0xA409`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA409",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHDeleteSync` (trap `0xA209`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHDeleteSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHDeleteSync")] fn PBHDeleteSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHDeleteSync(pb);
    __r as OSErr
}
/// `PBHDeleteSync` (trap `0xA209`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHDeleteSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA209",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHDeleteAsync` (trap `0xA609`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHDeleteAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHDeleteAsync")] fn PBHDeleteAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHDeleteAsync(pb);
    __r as OSErr
}
/// `PBHDeleteAsync` (trap `0xA609`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHDeleteAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA609",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenRFSync` (trap `0xA00A`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenRFSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenRFSync")] fn PBOpenRFSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBOpenRFSync(pb);
    __r as OSErr
}
/// `PBOpenRFSync` (trap `0xA00A`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenRFSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA00A",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenRFAsync` (trap `0xA40A`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenRFAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenRFAsync")] fn PBOpenRFAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBOpenRFAsync(pb);
    __r as OSErr
}
/// `PBOpenRFAsync` (trap `0xA40A`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenRFAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA40A",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenRFSync` (trap `0xA20A`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenRFSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenRFSync")] fn PBHOpenRFSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenRFSync(pb);
    __r as OSErr
}
/// `PBHOpenRFSync` (trap `0xA20A`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenRFSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA20A",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenRFAsync` (trap `0xA60A`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenRFAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenRFAsync")] fn PBHOpenRFAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenRFAsync(pb);
    __r as OSErr
}
/// `PBHOpenRFAsync` (trap `0xA60A`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenRFAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA60A",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBRenameSync` (trap `0xA00B`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBRenameSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBRenameSync")] fn PBRenameSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBRenameSync(pb);
    __r as OSErr
}
/// `PBRenameSync` (trap `0xA00B`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBRenameSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA00B",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBRenameAsync` (trap `0xA40B`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBRenameAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBRenameAsync")] fn PBRenameAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBRenameAsync(pb);
    __r as OSErr
}
/// `PBRenameAsync` (trap `0xA40B`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBRenameAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA40B",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHRenameSync` (trap `0xA20B`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHRenameSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHRenameSync")] fn PBHRenameSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHRenameSync(pb);
    __r as OSErr
}
/// `PBHRenameSync` (trap `0xA20B`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHRenameSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA20B",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHRenameAsync` (trap `0xA60B`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHRenameAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHRenameAsync")] fn PBHRenameAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHRenameAsync(pb);
    __r as OSErr
}
/// `PBHRenameAsync` (trap `0xA60B`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHRenameAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA60B",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetFInfoSync` (trap `0xA00C`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetFInfoSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetFInfoSync")] fn PBGetFInfoSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetFInfoSync(pb);
    __r as OSErr
}
/// `PBGetFInfoSync` (trap `0xA00C`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetFInfoSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA00C",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetFInfoAsync` (trap `0xA40C`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetFInfoAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetFInfoAsync")] fn PBGetFInfoAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetFInfoAsync(pb);
    __r as OSErr
}
/// `PBGetFInfoAsync` (trap `0xA40C`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetFInfoAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA40C",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetFInfoSync` (trap `0xA20C`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetFInfoSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetFInfoSync")] fn PBHGetFInfoSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetFInfoSync(pb);
    __r as OSErr
}
/// `PBHGetFInfoSync` (trap `0xA20C`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetFInfoSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA20C",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetFInfoAsync` (trap `0xA60C`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetFInfoAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetFInfoAsync")] fn PBHGetFInfoAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetFInfoAsync(pb);
    __r as OSErr
}
/// `PBHGetFInfoAsync` (trap `0xA60C`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetFInfoAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA60C",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFInfoSync` (trap `0xA00D`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFInfoSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFInfoSync")] fn PBSetFInfoSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFInfoSync(pb);
    __r as OSErr
}
/// `PBSetFInfoSync` (trap `0xA00D`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFInfoSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA00D",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFInfoAsync` (trap `0xA40D`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFInfoAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFInfoAsync")] fn PBSetFInfoAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFInfoAsync(pb);
    __r as OSErr
}
/// `PBSetFInfoAsync` (trap `0xA40D`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFInfoAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA40D",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetFInfoSync` (trap `0xA20D`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetFInfoSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetFInfoSync")] fn PBHSetFInfoSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHSetFInfoSync(pb);
    __r as OSErr
}
/// `PBHSetFInfoSync` (trap `0xA20D`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetFInfoSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA20D",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetFInfoAsync` (trap `0xA60D`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetFInfoAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetFInfoAsync")] fn PBHSetFInfoAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHSetFInfoAsync(pb);
    __r as OSErr
}
/// `PBHSetFInfoAsync` (trap `0xA60D`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetFInfoAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA60D",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBUnmountVol` (trap `0xA00E`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBUnmountVol(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBUnmountVol")] fn PBUnmountVol(pb: ParmBlkPtr) -> u32; }
    let __r = PBUnmountVol(pb);
    __r as OSErr
}
/// `PBUnmountVol` (trap `0xA00E`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBUnmountVol(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA00E",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBMountVol` (trap `0xA00F`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBMountVol(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMountVol")] fn PBMountVol(pb: ParmBlkPtr) -> u32; }
    let __r = PBMountVol(pb);
    __r as OSErr
}
/// `PBMountVol` (trap `0xA00F`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMountVol(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA00F",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBAllocateSync` (trap `0xA010`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBAllocateSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBAllocateSync")] fn PBAllocateSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBAllocateSync(pb);
    __r as OSErr
}
/// `PBAllocateSync` (trap `0xA010`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBAllocateSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA010",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBAllocateAsync` (trap `0xA410`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBAllocateAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBAllocateAsync")] fn PBAllocateAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBAllocateAsync(pb);
    __r as OSErr
}
/// `PBAllocateAsync` (trap `0xA410`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBAllocateAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA410",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetEOFSync` (trap `0xA011`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetEOFSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetEOFSync")] fn PBGetEOFSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetEOFSync(pb);
    __r as OSErr
}
/// `PBGetEOFSync` (trap `0xA011`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetEOFSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA011",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetEOFAsync` (trap `0xA411`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetEOFAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetEOFAsync")] fn PBGetEOFAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetEOFAsync(pb);
    __r as OSErr
}
/// `PBGetEOFAsync` (trap `0xA411`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetEOFAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA411",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetEOFSync` (trap `0xA012`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetEOFSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetEOFSync")] fn PBSetEOFSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetEOFSync(pb);
    __r as OSErr
}
/// `PBSetEOFSync` (trap `0xA012`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetEOFSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA012",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetEOFAsync` (trap `0xA412`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetEOFAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetEOFAsync")] fn PBSetEOFAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetEOFAsync(pb);
    __r as OSErr
}
/// `PBSetEOFAsync` (trap `0xA412`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetEOFAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA412",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBFlushVolSync` (trap `0xA013`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBFlushVolSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBFlushVolSync")] fn PBFlushVolSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBFlushVolSync(pb);
    __r as OSErr
}
/// `PBFlushVolSync` (trap `0xA013`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBFlushVolSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA013",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBFlushVolAsync` (trap `0xA413`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBFlushVolAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBFlushVolAsync")] fn PBFlushVolAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBFlushVolAsync(pb);
    __r as OSErr
}
/// `PBFlushVolAsync` (trap `0xA413`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBFlushVolAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA413",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetVolSync` (trap `0xA014`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVolSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVolSync")] fn PBGetVolSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetVolSync(pb);
    __r as OSErr
}
/// `PBGetVolSync` (trap `0xA014`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVolSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA014",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetVolAsync` (trap `0xA414`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVolAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVolAsync")] fn PBGetVolAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetVolAsync(pb);
    __r as OSErr
}
/// `PBGetVolAsync` (trap `0xA414`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVolAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA414",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetVolSync` (trap `0xA214`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetVolSync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetVolSync")] fn PBHGetVolSync(pb: WDPBPtr) -> u32; }
    let __r = PBHGetVolSync(pb);
    __r as OSErr
}
/// `PBHGetVolSync` (trap `0xA214`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetVolSync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA214",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetVolAsync` (trap `0xA614`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetVolAsync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetVolAsync")] fn PBHGetVolAsync(pb: WDPBPtr) -> u32; }
    let __r = PBHGetVolAsync(pb);
    __r as OSErr
}
/// `PBHGetVolAsync` (trap `0xA614`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetVolAsync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA614",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetVolSync` (trap `0xA015`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetVolSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetVolSync")] fn PBSetVolSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetVolSync(pb);
    __r as OSErr
}
/// `PBSetVolSync` (trap `0xA015`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetVolSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA015",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetVolAsync` (trap `0xA415`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetVolAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetVolAsync")] fn PBSetVolAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetVolAsync(pb);
    __r as OSErr
}
/// `PBSetVolAsync` (trap `0xA415`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetVolAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA415",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetVolSync` (trap `0xA215`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetVolSync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetVolSync")] fn PBHSetVolSync(pb: WDPBPtr) -> u32; }
    let __r = PBHSetVolSync(pb);
    __r as OSErr
}
/// `PBHSetVolSync` (trap `0xA215`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetVolSync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA215",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetVolAsync` (trap `0xA615`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetVolAsync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetVolAsync")] fn PBHSetVolAsync(pb: WDPBPtr) -> u32; }
    let __r = PBHSetVolAsync(pb);
    __r as OSErr
}
/// `PBHSetVolAsync` (trap `0xA615`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetVolAsync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA615",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBEject` (trap `0xA017`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBEject(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBEject")] fn PBEject(pb: ParmBlkPtr) -> u32; }
    let __r = PBEject(pb);
    __r as OSErr
}
/// `PBEject` (trap `0xA017`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBEject(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA017",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetFPosSync` (trap `0xA018`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetFPosSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetFPosSync")] fn PBGetFPosSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetFPosSync(pb);
    __r as OSErr
}
/// `PBGetFPosSync` (trap `0xA018`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetFPosSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA018",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetFPosAsync` (trap `0xA418`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetFPosAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetFPosAsync")] fn PBGetFPosAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBGetFPosAsync(pb);
    __r as OSErr
}
/// `PBGetFPosAsync` (trap `0xA418`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetFPosAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA418",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOffLine` (trap `0xA035`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOffLine(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOffLine")] fn PBOffLine(pb: ParmBlkPtr) -> u32; }
    let __r = PBOffLine(pb);
    __r as OSErr
}
/// `PBOffLine` (trap `0xA035`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOffLine(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA035",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFLockSync` (trap `0xA041`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFLockSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFLockSync")] fn PBSetFLockSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFLockSync(pb);
    __r as OSErr
}
/// `PBSetFLockSync` (trap `0xA041`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFLockSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA041",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFLockAsync` (trap `0xA441`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFLockAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFLockAsync")] fn PBSetFLockAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFLockAsync(pb);
    __r as OSErr
}
/// `PBSetFLockAsync` (trap `0xA441`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFLockAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA441",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetFLockSync` (trap `0xA241`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetFLockSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetFLockSync")] fn PBHSetFLockSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHSetFLockSync(pb);
    __r as OSErr
}
/// `PBHSetFLockSync` (trap `0xA241`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetFLockSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA241",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetFLockAsync` (trap `0xA641`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetFLockAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetFLockAsync")] fn PBHSetFLockAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHSetFLockAsync(pb);
    __r as OSErr
}
/// `PBHSetFLockAsync` (trap `0xA641`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetFLockAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA641",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBRstFLockSync` (trap `0xA042`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBRstFLockSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBRstFLockSync")] fn PBRstFLockSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBRstFLockSync(pb);
    __r as OSErr
}
/// `PBRstFLockSync` (trap `0xA042`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBRstFLockSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA042",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBRstFLockAsync` (trap `0xA442`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBRstFLockAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBRstFLockAsync")] fn PBRstFLockAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBRstFLockAsync(pb);
    __r as OSErr
}
/// `PBRstFLockAsync` (trap `0xA442`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBRstFLockAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA442",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHRstFLockSync` (trap `0xA242`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHRstFLockSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHRstFLockSync")] fn PBHRstFLockSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHRstFLockSync(pb);
    __r as OSErr
}
/// `PBHRstFLockSync` (trap `0xA242`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHRstFLockSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA242",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHRstFLockAsync` (trap `0xA642`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHRstFLockAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHRstFLockAsync")] fn PBHRstFLockAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHRstFLockAsync(pb);
    __r as OSErr
}
/// `PBHRstFLockAsync` (trap `0xA642`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHRstFLockAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA642",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFVersSync` (trap `0xA043`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFVersSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFVersSync")] fn PBSetFVersSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFVersSync(pb);
    __r as OSErr
}
/// `PBSetFVersSync` (trap `0xA043`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFVersSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA043",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFVersAsync` (trap `0xA443`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFVersAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFVersAsync")] fn PBSetFVersAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFVersAsync(pb);
    __r as OSErr
}
/// `PBSetFVersAsync` (trap `0xA443`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFVersAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA443",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFPosSync` (trap `0xA044`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFPosSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFPosSync")] fn PBSetFPosSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFPosSync(pb);
    __r as OSErr
}
/// `PBSetFPosSync` (trap `0xA044`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFPosSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA044",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetFPosAsync` (trap `0xA444`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetFPosAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetFPosAsync")] fn PBSetFPosAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBSetFPosAsync(pb);
    __r as OSErr
}
/// `PBSetFPosAsync` (trap `0xA444`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetFPosAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA444",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBFlushFileSync` (trap `0xA045`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBFlushFileSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBFlushFileSync")] fn PBFlushFileSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBFlushFileSync(pb);
    __r as OSErr
}
/// `PBFlushFileSync` (trap `0xA045`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBFlushFileSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA045",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBFlushFileAsync` (trap `0xA445`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBFlushFileAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBFlushFileAsync")] fn PBFlushFileAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBFlushFileAsync(pb);
    __r as OSErr
}
/// `PBFlushFileAsync` (trap `0xA445`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBFlushFileAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA445",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenWDSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenWDSync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenWDSync")] fn PBOpenWDSync(pb: WDPBPtr) -> u32; }
    let __r = PBOpenWDSync(pb);
    __r as OSErr
}
/// `PBOpenWDSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenWDSync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenWDAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenWDAsync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenWDAsync")] fn PBOpenWDAsync(pb: WDPBPtr) -> u32; }
    let __r = PBOpenWDAsync(pb);
    __r as OSErr
}
/// `PBOpenWDAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenWDAsync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCloseWDSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseWDSync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseWDSync")] fn PBCloseWDSync(pb: WDPBPtr) -> u32; }
    let __r = PBCloseWDSync(pb);
    __r as OSErr
}
/// `PBCloseWDSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseWDSync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCloseWDAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseWDAsync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseWDAsync")] fn PBCloseWDAsync(pb: WDPBPtr) -> u32; }
    let __r = PBCloseWDAsync(pb);
    __r as OSErr
}
/// `PBCloseWDAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseWDAsync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCatMoveSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCatMoveSync(pb: CMovePBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCatMoveSync")] fn PBCatMoveSync(pb: CMovePBPtr) -> u32; }
    let __r = PBCatMoveSync(pb);
    __r as OSErr
}
/// `PBCatMoveSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCatMoveSync(pb: CMovePBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCatMoveAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCatMoveAsync(pb: CMovePBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCatMoveAsync")] fn PBCatMoveAsync(pb: CMovePBPtr) -> u32; }
    let __r = PBCatMoveAsync(pb);
    __r as OSErr
}
/// `PBCatMoveAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCatMoveAsync(pb: CMovePBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDirCreateSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDirCreateSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDirCreateSync")] fn PBDirCreateSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBDirCreateSync(pb);
    __r as OSErr
}
/// `PBDirCreateSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDirCreateSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDirCreateAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDirCreateAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDirCreateAsync")] fn PBDirCreateAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBDirCreateAsync(pb);
    __r as OSErr
}
/// `PBDirCreateAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDirCreateAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetWDInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetWDInfoSync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetWDInfoSync")] fn PBGetWDInfoSync(pb: WDPBPtr) -> u32; }
    let __r = PBGetWDInfoSync(pb);
    __r as OSErr
}
/// `PBGetWDInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetWDInfoSync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7007, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetWDInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetWDInfoAsync(pb: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetWDInfoAsync")] fn PBGetWDInfoAsync(pb: WDPBPtr) -> u32; }
    let __r = PBGetWDInfoAsync(pb);
    __r as OSErr
}
/// `PBGetWDInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetWDInfoAsync(pb: WDPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7007, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetFCBInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetFCBInfoSync(pb: FCBPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetFCBInfoSync")] fn PBGetFCBInfoSync(pb: FCBPBPtr) -> u32; }
    let __r = PBGetFCBInfoSync(pb);
    __r as OSErr
}
/// `PBGetFCBInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetFCBInfoSync(pb: FCBPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetFCBInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetFCBInfoAsync(pb: FCBPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetFCBInfoAsync")] fn PBGetFCBInfoAsync(pb: FCBPBPtr) -> u32; }
    let __r = PBGetFCBInfoAsync(pb);
    __r as OSErr
}
/// `PBGetFCBInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetFCBInfoAsync(pb: FCBPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetCatInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetCatInfoSync(pb: CInfoPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetCatInfoSync")] fn PBGetCatInfoSync(pb: CInfoPBPtr) -> u32; }
    let __r = PBGetCatInfoSync(pb);
    __r as OSErr
}
/// `PBGetCatInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetCatInfoSync(pb: CInfoPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7009, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetCatInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetCatInfoAsync(pb: CInfoPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetCatInfoAsync")] fn PBGetCatInfoAsync(pb: CInfoPBPtr) -> u32; }
    let __r = PBGetCatInfoAsync(pb);
    __r as OSErr
}
/// `PBGetCatInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetCatInfoAsync(pb: CInfoPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7009, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetCatInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetCatInfoSync(pb: CInfoPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetCatInfoSync")] fn PBSetCatInfoSync(pb: CInfoPBPtr) -> u32; }
    let __r = PBSetCatInfoSync(pb);
    __r as OSErr
}
/// `PBSetCatInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetCatInfoSync(pb: CInfoPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetCatInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetCatInfoAsync(pb: CInfoPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetCatInfoAsync")] fn PBSetCatInfoAsync(pb: CInfoPBPtr) -> u32; }
    let __r = PBSetCatInfoAsync(pb);
    __r as OSErr
}
/// `PBSetCatInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetCatInfoAsync(pb: CInfoPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetVInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetVInfoSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetVInfoSync")] fn PBSetVInfoSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBSetVInfoSync(pb);
    __r as OSErr
}
/// `PBSetVInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetVInfoSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetVInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetVInfoAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetVInfoAsync")] fn PBSetVInfoAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBSetVInfoAsync(pb);
    __r as OSErr
}
/// `PBSetVInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetVInfoAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBLockRangeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBLockRangeSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBLockRangeSync")] fn PBLockRangeSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBLockRangeSync(pb);
    __r as OSErr
}
/// `PBLockRangeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBLockRangeSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7010, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBLockRangeAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBLockRangeAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBLockRangeAsync")] fn PBLockRangeAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBLockRangeAsync(pb);
    __r as OSErr
}
/// `PBLockRangeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBLockRangeAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7010, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBUnlockRangeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBUnlockRangeSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBUnlockRangeSync")] fn PBUnlockRangeSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBUnlockRangeSync(pb);
    __r as OSErr
}
/// `PBUnlockRangeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBUnlockRangeSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7011, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBUnlockRangeAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBUnlockRangeAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBUnlockRangeAsync")] fn PBUnlockRangeAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBUnlockRangeAsync(pb);
    __r as OSErr
}
/// `PBUnlockRangeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBUnlockRangeAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7011, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCreateFileIDRefSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateFileIDRefSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateFileIDRefSync")] fn PBCreateFileIDRefSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCreateFileIDRefSync(pb);
    __r as OSErr
}
/// `PBCreateFileIDRefSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateFileIDRefSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7014, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCreateFileIDRefAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateFileIDRefAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateFileIDRefAsync")] fn PBCreateFileIDRefAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCreateFileIDRefAsync(pb);
    __r as OSErr
}
/// `PBCreateFileIDRefAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateFileIDRefAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7014, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDeleteFileIDRefSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDeleteFileIDRefSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteFileIDRefSync")] fn PBDeleteFileIDRefSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBDeleteFileIDRefSync(pb);
    __r as OSErr
}
/// `PBDeleteFileIDRefSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteFileIDRefSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7015, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDeleteFileIDRefAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDeleteFileIDRefAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteFileIDRefAsync")] fn PBDeleteFileIDRefAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBDeleteFileIDRefAsync(pb);
    __r as OSErr
}
/// `PBDeleteFileIDRefAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteFileIDRefAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7015, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBResolveFileIDRefSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBResolveFileIDRefSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBResolveFileIDRefSync")] fn PBResolveFileIDRefSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBResolveFileIDRefSync(pb);
    __r as OSErr
}
/// `PBResolveFileIDRefSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBResolveFileIDRefSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7016, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBResolveFileIDRefAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBResolveFileIDRefAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBResolveFileIDRefAsync")] fn PBResolveFileIDRefAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBResolveFileIDRefAsync(pb);
    __r as OSErr
}
/// `PBResolveFileIDRefAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBResolveFileIDRefAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7016, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBExchangeFilesSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBExchangeFilesSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBExchangeFilesSync")] fn PBExchangeFilesSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBExchangeFilesSync(pb);
    __r as OSErr
}
/// `PBExchangeFilesSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBExchangeFilesSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7017, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBExchangeFilesAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBExchangeFilesAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBExchangeFilesAsync")] fn PBExchangeFilesAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBExchangeFilesAsync(pb);
    __r as OSErr
}
/// `PBExchangeFilesAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBExchangeFilesAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7017, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCatSearchSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCatSearchSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCatSearchSync")] fn PBCatSearchSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCatSearchSync(pb);
    __r as OSErr
}
/// `PBCatSearchSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCatSearchSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7018, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBCatSearchAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCatSearchAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCatSearchAsync")] fn PBCatSearchAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBCatSearchAsync(pb);
    __r as OSErr
}
/// `PBCatSearchAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCatSearchAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7018, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenDFSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenDFSync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenDFSync")] fn PBOpenDFSync(pb: ParmBlkPtr) -> u32; }
    let __r = PBOpenDFSync(pb);
    __r as OSErr
}
/// `PBOpenDFSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenDFSync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701A, 0xA060",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenDFAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenDFAsync(pb: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenDFAsync")] fn PBOpenDFAsync(pb: ParmBlkPtr) -> u32; }
    let __r = PBOpenDFAsync(pb);
    __r as OSErr
}
/// `PBOpenDFAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenDFAsync(pb: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701A, 0xA460",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenDFSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenDFSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenDFSync")] fn PBHOpenDFSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenDFSync(pb);
    __r as OSErr
}
/// `PBHOpenDFSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenDFSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701A, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenDFAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenDFAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenDFAsync")] fn PBHOpenDFAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenDFAsync(pb);
    __r as OSErr
}
/// `PBHOpenDFAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenDFAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701A, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetVolParmsSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetVolParmsSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetVolParmsSync")] fn PBHGetVolParmsSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetVolParmsSync(pb);
    __r as OSErr
}
/// `PBHGetVolParmsSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetVolParmsSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7030, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetVolParmsAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetVolParmsAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetVolParmsAsync")] fn PBHGetVolParmsAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetVolParmsAsync(pb);
    __r as OSErr
}
/// `PBHGetVolParmsAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetVolParmsAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7030, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetLogInInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetLogInInfoSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetLogInInfoSync")] fn PBHGetLogInInfoSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetLogInInfoSync(pb);
    __r as OSErr
}
/// `PBHGetLogInInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetLogInInfoSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7031, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetLogInInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetLogInInfoAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetLogInInfoAsync")] fn PBHGetLogInInfoAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetLogInInfoAsync(pb);
    __r as OSErr
}
/// `PBHGetLogInInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetLogInInfoAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7031, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetDirAccessSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetDirAccessSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetDirAccessSync")] fn PBHGetDirAccessSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetDirAccessSync(pb);
    __r as OSErr
}
/// `PBHGetDirAccessSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetDirAccessSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7032, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHGetDirAccessAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHGetDirAccessAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHGetDirAccessAsync")] fn PBHGetDirAccessAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHGetDirAccessAsync(pb);
    __r as OSErr
}
/// `PBHGetDirAccessAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHGetDirAccessAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7032, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetDirAccessSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetDirAccessSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetDirAccessSync")] fn PBHSetDirAccessSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHSetDirAccessSync(pb);
    __r as OSErr
}
/// `PBHSetDirAccessSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetDirAccessSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7033, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHSetDirAccessAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHSetDirAccessAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHSetDirAccessAsync")] fn PBHSetDirAccessAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHSetDirAccessAsync(pb);
    __r as OSErr
}
/// `PBHSetDirAccessAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHSetDirAccessAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7033, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHMapIDSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHMapIDSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHMapIDSync")] fn PBHMapIDSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHMapIDSync(pb);
    __r as OSErr
}
/// `PBHMapIDSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHMapIDSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7034, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHMapIDAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHMapIDAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHMapIDAsync")] fn PBHMapIDAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHMapIDAsync(pb);
    __r as OSErr
}
/// `PBHMapIDAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHMapIDAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7034, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHMapNameSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHMapNameSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHMapNameSync")] fn PBHMapNameSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHMapNameSync(pb);
    __r as OSErr
}
/// `PBHMapNameSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHMapNameSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7035, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHMapNameAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHMapNameAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHMapNameAsync")] fn PBHMapNameAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHMapNameAsync(pb);
    __r as OSErr
}
/// `PBHMapNameAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHMapNameAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7035, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHCopyFileSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHCopyFileSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHCopyFileSync")] fn PBHCopyFileSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHCopyFileSync(pb);
    __r as OSErr
}
/// `PBHCopyFileSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHCopyFileSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7036, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHCopyFileAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHCopyFileAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHCopyFileAsync")] fn PBHCopyFileAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHCopyFileAsync(pb);
    __r as OSErr
}
/// `PBHCopyFileAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHCopyFileAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7036, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}
