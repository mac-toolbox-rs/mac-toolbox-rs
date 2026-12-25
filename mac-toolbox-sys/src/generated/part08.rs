#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMEmbedImage`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMEmbedImage")] pub fn CMEmbedImage(specFrom: *const FSSpec, specInto: *const FSSpec, repl: Boolean, embProf: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMUnembedImage`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMUnembedImage")] pub fn CMUnembedImage(specFrom: *const FSSpec, specInto: *const FSSpec, repl: Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMMatchImage`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMMatchImage")] pub fn CMMatchImage(specFrom: *const FSSpec, specInto: *const FSSpec, repl: Boolean, qual: UInt32, srcProf: CMProfileRef, srcIntent: UInt32, dstProf: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMProofImage`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMProofImage")] pub fn CMProofImage(specFrom: *const FSSpec, specInto: *const FSSpec, repl: Boolean, qual: UInt32, srcProf: CMProfileRef, srcIntent: UInt32, dstProf: CMProfileRef, prfProf: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMLinkImage`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMLinkImage")] pub fn CMLinkImage(specFrom: *const FSSpec, specInto: *const FSSpec, repl: Boolean, qual: UInt32, lnkProf: CMProfileRef, lnkIntent: UInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMCountImageProfiles`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMCountImageProfiles")] pub fn CMCountImageProfiles(spec: *const FSSpec, count: *mut UInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetIndImageProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetIndImageProfile")] pub fn CMGetIndImageProfile(spec: *const FSSpec, index: UInt32, prof: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetIndImageProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetIndImageProfile")] pub fn CMSetIndImageProfile(specFrom: *const FSSpec, specInto: *const FSSpec, repl: Boolean, index: UInt32, prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetColorSyncVersion`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetColorSyncVersion")] pub fn CMGetColorSyncVersion(version: *mut UInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCMSetSystemProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCMSetSystemProfile")] pub fn NCMSetSystemProfile(profLoc: *const CMProfileLocation) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMCreateProfileIdentifier`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMCreateProfileIdentifier")] pub fn CMCreateProfileIdentifier(prof: CMProfileRef, ident: CMProfileIdentifierPtr, size: *mut UInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetDefaultProfileByUse`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetDefaultProfileByUse")] pub fn CMGetDefaultProfileByUse(use_: OSType, prof: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetGammaByAVID`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetGammaByAVID")] pub fn CMGetGammaByAVID(theID: CMDisplayIDType, gamma: *mut CMVideoCardGamma, size: *mut UInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMLaunchControlPanel`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMLaunchControlPanel")] pub fn CMLaunchControlPanel(flags: UInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetDefaultProfileByUse`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetDefaultProfileByUse")] pub fn CMSetDefaultProfileByUse(use_: OSType, prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetGammaByAVID`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetGammaByAVID")] pub fn CMSetGammaByAVID(theID: CMDisplayIDType, gamma: *mut CMVideoCardGamma) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnableMatching`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnableMatching")] pub fn EnableMatching(enableIt: Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EndMatching`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndMatching")] pub fn EndMatching(myRef: CMMatchRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetColorSyncFolderSpec`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetColorSyncFolderSpec")] pub fn GetColorSyncFolderSpec(vRefNum: SInt16, createFolder: Boolean, foundVRefNum: *mut SInt16, foundDirID: *mut SInt32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetStdCProcs` (trap `0xAA4E`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetStdCProcs")] pub fn SetStdCProcs(cProcs: *mut CQDProcs);
}
/// `SetStdCProcs` (trap `0xAA4E`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetStdCProcs(cProcs: *mut CQDProcs) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA4E",
        a0 = in(reg) cProcs as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenCPort` (trap `0xAA00`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenCPort")] pub fn OpenCPort(arg0: CGrafPtr);
}
/// `OpenCPort` (trap `0xAA00`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenCPort(arg0: CGrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA00",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitCPort` (trap `0xAA01`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitCPort")] pub fn InitCPort(arg0: CGrafPtr);
}
/// `InitCPort` (trap `0xAA01`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitCPort(arg0: CGrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA01",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloseCPort` (trap `0xA87D`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseCPort")] pub fn CloseCPort(arg0: CGrafPtr);
}
/// `CloseCPort` (trap `0xA87D`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseCPort(arg0: CGrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA87D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RGBForeColor` (trap `0xAA14`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RGBForeColor")] pub fn RGBForeColor(arg0: *mut RGBColor);
}
/// `RGBForeColor` (trap `0xAA14`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RGBForeColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA14",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RGBBackColor` (trap `0xAA15`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RGBBackColor")] pub fn RGBBackColor(arg0: *mut RGBColor);
}
/// `RGBBackColor` (trap `0xAA15`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RGBBackColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA15",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetForeColor` (trap `0xAA19`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetForeColor")] pub fn GetForeColor(arg0: *mut RGBColor);
}
/// `GetForeColor` (trap `0xAA19`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetForeColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA19",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetBackColor` (trap `0xAA1A`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBackColor")] pub fn GetBackColor(arg0: *mut RGBColor);
}
/// `GetBackColor` (trap `0xAA1A`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetBackColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA1A",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PenPixPat` (trap `0xAA0A`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PenPixPat")] pub fn PenPixPat(arg0: PixPatHandle);
}
/// `PenPixPat` (trap `0xAA0A`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PenPixPat(arg0: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA0A",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BackPixPat` (trap `0xAA0B`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BackPixPat")] pub fn BackPixPat(arg0: PixPatHandle);
}
/// `BackPixPat` (trap `0xAA0B`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BackPixPat(arg0: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA0B",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpColor` (trap `0xAA21`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpColor")] pub fn OpColor(arg0: *mut RGBColor);
}
/// `OpColor` (trap `0xAA21`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA21",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HiliteColor` (trap `0xAA22`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HiliteColor")] pub fn HiliteColor(arg0: *mut RGBColor);
}
/// `HiliteColor` (trap `0xAA22`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiliteColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA22",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPixMap` (trap `0xAA03`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPixMap")] pub fn NewPixMap() -> PixMapHandle;
}
/// `NewPixMap` (trap `0xAA03`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPixMap() -> PixMapHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA03",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PixMapHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposePixMap` (trap `0xAA04`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposePixMap")] pub fn DisposePixMap(arg0: PixMapHandle);
}
/// `DisposePixMap` (trap `0xAA04`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposePixMap(arg0: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA04",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyPixMap` (trap `0xAA05`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyPixMap")] pub fn CopyPixMap(arg0: PixMapHandle, arg1: PixMapHandle);
}
/// `CopyPixMap` (trap `0xAA05`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyPixMap(arg0: PixMapHandle, arg1: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA05",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPixPat` (trap `0xAA07`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPixPat")] pub fn NewPixPat() -> PixPatHandle;
}
/// `NewPixPat` (trap `0xAA07`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPixPat() -> PixPatHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA07",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PixPatHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposePixPat` (trap `0xAA08`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposePixPat")] pub fn DisposePixPat(arg0: PixPatHandle);
}
/// `DisposePixPat` (trap `0xAA08`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposePixPat(arg0: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA08",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyPixPat` (trap `0xAA09`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyPixPat")] pub fn CopyPixPat(arg0: PixPatHandle, arg1: PixPatHandle);
}
/// `CopyPixPat` (trap `0xAA09`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyPixPat(arg0: PixPatHandle, arg1: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA09",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPortPix` (trap `0xAA06`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPortPix")] pub fn SetPortPix(arg0: PixMapHandle);
}
/// `SetPortPix` (trap `0xAA06`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPortPix(arg0: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA06",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewGDevice` (trap `0xAA2F`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewGDevice")] pub fn NewGDevice(arg0: INTEGER, arg1: LONGINT) -> GDHandle;
}
/// `NewGDevice` (trap `0xAA2F`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewGDevice(arg0: INTEGER, arg1: LONGINT) -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA2F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitGDevice` (trap `0xAA2E`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitGDevice")] pub fn InitGDevice(arg0: INTEGER, arg1: LONGINT, arg2: GDHandle);
}
/// `InitGDevice` (trap `0xAA2E`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitGDevice(arg0: INTEGER, arg1: LONGINT, arg2: GDHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA2E",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as u32,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDeviceAttribute` (trap `0xAA2D`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDeviceAttribute")] pub fn SetDeviceAttribute(arg0: GDHandle, arg1: INTEGER, arg2: Boolean);
}
/// `SetDeviceAttribute` (trap `0xAA2D`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDeviceAttribute(arg0: GDHandle, arg1: INTEGER, arg2: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xAA2D",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg_data) arg2 as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetGDevice` (trap `0xAA31`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetGDevice")] pub fn SetGDevice(arg0: GDHandle);
}
/// `SetGDevice` (trap `0xAA31`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetGDevice(arg0: GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA31",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeGDevice` (trap `0xAA30`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeGDevice")] pub fn DisposeGDevice(arg0: GDHandle);
}
/// `DisposeGDevice` (trap `0xAA30`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeGDevice(arg0: GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA30",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetGDevice` (trap `0xAA32`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGDevice")] pub fn GetGDevice() -> GDHandle;
}
/// `GetGDevice` (trap `0xAA32`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetGDevice() -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA32",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDeviceList` (trap `0xAA29`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDeviceList")] pub fn GetDeviceList() -> GDHandle;
}
/// `GetDeviceList` (trap `0xAA29`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDeviceList() -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA29",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMainDevice` (trap `0xAA2A`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMainDevice")] pub fn GetMainDevice() -> GDHandle;
}
/// `GetMainDevice` (trap `0xAA2A`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMainDevice() -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA2A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMaxDevice` (trap `0xAA27`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMaxDevice")] pub fn GetMaxDevice(arg0: *const Rect) -> GDHandle;
}
/// `GetMaxDevice` (trap `0xAA27`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMaxDevice(arg0: *const Rect) -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xAA27",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNextDevice` (trap `0xAA2B`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextDevice")] pub fn GetNextDevice(arg0: GDHandle) -> GDHandle;
}
/// `GetNextDevice` (trap `0xAA2B`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextDevice(arg0: GDHandle) -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xAA2B",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeviceLoop` (trap `0xABCA`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeviceLoop")] pub fn DeviceLoop(arg0: RgnHandle, arg1: DeviceLoopDrawingUPP, arg2: LONGINT, arg3: DeviceLoopFlags);
}
/// `DeviceLoop` (trap `0xABCA`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeviceLoop(arg0: RgnHandle, arg1: DeviceLoopDrawingUPP, arg2: LONGINT, arg3: DeviceLoopFlags) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xABCA",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u32,
        a3 = in(reg) arg3 as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TestDeviceAttribute` (trap `0xAA2C`), from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TestDeviceAttribute(arg0: GDHandle, arg1: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TestDeviceAttribute")] fn TestDeviceAttribute(arg0: GDHandle, arg1: INTEGER) -> u32; }
    let __r = TestDeviceAttribute(arg0, arg1);
    __r as Boolean
}
/// `TestDeviceAttribute` (trap `0xAA2C`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TestDeviceAttribute(arg0: GDHandle, arg1: INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xAA2C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ScreenRes`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScreenRes")] pub fn ScreenRes(arg0: *mut INTEGER, arg1: *mut INTEGER);
}
/// `ScreenRes`, from the SDK's `CQuickDraw`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ScreenRes(arg0: *mut INTEGER, arg1: *mut INTEGER) {
    extern "C" { fn __mtb_ScreenRes(_a0: u32, _a1: u32); }
    __mtb_ScreenRes(arg0 as usize as u32, arg1 as usize as u32);
}

