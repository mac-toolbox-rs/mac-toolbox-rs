/// `NewControl` (trap `0xA954`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewControl(wst: WindowPtr, r: *const Rect, title: ConstStringPtr, vis: Boolean, value: INTEGER, min: INTEGER, max: INTEGER, procid: INTEGER, rc: LONGINT) -> ControlHandle {
    let __a: [u32; 9] = [wst as usize as u32, r as usize as u32, title as usize as u32, vis as u32, value as i32 as u32, min as i32 as u32, max as i32 as u32, procid as i32 as u32, rc as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0xA954",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ControlHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewControl` (trap `0xA9BE`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewControl")] pub fn GetNewControl(cid: INTEGER, wst: WindowPtr) -> ControlHandle;
}
/// `GetNewControl` (trap `0xA9BE`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewControl(cid: INTEGER, wst: WindowPtr) -> ControlHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9BE",
        "move.l (%sp)+, %d0",
        a0 = in(reg) cid as u16,
        a1 = in(reg) wst as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ControlHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeControl` (trap `0xA955`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeControl")] pub fn DisposeControl(c: ControlHandle);
}
/// `DisposeControl` (trap `0xA955`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeControl(c: ControlHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA955",
        a0 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KillControls` (trap `0xA956`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KillControls")] pub fn KillControls(w: WindowPtr);
}
/// `KillControls` (trap `0xA956`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn KillControls(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA956",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlReference` (trap `0xA95B`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlReference")] pub fn SetControlReference(c: ControlHandle, data: LONGINT);
}
/// `SetControlReference` (trap `0xA95B`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlReference(c: ControlHandle, data: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA95B",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) data as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlReference` (trap `0xA95A`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlReference")] pub fn GetControlReference(c: ControlHandle) -> LONGINT;
}
/// `GetControlReference` (trap `0xA95A`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlReference(c: ControlHandle) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA95A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlAction` (trap `0xA96B`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlAction")] pub fn SetControlAction(c: ControlHandle, a: ControlActionUPP);
}
/// `SetControlAction` (trap `0xA96B`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlAction(c: ControlHandle, a: ControlActionUPP) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA96B",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) a as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlAction` (trap `0xA96A`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlAction")] pub fn GetControlAction(c: ControlHandle) -> ControlActionUPP;
}
/// `GetControlAction` (trap `0xA96A`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlAction(c: ControlHandle) -> ControlActionUPP {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA96A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ControlActionUPP
}

/// `GetControlVariant` (trap `0xA809`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlVariant(c: ControlHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlVariant")] fn GetControlVariant(c: ControlHandle) -> u32; }
    let __r = GetControlVariant(c);
    __r as INTEGER
}
/// `GetControlVariant` (trap `0xA809`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlVariant(c: ControlHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA809",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `GetAuxiliaryControlRecord` (trap `0xAA44`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetAuxiliaryControlRecord(c: ControlHandle, acHndl: *mut AuxCtlHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetAuxiliaryControlRecord")] fn GetAuxiliaryControlRecord(c: ControlHandle, acHndl: *mut AuxCtlHandle) -> u32; }
    let __r = GetAuxiliaryControlRecord(c, acHndl);
    __r as Boolean
}
/// `GetAuxiliaryControlRecord` (trap `0xAA44`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetAuxiliaryControlRecord(c: ControlHandle, acHndl: *mut AuxCtlHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA44",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) acHndl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `FindControl` (trap `0xA96C`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindControl(p: Point, w: WindowPtr, cp: *mut ControlHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindControl")] fn FindControl(p: Point, w: WindowPtr, cp: *mut ControlHandle) -> u32; }
    let __r = FindControl(p, w, cp);
    __r as INTEGER
}
/// `FindControl` (trap `0xA96C`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindControl(p: Point, w: WindowPtr, cp: *mut ControlHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA96C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) p as u32,
        a1 = in(reg) w as usize as u32,
        a2 = in(reg) cp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TrackControl` (trap `0xA968`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TrackControl(c: ControlHandle, p: Point, a: ControlActionUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackControl")] fn TrackControl(c: ControlHandle, p: Point, a: ControlActionUPP) -> u32; }
    let __r = TrackControl(c, p, a);
    __r as INTEGER
}
/// `TrackControl` (trap `0xA968`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TrackControl(c: ControlHandle, p: Point, a: ControlActionUPP) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA968",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) p as u32,
        a2 = in(reg) a as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TestControl` (trap `0xA966`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TestControl(c: ControlHandle, p: Point) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TestControl")] fn TestControl(c: ControlHandle, p: Point) -> u32; }
    let __r = TestControl(c, p);
    __r as INTEGER
}
/// `TestControl` (trap `0xA966`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TestControl(c: ControlHandle, p: Point) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA966",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) p as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlValue` (trap `0xA963`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlValue")] pub fn SetControlValue(c: ControlHandle, v: INTEGER);
}
/// `SetControlValue` (trap `0xA963`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlValue(c: ControlHandle, v: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA963",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetControlValue` (trap `0xA960`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlValue(c: ControlHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlValue")] fn GetControlValue(c: ControlHandle) -> u32; }
    let __r = GetControlValue(c);
    __r as INTEGER
}
/// `GetControlValue` (trap `0xA960`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlValue(c: ControlHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA960",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlMinimum` (trap `0xA964`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlMinimum")] pub fn SetControlMinimum(c: ControlHandle, v: INTEGER);
}
/// `SetControlMinimum` (trap `0xA964`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlMinimum(c: ControlHandle, v: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA964",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetControlMinimum` (trap `0xA961`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlMinimum(c: ControlHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlMinimum")] fn GetControlMinimum(c: ControlHandle) -> u32; }
    let __r = GetControlMinimum(c);
    __r as INTEGER
}
/// `GetControlMinimum` (trap `0xA961`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlMinimum(c: ControlHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA961",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlMaximum` (trap `0xA965`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlMaximum")] pub fn SetControlMaximum(c: ControlHandle, v: INTEGER);
}
/// `SetControlMaximum` (trap `0xA965`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlMaximum(c: ControlHandle, v: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA965",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetControlMaximum` (trap `0xA962`), from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlMaximum(c: ControlHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlMaximum")] fn GetControlMaximum(c: ControlHandle) -> u32; }
    let __r = GetControlMaximum(c);
    __r as INTEGER
}
/// `GetControlMaximum` (trap `0xA962`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlMaximum(c: ControlHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA962",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveControl` (trap `0xA959`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveControl")] pub fn MoveControl(c: ControlHandle, h: INTEGER, v: INTEGER);
}
/// `MoveControl` (trap `0xA959`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoveControl(c: ControlHandle, h: INTEGER, v: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA959",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) h as u16,
        a2 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DragControl` (trap `0xA967`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragControl")] pub fn DragControl(c: ControlHandle, p: Point, limit: *const Rect, slop: *const Rect, axis: INTEGER);
}
/// `DragControl` (trap `0xA967`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragControl(c: ControlHandle, p: Point, limit: *const Rect, slop: *const Rect, axis: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0xA967",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) p as u32,
        a2 = in(reg) limit as usize as u32,
        a3 = in(reg) slop as usize as u32,
        a4 = in(reg) axis as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SizeControl` (trap `0xA95C`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SizeControl")] pub fn SizeControl(c: ControlHandle, width: INTEGER, height: INTEGER);
}
/// `SizeControl` (trap `0xA95C`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SizeControl(c: ControlHandle, width: INTEGER, height: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA95C",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) width as u16,
        a2 = in(reg) height as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlColor` (trap `0xAA43`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlColor")] pub fn SetControlColor(ctl: ControlHandle, ctab: CCTabHandle);
}
/// `SetControlColor` (trap `0xAA43`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlColor(ctl: ControlHandle, ctab: CCTabHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA43",
        a0 = in(reg) ctl as usize as u32,
        a1 = in(reg) ctab as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CreateRootControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateRootControl(inWindow: WindowRef, outControl: *mut ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateRootControl")] fn CreateRootControl(inWindow: WindowRef, outControl: *mut ControlRef) -> u32; }
    let __r = CreateRootControl(inWindow, outControl);
    __r as OSErr
}
/// `CreateRootControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CreateRootControl(inWindow: WindowRef, outControl: *mut ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7001, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) outControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetRootControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetRootControl(inWindow: WindowRef, outControl: *mut ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetRootControl")] fn GetRootControl(inWindow: WindowRef, outControl: *mut ControlRef) -> u32; }
    let __r = GetRootControl(inWindow, outControl);
    __r as OSErr
}
/// `GetRootControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetRootControl(inWindow: WindowRef, outControl: *mut ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7002, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) outControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `EmbedControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EmbedControl(inControl: ControlRef, inContainer: ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EmbedControl")] fn EmbedControl(inControl: ControlRef, inContainer: ControlRef) -> u32; }
    let __r = EmbedControl(inControl, inContainer);
    __r as OSErr
}
/// `EmbedControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EmbedControl(inControl: ControlRef, inContainer: ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7003, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inContainer as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AutoEmbedControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AutoEmbedControl(inControl: ControlRef, inWindow: WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AutoEmbedControl")] fn AutoEmbedControl(inControl: ControlRef, inWindow: WindowRef) -> u32; }
    let __r = AutoEmbedControl(inControl, inWindow);
    __r as OSErr
}
/// `AutoEmbedControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AutoEmbedControl(inControl: ControlRef, inWindow: WindowRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7004, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsControlActive`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsControlActive(inControl: ControlRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsControlActive")] fn IsControlActive(inControl: ControlRef) -> u32; }
    let __r = IsControlActive(inControl);
    __r as Boolean
}
/// `IsControlActive`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsControlActive(inControl: ControlRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7005, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `IsControlVisible`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsControlVisible(inControl: ControlRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsControlVisible")] fn IsControlVisible(inControl: ControlRef) -> u32; }
    let __r = IsControlVisible(inControl);
    __r as Boolean
}
/// `IsControlVisible`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsControlVisible(inControl: ControlRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7006, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `ActivateControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ActivateControl(inControl: ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ActivateControl")] fn ActivateControl(inControl: ControlRef) -> u32; }
    let __r = ActivateControl(inControl);
    __r as OSErr
}
/// `ActivateControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ActivateControl(inControl: ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7007, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeactivateControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeactivateControl(inControl: ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeactivateControl")] fn DeactivateControl(inControl: ControlRef) -> u32; }
    let __r = DeactivateControl(inControl);
    __r as OSErr
}
/// `DeactivateControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeactivateControl(inControl: ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7008, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FindControlUnderMouse`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindControlUnderMouse")] pub fn FindControlUnderMouse(inWhere: Point, inWindow: WindowRef, outPart: *mut SInt16) -> ControlRef;
}
/// `FindControlUnderMouse`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindControlUnderMouse(inWhere: Point, inWindow: WindowRef, outPart: *mut SInt16) -> ControlRef {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7009, 0xAA73",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inWhere as u32,
        a1 = in(reg) inWindow as usize as u32,
        a2 = in(reg) outPart as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ControlRef
}

