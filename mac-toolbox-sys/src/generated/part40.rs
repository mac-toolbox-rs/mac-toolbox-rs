#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixATan2` (trap `0xA818`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixATan2")] pub fn FixATan2(x: LONGINT, y: LONGINT) -> Fixed;
}
/// `FixATan2` (trap `0xA818`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixATan2(x: LONGINT, y: LONGINT) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA818",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        a1 = in(reg) y as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FracCos` (trap `0xA847`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FracCos")] pub fn FracCos(x: Fixed) -> Fract;
}
/// `FracCos` (trap `0xA847`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FracCos(x: Fixed) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA847",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixRatio` (trap `0xA869`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixRatio")] pub fn FixRatio(n: INTEGER, d: INTEGER) -> Fixed;
}
/// `FixRatio` (trap `0xA869`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixRatio(n: INTEGER, d: INTEGER) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA869",
        "move.l (%sp)+, %d0",
        a0 = in(reg) n as u16,
        a1 = in(reg) d as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixMul` (trap `0xA868`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixMul")] pub fn FixMul(a: Fixed, b: Fixed) -> Fixed;
}
/// `FixMul` (trap `0xA868`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixMul(a: Fixed, b: Fixed) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA868",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        a1 = in(reg) b as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

/// `FixRound` (trap `0xA86C`), from the SDK's `ToolboxUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FixRound(x: Fixed) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixRound")] fn FixRound(x: Fixed) -> u32; }
    let __r = FixRound(x);
    __r as INTEGER
}
/// `FixRound` (trap `0xA86C`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixRound(x: Fixed) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA86C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewString` (trap `0xA906`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewString")] pub fn NewString(s: ConstStringPtr) -> StringHandle;
}
/// `NewString` (trap `0xA906`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewString(s: ConstStringPtr) -> StringHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA906",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as StringHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetString` (trap `0xA907`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetString")] pub fn SetString(h: StringHandle, s: ConstStringPtr);
}
/// `SetString` (trap `0xA907`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetString(h: StringHandle, s: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA907",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) s as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetString` (trap `0xA9BA`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetString")] pub fn GetString(i: INTEGER) -> StringHandle;
}
/// `GetString` (trap `0xA9BA`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetString(i: INTEGER) -> StringHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9BA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) i as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as StringHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIndString`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndString")] pub fn GetIndString(s: StringPtr, sid: INTEGER, index: INTEGER);
}
/// `GetIndString`, from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndString(s: StringPtr, sid: INTEGER, index: INTEGER) {
    let s = s as *mut u8;
    *s = 0;
    let h = GetResource(0x5354_5223, sid);     // 'STR#'
    if h.is_null() || (*h).is_null() { return; }
    let mut p = *h as *const u8;
    let count = *(p as *const i16);
    if index < 1 || index > count { return; }
    p = p.add(2);
    let mut i = index;
    while i > 1 { p = p.add(*p as usize + 1); i -= 1; }
    ::core::ptr::copy_nonoverlapping(p, s, *p as usize + 1);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Munger` (trap `0xA9E0`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Munger")] pub fn Munger(h: Handle, off: LONGINT, p1: Ptr, len1: LONGINT, p2: Ptr, len2: LONGINT) -> LONGINT;
}
/// `Munger` (trap `0xA9E0`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Munger(h: Handle, off: LONGINT, p1: Ptr, len1: LONGINT, p2: Ptr, len2: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0xA9E0",
        "move.l (%sp)+, %d0",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) off as u32,
        a2 = in(reg) p1 as usize as u32,
        a3 = in(reg) len1 as u32,
        a4 = in(reg) p2 as usize as u32,
        a5 = in(reg) len2 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PackBits` (trap `0xA8CF`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PackBits")] pub fn PackBits(sp: *mut Ptr, dp: *mut Ptr, len: INTEGER);
}
/// `PackBits` (trap `0xA8CF`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PackBits(sp: *mut Ptr, dp: *mut Ptr, len: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8CF",
        a0 = in(reg) sp as usize as u32,
        a1 = in(reg) dp as usize as u32,
        a2 = in(reg) len as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnpackBits` (trap `0xA8D0`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnpackBits")] pub fn UnpackBits(sp: *mut Ptr, dp: *mut Ptr, len: INTEGER);
}
/// `UnpackBits` (trap `0xA8D0`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnpackBits(sp: *mut Ptr, dp: *mut Ptr, len: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA8D0",
        a0 = in(reg) sp as usize as u32,
        a1 = in(reg) dp as usize as u32,
        a2 = in(reg) len as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `BitTst` (trap `0xA85D`), from the SDK's `ToolboxUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitTst(bp: Ptr, bn: LONGINT) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitTst")] fn BitTst(bp: Ptr, bn: LONGINT) -> u32; }
    let __r = BitTst(bp, bn);
    __r as Boolean
}
/// `BitTst` (trap `0xA85D`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitTst(bp: Ptr, bn: LONGINT) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA85D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) bp as usize as u32,
        a1 = in(reg) bn as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitSet` (trap `0xA85E`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitSet")] pub fn BitSet(bp: Ptr, bn: LONGINT);
}
/// `BitSet` (trap `0xA85E`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitSet(bp: Ptr, bn: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA85E",
        a0 = in(reg) bp as usize as u32,
        a1 = in(reg) bn as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitClr` (trap `0xA85F`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitClr")] pub fn BitClr(bp: Ptr, bn: LONGINT);
}
/// `BitClr` (trap `0xA85F`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitClr(bp: Ptr, bn: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA85F",
        a0 = in(reg) bp as usize as u32,
        a1 = in(reg) bn as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitAnd` (trap `0xA858`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitAnd")] pub fn BitAnd(a: LONGINT, b: LONGINT) -> LONGINT;
}
/// `BitAnd` (trap `0xA858`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitAnd(a: LONGINT, b: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA858",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        a1 = in(reg) b as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitOr` (trap `0xA85B`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitOr")] pub fn BitOr(a: LONGINT, b: LONGINT) -> LONGINT;
}
/// `BitOr` (trap `0xA85B`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitOr(a: LONGINT, b: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA85B",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        a1 = in(reg) b as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitXor` (trap `0xA859`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitXor")] pub fn BitXor(a: LONGINT, b: LONGINT) -> LONGINT;
}
/// `BitXor` (trap `0xA859`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitXor(a: LONGINT, b: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA859",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        a1 = in(reg) b as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitNot` (trap `0xA85A`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitNot")] pub fn BitNot(a: LONGINT) -> LONGINT;
}
/// `BitNot` (trap `0xA85A`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitNot(a: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA85A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitShift` (trap `0xA85C`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitShift")] pub fn BitShift(a: LONGINT, n: INTEGER) -> LONGINT;
}
/// `BitShift` (trap `0xA85C`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitShift(a: LONGINT, n: INTEGER) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA85C",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        a1 = in(reg) n as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