/// `HasDepth`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HasDepth(arg0: GDHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HasDepth")] fn HasDepth(arg0: GDHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) -> u32; }
    let __r = HasDepth(arg0, arg1, arg2, arg3);
    __r as INTEGER
}
/// `HasDepth`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HasDepth(arg0: GDHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0A14, 0xAAA2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `SetDepth`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDepth(arg0: GDHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDepth")] fn SetDepth(arg0: GDHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) -> u32; }
    let __r = SetDepth(arg0, arg1, arg2, arg3);
    __r as OSErr
}
/// `SetDepth`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDepth(arg0: GDHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0A13, 0xAAA2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MakeITable` (trap `0xAA39`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeITable")] pub fn MakeITable(arg0: CTabHandle, arg1: ITabHandle, arg2: INTEGER);
}
/// `MakeITable` (trap `0xAA39`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeITable(arg0: CTabHandle, arg1: ITabHandle, arg2: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xAA39",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Color2Index` (trap `0xAA33`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Color2Index")] pub fn Color2Index(arg0: *mut RGBColor) -> LONGINT;
}
/// `Color2Index` (trap `0xAA33`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Color2Index(arg0: *mut RGBColor) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xAA33",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Index2Color` (trap `0xAA34`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Index2Color")] pub fn Index2Color(arg0: LONGINT, arg1: *mut RGBColor);
}
/// `Index2Color` (trap `0xAA34`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Index2Color(arg0: LONGINT, arg1: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA34",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCTSeed` (trap `0xAA28`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCTSeed")] pub fn GetCTSeed() -> LONGINT;
}
/// `GetCTSeed` (trap `0xAA28`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCTSeed() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA28",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetSubTable` (trap `0xAA37`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSubTable")] pub fn GetSubTable(arg0: CTabHandle, arg1: INTEGER, arg2: CTabHandle);
}
/// `GetSubTable` (trap `0xAA37`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSubTable(arg0: CTabHandle, arg1: INTEGER, arg2: CTabHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA37",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillCRoundRect` (trap `0xAA10`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillCRoundRect")] pub fn FillCRoundRect(arg0: *const Rect, arg1: i16, arg2: i16, arg3: PixPatHandle);
}
/// `FillCRoundRect` (trap `0xAA10`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillCRoundRect(arg0: *const Rect, arg1: i16, arg2: i16, arg3: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xAA10",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillCRect` (trap `0xAA0E`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillCRect")] pub fn FillCRect(arg0: *const Rect, arg1: PixPatHandle);
}
/// `FillCRect` (trap `0xAA0E`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillCRect(arg0: *const Rect, arg1: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA0E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillCOval` (trap `0xAA0F`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillCOval")] pub fn FillCOval(arg0: *const Rect, arg1: PixPatHandle);
}
/// `FillCOval` (trap `0xAA0F`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillCOval(arg0: *const Rect, arg1: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA0F",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillCArc` (trap `0xAA11`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillCArc")] pub fn FillCArc(arg0: *const Rect, arg1: i16, arg2: i16, arg3: PixPatHandle);
}
/// `FillCArc` (trap `0xAA11`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillCArc(arg0: *const Rect, arg1: i16, arg2: i16, arg3: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xAA11",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillCPoly` (trap `0xAA13`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillCPoly")] pub fn FillCPoly(arg0: PolyHandle, arg1: PixPatHandle);
}
/// `FillCPoly` (trap `0xAA13`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillCPoly(arg0: PolyHandle, arg1: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA13",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FillCRgn` (trap `0xAA12`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FillCRgn")] pub fn FillCRgn(arg0: RgnHandle, arg1: PixPatHandle);
}
/// `FillCRgn` (trap `0xAA12`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FillCRgn(arg0: RgnHandle, arg1: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA12",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertColor` (trap `0xAA35`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertColor")] pub fn InvertColor(arg0: *mut RGBColor);
}
/// `InvertColor` (trap `0xAA35`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvertColor(arg0: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA35",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `RealColor` (trap `0xAA36`), from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RealColor(arg0: *mut RGBColor) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RealColor")] fn RealColor(arg0: *mut RGBColor) -> u32; }
    let __r = RealColor(arg0);
    __r as Boolean
}
/// `RealColor` (trap `0xAA36`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RealColor(arg0: *mut RGBColor) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xAA36",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ProtectEntry` (trap `0xAA3D`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ProtectEntry")] pub fn ProtectEntry(arg0: INTEGER, arg1: Boolean);
}
/// `ProtectEntry` (trap `0xAA3D`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ProtectEntry(arg0: INTEGER, arg1: Boolean) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0xAA3D",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg_data) arg1 as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReserveEntry` (trap `0xAA3E`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReserveEntry")] pub fn ReserveEntry(arg0: INTEGER, arg1: Boolean);
}
/// `ReserveEntry` (trap `0xAA3E`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReserveEntry(arg0: INTEGER, arg1: Boolean) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0xAA3E",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg_data) arg1 as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetEntries` (trap `0xAA3F`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEntries")] pub fn SetEntries(arg0: INTEGER, arg1: INTEGER, cSpecArray: *mut ColorSpec);
}
/// `SetEntries` (trap `0xAA3F`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetEntries(arg0: INTEGER, arg1: INTEGER, cSpecArray: *mut ColorSpec) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA3F",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) cSpecArray as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddSearch` (trap `0xAA3A`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddSearch")] pub fn AddSearch(arg0: ProcPtr);
}
/// `AddSearch` (trap `0xAA3A`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddSearch(arg0: ProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA3A",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(arg0),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddComp` (trap `0xAA3B`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddComp")] pub fn AddComp(arg0: ProcPtr);
}
/// `AddComp` (trap `0xAA3B`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddComp(arg0: ProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA3B",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(arg0),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DelSearch` (trap `0xAA4C`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DelSearch")] pub fn DelSearch(arg0: ProcPtr);
}
/// `DelSearch` (trap `0xAA4C`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DelSearch(arg0: ProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA4C",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(arg0),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DelComp` (trap `0xAA4D`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DelComp")] pub fn DelComp(arg0: ProcPtr);
}
/// `DelComp` (trap `0xAA4D`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DelComp(arg0: ProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA4D",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(arg0),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetClientID` (trap `0xAA3C`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetClientID")] pub fn SetClientID(arg0: INTEGER);
}
/// `SetClientID` (trap `0xAA3C`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetClientID(arg0: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xAA3C",
        a0 = in(reg) arg0 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetGray`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetGray(arg0: GDHandle, arg1: *mut RGBColor, arg2: *mut RGBColor) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGray")] fn GetGray(arg0: GDHandle, arg1: *mut RGBColor, arg2: *mut RGBColor) -> u32; }
    let __r = GetGray(arg0, arg1, arg2);
    __r as Boolean
}
/// `GetGray`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetGray(arg0: GDHandle, arg1: *mut RGBColor, arg2: *mut RGBColor) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0C19, 0xAAA2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPixPat` (trap `0xAA0C`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPixPat")] pub fn GetPixPat(arg0: INTEGER) -> PixPatHandle;
}
/// `GetPixPat` (trap `0xAA0C`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPixPat(arg0: INTEGER) -> PixPatHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xAA0C",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PixPatHandle
}

