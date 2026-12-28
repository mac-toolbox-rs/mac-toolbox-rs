/// `GetFrontProcess`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFrontProcess(PSN: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x70FF, 0x2F00, 0x3F3C, 0x0039, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) PSN as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `LaunchControlPanel`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LaunchControlPanel(pFileSpec: *const FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LaunchControlPanel")] fn LaunchControlPanel(pFileSpec: *const FSSpec) -> u32; }
    let __r = LaunchControlPanel(pFileSpec);
    __r as OSErr
}
/// `LaunchControlPanel`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LaunchControlPanel(pFileSpec: *const FSSpec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x007B, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pFileSpec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyBits` (trap `0xA8EC`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyBits")] pub fn CopyBits(src_bitmap: *const BitMap, dst_bitmap: *const BitMap, src_rect: *const Rect, dst_rect: *const Rect, mode: INTEGER, mask: RgnHandle);
}
/// `CopyBits` (trap `0xA8EC`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyBits(src_bitmap: *const BitMap, dst_bitmap: *const BitMap, src_rect: *const Rect, dst_rect: *const Rect, mode: INTEGER, mask: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0xA8EC",
        a0 = in(reg) src_bitmap as usize as u32,
        a1 = in(reg) dst_bitmap as usize as u32,
        a2 = in(reg) src_rect as usize as u32,
        a3 = in(reg) dst_rect as usize as u32,
        a4 = in(reg) mode as u16,
        a5 = in(reg) mask as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ScrollRect` (trap `0xA8EF`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScrollRect")] pub fn ScrollRect(rp: *mut Rect, dh: INTEGER, dv: INTEGER, updatergn: RgnHandle);
}
/// `ScrollRect` (trap `0xA8EF`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ScrollRect(rp: *mut Rect, dh: INTEGER, dv: INTEGER, updatergn: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA8EF",
        a0 = in(reg) rp as usize as u32,
        a1 = in(reg) dh as u16,
        a2 = in(reg) dv as u16,
        a3 = in(reg) updatergn as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ForeColor` (trap `0xA862`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ForeColor")] pub fn ForeColor(c: LONGINT);
}
/// `ForeColor` (trap `0xA862`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ForeColor(c: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA862",
        a0 = in(reg) c as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BackColor` (trap `0xA863`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BackColor")] pub fn BackColor(c: LONGINT);
}
/// `BackColor` (trap `0xA863`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BackColor(c: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA863",
        a0 = in(reg) c as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ColorBit` (trap `0xA864`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ColorBit")] pub fn ColorBit(b: INTEGER);
}
/// `ColorBit` (trap `0xA864`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ColorBit(b: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA864",
        a0 = in(reg) b as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetCursor` (trap `0xA851`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCursor")] pub fn SetCursor(cp: *mut Cursor);
}
/// `SetCursor` (trap `0xA851`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCursor(cp: *mut Cursor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA851",
        a0 = in(reg) cp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitCursor` (trap `0xA850`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitCursor")] pub fn InitCursor();
}
/// `InitCursor` (trap `0xA850`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitCursor() {
    ::core::arch::asm!(
        ".short 0xA850",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HideCursor` (trap `0xA852`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideCursor")] pub fn HideCursor();
}
/// `HideCursor` (trap `0xA852`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HideCursor() {
    ::core::arch::asm!(
        ".short 0xA852",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowCursor` (trap `0xA853`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowCursor")] pub fn ShowCursor();
}
/// `ShowCursor` (trap `0xA853`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowCursor() {
    ::core::arch::asm!(
        ".short 0xA853",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ObscureCursor` (trap `0xA856`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ObscureCursor")] pub fn ObscureCursor();
}
/// `ObscureCursor` (trap `0xA856`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ObscureCursor() {
    ::core::arch::asm!(
        ".short 0xA856",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShieldCursor` (trap `0xA855`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShieldCursor")] pub fn ShieldCursor(rp: *mut Rect, p: Point);
}
/// `ShieldCursor` (trap `0xA855`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShieldCursor(rp: *mut Rect, p: Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA855",
        a0 = in(reg) rp as usize as u32,
        a1 = in(reg) p as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitGraf` (trap `0xA86E`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitGraf")] pub fn InitGraf(gp: *mut GrafPtr);
}
/// `InitGraf` (trap `0xA86E`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitGraf(gp: *mut GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA86E",
        a0 = in(reg) gp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPort` (trap `0xA873`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPort")] pub fn SetPort(p: GrafPtr);
}
/// `SetPort` (trap `0xA873`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPort(p: GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA873",
        a0 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitPort` (trap `0xA86D`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitPort")] pub fn InitPort(p: GrafPtr);
}
/// `InitPort` (trap `0xA86D`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitPort(p: GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA86D",
        a0 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenPort` (trap `0xA86F`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenPort")] pub fn OpenPort(p: GrafPtr);
}
/// `OpenPort` (trap `0xA86F`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenPort(p: GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA86F",
        a0 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClosePort` (trap `0xA87D`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClosePort")] pub fn ClosePort(p: GrafPtr);
}
/// `ClosePort` (trap `0xA87D`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClosePort(p: GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA87D",
        a0 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPort` (trap `0xA874`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPort")] pub fn GetPort(pp: *mut GrafPtr);
}
/// `GetPort` (trap `0xA874`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPort(pp: *mut GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA874",
        a0 = in(reg) pp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GrafDevice` (trap `0xA872`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GrafDevice")] pub fn GrafDevice(d: INTEGER);
}
/// `GrafDevice` (trap `0xA872`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GrafDevice(d: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA872",
        a0 = in(reg) d as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPortBits` (trap `0xA875`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPortBits")] pub fn SetPortBits(bm: *mut BitMap);
}
/// `SetPortBits` (trap `0xA875`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPortBits(bm: *mut BitMap) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA875",
        a0 = in(reg) bm as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PortSize` (trap `0xA876`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PortSize")] pub fn PortSize(w: INTEGER, h: INTEGER);
}
/// `PortSize` (trap `0xA876`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PortSize(w: INTEGER, h: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA876",
        a0 = in(reg) w as u16,
        a1 = in(reg) h as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovePortTo` (trap `0xA877`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovePortTo")] pub fn MovePortTo(lg: INTEGER, tg: INTEGER);
}
/// `MovePortTo` (trap `0xA877`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovePortTo(lg: INTEGER, tg: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA877",
        a0 = in(reg) lg as u16,
        a1 = in(reg) tg as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetOrigin` (trap `0xA878`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetOrigin")] pub fn SetOrigin(h: INTEGER, v: INTEGER);
}
/// `SetOrigin` (trap `0xA878`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetOrigin(h: INTEGER, v: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA878",
        a0 = in(reg) h as u16,
        a1 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetClip` (trap `0xA879`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetClip")] pub fn SetClip(r: RgnHandle);
}
/// `SetClip` (trap `0xA879`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetClip(r: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA879",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetClip` (trap `0xA87A`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetClip")] pub fn GetClip(r: RgnHandle);
}
/// `GetClip` (trap `0xA87A`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetClip(r: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA87A",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClipRect` (trap `0xA87B`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClipRect")] pub fn ClipRect(r: *mut Rect);
}
/// `ClipRect` (trap `0xA87B`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClipRect(r: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA87B",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BackPat` (trap `0xA87C`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BackPat")] pub fn BackPat(pp: *const Pattern);
}
/// `BackPat` (trap `0xA87C`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BackPat(pp: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA87C",
        a0 = in(reg) pp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SeedFill` (trap `0xA839`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SeedFill")] pub fn SeedFill(srcp: Ptr, dstp: Ptr, srcr: INTEGER, dstr: INTEGER, height: INTEGER, width: INTEGER, seedh: INTEGER, seedv: INTEGER);
}
/// `SeedFill` (trap `0xA839`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SeedFill(srcp: Ptr, dstp: Ptr, srcr: INTEGER, dstr: INTEGER, height: INTEGER, width: INTEGER, seedh: INTEGER, seedv: INTEGER) {
    let __a: [u32; 8] = [srcp as usize as u32, dstp as usize as u32, srcr as i32 as u32, dstr as i32 as u32, height as i32 as u32, width as i32 as u32, seedh as i32 as u32, seedv as i32 as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        ".short 0xA839",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CalcMask` (trap `0xA838`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CalcMask")] pub fn CalcMask(srcp: Ptr, dstp: Ptr, srcr: INTEGER, dstr: INTEGER, height: INTEGER, width: INTEGER);
}
/// `CalcMask` (trap `0xA838`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CalcMask(srcp: Ptr, dstp: Ptr, srcr: INTEGER, dstr: INTEGER, height: INTEGER, width: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.w {a5}, -(%sp)",
        ".short 0xA838",
        a0 = in(reg) srcp as usize as u32,
        a1 = in(reg) dstp as usize as u32,
        a2 = in(reg) srcr as u16,
        a3 = in(reg) dstr as u16,
        a4 = in(reg) height as u16,
        a5 = in(reg) width as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyMask` (trap `0xA817`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyMask")] pub fn CopyMask(srcbp: *const BitMap, mskbp: *const BitMap, dstbp: *const BitMap, srcrp: *const Rect, mskrp: *const Rect, dstrp: *const Rect);
}
/// `CopyMask` (trap `0xA817`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyMask(srcbp: *const BitMap, mskbp: *const BitMap, dstbp: *const BitMap, srcrp: *const Rect, mskrp: *const Rect, dstrp: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0xA817",
        a0 = in(reg) srcbp as usize as u32,
        a1 = in(reg) mskbp as usize as u32,
        a2 = in(reg) dstbp as usize as u32,
        a3 = in(reg) srcrp as usize as u32,
        a4 = in(reg) mskrp as usize as u32,
        a5 = in(reg) dstrp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMaskTable` (trap `0xA836`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMaskTable")] pub fn GetMaskTable() -> *mut INTEGER;
}
/// `GetMaskTable` (trap `0xA836`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMaskTable() -> *mut INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA836",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as *mut INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CharExtra` (trap `0xAA23`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharExtra")] pub fn CharExtra(Extra: Fixed);
}
/// `CharExtra` (trap `0xAA23`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharExtra(Extra: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA23",
        a0 = in(reg) Extra as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MakeRGBPat` (trap `0xAA0D`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeRGBPat")] pub fn MakeRGBPat(ph: PixPatHandle, colorp: *mut RGBColor);
}
/// `MakeRGBPat` (trap `0xAA0D`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeRGBPat(ph: PixPatHandle, colorp: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA0D",
        a0 = in(reg) ph as usize as u32,
        a1 = in(reg) colorp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `Random` (trap `0xA861`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Random() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Random")] fn Random() -> u32; }
    let __r = Random();
    __r as INTEGER
}
/// `Random` (trap `0xA861`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Random() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA861",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `GetPixel` (trap `0xA865`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPixel(h: INTEGER, v: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPixel")] fn GetPixel(h: INTEGER, v: INTEGER) -> u32; }
    let __r = GetPixel(h, v);
    __r as Boolean
}
/// `GetPixel` (trap `0xA865`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPixel(h: INTEGER, v: INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA865",
        "move.w (%sp)+, %d0",
        a0 = in(reg) h as u16,
        a1 = in(reg) v as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StuffHex` (trap `0xA866`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StuffHex")] pub fn StuffHex(p: Ptr, s: ConstStringPtr);
}
/// `StuffHex` (trap `0xA866`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StuffHex(p: Ptr, s: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA866",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) s as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ScalePt` (trap `0xA8F8`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScalePt")] pub fn ScalePt(pt: *mut Point, srcr: *const Rect, dstr: *const Rect);
}
/// `ScalePt` (trap `0xA8F8`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ScalePt(pt: *mut Point, srcr: *const Rect, dstr: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8F8",
        a0 = in(reg) pt as usize as u32,
        a1 = in(reg) srcr as usize as u32,
        a2 = in(reg) dstr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapPt` (trap `0xA8F9`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapPt")] pub fn MapPt(pt: *mut Point, srcr: *const Rect, dstr: *const Rect);
}
/// `MapPt` (trap `0xA8F9`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MapPt(pt: *mut Point, srcr: *const Rect, dstr: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8F9",
        a0 = in(reg) pt as usize as u32,
        a1 = in(reg) srcr as usize as u32,
        a2 = in(reg) dstr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapRect` (trap `0xA8FA`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapRect")] pub fn MapRect(r: *mut Rect, srcr: *const Rect, dstr: *const Rect);
}
/// `MapRect` (trap `0xA8FA`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MapRect(r: *mut Rect, srcr: *const Rect, dstr: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8FA",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) srcr as usize as u32,
        a2 = in(reg) dstr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapRgn` (trap `0xA8FB`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapRgn")] pub fn MapRgn(rh: RgnHandle, srcr: *const Rect, dstr: *const Rect);
}
/// `MapRgn` (trap `0xA8FB`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MapRgn(rh: RgnHandle, srcr: *const Rect, dstr: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8FB",
        a0 = in(reg) rh as usize as u32,
        a1 = in(reg) srcr as usize as u32,
        a2 = in(reg) dstr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapPoly` (trap `0xA8FC`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapPoly")] pub fn MapPoly(poly: PolyHandle, srcr: *const Rect, dstr: *const Rect);
}
/// `MapPoly` (trap `0xA8FC`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MapPoly(poly: PolyHandle, srcr: *const Rect, dstr: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8FC",
        a0 = in(reg) poly as usize as u32,
        a1 = in(reg) srcr as usize as u32,
        a2 = in(reg) dstr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HidePen` (trap `0xA896`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HidePen")] pub fn HidePen();
}
/// `HidePen` (trap `0xA896`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HidePen() {
    ::core::arch::asm!(
        ".short 0xA896",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowPen` (trap `0xA897`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowPen")] pub fn ShowPen();
}
/// `ShowPen` (trap `0xA897`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowPen() {
    ::core::arch::asm!(
        ".short 0xA897",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPen` (trap `0xA89A`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPen")] pub fn GetPen(ptp: *mut Point);
}
/// `GetPen` (trap `0xA89A`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPen(ptp: *mut Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA89A",
        a0 = in(reg) ptp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPenState` (trap `0xA898`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPenState")] pub fn GetPenState(ps: *mut PenState);
}
/// `GetPenState` (trap `0xA898`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPenState(ps: *mut PenState) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA898",
        a0 = in(reg) ps as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPenState` (trap `0xA899`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPenState")] pub fn SetPenState(ps: *mut PenState);
}
/// `SetPenState` (trap `0xA899`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPenState(ps: *mut PenState) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA899",
        a0 = in(reg) ps as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PenSize` (trap `0xA89B`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PenSize")] pub fn PenSize(w: INTEGER, h: INTEGER);
}
/// `PenSize` (trap `0xA89B`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PenSize(w: INTEGER, h: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA89B",
        a0 = in(reg) w as u16,
        a1 = in(reg) h as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PenMode` (trap `0xA89C`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PenMode")] pub fn PenMode(m: INTEGER);
}
/// `PenMode` (trap `0xA89C`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PenMode(m: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA89C",
        a0 = in(reg) m as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PenPat` (trap `0xA89D`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PenPat")] pub fn PenPat(pp: *const Pattern);
}
/// `PenPat` (trap `0xA89D`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PenPat(pp: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA89D",
        a0 = in(reg) pp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PenNormal` (trap `0xA89E`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PenNormal")] pub fn PenNormal();
}
/// `PenNormal` (trap `0xA89E`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PenNormal() {
    ::core::arch::asm!(
        ".short 0xA89E",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveTo` (trap `0xA893`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveTo")] pub fn MoveTo(h: INTEGER, v: INTEGER);
}
/// `MoveTo` (trap `0xA893`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoveTo(h: INTEGER, v: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA893",
        a0 = in(reg) h as u16,
        a1 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Move` (trap `0xA894`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Move")] pub fn Move(dh: INTEGER, dv: INTEGER);
}
/// `Move` (trap `0xA894`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Move(dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA894",
        a0 = in(reg) dh as u16,
        a1 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LineTo` (trap `0xA891`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LineTo")] pub fn LineTo(h: INTEGER, v: INTEGER);
}
/// `LineTo` (trap `0xA891`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LineTo(h: INTEGER, v: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA891",
        a0 = in(reg) h as u16,
        a1 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Line` (trap `0xA892`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Line")] pub fn Line(dh: INTEGER, dv: INTEGER);
}
/// `Line` (trap `0xA892`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Line(dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA892",
        a0 = in(reg) dh as u16,
        a1 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawPicture` (trap `0xA8F6`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawPicture")] pub fn DrawPicture(pic: PicHandle, destrp: *const Rect);
}
/// `DrawPicture` (trap `0xA8F6`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawPicture(pic: PicHandle, destrp: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8F6",
        a0 = in(reg) pic as usize as u32,
        a1 = in(reg) destrp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenPicture` (trap `0xA8F3`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenPicture")] pub fn OpenPicture(pf: *const Rect) -> PicHandle;
}
/// `OpenPicture` (trap `0xA8F3`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenPicture(pf: *const Rect) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA8F3",
        "move.l (%sp)+, %d0",
        a0 = in(reg) pf as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClosePicture` (trap `0xA8F4`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClosePicture")] pub fn ClosePicture();
}
/// `ClosePicture` (trap `0xA8F4`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClosePicture() {
    ::core::arch::asm!(
        ".short 0xA8F4",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PicComment` (trap `0xA8F2`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PicComment")] pub fn PicComment(kind: INTEGER, size: INTEGER, hand: Handle);
}
/// `PicComment` (trap `0xA8F2`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PicComment(kind: INTEGER, size: INTEGER, hand: Handle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8F2",
        a0 = in(reg) kind as u16,
        a1 = in(reg) size as u16,
        a2 = in(reg) hand as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KillPicture` (trap `0xA8F5`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KillPicture")] pub fn KillPicture(pic: PicHandle);
}
/// `KillPicture` (trap `0xA8F5`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn KillPicture(pic: PicHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8F5",
        a0 = in(reg) pic as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddPt` (trap `0xA87E`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddPt")] pub fn AddPt(src: Point, dst: *mut Point);
}
/// `AddPt` (trap `0xA87E`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddPt(src: Point, dst: *mut Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA87E",
        a0 = in(reg) src as u32,
        a1 = in(reg) dst as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SubPt` (trap `0xA87F`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SubPt")] pub fn SubPt(src: Point, dst: *mut Point);
}
/// `SubPt` (trap `0xA87F`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SubPt(src: Point, dst: *mut Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA87F",
        a0 = in(reg) src as u32,
        a1 = in(reg) dst as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPt` (trap `0xA880`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPt")] pub fn SetPt(pt: *mut Point, h: INTEGER, v: INTEGER);
}
/// `SetPt` (trap `0xA880`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPt(pt: *mut Point, h: INTEGER, v: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA880",
        a0 = in(reg) pt as usize as u32,
        a1 = in(reg) h as u16,
        a2 = in(reg) v as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `EqualPt` (trap `0xA881`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EqualPt(p1: Point, p2: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EqualPt")] fn EqualPt(p1: Point, p2: Point) -> u32; }
    let __r = EqualPt(p1, p2);
    __r as Boolean
}
/// `EqualPt` (trap `0xA881`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EqualPt(p1: Point, p2: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA881",
        "move.w (%sp)+, %d0",
        a0 = in(reg) p1 as u32,
        a1 = in(reg) p2 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocalToGlobal` (trap `0xA870`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocalToGlobal")] pub fn LocalToGlobal(pt: *mut Point);
}
/// `LocalToGlobal` (trap `0xA870`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LocalToGlobal(pt: *mut Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA870",
        a0 = in(reg) pt as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GlobalToLocal` (trap `0xA871`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GlobalToLocal")] pub fn GlobalToLocal(pt: *mut Point);
}
/// `GlobalToLocal` (trap `0xA871`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GlobalToLocal(pt: *mut Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA871",
        a0 = in(reg) pt as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenPoly` (trap `0xA8CB`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenPoly")] pub fn OpenPoly() -> PolyHandle;
}
/// `OpenPoly` (trap `0xA8CB`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenPoly() -> PolyHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA8CB",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PolyHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClosePoly` (trap `0xA8CC`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClosePoly")] pub fn ClosePoly();
}
/// `ClosePoly` (trap `0xA8CC`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClosePoly() {
    ::core::arch::asm!(
        ".short 0xA8CC",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KillPoly` (trap `0xA8CD`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KillPoly")] pub fn KillPoly(poly: PolyHandle);
}
/// `KillPoly` (trap `0xA8CD`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn KillPoly(poly: PolyHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8CD",
        a0 = in(reg) poly as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OffsetPoly` (trap `0xA8CE`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OffsetPoly")] pub fn OffsetPoly(poly: PolyHandle, dh: INTEGER, dv: INTEGER);
}
/// `OffsetPoly` (trap `0xA8CE`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OffsetPoly(poly: PolyHandle, dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8CE",
        a0 = in(reg) poly as usize as u32,
        a1 = in(reg) dh as u16,
        a2 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetRect` (trap `0xA8A7`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetRect")] pub fn SetRect(r: *mut Rect, left: INTEGER, top: INTEGER, right: INTEGER, bottom: INTEGER);
}
/// `SetRect` (trap `0xA8A7`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetRect(r: *mut Rect, left: INTEGER, top: INTEGER, right: INTEGER, bottom: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0xA8A7",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) left as u16,
        a2 = in(reg) top as u16,
        a3 = in(reg) right as u16,
        a4 = in(reg) bottom as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OffsetRect` (trap `0xA8A8`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OffsetRect")] pub fn OffsetRect(r: *mut Rect, dh: INTEGER, dv: INTEGER);
}
/// `OffsetRect` (trap `0xA8A8`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OffsetRect(r: *mut Rect, dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8A8",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) dh as u16,
        a2 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsetRect` (trap `0xA8A9`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsetRect")] pub fn InsetRect(r: *mut Rect, dh: INTEGER, dv: INTEGER);
}
/// `InsetRect` (trap `0xA8A9`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsetRect(r: *mut Rect, dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8A9",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) dh as u16,
        a2 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `EmptyRect` (trap `0xA8AE`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EmptyRect(r: *const Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EmptyRect")] fn EmptyRect(r: *const Rect) -> u32; }
    let __r = EmptyRect(r);
    __r as Boolean
}
/// `EmptyRect` (trap `0xA8AE`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EmptyRect(r: *const Rect) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA8AE",
        "move.w (%sp)+, %d0",
        a0 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `SectRect` (trap `0xA8AA`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SectRect(s1: *const Rect, s2: *const Rect, dest: *mut Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SectRect")] fn SectRect(s1: *const Rect, s2: *const Rect, dest: *mut Rect) -> u32; }
    let __r = SectRect(s1, s2, dest);
    __r as Boolean
}
/// `SectRect` (trap `0xA8AA`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SectRect(s1: *const Rect, s2: *const Rect, dest: *mut Rect) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8AA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) s1 as usize as u32,
        a1 = in(reg) s2 as usize as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnionRect` (trap `0xA8AB`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnionRect")] pub fn UnionRect(s1: *const Rect, s2: *const Rect, dest: *mut Rect);
}
/// `UnionRect` (trap `0xA8AB`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnionRect(s1: *const Rect, s2: *const Rect, dest: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8AB",
        a0 = in(reg) s1 as usize as u32,
        a1 = in(reg) s2 as usize as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PtInRect` (trap `0xA8AD`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInRect(p: Point, r: *const Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInRect")] fn PtInRect(p: Point, r: *const Rect) -> u32; }
    let __r = PtInRect(p, r);
    __r as Boolean
}
/// `PtInRect` (trap `0xA8AD`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInRect(p: Point, r: *const Rect) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8AD",
        "move.w (%sp)+, %d0",
        a0 = in(reg) p as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Pt2Rect` (trap `0xA8AC`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Pt2Rect")] pub fn Pt2Rect(p1: Point, p2: Point, dest: *mut Rect);
}
/// `Pt2Rect` (trap `0xA8AC`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Pt2Rect(p1: Point, p2: Point, dest: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8AC",
        a0 = in(reg) p1 as u32,
        a1 = in(reg) p2 as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PtToAngle` (trap `0xA8C3`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtToAngle")] pub fn PtToAngle(rp: *const Rect, p: Point, angle: *mut INTEGER);
}
/// `PtToAngle` (trap `0xA8C3`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtToAngle(rp: *const Rect, p: Point, angle: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8C3",
        a0 = in(reg) rp as usize as u32,
        a1 = in(reg) p as u32,
        a2 = in(reg) angle as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `EqualRect` (trap `0xA8A6`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EqualRect(r1: *const Rect, r2: *const Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EqualRect")] fn EqualRect(r1: *const Rect, r2: *const Rect) -> u32; }
    let __r = EqualRect(r1, r2);
    __r as Boolean
}
/// `EqualRect` (trap `0xA8A6`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EqualRect(r1: *const Rect, r2: *const Rect) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8A6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) r1 as usize as u32,
        a1 = in(reg) r2 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewRgn` (trap `0xA8D8`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewRgn")] pub fn NewRgn() -> RgnHandle;
}
/// `NewRgn` (trap `0xA8D8`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewRgn() -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA8D8",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenRgn` (trap `0xA8DA`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenRgn")] pub fn OpenRgn();
}
/// `OpenRgn` (trap `0xA8DA`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenRgn() {
    ::core::arch::asm!(
        ".short 0xA8DA",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyRgn` (trap `0xA8DC`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyRgn")] pub fn CopyRgn(s: RgnHandle, d: RgnHandle);
}
/// `CopyRgn` (trap `0xA8DC`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyRgn(s: RgnHandle, d: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8DC",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) d as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloseRgn` (trap `0xA8DB`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseRgn")] pub fn CloseRgn(rh: RgnHandle);
}
/// `CloseRgn` (trap `0xA8DB`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8DB",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeRgn` (trap `0xA8D9`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeRgn")] pub fn DisposeRgn(rh: RgnHandle);
}
/// `DisposeRgn` (trap `0xA8D9`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8D9",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetEmptyRgn` (trap `0xA8DD`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEmptyRgn")] pub fn SetEmptyRgn(rh: RgnHandle);
}
/// `SetEmptyRgn` (trap `0xA8DD`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetEmptyRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8DD",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetRectRgn` (trap `0xA8DE`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetRectRgn")] pub fn SetRectRgn(rh: RgnHandle, left: INTEGER, top: INTEGER, right: INTEGER, bottom: INTEGER);
}
/// `SetRectRgn` (trap `0xA8DE`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetRectRgn(rh: RgnHandle, left: INTEGER, top: INTEGER, right: INTEGER, bottom: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0xA8DE",
        a0 = in(reg) rh as usize as u32,
        a1 = in(reg) left as u16,
        a2 = in(reg) top as u16,
        a3 = in(reg) right as u16,
        a4 = in(reg) bottom as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RectRgn` (trap `0xA8DF`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectRgn")] pub fn RectRgn(rh: RgnHandle, rect: *const Rect);
}
/// `RectRgn` (trap `0xA8DF`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectRgn(rh: RgnHandle, rect: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8DF",
        a0 = in(reg) rh as usize as u32,
        a1 = in(reg) rect as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OffsetRgn` (trap `0xA8E0`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OffsetRgn")] pub fn OffsetRgn(rh: RgnHandle, dh: INTEGER, dv: INTEGER);
}
/// `OffsetRgn` (trap `0xA8E0`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OffsetRgn(rh: RgnHandle, dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8E0",
        a0 = in(reg) rh as usize as u32,
        a1 = in(reg) dh as u16,
        a2 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PtInRgn` (trap `0xA8E8`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInRgn(p: Point, rh: RgnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInRgn")] fn PtInRgn(p: Point, rh: RgnHandle) -> u32; }
    let __r = PtInRgn(p, rh);
    __r as Boolean
}
/// `PtInRgn` (trap `0xA8E8`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInRgn(p: Point, rh: RgnHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8E8",
        "move.w (%sp)+, %d0",
        a0 = in(reg) p as u32,
        a1 = in(reg) rh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsetRgn` (trap `0xA8E1`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsetRgn")] pub fn InsetRgn(rh: RgnHandle, dh: INTEGER, dv: INTEGER);
}
/// `InsetRgn` (trap `0xA8E1`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsetRgn(rh: RgnHandle, dh: INTEGER, dv: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8E1",
        a0 = in(reg) rh as usize as u32,
        a1 = in(reg) dh as u16,
        a2 = in(reg) dv as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SectRgn` (trap `0xA8E4`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SectRgn")] pub fn SectRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle);
}
/// `SectRgn` (trap `0xA8E4`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SectRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8E4",
        a0 = in(reg) s1 as usize as u32,
        a1 = in(reg) s2 as usize as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnionRgn` (trap `0xA8E5`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnionRgn")] pub fn UnionRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle);
}
/// `UnionRgn` (trap `0xA8E5`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnionRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8E5",
        a0 = in(reg) s1 as usize as u32,
        a1 = in(reg) s2 as usize as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DiffRgn` (trap `0xA8E6`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DiffRgn")] pub fn DiffRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle);
}
/// `DiffRgn` (trap `0xA8E6`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DiffRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8E6",
        a0 = in(reg) s1 as usize as u32,
        a1 = in(reg) s2 as usize as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XorRgn` (trap `0xA8E7`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XorRgn")] pub fn XorRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle);
}
/// `XorRgn` (trap `0xA8E7`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn XorRgn(s1: RgnHandle, s2: RgnHandle, dest: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8E7",
        a0 = in(reg) s1 as usize as u32,
        a1 = in(reg) s2 as usize as u32,
        a2 = in(reg) dest as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `RectInRgn` (trap `0xA8E9`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RectInRgn(rp: *const Rect, rh: RgnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectInRgn")] fn RectInRgn(rp: *const Rect, rh: RgnHandle) -> u32; }
    let __r = RectInRgn(rp, rh);
    __r as Boolean
}
/// `RectInRgn` (trap `0xA8E9`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectInRgn(rp: *const Rect, rh: RgnHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rp as usize as u32,
        a1 = in(reg) rh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `EqualRgn` (trap `0xA8E3`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EqualRgn(r1: RgnHandle, r2: RgnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EqualRgn")] fn EqualRgn(r1: RgnHandle, r2: RgnHandle) -> u32; }
    let __r = EqualRgn(r1, r2);
    __r as Boolean
}
/// `EqualRgn` (trap `0xA8E3`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EqualRgn(r1: RgnHandle, r2: RgnHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8E3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) r1 as usize as u32,
        a1 = in(reg) r2 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `EmptyRgn` (trap `0xA8E2`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EmptyRgn(rh: RgnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EmptyRgn")] fn EmptyRgn(rh: RgnHandle) -> u32; }
    let __r = EmptyRgn(rh);
    __r as Boolean
}
/// `EmptyRgn` (trap `0xA8E2`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EmptyRgn(rh: RgnHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA8E2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrameRect` (trap `0xA8A1`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrameRect")] pub fn FrameRect(r: *const Rect);
}
/// `FrameRect` (trap `0xA8A1`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FrameRect(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8A1",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintRect` (trap `0xA8A2`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintRect")] pub fn PaintRect(r: *const Rect);
}
/// `PaintRect` (trap `0xA8A2`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintRect(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8A2",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EraseRect` (trap `0xA8A3`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EraseRect")] pub fn EraseRect(r: *const Rect);
}
/// `EraseRect` (trap `0xA8A3`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EraseRect(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8A3",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertRect` (trap `0xA8A4`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertRect")] pub fn InvertRect(r: *const Rect);
}
/// `InvertRect` (trap `0xA8A4`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertRect(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8A4",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillRect` (trap `0xA8A5`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillRect")] pub fn FillRect(r: *const Rect, pat: *const Pattern);
}
/// `FillRect` (trap `0xA8A5`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillRect(r: *const Rect, pat: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8A5",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) pat as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrameOval` (trap `0xA8B7`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrameOval")] pub fn FrameOval(r: *const Rect);
}
/// `FrameOval` (trap `0xA8B7`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FrameOval(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8B7",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintOval` (trap `0xA8B8`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintOval")] pub fn PaintOval(r: *const Rect);
}
/// `PaintOval` (trap `0xA8B8`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintOval(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8B8",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EraseOval` (trap `0xA8B9`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EraseOval")] pub fn EraseOval(r: *const Rect);
}
/// `EraseOval` (trap `0xA8B9`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EraseOval(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8B9",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertOval` (trap `0xA8BA`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertOval")] pub fn InvertOval(r: *const Rect);
}
/// `InvertOval` (trap `0xA8BA`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertOval(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8BA",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillOval` (trap `0xA8BB`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillOval")] pub fn FillOval(r: *const Rect, pat: *const Pattern);
}
/// `FillOval` (trap `0xA8BB`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillOval(r: *const Rect, pat: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8BB",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) pat as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrameRoundRect` (trap `0xA8B0`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrameRoundRect")] pub fn FrameRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER);
}
/// `FrameRoundRect` (trap `0xA8B0`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FrameRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8B0",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) ow as u16,
        a2 = in(reg) oh as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintRoundRect` (trap `0xA8B1`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintRoundRect")] pub fn PaintRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER);
}
/// `PaintRoundRect` (trap `0xA8B1`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8B1",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) ow as u16,
        a2 = in(reg) oh as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EraseRoundRect` (trap `0xA8B2`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EraseRoundRect")] pub fn EraseRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER);
}
/// `EraseRoundRect` (trap `0xA8B2`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EraseRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8B2",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) ow as u16,
        a2 = in(reg) oh as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertRoundRect` (trap `0xA8B3`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertRoundRect")] pub fn InvertRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER);
}
/// `InvertRoundRect` (trap `0xA8B3`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8B3",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) ow as u16,
        a2 = in(reg) oh as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillRoundRect` (trap `0xA8B4`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillRoundRect")] pub fn FillRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER, pat: *const Pattern);
}
/// `FillRoundRect` (trap `0xA8B4`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillRoundRect(r: *const Rect, ow: INTEGER, oh: INTEGER, pat: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA8B4",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) ow as u16,
        a2 = in(reg) oh as u16,
        a3 = in(reg) pat as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrameArc` (trap `0xA8BE`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrameArc")] pub fn FrameArc(r: *const Rect, start: INTEGER, angle: INTEGER);
}
/// `FrameArc` (trap `0xA8BE`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FrameArc(r: *const Rect, start: INTEGER, angle: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8BE",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) start as u16,
        a2 = in(reg) angle as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintArc` (trap `0xA8BF`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintArc")] pub fn PaintArc(r: *const Rect, start: INTEGER, angle: INTEGER);
}
/// `PaintArc` (trap `0xA8BF`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintArc(r: *const Rect, start: INTEGER, angle: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8BF",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) start as u16,
        a2 = in(reg) angle as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EraseArc` (trap `0xA8C0`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EraseArc")] pub fn EraseArc(r: *const Rect, start: INTEGER, angle: INTEGER);
}
/// `EraseArc` (trap `0xA8C0`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EraseArc(r: *const Rect, start: INTEGER, angle: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8C0",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) start as u16,
        a2 = in(reg) angle as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertArc` (trap `0xA8C1`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertArc")] pub fn InvertArc(r: *const Rect, start: INTEGER, angle: INTEGER);
}
/// `InvertArc` (trap `0xA8C1`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertArc(r: *const Rect, start: INTEGER, angle: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8C1",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) start as u16,
        a2 = in(reg) angle as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillArc` (trap `0xA8C2`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillArc")] pub fn FillArc(r: *const Rect, start: INTEGER, angle: INTEGER, pat: *const Pattern);
}
/// `FillArc` (trap `0xA8C2`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillArc(r: *const Rect, start: INTEGER, angle: INTEGER, pat: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA8C2",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) start as u16,
        a2 = in(reg) angle as u16,
        a3 = in(reg) pat as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrameRgn` (trap `0xA8D2`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrameRgn")] pub fn FrameRgn(rh: RgnHandle);
}
/// `FrameRgn` (trap `0xA8D2`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FrameRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8D2",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintRgn` (trap `0xA8D3`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintRgn")] pub fn PaintRgn(rh: RgnHandle);
}
/// `PaintRgn` (trap `0xA8D3`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8D3",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EraseRgn` (trap `0xA8D4`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EraseRgn")] pub fn EraseRgn(rh: RgnHandle);
}
/// `EraseRgn` (trap `0xA8D4`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EraseRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8D4",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertRgn` (trap `0xA8D5`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertRgn")] pub fn InvertRgn(rh: RgnHandle);
}
/// `InvertRgn` (trap `0xA8D5`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertRgn(rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8D5",
        a0 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillRgn` (trap `0xA8D6`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillRgn")] pub fn FillRgn(rh: RgnHandle, pat: *const Pattern);
}
/// `FillRgn` (trap `0xA8D6`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillRgn(rh: RgnHandle, pat: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8D6",
        a0 = in(reg) rh as usize as u32,
        a1 = in(reg) pat as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FramePoly` (trap `0xA8C6`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FramePoly")] pub fn FramePoly(poly: PolyHandle);
}
/// `FramePoly` (trap `0xA8C6`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FramePoly(poly: PolyHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8C6",
        a0 = in(reg) poly as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintPoly` (trap `0xA8C7`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintPoly")] pub fn PaintPoly(poly: PolyHandle);
}
/// `PaintPoly` (trap `0xA8C7`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintPoly(poly: PolyHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8C7",
        a0 = in(reg) poly as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ErasePoly` (trap `0xA8C8`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ErasePoly")] pub fn ErasePoly(poly: PolyHandle);
}
/// `ErasePoly` (trap `0xA8C8`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ErasePoly(poly: PolyHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8C8",
        a0 = in(reg) poly as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertPoly` (trap `0xA8C9`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertPoly")] pub fn InvertPoly(poly: PolyHandle);
}
/// `InvertPoly` (trap `0xA8C9`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertPoly(poly: PolyHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8C9",
        a0 = in(reg) poly as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillPoly` (trap `0xA8CA`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillPoly")] pub fn FillPoly(poly: PolyHandle, pat: *const Pattern);
}
/// `FillPoly` (trap `0xA8CA`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillPoly(poly: PolyHandle, pat: *const Pattern) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8CA",
        a0 = in(reg) poly as usize as u32,
        a1 = in(reg) pat as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetStdProcs` (trap `0xA8EA`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetStdProcs")] pub fn SetStdProcs(procs: *mut QDProcs);
}
/// `SetStdProcs` (trap `0xA8EA`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetStdProcs(procs: *mut QDProcs) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA8EA",
        a0 = in(reg) procs as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdArc` (trap `0xA8BD`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdArc")] pub fn StdArc(verb: GrafVerb, r: *const Rect, starta: INTEGER, arca: INTEGER);
}
/// `StdArc` (trap `0xA8BD`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdArc(verb: GrafVerb, r: *const Rect, starta: INTEGER, arca: INTEGER) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xA8BD",
        a0 = in(reg_data) verb as u8,
        a1 = in(reg) r as usize as u32,
        a2 = in(reg) starta as u16,
        a3 = in(reg) arca as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdBits` (trap `0xA8EB`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdBits")] pub fn StdBits(srcbmp: *const BitMap, srcrp: *const Rect, dstrp: *const Rect, mode: INTEGER, mask: RgnHandle);
}
/// `StdBits` (trap `0xA8EB`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdBits(srcbmp: *const BitMap, srcrp: *const Rect, dstrp: *const Rect, mode: INTEGER, mask: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0xA8EB",
        a0 = in(reg) srcbmp as usize as u32,
        a1 = in(reg) srcrp as usize as u32,
        a2 = in(reg) dstrp as usize as u32,
        a3 = in(reg) mode as u16,
        a4 = in(reg) mask as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdLine` (trap `0xA890`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdLine")] pub fn StdLine(p: Point);
}
/// `StdLine` (trap `0xA890`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdLine(p: Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA890",
        a0 = in(reg) p as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdOval` (trap `0xA8B6`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdOval")] pub fn StdOval(v: GrafVerb, rp: *const Rect);
}
/// `StdOval` (trap `0xA8B6`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdOval(v: GrafVerb, rp: *const Rect) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8B6",
        a0 = in(reg_data) v as u8,
        a1 = in(reg) rp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdComment` (trap `0xA8F1`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdComment")] pub fn StdComment(kind: INTEGER, size: INTEGER, hand: Handle);
}
/// `StdComment` (trap `0xA8F1`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdComment(kind: INTEGER, size: INTEGER, hand: Handle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA8F1",
        a0 = in(reg) kind as u16,
        a1 = in(reg) size as u16,
        a2 = in(reg) hand as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdGetPic` (trap `0xA8EE`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdGetPic")] pub fn StdGetPic(dp: *mut c_void, bc: INTEGER);
}
/// `StdGetPic` (trap `0xA8EE`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdGetPic(dp: *mut c_void, bc: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA8EE",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) bc as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdPutPic` (trap `0xA8F0`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdPutPic")] pub fn StdPutPic(sp: *const c_void, bc: INTEGER);
}
/// `StdPutPic` (trap `0xA8F0`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdPutPic(sp: *const c_void, bc: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA8F0",
        a0 = in(reg) sp as usize as u32,
        a1 = in(reg) bc as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdPoly` (trap `0xA8C5`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdPoly")] pub fn StdPoly(verb: GrafVerb, ph: PolyHandle);
}
/// `StdPoly` (trap `0xA8C5`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdPoly(verb: GrafVerb, ph: PolyHandle) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8C5",
        a0 = in(reg_data) verb as u8,
        a1 = in(reg) ph as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdRRect` (trap `0xA8AF`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdRRect")] pub fn StdRRect(verb: GrafVerb, r: *const Rect, width: INTEGER, height: INTEGER);
}
/// `StdRRect` (trap `0xA8AF`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdRRect(verb: GrafVerb, r: *const Rect, width: INTEGER, height: INTEGER) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xA8AF",
        a0 = in(reg_data) verb as u8,
        a1 = in(reg) r as usize as u32,
        a2 = in(reg) width as u16,
        a3 = in(reg) height as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdRect` (trap `0xA8A0`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdRect")] pub fn StdRect(v: GrafVerb, rp: *const Rect);
}
/// `StdRect` (trap `0xA8A0`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdRect(v: GrafVerb, rp: *const Rect) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8A0",
        a0 = in(reg_data) v as u8,
        a1 = in(reg) rp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdRgn` (trap `0xA8D1`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdRgn")] pub fn StdRgn(verb: GrafVerb, rgn: RgnHandle);
}
/// `StdRgn` (trap `0xA8D1`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdRgn(verb: GrafVerb, rgn: RgnHandle) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8D1",
        a0 = in(reg_data) verb as u8,
        a1 = in(reg) rgn as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdText` (trap `0xA882`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdText")] pub fn StdText(n: INTEGER, textbufp: Ptr, num: Point, den: Point);
}
/// `StdText` (trap `0xA882`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdText(n: INTEGER, textbufp: Ptr, num: Point, den: Point) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA882",
        a0 = in(reg) n as u16,
        a1 = in(reg) textbufp as usize as u32,
        a2 = in(reg) num as u32,
        a3 = in(reg) den as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `StdTxMeas` (trap `0xA8ED`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StdTxMeas(n: INTEGER, p: Ptr, nump: *mut Point, denp: *mut Point, finfop: *mut FontInfo) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdTxMeas")] fn StdTxMeas(n: INTEGER, p: Ptr, nump: *mut Point, denp: *mut Point, finfop: *mut FontInfo) -> u32; }
    let __r = StdTxMeas(n, p, nump, denp, finfop);
    __r as INTEGER
}
/// `StdTxMeas` (trap `0xA8ED`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdTxMeas(n: INTEGER, p: Ptr, nump: *mut Point, denp: *mut Point, finfop: *mut FontInfo) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0xA8ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) n as u16,
        a1 = in(reg) p as usize as u32,
        a2 = in(reg) nump as usize as u32,
        a3 = in(reg) denp as usize as u32,
        a4 = in(reg) finfop as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MeasureText` (trap `0xA837`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MeasureText")] pub fn MeasureText(n: INTEGER, text: Ptr, chars: Ptr);
}
/// `MeasureText` (trap `0xA837`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MeasureText(n: INTEGER, text: Ptr, chars: Ptr) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA837",
        a0 = in(reg) n as u16,
        a1 = in(reg) text as usize as u32,
        a2 = in(reg) chars as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextFont` (trap `0xA887`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextFont")] pub fn TextFont(f: INTEGER);
}
/// `TextFont` (trap `0xA887`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextFont(f: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA887",
        a0 = in(reg) f as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextFace` (trap `0xA888`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextFace")] pub fn TextFace(thef: INTEGER);
}
/// `TextFace` (trap `0xA888`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextFace(thef: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA888",
        a0 = in(reg) thef as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMode` (trap `0xA889`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMode")] pub fn TextMode(m: INTEGER);
}
/// `TextMode` (trap `0xA889`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextMode(m: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA889",
        a0 = in(reg) m as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextSize` (trap `0xA88A`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextSize")] pub fn TextSize(s: INTEGER);
}
/// `TextSize` (trap `0xA88A`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextSize(s: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA88A",
        a0 = in(reg) s as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpaceExtra` (trap `0xA88E`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpaceExtra")] pub fn SpaceExtra(e: Fixed);
}
/// `SpaceExtra` (trap `0xA88E`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpaceExtra(e: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA88E",
        a0 = in(reg) e as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawChar` (trap `0xA883`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawChar")] pub fn DrawChar(thec: CharParameter);
}
/// `DrawChar` (trap `0xA883`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawChar(thec: CharParameter) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA883",
        a0 = in(reg) thec as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawString` (trap `0xA884`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawString")] pub fn DrawString(s: ConstStringPtr);
}
/// `DrawString` (trap `0xA884`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawString(s: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA884",
        a0 = in(reg) s as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawText` (trap `0xA885`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawText")] pub fn DrawText(tb: Ptr, fb: INTEGER, bc: INTEGER);
}
/// `DrawText` (trap `0xA885`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawText(tb: Ptr, fb: INTEGER, bc: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA885",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) fb as u16,
        a2 = in(reg) bc as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CharWidth` (trap `0xA88D`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CharWidth(thec: CharParameter) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharWidth")] fn CharWidth(thec: CharParameter) -> u32; }
    let __r = CharWidth(thec);
    __r as INTEGER
}
/// `CharWidth` (trap `0xA88D`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharWidth(thec: CharParameter) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA88D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thec as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `StringWidth` (trap `0xA88C`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StringWidth(s: ConstStringPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringWidth")] fn StringWidth(s: ConstStringPtr) -> u32; }
    let __r = StringWidth(s);
    __r as INTEGER
}
/// `StringWidth` (trap `0xA88C`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StringWidth(s: ConstStringPtr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA88C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TextWidth` (trap `0xA886`), from the SDK's `QuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TextWidth(tb: Ptr, fb: INTEGER, bc: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextWidth")] fn TextWidth(tb: Ptr, fb: INTEGER, bc: INTEGER) -> u32; }
    let __r = TextWidth(tb, fb, bc);
    __r as INTEGER
}
/// `TextWidth` (trap `0xA886`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextWidth(tb: Ptr, fb: INTEGER, bc: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA886",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) fb as u16,
        a2 = in(reg) bc as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetFontInfo` (trap `0xA88B`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFontInfo")] pub fn GetFontInfo(ip: *mut FontInfo);
}
/// `GetFontInfo` (trap `0xA88B`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFontInfo(ip: *mut FontInfo) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA88B",
        a0 = in(reg) ip as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCPixel` (trap `0xAA17`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCPixel")] pub fn GetCPixel(h: INTEGER, v: INTEGER, colorp: *mut RGBColor);
}
/// `GetCPixel` (trap `0xAA17`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCPixel(h: INTEGER, v: INTEGER, colorp: *mut RGBColor) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA17",
        a0 = in(reg) h as u16,
        a1 = in(reg) v as u16,
        a2 = in(reg) colorp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetCPixel` (trap `0xAA16`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCPixel")] pub fn SetCPixel(h: INTEGER, v: INTEGER, colorp: *mut RGBColor);
}
/// `SetCPixel` (trap `0xAA16`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCPixel(h: INTEGER, v: INTEGER, colorp: *mut RGBColor) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA16",
        a0 = in(reg) h as u16,
        a1 = in(reg) v as u16,
        a2 = in(reg) colorp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SeedCFill` (trap `0xAA50`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SeedCFill")] pub fn SeedCFill(srcbp: *mut BitMap, dstbp: *mut BitMap, srcrp: *const Rect, dstrp: *const Rect, seedh: INTEGER, seedv: INTEGER, matchprocp: ProcPtr, matchdata: LONGINT);
}
/// `SeedCFill` (trap `0xAA50`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SeedCFill(srcbp: *mut BitMap, dstbp: *mut BitMap, srcrp: *const Rect, dstrp: *const Rect, seedh: INTEGER, seedv: INTEGER, matchprocp: ProcPtr, matchdata: LONGINT) {
    let __a: [u32; 8] = [srcbp as usize as u32, dstbp as usize as u32, srcrp as usize as u32, dstrp as usize as u32, seedh as i32 as u32, seedv as i32 as u32, ::core::mem::transmute::<ProcPtr, u32>(matchprocp), matchdata as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0xAA50",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CalcCMask` (trap `0xAA4F`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CalcCMask")] pub fn CalcCMask(srcbp: *mut BitMap, dstbp: *mut BitMap, srcrp: *const Rect, dstrp: *const Rect, seedrgbp: *mut RGBColor, matchprocp: ProcPtr, matchdata: LONGINT);
}
/// `CalcCMask` (trap `0xAA4F`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CalcCMask(srcbp: *mut BitMap, dstbp: *mut BitMap, srcrp: *const Rect, dstrp: *const Rect, seedrgbp: *mut RGBColor, matchprocp: ProcPtr, matchdata: LONGINT) {
    let __a: [u32; 7] = [srcbp as usize as u32, dstbp as usize as u32, srcrp as usize as u32, dstrp as usize as u32, seedrgbp as usize as u32, ::core::mem::transmute::<ProcPtr, u32>(matchprocp), matchdata as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0xAA4F",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyDeepMask` (trap `0xAA51`), from the SDK's `QuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyDeepMask")] pub fn CopyDeepMask(srcBits: *const BitMap, maskBits: *const BitMap, dstBits: *const BitMap, srcRect: *const Rect, maskRect: *const Rect, dstRect: *const Rect, mode: INTEGER, maskRgn: RgnHandle);
}
/// `CopyDeepMask` (trap `0xAA51`), from the SDK's `QuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyDeepMask(srcBits: *const BitMap, maskBits: *const BitMap, dstBits: *const BitMap, srcRect: *const Rect, maskRect: *const Rect, dstRect: *const Rect, mode: INTEGER, maskRgn: RgnHandle) {
    let __a: [u32; 8] = [srcBits as usize as u32, maskBits as usize as u32, dstBits as usize as u32, srcRect as usize as u32, maskRect as usize as u32, dstRect as usize as u32, mode as i32 as u32, maskRgn as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0xAA51",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `EnterMovies`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EnterMovies() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnterMovies")] fn EnterMovies() -> u32; }
    let __r = EnterMovies();
    __r as OSErr
}
/// `EnterMovies`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EnterMovies() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7001, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ExitMovies`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExitMovies")] pub fn ExitMovies();
}
/// `ExitMovies`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ExitMovies() {
    ::core::arch::asm!(
        ".short 0x7002, 0xAAAA",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoviesTask`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoviesTask")] pub fn MoviesTask(movie: Movie, maxmillisecs: LONGINT);
}
/// `MoviesTask`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoviesTask(movie: Movie, maxmillisecs: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7005, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg) maxmillisecs as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PrerollMovie`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrerollMovie(movie: Movie, time: TimeValue, rate: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrerollMovie")] fn PrerollMovie(movie: Movie, time: TimeValue, rate: Fixed) -> u32; }
    let __r = PrerollMovie(movie, time, rate);
    __r as OSErr
}
/// `PrerollMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrerollMovie(movie: Movie, time: TimeValue, rate: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7006, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) rate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieActive`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieActive")] pub fn SetMovieActive(movie: Movie, active: Boolean);
}
/// `SetMovieActive`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieActive(movie: Movie, active: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7009, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg_data) active as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StartMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StartMovie")] pub fn StartMovie(movie: Movie);
}
/// `StartMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StartMovie(movie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x700B, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StopMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StopMovie")] pub fn StopMovie(movie: Movie);
}
/// `StopMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StopMovie(movie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x700C, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GoToBeginningOfMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GoToBeginningOfMovie")] pub fn GoToBeginningOfMovie(movie: Movie);
}
/// `GoToBeginningOfMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GoToBeginningOfMovie(movie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x700D, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieGWorld`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieGWorld")] pub fn SetMovieGWorld(movie: Movie, cgrafp: CGrafPtr, gdh: GDHandle);
}
/// `SetMovieGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieGWorld(movie: Movie, cgrafp: CGrafPtr, gdh: GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7016, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg) cgrafp as usize as u32,
        a2 = in(reg) gdh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `UpdateMovie`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateMovie(movie: Movie) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateMovie")] fn UpdateMovie(movie: Movie) -> u32; }
    let __r = UpdateMovie(movie);
    __r as OSErr
}
/// `UpdateMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateMovie(movie: Movie) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701F, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMovie")] pub fn DisposeMovie(movie: Movie);
}
/// `DisposeMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMovie(movie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7023, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetMovieVolume`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieVolume(movie: Movie) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieVolume")] fn GetMovieVolume(movie: Movie) -> u32; }
    let __r = GetMovieVolume(movie);
    __r as INTEGER
}
/// `GetMovieVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieVolume(movie: Movie) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x702E, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `CloseMovieFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseMovieFile(refnum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseMovieFile")] fn CloseMovieFile(refnum: INTEGER) -> u32; }
    let __r = CloseMovieFile(refnum);
    __r as OSErr
}
/// `CloseMovieFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseMovieFile(refnum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x303C, 0x00D5, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsMovieDone`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsMovieDone(movie: Movie) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsMovieDone")] fn IsMovieDone(movie: Movie) -> u32; }
    let __r = IsMovieDone(movie);
    __r as Boolean
}
/// `IsMovieDone`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsMovieDone(movie: Movie) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00DD, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `NewMovieFromFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewMovieFromFile(moviep: *mut Movie, refnum: INTEGER, residp: *mut INTEGER, resnamep: StringPtr, flags: INTEGER, datarefwaschangedp: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromFile")] fn NewMovieFromFile(moviep: *mut Movie, refnum: INTEGER, residp: *mut INTEGER, resnamep: StringPtr, flags: INTEGER, datarefwaschangedp: *mut Boolean) -> u32; }
    let __r = NewMovieFromFile(moviep, refnum, residp, resnamep, flags, datarefwaschangedp);
    __r as OSErr
}
/// `NewMovieFromFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieFromFile(moviep: *mut Movie, refnum: INTEGER, residp: *mut INTEGER, resnamep: StringPtr, flags: INTEGER, datarefwaschangedp: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x00F0, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) moviep as usize as u32,
        a1 = in(reg) refnum as u16,
        a2 = in(reg) residp as usize as u32,
        a3 = in(reg) resnamep as usize as u32,
        a4 = in(reg) flags as u16,
        a5 = in(reg) datarefwaschangedp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMoviePreferredRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePreferredRate")] pub fn GetMoviePreferredRate(movie: Movie) -> Fixed;
}
/// `GetMoviePreferredRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePreferredRate(movie: Movie) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00F3, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) movie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieBox`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieBox")] pub fn GetMovieBox(movie: Movie, boxp: *mut Rect);
}
/// `GetMovieBox`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieBox(movie: Movie, boxp: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00F9, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg) boxp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieBox`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieBox")] pub fn SetMovieBox(movie: Movie, boxp: *const Rect);
}