/// `HandleControlClick`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HandleControlClick(inControl: ControlRef, inWhere: Point, inModifiers: EventModifiers, inAction: ControlActionUPP) -> ControlPartCode {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleControlClick")] fn HandleControlClick(inControl: ControlRef, inWhere: Point, inModifiers: EventModifiers, inAction: ControlActionUPP) -> u32; }
    let __r = HandleControlClick(inControl, inWhere, inModifiers, inAction);
    __r as ControlPartCode
}
/// `HandleControlClick`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HandleControlClick(inControl: ControlRef, inWhere: Point, inModifiers: EventModifiers, inAction: ControlActionUPP) -> ControlPartCode {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700A, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inWhere as u32,
        a2 = in(reg) inModifiers as u16,
        a3 = in(reg) inAction as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ControlPartCode
}

/// `HandleControlKey`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HandleControlKey(inControl: ControlRef, inKeyCode: SInt16, inCharCode: SInt16, inModifiers: EventModifiers) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleControlKey")] fn HandleControlKey(inControl: ControlRef, inKeyCode: SInt16, inCharCode: SInt16, inModifiers: EventModifiers) -> u32; }
    let __r = HandleControlKey(inControl, inKeyCode, inCharCode, inModifiers);
    __r as SInt16
}
/// `HandleControlKey`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HandleControlKey(inControl: ControlRef, inKeyCode: SInt16, inCharCode: SInt16, inModifiers: EventModifiers) -> SInt16 {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x700B, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inKeyCode as u16,
        a2 = in(reg) inCharCode as u16,
        a3 = in(reg) inModifiers as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IdleControls`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IdleControls")] pub fn IdleControls(inWindow: WindowRef);
}
/// `IdleControls`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IdleControls(inWindow: WindowRef) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x700C, 0xAA73",
        a0 = in(reg) inWindow as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetKeyboardFocus(inWindow: WindowRef, outControl: *mut ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetKeyboardFocus")] fn GetKeyboardFocus(inWindow: WindowRef, outControl: *mut ControlRef) -> u32; }
    let __r = GetKeyboardFocus(inWindow, outControl);
    __r as OSErr
}
/// `GetKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetKeyboardFocus(inWindow: WindowRef, outControl: *mut ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700D, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) outControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetKeyboardFocus(inWindow: WindowRef, inControl: ControlRef, inPart: ControlFocusPart) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetKeyboardFocus")] fn SetKeyboardFocus(inWindow: WindowRef, inControl: ControlRef, inPart: ControlFocusPart) -> u32; }
    let __r = SetKeyboardFocus(inWindow, inControl, inPart);
    __r as OSErr
}
/// `SetKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetKeyboardFocus(inWindow: WindowRef, inControl: ControlRef, inPart: ControlFocusPart) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x700E, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) inControl as usize as u32,
        a2 = in(reg) inPart as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AdvanceKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AdvanceKeyboardFocus(inWindow: WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AdvanceKeyboardFocus")] fn AdvanceKeyboardFocus(inWindow: WindowRef) -> u32; }
    let __r = AdvanceKeyboardFocus(inWindow);
    __r as OSErr
}
/// `AdvanceKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AdvanceKeyboardFocus(inWindow: WindowRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700F, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReverseKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReverseKeyboardFocus(inWindow: WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReverseKeyboardFocus")] fn ReverseKeyboardFocus(inWindow: WindowRef) -> u32; }
    let __r = ReverseKeyboardFocus(inWindow);
    __r as OSErr
}
/// `ReverseKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReverseKeyboardFocus(inWindow: WindowRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7010, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetControlFeatures`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlFeatures(inControl: ControlRef, outFeatures: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlFeatures")] fn GetControlFeatures(inControl: ControlRef, outFeatures: *mut UInt32) -> u32; }
    let __r = GetControlFeatures(inControl, outFeatures);
    __r as OSErr
}
/// `GetControlFeatures`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlFeatures(inControl: ControlRef, outFeatures: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7011, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) outFeatures as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetControlData`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetControlData(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, inSize: Size, inData: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlData")] fn SetControlData(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, inSize: Size, inData: Ptr) -> u32; }
    let __r = SetControlData(inControl, inPart, inTagName, inSize, inData);
    __r as OSErr
}
/// `SetControlData`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlData(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, inSize: Size, inData: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7012, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inPart as u16,
        a2 = in(reg) inTagName as u32,
        a3 = in(reg) inSize as u32,
        a4 = in(reg) inData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetControlData`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlData(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, inBufferSize: Size, inBuffer: Ptr, outActualSize: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlData")] fn GetControlData(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, inBufferSize: Size, inBuffer: Ptr, outActualSize: *mut Size) -> u32; }
    let __r = GetControlData(inControl, inPart, inTagName, inBufferSize, inBuffer, outActualSize);
    __r as OSErr
}
/// `GetControlData`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlData(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, inBufferSize: Size, inBuffer: Ptr, outActualSize: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7013, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inPart as u16,
        a2 = in(reg) inTagName as u32,
        a3 = in(reg) inBufferSize as u32,
        a4 = in(reg) inBuffer as usize as u32,
        a5 = in(reg) outActualSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetControlDataSize`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetControlDataSize(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, outMaxSize: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlDataSize")] fn GetControlDataSize(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, outMaxSize: *mut Size) -> u32; }
    let __r = GetControlDataSize(inControl, inPart, inTagName, outMaxSize);
    __r as OSErr
}
/// `GetControlDataSize`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlDataSize(inControl: ControlRef, inPart: ControlPartCode, inTagName: ResType, outMaxSize: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7014, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inPart as u16,
        a2 = in(reg) inTagName as u32,
        a3 = in(reg) outMaxSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSuperControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSuperControl(inControl: ControlRef, outParent: *mut ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSuperControl")] fn GetSuperControl(inControl: ControlRef, outParent: *mut ControlRef) -> u32; }
    let __r = GetSuperControl(inControl, outParent);
    __r as OSErr
}
/// `GetSuperControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSuperControl(inControl: ControlRef, outParent: *mut ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7015, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) outParent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CountSubControls`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountSubControls(inControl: ControlRef, outNumChildren: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountSubControls")] fn CountSubControls(inControl: ControlRef, outNumChildren: *mut UInt16) -> u32; }
    let __r = CountSubControls(inControl, outNumChildren);
    __r as OSErr
}
/// `CountSubControls`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountSubControls(inControl: ControlRef, outNumChildren: *mut UInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7016, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) outNumChildren as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIndexedSubControl`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndexedSubControl(inControl: ControlRef, inIndex: UInt16, outSubControl: *mut ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndexedSubControl")] fn GetIndexedSubControl(inControl: ControlRef, inIndex: UInt16, outSubControl: *mut ControlRef) -> u32; }
    let __r = GetIndexedSubControl(inControl, inIndex, outSubControl);
    __r as OSErr
}
/// `GetIndexedSubControl`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndexedSubControl(inControl: ControlRef, inIndex: UInt16, outSubControl: *mut ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7017, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inIndex as u16,
        a2 = in(reg) outSubControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawControlInCurrentPort`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawControlInCurrentPort")] pub fn DrawControlInCurrentPort(inControl: ControlRef);
}
/// `DrawControlInCurrentPort`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawControlInCurrentPort(inControl: ControlRef) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7018, 0xAA73",
        a0 = in(reg) inControl as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `ClearKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ClearKeyboardFocus(inWindow: WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClearKeyboardFocus")] fn ClearKeyboardFocus(inWindow: WindowRef) -> u32; }
    let __r = ClearKeyboardFocus(inWindow);
    __r as OSErr
}
/// `ClearKeyboardFocus`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClearKeyboardFocus(inWindow: WindowRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7019, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetControlSupervisor`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetControlSupervisor(inControl: ControlRef, inBoss: ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlSupervisor")] fn SetControlSupervisor(inControl: ControlRef, inBoss: ControlRef) -> u32; }
    let __r = SetControlSupervisor(inControl, inBoss);
    __r as OSErr
}
/// `SetControlSupervisor`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlSupervisor(inControl: ControlRef, inBoss: ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701A, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inBoss as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetBestControlRect`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetBestControlRect(inControl: ControlRef, outRect: *mut Rect, outBaseLineOffset: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBestControlRect")] fn GetBestControlRect(inControl: ControlRef, outRect: *mut Rect, outBaseLineOffset: *mut SInt16) -> u32; }
    let __r = GetBestControlRect(inControl, outRect, outBaseLineOffset);
    __r as OSErr
}
/// `GetBestControlRect`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetBestControlRect(inControl: ControlRef, outRect: *mut Rect, outBaseLineOffset: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701B, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) outRect as usize as u32,
        a2 = in(reg) outBaseLineOffset as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetControlFontStyle`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetControlFontStyle(inControl: ControlRef, inStyle: *const ControlFontStyleRec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlFontStyle")] fn SetControlFontStyle(inControl: ControlRef, inStyle: *const ControlFontStyleRec) -> u32; }
    let __r = SetControlFontStyle(inControl, inStyle);
    __r as OSErr
}
/// `SetControlFontStyle`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlFontStyle(inControl: ControlRef, inStyle: *const ControlFontStyleRec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701C, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inStyle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetUpControlBackground`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetUpControlBackground(inControl: ControlRef, inDepth: SInt16, inIsColorDevice: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetUpControlBackground")] fn SetUpControlBackground(inControl: ControlRef, inDepth: SInt16, inIsColorDevice: Boolean) -> u32; }
    let __r = SetUpControlBackground(inControl, inDepth, inIsColorDevice);
    __r as OSErr
}
/// `SetUpControlBackground`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetUpControlBackground(inControl: ControlRef, inDepth: SInt16, inIsColorDevice: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x701D, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inDepth as u16,
        a2 = in(reg_data) inIsColorDevice as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetControlVisibility`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetControlVisibility(inControl: ControlRef, inIsVisible: Boolean, inDoDraw: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlVisibility")] fn SetControlVisibility(inControl: ControlRef, inIsVisible: Boolean, inDoDraw: Boolean) -> u32; }
    let __r = SetControlVisibility(inControl, inIsVisible, inDoDraw);
    __r as OSErr
}
/// `SetControlVisibility`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlVisibility(inControl: ControlRef, inIsVisible: Boolean, inDoDraw: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x701E, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg_data) inIsVisible as u8,
        a2 = in(reg_data) inDoDraw as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SendControlMessage`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SendControlMessage")] pub fn SendControlMessage(inControl: ControlRef, inMessage: SInt16, inParam: *mut c_void) -> SInt32;
}
/// `SendControlMessage`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SendControlMessage(inControl: ControlRef, inMessage: SInt16, inParam: *mut c_void) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0xFFFE, 0xAA73",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inControl as usize as u32,
        a1 = in(reg) inMessage as u16,
        a2 = in(reg) inParam as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

