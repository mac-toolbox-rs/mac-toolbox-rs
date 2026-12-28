/// `Pixel2Char`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Pixel2Char(textbufp: Ptr, len: INTEGER, slop: INTEGER, pixwidth: INTEGER, leftsidep: *mut Boolean) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Pixel2Char")] fn Pixel2Char(textbufp: Ptr, len: INTEGER, slop: INTEGER, pixwidth: INTEGER, leftsidep: *mut Boolean) -> u32; }
    let __r = Pixel2Char(textbufp, len, slop, pixwidth, leftsidep);
    __r as INTEGER
}
/// `Pixel2Char`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Pixel2Char(textbufp: Ptr, len: INTEGER, slop: INTEGER, pixwidth: INTEGER, leftsidep: *mut Boolean) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x820E, 0x0014, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) len as u16,
        a2 = in(reg) slop as u16,
        a3 = in(reg) pixwidth as u16,
        a4 = in(reg) leftsidep as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `Char2Pixel`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Char2Pixel(textbufp: Ptr, len: INTEGER, slop: INTEGER, offset: INTEGER, dir: SignedByte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Char2Pixel")] fn Char2Pixel(textbufp: Ptr, len: INTEGER, slop: INTEGER, offset: INTEGER, dir: SignedByte) -> u32; }
    let __r = Char2Pixel(textbufp, len, slop, offset, dir);
    __r as INTEGER
}
/// `Char2Pixel`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Char2Pixel(textbufp: Ptr, len: INTEGER, slop: INTEGER, offset: INTEGER, dir: SignedByte) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        ".short 0x2F3C, 0x820C, 0x0016, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) len as u16,
        a2 = in(reg) slop as u16,
        a3 = in(reg) offset as u16,
        a4 = in(reg_data) dir as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FindWord`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindWord")] pub fn FindWord(textbufp: Ptr, length: INTEGER, offset: INTEGER, leftside: Boolean, breaks: Ptr, offsets: *mut INTEGER);
}
/// `FindWord`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindWord(textbufp: Ptr, length: INTEGER, offset: INTEGER, leftside: Boolean, breaks: Ptr, offsets: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x8012, 0x001A, 0xA8B5",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) length as u16,
        a2 = in(reg) offset as u16,
        a3 = in(reg_data) leftside as u8,
        a4 = in(reg) breaks as usize as u32,
        a5 = in(reg) offsets as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HiliteText`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HiliteText")] pub fn HiliteText(textbufp: Ptr, textLength: INTEGER, firstoffset: INTEGER, secondoffset: INTEGER, offsets: *mut INTEGER);
}
/// `HiliteText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiliteText(textbufp: Ptr, textLength: INTEGER, firstoffset: INTEGER, secondoffset: INTEGER, offsets: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x800E, 0x001C, 0xA8B5",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) textLength as u16,
        a2 = in(reg) firstoffset as u16,
        a3 = in(reg) secondoffset as u16,
        a4 = in(reg) offsets as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawJust`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawJust")] pub fn DrawJust(textbufp: Ptr, length: INTEGER, slop: INTEGER);
}
/// `DrawJust`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawJust(textbufp: Ptr, length: INTEGER, slop: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x8008, 0x001E, 0xA8B5",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) length as u16,
        a2 = in(reg) slop as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `StringToTime`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StringToTime(textp: Ptr, len: LONGINT, cachep: Ptr, lenusedp: *mut LONGINT, datetimep: *mut Ptr) -> String2DateStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringToTime")] fn StringToTime(textp: Ptr, len: LONGINT, cachep: Ptr, lenusedp: *mut LONGINT, datetimep: *mut Ptr) -> u32; }
    let __r = StringToTime(textp, len, cachep, lenusedp, datetimep);
    __r as String2DateStatus
}
/// `StringToTime`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StringToTime(textp: Ptr, len: LONGINT, cachep: Ptr, lenusedp: *mut LONGINT, datetimep: *mut Ptr) -> String2DateStatus {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x8214, 0xFFF4, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textp as usize as u32,
        a1 = in(reg) len as u32,
        a2 = in(reg) cachep as usize as u32,
        a3 = in(reg) lenusedp as usize as u32,
        a4 = in(reg) datetimep as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as String2DateStatus
}

/// `GetSysDirection`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSysDirection() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSysDirection")] fn GetSysDirection() -> u32; }
    let __r = GetSysDirection();
    __r as INTEGER
}
/// `GetSysDirection`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetSysDirection() -> INTEGER {
    extern "C" { fn __mtb_GetSysDirection() -> u32; }
    let __r = __mtb_GetSysDirection();
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetSysDirection`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSysDirection")] pub fn SetSysDirection(just: INTEGER);
}
/// `SetSysDirection`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetSysDirection(just: INTEGER) {
    extern "C" { fn __mtb_SetSysDirection(_a0: u32); }
    __mtb_SetSysDirection(just as i32 as u32);
}

/// `InitDateCache`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitDateCache(theCache: DateCachePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitDateCache")] fn InitDateCache(theCache: DateCachePtr) -> u32; }
    let __r = InitDateCache(theCache);
    __r as OSErr
}
/// `InitDateCache`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitDateCache(theCache: DateCachePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x8204, 0xFFF8, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theCache as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CharByte`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CharByte(textBuf: Ptr, textOffset: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharByte")] fn CharByte(textBuf: Ptr, textOffset: INTEGER) -> u32; }
    let __r = CharByte(textBuf, textOffset);
    __r as INTEGER
}
/// `CharByte`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharByte(textBuf: Ptr, textOffset: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x8206, 0x0010, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textBuf as usize as u32,
        a1 = in(reg) textOffset as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `StringToDate`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StringToDate(text: Ptr, length: i32, cache: DateCachePtr, length_used_ret: *mut i32, date_time: LongDatePtr) -> String2DateStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringToDate")] fn StringToDate(text: Ptr, length: i32, cache: DateCachePtr, length_used_ret: *mut i32, date_time: LongDatePtr) -> u32; }
    let __r = StringToDate(text, length, cache, length_used_ret, date_time);
    __r as String2DateStatus
}
/// `StringToDate`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StringToDate(text: Ptr, length: i32, cache: DateCachePtr, length_used_ret: *mut i32, date_time: LongDatePtr) -> String2DateStatus {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x8214, 0xFFF6, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) text as usize as u32,
        a1 = in(reg) length as u32,
        a2 = in(reg) cache as usize as u32,
        a3 = in(reg) length_used_ret as usize as u32,
        a4 = in(reg) date_time as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as String2DateStatus
}