/// `QDError` (trap `0xAA40`), from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QDError() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QDError")] fn QDError() -> u32; }
    let __r = QDError();
    __r as INTEGER
}
/// `QDError` (trap `0xAA40`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn QDError() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xAA40",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMY2RGB`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMY2RGB")] pub fn CMY2RGB(arg0: *mut CMYColor, arg1: *mut RGBColor);
}
/// `CMY2RGB`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMY2RGB(arg0: *mut CMYColor, arg1: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0003, 0xA82E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RGB2CMY`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RGB2CMY")] pub fn RGB2CMY(arg0: *mut RGBColor, arg1: *mut CMYColor);
}
/// `RGB2CMY`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RGB2CMY(arg0: *mut RGBColor, arg1: *mut CMYColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0004, 0xA82E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HSL2RGB`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSL2RGB")] pub fn HSL2RGB(arg0: *mut HSLColor, arg1: *mut RGBColor);
}
/// `HSL2RGB`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HSL2RGB(arg0: *mut HSLColor, arg1: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0005, 0xA82E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RGB2HSL`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RGB2HSL")] pub fn RGB2HSL(arg0: *mut RGBColor, arg1: *mut HSLColor);
}
/// `RGB2HSL`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RGB2HSL(arg0: *mut RGBColor, arg1: *mut HSLColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xA82E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HSV2RGB`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSV2RGB")] pub fn HSV2RGB(arg0: *mut HSVColor, arg1: *mut RGBColor);
}
/// `HSV2RGB`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HSV2RGB(arg0: *mut HSVColor, arg1: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0007, 0xA82E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RGB2HSV`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RGB2HSV")] pub fn RGB2HSV(arg0: *mut RGBColor, arg1: *mut HSVColor);
}
/// `RGB2HSV`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RGB2HSV(arg0: *mut RGBColor, arg1: *mut HSVColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0008, 0xA82E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `Fix2SmallFract`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Fix2SmallFract(arg0: Fixed) -> SmallFract {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Fix2SmallFract")] fn Fix2SmallFract(arg0: Fixed) -> u32; }
    let __r = Fix2SmallFract(arg0);
    __r as SmallFract
}
/// `Fix2SmallFract`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Fix2SmallFract(arg0: Fixed) -> SmallFract {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0001, 0xA82E",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SmallFract
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SmallFract2Fix`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SmallFract2Fix")] pub fn SmallFract2Fix(arg0: SmallFract) -> Fixed;
}
/// `SmallFract2Fix`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SmallFract2Fix(arg0: SmallFract) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x0002, 0xA82E",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

/// `GetColor`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetColor(arg0: Point, arg1: ConstStr255Param, arg2: *mut RGBColor, arg3: *mut RGBColor) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetColor")] fn GetColor(arg0: Point, arg1: ConstStr255Param, arg2: *mut RGBColor, arg3: *mut RGBColor) -> u32; }
    let __r = GetColor(arg0, arg1, arg2, arg3);
    __r as Boolean
}
/// `GetColor`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetColor(arg0: Point, arg1: ConstStr255Param, arg2: *mut RGBColor, arg3: *mut RGBColor) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0009, 0xA82E",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCTable` (trap `0xAA18`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCTable")] pub fn GetCTable(arg0: INTEGER) -> CTabHandle;
}
/// `GetCTable` (trap `0xAA18`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCTable(arg0: INTEGER) -> CTabHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xAA18",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CTabHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeCTable` (trap `0xAA24`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeCTable")] pub fn DisposeCTable(arg0: CTabHandle);
}
/// `DisposeCTable` (trap `0xAA24`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeCTable(arg0: CTabHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA24",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitPalettes` (trap `0xAA90`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitPalettes")] pub fn InitPalettes();
}
/// `InitPalettes` (trap `0xAA90`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitPalettes() {
    ::core::arch::asm!(
        ".short 0xAA90",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPalette` (trap `0xAA91`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPalette")] pub fn NewPalette(arg0: INTEGER, arg1: CTabHandle, arg2: INTEGER, arg3: INTEGER) -> PaletteHandle;
}
/// `NewPalette` (trap `0xAA91`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPalette(arg0: INTEGER, arg1: CTabHandle, arg2: INTEGER, arg3: INTEGER) -> PaletteHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xAA91",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PaletteHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewPalette` (trap `0xAA92`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewPalette")] pub fn GetNewPalette(arg0: INTEGER) -> PaletteHandle;
}
/// `GetNewPalette` (trap `0xAA92`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewPalette(arg0: INTEGER) -> PaletteHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xAA92",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PaletteHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposePalette` (trap `0xAA93`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposePalette")] pub fn DisposePalette(arg0: PaletteHandle);
}
/// `DisposePalette` (trap `0xAA93`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposePalette(arg0: PaletteHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA93",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ActivatePalette` (trap `0xAA94`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ActivatePalette")] pub fn ActivatePalette(arg0: WindowPtr);
}
/// `ActivatePalette` (trap `0xAA94`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ActivatePalette(arg0: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA94",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSetPalette` (trap `0xAA95`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSetPalette")] pub fn NSetPalette(arg0: WindowPtr, arg1: PaletteHandle, updates: INTEGER);
}
/// `NSetPalette` (trap `0xAA95`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NSetPalette(arg0: WindowPtr, arg1: PaletteHandle, updates: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xAA95",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) updates as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPalette` (trap `0xAA96`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPalette")] pub fn GetPalette(arg0: WindowPtr) -> PaletteHandle;
}
/// `GetPalette` (trap `0xAA96`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPalette(arg0: WindowPtr) -> PaletteHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xAA96",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PaletteHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PmForeColor` (trap `0xAA97`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PmForeColor")] pub fn PmForeColor(arg0: INTEGER);
}
/// `PmForeColor` (trap `0xAA97`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PmForeColor(arg0: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xAA97",
        a0 = in(reg) arg0 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PmBackColor` (trap `0xAA98`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PmBackColor")] pub fn PmBackColor(arg0: INTEGER);
}
/// `PmBackColor` (trap `0xAA98`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PmBackColor(arg0: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xAA98",
        a0 = in(reg) arg0 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AnimateEntry` (trap `0xAA99`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AnimateEntry")] pub fn AnimateEntry(arg0: WindowPtr, arg1: INTEGER, arg2: *mut RGBColor);
}
/// `AnimateEntry` (trap `0xAA99`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AnimateEntry(arg0: WindowPtr, arg1: INTEGER, arg2: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA99",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AnimatePalette` (trap `0xAA9A`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AnimatePalette")] pub fn AnimatePalette(arg0: WindowPtr, arg1: CTabHandle, arg2: INTEGER, arg3: INTEGER, arg4: INTEGER);
}
/// `AnimatePalette` (trap `0xAA9A`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AnimatePalette(arg0: WindowPtr, arg1: CTabHandle, arg2: INTEGER, arg3: INTEGER, arg4: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0xAA9A",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        a4 = in(reg) arg4 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetEntryColor` (trap `0xAA9B`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEntryColor")] pub fn GetEntryColor(arg0: PaletteHandle, arg1: INTEGER, arg2: *mut RGBColor);
}
/// `GetEntryColor` (trap `0xAA9B`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetEntryColor(arg0: PaletteHandle, arg1: INTEGER, arg2: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA9B",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetEntryColor` (trap `0xAA9C`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEntryColor")] pub fn SetEntryColor(arg0: PaletteHandle, arg1: INTEGER, arg2: *mut RGBColor);
}
/// `SetEntryColor` (trap `0xAA9C`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetEntryColor(arg0: PaletteHandle, arg1: INTEGER, arg2: *mut RGBColor) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA9C",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetEntryUsage` (trap `0xAA9D`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEntryUsage")] pub fn GetEntryUsage(arg0: PaletteHandle, arg1: INTEGER, arg2: *mut INTEGER, arg3: *mut INTEGER);
}
/// `GetEntryUsage` (trap `0xAA9D`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetEntryUsage(arg0: PaletteHandle, arg1: INTEGER, arg2: *mut INTEGER, arg3: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xAA9D",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetEntryUsage` (trap `0xAA9E`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEntryUsage")] pub fn SetEntryUsage(arg0: PaletteHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER);
}
/// `SetEntryUsage` (trap `0xAA9E`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetEntryUsage(arg0: PaletteHandle, arg1: INTEGER, arg2: INTEGER, arg3: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xAA9E",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CTab2Palette` (trap `0xAA9F`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CTab2Palette")] pub fn CTab2Palette(arg0: CTabHandle, arg1: PaletteHandle, arg2: INTEGER, arg3: INTEGER);
}
/// `CTab2Palette` (trap `0xAA9F`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CTab2Palette(arg0: CTabHandle, arg1: PaletteHandle, arg2: INTEGER, arg3: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xAA9F",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Palette2CTab` (trap `0xAAA0`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Palette2CTab")] pub fn Palette2CTab(arg0: PaletteHandle, arg1: CTabHandle);
}
/// `Palette2CTab` (trap `0xAAA0`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Palette2CTab(arg0: PaletteHandle, arg1: CTabHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAAA0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCCursor` (trap `0xAA1B`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCCursor")] pub fn GetCCursor(arg0: INTEGER) -> CCrsrHandle;
}
/// `GetCCursor` (trap `0xAA1B`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCCursor(arg0: INTEGER) -> CCrsrHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xAA1B",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CCrsrHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetCCursor` (trap `0xAA1C`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCCursor")] pub fn SetCCursor(arg0: CCrsrHandle);
}
/// `SetCCursor` (trap `0xAA1C`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCCursor(arg0: CCrsrHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA1C",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeCCursor` (trap `0xAA26`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeCCursor")] pub fn DisposeCCursor(arg0: CCrsrHandle);
}
/// `DisposeCCursor` (trap `0xAA26`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeCCursor(arg0: CCrsrHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA26",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AllocCursor` (trap `0xAA1D`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AllocCursor")] pub fn AllocCursor();
}
/// `AllocCursor` (trap `0xAA1D`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AllocCursor() {
    ::core::arch::asm!(
        ".short 0xAA1D",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RestoreDeviceClut`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RestoreDeviceClut")] pub fn RestoreDeviceClut(arg0: GDHandle);
}
/// `RestoreDeviceClut`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RestoreDeviceClut(arg0: GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResizePalette`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResizePalette")] pub fn ResizePalette(arg0: PaletteHandle, arg1: INTEGER);
}
/// `ResizePalette`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResizePalette(arg0: PaletteHandle, arg1: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7003, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PMgrVersion`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PMgrVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PMgrVersion")] fn PMgrVersion() -> u32; }
    let __r = PMgrVersion();
    __r as INTEGER
}
/// `PMgrVersion`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PMgrVersion() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7015, 0xAAA2",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SaveFore`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SaveFore")] pub fn SaveFore(arg0: *mut ColorSpec);
}
/// `SaveFore`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SaveFore(arg0: *mut ColorSpec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x040D, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RestoreFore`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RestoreFore")] pub fn RestoreFore(arg0: *mut ColorSpec);
}
/// `RestoreFore`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RestoreFore(arg0: *mut ColorSpec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x040F, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SaveBack`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SaveBack")] pub fn SaveBack(arg0: *mut ColorSpec);
}
/// `SaveBack`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SaveBack(arg0: *mut ColorSpec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x040E, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RestoreBack`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RestoreBack")] pub fn RestoreBack(arg0: *mut ColorSpec);
}
/// `RestoreBack`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RestoreBack(arg0: *mut ColorSpec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0410, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPaletteUpdates`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPaletteUpdates")] pub fn SetPaletteUpdates(arg0: PaletteHandle, arg1: INTEGER);
}
/// `SetPaletteUpdates`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPaletteUpdates(arg0: PaletteHandle, arg1: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0616, 0xAAA2",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetPaletteUpdates`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPaletteUpdates(arg0: PaletteHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPaletteUpdates")] fn GetPaletteUpdates(arg0: PaletteHandle) -> u32; }
    let __r = GetPaletteUpdates(arg0);
    __r as INTEGER
}
/// `GetPaletteUpdates`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPaletteUpdates(arg0: PaletteHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0417, 0xAAA2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyPalette` (trap `0xAAA1`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyPalette")] pub fn CopyPalette(src_palette: PaletteHandle, dst_palette: PaletteHandle, src_start: i16, dst_start: i16, n_entries: i16);
}
/// `CopyPalette` (trap `0xAAA1`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyPalette(src_palette: PaletteHandle, dst_palette: PaletteHandle, src_start: i16, dst_start: i16, n_entries: i16) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0xAAA1",
        a0 = in(reg) src_palette as usize as u32,
        a1 = in(reg) dst_palette as usize as u32,
        a2 = in(reg) src_start as u16,
        a3 = in(reg) dst_start as u16,
        a4 = in(reg) n_entries as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCWMgrPort` (trap `0xAA48`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCWMgrPort")] pub fn GetCWMgrPort(arg0: *mut CGrafPtr);
}
/// `GetCWMgrPort` (trap `0xAA48`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCWMgrPort(arg0: *mut CGrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA48",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `NewGWorld`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewGWorld(arg0: *mut GWorldPtr, arg1: INTEGER, arg2: *const Rect, arg3: CTabHandle, arg4: GDHandle, arg5: GWorldFlags) -> QDErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewGWorld")] fn NewGWorld(arg0: *mut GWorldPtr, arg1: INTEGER, arg2: *const Rect, arg3: CTabHandle, arg4: GDHandle, arg5: GWorldFlags) -> u32; }
    let __r = NewGWorld(arg0, arg1, arg2, arg3, arg4, arg5);
    __r as QDErr
}
/// `NewGWorld`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewGWorld(arg0: *mut GWorldPtr, arg1: INTEGER, arg2: *const Rect, arg3: CTabHandle, arg4: GDHandle, arg5: GWorldFlags) -> QDErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x203C, 0x0016, 0x0000, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        a4 = in(reg) arg4 as usize as u32,
        a5 = in(reg) arg5 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as QDErr
}

/// `LockPixels`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LockPixels(arg0: PixMapHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LockPixels")] fn LockPixels(arg0: PixMapHandle) -> u32; }
    let __r = LockPixels(arg0);
    __r as Boolean
}
/// `LockPixels`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LockPixels(arg0: PixMapHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0001, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnlockPixels`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnlockPixels")] pub fn UnlockPixels(arg0: PixMapHandle);
}
/// `UnlockPixels`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnlockPixels(arg0: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0002, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpdateGWorld`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateGWorld")] pub fn UpdateGWorld(arg0: *mut GWorldPtr, arg1: INTEGER, arg2: *const Rect, arg3: CTabHandle, arg4: GDHandle, arg5: GWorldFlags) -> GWorldFlags;
}
/// `UpdateGWorld`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateGWorld(arg0: *mut GWorldPtr, arg1: INTEGER, arg2: *const Rect, arg3: CTabHandle, arg4: GDHandle, arg5: GWorldFlags) -> GWorldFlags {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x203C, 0x0016, 0x0003, 0xAB1D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        a4 = in(reg) arg4 as usize as u32,
        a5 = in(reg) arg5 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as GWorldFlags
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeGWorld`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeGWorld")] pub fn DisposeGWorld(arg0: GWorldPtr);
}
/// `DisposeGWorld`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeGWorld(arg0: GWorldPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0004, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetGWorld`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGWorld")] pub fn GetGWorld(arg0: *mut CGrafPtr, arg1: *mut GDHandle);
}
/// `GetGWorld`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetGWorld(arg0: *mut CGrafPtr, arg1: *mut GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0005, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetGWorld`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetGWorld")] pub fn SetGWorld(arg0: CGrafPtr, arg1: GDHandle);
}
/// `SetGWorld`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetGWorld(arg0: CGrafPtr, arg1: GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0006, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AllowPurgePixels`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AllowPurgePixels")] pub fn AllowPurgePixels(arg0: PixMapHandle);
}
/// `AllowPurgePixels`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AllowPurgePixels(arg0: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000B, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NoPurgePixels`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NoPurgePixels")] pub fn NoPurgePixels(arg0: PixMapHandle);
}
/// `NoPurgePixels`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NoPurgePixels(arg0: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000C, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPixelsState`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPixelsState")] pub fn GetPixelsState(arg0: PixMapHandle) -> GWorldFlags;
}
/// `GetPixelsState`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPixelsState(arg0: PixMapHandle) -> GWorldFlags {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000D, 0xAB1D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as GWorldFlags
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPixelsState`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPixelsState")] pub fn SetPixelsState(arg0: PixMapHandle, arg1: GWorldFlags);
}
/// `SetPixelsState`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPixelsState(arg0: PixMapHandle, arg1: GWorldFlags) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x000E, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPixBaseAddr`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPixBaseAddr")] pub fn GetPixBaseAddr(arg0: PixMapHandle) -> Ptr;
}
/// `GetPixBaseAddr`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPixBaseAddr(arg0: PixMapHandle) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000F, 0xAB1D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