/// `DumpControlHierarchy`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DumpControlHierarchy(inWindow: WindowRef, inDumpFile: *const FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DumpControlHierarchy")] fn DumpControlHierarchy(inWindow: WindowRef, inDumpFile: *const FSSpec) -> u32; }
    let __r = DumpControlHierarchy(inWindow, inDumpFile);
    __r as OSErr
}
/// `DumpControlHierarchy`, from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DumpControlHierarchy(inWindow: WindowRef, inDumpFile: *const FSSpec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0xFFFF, 0xAA73",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) inDumpFile as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControl32BitValue`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControl32BitValue")] pub fn GetControl32BitValue(theControl: ControlRef) -> SInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControl32BitValue`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControl32BitValue")] pub fn SetControl32BitValue(theControl: ControlRef, newValue: SInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControl32BitMaximum`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControl32BitMaximum")] pub fn GetControl32BitMaximum(theControl: ControlRef) -> SInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControl32BitMaximum`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControl32BitMaximum")] pub fn SetControl32BitMaximum(theControl: ControlRef, newMaximum: SInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControl32BitMinimum`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControl32BitMinimum")] pub fn GetControl32BitMinimum(theControl: ControlRef) -> SInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControl32BitMinimum`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControl32BitMinimum")] pub fn SetControl32BitMinimum(theControl: ControlRef, newMinimum: SInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlViewSize`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlViewSize")] pub fn GetControlViewSize(theControl: ControlRef) -> SInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlViewSize`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlViewSize")] pub fn SetControlViewSize(theControl: ControlRef, newViewSize: SInt32);
}