/// `StyledLineBreak`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StyledLineBreak(textp: Ptr, length: i32, text_start: i32, text_end: i32, flags: i32, text_width_fp: *mut Fixed, text_offset: *mut i32) -> StyledLineBreakCode {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StyledLineBreak")] fn StyledLineBreak(textp: Ptr, length: i32, text_start: i32, text_end: i32, flags: i32, text_width_fp: *mut Fixed, text_offset: *mut i32) -> u32; }
    let __r = StyledLineBreak(textp, length, text_start, text_end, flags, text_width_fp, text_offset);
    __r as StyledLineBreakCode
}
/// `StyledLineBreak`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StyledLineBreak(textp: Ptr, length: i32, text_start: i32, text_end: i32, flags: i32, text_width_fp: *mut Fixed, text_offset: *mut i32) -> StyledLineBreakCode {
    let __a: [u32; 7] = [textp as usize as u32, length as u32, text_start as u32, text_end as u32, flags as u32, text_width_fp as usize as u32, text_offset as usize as u32];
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
        ".short 0x2F3C, 0x821C, 0xFFFE, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as StyledLineBreakCode
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MeasureJustified`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MeasureJustified")] pub fn MeasureJustified(text: Ptr, length: i32, slop: Fixed, charLocs: Ptr, run_pos: JustStyleCode, numer: Point, denom: Point);
}
/// `MeasureJustified`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MeasureJustified(text: Ptr, length: i32, slop: Fixed, charLocs: Ptr, run_pos: JustStyleCode, numer: Point, denom: Point) {
    let __a: [u32; 7] = [text as usize as u32, length as u32, slop as u32, charLocs as usize as u32, run_pos as i32 as u32, numer as u32, denom as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x2F3C, 0x801A, 0x0034, 0xA8B5",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `ParseTable`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ParseTable(table: *mut i8) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ParseTable")] fn ParseTable(table: *mut i8) -> u32; }
    let __r = ParseTable(table);
    __r as Boolean
}
/// `ParseTable`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ParseTable(table: *mut i8) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x8204, 0x0022, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `FillParseTable`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FillParseTable(table: *mut i8, script: ScriptCode) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillParseTable")] fn FillParseTable(table: *mut i8, script: ScriptCode) -> u32; }
    let __r = FillParseTable(table, script);
    __r as Boolean
}
/// `FillParseTable`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillParseTable(table: *mut i8, script: ScriptCode) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0xC204, 0x0022, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) table as usize as u32,
        a1 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `ReplaceText`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReplaceText(base_text: Handle, subst_text: Handle, key: *mut Byte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReplaceText")] fn ReplaceText(base_text: Handle, subst_text: Handle, key: *mut Byte) -> u32; }
    let __r = ReplaceText(base_text, subst_text, key);
    __r as INTEGER
}
/// `ReplaceText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReplaceText(base_text: Handle, subst_text: Handle, key: *mut Byte) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x820C, 0xFFDC, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) base_text as usize as u32,
        a1 = in(reg) subst_text as usize as u32,
        a2 = in(reg) key as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TruncString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TruncString(width: INTEGER, string: *mut Byte, code: TruncCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TruncString")] fn TruncString(width: INTEGER, string: *mut Byte, code: TruncCode) -> u32; }
    let __r = TruncString(width, string, code);
    __r as INTEGER
}
/// `TruncString`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TruncString(width: INTEGER, string: *mut Byte, code: TruncCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x8208, 0xFFE0, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) width as u16,
        a1 = in(reg) string as usize as u32,
        a2 = in(reg) code as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `StringToExtended`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StringToExtended(string: *mut Byte, formatp: *mut NumFormatStringRec, partsp: *mut NumberParts, xp: *mut Extended80) -> FormatStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringToExtended")] fn StringToExtended(string: *mut Byte, formatp: *mut NumFormatStringRec, partsp: *mut NumberParts, xp: *mut Extended80) -> u32; }
    let __r = StringToExtended(string, formatp, partsp, xp);
    __r as FormatStatus
}
/// `StringToExtended`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StringToExtended(string: *mut Byte, formatp: *mut NumFormatStringRec, partsp: *mut NumberParts, xp: *mut Extended80) -> FormatStatus {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x8210, 0xFFE6, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) string as usize as u32,
        a1 = in(reg) formatp as usize as u32,
        a2 = in(reg) partsp as usize as u32,
        a3 = in(reg) xp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as FormatStatus
}

/// `ExtendedToString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExtendedToString(xp: *mut Extended80, formatp: *mut NumFormatStringRec, partsp: *mut NumberParts, string: *mut Byte) -> FormatStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExtendedToString")] fn ExtendedToString(xp: *mut Extended80, formatp: *mut NumFormatStringRec, partsp: *mut NumberParts, string: *mut Byte) -> u32; }
    let __r = ExtendedToString(xp, formatp, partsp, string);
    __r as FormatStatus
}
/// `ExtendedToString`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ExtendedToString(xp: *mut Extended80, formatp: *mut NumFormatStringRec, partsp: *mut NumberParts, string: *mut Byte) -> FormatStatus {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x8210, 0xFFE8, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) xp as usize as u32,
        a1 = in(reg) formatp as usize as u32,
        a2 = in(reg) partsp as usize as u32,
        a3 = in(reg) string as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as FormatStatus
}

/// `StringToFormatRec`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StringToFormatRec(in_string: ConstStringPtr, partsp: *mut NumberParts, out_string: *mut NumFormatStringRec) -> FormatStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringToFormatRec")] fn StringToFormatRec(in_string: ConstStringPtr, partsp: *mut NumberParts, out_string: *mut NumFormatStringRec) -> u32; }
    let __r = StringToFormatRec(in_string, partsp, out_string);
    __r as FormatStatus
}
/// `StringToFormatRec`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StringToFormatRec(in_string: ConstStringPtr, partsp: *mut NumberParts, out_string: *mut NumFormatStringRec) -> FormatStatus {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x820C, 0xFFEC, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) in_string as usize as u32,
        a1 = in(reg) partsp as usize as u32,
        a2 = in(reg) out_string as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as FormatStatus
}