/// `NewScreenBuffer`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewScreenBuffer(arg0: *const Rect, arg1: Boolean, arg2: *mut GDHandle, arg3: *mut PixMapHandle) -> QDErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewScreenBuffer")] fn NewScreenBuffer(arg0: *const Rect, arg1: Boolean, arg2: *mut GDHandle, arg3: *mut PixMapHandle) -> u32; }
    let __r = NewScreenBuffer(arg0, arg1, arg2, arg3);
    __r as QDErr
}
/// `NewScreenBuffer`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewScreenBuffer(arg0: *const Rect, arg1: Boolean, arg2: *mut GDHandle, arg3: *mut PixMapHandle) -> QDErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x000E, 0x0010, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg_data) arg1 as u8,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as QDErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeScreenBuffer`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeScreenBuffer")] pub fn DisposeScreenBuffer(arg0: PixMapHandle);
}
/// `DisposeScreenBuffer`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeScreenBuffer(arg0: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0011, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetGWorldDevice`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGWorldDevice")] pub fn GetGWorldDevice(arg0: GWorldPtr) -> GDHandle;
}
/// `GetGWorldDevice`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetGWorldDevice(arg0: GWorldPtr) -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0012, 0xAB1D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

/// `PixMap32Bit`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PixMap32Bit(arg0: PixMapHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PixMap32Bit")] fn PixMap32Bit(arg0: PixMapHandle) -> u32; }
    let __r = PixMap32Bit(arg0);
    __r as Boolean
}
/// `PixMap32Bit`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PixMap32Bit(arg0: PixMapHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0016, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetGWorldPixMap`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGWorldPixMap")] pub fn GetGWorldPixMap(arg0: GWorldPtr) -> PixMapHandle;
}
/// `GetGWorldPixMap`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetGWorldPixMap(arg0: GWorldPtr) -> PixMapHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0017, 0xAB1D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PixMapHandle
}