/// `IsValidControlHandle`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsValidControlHandle(theControl: ControlRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsValidControlHandle")] fn IsValidControlHandle(theControl: ControlRef) -> u32; }
    let __r = IsValidControlHandle(theControl);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlID`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlID")] pub fn SetControlID(inControl: ControlRef, inID: *const ControlID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlID`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlID")] pub fn GetControlID(inControl: ControlRef, outID: *mut ControlID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlByID`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlByID")] pub fn GetControlByID(inWindow: WindowRef, inID: *const ControlID, outControl: *mut ControlRef) -> OSStatus;
}

/// `SetUpControlTextColor`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetUpControlTextColor(inControl: ControlRef, inDepth: SInt16, inIsColorDevice: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetUpControlTextColor")] fn SetUpControlTextColor(inControl: ControlRef, inDepth: SInt16, inIsColorDevice: Boolean) -> u32; }
    let __r = SetUpControlTextColor(inControl, inDepth, inIsColorDevice);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlRegion`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlRegion")] pub fn GetControlRegion(inControl: ControlRef, inPart: ControlPartCode, outRegion: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlColorProc`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlColorProc")] pub fn SetControlColorProc(inControl: ControlRef, inProc: ControlColorUPP) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlProperty`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlProperty")] pub fn GetControlProperty(control: ControlRef, propertyCreator: OSType, propertyTag: OSType, bufferSize: UInt32, actualSize: *mut UInt32, propertyBuffer: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlPropertySize`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlPropertySize")] pub fn GetControlPropertySize(control: ControlRef, propertyCreator: OSType, propertyTag: OSType, size: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlProperty`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlProperty")] pub fn SetControlProperty(control: ControlRef, propertyCreator: OSType, propertyTag: OSType, propertySize: UInt32, propertyData: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveControlProperty`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveControlProperty")] pub fn RemoveControlProperty(control: ControlRef, propertyCreator: OSType, propertyTag: OSType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlClickActivation`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlClickActivation")] pub fn GetControlClickActivation(inControl: ControlRef, inWhere: Point, inModifiers: EventModifiers, outResult: *mut ClickActivationResult) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HandleControlContextualMenuClick`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleControlContextualMenuClick")] pub fn HandleControlContextualMenuClick(inControl: ControlRef, inWhere: Point, menuDisplayed: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HandleControlSetCursor`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleControlSetCursor")] pub fn HandleControlSetCursor(control: ControlRef, localPoint: Point, modifiers: EventModifiers, cursorWasSet: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HandleControlDragTracking`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleControlDragTracking")] pub fn HandleControlDragTracking(inControl: ControlRef, inMessage: DragTrackingMessage, inDrag: DragReference, outLikesDrag: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HandleControlDragReceive`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleControlDragReceive")] pub fn HandleControlDragReceive(inControl: ControlRef, inDrag: DragReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlDragTrackingEnabled`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlDragTrackingEnabled")] pub fn SetControlDragTrackingEnabled(theControl: ControlRef, tracks: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IsControlDragTrackingEnabled`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsControlDragTrackingEnabled")] pub fn IsControlDragTrackingEnabled(theControl: ControlRef, tracks: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetAutomaticControlDragTrackingEnabledForWindow`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetAutomaticControlDragTrackingEnabledForWindow")] pub fn SetAutomaticControlDragTrackingEnabledForWindow(theWindow: WindowRef, tracks: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IsAutomaticControlDragTrackingEnabledForWindow`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsAutomaticControlDragTrackingEnabledForWindow")] pub fn IsAutomaticControlDragTrackingEnabledForWindow(theWindow: WindowRef, tracks: *mut Boolean) -> OSStatus;
}

/// `GetBevelButtonMenuValue`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetBevelButtonMenuValue(inButton: ControlRef, outValue: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBevelButtonMenuValue")] fn GetBevelButtonMenuValue(inButton: ControlRef, outValue: *mut SInt16) -> u32; }
    let __r = GetBevelButtonMenuValue(inButton, outValue);
    __r as OSErr
}
/// `GetBevelButtonMenuValue`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetBevelButtonMenuValue(inButton: ControlRef, outValue: *mut SInt16) -> OSErr {
    extern "C" { fn __mtb_GetBevelButtonMenuValue(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetBevelButtonMenuValue(inButton as usize as u32, outValue as usize as u32);
    (__r as u16) as OSErr
}

/// `SetBevelButtonMenuValue`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetBevelButtonMenuValue(inButton: ControlRef, inValue: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBevelButtonMenuValue")] fn SetBevelButtonMenuValue(inButton: ControlRef, inValue: SInt16) -> u32; }
    let __r = SetBevelButtonMenuValue(inButton, inValue);
    __r as OSErr
}
/// `SetBevelButtonMenuValue`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetBevelButtonMenuValue(inButton: ControlRef, inValue: SInt16) -> OSErr {
    extern "C" { fn __mtb_SetBevelButtonMenuValue(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetBevelButtonMenuValue(inButton as usize as u32, inValue as i32 as u32);
    (__r as u16) as OSErr
}

/// `GetBevelButtonMenuHandle`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetBevelButtonMenuHandle(inButton: ControlRef, outHandle: *mut MenuHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBevelButtonMenuHandle")] fn GetBevelButtonMenuHandle(inButton: ControlRef, outHandle: *mut MenuHandle) -> u32; }
    let __r = GetBevelButtonMenuHandle(inButton, outHandle);
    __r as OSErr
}
/// `GetBevelButtonMenuHandle`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetBevelButtonMenuHandle(inButton: ControlRef, outHandle: *mut MenuHandle) -> OSErr {
    extern "C" { fn __mtb_GetBevelButtonMenuHandle(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetBevelButtonMenuHandle(inButton as usize as u32, outHandle as usize as u32);
    (__r as u16) as OSErr
}

/// `GetBevelButtonContentInfo`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetBevelButtonContentInfo(inButton: ControlRef, outContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBevelButtonContentInfo")] fn GetBevelButtonContentInfo(inButton: ControlRef, outContent: ControlButtonContentInfoPtr) -> u32; }
    let __r = GetBevelButtonContentInfo(inButton, outContent);
    __r as OSErr
}
/// `GetBevelButtonContentInfo`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetBevelButtonContentInfo(inButton: ControlRef, outContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { fn __mtb_GetBevelButtonContentInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetBevelButtonContentInfo(inButton as usize as u32, outContent as usize as u32);
    (__r as u16) as OSErr
}

/// `SetBevelButtonContentInfo`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetBevelButtonContentInfo(inButton: ControlRef, inContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBevelButtonContentInfo")] fn SetBevelButtonContentInfo(inButton: ControlRef, inContent: ControlButtonContentInfoPtr) -> u32; }
    let __r = SetBevelButtonContentInfo(inButton, inContent);
    __r as OSErr
}
/// `SetBevelButtonContentInfo`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetBevelButtonContentInfo(inButton: ControlRef, inContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { fn __mtb_SetBevelButtonContentInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetBevelButtonContentInfo(inButton as usize as u32, inContent as usize as u32);
    (__r as u16) as OSErr
}