/// `ToggleDate`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ToggleDate(lsecsp: *mut LongDateTime, field: LongDateField, delta: DateDelta, ch: INTEGER, paramsp: *mut TogglePB) -> ToggleResults {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ToggleDate")] fn ToggleDate(lsecsp: *mut LongDateTime, field: LongDateField, delta: DateDelta, ch: INTEGER, paramsp: *mut TogglePB) -> u32; }
    let __r = ToggleDate(lsecsp, field, delta, ch, paramsp);
    __r as ToggleResults
}
/// `ToggleDate`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ToggleDate(lsecsp: *mut LongDateTime, field: LongDateField, delta: DateDelta, ch: INTEGER, paramsp: *mut TogglePB) -> ToggleResults {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x820E, 0xFFEE, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) lsecsp as usize as u32,
        a1 = in(reg_data) field as u8,
        a2 = in(reg_data) delta as u8,
        a3 = in(reg) ch as u16,
        a4 = in(reg) paramsp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ToggleResults
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PortionLine`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PortionLine")] pub fn PortionLine(textPtr: Ptr, textLen: LONGINT, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> Fixed;
}
/// `PortionLine`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PortionLine(textPtr: Ptr, textLen: LONGINT, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x8412, 0x0036, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) textPtr as usize as u32,
        a1 = in(reg) textLen as u32,
        a2 = in(reg) styleRunPosition as u16,
        a3 = in(reg) numer as u32,
        a4 = in(reg) denom as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawJustified`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawJustified")] pub fn DrawJustified(textPtr: Ptr, textLength: LONGINT, slop: Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point);
}
/// `DrawJustified`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawJustified(textPtr: Ptr, textLength: LONGINT, slop: Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x8016, 0x0032, 0xA8B5",
        a0 = in(reg) textPtr as usize as u32,
        a1 = in(reg) textLength as u32,
        a2 = in(reg) slop as u32,
        a3 = in(reg) styleRunPosition as u16,
        a4 = in(reg) numer as u32,
        a5 = in(reg) denom as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FindScriptRun`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindScriptRun")] pub fn FindScriptRun(textPtr: Ptr, textLen: LONGINT, lenUsedp: *mut LONGINT) -> ScriptRunStatus;
}

/// `PixelToChar`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PixelToChar(textBuf: Ptr, textLen: LONGINT, slop: Fixed, pixelWidth: Fixed, leadingEdgep: *mut Boolean, widthRemainingp: *mut Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PixelToChar")] fn PixelToChar(textBuf: Ptr, textLen: LONGINT, slop: Fixed, pixelWidth: Fixed, leadingEdgep: *mut Boolean, widthRemainingp: *mut Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> u32; }
    let __r = PixelToChar(textBuf, textLen, slop, pixelWidth, leadingEdgep, widthRemainingp, styleRunPosition, numer, denom);
    __r as INTEGER
}
/// `PixelToChar`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PixelToChar(textBuf: Ptr, textLen: LONGINT, slop: Fixed, pixelWidth: Fixed, leadingEdgep: *mut Boolean, widthRemainingp: *mut Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> INTEGER {
    let __a: [u32; 9] = [textBuf as usize as u32, textLen as u32, slop as u32, pixelWidth as u32, leadingEdgep as usize as u32, widthRemainingp as usize as u32, styleRunPosition as i32 as u32, numer as u32, denom as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x2F3C, 0x8222, 0x002E, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `CharToPixel`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CharToPixel(textBuf: Ptr, textLen: LONGINT, slop: Fixed, offset: LONGINT, direction: INTEGER, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharToPixel")] fn CharToPixel(textBuf: Ptr, textLen: LONGINT, slop: Fixed, offset: LONGINT, direction: INTEGER, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> u32; }
    let __r = CharToPixel(textBuf, textLen, slop, offset, direction, styleRunPosition, numer, denom);
    __r as INTEGER
}
/// `CharToPixel`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharToPixel(textBuf: Ptr, textLen: LONGINT, slop: Fixed, offset: LONGINT, direction: INTEGER, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> INTEGER {
    let __a: [u32; 8] = [textBuf as usize as u32, textLen as u32, slop as u32, offset as u32, direction as i32 as u32, styleRunPosition as i32 as u32, numer as u32, denom as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x2F3C, 0x821C, 0x0030, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LowercaseText`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LowercaseText")] pub fn LowercaseText(textp: Ptr, len: INTEGER, script: ScriptCode);
}
/// `LowercaseText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LowercaseText(textp: Ptr, len: INTEGER, script: ScriptCode) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x3F3C, 0x0000, 0x2F3C, 0x800A, 0xFFB6, 0xA8B5",
        a0 = in(reg) textp as usize as u32,
        a1 = in(reg) len as u16,
        a2 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UppercaseText`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UppercaseText")] pub fn UppercaseText(textp: Ptr, len: INTEGER, script: ScriptCode);
}
/// `UppercaseText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UppercaseText(textp: Ptr, len: INTEGER, script: ScriptCode) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x3F3C, 0x0400, 0x2F3C, 0x800A, 0xFFB6, 0xA8B5",
        a0 = in(reg) textp as usize as u32,
        a1 = in(reg) len as u16,
        a2 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StripDiacritics`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StripDiacritics")] pub fn StripDiacritics(textp: Ptr, len: INTEGER, script: ScriptCode);
}
/// `StripDiacritics`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StripDiacritics(textp: Ptr, len: INTEGER, script: ScriptCode) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x3F3C, 0x0200, 0x2F3C, 0x800A, 0xFFB6, 0xA8B5",
        a0 = in(reg) textp as usize as u32,
        a1 = in(reg) len as u16,
        a2 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UppercaseStripDiacritics`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UppercaseStripDiacritics")] pub fn UppercaseStripDiacritics(textp: Ptr, len: INTEGER, script: ScriptCode);
}
/// `UppercaseStripDiacritics`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UppercaseStripDiacritics(textp: Ptr, len: INTEGER, script: ScriptCode) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x3F3C, 0x0600, 0x2F3C, 0x800A, 0xFFB6, 0xA8B5",
        a0 = in(reg) textp as usize as u32,
        a1 = in(reg) len as u16,
        a2 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TextUtilFunctions`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextUtilFunctions(selector: i16, textp: Ptr, len: INTEGER, script: ScriptCode) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x800A, 0xFFB6, 0xA8B5",
        a0 = in(reg) selector as u16,
        a1 = in(reg) textp as usize as u32,
        a2 = in(reg) len as u16,
        a3 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CharacterByteType`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CharacterByteType(textBuf: Ptr, textOffset: INTEGER, script: ScriptCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharacterByteType")] fn CharacterByteType(textBuf: Ptr, textOffset: INTEGER, script: ScriptCode) -> u32; }
    let __r = CharacterByteType(textBuf, textOffset, script);
    __r as INTEGER
}
/// `CharacterByteType`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharacterByteType(textBuf: Ptr, textOffset: INTEGER, script: ScriptCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0xC206, 0x0010, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textBuf as usize as u32,
        a1 = in(reg) textOffset as u16,
        a2 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `CharacterType`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CharacterType(textbufp: Ptr, offset: INTEGER, script: ScriptCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharacterType")] fn CharacterType(textbufp: Ptr, offset: INTEGER, script: ScriptCode) -> u32; }
    let __r = CharacterType(textbufp, offset, script);
    __r as INTEGER
}
/// `CharacterType`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharacterType(textbufp: Ptr, offset: INTEGER, script: ScriptCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0xC206, 0x0012, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) offset as u16,
        a2 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TransliterateText`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TransliterateText(srch: Handle, dsth: Handle, target: INTEGER, srcmask: LONGINT, script: ScriptCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransliterateText")] fn TransliterateText(srch: Handle, dsth: Handle, target: INTEGER, srcmask: LONGINT, script: ScriptCode) -> u32; }
    let __r = TransliterateText(srch, dsth, target, srcmask, script);
    __r as INTEGER
}
/// `TransliterateText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TransliterateText(srch: Handle, dsth: Handle, target: INTEGER, srcmask: LONGINT, script: ScriptCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x2F3C, 0xC20E, 0x0018, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srch as usize as u32,
        a1 = in(reg) dsth as usize as u32,
        a2 = in(reg) target as u16,
        a3 = in(reg) srcmask as u32,
        a4 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpperText` (trap `0xA456`), from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpperText")] pub fn UpperText(textPtr: Ptr, len: INTEGER);
}
/// `UpperText` (trap `0xA456`), from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpperText(textPtr: Ptr, len: INTEGER) {
    ::core::arch::asm!(
        ".short 0xA456",
        inout("a0") textPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") len as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LowerText` (trap `0xA056`), from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LowerText")] pub fn LowerText(textPtr: Ptr, len: INTEGER);
}
/// `LowerText` (trap `0xA056`), from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LowerText(textPtr: Ptr, len: INTEGER) {
    ::core::arch::asm!(
        ".short 0xA056",
        inout("a0") textPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") len as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StripText` (trap `0xA256`), from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StripText")] pub fn StripText(textPtr: Ptr, len: INTEGER);
}
/// `StripText` (trap `0xA256`), from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StripText(textPtr: Ptr, len: INTEGER) {
    ::core::arch::asm!(
        ".short 0xA256",
        inout("a0") textPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") len as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StripUpperText` (trap `0xA656`), from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StripUpperText")] pub fn StripUpperText(textPtr: Ptr, len: INTEGER);
}
/// `StripUpperText` (trap `0xA656`), from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StripUpperText(textPtr: Ptr, len: INTEGER) {
    ::core::arch::asm!(
        ".short 0xA656",
        inout("a0") textPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") len as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UprText` (trap `0xA054`), from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UprText")] pub fn UprText(textPtr: Ptr, len: INTEGER);
}
/// `UprText` (trap `0xA054`), from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UprText(textPtr: Ptr, len: INTEGER) {
    ::core::arch::asm!(
        ".short 0xA054",
        inout("a0") textPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") len as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LwrText` (trap `0xA056`), from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LwrText")] pub fn LwrText(textPtr: Ptr, len: INTEGER);
}
/// `LwrText` (trap `0xA056`), from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LwrText(textPtr: Ptr, len: INTEGER) {
    ::core::arch::asm!(
        ".short 0xA056",
        inout("a0") textPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") len as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `TruncText`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TruncText(width: INTEGER, textPtr: Ptr, length: *mut INTEGER, truncWhere: TruncCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TruncText")] fn TruncText(width: INTEGER, textPtr: Ptr, length: *mut INTEGER, truncWhere: TruncCode) -> u32; }
    let __r = TruncText(width, textPtr, length, truncWhere);
    __r as INTEGER
}
/// `TruncText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TruncText(width: INTEGER, textPtr: Ptr, length: *mut INTEGER, truncWhere: TruncCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x820C, 0xFFDE, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) width as u16,
        a1 = in(reg) textPtr as usize as u32,
        a2 = in(reg) length as usize as u32,
        a3 = in(reg) truncWhere as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FindWordBreaks`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindWordBreaks")] pub fn FindWordBreaks(textPtr: Ptr, textLength: INTEGER, offset: INTEGER, leadingEdge: Boolean, breaks: BreakTablePtr, offsets: *mut OffsetPair, script: ScriptCode);
}
/// `FindWordBreaks`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindWordBreaks(textPtr: Ptr, textLength: INTEGER, offset: INTEGER, leadingEdge: Boolean, breaks: BreakTablePtr, offsets: *mut OffsetPair, script: ScriptCode) {
    let __a: [u32; 7] = [textPtr as usize as u32, textLength as i32 as u32, offset as i32 as u32, leadingEdge as u32, breaks as usize as u32, offsets as usize as u32, script as i32 as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        ".short 0x2F3C, 0xC012, 0x001A, 0xA8B5",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NFindWord`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NFindWord")] pub fn NFindWord(textPtr: Ptr, textLength: INTEGER, offset: INTEGER, leadingEdge: Boolean, nbreaks: BreakTablePtr, offsets: *mut OffsetPair);
}
/// `NFindWord`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NFindWord(textPtr: Ptr, textLength: INTEGER, offset: INTEGER, leadingEdge: Boolean, nbreaks: BreakTablePtr, offsets: *mut OffsetPair) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x8012, 0xFFE2, 0xA8B5",
        a0 = in(reg) textPtr as usize as u32,
        a1 = in(reg) textLength as u16,
        a2 = in(reg) offset as u16,
        a3 = in(reg_data) leadingEdge as u8,
        a4 = in(reg) nbreaks as usize as u32,
        a5 = in(reg) offsets as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PortionText`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PortionText")] pub fn PortionText(textPtr: Ptr, textLength: i32) -> Fixed;
}
/// `PortionText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PortionText(textPtr: Ptr, textLength: i32) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x8408, 0x0024, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) textPtr as usize as u32,
        a1 = in(reg) textLength as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

