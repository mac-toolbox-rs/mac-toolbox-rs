#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetIndTermKey`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetIndTermKey")] pub fn TMGetIndTermKey(hTerm: TermHandle, id: INTEGER, theKey: *mut Byte);
}
/// `TMGetIndTermKey`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetIndTermKey(hTerm: TermHandle, id: INTEGER, theKey: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0330, a2: theKey as usize as u32, a1: id as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetErrorString`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetErrorString")] pub fn TMGetErrorString(hTerm: TermHandle, id: INTEGER, errMsg: *mut Byte);
}
/// `TMGetErrorString`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetErrorString(hTerm: TermHandle, id: INTEGER, errMsg: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0335, a2: errMsg as usize as u32, a1: id as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateTextEncoding`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateTextEncoding")] pub fn CreateTextEncoding(encodingBase: TextEncodingBase, encodingVariant: TextEncodingVariant, encodingFormat: TextEncodingFormat) -> TextEncoding;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTextEncodingBase`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTextEncodingBase")] pub fn GetTextEncodingBase(encoding: TextEncoding) -> TextEncodingBase;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTextEncodingVariant`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTextEncodingVariant")] pub fn GetTextEncodingVariant(encoding: TextEncoding) -> TextEncodingVariant;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTextEncodingFormat`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTextEncodingFormat")] pub fn GetTextEncodingFormat(encoding: TextEncoding) -> TextEncodingFormat;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResolveDefaultTextEncoding`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResolveDefaultTextEncoding")] pub fn ResolveDefaultTextEncoding(encoding: TextEncoding) -> TextEncoding;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTextEncodingName`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTextEncodingName")] pub fn GetTextEncodingName(iEncoding: TextEncoding, iNamePartSelector: TextEncodingNameSelector, iPreferredRegion: RegionCode, iPreferredEncoding: TextEncoding, iOutputBufLen: ByteCount, oNameLength: *mut ByteCount, oActualRegion: *mut RegionCode, oActualEncoding: *mut TextEncoding, oEncodingName: TextPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpgradeScriptInfoToTextEncoding`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpgradeScriptInfoToTextEncoding")] pub fn UpgradeScriptInfoToTextEncoding(iTextScriptID: ScriptCode, iTextLanguageID: LangCode, iRegionID: RegionCode, iTextFontname: ConstStr255Param, oEncoding: *mut TextEncoding) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RevertTextEncodingToScriptInfo`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RevertTextEncodingToScriptInfo")] pub fn RevertTextEncodingToScriptInfo(iEncoding: TextEncoding, oTextScriptID: *mut ScriptCode, oTextLanguageID: *mut LangCode, oTextFontname: StringPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NearestMacTextEncodings`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NearestMacTextEncodings")] pub fn NearestMacTextEncodings(generalEncoding: TextEncoding, bestMacEncoding: *mut TextEncoding, alternateMacEncoding: *mut TextEncoding) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCGetCharProperty`, from the SDK's `TextCommon`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCGetCharProperty")] pub fn UCGetCharProperty(charPtr: *const UniChar, textLength: UniCharCount, propType: UCCharPropertyType, propValue: *mut UCCharPropertyValue) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetText` (trap `0xA9CF`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetText")] pub fn TESetText(p: Ptr, ln: LONGINT, teh: TEHandle);
}
/// `TESetText` (trap `0xA9CF`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TESetText(p: Ptr, ln: LONGINT, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9CF",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) ln as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEGetText` (trap `0xA9CB`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetText")] pub fn TEGetText(teh: TEHandle) -> CharsHandle;
}
/// `TEGetText` (trap `0xA9CB`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetText(teh: TEHandle) -> CharsHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9CB",
        "move.l (%sp)+, %d0",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CharsHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetAlignment` (trap `0xA9DF`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetAlignment")] pub fn TESetAlignment(j: INTEGER, teh: TEHandle);
}
/// `TESetAlignment` (trap `0xA9DF`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TESetAlignment(j: INTEGER, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9DF",
        a0 = in(reg) j as u16,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEUpdate` (trap `0xA9D3`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEUpdate")] pub fn TEUpdate(r: *const Rect, teh: TEHandle);
}
/// `TEUpdate` (trap `0xA9D3`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEUpdate(r: *const Rect, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9D3",
        a0 = in(reg) r as usize as u32,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TETextBox` (trap `0xA9CE`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TETextBox")] pub fn TETextBox(p: Ptr, ln: LONGINT, r: *const Rect, j: INTEGER);
}
/// `TETextBox` (trap `0xA9CE`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TETextBox(p: Ptr, ln: LONGINT, r: *const Rect, j: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xA9CE",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) ln as u32,
        a2 = in(reg) r as usize as u32,
        a3 = in(reg) j as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEScroll` (trap `0xA9DD`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEScroll")] pub fn TEScroll(dh: INTEGER, dv: INTEGER, teh: TEHandle);
}
/// `TEScroll` (trap `0xA9DD`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEScroll(dh: INTEGER, dv: INTEGER, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9DD",
        a0 = in(reg) dh as u16,
        a1 = in(reg) dv as u16,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEKey` (trap `0xA9DC`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEKey")] pub fn TEKey(thec: CharParameter, teh: TEHandle);
}
/// `TEKey` (trap `0xA9DC`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEKey(thec: CharParameter, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9DC",
        a0 = in(reg) thec as u16,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECopy` (trap `0xA9D5`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECopy")] pub fn TECopy(teh: TEHandle);
}
/// `TECopy` (trap `0xA9D5`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TECopy(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9D5",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECut` (trap `0xA9D6`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECut")] pub fn TECut(teh: TEHandle);
}
/// `TECut` (trap `0xA9D6`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TECut(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9D6",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEPaste` (trap `0xA9DB`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEPaste")] pub fn TEPaste(teh: TEHandle);
}
/// `TEPaste` (trap `0xA9DB`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEPaste(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9DB",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEDelete` (trap `0xA9D7`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEDelete")] pub fn TEDelete(teh: TEHandle);
}
/// `TEDelete` (trap `0xA9D7`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEDelete(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9D7",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEInsert` (trap `0xA9DE`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEInsert")] pub fn TEInsert(p: Ptr, ln: LONGINT, teh: TEHandle);
}
/// `TEInsert` (trap `0xA9DE`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEInsert(p: Ptr, ln: LONGINT, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9DE",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) ln as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEPinScroll` (trap `0xA812`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEPinScroll")] pub fn TEPinScroll(dh: INTEGER, dv: INTEGER, teh: TEHandle);
}
/// `TEPinScroll` (trap `0xA812`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEPinScroll(dh: INTEGER, dv: INTEGER, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA812",
        a0 = in(reg) dh as u16,
        a1 = in(reg) dv as u16,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESelView` (trap `0xA811`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESelView")] pub fn TESelView(teh: TEHandle);
}
/// `TESelView` (trap `0xA811`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TESelView(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA811",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEAutoView` (trap `0xA813`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEAutoView")] pub fn TEAutoView(autoflag: Boolean, teh: TEHandle);
}
/// `TEAutoView` (trap `0xA813`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEAutoView(autoflag: Boolean, teh: TEHandle) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA813",
        a0 = in(reg_data) autoflag as u8,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEStyleNew` (trap `0xA83E`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEStyleNew")] pub fn TEStyleNew(dst: *const Rect, view: *const Rect) -> TEHandle;
}
/// `TEStyleNew` (trap `0xA83E`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEStyleNew(dst: *const Rect, view: *const Rect) -> TEHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA83E",
        "move.l (%sp)+, %d0",
        a0 = in(reg) dst as usize as u32,
        a1 = in(reg) view as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TEHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetStyleHandle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetStyleHandle")] pub fn TESetStyleHandle(theHandle: TEStyleHandle, teh: TEHandle);
}
/// `TESetStyleHandle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TESetStyleHandle(theHandle: TEStyleHandle, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0005, 0xA83D",
        a0 = in(reg) theHandle as usize as u32,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEGetStyleHandle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetStyleHandle")] pub fn TEGetStyleHandle(teh: TEHandle) -> TEStyleHandle;
}
/// `TEGetStyleHandle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetStyleHandle(teh: TEHandle) -> TEStyleHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0004, 0xA83D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TEStyleHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEGetStyleScrapHandle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetStyleScrapHandle")] pub fn TEGetStyleScrapHandle(teh: TEHandle) -> StScrpHandle;
}
/// `TEGetStyleScrapHandle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetStyleScrapHandle(teh: TEHandle) -> StScrpHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xA83D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as StScrpHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEStyleInsert`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEStyleInsert")] pub fn TEStyleInsert(text: Ptr, length: LONGINT, hST: StScrpHandle, teh: TEHandle);
}
/// `TEStyleInsert`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEStyleInsert(text: Ptr, length: LONGINT, hST: StScrpHandle, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0007, 0xA83D",
        a0 = in(reg) text as usize as u32,
        a1 = in(reg) length as u32,
        a2 = in(reg) hST as usize as u32,
        a3 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TEGetOffset` (trap `0xA83C`), from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEGetOffset(pt: Point, teh: TEHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetOffset")] fn TEGetOffset(pt: Point, teh: TEHandle) -> u32; }
    let __r = TEGetOffset(pt, teh);
    __r as INTEGER
}
/// `TEGetOffset` (trap `0xA83C`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetOffset(pt: Point, teh: TEHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA83C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pt as u32,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `TEGetPoint`, from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEGetPoint(offset: INTEGER, teh: TEHandle) -> Point {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetPoint")] fn TEGetPoint(__r: *mut Point, offset: INTEGER, teh: TEHandle); }
    let mut __r = ::core::mem::MaybeUninit::<Point>::uninit();
    TEGetPoint(__r.as_mut_ptr(), offset, teh);
    __r.assume_init()
}
/// `TEGetPoint`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetPoint(offset: INTEGER, teh: TEHandle) -> Point {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0008, 0xA83D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) offset as u16,
        a1 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Point
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEGetHeight`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetHeight")] pub fn TEGetHeight(endLine: LONGINT, startLine: LONGINT, teh: TEHandle) -> i32;
}
/// `TEGetHeight`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetHeight(endLine: LONGINT, startLine: LONGINT, teh: TEHandle) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0009, 0xA83D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) endLine as u32,
        a1 = in(reg) startLine as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEGetStyle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetStyle")] pub fn TEGetStyle(offset: INTEGER, theStyle: *mut TextStyle, lineHeight: *mut INTEGER, fontAscent: *mut INTEGER, teh: TEHandle);
}
/// `TEGetStyle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEGetStyle(offset: INTEGER, theStyle: *mut TextStyle, lineHeight: *mut INTEGER, fontAscent: *mut INTEGER, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x0003, 0xA83D",
        a0 = in(reg) offset as u16,
        a1 = in(reg) theStyle as usize as u32,
        a2 = in(reg) lineHeight as usize as u32,
        a3 = in(reg) fontAscent as usize as u32,
        a4 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEStylePaste`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEStylePaste")] pub fn TEStylePaste(teh: TEHandle);
}
/// `TEStylePaste`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEStylePaste(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0000, 0xA83D",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetStyle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetStyle")] pub fn TESetStyle(mode: INTEGER, newStyle: *mut TextStyle, redraw: Boolean, teh: TEHandle);
}
/// `TESetStyle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TESetStyle(mode: INTEGER, newStyle: *mut TextStyle, redraw: Boolean, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0001, 0xA83D",
        a0 = in(reg) mode as u16,
        a1 = in(reg) newStyle as usize as u32,
        a2 = in(reg_data) redraw as u8,
        a3 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEReplaceStyle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEReplaceStyle")] pub fn TEReplaceStyle(mode: INTEGER, oldStyle: *mut TextStyle, newStyle: *mut TextStyle, redraw: Boolean, teh: TEHandle);
}
/// `TEReplaceStyle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEReplaceStyle(mode: INTEGER, oldStyle: *mut TextStyle, newStyle: *mut TextStyle, redraw: Boolean, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x0002, 0xA83D",
        a0 = in(reg) mode as u16,
        a1 = in(reg) oldStyle as usize as u32,
        a2 = in(reg) newStyle as usize as u32,
        a3 = in(reg_data) redraw as u8,
        a4 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TEContinuousStyle`, from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEContinuousStyle(modep: *mut INTEGER, thestyle: *mut TextStyle, teh: TEHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEContinuousStyle")] fn TEContinuousStyle(modep: *mut INTEGER, thestyle: *mut TextStyle, teh: TEHandle) -> u32; }
    let __r = TEContinuousStyle(modep, thestyle, teh);
    __r as Boolean
}
/// `TEContinuousStyle`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEContinuousStyle(modep: *mut INTEGER, thestyle: *mut TextStyle, teh: TEHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x000A, 0xA83D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) modep as usize as u32,
        a1 = in(reg) thestyle as usize as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEUseStyleScrap`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEUseStyleScrap")] pub fn TEUseStyleScrap(start: LONGINT, stop: LONGINT, newstyles: StScrpHandle, redraw: Boolean, teh: TEHandle);
}
/// `TEUseStyleScrap`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEUseStyleScrap(start: LONGINT, stop: LONGINT, newstyles: StScrpHandle, redraw: Boolean, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x000B, 0xA83D",
        a0 = in(reg) start as u32,
        a1 = in(reg) stop as u32,
        a2 = in(reg) newstyles as usize as u32,
        a3 = in(reg_data) redraw as u8,
        a4 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECustomHook`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECustomHook")] pub fn TECustomHook(sel: INTEGER, addr: *mut ProcPtr, teh: TEHandle);
}
/// `TECustomHook`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TECustomHook(sel: INTEGER, addr: *mut ProcPtr, teh: TEHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x000C, 0xA83D",
        a0 = in(reg) sel as u16,
        a1 = in(reg) addr as usize as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TENumStyles`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TENumStyles")] pub fn TENumStyles(start: LONGINT, stop: LONGINT, teh: TEHandle) -> LONGINT;
}
/// `TENumStyles`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TENumStyles(start: LONGINT, stop: LONGINT, teh: TEHandle) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x000D, 0xA83D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) start as u32,
        a1 = in(reg) stop as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEInit` (trap `0xA9CC`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEInit")] pub fn TEInit();
}
/// `TEInit` (trap `0xA9CC`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEInit() {
    ::core::arch::asm!(
        ".short 0xA9CC",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TENew` (trap `0xA9D2`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TENew")] pub fn TENew(dst: *const Rect, view: *const Rect) -> TEHandle;
}
/// `TENew` (trap `0xA9D2`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TENew(dst: *const Rect, view: *const Rect) -> TEHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9D2",
        "move.l (%sp)+, %d0",
        a0 = in(reg) dst as usize as u32,
        a1 = in(reg) view as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TEHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEDispose` (trap `0xA9CD`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEDispose")] pub fn TEDispose(teh: TEHandle);
}
/// `TEDispose` (trap `0xA9CD`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEDispose(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9CD",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEIdle` (trap `0xA9DA`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEIdle")] pub fn TEIdle(teh: TEHandle);
}
/// `TEIdle` (trap `0xA9DA`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEIdle(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9DA",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEClick` (trap `0xA9D4`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEClick")] pub fn TEClick(p: Point, ext: Boolean, teh: TEHandle);
}
/// `TEClick` (trap `0xA9D4`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEClick(p: Point, ext: Boolean, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9D4",
        a0 = in(reg) p as u32,
        a1 = in(reg_data) ext as u8,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetSelect` (trap `0xA9D1`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetSelect")] pub fn TESetSelect(start: LONGINT, stop: LONGINT, teh: TEHandle);
}
/// `TESetSelect` (trap `0xA9D1`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TESetSelect(start: LONGINT, stop: LONGINT, teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9D1",
        a0 = in(reg) start as u32,
        a1 = in(reg) stop as u32,
        a2 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEActivate` (trap `0xA9D8`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEActivate")] pub fn TEActivate(teh: TEHandle);
}
/// `TEActivate` (trap `0xA9D8`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEActivate(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9D8",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEDeactivate` (trap `0xA9D9`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEDeactivate")] pub fn TEDeactivate(teh: TEHandle);
}
/// `TEDeactivate` (trap `0xA9D9`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEDeactivate(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9D9",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetWordBreak`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetWordBreak")] pub fn TESetWordBreak(wb: ProcPtr, teh: TEHandle);
}
/// `TESetWordBreak`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TESetWordBreak(wb: ProcPtr, teh: TEHandle) {
    extern "C" { fn __mtb_TESetWordBreak(_a0: u32, _a1: u32); }
    __mtb_TESetWordBreak(::core::mem::transmute::<ProcPtr, u32>(wb), teh as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetClickLoop`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetClickLoop")] pub fn TESetClickLoop(cp: ProcPtr, teh: TEHandle);
}
/// `TESetClickLoop`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TESetClickLoop(cp: ProcPtr, teh: TEHandle) {
    extern "C" { fn __mtb_TESetClickLoop(_a0: u32, _a1: u32); }
    __mtb_TESetClickLoop(::core::mem::transmute::<ProcPtr, u32>(cp), teh as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECalText` (trap `0xA9D0`), from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECalText")] pub fn TECalText(teh: TEHandle);
}
/// `TECalText` (trap `0xA9D0`), from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TECalText(teh: TEHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9D0",
        a0 = in(reg) teh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TEFromScrap`, from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEFromScrap() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEFromScrap")] fn TEFromScrap() -> u32; }
    let __r = TEFromScrap();
    __r as OSErr
}
/// `TEFromScrap`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TEFromScrap() -> OSErr {
    extern "C" { fn __mtb_TEFromScrap() -> u32; }
    let __r = __mtb_TEFromScrap();
    (__r as u16) as OSErr
}

/// `TEToScrap`, from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEToScrap() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEToScrap")] fn TEToScrap() -> u32; }
    let __r = TEToScrap();
    __r as OSErr
}
/// `TEToScrap`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TEToScrap() -> OSErr {
    extern "C" { fn __mtb_TEToScrap() -> u32; }
    let __r = __mtb_TEToScrap();
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEScrapHandle`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEScrapHandle")] pub fn TEScrapHandle() -> Handle;
}
/// `TEScrapHandle`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TEScrapHandle() -> Handle {
    extern "C" { fn __mtb_TEScrapHandle() -> u32; }
    let __r = __mtb_TEScrapHandle();
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TEGetScrapLength`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetScrapLength")] pub fn TEGetScrapLength() -> LONGINT;
}
/// `TEGetScrapLength`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TEGetScrapLength() -> LONGINT {
    extern "C" { fn __mtb_TEGetScrapLength() -> u32; }
    let __r = __mtb_TEGetScrapLength();
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TESetScrapLength`, from the SDK's `TextEdit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TESetScrapLength")] pub fn TESetScrapLength(ln: LONGINT);
}
/// `TESetScrapLength`, from the SDK's `TextEdit`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TESetScrapLength(ln: LONGINT) {
    extern "C" { fn __mtb_TESetScrapLength(_a0: u32); }
    __mtb_TESetScrapLength(ln as u32);
}