/// `HiWord` (trap `0xA86A`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiWord(a: LONGINT) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA86A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) a as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `LoWord` (trap `0xA86B`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoWord(a: LONGINT) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA86B",
        "move.w (%sp)+, %d0",
        a0 = in(reg) a as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `LongMul` (trap `0xA867`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LongMul(a: LONGINT, b: LONGINT, c: *mut Int64Bit) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA867",
        a0 = in(reg) a as u32,
        a1 = in(reg) b as u32,
        a2 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPattern` (trap `0xA9B8`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPattern")] pub fn GetPattern(id: INTEGER) -> PatHandle;
}
/// `GetPattern` (trap `0xA9B8`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPattern(id: INTEGER) -> PatHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9B8",
        "move.l (%sp)+, %d0",
        a0 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PatHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIndPattern`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndPattern")] pub fn GetIndPattern(op: *mut Byte, plistid: INTEGER, index: INTEGER);
}
/// `GetIndPattern`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetIndPattern(op: *mut Byte, plistid: INTEGER, index: INTEGER) {
    extern "C" { fn __mtb_GetIndPattern(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_GetIndPattern(op as usize as u32, plistid as i32 as u32, index as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCursor` (trap `0xA9B9`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCursor")] pub fn GetCursor(id: INTEGER) -> CursHandle;
}
/// `GetCursor` (trap `0xA9B9`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCursor(id: INTEGER) -> CursHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9B9",
        "move.l (%sp)+, %d0",
        a0 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CursHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPicture` (trap `0xA9BC`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPicture")] pub fn GetPicture(id: INTEGER) -> PicHandle;
}
/// `GetPicture` (trap `0xA9BC`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPicture(id: INTEGER) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9BC",
        "move.l (%sp)+, %d0",
        a0 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeltaPoint` (trap `0xA94F`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeltaPoint")] pub fn DeltaPoint(a: Point, b: Point) -> LONGINT;
}
/// `DeltaPoint` (trap `0xA94F`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeltaPoint(a: Point, b: Point) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA94F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u32,
        a1 = in(reg) b as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SlopeFromAngle` (trap `0xA8BC`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SlopeFromAngle")] pub fn SlopeFromAngle(a: INTEGER) -> Fixed;
}
/// `SlopeFromAngle` (trap `0xA8BC`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SlopeFromAngle(a: INTEGER) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA8BC",
        "move.l (%sp)+, %d0",
        a0 = in(reg) a as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

/// `AngleFromSlope` (trap `0xA8C4`), from the SDK's `ToolboxUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AngleFromSlope(s: Fixed) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AngleFromSlope")] fn AngleFromSlope(s: Fixed) -> u32; }
    let __r = AngleFromSlope(s);
    __r as INTEGER
}
/// `AngleFromSlope` (trap `0xA8C4`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AngleFromSlope(s: Fixed) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA8C4",
        "move.w (%sp)+, %d0",
        a0 = in(reg) s as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FracMul` (trap `0xA84A`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FracMul")] pub fn FracMul(x: Fract, y: Fract) -> Fract;
}
/// `FracMul` (trap `0xA84A`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FracMul(x: Fract, y: Fract) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA84A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        a1 = in(reg) y as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixDiv` (trap `0xA84D`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixDiv")] pub fn FixDiv(x: Fixed, y: Fixed) -> Fixed;
}
/// `FixDiv` (trap `0xA84D`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixDiv(x: Fixed, y: Fixed) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA84D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        a1 = in(reg) y as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FracDiv` (trap `0xA84B`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FracDiv")] pub fn FracDiv(x: Fract, y: Fract) -> Fract;
}
/// `FracDiv` (trap `0xA84B`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FracDiv(x: Fract, y: Fract) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA84B",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        a1 = in(reg) y as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Long2Fix` (trap `0xA83F`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Long2Fix")] pub fn Long2Fix(x: LONGINT) -> Fixed;
}
/// `Long2Fix` (trap `0xA83F`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Long2Fix(x: LONGINT) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA83F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Fix2Long` (trap `0xA840`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Fix2Long")] pub fn Fix2Long(x: Fixed) -> LONGINT;
}
/// `Fix2Long` (trap `0xA840`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Fix2Long(x: Fixed) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA840",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Fix2Frac` (trap `0xA841`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Fix2Frac")] pub fn Fix2Frac(x: Fixed) -> Fract;
}
/// `Fix2Frac` (trap `0xA841`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Fix2Frac(x: Fixed) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA841",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Frac2Fix` (trap `0xA842`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Frac2Fix")] pub fn Frac2Fix(x: Fract) -> Fixed;
}
/// `Frac2Fix` (trap `0xA842`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Frac2Fix(x: Fract) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA842",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

/// `R_X2Fix` (trap `0xA844`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn R_X2Fix(x: *mut extended80) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA844",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