/// `IntlTokenize`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IntlTokenize(tokenParam: TokenBlockPtr) -> TokenResults {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IntlTokenize")] fn IntlTokenize(tokenParam: TokenBlockPtr) -> u32; }
    let __r = IntlTokenize(tokenParam);
    __r as TokenResults
}
/// `IntlTokenize`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IntlTokenize(tokenParam: TokenBlockPtr) -> TokenResults {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x8204, 0xFFFA, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tokenParam as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as TokenResults
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScript`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScript")] pub fn GetScript(script: INTEGER, verb: INTEGER) -> i32;
}
/// `GetScript`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetScript(script: INTEGER, verb: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x8404, 0x000C, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) script as u16,
        a1 = in(reg) verb as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `SetScript`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetScript(script: INTEGER, verb: INTEGER, param: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetScript")] fn SetScript(script: INTEGER, verb: INTEGER, param: i32) -> u32; }
    let __r = SetScript(script, verb, param);
    __r as OSErr
}
/// `SetScript`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetScript(script: INTEGER, verb: INTEGER, param: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x8208, 0x000E, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) script as u16,
        a1 = in(reg) verb as u16,
        a2 = in(reg) param as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ScriptOrder`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ScriptOrder(script1: ScriptCode, script2: ScriptCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScriptOrder")] fn ScriptOrder(script1: ScriptCode, script2: ScriptCode) -> u32; }
    let __r = ScriptOrder(script1, script2);
    __r as INTEGER
}
/// `ScriptOrder`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ScriptOrder(script1: ScriptCode, script2: ScriptCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x3F3C, 0x001E, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) script1 as u16,
        a1 = in(reg) script2 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `LanguageOrder`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LanguageOrder(language1: LangCode, language2: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LanguageOrder")] fn LanguageOrder(language1: LangCode, language2: LangCode) -> u32; }
    let __r = LanguageOrder(language1, language2);
    __r as INTEGER
}
/// `LanguageOrder`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn LanguageOrder(language1: LangCode, language2: LangCode) -> INTEGER {
    extern "C" { fn __mtb_LanguageOrder(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_LanguageOrder(language1 as i32 as u32, language2 as i32 as u32);
    (__r as u16) as INTEGER
}

/// `StringOrder`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StringOrder(aStr: ConstStr255Param, bStr: ConstStr255Param, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringOrder")] fn StringOrder(aStr: ConstStr255Param, bStr: ConstStr255Param, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> u32; }
    let __r = StringOrder(aStr, bStr, aScript, bScript, aLang, bLang);
    __r as INTEGER
}
/// `StringOrder`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn StringOrder(aStr: ConstStr255Param, bStr: ConstStr255Param, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { fn __mtb_StringOrder(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_StringOrder(aStr as usize as u32, bStr as usize as u32, aScript as i32 as u32, bScript as i32 as u32, aLang as i32 as u32, bLang as i32 as u32);
    (__r as u16) as INTEGER
}

/// `TextOrder`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TextOrder(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextOrder")] fn TextOrder(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> u32; }
    let __r = TextOrder(aPtr, bPtr, aLen, bLen, aScript, bScript, aLang, bLang);
    __r as INTEGER
}
/// `TextOrder`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TextOrder(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { fn __mtb_TextOrder(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32) -> u32; }
    let __r = __mtb_TextOrder(aPtr as usize as u32, bPtr as usize as u32, aLen as i32 as u32, bLen as i32 as u32, aScript as i32 as u32, bScript as i32 as u32, aLang as i32 as u32, bLang as i32 as u32);
    (__r as u16) as INTEGER
}

/// `CompareText`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompareText(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompareText")] fn CompareText(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, itl2Handle: Handle) -> u32; }
    let __r = CompareText(aPtr, bPtr, aLen, bLen, itl2Handle);
    __r as INTEGER
}
/// `CompareText`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CompareText(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_CompareText(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_CompareText(aPtr as usize as u32, bPtr as usize as u32, aLen as i32 as u32, bLen as i32 as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `IdenticalText`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IdenticalText(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IdenticalText")] fn IdenticalText(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, itl2Handle: Handle) -> u32; }
    let __r = IdenticalText(aPtr, bPtr, aLen, bLen, itl2Handle);
    __r as INTEGER
}
/// `IdenticalText`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IdenticalText(aPtr: *const c_void, bPtr: *const c_void, aLen: INTEGER, bLen: INTEGER, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_IdenticalText(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_IdenticalText(aPtr as usize as u32, bPtr as usize as u32, aLen as i32 as u32, bLen as i32 as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `CompareString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompareString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompareString")] fn CompareString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> u32; }
    let __r = CompareString(aStr, bStr, itl2Handle);
    __r as INTEGER
}
/// `CompareString`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CompareString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_CompareString(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_CompareString(aStr as usize as u32, bStr as usize as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `IdenticalString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IdenticalString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IdenticalString")] fn IdenticalString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> u32; }
    let __r = IdenticalString(aStr, bStr, itl2Handle);
    __r as INTEGER
}
/// `IdenticalString`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IdenticalString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_IdenticalString(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_IdenticalString(aStr as usize as u32, bStr as usize as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `IUCompPString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUCompPString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUCompPString")] fn IUCompPString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> u32; }
    let __r = IUCompPString(aStr, bStr, itl2Handle);
    __r as INTEGER
}
/// `IUCompPString`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IUCompPString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_IUCompPString(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_IUCompPString(aStr as usize as u32, bStr as usize as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `IUEqualPString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUEqualPString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUEqualPString")] fn IUEqualPString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> u32; }
    let __r = IUEqualPString(aStr, bStr, itl2Handle);
    __r as INTEGER
}
/// `IUEqualPString`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IUEqualPString(aStr: ConstStr255Param, bStr: ConstStr255Param, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_IUEqualPString(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_IUEqualPString(aStr as usize as u32, bStr as usize as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `IUStringOrder`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUStringOrder(aStr: ConstStr255Param, bStr: ConstStr255Param, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUStringOrder")] fn IUStringOrder(aStr: ConstStr255Param, bStr: ConstStr255Param, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> u32; }
    let __r = IUStringOrder(aStr, bStr, aScript, bScript, aLang, bLang);
    __r as INTEGER
}
/// `IUStringOrder`, from the SDK's `ScriptMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IUStringOrder(aStr: ConstStr255Param, bStr: ConstStr255Param, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { fn __mtb_IUStringOrder(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_IUStringOrder(aStr as usize as u32, bStr as usize as u32, aScript as i32 as u32, bScript as i32 as u32, aLang as i32 as u32, bLang as i32 as u32);
    (__r as u16) as INTEGER
}