/// `TEFeatureFlag`, from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEFeatureFlag(feature: i16, action: i16, te: TEHandle) -> i16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEFeatureFlag")] fn TEFeatureFlag(feature: i16, action: i16, te: TEHandle) -> u32; }
    let __r = TEFeatureFlag(feature, action, te);
    __r as i16
}
/// `TEFeatureFlag`, from the SDK's `TextEdit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TEFeatureFlag(feature: i16, action: i16, te: TEHandle) -> i16 {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x000E, 0xA83D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) feature as u16,
        a1 = in(reg) action as u16,
        a2 = in(reg) te as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i16
}

/// `TEGetHiliteRgn`, from the SDK's `TextEdit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TEGetHiliteRgn(region: RgnHandle, hTE: TEHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TEGetHiliteRgn")] fn TEGetHiliteRgn(region: RgnHandle, hTE: TEHandle) -> u32; }
    let __r = TEGetHiliteRgn(region, hTE);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountAvailableTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountAvailableTextEncodings")] pub fn TECCountAvailableTextEncodings(numberEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetAvailableTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetAvailableTextEncodings")] pub fn TECGetAvailableTextEncodings(availableEncodings: *mut TextEncoding, maxAvailableEncodings: ItemCount, actualAvailableEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountDirectTextEncodingConversions`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountDirectTextEncodingConversions")] pub fn TECCountDirectTextEncodingConversions(numberOfEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetDirectTextEncodingConversions`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetDirectTextEncodingConversions")] pub fn TECGetDirectTextEncodingConversions(availableConversions: *mut TECConversionInfo, maxAvailableConversions: ItemCount, actualAvailableConversions: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountDestinationTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountDestinationTextEncodings")] pub fn TECCountDestinationTextEncodings(inputEncoding: TextEncoding, numberOfEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetDestinationTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetDestinationTextEncodings")] pub fn TECGetDestinationTextEncodings(inputEncoding: TextEncoding, destinationEncodings: *mut TextEncoding, maxDestinationEncodings: ItemCount, actualDestinationEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetTextEncodingInternetName`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetTextEncodingInternetName")] pub fn TECGetTextEncodingInternetName(textEncoding: TextEncoding, encodingName: StringPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetTextEncodingFromInternetName`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetTextEncodingFromInternetName")] pub fn TECGetTextEncodingFromInternetName(textEncoding: *mut TextEncoding, encodingName: ConstStr255Param) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCreateConverter`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCreateConverter")] pub fn TECCreateConverter(newEncodingConverter: *mut TECObjectRef, inputEncoding: TextEncoding, outputEncoding: TextEncoding) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCreateConverterFromPath`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCreateConverterFromPath")] pub fn TECCreateConverterFromPath(newEncodingConverter: *mut TECObjectRef, inPath: *const TextEncoding, inEncodings: ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECDisposeConverter`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECDisposeConverter")] pub fn TECDisposeConverter(newEncodingConverter: TECObjectRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECClearConverterContextInfo`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECClearConverterContextInfo")] pub fn TECClearConverterContextInfo(encodingConverter: TECObjectRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECConvertText`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECConvertText")] pub fn TECConvertText(encodingConverter: TECObjectRef, inputBuffer: ConstTextPtr, inputBufferLength: ByteCount, actualInputLength: *mut ByteCount, outputBuffer: TextPtr, outputBufferLength: ByteCount, actualOutputLength: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECFlushText`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECFlushText")] pub fn TECFlushText(encodingConverter: TECObjectRef, outputBuffer: TextPtr, outputBufferLength: ByteCount, actualOutputLength: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountSubTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountSubTextEncodings")] pub fn TECCountSubTextEncodings(inputEncoding: TextEncoding, numberOfEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetSubTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetSubTextEncodings")] pub fn TECGetSubTextEncodings(inputEncoding: TextEncoding, subEncodings: *mut TextEncoding, maxSubEncodings: ItemCount, actualSubEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetEncodingList`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetEncodingList")] pub fn TECGetEncodingList(encodingConverter: TECObjectRef, numEncodings: *mut ItemCount, encodingList: *mut Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCreateOneToManyConverter`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCreateOneToManyConverter")] pub fn TECCreateOneToManyConverter(newEncodingConverter: *mut TECObjectRef, inputEncoding: TextEncoding, numOutputEncodings: ItemCount, outputEncodings: *const TextEncoding) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECConvertTextToMultipleEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECConvertTextToMultipleEncodings")] pub fn TECConvertTextToMultipleEncodings(encodingConverter: TECObjectRef, inputBuffer: ConstTextPtr, inputBufferLength: ByteCount, actualInputLength: *mut ByteCount, outputBuffer: TextPtr, outputBufferLength: ByteCount, actualOutputLength: *mut ByteCount, outEncodingsBuffer: *mut TextEncodingRun, maxOutEncodingRuns: ItemCount, actualOutEncodingRuns: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECFlushMultipleEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECFlushMultipleEncodings")] pub fn TECFlushMultipleEncodings(encodingConverter: TECObjectRef, outputBuffer: TextPtr, outputBufferLength: ByteCount, actualOutputLength: *mut ByteCount, outEncodingsBuffer: *mut TextEncodingRun, maxOutEncodingRuns: ItemCount, actualOutEncodingRuns: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountWebTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountWebTextEncodings")] pub fn TECCountWebTextEncodings(locale: RegionCode, numberEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetWebTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetWebTextEncodings")] pub fn TECGetWebTextEncodings(locale: RegionCode, availableEncodings: *mut TextEncoding, maxAvailableEncodings: ItemCount, actualAvailableEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountMailTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountMailTextEncodings")] pub fn TECCountMailTextEncodings(locale: RegionCode, numberEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetMailTextEncodings`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetMailTextEncodings")] pub fn TECGetMailTextEncodings(locale: RegionCode, availableEncodings: *mut TextEncoding, maxAvailableEncodings: ItemCount, actualAvailableEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCountAvailableSniffers`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCountAvailableSniffers")] pub fn TECCountAvailableSniffers(numberOfEncodings: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECGetAvailableSniffers`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECGetAvailableSniffers")] pub fn TECGetAvailableSniffers(availableSniffers: *mut TextEncoding, maxAvailableSniffers: ItemCount, actualAvailableSniffers: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECCreateSniffer`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECCreateSniffer")] pub fn TECCreateSniffer(encodingSniffer: *mut TECSnifferObjectRef, testEncodings: *mut TextEncoding, numTextEncodings: ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECSniffTextEncoding`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECSniffTextEncoding")] pub fn TECSniffTextEncoding(encodingSniffer: TECSnifferObjectRef, inputBuffer: TextPtr, inputBufferLength: ByteCount, testEncodings: *mut TextEncoding, numTextEncodings: ItemCount, numErrsArray: *mut ItemCount, maxErrs: ItemCount, numFeaturesArray: *mut ItemCount, maxFeatures: ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECDisposeSniffer`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECDisposeSniffer")] pub fn TECDisposeSniffer(encodingSniffer: TECSnifferObjectRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECClearSnifferContextInfo`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECClearSnifferContextInfo")] pub fn TECClearSnifferContextInfo(encodingSniffer: TECSnifferObjectRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TECSetBasicOptions`, from the SDK's `TextEncodingConverter`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TECSetBasicOptions")] pub fn TECSetBasicOptions(encodingConverter: TECObjectRef, controlFlags: OptionBits) -> OSStatus;
}

/// `NewTSMDocument`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewTSMDocument(numOfInterface: INTEGER, supportedInterfaceTypes: *mut OSType, idocID: *mut TSMDocumentID, refcon: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewTSMDocument")] fn NewTSMDocument(numOfInterface: INTEGER, supportedInterfaceTypes: *mut OSType, idocID: *mut TSMDocumentID, refcon: i32) -> u32; }
    let __r = NewTSMDocument(numOfInterface, supportedInterfaceTypes, idocID, refcon);
    __r as OSErr
}
/// `NewTSMDocument`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewTSMDocument(numOfInterface: INTEGER, supportedInterfaceTypes: *mut OSType, idocID: *mut TSMDocumentID, refcon: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7000, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) numOfInterface as u16,
        a1 = in(reg) supportedInterfaceTypes as usize as u32,
        a2 = in(reg) idocID as usize as u32,
        a3 = in(reg) refcon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteTSMDocument`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteTSMDocument(idocID: TSMDocumentID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteTSMDocument")] fn DeleteTSMDocument(idocID: TSMDocumentID) -> u32; }
    let __r = DeleteTSMDocument(idocID);
    __r as OSErr
}
/// `DeleteTSMDocument`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteTSMDocument(idocID: TSMDocumentID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7001, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ActivateTSMDocument`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ActivateTSMDocument(idocID: TSMDocumentID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ActivateTSMDocument")] fn ActivateTSMDocument(idocID: TSMDocumentID) -> u32; }
    let __r = ActivateTSMDocument(idocID);
    __r as OSErr
}
/// `ActivateTSMDocument`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ActivateTSMDocument(idocID: TSMDocumentID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeactivateTSMDocument`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeactivateTSMDocument(idocID: TSMDocumentID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeactivateTSMDocument")] fn DeactivateTSMDocument(idocID: TSMDocumentID) -> u32; }
    let __r = DeactivateTSMDocument(idocID);
    __r as OSErr
}
/// `DeactivateTSMDocument`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeactivateTSMDocument(idocID: TSMDocumentID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7003, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FixTSMDocument`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FixTSMDocument(idocID: TSMDocumentID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixTSMDocument")] fn FixTSMDocument(idocID: TSMDocumentID) -> u32; }
    let __r = FixTSMDocument(idocID);
    __r as OSErr
}
/// `FixTSMDocument`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixTSMDocument(idocID: TSMDocumentID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7007, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetServiceList`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetServiceList(numOfInterface: INTEGER, supportedInterfaceTypes: *mut OSType, serviceInfo: *mut TextServiceListHandle, seedValue: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetServiceList")] fn GetServiceList(numOfInterface: INTEGER, supportedInterfaceTypes: *mut OSType, serviceInfo: *mut TextServiceListHandle, seedValue: *mut i32) -> u32; }
    let __r = GetServiceList(numOfInterface, supportedInterfaceTypes, serviceInfo, seedValue);
    __r as OSErr
}
/// `GetServiceList`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetServiceList(numOfInterface: INTEGER, supportedInterfaceTypes: *mut OSType, serviceInfo: *mut TextServiceListHandle, seedValue: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7008, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) numOfInterface as u16,
        a1 = in(reg) supportedInterfaceTypes as usize as u32,
        a2 = in(reg) serviceInfo as usize as u32,
        a3 = in(reg) seedValue as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OpenTextService`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenTextService(idocID: TSMDocumentID, aComponent: Component, aComponentInstance: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenTextService")] fn OpenTextService(idocID: TSMDocumentID, aComponent: Component, aComponentInstance: *mut ComponentInstance) -> u32; }
    let __r = OpenTextService(idocID, aComponent, aComponentInstance);
    __r as OSErr
}
/// `OpenTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenTextService(idocID: TSMDocumentID, aComponent: Component, aComponentInstance: *mut ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7009, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        a1 = in(reg) aComponent as usize as u32,
        a2 = in(reg) aComponentInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseTextService`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseTextService(idocID: TSMDocumentID, aComponentInstance: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseTextService")] fn CloseTextService(idocID: TSMDocumentID, aComponentInstance: ComponentInstance) -> u32; }
    let __r = CloseTextService(idocID, aComponentInstance);
    __r as OSErr
}
/// `CloseTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseTextService(idocID: TSMDocumentID, aComponentInstance: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700A, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        a1 = in(reg) aComponentInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SendAEFromTSMComponent`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SendAEFromTSMComponent(theAppleEvent: *const AppleEvent, reply: *mut AppleEvent, sendMode: AESendMode, sendPriority: AESendPriority, timeOutInTicks: i32, idleProc: AEIdleUPP, filterProc: AEFilterUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SendAEFromTSMComponent")] fn SendAEFromTSMComponent(theAppleEvent: *const AppleEvent, reply: *mut AppleEvent, sendMode: AESendMode, sendPriority: AESendPriority, timeOutInTicks: i32, idleProc: AEIdleUPP, filterProc: AEFilterUPP) -> u32; }
    let __r = SendAEFromTSMComponent(theAppleEvent, reply, sendMode, sendPriority, timeOutInTicks, idleProc, filterProc);
    __r as OSErr
}
/// `SendAEFromTSMComponent`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SendAEFromTSMComponent(theAppleEvent: *const AppleEvent, reply: *mut AppleEvent, sendMode: AESendMode, sendPriority: AESendPriority, timeOutInTicks: i32, idleProc: AEIdleUPP, filterProc: AEFilterUPP) -> OSErr {
    let __a: [u32; 7] = [theAppleEvent as usize as u32, reply as usize as u32, sendMode as u32, sendPriority as i32 as u32, timeOutInTicks as u32, ::core::mem::transmute::<AEIdleUPP, u32>(idleProc), ::core::mem::transmute::<AEFilterUPP, u32>(filterProc)];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x700B, 0xAA54",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDefaultInputMethod`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDefaultInputMethod(ts: Component, slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDefaultInputMethod")] fn SetDefaultInputMethod(ts: Component, slRecordPtr: *mut ScriptLanguageRecord) -> u32; }
    let __r = SetDefaultInputMethod(ts, slRecordPtr);
    __r as OSErr
}
/// `SetDefaultInputMethod`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDefaultInputMethod(ts: Component, slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700C, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        a1 = in(reg) slRecordPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDefaultInputMethod`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDefaultInputMethod(ts: *mut Component, slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDefaultInputMethod")] fn GetDefaultInputMethod(ts: *mut Component, slRecordPtr: *mut ScriptLanguageRecord) -> u32; }
    let __r = GetDefaultInputMethod(ts, slRecordPtr);
    __r as OSErr
}
/// `GetDefaultInputMethod`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDefaultInputMethod(ts: *mut Component, slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700D, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        a1 = in(reg) slRecordPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetTextServiceLanguage`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTextServiceLanguage(slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTextServiceLanguage")] fn SetTextServiceLanguage(slRecordPtr: *mut ScriptLanguageRecord) -> u32; }
    let __r = SetTextServiceLanguage(slRecordPtr);
    __r as OSErr
}
/// `SetTextServiceLanguage`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTextServiceLanguage(slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700E, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) slRecordPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetTextServiceLanguage`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTextServiceLanguage(slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTextServiceLanguage")] fn GetTextServiceLanguage(slRecordPtr: *mut ScriptLanguageRecord) -> u32; }
    let __r = GetTextServiceLanguage(slRecordPtr);
    __r as OSErr
}
/// `GetTextServiceLanguage`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTextServiceLanguage(slRecordPtr: *mut ScriptLanguageRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700F, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) slRecordPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UseInputWindow`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UseInputWindow(idocID: TSMDocumentID, useWindow: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UseInputWindow")] fn UseInputWindow(idocID: TSMDocumentID, useWindow: Boolean) -> u32; }
    let __r = UseInputWindow(idocID, useWindow);
    __r as OSErr
}
/// `UseInputWindow`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UseInputWindow(idocID: TSMDocumentID, useWindow: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7010, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) idocID as usize as u32,
        a1 = in(reg_data) useWindow as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewServiceWindow`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewServiceWindow(wStorage: *mut c_void, boundsRect: *const Rect, title: ConstStr255Param, visible: Boolean, theProc: INTEGER, behind: WindowPtr, goAwayFlag: Boolean, ts: ComponentInstance, window: *mut WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewServiceWindow")] fn NewServiceWindow(wStorage: *mut c_void, boundsRect: *const Rect, title: ConstStr255Param, visible: Boolean, theProc: INTEGER, behind: WindowPtr, goAwayFlag: Boolean, ts: ComponentInstance, window: *mut WindowPtr) -> u32; }
    let __r = NewServiceWindow(wStorage, boundsRect, title, visible, theProc, behind, goAwayFlag, ts, window);
    __r as OSErr
}
/// `NewServiceWindow`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewServiceWindow(wStorage: *mut c_void, boundsRect: *const Rect, title: ConstStr255Param, visible: Boolean, theProc: INTEGER, behind: WindowPtr, goAwayFlag: Boolean, ts: ComponentInstance, window: *mut WindowPtr) -> OSErr {
    let __a: [u32; 9] = [wStorage as usize as u32, boundsRect as usize as u32, title as usize as u32, visible as u32, theProc as i32 as u32, behind as usize as u32, goAwayFlag as u32, ts as usize as u32, window as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x7011, 0xAA54",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseServiceWindow`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseServiceWindow(window: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseServiceWindow")] fn CloseServiceWindow(window: WindowPtr) -> u32; }
    let __r = CloseServiceWindow(window);
    __r as OSErr
}
/// `CloseServiceWindow`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseServiceWindow(window: WindowPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7012, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) window as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFrontServiceWindow`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFrontServiceWindow(window: *mut WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFrontServiceWindow")] fn GetFrontServiceWindow(window: *mut WindowPtr) -> u32; }
    let __r = GetFrontServiceWindow(window);
    __r as OSErr
}
/// `GetFrontServiceWindow`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFrontServiceWindow(window: *mut WindowPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7013, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) window as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindServiceWindow`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindServiceWindow(thePoint: Point, theWindow: *mut WindowPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindServiceWindow")] fn FindServiceWindow(thePoint: Point, theWindow: *mut WindowPtr) -> u32; }
    let __r = FindServiceWindow(thePoint, theWindow);
    __r as INTEGER
}
/// `FindServiceWindow`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindServiceWindow(thePoint: Point, theWindow: *mut WindowPtr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7017, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thePoint as u32,
        a1 = in(reg) theWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `InitTSMAwareApplication`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitTSMAwareApplication() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitTSMAwareApplication")] fn InitTSMAwareApplication() -> u32; }
    let __r = InitTSMAwareApplication();
    __r as OSErr
}
/// `InitTSMAwareApplication`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitTSMAwareApplication() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7014, 0xAA54",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseTSMAwareApplication`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseTSMAwareApplication() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseTSMAwareApplication")] fn CloseTSMAwareApplication() -> u32; }
    let __r = CloseTSMAwareApplication();
    __r as OSErr
}
/// `CloseTSMAwareApplication`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseTSMAwareApplication() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7015, 0xAA54",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `TSMEvent`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TSMEvent(event: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TSMEvent")] fn TSMEvent(event: *mut EventRecord) -> u32; }
    let __r = TSMEvent(event);
    __r as Boolean
}
/// `TSMEvent`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TSMEvent(event: *mut EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7004, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) event as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `TSMMenuSelect`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TSMMenuSelect(menuResult: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TSMMenuSelect")] fn TSMMenuSelect(menuResult: i32) -> u32; }
    let __r = TSMMenuSelect(menuResult);
    __r as Boolean
}
/// `TSMMenuSelect`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TSMMenuSelect(menuResult: i32) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7005, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) menuResult as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `SetTSMCursor`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTSMCursor(mousePos: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTSMCursor")] fn SetTSMCursor(mousePos: Point) -> u32; }
    let __r = SetTSMCursor(mousePos);
    __r as Boolean
}
/// `SetTSMCursor`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTSMCursor(mousePos: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7006, 0xAA54",
        "move.w (%sp)+, %d0",
        a0 = in(reg) mousePos as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitiateTextService`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitiateTextService")] pub fn InitiateTextService(ts: ComponentInstance) -> ComponentResult;
}
/// `InitiateTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitiateTextService(ts: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TerminateTextService`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TerminateTextService")] pub fn TerminateTextService(ts: ComponentInstance) -> ComponentResult;
}
/// `TerminateTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TerminateTextService(ts: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ActivateTextService`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ActivateTextService")] pub fn ActivateTextService(ts: ComponentInstance) -> ComponentResult;
}
/// `ActivateTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ActivateTextService(ts: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeactivateTextService`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeactivateTextService")] pub fn DeactivateTextService(ts: ComponentInstance) -> ComponentResult;
}
/// `DeactivateTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeactivateTextService(ts: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextServiceEvent`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextServiceEvent")] pub fn TextServiceEvent(ts: ComponentInstance, numOfEvents: INTEGER, event: *mut EventRecord) -> ComponentResult;
}
/// `TextServiceEvent`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextServiceEvent(ts: ComponentInstance, numOfEvents: INTEGER, event: *mut EventRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        a1 = in(reg) numOfEvents as u16,
        a2 = in(reg) event as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTextServiceMenu`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTextServiceMenu")] pub fn GetTextServiceMenu(ts: ComponentInstance, serviceMenu: *mut MenuHandle) -> ComponentResult;
}
/// `GetTextServiceMenu`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTextServiceMenu(ts: ComponentInstance, serviceMenu: *mut MenuHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        a1 = in(reg) serviceMenu as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextServiceMenuSelect`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextServiceMenuSelect")] pub fn TextServiceMenuSelect(ts: ComponentInstance, serviceMenu: MenuHandle, item: INTEGER) -> ComponentResult;
}
/// `TextServiceMenuSelect`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextServiceMenuSelect(ts: ComponentInstance, serviceMenu: MenuHandle, item: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0008, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        a1 = in(reg) serviceMenu as usize as u32,
        a2 = in(reg) item as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixTextService`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixTextService")] pub fn FixTextService(ts: ComponentInstance) -> ComponentResult;
}
/// `FixTextService`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FixTextService(ts: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0009, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTextServiceCursor`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTextServiceCursor")] pub fn SetTextServiceCursor(ts: ComponentInstance, mousePos: Point) -> ComponentResult;
}
/// `SetTextServiceCursor`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTextServiceCursor(ts: ComponentInstance, mousePos: Point) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        a1 = in(reg) mousePos as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HidePaletteWindows`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HidePaletteWindows")] pub fn HidePaletteWindows(ts: ComponentInstance) -> ComponentResult;
}
/// `HidePaletteWindows`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HidePaletteWindows(ts: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x000B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ts as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScriptLanguageSupport`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScriptLanguageSupport")] pub fn GetScriptLanguageSupport(ts: ComponentInstance, scriptHdl: *mut ScriptLanguageSupportHandle) -> ComponentResult;
}