/// `R_X2Frac` (trap `0xA846`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn R_X2Frac(x: *mut extended80) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA846",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Fix2X`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Fix2X")] pub fn Fix2X(x: Fixed) -> f64;
}
/// `Fix2X`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Fix2X(x: Fixed) -> f64 {
    extern "C" { fn __mtb_Fix2X(_r: u32, _a0: u32); }
    let mut __r = ::core::mem::MaybeUninit::<f64>::uninit();
    __mtb_Fix2X(__r.as_mut_ptr() as usize as u32, x as u32);
    __r.assume_init()
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `X2Fix`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_X2Fix")] pub fn X2Fix(x: f64) -> Fixed;
}
/// `X2Fix`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn X2Fix(x: f64) -> Fixed {
    extern "C" { fn __mtb_X2Fix(_a0: u32) -> u32; }
    let __r = __mtb_X2Fix(&x as *const f64 as usize as u32);
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Frac2X`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Frac2X")] pub fn Frac2X(x: Fract) -> f64;
}
/// `Frac2X`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Frac2X(x: Fract) -> f64 {
    extern "C" { fn __mtb_Frac2X(_r: u32, _a0: u32); }
    let mut __r = ::core::mem::MaybeUninit::<f64>::uninit();
    __mtb_Frac2X(__r.as_mut_ptr() as usize as u32, x as u32);
    __r.assume_init()
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `X2Frac`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_X2Frac")] pub fn X2Frac(x: f64) -> Fract;
}
/// `X2Frac`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn X2Frac(x: f64) -> Fract {
    extern "C" { fn __mtb_X2Frac(_a0: u32) -> u32; }
    let __r = __mtb_X2Frac(&x as *const f64 as usize as u32);
    __r as Fract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideAdd`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideAdd")] pub fn WideAdd(target: *mut wide, source: *const wide) -> *mut wide;
}
/// `WideAdd`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideAdd(target: *mut wide, source: *const wide) -> *mut wide {
    extern "C" { fn __mtb_WideAdd(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_WideAdd(target as usize as u32, source as usize as u32);
    __r as usize as *mut wide
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideSubtract`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideSubtract")] pub fn WideSubtract(target: *mut wide, source: *const wide) -> *mut wide;
}
/// `WideSubtract`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideSubtract(target: *mut wide, source: *const wide) -> *mut wide {
    extern "C" { fn __mtb_WideSubtract(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_WideSubtract(target as usize as u32, source as usize as u32);
    __r as usize as *mut wide
}

/// `WideCompare`, from the SDK's `ToolboxUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WideCompare(target: *const wide, source: *const wide) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideCompare")] fn WideCompare(target: *const wide, source: *const wide) -> u32; }
    let __r = WideCompare(target, source);
    __r as INTEGER
}
/// `WideCompare`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideCompare(target: *const wide, source: *const wide) -> INTEGER {
    extern "C" { fn __mtb_WideCompare(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_WideCompare(target as usize as u32, source as usize as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideNegate`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideNegate")] pub fn WideNegate(target: *mut wide) -> *mut wide;
}
/// `WideNegate`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideNegate(target: *mut wide) -> *mut wide {
    extern "C" { fn __mtb_WideNegate(_a0: u32) -> u32; }
    let __r = __mtb_WideNegate(target as usize as u32);
    __r as usize as *mut wide
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideShift`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideShift")] pub fn WideShift(target: *mut wide, shift: i32) -> *mut wide;
}
/// `WideShift`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideShift(target: *mut wide, shift: i32) -> *mut wide {
    extern "C" { fn __mtb_WideShift(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_WideShift(target as usize as u32, shift as u32);
    __r as usize as *mut wide
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideSquareRoot`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideSquareRoot")] pub fn WideSquareRoot(source: *const wide) -> u32;
}
/// `WideSquareRoot`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideSquareRoot(source: *const wide) -> u32 {
    extern "C" { fn __mtb_WideSquareRoot(_a0: u32) -> u32; }
    let __r = __mtb_WideSquareRoot(source as usize as u32);
    __r as u32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideMultiply`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideMultiply")] pub fn WideMultiply(multiplicand: i32, multiplier: i32, target: *mut wide) -> *mut wide;
}
/// `WideMultiply`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideMultiply(multiplicand: i32, multiplier: i32, target: *mut wide) -> *mut wide {
    extern "C" { fn __mtb_WideMultiply(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_WideMultiply(multiplicand as u32, multiplier as u32, target as usize as u32);
    __r as usize as *mut wide
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideDivide`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideDivide")] pub fn WideDivide(dividend: *const wide, divisor: i32, remainder: *mut i32) -> i32;
}
/// `WideDivide`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideDivide(dividend: *const wide, divisor: i32, remainder: *mut i32) -> i32 {
    extern "C" { fn __mtb_WideDivide(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_WideDivide(dividend as usize as u32, divisor as u32, remainder as usize as u32);
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideWideDivide`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideWideDivide")] pub fn WideWideDivide(dividend: *mut wide, divisor: i32, remainder: *mut i32) -> *mut wide;
}
/// `WideWideDivide`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideWideDivide(dividend: *mut wide, divisor: i32, remainder: *mut i32) -> *mut wide {
    extern "C" { fn __mtb_WideWideDivide(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_WideWideDivide(dividend as usize as u32, divisor as u32, remainder as usize as u32);
    __r as usize as *mut wide
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WideBitShift`, from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WideBitShift")] pub fn WideBitShift(src: *mut wide, shift: i32) -> *mut wide;
}
/// `WideBitShift`, from the SDK's `ToolboxUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn WideBitShift(src: *mut wide, shift: i32) -> *mut wide {
    extern "C" { fn __mtb_WideBitShift(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_WideBitShift(src as usize as u32, shift as u32);
    __r as usize as *mut wide
}

/// `GetFileTypesThatAppCanNativelyOpen`, from the SDK's `Translation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFileTypesThatAppCanNativelyOpen(appVRefNumHint: i16, appSignature: OSType, nativeTypes: *mut FileType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFileTypesThatAppCanNativelyOpen")] fn GetFileTypesThatAppCanNativelyOpen(appVRefNumHint: i16, appSignature: OSType, nativeTypes: *mut FileType) -> u32; }
    let __r = GetFileTypesThatAppCanNativelyOpen(appVRefNumHint, appSignature, nativeTypes);
    __r as OSErr
}

/// `ExtendFileTypeList`, from the SDK's `Translation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExtendFileTypeList(originalTypeList: *const FileType, numberOriginalTypes: i16, extendedTypeList: *mut FileType, numberExtendedTypes: *mut i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExtendFileTypeList")] fn ExtendFileTypeList(originalTypeList: *const FileType, numberOriginalTypes: i16, extendedTypeList: *mut FileType, numberExtendedTypes: *mut i16) -> u32; }
    let __r = ExtendFileTypeList(originalTypeList, numberOriginalTypes, extendedTypeList, numberExtendedTypes);
    __r as OSErr
}

/// `SetTranslationAdvertisement`, from the SDK's `Translation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTranslationAdvertisement(refNum: TranslationRefNum, advertisement: PicHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTranslationAdvertisement")] fn SetTranslationAdvertisement(refNum: TranslationRefNum, advertisement: PicHandle) -> u32; }
    let __r = SetTranslationAdvertisement(refNum, advertisement);
    __r as OSErr
}

/// `UpdateTranslationProgress`, from the SDK's `Translation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateTranslationProgress(refNum: TranslationRefNum, percentDone: i16, canceled: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateTranslationProgress")] fn UpdateTranslationProgress(refNum: TranslationRefNum, percentDone: i16, canceled: *mut Boolean) -> u32; }
    let __r = UpdateTranslationProgress(refNum, percentDone, canceled);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetURLAccessVersion`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetURLAccessVersion")] pub fn URLGetURLAccessVersion(returnVers: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLSimpleDownload`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLSimpleDownload")] pub fn URLSimpleDownload(url: *const c_char, destination: *mut FSSpec, destinationHandle: Handle, openFlags: URLOpenFlags, eventProc: URLSystemEventUPP, userContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLDownload`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLDownload")] pub fn URLDownload(urlRef: URLReference, destination: *mut FSSpec, destinationHandle: Handle, openFlags: URLOpenFlags, eventProc: URLSystemEventUPP, userContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLSimpleUpload`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLSimpleUpload")] pub fn URLSimpleUpload(url: *const c_char, source: *const FSSpec, openFlags: URLOpenFlags, eventProc: URLSystemEventUPP, userContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLUpload`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLUpload")] pub fn URLUpload(urlRef: URLReference, source: *const FSSpec, openFlags: URLOpenFlags, eventProc: URLSystemEventUPP, userContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLNewReference`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLNewReference")] pub fn URLNewReference(url: *const c_char, urlRef: *mut URLReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLDisposeReference`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLDisposeReference")] pub fn URLDisposeReference(urlRef: URLReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLOpen`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLOpen")] pub fn URLOpen(urlRef: URLReference, fileSpec: *mut FSSpec, openFlags: URLOpenFlags, notifyProc: URLNotifyUPP, eventRegister: URLEventMask, userContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLAbort`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLAbort")] pub fn URLAbort(urlRef: URLReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetDataAvailable`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetDataAvailable")] pub fn URLGetDataAvailable(urlRef: URLReference, dataSize: *mut Size) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetBuffer`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetBuffer")] pub fn URLGetBuffer(urlRef: URLReference, buffer: *mut *mut c_void, bufferSize: *mut Size) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLReleaseBuffer`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLReleaseBuffer")] pub fn URLReleaseBuffer(urlRef: URLReference, buffer: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetProperty`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetProperty")] pub fn URLGetProperty(urlRef: URLReference, property: *const c_char, propertyBuffer: *mut c_void, bufferSize: Size) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetPropertySize`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetPropertySize")] pub fn URLGetPropertySize(urlRef: URLReference, property: *const c_char, propertySize: *mut Size) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLSetProperty`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLSetProperty")] pub fn URLSetProperty(urlRef: URLReference, property: *const c_char, propertyBuffer: *mut c_void, bufferSize: Size) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetCurrentState`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetCurrentState")] pub fn URLGetCurrentState(urlRef: URLReference, state: *mut URLState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetError`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetError")] pub fn URLGetError(urlRef: URLReference, urlError: *mut OSStatus) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLIdle`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLIdle")] pub fn URLIdle() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `URLGetFileInfo`, from the SDK's `URLAccess`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_URLGetFileInfo")] pub fn URLGetFileInfo(fName: StringPtr, fType: *mut OSType, fCreator: *mut OSType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBDeviceRequest`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBDeviceRequest")] pub fn USBDeviceRequest(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBBulkWrite`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBBulkWrite")] pub fn USBBulkWrite(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBBulkRead`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBBulkRead")] pub fn USBBulkRead(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBIntRead`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBIntRead")] pub fn USBIntRead(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBIntWrite`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBIntWrite")] pub fn USBIntWrite(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBIsocRead`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBIsocRead")] pub fn USBIsocRead(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBIsocWrite`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBIsocWrite")] pub fn USBIsocWrite(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBOpenDevice`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBOpenDevice")] pub fn USBOpenDevice(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBNewInterfaceRef`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBNewInterfaceRef")] pub fn USBNewInterfaceRef(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBDisposeInterfaceRef`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBDisposeInterfaceRef")] pub fn USBDisposeInterfaceRef(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBConfigureInterface`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBConfigureInterface")] pub fn USBConfigureInterface(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBFindNextPipe`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBFindNextPipe")] pub fn USBFindNextPipe(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBSetPipePolicy`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBSetPipePolicy")] pub fn USBSetPipePolicy(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBSetConfiguration`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBSetConfiguration")] pub fn USBSetConfiguration(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBFindNextInterface`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBFindNextInterface")] pub fn USBFindNextInterface(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBFindNextAssociatedDescriptor`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBFindNextAssociatedDescriptor")] pub fn USBFindNextAssociatedDescriptor(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBFindNextInterfaceDescriptorImmediate`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBFindNextInterfaceDescriptorImmediate")] pub fn USBFindNextInterfaceDescriptorImmediate(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBFindNextEndpointDescriptorImmediate`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBFindNextEndpointDescriptorImmediate")] pub fn USBFindNextEndpointDescriptorImmediate(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetConfigurationDescriptor`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetConfigurationDescriptor")] pub fn USBGetConfigurationDescriptor(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetFullConfigurationDescriptor`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetFullConfigurationDescriptor")] pub fn USBGetFullConfigurationDescriptor(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetStringDescriptor`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetStringDescriptor")] pub fn USBGetStringDescriptor(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBControlRequest`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBControlRequest")] pub fn USBControlRequest(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBDelay`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBDelay")] pub fn USBDelay(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBAllocMem`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBAllocMem")] pub fn USBAllocMem(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBDeallocMem`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBDeallocMem")] pub fn USBDeallocMem(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetFrameNumberImmediate`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetFrameNumberImmediate")] pub fn USBGetFrameNumberImmediate(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBPortStatus`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBPortStatus")] pub fn USBPortStatus(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBResetDevice`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBResetDevice")] pub fn USBResetDevice(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBSuspendDevice`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBSuspendDevice")] pub fn USBSuspendDevice(pb: *mut USBPB) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBResumeDeviceByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBResumeDeviceByReference")] pub fn USBResumeDeviceByReference(ref_: USBReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBAbortPipeByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBAbortPipeByReference")] pub fn USBAbortPipeByReference(ref_: USBReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBResetPipeByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBResetPipeByReference")] pub fn USBResetPipeByReference(ref_: USBReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBClearPipeStallByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBClearPipeStallByReference")] pub fn USBClearPipeStallByReference(ref_: USBPipeRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBSetPipeIdleByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBSetPipeIdleByReference")] pub fn USBSetPipeIdleByReference(ref_: USBPipeRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBSetPipeActiveByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBSetPipeActiveByReference")] pub fn USBSetPipeActiveByReference(ref_: USBPipeRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetPipeStatusByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetPipeStatusByReference")] pub fn USBGetPipeStatusByReference(ref_: USBReference, state: *mut USBPipeState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetBandwidthAvailableByReference`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetBandwidthAvailableByReference")] pub fn USBGetBandwidthAvailableByReference(ref_: USBReference, avail: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetVersion`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetVersion")] pub fn USBGetVersion() -> UInt32;
}