/// `FormatRecToString`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FormatRecToString(myCanonical: *const NumFormatStringRec, partsTable: *const NumberParts, outString: *mut Byte, positions: *mut FVector) -> FormatStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FormatRecToString")] fn FormatRecToString(myCanonical: *const NumFormatStringRec, partsTable: *const NumberParts, outString: *mut Byte, positions: *mut FVector) -> u32; }
    let __r = FormatRecToString(myCanonical, partsTable, outString, positions);
    __r as FormatStatus
}
/// `FormatRecToString`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FormatRecToString(myCanonical: *const NumFormatStringRec, partsTable: *const NumberParts, outString: *mut Byte, positions: *mut FVector) -> FormatStatus {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x8210, 0xFFEA, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) myCanonical as usize as u32,
        a1 = in(reg) partsTable as usize as u32,
        a2 = in(reg) outString as usize as u32,
        a3 = in(reg) positions as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as FormatStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetFormatOrder`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFormatOrder")] pub fn GetFormatOrder(ordering: FormatOrderPtr, firstFormat: INTEGER, lastFormat: INTEGER, lineRight: Boolean, rlDirProc: StyleRunDirectionUPP, dirParam: Ptr);
}
/// `GetFormatOrder`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFormatOrder(ordering: FormatOrderPtr, firstFormat: INTEGER, lastFormat: INTEGER, lineRight: Boolean, rlDirProc: StyleRunDirectionUPP, dirParam: Ptr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x8012, 0xFFFC, 0xA8B5",
        a0 = in(reg) ordering as usize as u32,
        a1 = in(reg) firstFormat as u16,
        a2 = in(reg) lastFormat as u16,
        a3 = in(reg_data) lineRight as u8,
        a4 = in(reg) rlDirProc as usize as u32,
        a5 = in(reg) dirParam as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `ValidDate`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ValidDate(date: *mut LongDateRec, flags: i32, newSecs: *mut LongDateTime) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ValidDate")] fn ValidDate(date: *mut LongDateRec, flags: i32, newSecs: *mut LongDateTime) -> u32; }
    let __r = ValidDate(date, flags, newSecs);
    __r as INTEGER
}
/// `ValidDate`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ValidDate(date: *mut LongDateRec, flags: i32, newSecs: *mut LongDateTime) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x820C, 0xFFE4, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) date as usize as u32,
        a1 = in(reg) flags as u32,
        a2 = in(reg) newSecs as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IsCmdChar`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsCmdChar(event: *const EventRecord, test: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsCmdChar")] fn IsCmdChar(event: *const EventRecord, test: INTEGER) -> u32; }
    let __r = IsCmdChar(event, test);
    __r as Boolean
}
/// `IsCmdChar`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsCmdChar(event: *const EventRecord, test: INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x8206, 0xFFD0, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) event as usize as u32,
        a1 = in(reg) test as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `NPixel2Char`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NPixel2Char(textBuf: Ptr, textLen: i32, slop: Fixed, pixelWidth: Fixed, leadingEdge: *mut Boolean, widthRemaining: *mut Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> INTEGER {
    let __a: [u32; 9] = [textBuf as usize as u32, textLen as u32, slop as u32, pixelWidth as u32, leadingEdge as usize as u32, widthRemaining as usize as u32, styleRunPosition as i32 as u32, numer as u32, denom as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x2F3C, 0x8222, 0x002E, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `NChar2Pixel`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NChar2Pixel(textBuf: Ptr, textLen: i32, slop: Fixed, offset: i32, direction: INTEGER, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> INTEGER {
    let __a: [u32; 8] = [textBuf as usize as u32, textLen as u32, slop as u32, offset as u32, direction as i32 as u32, styleRunPosition as i32 as u32, numer as u32, denom as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x2F3C, 0x821C, 0x0030, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `NDrawJust`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NDrawJust(textPtr: Ptr, textLength: i32, slop: Fixed, styleRunPosition: JustStyleCode, numer: Point, denom: Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x8016, 0x0032, 0xA8B5",
        a0 = in(reg) textPtr as usize as u32,
        a1 = in(reg) textLength as u32,
        a2 = in(reg) slop as u32,
        a3 = in(reg) styleRunPosition as u16,
        a4 = in(reg) numer as u32,
        a5 = in(reg) denom as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `NMeasureJust`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NMeasureJust(textPtr: Ptr, textLength: i32, slop: Fixed, charLocs: Ptr, styleRunPosition: JustStyleCode, numer: Point, denom: Point) {
    let __a: [u32; 7] = [textPtr as usize as u32, textLength as u32, slop as u32, charLocs as usize as u32, styleRunPosition as i32 as u32, numer as u32, denom as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x2F3C, 0x801A, 0x0034, 0xA8B5",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `NPortionText`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NPortionText(textPtr: Ptr, textLength: i32, styleRunPosition: JustStyleCode, numer: Point, denom: Point) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x8412, 0x0036, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) textPtr as usize as u32,
        a1 = in(reg) textLength as u32,
        a2 = in(reg) styleRunPosition as u16,
        a3 = in(reg) numer as u32,
        a4 = in(reg) denom as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScriptUtilityAddress`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScriptUtilityAddress")] pub fn GetScriptUtilityAddress(selector: INTEGER, Before: Boolean, script: ScriptCode) -> Ptr;
}
/// `GetScriptUtilityAddress`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetScriptUtilityAddress(selector: INTEGER, Before: Boolean, script: ScriptCode) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0xC404, 0x0038, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) selector as u16,
        a1 = in(reg_data) Before as u8,
        a2 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetScriptUtilityAddress`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetScriptUtilityAddress")] pub fn SetScriptUtilityAddress(selector: INTEGER, Before: Boolean, routineAddr: Ptr, script: ScriptCode);
}
/// `SetScriptUtilityAddress`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetScriptUtilityAddress(selector: INTEGER, Before: Boolean, routineAddr: Ptr, script: ScriptCode) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0xC008, 0x003A, 0xA8B5",
        a0 = in(reg) selector as u16,
        a1 = in(reg_data) Before as u8,
        a2 = in(reg) routineAddr as usize as u32,
        a3 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScriptQDPatchAddress`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScriptQDPatchAddress")] pub fn GetScriptQDPatchAddress(trapNum: INTEGER, before: Boolean, forPrinting: Boolean, script: ScriptCode) -> Ptr;
}
/// `GetScriptQDPatchAddress`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetScriptQDPatchAddress(trapNum: INTEGER, before: Boolean, forPrinting: Boolean, script: ScriptCode) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0xC406, 0x003C, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) trapNum as u16,
        a1 = in(reg_data) before as u8,
        a2 = in(reg_data) forPrinting as u8,
        a3 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetScriptQDPatchAddress`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetScriptQDPatchAddress")] pub fn SetScriptQDPatchAddress(trapNum: INTEGER, before: Boolean, forPrinting: Boolean, routineAddr: Ptr, script: ScriptCode);
}
/// `SetScriptQDPatchAddress`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetScriptQDPatchAddress(trapNum: INTEGER, before: Boolean, forPrinting: Boolean, routineAddr: Ptr, script: ScriptCode) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x2F3C, 0xC00A, 0x003E, 0xA8B5",
        a0 = in(reg) trapNum as u16,
        a1 = in(reg_data) before as u8,
        a2 = in(reg_data) forPrinting as u8,
        a3 = in(reg) routineAddr as usize as u32,
        a4 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `StandardGlyphs`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StandardGlyphs(dataStream: *mut c_void, size: ByteCount) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StandardGlyphs")] fn StandardGlyphs(dataStream: *mut c_void, size: ByteCount) -> u32; }
    let __r = StandardGlyphs(dataStream, size);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ExitToShell` (trap `0xA9F4`), from the SDK's `SegmentLdr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExitToShell")] pub fn ExitToShell();
}
/// `ExitToShell` (trap `0xA9F4`), from the SDK's `SegmentLdr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ExitToShell() {
    ::core::arch::asm!(
        ".short 0xA9F4",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CountAppFiles`, from the SDK's `SegmentLdr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CountAppFiles(messagep: *mut INTEGER, countp: *mut INTEGER) {
    extern "C" { fn __mtb_CountAppFiles(_a0: u32, _a1: u32); }
    __mtb_CountAppFiles(messagep as usize as u32, countp as usize as u32);
}

/// `GetAppFiles`, from the SDK's `SegmentLdr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetAppFiles(index: INTEGER, filep: *mut AppFile) {
    extern "C" { fn __mtb_GetAppFiles(_a0: u32, _a1: u32); }
    __mtb_GetAppFiles(index as i32 as u32, filep as usize as u32);
}

/// `ClrAppFiles`, from the SDK's `SegmentLdr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ClrAppFiles(index: INTEGER) {
    extern "C" { fn __mtb_ClrAppFiles(_a0: u32); }
    __mtb_ClrAppFiles(index as i32 as u32);
}

/// `GetAppParms` (trap `0xA9F5`), from the SDK's `SegmentLdr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetAppParms(namep: StringPtr, rnp: *mut INTEGER, aphandp: *mut Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9F5",
        a0 = in(reg) namep as usize as u32,
        a1 = in(reg) rnp as usize as u32,
        a2 = in(reg) aphandp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `UnloadSeg` (trap `0xA9F1`), from the SDK's `SegmentLdr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnloadSeg(addr: *mut c_void) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9F1",
        a0 = in(reg) addr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `RAMSDOpen`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn RAMSDOpen(port: SPortSel) -> OSErr {
    extern "C" { fn __mtb_RAMSDOpen(_a0: u32) -> u32; }
    let __r = __mtb_RAMSDOpen(port as i32 as u32);
    (__r as u16) as OSErr
}

/// `RAMSDClose`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn RAMSDClose(port: SPortSel) {
    extern "C" { fn __mtb_RAMSDClose(_a0: u32); }
    __mtb_RAMSDClose(port as i32 as u32);
}

/// `SerReset`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerReset(rn: INTEGER, config: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerReset")] fn SerReset(rn: INTEGER, config: INTEGER) -> u32; }
    let __r = SerReset(rn, config);
    __r as OSErr
}
/// `SerReset`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerReset(rn: INTEGER, config: INTEGER) -> OSErr {
    extern "C" { fn __mtb_SerReset(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SerReset(rn as i32 as u32, config as i32 as u32);
    (__r as u16) as OSErr
}

/// `SerSetBuf`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerSetBuf(rn: INTEGER, p: Ptr, len: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerSetBuf")] fn SerSetBuf(rn: INTEGER, p: Ptr, len: INTEGER) -> u32; }
    let __r = SerSetBuf(rn, p, len);
    __r as OSErr
}
/// `SerSetBuf`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerSetBuf(rn: INTEGER, p: Ptr, len: INTEGER) -> OSErr {
    extern "C" { fn __mtb_SerSetBuf(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_SerSetBuf(rn as i32 as u32, p as usize as u32, len as i32 as u32);
    (__r as u16) as OSErr
}

/// `SerHShake`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerHShake(rn: INTEGER, flags: *const SerShk) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerHShake")] fn SerHShake(rn: INTEGER, flags: *const SerShk) -> u32; }
    let __r = SerHShake(rn, flags);
    __r as OSErr
}
/// `SerHShake`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerHShake(rn: INTEGER, flags: *const SerShk) -> OSErr {
    extern "C" { fn __mtb_SerHShake(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SerHShake(rn as i32 as u32, flags as usize as u32);
    (__r as u16) as OSErr
}

/// `SerSetBrk`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerSetBrk(rn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerSetBrk")] fn SerSetBrk(rn: INTEGER) -> u32; }
    let __r = SerSetBrk(rn);
    __r as OSErr
}
/// `SerSetBrk`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerSetBrk(rn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_SerSetBrk(_a0: u32) -> u32; }
    let __r = __mtb_SerSetBrk(rn as i32 as u32);
    (__r as u16) as OSErr
}

/// `SerClrBrk`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerClrBrk(rn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerClrBrk")] fn SerClrBrk(rn: INTEGER) -> u32; }
    let __r = SerClrBrk(rn);
    __r as OSErr
}
/// `SerClrBrk`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerClrBrk(rn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_SerClrBrk(_a0: u32) -> u32; }
    let __r = __mtb_SerClrBrk(rn as i32 as u32);
    (__r as u16) as OSErr
}