/// `NewCServiceWindow`, from the SDK's `TextServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewCServiceWindow(wStorage: *mut c_void, boundsRect: *const Rect, title: ConstStr255Param, visible: Boolean, theProc: SInt16, behind: WindowRef, goAwayFlag: Boolean, ts: ComponentInstance, window: *mut WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewCServiceWindow")] fn NewCServiceWindow(wStorage: *mut c_void, boundsRect: *const Rect, title: ConstStr255Param, visible: Boolean, theProc: SInt16, behind: WindowRef, goAwayFlag: Boolean, ts: ComponentInstance, window: *mut WindowRef) -> u32; }
    let __r = NewCServiceWindow(wStorage, boundsRect, title, visible, theProc, behind, goAwayFlag, ts, window);
    __r as OSErr
}
/// `NewCServiceWindow`, from the SDK's `TextServices`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewCServiceWindow(wStorage: *mut c_void, boundsRect: *const Rect, title: ConstStr255Param, visible: Boolean, theProc: SInt16, behind: WindowRef, goAwayFlag: Boolean, ts: ComponentInstance, window: *mut WindowRef) -> OSErr {
    let __a: [u32; 9] = [wStorage as usize as u32, boundsRect as usize as u32, title as usize as u32, visible as u32, theProc as i32 as u32, behind as usize as u32, goAwayFlag as u32, ts as usize as u32, window as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x701A, 0xAA54",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UCTextServiceEvent`, from the SDK's `TextServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UCTextServiceEvent")] pub fn UCTextServiceEvent(ts: ComponentInstance, numOfEvents: SInt16, event: *mut EventRecord, unicodeString: *mut UniChar, unicodeStrLength: UniCharCount) -> ComponentResult;
}