/// `NewTempScreenBuffer`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewTempScreenBuffer(arg0: *const Rect, arg1: Boolean, arg2: *mut GDHandle, arg3: *mut PixMapHandle) -> QDErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewTempScreenBuffer")] fn NewTempScreenBuffer(arg0: *const Rect, arg1: Boolean, arg2: *mut GDHandle, arg3: *mut PixMapHandle) -> u32; }
    let __r = NewTempScreenBuffer(arg0, arg1, arg2, arg3);
    __r as QDErr
}
/// `NewTempScreenBuffer`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewTempScreenBuffer(arg0: *const Rect, arg1: Boolean, arg2: *mut GDHandle, arg3: *mut PixMapHandle) -> QDErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x000E, 0x0015, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg_data) arg1 as u8,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as QDErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GDeviceChanged`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GDeviceChanged")] pub fn GDeviceChanged(arg0: GDHandle);
}
/// `GDeviceChanged`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GDeviceChanged(arg0: GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000A, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PortChanged`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PortChanged")] pub fn PortChanged(arg0: GrafPtr);
}
/// `PortChanged`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PortChanged(arg0: GrafPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0009, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PixPatChanged`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PixPatChanged")] pub fn PixPatChanged(arg0: PixPatHandle);
}
/// `PixPatChanged`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PixPatChanged(arg0: PixPatHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0008, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CTabChanged`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CTabChanged")] pub fn CTabChanged(arg0: CTabHandle);
}
/// `CTabChanged`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CTabChanged(arg0: CTabHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0007, 0xAB1D",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `QDDone`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QDDone(arg0: GrafPtr) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QDDone")] fn QDDone(arg0: GrafPtr) -> u32; }
    let __r = QDDone(arg0);
    __r as Boolean
}
/// `QDDone`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn QDDone(arg0: GrafPtr) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0013, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OffscreenVersion`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OffscreenVersion")] pub fn OffscreenVersion() -> LONGINT;
}
/// `OffscreenVersion`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OffscreenVersion() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7014, 0xAB1D",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