/// `SetBevelButtonTransform`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetBevelButtonTransform(inButton: ControlRef, transform: IconTransformType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBevelButtonTransform")] fn SetBevelButtonTransform(inButton: ControlRef, transform: IconTransformType) -> u32; }
    let __r = SetBevelButtonTransform(inButton, transform);
    __r as OSErr
}
/// `SetBevelButtonTransform`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetBevelButtonTransform(inButton: ControlRef, transform: IconTransformType) -> OSErr {
    extern "C" { fn __mtb_SetBevelButtonTransform(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetBevelButtonTransform(inButton as usize as u32, transform as i32 as u32);
    (__r as u16) as OSErr
}

/// `SetBevelButtonGraphicAlignment`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetBevelButtonGraphicAlignment(inButton: ControlRef, inAlign: ControlButtonGraphicAlignment, inHOffset: SInt16, inVOffset: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBevelButtonGraphicAlignment")] fn SetBevelButtonGraphicAlignment(inButton: ControlRef, inAlign: ControlButtonGraphicAlignment, inHOffset: SInt16, inVOffset: SInt16) -> u32; }
    let __r = SetBevelButtonGraphicAlignment(inButton, inAlign, inHOffset, inVOffset);
    __r as OSErr
}
/// `SetBevelButtonGraphicAlignment`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetBevelButtonGraphicAlignment(inButton: ControlRef, inAlign: ControlButtonGraphicAlignment, inHOffset: SInt16, inVOffset: SInt16) -> OSErr {
    extern "C" { fn __mtb_SetBevelButtonGraphicAlignment(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_SetBevelButtonGraphicAlignment(inButton as usize as u32, inAlign as i32 as u32, inHOffset as i32 as u32, inVOffset as i32 as u32);
    (__r as u16) as OSErr
}

/// `SetBevelButtonTextAlignment`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetBevelButtonTextAlignment(inButton: ControlRef, inAlign: ControlButtonTextAlignment, inHOffset: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBevelButtonTextAlignment")] fn SetBevelButtonTextAlignment(inButton: ControlRef, inAlign: ControlButtonTextAlignment, inHOffset: SInt16) -> u32; }
    let __r = SetBevelButtonTextAlignment(inButton, inAlign, inHOffset);
    __r as OSErr
}
/// `SetBevelButtonTextAlignment`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetBevelButtonTextAlignment(inButton: ControlRef, inAlign: ControlButtonTextAlignment, inHOffset: SInt16) -> OSErr {
    extern "C" { fn __mtb_SetBevelButtonTextAlignment(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_SetBevelButtonTextAlignment(inButton as usize as u32, inAlign as i32 as u32, inHOffset as i32 as u32);
    (__r as u16) as OSErr
}

/// `SetBevelButtonTextPlacement`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetBevelButtonTextPlacement(inButton: ControlRef, inWhere: ControlButtonTextPlacement) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBevelButtonTextPlacement")] fn SetBevelButtonTextPlacement(inButton: ControlRef, inWhere: ControlButtonTextPlacement) -> u32; }
    let __r = SetBevelButtonTextPlacement(inButton, inWhere);
    __r as OSErr
}
/// `SetBevelButtonTextPlacement`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetBevelButtonTextPlacement(inButton: ControlRef, inWhere: ControlButtonTextPlacement) -> OSErr {
    extern "C" { fn __mtb_SetBevelButtonTextPlacement(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetBevelButtonTextPlacement(inButton as usize as u32, inWhere as i32 as u32);
    (__r as u16) as OSErr
}

/// `GetImageWellContentInfo`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetImageWellContentInfo(inButton: ControlRef, outContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetImageWellContentInfo")] fn GetImageWellContentInfo(inButton: ControlRef, outContent: ControlButtonContentInfoPtr) -> u32; }
    let __r = GetImageWellContentInfo(inButton, outContent);
    __r as OSErr
}
/// `GetImageWellContentInfo`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetImageWellContentInfo(inButton: ControlRef, outContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { fn __mtb_GetImageWellContentInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetImageWellContentInfo(inButton as usize as u32, outContent as usize as u32);
    (__r as u16) as OSErr
}

/// `SetImageWellContentInfo`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetImageWellContentInfo(inButton: ControlRef, inContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetImageWellContentInfo")] fn SetImageWellContentInfo(inButton: ControlRef, inContent: ControlButtonContentInfoPtr) -> u32; }
    let __r = SetImageWellContentInfo(inButton, inContent);
    __r as OSErr
}
/// `SetImageWellContentInfo`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetImageWellContentInfo(inButton: ControlRef, inContent: ControlButtonContentInfoPtr) -> OSErr {
    extern "C" { fn __mtb_SetImageWellContentInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetImageWellContentInfo(inButton as usize as u32, inContent as usize as u32);
    (__r as u16) as OSErr
}

/// `SetImageWellTransform`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetImageWellTransform(inButton: ControlRef, inTransform: IconTransformType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetImageWellTransform")] fn SetImageWellTransform(inButton: ControlRef, inTransform: IconTransformType) -> u32; }
    let __r = SetImageWellTransform(inButton, inTransform);
    __r as OSErr
}
/// `SetImageWellTransform`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetImageWellTransform(inButton: ControlRef, inTransform: IconTransformType) -> OSErr {
    extern "C" { fn __mtb_SetImageWellTransform(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetImageWellTransform(inButton as usize as u32, inTransform as i32 as u32);
    (__r as u16) as OSErr
}

/// `GetTabContentRect`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTabContentRect(inTabControl: ControlRef, outContentRect: *mut Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTabContentRect")] fn GetTabContentRect(inTabControl: ControlRef, outContentRect: *mut Rect) -> u32; }
    let __r = GetTabContentRect(inTabControl, outContentRect);
    __r as OSErr
}
/// `GetTabContentRect`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetTabContentRect(inTabControl: ControlRef, outContentRect: *mut Rect) -> OSErr {
    extern "C" { fn __mtb_GetTabContentRect(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetTabContentRect(inTabControl as usize as u32, outContentRect as usize as u32);
    (__r as u16) as OSErr
}

/// `SetTabEnabled`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTabEnabled(inTabControl: ControlRef, inTabToHilite: SInt16, inEnabled: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTabEnabled")] fn SetTabEnabled(inTabControl: ControlRef, inTabToHilite: SInt16, inEnabled: Boolean) -> u32; }
    let __r = SetTabEnabled(inTabControl, inTabToHilite, inEnabled);
    __r as OSErr
}
/// `SetTabEnabled`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetTabEnabled(inTabControl: ControlRef, inTabToHilite: SInt16, inEnabled: Boolean) -> OSErr {
    extern "C" { fn __mtb_SetTabEnabled(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_SetTabEnabled(inTabControl as usize as u32, inTabToHilite as i32 as u32, inEnabled as u32);
    (__r as u16) as OSErr
}

/// `SetDisclosureTriangleLastValue`, from the SDK's `ControlMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDisclosureTriangleLastValue(inTabControl: ControlRef, inValue: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDisclosureTriangleLastValue")] fn SetDisclosureTriangleLastValue(inTabControl: ControlRef, inValue: SInt16) -> u32; }
    let __r = SetDisclosureTriangleLastValue(inTabControl, inValue);
    __r as OSErr
}
/// `SetDisclosureTriangleLastValue`, from the SDK's `ControlMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetDisclosureTriangleLastValue(inTabControl: ControlRef, inValue: SInt16) -> OSErr {
    extern "C" { fn __mtb_SetDisclosureTriangleLastValue(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SetDisclosureTriangleLastValue(inTabControl as usize as u32, inValue as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvokeControlColorUPP`, from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvokeControlColorUPP")] pub fn InvokeControlColorUPP(inControl: ControlRef, inMessage: SInt16, inDrawDepth: SInt16, inDrawInColor: Boolean, userUPP: ControlColorUPP) -> OSStatus;
}

/// `SBIsControlStripVisible`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBIsControlStripVisible() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBIsControlStripVisible")] fn SBIsControlStripVisible() -> u32; }
    let __r = SBIsControlStripVisible();
    __r as Boolean
}
/// `SBIsControlStripVisible`, from the SDK's `ControlStrip`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SBIsControlStripVisible() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7000, 0xAAF2",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SBShowHideControlStrip`, from the SDK's `ControlStrip`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBShowHideControlStrip")] pub fn SBShowHideControlStrip(showIt: Boolean);
}
/// `SBShowHideControlStrip`, from the SDK's `ControlStrip`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SBShowHideControlStrip(showIt: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0x303C, 0x0101, 0xAAF2",
        a0 = in(reg_data) showIt as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SBSafeToAccessStartupDisk`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBSafeToAccessStartupDisk() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBSafeToAccessStartupDisk")] fn SBSafeToAccessStartupDisk() -> u32; }
    let __r = SBSafeToAccessStartupDisk();
    __r as Boolean
}

/// `SBOpenModuleResourceFile`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBOpenModuleResourceFile(fileCreator: OSType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBOpenModuleResourceFile")] fn SBOpenModuleResourceFile(fileCreator: OSType) -> u32; }
    let __r = SBOpenModuleResourceFile(fileCreator);
    __r as INTEGER
}

/// `SBLoadPreferences`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBLoadPreferences(prefsResourceName: ConstStr255Param, preferences: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBLoadPreferences")] fn SBLoadPreferences(prefsResourceName: ConstStr255Param, preferences: *mut Handle) -> u32; }
    let __r = SBLoadPreferences(prefsResourceName, preferences);
    __r as OSErr
}

/// `SBSavePreferences`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBSavePreferences(prefsResourceName: ConstStr255Param, preferences: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBSavePreferences")] fn SBSavePreferences(prefsResourceName: ConstStr255Param, preferences: Handle) -> u32; }
    let __r = SBSavePreferences(prefsResourceName, preferences);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SBGetDetachedIndString`, from the SDK's `ControlStrip`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBGetDetachedIndString")] pub fn SBGetDetachedIndString(theString: StringPtr, stringList: Handle, whichString: INTEGER);
}

/// `SBGetDetachIconSuite`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBGetDetachIconSuite(theIconSuite: *mut Handle, theResID: INTEGER, selector: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBGetDetachIconSuite")] fn SBGetDetachIconSuite(theIconSuite: *mut Handle, theResID: INTEGER, selector: u32) -> u32; }
    let __r = SBGetDetachIconSuite(theIconSuite, theResID, selector);
    __r as OSErr
}