/// `CreateThreadPool`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateThreadPool(threadStyle: ThreadStyle, numToCreate: SInt16, stackSize: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateThreadPool")] fn CreateThreadPool(threadStyle: ThreadStyle, numToCreate: SInt16, stackSize: Size) -> u32; }
    let __r = CreateThreadPool(threadStyle, numToCreate, stackSize);
    __r as OSErr
}
/// `CreateThreadPool`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CreateThreadPool(threadStyle: ThreadStyle, numToCreate: SInt16, stackSize: Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0501, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadStyle as u32,
        a1 = in(reg) numToCreate as u16,
        a2 = in(reg) stackSize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFreeThreadCount`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFreeThreadCount(threadStyle: ThreadStyle, freeCount: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFreeThreadCount")] fn GetFreeThreadCount(threadStyle: ThreadStyle, freeCount: *mut SInt16) -> u32; }
    let __r = GetFreeThreadCount(threadStyle, freeCount);
    __r as OSErr
}
/// `GetFreeThreadCount`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFreeThreadCount(threadStyle: ThreadStyle, freeCount: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0402, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadStyle as u32,
        a1 = in(reg) freeCount as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSpecificFreeThreadCount`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSpecificFreeThreadCount(threadStyle: ThreadStyle, stackSize: Size, freeCount: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSpecificFreeThreadCount")] fn GetSpecificFreeThreadCount(threadStyle: ThreadStyle, stackSize: Size, freeCount: *mut SInt16) -> u32; }
    let __r = GetSpecificFreeThreadCount(threadStyle, stackSize, freeCount);
    __r as OSErr
}
/// `GetSpecificFreeThreadCount`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSpecificFreeThreadCount(threadStyle: ThreadStyle, stackSize: Size, freeCount: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0615, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadStyle as u32,
        a1 = in(reg) stackSize as u32,
        a2 = in(reg) freeCount as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDefaultThreadStackSize`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDefaultThreadStackSize(threadStyle: ThreadStyle, stackSize: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDefaultThreadStackSize")] fn GetDefaultThreadStackSize(threadStyle: ThreadStyle, stackSize: *mut Size) -> u32; }
    let __r = GetDefaultThreadStackSize(threadStyle, stackSize);
    __r as OSErr
}
/// `GetDefaultThreadStackSize`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDefaultThreadStackSize(threadStyle: ThreadStyle, stackSize: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0413, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadStyle as u32,
        a1 = in(reg) stackSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ThreadCurrentStackSpace`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ThreadCurrentStackSpace(thread: ThreadID, freeStack: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ThreadCurrentStackSpace")] fn ThreadCurrentStackSpace(thread: ThreadID, freeStack: *mut UInt32) -> u32; }
    let __r = ThreadCurrentStackSpace(thread, freeStack);
    __r as OSErr
}
/// `ThreadCurrentStackSpace`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ThreadCurrentStackSpace(thread: ThreadID, freeStack: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0414, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thread as u32,
        a1 = in(reg) freeStack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewThread`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewThread(threadStyle: ThreadStyle, threadEntry: ThreadEntryTPP, threadParam: *mut c_void, stackSize: Size, options: ThreadOptions, threadResult: *mut *mut c_void, threadMade: *mut ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewThread")] fn NewThread(threadStyle: ThreadStyle, threadEntry: ThreadEntryTPP, threadParam: *mut c_void, stackSize: Size, options: ThreadOptions, threadResult: *mut *mut c_void, threadMade: *mut ThreadID) -> u32; }
    let __r = NewThread(threadStyle, threadEntry, threadParam, stackSize, options, threadResult, threadMade);
    __r as OSErr
}
/// `NewThread`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewThread(threadStyle: ThreadStyle, threadEntry: ThreadEntryTPP, threadParam: *mut c_void, stackSize: Size, options: ThreadOptions, threadResult: *mut *mut c_void, threadMade: *mut ThreadID) -> OSErr {
    let __a: [u32; 7] = [threadStyle as u32, ::core::mem::transmute::<ThreadEntryTPP, u32>(threadEntry), threadParam as usize as u32, stackSize as u32, options as u32, threadResult as usize as u32, threadMade as usize as u32];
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
        ".short 0x303C, 0x0E03, 0xABF2",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetThreadScheduler`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetThreadScheduler(threadScheduler: ThreadSchedulerTPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThreadScheduler")] fn SetThreadScheduler(threadScheduler: ThreadSchedulerTPP) -> u32; }
    let __r = SetThreadScheduler(threadScheduler);
    __r as OSErr
}
/// `SetThreadScheduler`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThreadScheduler(threadScheduler: ThreadSchedulerTPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0209, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<ThreadSchedulerTPP, u32>(threadScheduler),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetThreadSwitcher`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetThreadSwitcher(thread: ThreadID, threadSwitcher: ThreadSwitchTPP, switchProcParam: *mut c_void, inOrOut: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThreadSwitcher")] fn SetThreadSwitcher(thread: ThreadID, threadSwitcher: ThreadSwitchTPP, switchProcParam: *mut c_void, inOrOut: Boolean) -> u32; }
    let __r = SetThreadSwitcher(thread, threadSwitcher, switchProcParam, inOrOut);
    __r as OSErr
}
/// `SetThreadSwitcher`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThreadSwitcher(thread: ThreadID, threadSwitcher: ThreadSwitchTPP, switchProcParam: *mut c_void, inOrOut: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0x303C, 0x070A, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thread as u32,
        a1 = in(reg) ::core::mem::transmute::<ThreadSwitchTPP, u32>(threadSwitcher),
        a2 = in(reg) switchProcParam as usize as u32,
        a3 = in(reg_data) inOrOut as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetThreadTerminator`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetThreadTerminator(thread: ThreadID, threadTerminator: ThreadTerminationTPP, terminationProcParam: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThreadTerminator")] fn SetThreadTerminator(thread: ThreadID, threadTerminator: ThreadTerminationTPP, terminationProcParam: *mut c_void) -> u32; }
    let __r = SetThreadTerminator(thread, threadTerminator, terminationProcParam);
    __r as OSErr
}
/// `SetThreadTerminator`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThreadTerminator(thread: ThreadID, threadTerminator: ThreadTerminationTPP, terminationProcParam: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0611, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thread as u32,
        a1 = in(reg) ::core::mem::transmute::<ThreadTerminationTPP, u32>(threadTerminator),
        a2 = in(reg) terminationProcParam as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeThread`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeThread(threadToDump: ThreadID, threadResult: *mut c_void, recycleThread: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeThread")] fn DisposeThread(threadToDump: ThreadID, threadResult: *mut c_void, recycleThread: Boolean) -> u32; }
    let __r = DisposeThread(threadToDump, threadResult, recycleThread);
    __r as OSErr
}
/// `DisposeThread`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeThread(threadToDump: ThreadID, threadResult: *mut c_void, recycleThread: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0504, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadToDump as u32,
        a1 = in(reg) threadResult as usize as u32,
        a2 = in(reg_data) recycleThread as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `YieldToAnyThread`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn YieldToAnyThread() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_YieldToAnyThread")] fn YieldToAnyThread() -> u32; }
    let __r = YieldToAnyThread();
    __r as OSErr
}
/// `YieldToAnyThread`, from the SDK's `Threads`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn YieldToAnyThread() -> OSErr {
    extern "C" { fn __mtb_YieldToAnyThread() -> u32; }
    let __r = __mtb_YieldToAnyThread();
    (__r as u16) as OSErr
}