/// `BitMapToRegion` (trap `0xA8D7`), from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitMapToRegion(arg0: RgnHandle, arg1: *const BitMap) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitMapToRegion")] fn BitMapToRegion(arg0: RgnHandle, arg1: *const BitMap) -> u32; }
    let __r = BitMapToRegion(arg0, arg1);
    __r as OSErr
}
/// `BitMapToRegion` (trap `0xA8D7`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BitMapToRegion(arg0: RgnHandle, arg1: *const BitMap) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8D7",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Entry2Index`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Entry2Index")] pub fn Entry2Index(arg0: INTEGER) -> LONGINT;
}
/// `Entry2Index`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Entry2Index(arg0: INTEGER) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7000, 0xAAA2",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SaveEntries` (trap `0xAA49`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SaveEntries")] pub fn SaveEntries(arg0: CTabHandle, arg1: CTabHandle, arg2: *mut ReqListRec);
}
/// `SaveEntries` (trap `0xAA49`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SaveEntries(arg0: CTabHandle, arg1: CTabHandle, arg2: *mut ReqListRec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA49",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RestoreEntries` (trap `0xAA4A`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RestoreEntries")] pub fn RestoreEntries(arg0: CTabHandle, arg1: CTabHandle, arg2: *mut ReqListRec);
}
/// `RestoreEntries` (trap `0xAA4A`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RestoreEntries(arg0: CTabHandle, arg1: CTabHandle, arg2: *mut ReqListRec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xAA4A",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `DisposePictInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposePictInfo(arg0: PictInfoID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposePictInfo")] fn DisposePictInfo(arg0: PictInfoID) -> u32; }
    let __r = DisposePictInfo(arg0);
    __r as OSErr
}
/// `DisposePictInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposePictInfo(arg0: PictInfoID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0206, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RecordPictInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RecordPictInfo(arg0: PictInfoID, arg1: PicHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RecordPictInfo")] fn RecordPictInfo(arg0: PictInfoID, arg1: PicHandle) -> u32; }
    let __r = RecordPictInfo(arg0, arg1);
    __r as OSErr
}
/// `RecordPictInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RecordPictInfo(arg0: PictInfoID, arg1: PicHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0403, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RecordPixMapInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RecordPixMapInfo(arg0: PictInfoID, arg1: PixMapHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RecordPixMapInfo")] fn RecordPixMapInfo(arg0: PictInfoID, arg1: PixMapHandle) -> u32; }
    let __r = RecordPixMapInfo(arg0, arg1);
    __r as OSErr
}
/// `RecordPixMapInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RecordPixMapInfo(arg0: PictInfoID, arg1: PixMapHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0404, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RetrievePictInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RetrievePictInfo(arg0: PictInfoID, arg1: *mut PictInfo, arg2: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RetrievePictInfo")] fn RetrievePictInfo(arg0: PictInfoID, arg1: *mut PictInfo, arg2: i16) -> u32; }
    let __r = RetrievePictInfo(arg0, arg1, arg2);
    __r as OSErr
}
/// `RetrievePictInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RetrievePictInfo(arg0: PictInfoID, arg1: *mut PictInfo, arg2: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x303C, 0x0505, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewPictInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewPictInfo(arg0: *mut PictInfoID, arg1: i16, arg2: i16, arg3: i16, arg4: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPictInfo")] fn NewPictInfo(arg0: *mut PictInfoID, arg1: i16, arg2: i16, arg3: i16, arg4: i16) -> u32; }
    let __r = NewPictInfo(arg0, arg1, arg2, arg3, arg4);
    __r as OSErr
}
/// `NewPictInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPictInfo(arg0: *mut PictInfoID, arg1: i16, arg2: i16, arg3: i16, arg4: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x303C, 0x0602, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        a4 = in(reg) arg4 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetPictInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPictInfo(arg0: PicHandle, arg1: *mut PictInfo, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPictInfo")] fn GetPictInfo(arg0: PicHandle, arg1: *mut PictInfo, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> u32; }
    let __r = GetPictInfo(arg0, arg1, arg2, arg3, arg4, arg5);
    __r as OSErr
}
/// `GetPictInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPictInfo(arg0: PicHandle, arg1: *mut PictInfo, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.w {a5}, -(%sp)",
        ".short 0x303C, 0x0800, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        a4 = in(reg) arg4 as u16,
        a5 = in(reg) arg5 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetPixMapInfo`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPixMapInfo(arg0: PixMapHandle, arg1: *mut PictInfo, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPixMapInfo")] fn GetPixMapInfo(arg0: PixMapHandle, arg1: *mut PictInfo, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> u32; }
    let __r = GetPixMapInfo(arg0, arg1, arg2, arg3, arg4, arg5);
    __r as OSErr
}
/// `GetPixMapInfo`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPixMapInfo(arg0: PixMapHandle, arg1: *mut PictInfo, arg2: i16, arg3: i16, arg4: i16, arg5: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.w {a5}, -(%sp)",
        ".short 0x303C, 0x0801, 0xA831",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as usize as u32,
        a1 = in(reg) arg1 as usize as u32,
        a2 = in(reg) arg2 as u16,
        a3 = in(reg) arg3 as u16,
        a4 = in(reg) arg4 as u16,
        a5 = in(reg) arg5 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenCPicture` (trap `0xAA20`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenCPicture")] pub fn OpenCPicture(newheaderp: *mut OpenCPicParams) -> PicHandle;
}
/// `OpenCPicture` (trap `0xAA20`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenCPicture(newheaderp: *mut OpenCPicParams) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xAA20",
        "move.l (%sp)+, %d0",
        a0 = in(reg) newheaderp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPalette` (trap `0xAA95`), from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPalette")] pub fn SetPalette(dstWindow: WindowPtr, srcPalette: PaletteHandle, cUpdates: Boolean);
}
/// `SetPalette` (trap `0xAA95`), from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPalette(dstWindow: WindowPtr, srcPalette: PaletteHandle, cUpdates: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xAA95",
        a0 = in(reg) dstWindow as usize as u32,
        a1 = in(reg) srcPalette as usize as u32,
        a2 = in(reg_data) cUpdates as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CloseCursorComponent`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseCursorComponent(ci: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseCursorComponent")] fn CloseCursorComponent(ci: ComponentInstance) -> u32; }
    let __r = CloseCursorComponent(ci);
    __r as OSErr
}
/// `CloseCursorComponent`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseCursorComponent(ci: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000C, 0xABE0",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorComponentChanged`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CursorComponentChanged(ci: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CursorComponentChanged")] fn CursorComponentChanged(ci: ComponentInstance) -> u32; }
    let __r = CursorComponentChanged(ci);
    __r as OSErr
}
/// `CursorComponentChanged`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorComponentChanged(ci: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000E, 0xABE0",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CursorComponentSetData`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CursorComponentSetData(ci: ComponentInstance, data: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CursorComponentSetData")] fn CursorComponentSetData(ci: ComponentInstance, data: SInt32) -> u32; }
    let __r = CursorComponentSetData(ci, data);
    __r as OSErr
}
/// `CursorComponentSetData`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CursorComponentSetData(ci: ComponentInstance, data: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x000F, 0xABE0",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) data as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetPortCustomXFerProc`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPortCustomXFerProc(port: CGrafPtr, proc: *mut CustomXFerProcPtr, flags: *mut UInt32, refCon: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPortCustomXFerProc")] fn GetPortCustomXFerProc(port: CGrafPtr, proc: *mut CustomXFerProcPtr, flags: *mut UInt32, refCon: *mut UInt32) -> u32; }
    let __r = GetPortCustomXFerProc(port, proc, flags, refCon);
    __r as OSErr
}
/// `GetPortCustomXFerProc`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPortCustomXFerProc(port: CGrafPtr, proc: *mut CustomXFerProcPtr, flags: *mut UInt32, refCon: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0010, 0x0019, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) port as usize as u32,
        a1 = in(reg) proc as usize as u32,
        a2 = in(reg) flags as usize as u32,
        a3 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OpenCursorComponent`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenCursorComponent(c: Component, ci: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenCursorComponent")] fn OpenCursorComponent(c: Component, ci: *mut ComponentInstance) -> u32; }
    let __r = OpenCursorComponent(c, ci);
    __r as OSErr
}
/// `OpenCursorComponent`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenCursorComponent(c: Component, ci: *mut ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x000B, 0xABE0",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCursorComponent`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCursorComponent(ci: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCursorComponent")] fn SetCursorComponent(ci: ComponentInstance) -> u32; }
    let __r = SetCursorComponent(ci);
    __r as OSErr
}
/// `SetCursorComponent`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCursorComponent(ci: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x000D, 0xABE0",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetPortCustomXFerProc`, from the SDK's `CQuickDraw`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetPortCustomXFerProc(port: CGrafPtr, proc: CustomXFerProcPtr, flags: UInt32, refCon: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPortCustomXFerProc")] fn SetPortCustomXFerProc(port: CGrafPtr, proc: CustomXFerProcPtr, flags: UInt32, refCon: UInt32) -> u32; }
    let __r = SetPortCustomXFerProc(port, proc, flags, refCon);
    __r as OSErr
}
/// `SetPortCustomXFerProc`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPortCustomXFerProc(port: CGrafPtr, proc: CustomXFerProcPtr, flags: UInt32, refCon: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0010, 0x001A, 0xAB1D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) port as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<CustomXFerProcPtr, u32>(proc),
        a2 = in(reg) flags as u32,
        a3 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPixRowBytes`, from the SDK's `CQuickDraw`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPixRowBytes")] pub fn GetPixRowBytes(pm: PixMapHandle) -> SInt32;
}
/// `GetPixRowBytes`, from the SDK's `CQuickDraw`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPixRowBytes(pm: PixMapHandle) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0018, 0xAB1D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) pm as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `addpt`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_addpt")] pub fn addpt(src: *mut Point, dst: *mut Point);
}
/// `addpt`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn addpt(src: *mut Point, dst: *mut Point) {
    extern "C" { fn __mtb_addpt(_a0: u32, _a1: u32); }
    __mtb_addpt(src as usize as u32, dst as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `addresource`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_addresource")] pub fn addresource(data: Handle, typ: ResType, id: INTEGER, name: *const c_char);
}
/// `addresource`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn addresource(data: Handle, typ: ResType, id: INTEGER, name: *const c_char) {
    extern "C" { fn __mtb_addresource(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_addresource(data as usize as u32, typ as u32, id as i32 as u32, name as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `appendmenu`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_appendmenu")] pub fn appendmenu(mh: MenuHandle, str: *const c_char);
}
/// `appendmenu`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn appendmenu(mh: MenuHandle, str: *const c_char) {
    extern "C" { fn __mtb_appendmenu(_a0: u32, _a1: u32); }
    __mtb_appendmenu(mh as usize as u32, str as usize as u32);
}

/// `create`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn create(filen: *const c_char, vrn: INTEGER, creator: OSType, filtyp: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_create")] fn create(filen: *const c_char, vrn: INTEGER, creator: OSType, filtyp: OSType) -> u32; }
    let __r = create(filen, vrn, creator, filtyp);
    __r as OSErr
}
/// `create`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn create(filen: *const c_char, vrn: INTEGER, creator: OSType, filtyp: OSType) -> OSErr {
    extern "C" { fn __mtb_create(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_create(filen as usize as u32, vrn as i32 as u32, creator as u32, filtyp as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `createresfile`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_createresfile")] pub fn createresfile(fn_: *const c_char);
}
/// `createresfile`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn createresfile(fn_: *const c_char) {
    extern "C" { fn __mtb_createresfile(_a0: u32); }
    __mtb_createresfile(fn_ as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `debugstr`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_debugstr")] pub fn debugstr(p: *const c_char);
}
/// `debugstr`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn debugstr(p: *const c_char) {
    extern "C" { fn __mtb_debugstr(_a0: u32); }
    __mtb_debugstr(p as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `deltapoint`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_deltapoint")] pub fn deltapoint(a: *mut Point, b: *mut Point) -> LONGINT;
}
/// `deltapoint`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn deltapoint(a: *mut Point, b: *mut Point) -> LONGINT {
    extern "C" { fn __mtb_deltapoint(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_deltapoint(a as usize as u32, b as usize as u32);
    __r as LONGINT
}

/// `dibadmount`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn dibadmount(pt: *mut Point, evtmess: LONGINT) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_dibadmount")] fn dibadmount(pt: *mut Point, evtmess: LONGINT) -> u32; }
    let __r = dibadmount(pt, evtmess);
    __r as INTEGER
}
/// `dibadmount`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn dibadmount(pt: *mut Point, evtmess: LONGINT) -> INTEGER {
    extern "C" { fn __mtb_dibadmount(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_dibadmount(pt as usize as u32, evtmess as u32);
    (__r as u16) as INTEGER
}

/// `dizero`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn dizero(dn: INTEGER, vname: *mut c_char) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_dizero")] fn dizero(dn: INTEGER, vname: *mut c_char) -> u32; }
    let __r = dizero(dn, vname);
    __r as OSErr
}
/// `dizero`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn dizero(dn: INTEGER, vname: *mut c_char) -> OSErr {
    extern "C" { fn __mtb_dizero(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_dizero(dn as i32 as u32, vname as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `dragcontrol`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_dragcontrol")] pub fn dragcontrol(c: ControlHandle, p: *mut Point, limit: *const Rect, slop: *const Rect, axis: INTEGER);
}
/// `dragcontrol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn dragcontrol(c: ControlHandle, p: *mut Point, limit: *const Rect, slop: *const Rect, axis: INTEGER) {
    extern "C" { fn __mtb_dragcontrol(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32); }
    __mtb_dragcontrol(c as usize as u32, p as usize as u32, limit as usize as u32, slop as usize as u32, axis as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `draggrayrgn`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_draggrayrgn")] pub fn draggrayrgn(rgn: RgnHandle, startp: *mut Point, limit: *const Rect, slop: *const Rect, axis: INTEGER, proc: ProcPtr) -> LONGINT;
}
/// `draggrayrgn`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn draggrayrgn(rgn: RgnHandle, startp: *mut Point, limit: *const Rect, slop: *const Rect, axis: INTEGER, proc: ProcPtr) -> LONGINT {
    extern "C" { fn __mtb_draggrayrgn(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_draggrayrgn(rgn as usize as u32, startp as usize as u32, limit as usize as u32, slop as usize as u32, axis as i32 as u32, ::core::mem::transmute::<ProcPtr, u32>(proc));
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `dragwindow`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_dragwindow")] pub fn dragwindow(wp: WindowPtr, p: *mut Point, rp: *const Rect);
}
/// `dragwindow`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn dragwindow(wp: WindowPtr, p: *mut Point, rp: *const Rect) {
    extern "C" { fn __mtb_dragwindow(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_dragwindow(wp as usize as u32, p as usize as u32, rp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `drawstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_drawstring")] pub fn drawstring(s: *const c_char);
}
/// `drawstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn drawstring(s: *const c_char) {
    extern "C" { fn __mtb_drawstring(_a0: u32); }
    __mtb_drawstring(s as usize as u32);
}

/// `eject`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn eject(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_eject")] fn eject(voln: *const c_char, vrn: INTEGER) -> u32; }
    let __r = eject(voln, vrn);
    __r as OSErr
}
/// `eject`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn eject(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_eject(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_eject(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `equalpt`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn equalpt(p1: *mut Point, p2: *mut Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_equalpt")] fn equalpt(p1: *mut Point, p2: *mut Point) -> u32; }
    let __r = equalpt(p1, p2);
    __r as Boolean
}