/// `SBTrackPopupMenu`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBTrackPopupMenu(moduleRect: *const Rect, theMenu: MenuHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBTrackPopupMenu")] fn SBTrackPopupMenu(moduleRect: *const Rect, theMenu: MenuHandle) -> u32; }
    let __r = SBTrackPopupMenu(moduleRect, theMenu);
    __r as INTEGER
}

/// `SBTrackSlider`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBTrackSlider(moduleRect: *const Rect, ticksOnSlider: INTEGER, initialValue: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBTrackSlider")] fn SBTrackSlider(moduleRect: *const Rect, ticksOnSlider: INTEGER, initialValue: INTEGER) -> u32; }
    let __r = SBTrackSlider(moduleRect, ticksOnSlider, initialValue);
    __r as INTEGER
}

/// `SBShowHelpString`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBShowHelpString(moduleRect: *const Rect, helpString: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBShowHelpString")] fn SBShowHelpString(moduleRect: *const Rect, helpString: StringPtr) -> u32; }
    let __r = SBShowHelpString(moduleRect, helpString);
    __r as OSErr
}

/// `SBGetBarGraphWidth`, from the SDK's `ControlStrip`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SBGetBarGraphWidth(barCount: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBGetBarGraphWidth")] fn SBGetBarGraphWidth(barCount: INTEGER) -> u32; }
    let __r = SBGetBarGraphWidth(barCount);
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SBDrawBarGraph`, from the SDK's `ControlStrip`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBDrawBarGraph")] pub fn SBDrawBarGraph(level: INTEGER, barCount: INTEGER, direction: INTEGER, barGraphTopLeft: Point);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SBModalDialogInContext`, from the SDK's `ControlStrip`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SBModalDialogInContext")] pub fn SBModalDialogInContext(filterProc: ModalFilterUPP, itemHit: *mut INTEGER);
}