/// `USBMakeBMRequestType`, from the SDK's `USB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn USBMakeBMRequestType(direction: UInt8, type_: UInt8, recipient: UInt8) -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBMakeBMRequestType")] fn USBMakeBMRequestType(direction: UInt8, type_: UInt8, recipient: UInt8) -> u32; }
    let __r = USBMakeBMRequestType(direction, type_, recipient);
    __r as UInt8
}

/// `HostToUSBWord`, from the SDK's `USB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HostToUSBWord(value: UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HostToUSBWord")] fn HostToUSBWord(value: UInt16) -> u32; }
    let __r = HostToUSBWord(value);
    __r as UInt16
}

/// `USBToHostWord`, from the SDK's `USB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn USBToHostWord(value: UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBToHostWord")] fn USBToHostWord(value: UInt16) -> u32; }
    let __r = USBToHostWord(value);
    __r as UInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HostToUSBLong`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HostToUSBLong")] pub fn HostToUSBLong(value: UInt32) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBToHostLong`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBToHostLong")] pub fn USBToHostLong(value: UInt32) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertInstallDeviceDriver`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertInstallDeviceDriver")] pub fn USBExpertInstallDeviceDriver(ref_: USBDeviceRef, desc: USBDeviceDescriptorPtr, hubRef: USBReference, port: UInt32, busPowerAvailable: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertInstallInterfaceDriver`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertInstallInterfaceDriver")] pub fn USBExpertInstallInterfaceDriver(ref_: USBDeviceRef, desc: USBDeviceDescriptorPtr, interfacePtr: USBInterfaceDescriptorPtr, hubRef: USBReference, busPowerAvailable: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertRemoveDeviceDriver`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertRemoveDeviceDriver")] pub fn USBExpertRemoveDeviceDriver(ref_: USBDeviceRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertRemoveInterfaceDriver`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertRemoveInterfaceDriver")] pub fn USBExpertRemoveInterfaceDriver(ref_: USBInterfaceRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertStatus`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertStatus")] pub fn USBExpertStatus(ref_: USBDeviceRef, pointer: *mut c_void, value: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertFatalError`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertFatalError")] pub fn USBExpertFatalError(ref_: USBDeviceRef, status: OSStatus, pointer: *mut c_void, value: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertStatusLevel`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertStatusLevel")] pub fn USBExpertStatusLevel(level: UInt32, ref_: USBDeviceRef, status: *mut c_char, value: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertGetStatusLevel`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertGetStatusLevel")] pub fn USBExpertGetStatusLevel() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertSetStatusLevel`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertSetStatusLevel")] pub fn USBExpertSetStatusLevel(level: UInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetDeviceDescriptor`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetDeviceDescriptor")] pub fn USBGetDeviceDescriptor(deviceRef: *mut USBDeviceRef, deviceDescriptor: *mut USBDeviceDescriptor, size: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBGetInterfaceDescriptor`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBGetInterfaceDescriptor")] pub fn USBGetInterfaceDescriptor(interfaceRef: *mut USBInterfaceRef, interfaceDescriptor: *mut USBInterfaceDescriptor, size: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBDeviceRefToBusRef`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBDeviceRefToBusRef")] pub fn USBDeviceRefToBusRef(deviceRef: *mut USBDeviceRef, busRef: *mut USBBusRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBDriverNotify`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBDriverNotify")] pub fn USBDriverNotify(reference: USBReference, mesg: USBDriverMessage, refcon: UInt32, callback: USBDriverNotificationCallbackPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBExpertNotifyParent`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBExpertNotifyParent")] pub fn USBExpertNotifyParent(reference: USBReference, pointer: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBAddDriverForFSSpec`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBAddDriverForFSSpec")] pub fn USBAddDriverForFSSpec(reference: USBReference, fileSpec: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBInstallDeviceNotification`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBInstallDeviceNotification")] pub fn USBInstallDeviceNotification(pb: *mut USBDeviceNotificationParameterBlock);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `USBRemoveDeviceNotification`, from the SDK's `USB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_USBRemoveDeviceNotification")] pub fn USBRemoveDeviceNotification(token: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateTextToUnicodeInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateTextToUnicodeInfo")] pub fn CreateTextToUnicodeInfo(iUnicodeMapping: ConstUnicodeMappingPtr, oTextToUnicodeInfo: *mut TextToUnicodeInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateTextToUnicodeInfoByEncoding`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateTextToUnicodeInfoByEncoding")] pub fn CreateTextToUnicodeInfoByEncoding(iEncoding: TextEncoding, oTextToUnicodeInfo: *mut TextToUnicodeInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateUnicodeToTextInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateUnicodeToTextInfo")] pub fn CreateUnicodeToTextInfo(iUnicodeMapping: ConstUnicodeMappingPtr, oUnicodeToTextInfo: *mut UnicodeToTextInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateUnicodeToTextInfoByEncoding`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateUnicodeToTextInfoByEncoding")] pub fn CreateUnicodeToTextInfoByEncoding(iEncoding: TextEncoding, oUnicodeToTextInfo: *mut UnicodeToTextInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateUnicodeToTextRunInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateUnicodeToTextRunInfo")] pub fn CreateUnicodeToTextRunInfo(iNumberOfMappings: ItemCount, iUnicodeMappings: *const UnicodeMapping, oUnicodeToTextInfo: *mut UnicodeToTextRunInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateUnicodeToTextRunInfoByEncoding`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateUnicodeToTextRunInfoByEncoding")] pub fn CreateUnicodeToTextRunInfoByEncoding(iNumberOfEncodings: ItemCount, iEncodings: *const TextEncoding, oUnicodeToTextInfo: *mut UnicodeToTextRunInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateUnicodeToTextRunInfoByScriptCode`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateUnicodeToTextRunInfoByScriptCode")] pub fn CreateUnicodeToTextRunInfoByScriptCode(iNumberOfScriptCodes: ItemCount, iScripts: *const ScriptCode, oUnicodeToTextInfo: *mut UnicodeToTextRunInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ChangeTextToUnicodeInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ChangeTextToUnicodeInfo")] pub fn ChangeTextToUnicodeInfo(ioTextToUnicodeInfo: TextToUnicodeInfo, iUnicodeMapping: ConstUnicodeMappingPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ChangeUnicodeToTextInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ChangeUnicodeToTextInfo")] pub fn ChangeUnicodeToTextInfo(ioUnicodeToTextInfo: UnicodeToTextInfo, iUnicodeMapping: ConstUnicodeMappingPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeTextToUnicodeInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeTextToUnicodeInfo")] pub fn DisposeTextToUnicodeInfo(ioTextToUnicodeInfo: *mut TextToUnicodeInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeUnicodeToTextInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeUnicodeToTextInfo")] pub fn DisposeUnicodeToTextInfo(ioUnicodeToTextInfo: *mut UnicodeToTextInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeUnicodeToTextRunInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeUnicodeToTextRunInfo")] pub fn DisposeUnicodeToTextRunInfo(ioUnicodeToTextRunInfo: *mut UnicodeToTextRunInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertFromTextToUnicode`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFromTextToUnicode")] pub fn ConvertFromTextToUnicode(iTextToUnicodeInfo: TextToUnicodeInfo, iSourceLen: ByteCount, iSourceStr: ConstLogicalAddress, iControlFlags: OptionBits, iOffsetCount: ItemCount, iOffsetArray: *mut ByteOffset, oOffsetCount: *mut ItemCount, oOffsetArray: *mut ByteOffset, iOutputBufLen: ByteCount, oSourceRead: *mut ByteCount, oUnicodeLen: *mut ByteCount, oUnicodeStr: *mut UniChar) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertFromUnicodeToText`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFromUnicodeToText")] pub fn ConvertFromUnicodeToText(iUnicodeToTextInfo: UnicodeToTextInfo, iUnicodeLen: ByteCount, iUnicodeStr: *const UniChar, iControlFlags: OptionBits, iOffsetCount: ItemCount, iOffsetArray: *mut ByteOffset, oOffsetCount: *mut ItemCount, oOffsetArray: *mut ByteOffset, iOutputBufLen: ByteCount, oInputRead: *mut ByteCount, oOutputLen: *mut ByteCount, oOutputStr: LogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertFromUnicodeToTextRun`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFromUnicodeToTextRun")] pub fn ConvertFromUnicodeToTextRun(iUnicodeToTextInfo: UnicodeToTextRunInfo, iUnicodeLen: ByteCount, iUnicodeStr: *const UniChar, iControlFlags: OptionBits, iOffsetCount: ItemCount, iOffsetArray: *mut ByteOffset, oOffsetCount: *mut ItemCount, oOffsetArray: *mut ByteOffset, iOutputBufLen: ByteCount, oInputRead: *mut ByteCount, oOutputLen: *mut ByteCount, oOutputStr: LogicalAddress, iEncodingRunBufLen: ItemCount, oEncodingRunOutLen: *mut ItemCount, oEncodingRuns: *mut TextEncodingRun) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertFromUnicodeToScriptCodeRun`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFromUnicodeToScriptCodeRun")] pub fn ConvertFromUnicodeToScriptCodeRun(iUnicodeToTextInfo: UnicodeToTextRunInfo, iUnicodeLen: ByteCount, iUnicodeStr: *const UniChar, iFlags: OptionBits, iOffsetCount: ItemCount, iOffsetArray: *mut ByteOffset, oOffsetCount: *mut ItemCount, oOffsetArray: *mut ByteOffset, iOutputBufLen: ByteCount, oInputRead: *mut ByteCount, oOutputLen: *mut ByteCount, oOutputStr: LogicalAddress, iScriptRunBufLen: ItemCount, oScriptRunOutLen: *mut ItemCount, oScriptCodeRuns: *mut ScriptCodeRun) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TruncateForTextToUnicode`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TruncateForTextToUnicode")] pub fn TruncateForTextToUnicode(iTextToUnicodeInfo: ConstTextToUnicodeInfo, iSourceLen: ByteCount, iSourceStr: ConstLogicalAddress, iMaxLen: ByteCount, oTruncatedLen: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TruncateForUnicodeToText`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TruncateForUnicodeToText")] pub fn TruncateForUnicodeToText(iUnicodeToTextInfo: ConstUnicodeToTextInfo, iSourceLen: ByteCount, iSourceStr: *const UniChar, iControlFlags: OptionBits, iMaxLen: ByteCount, oTruncatedLen: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertFromPStringToUnicode`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFromPStringToUnicode")] pub fn ConvertFromPStringToUnicode(iTextToUnicodeInfo: TextToUnicodeInfo, iPascalStr: ConstStr255Param, iOutputBufLen: ByteCount, oUnicodeLen: *mut ByteCount, oUnicodeStr: *mut UniChar) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertFromUnicodeToPString`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFromUnicodeToPString")] pub fn ConvertFromUnicodeToPString(iUnicodeToTextInfo: UnicodeToTextInfo, iUnicodeLen: ByteCount, iUnicodeStr: *const UniChar, oPascalStr: StringPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountUnicodeMappings`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountUnicodeMappings")] pub fn CountUnicodeMappings(iFilter: OptionBits, iFindMapping: ConstUnicodeMappingPtr, oActualCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QueryUnicodeMappings`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QueryUnicodeMappings")] pub fn QueryUnicodeMappings(iFilter: OptionBits, iFindMapping: ConstUnicodeMappingPtr, iMaxCount: ItemCount, oActualCount: *mut ItemCount, oReturnedMappings: *mut UnicodeMapping) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetFallbackUnicodeToText`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFallbackUnicodeToText")] pub fn SetFallbackUnicodeToText(iUnicodeToTextInfo: UnicodeToTextInfo, iFallback: UnicodeToTextFallbackUPP, iControlFlags: OptionBits, iInfoPtr: LogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetFallbackUnicodeToTextRun`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFallbackUnicodeToTextRun")] pub fn SetFallbackUnicodeToTextRun(iUnicodeToTextRunInfo: UnicodeToTextRunInfo, iFallback: UnicodeToTextFallbackUPP, iControlFlags: OptionBits, iInfoPtr: LogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResetTextToUnicodeInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResetTextToUnicodeInfo")] pub fn ResetTextToUnicodeInfo(ioTextToUnicodeInfo: TextToUnicodeInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResetUnicodeToTextInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResetUnicodeToTextInfo")] pub fn ResetUnicodeToTextInfo(ioUnicodeToTextInfo: UnicodeToTextInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResetUnicodeToTextRunInfo`, from the SDK's `UnicodeConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResetUnicodeToTextRunInfo")] pub fn ResetUnicodeToTextRunInfo(ioUnicodeToTextRunInfo: UnicodeToTextRunInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCKeyTranslate`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCKeyTranslate")] pub fn UCKeyTranslate(keyLayoutPtr: *const UCKeyboardLayout, virtualKeyCode: UInt16, keyAction: UInt16, modifierKeyState: UInt32, keyboardType: UInt32, keyTranslateOptions: OptionBits, deadKeyState: *mut UInt32, maxStringLength: UniCharCount, actualStringLength: *mut UniCharCount, unicodeString: *mut UniChar) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCCreateCollator`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCCreateCollator")] pub fn UCCreateCollator(locale: LocaleRef, opVariant: LocaleOperationVariant, options: UCCollateOptions, collatorRef: *mut CollatorRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCGetCollationKey`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCGetCollationKey")] pub fn UCGetCollationKey(collatorRef: CollatorRef, textPtr: *const UniChar, textLength: UniCharCount, maxKeySize: ItemCount, actualKeySize: *mut ItemCount, collationKey: *mut UCCollationValue) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCCompareCollationKeys`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCCompareCollationKeys")] pub fn UCCompareCollationKeys(key1Ptr: *const UCCollationValue, key1Length: ItemCount, key2Ptr: *const UCCollationValue, key2Length: ItemCount, equivalent: *mut Boolean, order: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCCompareText`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCCompareText")] pub fn UCCompareText(collatorRef: CollatorRef, text1Ptr: *const UniChar, text1Length: UniCharCount, text2Ptr: *const UniChar, text2Length: UniCharCount, equivalent: *mut Boolean, order: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCDisposeCollator`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCDisposeCollator")] pub fn UCDisposeCollator(collatorRef: *mut CollatorRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCCompareTextDefault`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCCompareTextDefault")] pub fn UCCompareTextDefault(options: UCCollateOptions, text1Ptr: *const UniChar, text1Length: UniCharCount, text2Ptr: *const UniChar, text2Length: UniCharCount, equivalent: *mut Boolean, order: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCCompareTextNoLocale`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCCompareTextNoLocale")] pub fn UCCompareTextNoLocale(options: UCCollateOptions, text1Ptr: *const UniChar, text1Length: UniCharCount, text2Ptr: *const UniChar, text2Length: UniCharCount, equivalent: *mut Boolean, order: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCCreateTextBreakLocator`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCCreateTextBreakLocator")] pub fn UCCreateTextBreakLocator(locale: LocaleRef, opVariant: LocaleOperationVariant, breakTypes: UCTextBreakType, breakRef: *mut TextBreakLocatorRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCFindTextBreak`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCFindTextBreak")] pub fn UCFindTextBreak(breakRef: TextBreakLocatorRef, breakType: UCTextBreakType, options: UCTextBreakOptions, textPtr: *const UniChar, textLength: UniCharCount, startOffset: UniCharArrayOffset, breakOffset: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCDisposeTextBreakLocator`, from the SDK's `UnicodeUtilities`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCDisposeTextBreakLocator")] pub fn UCDisposeTextBreakLocator(breakRef: *mut TextBreakLocatorRef) -> OSStatus;
}