/// `SerGetBuf`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerGetBuf(rn: INTEGER, lp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerGetBuf")] fn SerGetBuf(rn: INTEGER, lp: *mut LONGINT) -> u32; }
    let __r = SerGetBuf(rn, lp);
    __r as OSErr
}
/// `SerGetBuf`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerGetBuf(rn: INTEGER, lp: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_SerGetBuf(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SerGetBuf(rn as i32 as u32, lp as usize as u32);
    (__r as u16) as OSErr
}

/// `SerStatus`, from the SDK's `Serial`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SerStatus(rn: INTEGER, serstap: *mut SerStaRec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SerStatus")] fn SerStatus(rn: INTEGER, serstap: *mut SerStaRec) -> u32; }
    let __r = SerStatus(rn, serstap);
    __r as OSErr
}
/// `SerStatus`, from the SDK's `Serial`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SerStatus(rn: INTEGER, serstap: *mut SerStaRec) -> OSErr {
    extern "C" { fn __mtb_SerStatus(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_SerStatus(rn as i32 as u32, serstap as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShutDwnPower`, from the SDK's `ShutDown`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShutDwnPower")] pub fn ShutDwnPower();
}
/// `ShutDwnPower`, from the SDK's `ShutDown`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShutDwnPower() {
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0001, 0xA895",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShutDwnStart`, from the SDK's `ShutDown`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShutDwnStart")] pub fn ShutDwnStart();
}
/// `ShutDwnStart`, from the SDK's `ShutDown`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShutDwnStart() {
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0002, 0xA895",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShutDwnInstall`, from the SDK's `ShutDown`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShutDwnInstall")] pub fn ShutDwnInstall(shutdown_proc: ProcPtr, flags: i16);
}
/// `ShutDwnInstall`, from the SDK's `ShutDown`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShutDwnInstall(shutdown_proc: ProcPtr, flags: i16) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x3F3C, 0x0003, 0xA895",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(shutdown_proc),
        a1 = in(reg) flags as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShutDwnRemove`, from the SDK's `ShutDown`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShutDwnRemove")] pub fn ShutDwnRemove(shutdown_proc: ProcPtr);
}
/// `ShutDwnRemove`, from the SDK's `ShutDown`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShutDwnRemove(shutdown_proc: ProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0004, 0xA895",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(shutdown_proc),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SReadByte`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadByte(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadByte")] fn SReadByte(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadByte(spBlkPtr);
    __r as OSErr
}
/// `SReadByte`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadByte(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7000, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadWord`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadWord(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadWord")] fn SReadWord(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadWord(spBlkPtr);
    __r as OSErr
}
/// `SReadWord`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadWord(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadLong`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadLong(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadLong")] fn SReadLong(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadLong(spBlkPtr);
    __r as OSErr
}
/// `SReadLong`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadLong(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SGetCString`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SGetCString(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGetCString")] fn SGetCString(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SGetCString(spBlkPtr);
    __r as OSErr
}
/// `SGetCString`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGetCString(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7003, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SGetBlock`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SGetBlock(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGetBlock")] fn SGetBlock(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SGetBlock(spBlkPtr);
    __r as OSErr
}
/// `SGetBlock`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGetBlock(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SFindStruct`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SFindStruct(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFindStruct")] fn SFindStruct(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SFindStruct(spBlkPtr);
    __r as OSErr
}
/// `SFindStruct`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFindStruct(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadStruct`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadStruct(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadStruct")] fn SReadStruct(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadStruct(spBlkPtr);
    __r as OSErr
}
/// `SReadStruct`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadStruct(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7007, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SVersion`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SVersion(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SVersion")] fn SVersion(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SVersion(spBlkPtr);
    __r as OSErr
}
/// `SVersion`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SVersion(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SetSRsrcState`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSRsrcState(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSRsrcState")] fn SetSRsrcState(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SetSRsrcState(spBlkPtr);
    __r as OSErr
}
/// `SetSRsrcState`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSRsrcState(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7009, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `InsertSRTRec`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertSRTRec(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertSRTRec")] fn InsertSRTRec(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = InsertSRTRec(spBlkPtr);
    __r as OSErr
}
/// `InsertSRTRec`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertSRTRec(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SGetSRsrc`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SGetSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGetSRsrc")] fn SGetSRsrc(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SGetSRsrc(spBlkPtr);
    __r as OSErr
}
/// `SGetSRsrc`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGetSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SGetTypeSRsrc`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SGetTypeSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGetTypeSRsrc")] fn SGetTypeSRsrc(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SGetTypeSRsrc(spBlkPtr);
    __r as OSErr
}
/// `SGetTypeSRsrc`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGetTypeSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700C, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SGetSRsrcPtr`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SGetSRsrcPtr(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGetSRsrcPtr")] fn SGetSRsrcPtr(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SGetSRsrcPtr(spBlkPtr);
    __r as OSErr
}
/// `SGetSRsrcPtr`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGetSRsrcPtr(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701D, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadInfo`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadInfo(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadInfo")] fn SReadInfo(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadInfo(spBlkPtr);
    __r as OSErr
}
/// `SReadInfo`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadInfo(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7010, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadPRAMRec`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadPRAMRec(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadPRAMRec")] fn SReadPRAMRec(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadPRAMRec(spBlkPtr);
    __r as OSErr
}
/// `SReadPRAMRec`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadPRAMRec(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7011, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SPutPRAMRec`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPutPRAMRec(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPutPRAMRec")] fn SPutPRAMRec(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SPutPRAMRec(spBlkPtr);
    __r as OSErr
}
/// `SPutPRAMRec`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPutPRAMRec(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7012, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadFHeader`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadFHeader(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadFHeader")] fn SReadFHeader(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadFHeader(spBlkPtr);
    __r as OSErr
}
/// `SReadFHeader`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadFHeader(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7013, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SNextSRsrc`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SNextSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SNextSRsrc")] fn SNextSRsrc(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SNextSRsrc(spBlkPtr);
    __r as OSErr
}
/// `SNextSRsrc`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SNextSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7014, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SNextTypeSRsrc`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SNextTypeSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SNextTypeSRsrc")] fn SNextTypeSRsrc(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SNextTypeSRsrc(spBlkPtr);
    __r as OSErr
}
/// `SNextTypeSRsrc`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SNextTypeSRsrc(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7015, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SRsrcInfo`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRsrcInfo(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRsrcInfo")] fn SRsrcInfo(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SRsrcInfo(spBlkPtr);
    __r as OSErr
}
/// `SRsrcInfo`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SRsrcInfo(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7016, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCkCardStat`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCkCardStat(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCkCardStat")] fn SCkCardStat(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SCkCardStat(spBlkPtr);
    __r as OSErr
}
/// `SCkCardStat`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCkCardStat(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7018, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadDrvrName`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadDrvrName(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadDrvrName")] fn SReadDrvrName(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadDrvrName(spBlkPtr);
    __r as OSErr
}
/// `SReadDrvrName`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadDrvrName(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7019, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SFindDevBase`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SFindDevBase(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFindDevBase")] fn SFindDevBase(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SFindDevBase(spBlkPtr);
    __r as OSErr
}
/// `SFindDevBase`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFindDevBase(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701B, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SFindBigDevBase`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SFindBigDevBase(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFindBigDevBase")] fn SFindBigDevBase(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SFindBigDevBase(spBlkPtr);
    __r as OSErr
}
/// `SFindBigDevBase`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFindBigDevBase(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701C, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `InitSDeclMgr`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitSDeclMgr(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitSDeclMgr")] fn InitSDeclMgr(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = InitSDeclMgr(spBlkPtr);
    __r as OSErr
}
/// `InitSDeclMgr`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitSDeclMgr(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7020, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SPrimaryInit`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPrimaryInit(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPrimaryInit")] fn SPrimaryInit(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SPrimaryInit(spBlkPtr);
    __r as OSErr
}
/// `SPrimaryInit`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPrimaryInit(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7021, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCardChanged`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCardChanged(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCardChanged")] fn SCardChanged(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SCardChanged(spBlkPtr);
    __r as OSErr
}
/// `SCardChanged`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCardChanged(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7022, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SExec`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SExec(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SExec")] fn SExec(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SExec(spBlkPtr);
    __r as OSErr
}
/// `SExec`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SExec(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7023, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SOffsetData`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SOffsetData(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SOffsetData")] fn SOffsetData(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SOffsetData(spBlkPtr);
    __r as OSErr
}
/// `SOffsetData`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SOffsetData(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7024, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SInitPRAMRecs`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SInitPRAMRecs(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SInitPRAMRecs")] fn SInitPRAMRecs(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SInitPRAMRecs(spBlkPtr);
    __r as OSErr
}
/// `SInitPRAMRecs`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SInitPRAMRecs(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7025, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SReadPBSize`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SReadPBSize(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SReadPBSize")] fn SReadPBSize(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SReadPBSize(spBlkPtr);
    __r as OSErr
}
/// `SReadPBSize`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SReadPBSize(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7026, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCalcStep`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCalcStep(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCalcStep")] fn SCalcStep(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SCalcStep(spBlkPtr);
    __r as OSErr
}
/// `SCalcStep`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCalcStep(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7028, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SInitSRsrcTable`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SInitSRsrcTable(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SInitSRsrcTable")] fn SInitSRsrcTable(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SInitSRsrcTable(spBlkPtr);
    __r as OSErr
}
/// `SInitSRsrcTable`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SInitSRsrcTable(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7029, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SSearchSRT`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SSearchSRT(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSearchSRT")] fn SSearchSRT(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SSearchSRT(spBlkPtr);
    __r as OSErr
}
/// `SSearchSRT`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SSearchSRT(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702A, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SUpdateSRT`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SUpdateSRT(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SUpdateSRT")] fn SUpdateSRT(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SUpdateSRT(spBlkPtr);
    __r as OSErr
}
/// `SUpdateSRT`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SUpdateSRT(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702B, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCalcSPointer`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCalcSPointer(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCalcSPointer")] fn SCalcSPointer(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SCalcSPointer(spBlkPtr);
    __r as OSErr
}
/// `SCalcSPointer`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCalcSPointer(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702C, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SGetDriver`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SGetDriver(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGetDriver")] fn SGetDriver(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SGetDriver(spBlkPtr);
    __r as OSErr
}
/// `SGetDriver`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGetDriver(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702D, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SPtrToSlot`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPtrToSlot(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPtrToSlot")] fn SPtrToSlot(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SPtrToSlot(spBlkPtr);
    __r as OSErr
}
/// `SPtrToSlot`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPtrToSlot(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702E, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SFindSInfoRecPtr`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SFindSInfoRecPtr(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFindSInfoRecPtr")] fn SFindSInfoRecPtr(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SFindSInfoRecPtr(spBlkPtr);
    __r as OSErr
}
/// `SFindSInfoRecPtr`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFindSInfoRecPtr(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702F, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SFindSRsrcPtr`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SFindSRsrcPtr(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFindSRsrcPtr")] fn SFindSRsrcPtr(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SFindSRsrcPtr(spBlkPtr);
    __r as OSErr
}
/// `SFindSRsrcPtr`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFindSRsrcPtr(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7030, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SDeleteSRTRec`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SDeleteSRTRec(spBlkPtr: SpBlockPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SDeleteSRTRec")] fn SDeleteSRTRec(spBlkPtr: SpBlockPtr) -> u32; }
    let __r = SDeleteSRTRec(spBlkPtr);
    __r as OSErr
}
/// `SDeleteSRTRec`, from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SDeleteSRTRec(spBlkPtr: SpBlockPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7031, 0xA06E",
        inout("a0") spBlkPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SIntInstall` (trap `0xA075`), from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SIntInstall(sIntQElemPtr: SQElemPtr, theSlot: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SIntInstall")] fn SIntInstall(sIntQElemPtr: SQElemPtr, theSlot: INTEGER) -> u32; }
    let __r = SIntInstall(sIntQElemPtr, theSlot);
    __r as OSErr
}
/// `SIntInstall` (trap `0xA075`), from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SIntInstall(sIntQElemPtr: SQElemPtr, theSlot: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA075",
        inout("a0") sIntQElemPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") theSlot as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SIntRemove` (trap `0xA076`), from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SIntRemove(sIntQElemPtr: SQElemPtr, theSlot: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SIntRemove")] fn SIntRemove(sIntQElemPtr: SQElemPtr, theSlot: INTEGER) -> u32; }
    let __r = SIntRemove(sIntQElemPtr, theSlot);
    __r as OSErr
}
/// `SIntRemove` (trap `0xA076`), from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SIntRemove(sIntQElemPtr: SQElemPtr, theSlot: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA076",
        inout("a0") sIntQElemPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") theSlot as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `OpenSlotSync` (trap `0xA200`), from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenSlotSync(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenSlotSync")] fn OpenSlotSync(paramBlock: ParmBlkPtr) -> u32; }
    let __r = OpenSlotSync(paramBlock);
    __r as OSErr
}
/// `OpenSlotSync` (trap `0xA200`), from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenSlotSync(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA200",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `OpenSlotAsync` (trap `0xA600`), from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenSlotAsync(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenSlotAsync")] fn OpenSlotAsync(paramBlock: ParmBlkPtr) -> u32; }
    let __r = OpenSlotAsync(paramBlock);
    __r as OSErr
}
/// `OpenSlotAsync` (trap `0xA600`), from the SDK's `Slots`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenSlotAsync(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA600",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `OpenSlot`, from the SDK's `Slots`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenSlot(paramBlock: ParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenSlot")] fn OpenSlot(paramBlock: ParmBlkPtr, async_: Boolean) -> u32; }
    let __r = OpenSlot(paramBlock, async_);
    __r as OSErr
}
/// `OpenSlot`, from the SDK's `Slots`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OpenSlot(paramBlock: ParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_OpenSlot(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OpenSlot(paramBlock as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `StartSound`, from the SDK's `SoundDvr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn StartSound(srec: Ptr, nb: LONGINT, comp: ProcPtr) {
    extern "C" { fn __mtb_StartSound(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_StartSound(srec as usize as u32, nb as u32, ::core::mem::transmute::<ProcPtr, u32>(comp));
}

/// `StopSound`, from the SDK's `SoundDvr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn StopSound() {
    extern "C" { fn __mtb_StopSound(); }
    __mtb_StopSound();
}