/// `YieldToThread`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn YieldToThread(suggestedThread: ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_YieldToThread")] fn YieldToThread(suggestedThread: ThreadID) -> u32; }
    let __r = YieldToThread(suggestedThread);
    __r as OSErr
}
/// `YieldToThread`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn YieldToThread(suggestedThread: ThreadID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0205, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suggestedThread as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCurrentThread`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCurrentThread(currentThreadID: *mut ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCurrentThread")] fn GetCurrentThread(currentThreadID: *mut ThreadID) -> u32; }
    let __r = GetCurrentThread(currentThreadID);
    __r as OSErr
}
/// `GetCurrentThread`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCurrentThread(currentThreadID: *mut ThreadID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0206, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) currentThreadID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetThreadState`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetThreadState(threadToGet: ThreadID, threadState: *mut ThreadState) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThreadState")] fn GetThreadState(threadToGet: ThreadID, threadState: *mut ThreadState) -> u32; }
    let __r = GetThreadState(threadToGet, threadState);
    __r as OSErr
}
/// `GetThreadState`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThreadState(threadToGet: ThreadID, threadState: *mut ThreadState) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0407, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadToGet as u32,
        a1 = in(reg) threadState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetThreadState`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetThreadState(threadToSet: ThreadID, newState: ThreadState, suggestedThread: ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThreadState")] fn SetThreadState(threadToSet: ThreadID, newState: ThreadState, suggestedThread: ThreadID) -> u32; }
    let __r = SetThreadState(threadToSet, newState, suggestedThread);
    __r as OSErr
}
/// `SetThreadState`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThreadState(threadToSet: ThreadID, newState: ThreadState, suggestedThread: ThreadID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0508, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadToSet as u32,
        a1 = in(reg) newState as u16,
        a2 = in(reg) suggestedThread as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetThreadStateEndCritical`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetThreadStateEndCritical(threadToSet: ThreadID, newState: ThreadState, suggestedThread: ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThreadStateEndCritical")] fn SetThreadStateEndCritical(threadToSet: ThreadID, newState: ThreadState, suggestedThread: ThreadID) -> u32; }
    let __r = SetThreadStateEndCritical(threadToSet, newState, suggestedThread);
    __r as OSErr
}
/// `SetThreadStateEndCritical`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThreadStateEndCritical(threadToSet: ThreadID, newState: ThreadState, suggestedThread: ThreadID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0512, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadToSet as u32,
        a1 = in(reg) newState as u16,
        a2 = in(reg) suggestedThread as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ThreadBeginCritical`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ThreadBeginCritical() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ThreadBeginCritical")] fn ThreadBeginCritical() -> u32; }
    let __r = ThreadBeginCritical();
    __r as OSErr
}
/// `ThreadBeginCritical`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ThreadBeginCritical() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x700B, 0xABF2",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ThreadEndCritical`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ThreadEndCritical() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ThreadEndCritical")] fn ThreadEndCritical() -> u32; }
    let __r = ThreadEndCritical();
    __r as OSErr
}
/// `ThreadEndCritical`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ThreadEndCritical() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x700C, 0xABF2",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDebuggerNotificationProcs`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDebuggerNotificationProcs(notifyNewThread: DebuggerNewThreadTPP, notifyDisposeThread: DebuggerDisposeThreadTPP, notifyThreadScheduler: DebuggerThreadSchedulerTPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDebuggerNotificationProcs")] fn SetDebuggerNotificationProcs(notifyNewThread: DebuggerNewThreadTPP, notifyDisposeThread: DebuggerDisposeThreadTPP, notifyThreadScheduler: DebuggerThreadSchedulerTPP) -> u32; }
    let __r = SetDebuggerNotificationProcs(notifyNewThread, notifyDisposeThread, notifyThreadScheduler);
    __r as OSErr
}
/// `SetDebuggerNotificationProcs`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDebuggerNotificationProcs(notifyNewThread: DebuggerNewThreadTPP, notifyDisposeThread: DebuggerDisposeThreadTPP, notifyThreadScheduler: DebuggerThreadSchedulerTPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x060D, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<DebuggerNewThreadTPP, u32>(notifyNewThread),
        a1 = in(reg) ::core::mem::transmute::<DebuggerDisposeThreadTPP, u32>(notifyDisposeThread),
        a2 = in(reg) ::core::mem::transmute::<DebuggerThreadSchedulerTPP, u32>(notifyThreadScheduler),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetThreadCurrentTaskRef`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetThreadCurrentTaskRef(threadTRef: *mut ThreadTaskRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThreadCurrentTaskRef")] fn GetThreadCurrentTaskRef(threadTRef: *mut ThreadTaskRef) -> u32; }
    let __r = GetThreadCurrentTaskRef(threadTRef);
    __r as OSErr
}
/// `GetThreadCurrentTaskRef`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThreadCurrentTaskRef(threadTRef: *mut ThreadTaskRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020E, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadTRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetThreadStateGivenTaskRef`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetThreadStateGivenTaskRef(threadTRef: ThreadTaskRef, threadToGet: ThreadID, threadState: *mut ThreadState) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThreadStateGivenTaskRef")] fn GetThreadStateGivenTaskRef(threadTRef: ThreadTaskRef, threadToGet: ThreadID, threadState: *mut ThreadState) -> u32; }
    let __r = GetThreadStateGivenTaskRef(threadTRef, threadToGet, threadState);
    __r as OSErr
}
/// `GetThreadStateGivenTaskRef`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThreadStateGivenTaskRef(threadTRef: ThreadTaskRef, threadToGet: ThreadID, threadState: *mut ThreadState) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x060F, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadTRef as usize as u32,
        a1 = in(reg) threadToGet as u32,
        a2 = in(reg) threadState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetThreadReadyGivenTaskRef`, from the SDK's `Threads`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetThreadReadyGivenTaskRef(threadTRef: ThreadTaskRef, threadToSet: ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThreadReadyGivenTaskRef")] fn SetThreadReadyGivenTaskRef(threadTRef: ThreadTaskRef, threadToSet: ThreadID) -> u32; }
    let __r = SetThreadReadyGivenTaskRef(threadTRef, threadToSet);
    __r as OSErr
}
/// `SetThreadReadyGivenTaskRef`, from the SDK's `Threads`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThreadReadyGivenTaskRef(threadTRef: ThreadTaskRef, threadToSet: ThreadID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0410, 0xABF2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) threadTRef as usize as u32,
        a1 = in(reg) threadToSet as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsTime` (trap `0xA058`), from the SDK's `TimeMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsTime")] pub fn InsTime(taskp: QElemPtr);
}
/// `InsTime` (trap `0xA058`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsTime(taskp: QElemPtr) {
    ::core::arch::asm!(
        ".short 0xA058",
        inout("a0") taskp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsXTime` (trap `0xA458`), from the SDK's `TimeMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsXTime")] pub fn InsXTime(taskp: QElemPtr);
}
/// `InsXTime` (trap `0xA458`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsXTime(taskp: QElemPtr) {
    ::core::arch::asm!(
        ".short 0xA458",
        inout("a0") taskp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RmvTime` (trap `0xA059`), from the SDK's `TimeMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RmvTime")] pub fn RmvTime(taskp: QElemPtr);
}
/// `RmvTime` (trap `0xA059`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RmvTime(taskp: QElemPtr) {
    ::core::arch::asm!(
        ".short 0xA059",
        inout("a0") taskp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrimeTime` (trap `0xA05A`), from the SDK's `TimeMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrimeTime")] pub fn PrimeTime(taskp: QElemPtr, count: LONGINT);
}
/// `PrimeTime` (trap `0xA05A`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrimeTime(taskp: QElemPtr, count: LONGINT) {
    ::core::arch::asm!(
        ".short 0xA05A",
        inout("a0") taskp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") count as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Microseconds`, from the SDK's `TimeMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Microseconds")] pub fn Microseconds(microTickCount: *mut UnsignedWide);
}
/// `Microseconds`, from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Microseconds(microTickCount: *mut UnsignedWide) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA193, 0x225F, 0x22C8, 0x2280",
        a0 = in(reg) microTickCount as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `InstallTimeTask` (trap `0xA058`), from the SDK's `TimeMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallTimeTask(tmTaskPtr: QElemPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallTimeTask")] fn InstallTimeTask(tmTaskPtr: QElemPtr) -> u32; }
    let __r = InstallTimeTask(tmTaskPtr);
    __r as OSErr
}
/// `InstallTimeTask` (trap `0xA058`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InstallTimeTask(tmTaskPtr: QElemPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA058",
        inout("a0") tmTaskPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `InstallXTimeTask` (trap `0xA458`), from the SDK's `TimeMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallXTimeTask(tmTaskPtr: QElemPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallXTimeTask")] fn InstallXTimeTask(tmTaskPtr: QElemPtr) -> u32; }
    let __r = InstallXTimeTask(tmTaskPtr);
    __r as OSErr
}
/// `InstallXTimeTask` (trap `0xA458`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InstallXTimeTask(tmTaskPtr: QElemPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA458",
        inout("a0") tmTaskPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PrimeTimeTask` (trap `0xA05A`), from the SDK's `TimeMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrimeTimeTask(tmTaskPtr: QElemPtr, count: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrimeTimeTask")] fn PrimeTimeTask(tmTaskPtr: QElemPtr, count: i32) -> u32; }
    let __r = PrimeTimeTask(tmTaskPtr, count);
    __r as OSErr
}
/// `PrimeTimeTask` (trap `0xA05A`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrimeTimeTask(tmTaskPtr: QElemPtr, count: i32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA05A",
        inout("a0") tmTaskPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") count as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `RemoveTimeTask` (trap `0xA059`), from the SDK's `TimeMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveTimeTask(tmTaskPtr: QElemPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveTimeTask")] fn RemoveTimeTask(tmTaskPtr: QElemPtr) -> u32; }
    let __r = RemoveTimeTask(tmTaskPtr);
    __r as OSErr
}
/// `RemoveTimeTask` (trap `0xA059`), from the SDK's `TimeMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveTimeTask(tmTaskPtr: QElemPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA059",
        inout("a0") tmTaskPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KeyTranslate` (trap `0xA9C3`), from the SDK's `ToolboxEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KeyTranslate")] pub fn KeyTranslate(mapp: Ptr, code: u16, state: *mut u32) -> u32;
}
/// `KeyTranslate` (trap `0xA9C3`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn KeyTranslate(mapp: Ptr, code: u16, state: *mut u32) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9C3",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mapp as usize as u32,
        a1 = in(reg) code as u16,
        a2 = in(reg) state as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