/// `VInstall` (trap `0xA033`), from the SDK's `VRetraceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn VInstall(vtaskp: VBLTaskPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VInstall")] fn VInstall(vtaskp: VBLTaskPtr) -> u32; }
    let __r = VInstall(vtaskp);
    __r as OSErr
}
/// `VInstall` (trap `0xA033`), from the SDK's `VRetraceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VInstall(vtaskp: VBLTaskPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA033",
        inout("a0") vtaskp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `VRemove` (trap `0xA034`), from the SDK's `VRetraceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn VRemove(vtaskp: VBLTaskPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VRemove")] fn VRemove(vtaskp: VBLTaskPtr) -> u32; }
    let __r = VRemove(vtaskp);
    __r as OSErr
}
/// `VRemove` (trap `0xA034`), from the SDK's `VRetraceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VRemove(vtaskp: VBLTaskPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA034",
        inout("a0") vtaskp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetVBLQHdr`, from the SDK's `VRetraceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVBLQHdr")] pub fn GetVBLQHdr() -> QHdrPtr;
}
/// `GetVBLQHdr`, from the SDK's `VRetraceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetVBLQHdr() -> QHdrPtr {
    extern "C" { fn __mtb_GetVBLQHdr() -> u32; }
    let __r = __mtb_GetVBLQHdr();
    __r as usize as QHdrPtr
}