/// `CrsrDevMove`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevMove(ourDevice: CursorDevicePtr, deltaX: i32, deltaY: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevMove")] fn CrsrDevMove(ourDevice: CursorDevicePtr, deltaX: i32, deltaY: i32) -> u32; }
    let __r = CrsrDevMove(ourDevice, deltaX, deltaY);
    __r as OSErr
}
/// `CrsrDevMove`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevMove(ourDevice: CursorDevicePtr, deltaX: i32, deltaY: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7000, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) deltaX as u32,
        a2 = in(reg) deltaY as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevMoveTo`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevMoveTo(ourDevice: CursorDevicePtr, absX: i32, absY: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevMoveTo")] fn CrsrDevMoveTo(ourDevice: CursorDevicePtr, absX: i32, absY: i32) -> u32; }
    let __r = CrsrDevMoveTo(ourDevice, absX, absY);
    __r as OSErr
}
/// `CrsrDevMoveTo`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevMoveTo(ourDevice: CursorDevicePtr, absX: i32, absY: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7001, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) absX as u32,
        a2 = in(reg) absY as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevFlush`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevFlush(ourDevice: CursorDevicePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevFlush")] fn CrsrDevFlush(ourDevice: CursorDevicePtr) -> u32; }
    let __r = CrsrDevFlush(ourDevice);
    __r as OSErr
}
/// `CrsrDevFlush`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevFlush(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevButtons`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevButtons(ourDevice: CursorDevicePtr, buttons: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevButtons")] fn CrsrDevButtons(ourDevice: CursorDevicePtr, buttons: INTEGER) -> u32; }
    let __r = CrsrDevButtons(ourDevice, buttons);
    __r as OSErr
}
/// `CrsrDevButtons`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevButtons(ourDevice: CursorDevicePtr, buttons: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7003, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) buttons as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevButtonDown`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevButtonDown(ourDevice: CursorDevicePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevButtonDown")] fn CrsrDevButtonDown(ourDevice: CursorDevicePtr) -> u32; }
    let __r = CrsrDevButtonDown(ourDevice);
    __r as OSErr
}
/// `CrsrDevButtonDown`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevButtonDown(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7004, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevButtonUp`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevButtonUp(ourDevice: CursorDevicePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevButtonUp")] fn CrsrDevButtonUp(ourDevice: CursorDevicePtr) -> u32; }
    let __r = CrsrDevButtonUp(ourDevice);
    __r as OSErr
}
/// `CrsrDevButtonUp`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevButtonUp(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7005, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevButtonOp`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevButtonOp(ourDevice: CursorDevicePtr, buttonNumber: INTEGER, opcode: ButtonOpcode, data: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevButtonOp")] fn CrsrDevButtonOp(ourDevice: CursorDevicePtr, buttonNumber: INTEGER, opcode: ButtonOpcode, data: i32) -> u32; }
    let __r = CrsrDevButtonOp(ourDevice, buttonNumber, opcode, data);
    __r as OSErr
}
/// `CrsrDevButtonOp`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevButtonOp(ourDevice: CursorDevicePtr, buttonNumber: INTEGER, opcode: ButtonOpcode, data: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7006, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) buttonNumber as u16,
        a2 = in(reg) opcode as u16,
        a3 = in(reg) data as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevSetButtons`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevSetButtons(ourDevice: CursorDevicePtr, numberOfButtons: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevSetButtons")] fn CrsrDevSetButtons(ourDevice: CursorDevicePtr, numberOfButtons: INTEGER) -> u32; }
    let __r = CrsrDevSetButtons(ourDevice, numberOfButtons);
    __r as OSErr
}
/// `CrsrDevSetButtons`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevSetButtons(ourDevice: CursorDevicePtr, numberOfButtons: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7007, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) numberOfButtons as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevSetAcceleration`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevSetAcceleration(ourDevice: CursorDevicePtr, acceleration: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevSetAcceleration")] fn CrsrDevSetAcceleration(ourDevice: CursorDevicePtr, acceleration: Fixed) -> u32; }
    let __r = CrsrDevSetAcceleration(ourDevice, acceleration);
    __r as OSErr
}
/// `CrsrDevSetAcceleration`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevSetAcceleration(ourDevice: CursorDevicePtr, acceleration: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7008, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) acceleration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevDoubleTime`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevDoubleTime(ourDevice: CursorDevicePtr, durationTicks: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevDoubleTime")] fn CrsrDevDoubleTime(ourDevice: CursorDevicePtr, durationTicks: i32) -> u32; }
    let __r = CrsrDevDoubleTime(ourDevice, durationTicks);
    __r as OSErr
}
/// `CrsrDevDoubleTime`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevDoubleTime(ourDevice: CursorDevicePtr, durationTicks: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7009, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) durationTicks as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevUnitsPerInch`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevUnitsPerInch(ourDevice: CursorDevicePtr, resolution: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevUnitsPerInch")] fn CrsrDevUnitsPerInch(ourDevice: CursorDevicePtr, resolution: Fixed) -> u32; }
    let __r = CrsrDevUnitsPerInch(ourDevice, resolution);
    __r as OSErr
}
/// `CrsrDevUnitsPerInch`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevUnitsPerInch(ourDevice: CursorDevicePtr, resolution: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700A, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) resolution as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevNextDevice`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevNextDevice(ourDevice: *mut CursorDevicePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevNextDevice")] fn CrsrDevNextDevice(ourDevice: *mut CursorDevicePtr) -> u32; }
    let __r = CrsrDevNextDevice(ourDevice);
    __r as OSErr
}
/// `CrsrDevNextDevice`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevNextDevice(ourDevice: *mut CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700B, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevNewDevice`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevNewDevice(ourDevice: *mut CursorDevicePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevNewDevice")] fn CrsrDevNewDevice(ourDevice: *mut CursorDevicePtr) -> u32; }
    let __r = CrsrDevNewDevice(ourDevice);
    __r as OSErr
}
/// `CrsrDevNewDevice`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevNewDevice(ourDevice: *mut CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700C, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CrsrDevDisposeDevice`, from the SDK's `CursorDevices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CrsrDevDisposeDevice(ourDevice: CursorDevicePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CrsrDevDisposeDevice")] fn CrsrDevDisposeDevice(ourDevice: CursorDevicePtr) -> u32; }
    let __r = CrsrDevDisposeDevice(ourDevice);
    __r as OSErr
}
/// `CrsrDevDisposeDevice`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CrsrDevDisposeDevice(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700D, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceMove`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceMove(ourDevice: CursorDevicePtr, deltaX: i32, deltaY: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7000, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) deltaX as u32,
        a2 = in(reg) deltaY as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceMoveTo`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceMoveTo(ourDevice: CursorDevicePtr, absX: i32, absY: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7001, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) absX as u32,
        a2 = in(reg) absY as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceFlush`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceFlush(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceButtons`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceButtons(ourDevice: CursorDevicePtr, buttons: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7003, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) buttons as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceButtonDown`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceButtonDown(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7004, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceButtonUp`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceButtonUp(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7005, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceButtonOp`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceButtonOp(ourDevice: CursorDevicePtr, buttonNumber: INTEGER, opcode: ButtonOpcode, data: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7006, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) buttonNumber as u16,
        a2 = in(reg) opcode as u16,
        a3 = in(reg) data as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceSetButtons`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceSetButtons(ourDevice: CursorDevicePtr, numberOfButtons: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7007, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) numberOfButtons as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceSetAcceleration`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceSetAcceleration(ourDevice: CursorDevicePtr, acceleration: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7008, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) acceleration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceDoubleTime`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceDoubleTime(ourDevice: CursorDevicePtr, durationTicks: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7009, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) durationTicks as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceUnitsPerInch`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceUnitsPerInch(ourDevice: CursorDevicePtr, resolution: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700A, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        a1 = in(reg) resolution as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceNextDevice`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceNextDevice(ourDevice: *mut CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700B, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceNewDevice`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceNewDevice(ourDevice: *mut CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700C, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorDeviceDisposeDevice`, from the SDK's `CursorDevices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorDeviceDisposeDevice(ourDevice: CursorDevicePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700D, 0xAADB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ourDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InitDBPack`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitDBPack() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitDBPack")] fn InitDBPack() -> u32; }
    let __r = InitDBPack();
    __r as OSErr
}
/// `InitDBPack`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitDBPack() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x3F3C, 0x0004, 0x303C, 0x0100, 0xA82F",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBInit`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBInit(sessID: *mut i32, DSType: ConstStr63Param, host: ConstStr255Param, user: ConstStr255Param, passwd: ConstStr255Param, connStr: ConstStr255Param, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBInit")] fn DBInit(sessID: *mut i32, DSType: ConstStr63Param, host: ConstStr255Param, user: ConstStr255Param, passwd: ConstStr255Param, connStr: ConstStr255Param, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBInit(sessID, DSType, host, user, passwd, connStr, asyncPB);
    __r as OSErr
}
/// `DBInit`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBInit(sessID: *mut i32, DSType: ConstStr63Param, host: ConstStr255Param, user: ConstStr255Param, passwd: ConstStr255Param, connStr: ConstStr255Param, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __a: [u32; 7] = [sessID as usize as u32, DSType as usize as u32, host as usize as u32, user as usize as u32, passwd as usize as u32, connStr as usize as u32, asyncPB as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0E02, 0xA82F",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBEnd`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBEnd(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBEnd")] fn DBEnd(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBEnd(sessID, asyncPB);
    __r as OSErr
}
/// `DBEnd`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBEnd(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0403, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetConnInfo`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetConnInfo(sessID: i32, sessNum: INTEGER, returnedID: *mut i32, version: *mut i32, DSType: *mut Byte, host: *mut Byte, user: *mut Byte, network: *mut Byte, connStr: *mut Byte, start: *mut i32, state: *mut OSErr, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetConnInfo")] fn DBGetConnInfo(sessID: i32, sessNum: INTEGER, returnedID: *mut i32, version: *mut i32, DSType: *mut Byte, host: *mut Byte, user: *mut Byte, network: *mut Byte, connStr: *mut Byte, start: *mut i32, state: *mut OSErr, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBGetConnInfo(sessID, sessNum, returnedID, version, DSType, host, user, network, connStr, start, state, asyncPB);
    __r as OSErr
}
/// `DBGetConnInfo`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetConnInfo(sessID: i32, sessNum: INTEGER, returnedID: *mut i32, version: *mut i32, DSType: *mut Byte, host: *mut Byte, user: *mut Byte, network: *mut Byte, connStr: *mut Byte, start: *mut i32, state: *mut OSErr, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __a: [u32; 12] = [sessID as u32, sessNum as i32 as u32, returnedID as usize as u32, version as usize as u32, DSType as usize as u32, host as usize as u32, user as usize as u32, network as usize as u32, connStr as usize as u32, start as usize as u32, state as usize as u32, asyncPB as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        ".short 0x303C, 0x1704, 0xA82F",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetSessionNum`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetSessionNum(sessID: i32, sessNum: *mut INTEGER, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetSessionNum")] fn DBGetSessionNum(sessID: i32, sessNum: *mut INTEGER, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBGetSessionNum(sessID, sessNum, asyncPB);
    __r as OSErr
}
/// `DBGetSessionNum`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetSessionNum(sessID: i32, sessNum: *mut INTEGER, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0605, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) sessNum as usize as u32,
        a2 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBSend`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBSend(sessID: i32, text: Ptr, len: INTEGER, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBSend")] fn DBSend(sessID: i32, text: Ptr, len: INTEGER, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBSend(sessID, text, len, asyncPB);
    __r as OSErr
}
/// `DBSend`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBSend(sessID: i32, text: Ptr, len: INTEGER, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0706, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) text as usize as u32,
        a2 = in(reg) len as u16,
        a3 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBSendItem`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBSendItem(sessID: i32, dataType: DBType, len: INTEGER, places: INTEGER, flags: INTEGER, buffer: *mut c_void, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBSendItem")] fn DBSendItem(sessID: i32, dataType: DBType, len: INTEGER, places: INTEGER, flags: INTEGER, buffer: *mut c_void, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBSendItem(sessID, dataType, len, places, flags, buffer, asyncPB);
    __r as OSErr
}
/// `DBSendItem`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBSendItem(sessID: i32, dataType: DBType, len: INTEGER, places: INTEGER, flags: INTEGER, buffer: *mut c_void, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __a: [u32; 7] = [sessID as u32, dataType as u32, len as i32 as u32, places as i32 as u32, flags as i32 as u32, buffer as usize as u32, asyncPB as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0B07, 0xA82F",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBExec`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBExec(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBExec")] fn DBExec(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBExec(sessID, asyncPB);
    __r as OSErr
}
/// `DBExec`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBExec(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0408, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBState`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBState(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBState")] fn DBState(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBState(sessID, asyncPB);
    __r as OSErr
}
/// `DBState`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBState(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0409, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetErr`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetErr(sessID: i32, err1: *mut i32, err2: *mut i32, item1: *mut Byte, item2: *mut Byte, errorMsg: *mut Byte, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetErr")] fn DBGetErr(sessID: i32, err1: *mut i32, err2: *mut i32, item1: *mut Byte, item2: *mut Byte, errorMsg: *mut Byte, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBGetErr(sessID, err1, err2, item1, item2, errorMsg, asyncPB);
    __r as OSErr
}
/// `DBGetErr`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetErr(sessID: i32, err1: *mut i32, err2: *mut i32, item1: *mut Byte, item2: *mut Byte, errorMsg: *mut Byte, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __a: [u32; 7] = [sessID as u32, err1 as usize as u32, err2 as usize as u32, item1 as usize as u32, item2 as usize as u32, errorMsg as usize as u32, asyncPB as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0E0A, 0xA82F",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBBreak`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBBreak(sessID: i32, abort: Boolean, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBBreak")] fn DBBreak(sessID: i32, abort: Boolean, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBBreak(sessID, abort, asyncPB);
    __r as OSErr
}
/// `DBBreak`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBBreak(sessID: i32, abort: Boolean, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x050B, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg_data) abort as u8,
        a2 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetItem`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetItem(sessID: i32, timeout: i32, dataType: *mut DBType, len: *mut INTEGER, places: *mut INTEGER, flags: *mut INTEGER, buffer: *mut c_void, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetItem")] fn DBGetItem(sessID: i32, timeout: i32, dataType: *mut DBType, len: *mut INTEGER, places: *mut INTEGER, flags: *mut INTEGER, buffer: *mut c_void, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBGetItem(sessID, timeout, dataType, len, places, flags, buffer, asyncPB);
    __r as OSErr
}
/// `DBGetItem`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetItem(sessID: i32, timeout: i32, dataType: *mut DBType, len: *mut INTEGER, places: *mut INTEGER, flags: *mut INTEGER, buffer: *mut c_void, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __a: [u32; 8] = [sessID as u32, timeout as u32, dataType as usize as u32, len as usize as u32, places as usize as u32, flags as usize as u32, buffer as usize as u32, asyncPB as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x303C, 0x100C, 0xA82F",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBUnGetItem`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBUnGetItem(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBUnGetItem")] fn DBUnGetItem(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBUnGetItem(sessID, asyncPB);
    __r as OSErr
}
/// `DBUnGetItem`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBUnGetItem(sessID: i32, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040D, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBKill`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBKill(asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBKill")] fn DBKill(asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBKill(asyncPB);
    __r as OSErr
}
/// `DBKill`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBKill(asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020E, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetNewQuery`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetNewQuery(queryID: INTEGER, query: *mut QueryHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetNewQuery")] fn DBGetNewQuery(queryID: INTEGER, query: *mut QueryHandle) -> u32; }
    let __r = DBGetNewQuery(queryID, query);
    __r as OSErr
}
/// `DBGetNewQuery`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetNewQuery(queryID: INTEGER, query: *mut QueryHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x030F, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) queryID as u16,
        a1 = in(reg) query as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBDisposeQuery`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBDisposeQuery(query: QueryHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBDisposeQuery")] fn DBDisposeQuery(query: QueryHandle) -> u32; }
    let __r = DBDisposeQuery(query);
    __r as OSErr
}
/// `DBDisposeQuery`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBDisposeQuery(query: QueryHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0210, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) query as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBStartQuery`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBStartQuery(sessID: *mut i32, query: QueryHandle, statusProc: DBStatusUPP, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBStartQuery")] fn DBStartQuery(sessID: *mut i32, query: QueryHandle, statusProc: DBStatusUPP, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBStartQuery(sessID, query, statusProc, asyncPB);
    __r as OSErr
}
/// `DBStartQuery`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBStartQuery(sessID: *mut i32, query: QueryHandle, statusProc: DBStatusUPP, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0811, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as usize as u32,
        a1 = in(reg) query as usize as u32,
        a2 = in(reg) statusProc as usize as u32,
        a3 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetQueryResults`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetQueryResults(sessID: i32, results: *mut ResultsRecord, timeout: i32, statusProc: DBStatusUPP, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetQueryResults")] fn DBGetQueryResults(sessID: i32, results: *mut ResultsRecord, timeout: i32, statusProc: DBStatusUPP, asyncPB: DBAsyncParmBlkPtr) -> u32; }
    let __r = DBGetQueryResults(sessID, results, timeout, statusProc, asyncPB);
    __r as OSErr
}
/// `DBGetQueryResults`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetQueryResults(sessID: i32, results: *mut ResultsRecord, timeout: i32, statusProc: DBStatusUPP, asyncPB: DBAsyncParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A12, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sessID as u32,
        a1 = in(reg) results as usize as u32,
        a2 = in(reg) timeout as u32,
        a3 = in(reg) statusProc as usize as u32,
        a4 = in(reg) asyncPB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBResultsToText`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBResultsToText(results: *mut ResultsRecord, theText: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBResultsToText")] fn DBResultsToText(results: *mut ResultsRecord, theText: *mut Handle) -> u32; }
    let __r = DBResultsToText(results, theText);
    __r as OSErr
}
/// `DBResultsToText`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBResultsToText(results: *mut ResultsRecord, theText: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0413, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) results as usize as u32,
        a1 = in(reg) theText as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}