/// `SoundDone`, from the SDK's `SoundDvr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SoundDone() -> Boolean {
    extern "C" { fn __mtb_SoundDone() -> u32; }
    let __r = __mtb_SoundDone();
    (__r as u8) as Boolean
}

/// `GetSoundVol`, from the SDK's `SoundDvr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetSoundVol(volp: *mut INTEGER) {
    extern "C" { fn __mtb_GetSoundVol(_a0: u32); }
    __mtb_GetSoundVol(volp as usize as u32);
}

/// `SetSoundVol`, from the SDK's `SoundDvr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetSoundVol(vol: INTEGER) {
    extern "C" { fn __mtb_SetSoundVol(_a0: u32); }
    __mtb_SetSoundVol(vol as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SndGetSysBeepState`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndGetSysBeepState")] pub fn SndGetSysBeepState(statep: *mut INTEGER);
}
/// `SndGetSysBeepState`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndGetSysBeepState(statep: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0218, 0x0008, 0xA800",
        a0 = in(reg) statep as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SndSetSysBeepState`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndSetSysBeepState(state: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndSetSysBeepState")] fn SndSetSysBeepState(state: INTEGER) -> u32; }
    let __r = SndSetSysBeepState(state);
    __r as OSErr
}
/// `SndSetSysBeepState`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndSetSysBeepState(state: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x011C, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) state as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndChannelStatus`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndChannelStatus(chanp: SndChannelPtr, length: INTEGER, statusp: SCStatusPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndChannelStatus")] fn SndChannelStatus(chanp: SndChannelPtr, length: INTEGER, statusp: SCStatusPtr) -> u32; }
    let __r = SndChannelStatus(chanp, length, statusp);
    __r as OSErr
}
/// `SndChannelStatus`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndChannelStatus(chanp: SndChannelPtr, length: INTEGER, statusp: SCStatusPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0510, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg) length as u16,
        a2 = in(reg) statusp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndManagerStatus`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndManagerStatus(length: INTEGER, statusp: SMStatusPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndManagerStatus")] fn SndManagerStatus(length: INTEGER, statusp: SMStatusPtr) -> u32; }
    let __r = SndManagerStatus(length, statusp);
    __r as OSErr
}
/// `SndManagerStatus`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndManagerStatus(length: INTEGER, statusp: SMStatusPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0314, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) length as u16,
        a1 = in(reg) statusp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SndSoundManagerVersion`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndSoundManagerVersion")] pub fn SndSoundManagerVersion() -> NumVersion;
}
/// `SndSoundManagerVersion`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndSoundManagerVersion() -> NumVersion {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x203C, 0x000C, 0x0008, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ::core::mem::transmute::<u32, NumVersion>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MACEVersion`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MACEVersion")] pub fn MACEVersion() -> NumVersion;
}
/// `MACEVersion`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MACEVersion() -> NumVersion {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7010, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ::core::mem::transmute::<u32, NumVersion>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SPBVersion`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBVersion")] pub fn SPBVersion() -> NumVersion;
}
/// `SPBVersion`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBVersion() -> NumVersion {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7014, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ::core::mem::transmute::<u32, NumVersion>(__r)
}