/// `SlotVInstall` (trap `0xA06F`), from the SDK's `VRetraceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SlotVInstall(vtaskp: VBLTaskPtr, slot: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SlotVInstall")] fn SlotVInstall(vtaskp: VBLTaskPtr, slot: INTEGER) -> u32; }
    let __r = SlotVInstall(vtaskp, slot);
    __r as OSErr
}
/// `SlotVInstall` (trap `0xA06F`), from the SDK's `VRetraceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SlotVInstall(vtaskp: VBLTaskPtr, slot: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA06F",
        inout("a0") vtaskp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") slot as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SlotVRemove` (trap `0xA070`), from the SDK's `VRetraceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SlotVRemove(vtaskp: VBLTaskPtr, slot: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SlotVRemove")] fn SlotVRemove(vtaskp: VBLTaskPtr, slot: INTEGER) -> u32; }
    let __r = SlotVRemove(vtaskp, slot);
    __r as OSErr
}
/// `SlotVRemove` (trap `0xA070`), from the SDK's `VRetraceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SlotVRemove(vtaskp: VBLTaskPtr, slot: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA070",
        inout("a0") vtaskp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") slot as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `VSLPrepareCursorForHardwareCursor`, from the SDK's `VideoServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn VSLPrepareCursorForHardwareCursor(cursorRef: *mut c_void, hardwareDescriptor: HardwareCursorDescriptorPtr, hwCursorInfo: HardwareCursorInfoPtr) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VSLPrepareCursorForHardwareCursor")] fn VSLPrepareCursorForHardwareCursor(cursorRef: *mut c_void, hardwareDescriptor: HardwareCursorDescriptorPtr, hwCursorInfo: HardwareCursorInfoPtr) -> u32; }
    let __r = VSLPrepareCursorForHardwareCursor(cursorRef, hardwareDescriptor, hwCursorInfo);
    __r as Boolean
}

/// `VSLDisposeInterruptService`, from the SDK's `VideoServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn VSLDisposeInterruptService(serviceID: InterruptServiceId) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VSLDisposeInterruptService")] fn VSLDisposeInterruptService(serviceID: InterruptServiceId) -> u32; }
    let __r = VSLDisposeInterruptService(serviceID);
    __r as OSErr
}

/// `VSLDoInterruptService`, from the SDK's `VideoServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn VSLDoInterruptService(serviceID: InterruptServiceId) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VSLDoInterruptService")] fn VSLDoInterruptService(serviceID: InterruptServiceId) -> u32; }
    let __r = VSLDoInterruptService(serviceID);
    __r as OSErr
}