/// `GetNextEvent` (trap `0xA970`), from the SDK's `ToolboxEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetNextEvent(em: INTEGER, evt: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextEvent")] fn GetNextEvent(em: INTEGER, evt: *mut EventRecord) -> u32; }
    let __r = GetNextEvent(em, evt);
    __r as Boolean
}
/// `GetNextEvent` (trap `0xA970`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextEvent(em: INTEGER, evt: *mut EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA970",
        "move.w (%sp)+, %d0",
        a0 = in(reg) em as u16,
        a1 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `WaitNextEvent` (trap `0xA860`), from the SDK's `ToolboxEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WaitNextEvent(mask: INTEGER, evp: *mut EventRecord, sleep: LONGINT, mousergn: RgnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WaitNextEvent")] fn WaitNextEvent(mask: INTEGER, evp: *mut EventRecord, sleep: LONGINT, mousergn: RgnHandle) -> u32; }
    let __r = WaitNextEvent(mask, evp, sleep, mousergn);
    __r as Boolean
}
/// `WaitNextEvent` (trap `0xA860`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WaitNextEvent(mask: INTEGER, evp: *mut EventRecord, sleep: LONGINT, mousergn: RgnHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA860",
        "move.w (%sp)+, %d0",
        a0 = in(reg) mask as u16,
        a1 = in(reg) evp as usize as u32,
        a2 = in(reg) sleep as u32,
        a3 = in(reg) mousergn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `EventAvail` (trap `0xA971`), from the SDK's `ToolboxEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EventAvail(em: INTEGER, evt: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EventAvail")] fn EventAvail(em: INTEGER, evt: *mut EventRecord) -> u32; }
    let __r = EventAvail(em, evt);
    __r as Boolean
}
/// `EventAvail` (trap `0xA971`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EventAvail(em: INTEGER, evt: *mut EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA971",
        "move.w (%sp)+, %d0",
        a0 = in(reg) em as u16,
        a1 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMouse` (trap `0xA972`), from the SDK's `ToolboxEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMouse")] pub fn GetMouse(p: *mut Point);
}
/// `GetMouse` (trap `0xA972`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMouse(p: *mut Point) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA972",
        a0 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `Button` (trap `0xA974`), from the SDK's `ToolboxEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Button() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Button")] fn Button() -> u32; }
    let __r = Button();
    __r as Boolean
}
/// `Button` (trap `0xA974`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Button() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA974",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `StillDown` (trap `0xA973`), from the SDK's `ToolboxEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StillDown() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StillDown")] fn StillDown() -> u32; }
    let __r = StillDown();
    __r as Boolean
}
/// `StillDown` (trap `0xA973`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StillDown() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA973",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `WaitMouseUp` (trap `0xA977`), from the SDK's `ToolboxEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WaitMouseUp() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WaitMouseUp")] fn WaitMouseUp() -> u32; }
    let __r = WaitMouseUp();
    __r as Boolean
}
/// `WaitMouseUp` (trap `0xA977`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WaitMouseUp() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA977",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetKeys` (trap `0xA976`), from the SDK's `ToolboxEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetKeys")] pub fn GetKeys(keys: *mut u8);
}
/// `GetKeys` (trap `0xA976`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetKeys(keys: *mut u8) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA976",
        a0 = in(reg) keys as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TickCount` (trap `0xA975`), from the SDK's `ToolboxEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TickCount")] pub fn TickCount() -> ULONGINT;
}
/// `TickCount` (trap `0xA975`), from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TickCount() -> ULONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA975",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ULONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDblTime`, from the SDK's `ToolboxEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDblTime")] pub fn GetDblTime() -> LONGINT;
}
/// `GetDblTime`, from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDblTime() -> LONGINT {
    *(0x2F0 as *const LONGINT)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCaretTime`, from the SDK's `ToolboxEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCaretTime")] pub fn GetCaretTime() -> LONGINT;
}
/// `GetCaretTime`, from the SDK's `ToolboxEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCaretTime() -> LONGINT {
    *(0x2F4 as *const LONGINT)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FracSqrt` (trap `0xA849`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FracSqrt")] pub fn FracSqrt(x: Fract) -> Fract;
}
/// `FracSqrt` (trap `0xA849`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FracSqrt(x: Fract) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA849",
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
    /// `FracSin` (trap `0xA848`), from the SDK's `ToolboxUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FracSin")] pub fn FracSin(x: Fixed) -> Fract;
}
/// `FracSin` (trap `0xA848`), from the SDK's `ToolboxUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FracSin(x: Fixed) -> Fract {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA848",
        "move.l (%sp)+, %d0",
        a0 = in(reg) x as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fract
}