/// `SndStartFilePlay`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndStartFilePlay(chanp: SndChannelPtr, refnum: INTEGER, resnum: INTEGER, buffersize: LONGINT, bufferp: Ptr, theselectionp: AudioSelectionPtr, completionp: ProcPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndStartFilePlay")] fn SndStartFilePlay(chanp: SndChannelPtr, refnum: INTEGER, resnum: INTEGER, buffersize: LONGINT, bufferp: Ptr, theselectionp: AudioSelectionPtr, completionp: ProcPtr, async_: Boolean) -> u32; }
    let __r = SndStartFilePlay(chanp, refnum, resnum, buffersize, bufferp, theselectionp, completionp, async_);
    __r as OSErr
}
/// `SndStartFilePlay`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndStartFilePlay(chanp: SndChannelPtr, refnum: INTEGER, resnum: INTEGER, buffersize: LONGINT, bufferp: Ptr, theselectionp: AudioSelectionPtr, completionp: ProcPtr, async_: Boolean) -> OSErr {
    let __a: [u32; 8] = [chanp as usize as u32, refnum as i32 as u32, resnum as i32 as u32, buffersize as u32, bufferp as usize as u32, theselectionp as usize as u32, ::core::mem::transmute::<ProcPtr, u32>(completionp), async_ as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.b (31,%a0), -(%sp)",
        ".short 0x203C, 0x0D00, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndPauseFilePlay`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndPauseFilePlay(chanp: SndChannelPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndPauseFilePlay")] fn SndPauseFilePlay(chanp: SndChannelPtr) -> u32; }
    let __r = SndPauseFilePlay(chanp);
    __r as OSErr
}
/// `SndPauseFilePlay`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndPauseFilePlay(chanp: SndChannelPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0204, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndStopFilePlay`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndStopFilePlay(chanp: SndChannelPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndStopFilePlay")] fn SndStopFilePlay(chanp: SndChannelPtr, async_: Boolean) -> u32; }
    let __r = SndStopFilePlay(chanp, async_);
    __r as OSErr
}