/// `VSLNewInterruptService`, from the SDK's `VideoServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn VSLNewInterruptService(serviceOwner: RegEntryIDPtr, serviceType: InterruptServiceType, serviceID: *mut InterruptServiceId) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VSLNewInterruptService")] fn VSLNewInterruptService(serviceOwner: RegEntryIDPtr, serviceType: InterruptServiceType, serviceID: *mut InterruptServiceId) -> u32; }
    let __r = VSLNewInterruptService(serviceOwner, serviceType, serviceID);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetGrayRgn`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGrayRgn")] pub fn GetGrayRgn() -> RgnHandle;
}
/// `GetGrayRgn`, from the SDK's `WindowMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetGrayRgn() -> RgnHandle {
    extern "C" { fn __mtb_GetGrayRgn() -> u32; }
    let __r = __mtb_GetGrayRgn();
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWTitle` (trap `0xA91A`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWTitle")] pub fn SetWTitle(w: WindowPtr, t: ConstStringPtr);
}
/// `SetWTitle` (trap `0xA91A`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetWTitle(w: WindowPtr, t: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA91A",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) t as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWTitle` (trap `0xA919`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWTitle")] pub fn GetWTitle(w: WindowPtr, t: StringPtr);
}
/// `GetWTitle` (trap `0xA919`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWTitle(w: WindowPtr, t: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA919",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) t as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrontWindow` (trap `0xA924`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrontWindow")] pub fn FrontWindow() -> WindowPtr;
}
/// `FrontWindow` (trap `0xA924`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FrontWindow() -> WindowPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA924",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HiliteWindow` (trap `0xA91C`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HiliteWindow")] pub fn HiliteWindow(w: WindowPtr, flag: Boolean);
}
/// `HiliteWindow` (trap `0xA91C`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiliteWindow(w: WindowPtr, flag: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0xA91C",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg_data) flag as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BringToFront` (trap `0xA920`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BringToFront")] pub fn BringToFront(w: WindowPtr);
}
/// `BringToFront` (trap `0xA920`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BringToFront(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA920",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SelectWindow` (trap `0xA91F`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SelectWindow")] pub fn SelectWindow(w: WindowPtr);
}
/// `SelectWindow` (trap `0xA91F`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SelectWindow(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA91F",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowHide` (trap `0xA908`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowHide")] pub fn ShowHide(w: WindowPtr, flag: Boolean);
}
/// `ShowHide` (trap `0xA908`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowHide(w: WindowPtr, flag: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0xA908",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg_data) flag as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HideWindow` (trap `0xA916`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideWindow")] pub fn HideWindow(w: WindowPtr);
}
/// `HideWindow` (trap `0xA916`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HideWindow(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA916",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowWindow` (trap `0xA915`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowWindow")] pub fn ShowWindow(w: WindowPtr);
}
/// `ShowWindow` (trap `0xA915`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowWindow(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA915",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SendBehind` (trap `0xA921`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SendBehind")] pub fn SendBehind(w: WindowPtr, behind: WindowPtr);
}
/// `SendBehind` (trap `0xA921`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SendBehind(w: WindowPtr, behind: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA921",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) behind as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawGrowIcon` (trap `0xA904`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawGrowIcon")] pub fn DrawGrowIcon(w: WindowPtr);
}
/// `DrawGrowIcon` (trap `0xA904`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawGrowIcon(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA904",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitWindows` (trap `0xA912`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitWindows")] pub fn InitWindows();
}
/// `InitWindows` (trap `0xA912`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitWindows() {
    ::core::arch::asm!(
        ".short 0xA912",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWMgrPort` (trap `0xA910`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWMgrPort")] pub fn GetWMgrPort(wp: *mut GrafPtr);
}
/// `GetWMgrPort` (trap `0xA910`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWMgrPort(wp: *mut GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA910",
        a0 = in(reg) wp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewWindow` (trap `0xA913`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewWindow")] pub fn NewWindow(wst: *mut c_void, r: *const Rect, title: ConstStringPtr, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT) -> WindowPtr;
}
/// `NewWindow` (trap `0xA913`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewWindow(wst: *mut c_void, r: *const Rect, title: ConstStringPtr, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT) -> WindowPtr {
    let __a: [u32; 8] = [wst as usize as u32, r as usize as u32, title as usize as u32, vis as u32, procid as i32 as u32, behind as usize as u32, gaflag as u32, rc as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0xA913",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewWindow` (trap `0xA9BD`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewWindow")] pub fn GetNewWindow(wid: INTEGER, wst: *mut c_void, behind: WindowPtr) -> WindowPtr;
}
/// `GetNewWindow` (trap `0xA9BD`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewWindow(wid: INTEGER, wst: *mut c_void, behind: WindowPtr) -> WindowPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9BD",
        "move.l (%sp)+, %d0",
        a0 = in(reg) wid as u16,
        a1 = in(reg) wst as usize as u32,
        a2 = in(reg) behind as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloseWindow` (trap `0xA92D`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseWindow")] pub fn CloseWindow(w: WindowPtr);
}
/// `CloseWindow` (trap `0xA92D`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseWindow(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA92D",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewCWindow` (trap `0xAA45`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewCWindow")] pub fn NewCWindow(storage: *mut c_void, arg1: *const Rect, arg2: ConstStringPtr, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT) -> WindowPtr;
}
/// `NewCWindow` (trap `0xAA45`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewCWindow(storage: *mut c_void, arg1: *const Rect, arg2: ConstStringPtr, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT) -> WindowPtr {
    let __a: [u32; 8] = [storage as usize as u32, arg1 as usize as u32, arg2 as usize as u32, arg3 as u32, arg4 as i32 as u32, arg5 as usize as u32, arg6 as u32, arg7 as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0xAA45",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewCWindow` (trap `0xAA46`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewCWindow")] pub fn GetNewCWindow(arg0: INTEGER, arg1: *mut c_void, arg2: WindowPtr) -> WindowPtr;
}
/// `GetNewCWindow` (trap `0xAA46`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewCWindow(arg0: INTEGER, arg1: *mut c_void, arg2: WindowPtr) -> WindowPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA46",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeWindow` (trap `0xA914`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeWindow")] pub fn DisposeWindow(w: WindowPtr);
}
/// `DisposeWindow` (trap `0xA914`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeWindow(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA914",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWRefCon` (trap `0xA918`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWRefCon")] pub fn SetWRefCon(w: WindowPtr, data: LONGINT);
}
/// `SetWRefCon` (trap `0xA918`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetWRefCon(w: WindowPtr, data: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA918",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) data as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWRefCon` (trap `0xA917`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWRefCon")] pub fn GetWRefCon(w: WindowPtr) -> LONGINT;
}
/// `GetWRefCon` (trap `0xA917`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWRefCon(w: WindowPtr) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA917",
        "move.l (%sp)+, %d0",
        a0 = in(reg) w as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowPic` (trap `0xA92E`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowPic")] pub fn SetWindowPic(w: WindowPtr, p: PicHandle);
}
/// `SetWindowPic` (trap `0xA92E`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetWindowPic(w: WindowPtr, p: PicHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA92E",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowPic` (trap `0xA92F`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowPic")] pub fn GetWindowPic(w: WindowPtr) -> PicHandle;
}
/// `GetWindowPic` (trap `0xA92F`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWindowPic(w: WindowPtr) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA92F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) w as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PinRect` (trap `0xA94E`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PinRect")] pub fn PinRect(r: *const Rect, p: Point) -> LONGINT;
}
/// `PinRect` (trap `0xA94E`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PinRect(r: *const Rect, p: Point) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA94E",
        "move.l (%sp)+, %d0",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) p as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DragTheRgn` (trap `0xA926`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragTheRgn")] pub fn DragTheRgn(rgn: RgnHandle, startp: Point, limit: *const Rect, slop: *const Rect, axis: INTEGER, proc: ProcPtr) -> LONGINT;
}
/// `DragTheRgn` (trap `0xA926`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragTheRgn(rgn: RgnHandle, startp: Point, limit: *const Rect, slop: *const Rect, axis: INTEGER, proc: ProcPtr) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0xA926",
        "move.l (%sp)+, %d0",
        a0 = in(reg) rgn as usize as u32,
        a1 = in(reg) startp as u32,
        a2 = in(reg) limit as usize as u32,
        a3 = in(reg) slop as usize as u32,
        a4 = in(reg) axis as u16,
        a5 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(proc),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DragGrayRgn` (trap `0xA905`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragGrayRgn")] pub fn DragGrayRgn(rgn: RgnHandle, startp: Point, limit: *const Rect, slop: *const Rect, axis: INTEGER, proc: ProcPtr) -> LONGINT;
}
/// `DragGrayRgn` (trap `0xA905`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragGrayRgn(rgn: RgnHandle, startp: Point, limit: *const Rect, slop: *const Rect, axis: INTEGER, proc: ProcPtr) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0xA905",
        "move.l (%sp)+, %d0",
        a0 = in(reg) rgn as usize as u32,
        a1 = in(reg) startp as u32,
        a2 = in(reg) limit as usize as u32,
        a3 = in(reg) slop as usize as u32,
        a4 = in(reg) axis as u16,
        a5 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(proc),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClipAbove` (trap `0xA90B`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClipAbove")] pub fn ClipAbove(w: WindowPeek);
}
/// `ClipAbove` (trap `0xA90B`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClipAbove(w: WindowPeek) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA90B",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CheckUpdate` (trap `0xA911`), from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CheckUpdate(ev: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CheckUpdate")] fn CheckUpdate(ev: *mut EventRecord) -> u32; }
    let __r = CheckUpdate(ev);
    __r as Boolean
}
/// `CheckUpdate` (trap `0xA911`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CheckUpdate(ev: *mut EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA911",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ev as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SaveOld` (trap `0xA90E`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SaveOld")] pub fn SaveOld(w: WindowPeek);
}
/// `SaveOld` (trap `0xA90E`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SaveOld(w: WindowPeek) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA90E",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintOne` (trap `0xA90C`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintOne")] pub fn PaintOne(w: WindowPeek, clobbered: RgnHandle);
}
/// `PaintOne` (trap `0xA90C`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintOne(w: WindowPeek, clobbered: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA90C",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) clobbered as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PaintBehind` (trap `0xA90D`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PaintBehind")] pub fn PaintBehind(w: WindowPeek, clobbered: RgnHandle);
}
/// `PaintBehind` (trap `0xA90D`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PaintBehind(w: WindowPeek, clobbered: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA90D",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) clobbered as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CalcVis` (trap `0xA909`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CalcVis")] pub fn CalcVis(w: WindowPeek);
}
/// `CalcVis` (trap `0xA909`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CalcVis(w: WindowPeek) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA909",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CalcVisBehind` (trap `0xA90A`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CalcVisBehind")] pub fn CalcVisBehind(w: WindowPeek, clobbered: RgnHandle);
}
/// `CalcVisBehind` (trap `0xA90A`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CalcVisBehind(w: WindowPeek, clobbered: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA90A",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) clobbered as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawNew` (trap `0xA90F`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawNew")] pub fn DrawNew(w: WindowPeek, flag: Boolean);
}
/// `DrawNew` (trap `0xA90F`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawNew(w: WindowPeek, flag: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0xA90F",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg_data) flag as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetWVariant` (trap `0xA80A`), from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetWVariant(w: WindowPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWVariant")] fn GetWVariant(w: WindowPtr) -> u32; }
    let __r = GetWVariant(w);
    __r as INTEGER
}
/// `GetWVariant` (trap `0xA80A`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWVariant(w: WindowPtr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA80A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) w as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `FindWindow` (trap `0xA92C`), from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindWindow(p: Point, wpp: *mut WindowPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindWindow")] fn FindWindow(p: Point, wpp: *mut WindowPtr) -> u32; }
    let __r = FindWindow(p, wpp);
    __r as INTEGER
}
/// `FindWindow` (trap `0xA92C`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindWindow(p: Point, wpp: *mut WindowPtr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA92C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) p as u32,
        a1 = in(reg) wpp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TrackBox` (trap `0xA83B`), from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TrackBox(wp: WindowPtr, pt: Point, part: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackBox")] fn TrackBox(wp: WindowPtr, pt: Point, part: INTEGER) -> u32; }
    let __r = TrackBox(wp, pt, part);
    __r as Boolean
}
/// `TrackBox` (trap `0xA83B`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TrackBox(wp: WindowPtr, pt: Point, part: INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA83B",
        "move.w (%sp)+, %d0",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg) pt as u32,
        a2 = in(reg) part as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `TrackGoAway` (trap `0xA91E`), from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TrackGoAway(w: WindowPtr, p: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackGoAway")] fn TrackGoAway(w: WindowPtr, p: Point) -> u32; }
    let __r = TrackGoAway(w, p);
    __r as Boolean
}
/// `TrackGoAway` (trap `0xA91E`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TrackGoAway(w: WindowPtr, p: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA91E",
        "move.w (%sp)+, %d0",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) p as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ZoomWindow` (trap `0xA83A`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ZoomWindow")] pub fn ZoomWindow(wp: WindowPtr, part: INTEGER, front: Boolean);
}
/// `ZoomWindow` (trap `0xA83A`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ZoomWindow(wp: WindowPtr, part: INTEGER, front: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xA83A",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg) part as u16,
        a2 = in(reg_data) front as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveWindow` (trap `0xA91B`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveWindow")] pub fn MoveWindow(wp: WindowPtr, h: INTEGER, v: INTEGER, front: Boolean);
}
/// `MoveWindow` (trap `0xA91B`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoveWindow(wp: WindowPtr, h: INTEGER, v: INTEGER, front: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0xA91B",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg) h as u16,
        a2 = in(reg) v as u16,
        a3 = in(reg_data) front as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DragWindow` (trap `0xA925`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragWindow")] pub fn DragWindow(wp: WindowPtr, p: Point, rp: *const Rect);
}
/// `DragWindow` (trap `0xA925`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragWindow(wp: WindowPtr, p: Point, rp: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA925",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg) p as u32,
        a2 = in(reg) rp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GrowWindow` (trap `0xA92B`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GrowWindow")] pub fn GrowWindow(w: WindowPtr, startp: Point, rp: *const Rect) -> LONGINT;
}
/// `GrowWindow` (trap `0xA92B`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GrowWindow(w: WindowPtr, startp: Point, rp: *const Rect) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA92B",
        "move.l (%sp)+, %d0",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) startp as u32,
        a2 = in(reg) rp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SizeWindow` (trap `0xA91D`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SizeWindow")] pub fn SizeWindow(w: WindowPtr, width: INTEGER, height: INTEGER, flag: Boolean);
}
/// `SizeWindow` (trap `0xA91D`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SizeWindow(w: WindowPtr, width: INTEGER, height: INTEGER, flag: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0xA91D",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) width as u16,
        a2 = in(reg) height as u16,
        a3 = in(reg_data) flag as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvalRect` (trap `0xA928`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalRect")] pub fn InvalRect(r: *const Rect);
}
/// `InvalRect` (trap `0xA928`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvalRect(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA928",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvalRgn` (trap `0xA927`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalRgn")] pub fn InvalRgn(r: RgnHandle);
}
/// `InvalRgn` (trap `0xA927`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvalRgn(r: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA927",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ValidRect` (trap `0xA92A`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ValidRect")] pub fn ValidRect(r: *const Rect);
}
/// `ValidRect` (trap `0xA92A`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ValidRect(r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA92A",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ValidRgn` (trap `0xA929`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ValidRgn")] pub fn ValidRgn(r: RgnHandle);
}
/// `ValidRgn` (trap `0xA929`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ValidRgn(r: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA929",
        a0 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BeginUpdate` (trap `0xA922`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BeginUpdate")] pub fn BeginUpdate(w: WindowPtr);
}
/// `BeginUpdate` (trap `0xA922`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BeginUpdate(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA922",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EndUpdate` (trap `0xA923`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndUpdate")] pub fn EndUpdate(w: WindowPtr);
}
/// `EndUpdate` (trap `0xA923`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EndUpdate(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA923",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWinColor` (trap `0xAA41`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWinColor")] pub fn SetWinColor(w: WindowPtr, new_w_ctab: CTabHandle);
}
/// `SetWinColor` (trap `0xAA41`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetWinColor(w: WindowPtr, new_w_ctab: CTabHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA41",
        a0 = in(reg) w as usize as u32,
        a1 = in(reg) new_w_ctab as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDeskCPat` (trap `0xAA47`), from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDeskCPat")] pub fn SetDeskCPat(arg0: PixPatHandle);
}
/// `SetDeskCPat` (trap `0xAA47`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDeskCPat(arg0: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA47",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetAuxWin` (trap `0xAA42`), from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetAuxWin(arg0: WindowPtr, arg1: *mut AuxWinHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetAuxWin")] fn GetAuxWin(arg0: WindowPtr, arg1: *mut AuxWinHandle) -> u32; }
    let __r = GetAuxWin(arg0, arg1);
    __r as Boolean
}
/// `GetAuxWin` (trap `0xAA42`), from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetAuxWin(arg0: WindowPtr, arg1: *mut AuxWinHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA42",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `GetWindowKind`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetWindowKind(win: WindowRef) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowKind")] fn GetWindowKind(win: WindowRef) -> u32; }
    let __r = GetWindowKind(win);
    __r as INTEGER
}
/// `GetWindowKind`, from the SDK's `WindowMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetWindowKind(win: WindowRef) -> INTEGER {
    extern "C" { fn __mtb_GetWindowKind(_a0: u32) -> u32; }
    let __r = __mtb_GetWindowKind(win as usize as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPortWindowPort`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPortWindowPort")] pub fn SetPortWindowPort(win: WindowRef);
}
/// `SetPortWindowPort`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPortWindowPort(win: WindowRef) {
    SetPort(win as GrafPtr);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowPortBounds`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowPortBounds")] pub fn GetWindowPortBounds(window: WindowRef, bounds: *mut Rect);
}
/// `GetWindowPortBounds`, from the SDK's `WindowMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetWindowPortBounds(window: WindowRef, bounds: *mut Rect) {
    extern "C" { fn __mtb_GetWindowPortBounds(_a0: u32, _a1: u32); }
    __mtb_GetWindowPortBounds(window as usize as u32, bounds as usize as u32);
}

/// `IsWindowCollapsable`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsWindowCollapsable(inWindow: WindowRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsWindowCollapsable")] fn IsWindowCollapsable(inWindow: WindowRef) -> u32; }
    let __r = IsWindowCollapsable(inWindow);
    __r as Boolean
}
/// `IsWindowCollapsable`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsWindowCollapsable(inWindow: WindowRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700F, 0xAA74",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `IsWindowCollapsed`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsWindowCollapsed(inWindow: WindowRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsWindowCollapsed")] fn IsWindowCollapsed(inWindow: WindowRef) -> u32; }
    let __r = IsWindowCollapsed(inWindow);
    __r as Boolean
}
/// `IsWindowCollapsed`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsWindowCollapsed(inWindow: WindowRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7010, 0xAA74",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CollapseWindow`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CollapseWindow")] pub fn CollapseWindow(inWindow: WindowRef, inCollapseIt: Boolean) -> OSStatus;
}
/// `CollapseWindow`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CollapseWindow(inWindow: WindowRef, inCollapseIt: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7011, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg_data) inCollapseIt as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CollapseAllWindows`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CollapseAllWindows")] pub fn CollapseAllWindows(inCollapseEm: Boolean) -> OSStatus;
}
/// `CollapseAllWindows`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CollapseAllWindows(inCollapseEm: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.b {a0}, -(%sp)",
        ".short 0x7012, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg_data) inCollapseEm as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowFeatures`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowFeatures")] pub fn GetWindowFeatures(inWindow: WindowRef, outFeatures: *mut UInt32) -> OSStatus;
}
/// `GetWindowFeatures`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWindowFeatures(inWindow: WindowRef, outFeatures: *mut UInt32) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7013, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) outFeatures as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowRegion`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowRegion")] pub fn GetWindowRegion(inWindow: WindowRef, inRegionCode: WindowRegionCode, ioWinRgn: RgnHandle) -> OSStatus;
}
/// `GetWindowRegion`, from the SDK's `WindowMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWindowRegion(inWindow: WindowRef, inRegionCode: WindowRegionCode, ioWinRgn: RgnHandle) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7014, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) inRegionCode as u16,
        a2 = in(reg) ioWinRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateNewWindow`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateNewWindow")] pub fn CreateNewWindow(windowClass: WindowClass, attributes: WindowAttributes, contentBounds: *const Rect, outWindow: *mut WindowRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateWindowFromResource`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateWindowFromResource")] pub fn CreateWindowFromResource(resID: SInt16, outWindow: *mut WindowRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StoreWindowIntoCollection`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StoreWindowIntoCollection")] pub fn StoreWindowIntoCollection(window: WindowRef, collection: Collection) -> OSStatus;
}
