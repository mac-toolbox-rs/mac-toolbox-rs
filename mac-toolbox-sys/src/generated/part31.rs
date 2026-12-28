#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetSaturation`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetSaturation")] pub fn VDSetSaturation(ci: VideoDigitizerComponent, saturation: *mut u16) -> VideoDigitizerError;
}
/// `VDSetSaturation`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetSaturation(ci: VideoDigitizerComponent, saturation: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0011, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) saturation as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetContrast`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetContrast")] pub fn VDGetContrast(ci: VideoDigitizerComponent, contrast: *mut u16) -> VideoDigitizerError;
}
/// `VDGetContrast`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetContrast(ci: VideoDigitizerComponent, contrast: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0012, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) contrast as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetHue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetHue")] pub fn VDGetHue(ci: VideoDigitizerComponent, hue: *mut u16) -> VideoDigitizerError;
}
/// `VDGetHue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetHue(ci: VideoDigitizerComponent, hue: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0013, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) hue as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetSharpness`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetSharpness")] pub fn VDGetSharpness(ci: VideoDigitizerComponent, sharpness: *mut u16) -> VideoDigitizerError;
}
/// `VDGetSharpness`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetSharpness(ci: VideoDigitizerComponent, sharpness: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0014, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) sharpness as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetSaturation`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetSaturation")] pub fn VDGetSaturation(ci: VideoDigitizerComponent, saturation: *mut u16) -> VideoDigitizerError;
}
/// `VDGetSaturation`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetSaturation(ci: VideoDigitizerComponent, saturation: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0015, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) saturation as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGrabOneFrame`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGrabOneFrame")] pub fn VDGrabOneFrame(ci: VideoDigitizerComponent) -> VideoDigitizerError;
}
/// `VDGrabOneFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGrabOneFrame(ci: VideoDigitizerComponent) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0016, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetMaxAuxBuffer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetMaxAuxBuffer")] pub fn VDGetMaxAuxBuffer(ci: VideoDigitizerComponent, pm: *mut PixMapHandle, r: *mut Rect) -> VideoDigitizerError;
}
/// `VDGetMaxAuxBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetMaxAuxBuffer(ci: VideoDigitizerComponent, pm: *mut PixMapHandle, r: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0017, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) pm as usize as u32,
        a2 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetDigitizerInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetDigitizerInfo")] pub fn VDGetDigitizerInfo(ci: VideoDigitizerComponent, info: *mut DigitizerInfo) -> VideoDigitizerError;
}
/// `VDGetDigitizerInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetDigitizerInfo(ci: VideoDigitizerComponent, info: *mut DigitizerInfo) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0019, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetCurrentFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetCurrentFlags")] pub fn VDGetCurrentFlags(ci: VideoDigitizerComponent, inputCurrentFlag: *mut i32, outputCurrentFlag: *mut i32) -> VideoDigitizerError;
}
/// `VDGetCurrentFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetCurrentFlags(ci: VideoDigitizerComponent, inputCurrentFlag: *mut i32, outputCurrentFlag: *mut i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x001A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputCurrentFlag as usize as u32,
        a2 = in(reg) outputCurrentFlag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetKeyColor`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetKeyColor")] pub fn VDSetKeyColor(ci: VideoDigitizerComponent, index: i32) -> VideoDigitizerError;
}
/// `VDSetKeyColor`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetKeyColor(ci: VideoDigitizerComponent, index: i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetKeyColor`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetKeyColor")] pub fn VDGetKeyColor(ci: VideoDigitizerComponent, index: *mut i32) -> VideoDigitizerError;
}
/// `VDGetKeyColor`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetKeyColor(ci: VideoDigitizerComponent, index: *mut i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) index as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDAddKeyColor`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDAddKeyColor")] pub fn VDAddKeyColor(ci: VideoDigitizerComponent, index: *mut i32) -> VideoDigitizerError;
}
/// `VDAddKeyColor`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDAddKeyColor(ci: VideoDigitizerComponent, index: *mut i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) index as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetNextKeyColor`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetNextKeyColor")] pub fn VDGetNextKeyColor(ci: VideoDigitizerComponent, index: i32) -> VideoDigitizerError;
}
/// `VDGetNextKeyColor`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetNextKeyColor(ci: VideoDigitizerComponent, index: i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetKeyColorRange`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetKeyColorRange")] pub fn VDSetKeyColorRange(ci: VideoDigitizerComponent, minRGB: *mut RGBColor, maxRGB: *mut RGBColor) -> VideoDigitizerError;
}
/// `VDSetKeyColorRange`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetKeyColorRange(ci: VideoDigitizerComponent, minRGB: *mut RGBColor, maxRGB: *mut RGBColor) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x001F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) minRGB as usize as u32,
        a2 = in(reg) maxRGB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetKeyColorRange`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetKeyColorRange")] pub fn VDGetKeyColorRange(ci: VideoDigitizerComponent, minRGB: *mut RGBColor, maxRGB: *mut RGBColor) -> VideoDigitizerError;
}
/// `VDGetKeyColorRange`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetKeyColorRange(ci: VideoDigitizerComponent, minRGB: *mut RGBColor, maxRGB: *mut RGBColor) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0020, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) minRGB as usize as u32,
        a2 = in(reg) maxRGB as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetDigitizerUserInterrupt`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetDigitizerUserInterrupt")] pub fn VDSetDigitizerUserInterrupt(ci: VideoDigitizerComponent, flags: i32, userInterruptProc: VdigIntProc, refcon: i32) -> VideoDigitizerError;
}
/// `VDSetDigitizerUserInterrupt`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetDigitizerUserInterrupt(ci: VideoDigitizerComponent, flags: i32, userInterruptProc: VdigIntProc, refcon: i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0021, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) flags as u32,
        a2 = in(reg) ::core::mem::transmute::<VdigIntProc, u32>(userInterruptProc),
        a3 = in(reg) refcon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetInputColorSpaceMode`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetInputColorSpaceMode")] pub fn VDSetInputColorSpaceMode(ci: VideoDigitizerComponent, colorSpaceMode: INTEGER) -> VideoDigitizerError;
}
/// `VDSetInputColorSpaceMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetInputColorSpaceMode(ci: VideoDigitizerComponent, colorSpaceMode: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0022, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) colorSpaceMode as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetInputColorSpaceMode`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetInputColorSpaceMode")] pub fn VDGetInputColorSpaceMode(ci: VideoDigitizerComponent, colorSpaceMode: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetInputColorSpaceMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetInputColorSpaceMode(ci: VideoDigitizerComponent, colorSpaceMode: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0023, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) colorSpaceMode as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetClipState`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetClipState")] pub fn VDSetClipState(ci: VideoDigitizerComponent, clipEnable: INTEGER) -> VideoDigitizerError;
}
/// `VDSetClipState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetClipState(ci: VideoDigitizerComponent, clipEnable: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0024, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) clipEnable as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetClipState`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetClipState")] pub fn VDGetClipState(ci: VideoDigitizerComponent, clipEnable: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetClipState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetClipState(ci: VideoDigitizerComponent, clipEnable: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0025, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) clipEnable as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetClipRgn")] pub fn VDSetClipRgn(ci: VideoDigitizerComponent, clipRegion: RgnHandle) -> VideoDigitizerError;
}
/// `VDSetClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetClipRgn(ci: VideoDigitizerComponent, clipRegion: RgnHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0026, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) clipRegion as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDClearClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDClearClipRgn")] pub fn VDClearClipRgn(ci: VideoDigitizerComponent, clipRegion: RgnHandle) -> VideoDigitizerError;
}
/// `VDClearClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDClearClipRgn(ci: VideoDigitizerComponent, clipRegion: RgnHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0027, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) clipRegion as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetCLUTInUse`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetCLUTInUse")] pub fn VDGetCLUTInUse(ci: VideoDigitizerComponent, colorTableHandle: *mut CTabHandle) -> VideoDigitizerError;
}
/// `VDGetCLUTInUse`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetCLUTInUse(ci: VideoDigitizerComponent, colorTableHandle: *mut CTabHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0028, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) colorTableHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetPLLFilterType`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetPLLFilterType")] pub fn VDSetPLLFilterType(ci: VideoDigitizerComponent, pllType: INTEGER) -> VideoDigitizerError;
}
/// `VDSetPLLFilterType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetPLLFilterType(ci: VideoDigitizerComponent, pllType: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0029, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) pllType as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetPLLFilterType`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetPLLFilterType")] pub fn VDGetPLLFilterType(ci: VideoDigitizerComponent, pllType: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetPLLFilterType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetPLLFilterType(ci: VideoDigitizerComponent, pllType: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x002A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) pllType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetMaskandValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetMaskandValue")] pub fn VDGetMaskandValue(ci: VideoDigitizerComponent, blendLevel: u16, mask: *mut i32, value: *mut i32) -> VideoDigitizerError;
}
/// `VDGetMaskandValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetMaskandValue(ci: VideoDigitizerComponent, blendLevel: u16, mask: *mut i32, value: *mut i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x002B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) blendLevel as u16,
        a2 = in(reg) mask as usize as u32,
        a3 = in(reg) value as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetMasterBlendLevel`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetMasterBlendLevel")] pub fn VDSetMasterBlendLevel(ci: VideoDigitizerComponent, blendLevel: *mut u16) -> VideoDigitizerError;
}
/// `VDSetMasterBlendLevel`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetMasterBlendLevel(ci: VideoDigitizerComponent, blendLevel: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x002C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) blendLevel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetPlayThruDestination`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetPlayThruDestination")] pub fn VDSetPlayThruDestination(ci: VideoDigitizerComponent, dest: PixMapHandle, destRect: *mut Rect, m: *mut MatrixRecord, mask: RgnHandle) -> VideoDigitizerError;
}
/// `VDSetPlayThruDestination`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetPlayThruDestination(ci: VideoDigitizerComponent, dest: PixMapHandle, destRect: *mut Rect, m: *mut MatrixRecord, mask: RgnHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x002D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) dest as usize as u32,
        a2 = in(reg) destRect as usize as u32,
        a3 = in(reg) m as usize as u32,
        a4 = in(reg) mask as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetPlayThruOnOff`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetPlayThruOnOff")] pub fn VDSetPlayThruOnOff(ci: VideoDigitizerComponent, state: INTEGER) -> VideoDigitizerError;
}
/// `VDSetPlayThruOnOff`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetPlayThruOnOff(ci: VideoDigitizerComponent, state: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x002E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) state as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetFieldPreference`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetFieldPreference")] pub fn VDSetFieldPreference(ci: VideoDigitizerComponent, fieldFlag: INTEGER) -> VideoDigitizerError;
}
/// `VDSetFieldPreference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetFieldPreference(ci: VideoDigitizerComponent, fieldFlag: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x002F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) fieldFlag as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetFieldPreference`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetFieldPreference")] pub fn VDGetFieldPreference(ci: VideoDigitizerComponent, fieldFlag: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetFieldPreference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetFieldPreference(ci: VideoDigitizerComponent, fieldFlag: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0030, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) fieldFlag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDPreflightDestination`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDPreflightDestination")] pub fn VDPreflightDestination(ci: VideoDigitizerComponent, digitizerRect: *mut Rect, dest: *mut *mut PixMap, destRect: *mut Rect, m: *mut MatrixRecord) -> VideoDigitizerError;
}
/// `VDPreflightDestination`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDPreflightDestination(ci: VideoDigitizerComponent, digitizerRect: *mut Rect, dest: *mut *mut PixMap, destRect: *mut Rect, m: *mut MatrixRecord) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0032, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) digitizerRect as usize as u32,
        a2 = in(reg) dest as usize as u32,
        a3 = in(reg) destRect as usize as u32,
        a4 = in(reg) m as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDPreflightGlobalRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDPreflightGlobalRect")] pub fn VDPreflightGlobalRect(ci: VideoDigitizerComponent, theWindow: GrafPtr, globalRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDPreflightGlobalRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDPreflightGlobalRect(ci: VideoDigitizerComponent, theWindow: GrafPtr, globalRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0033, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) theWindow as usize as u32,
        a2 = in(reg) globalRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetPlayThruGlobalRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetPlayThruGlobalRect")] pub fn VDSetPlayThruGlobalRect(ci: VideoDigitizerComponent, theWindow: GrafPtr, globalRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDSetPlayThruGlobalRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetPlayThruGlobalRect(ci: VideoDigitizerComponent, theWindow: GrafPtr, globalRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0034, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) theWindow as usize as u32,
        a2 = in(reg) globalRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetInputGammaRecord`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetInputGammaRecord")] pub fn VDSetInputGammaRecord(ci: VideoDigitizerComponent, inputGammaPtr: VDGamRecPtr) -> VideoDigitizerError;
}
/// `VDSetInputGammaRecord`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetInputGammaRecord(ci: VideoDigitizerComponent, inputGammaPtr: VDGamRecPtr) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0035, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputGammaPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetInputGammaRecord`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetInputGammaRecord")] pub fn VDGetInputGammaRecord(ci: VideoDigitizerComponent, inputGammaPtr: *mut VDGamRecPtr) -> VideoDigitizerError;
}
/// `VDGetInputGammaRecord`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetInputGammaRecord(ci: VideoDigitizerComponent, inputGammaPtr: *mut VDGamRecPtr) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0036, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputGammaPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetBlackLevelValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetBlackLevelValue")] pub fn VDSetBlackLevelValue(ci: VideoDigitizerComponent, blackLevel: *mut u16) -> VideoDigitizerError;
}
/// `VDSetBlackLevelValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetBlackLevelValue(ci: VideoDigitizerComponent, blackLevel: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0037, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) blackLevel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetBlackLevelValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetBlackLevelValue")] pub fn VDGetBlackLevelValue(ci: VideoDigitizerComponent, blackLevel: *mut u16) -> VideoDigitizerError;
}
/// `VDGetBlackLevelValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetBlackLevelValue(ci: VideoDigitizerComponent, blackLevel: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0038, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) blackLevel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetWhiteLevelValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetWhiteLevelValue")] pub fn VDSetWhiteLevelValue(ci: VideoDigitizerComponent, whiteLevel: *mut u16) -> VideoDigitizerError;
}
/// `VDSetWhiteLevelValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetWhiteLevelValue(ci: VideoDigitizerComponent, whiteLevel: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0039, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) whiteLevel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetWhiteLevelValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetWhiteLevelValue")] pub fn VDGetWhiteLevelValue(ci: VideoDigitizerComponent, whiteLevel: *mut u16) -> VideoDigitizerError;
}
/// `VDGetWhiteLevelValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetWhiteLevelValue(ci: VideoDigitizerComponent, whiteLevel: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x003A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) whiteLevel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetVideoDefaults`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetVideoDefaults")] pub fn VDGetVideoDefaults(ci: VideoDigitizerComponent, blackLevel: *mut u16, whiteLevel: *mut u16, brightness: *mut u16, hue: *mut u16, saturation: *mut u16, contrast: *mut u16, sharpness: *mut u16) -> VideoDigitizerError;
}
/// `VDGetVideoDefaults`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetVideoDefaults(ci: VideoDigitizerComponent, blackLevel: *mut u16, whiteLevel: *mut u16, brightness: *mut u16, hue: *mut u16, saturation: *mut u16, contrast: *mut u16, sharpness: *mut u16) -> VideoDigitizerError {
    let __a: [u32; 8] = [ci as usize as u32, blackLevel as usize as u32, whiteLevel as usize as u32, brightness as usize as u32, hue as usize as u32, saturation as usize as u32, contrast as usize as u32, sharpness as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x2F3C, 0x001C, 0x003B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetNumberOfInputs`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetNumberOfInputs")] pub fn VDGetNumberOfInputs(ci: VideoDigitizerComponent, inputs: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetNumberOfInputs`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetNumberOfInputs(ci: VideoDigitizerComponent, inputs: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x003C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputs as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetInputFormat`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetInputFormat")] pub fn VDGetInputFormat(ci: VideoDigitizerComponent, input: INTEGER, format: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetInputFormat`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetInputFormat(ci: VideoDigitizerComponent, input: INTEGER, format: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x003D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) input as u16,
        a2 = in(reg) format as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetInput`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetInput")] pub fn VDSetInput(ci: VideoDigitizerComponent, input: INTEGER) -> VideoDigitizerError;
}
/// `VDSetInput`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetInput(ci: VideoDigitizerComponent, input: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x003E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) input as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetInput`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetInput")] pub fn VDGetInput(ci: VideoDigitizerComponent, input: *mut INTEGER) -> VideoDigitizerError;
}
/// `VDGetInput`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetInput(ci: VideoDigitizerComponent, input: *mut INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x003F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) input as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetInputStandard`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetInputStandard")] pub fn VDSetInputStandard(ci: VideoDigitizerComponent, inputStandard: INTEGER) -> VideoDigitizerError;
}
/// `VDSetInputStandard`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetInputStandard(ci: VideoDigitizerComponent, inputStandard: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0040, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputStandard as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetupBuffers`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetupBuffers")] pub fn VDSetupBuffers(ci: VideoDigitizerComponent, bufferList: VdigBufferRecListHandle) -> VideoDigitizerError;
}
/// `VDSetupBuffers`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetupBuffers(ci: VideoDigitizerComponent, bufferList: VdigBufferRecListHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0041, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) bufferList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGrabOneFrameAsync`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGrabOneFrameAsync")] pub fn VDGrabOneFrameAsync(ci: VideoDigitizerComponent, buffer: INTEGER) -> VideoDigitizerError;
}
/// `VDGrabOneFrameAsync`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGrabOneFrameAsync(ci: VideoDigitizerComponent, buffer: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0042, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) buffer as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDDone`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDDone")] pub fn VDDone(ci: VideoDigitizerComponent, buffer: INTEGER) -> VideoDigitizerError;
}
/// `VDDone`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDDone(ci: VideoDigitizerComponent, buffer: INTEGER) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0043, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) buffer as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetCompression`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetCompression")] pub fn VDSetCompression(ci: VideoDigitizerComponent, compressType: OSType, depth: INTEGER, bounds: *mut Rect, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32) -> VideoDigitizerError;
}
/// `VDSetCompression`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetCompression(ci: VideoDigitizerComponent, compressType: OSType, depth: INTEGER, bounds: *mut Rect, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32) -> VideoDigitizerError {
    let __a: [u32; 7] = [ci as usize as u32, compressType as u32, depth as i32 as u32, bounds as usize as u32, spatialQuality as u32, temporalQuality as u32, keyFrameRate as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x2F3C, 0x0016, 0x0044, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDCompressOneFrameAsync`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDCompressOneFrameAsync")] pub fn VDCompressOneFrameAsync(ci: VideoDigitizerComponent) -> VideoDigitizerError;
}
/// `VDCompressOneFrameAsync`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDCompressOneFrameAsync(ci: VideoDigitizerComponent) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0045, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDCompressDone`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDCompressDone")] pub fn VDCompressDone(ci: VideoDigitizerComponent, done: *mut Boolean, theData: *mut Ptr, dataSize: *mut i32, similarity: *mut u8, t: *mut TimeRecord) -> VideoDigitizerError;
}
/// `VDCompressDone`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDCompressDone(ci: VideoDigitizerComponent, done: *mut Boolean, theData: *mut Ptr, dataSize: *mut i32, similarity: *mut u8, t: *mut TimeRecord) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0046, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) done as usize as u32,
        a2 = in(reg) theData as usize as u32,
        a3 = in(reg) dataSize as usize as u32,
        a4 = in(reg) similarity as usize as u32,
        a5 = in(reg) t as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDReleaseCompressBuffer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDReleaseCompressBuffer")] pub fn VDReleaseCompressBuffer(ci: VideoDigitizerComponent, bufferAddr: Ptr) -> VideoDigitizerError;
}
/// `VDReleaseCompressBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDReleaseCompressBuffer(ci: VideoDigitizerComponent, bufferAddr: Ptr) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0047, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) bufferAddr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetImageDescription`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetImageDescription")] pub fn VDGetImageDescription(ci: VideoDigitizerComponent, desc: ImageDescriptionHandle) -> VideoDigitizerError;
}
/// `VDGetImageDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetImageDescription(ci: VideoDigitizerComponent, desc: ImageDescriptionHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0048, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) desc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDResetCompressSequence`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDResetCompressSequence")] pub fn VDResetCompressSequence(ci: VideoDigitizerComponent) -> VideoDigitizerError;
}
/// `VDResetCompressSequence`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDResetCompressSequence(ci: VideoDigitizerComponent) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0049, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetCompressionOnOff`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetCompressionOnOff")] pub fn VDSetCompressionOnOff(ci: VideoDigitizerComponent, state: Boolean) -> VideoDigitizerError;
}
/// `VDSetCompressionOnOff`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetCompressionOnOff(ci: VideoDigitizerComponent, state: Boolean) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x004A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg_data) state as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetCompressionTypes`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetCompressionTypes")] pub fn VDGetCompressionTypes(ci: VideoDigitizerComponent, h: VDCompressionListHandle) -> VideoDigitizerError;
}
/// `VDGetCompressionTypes`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetCompressionTypes(ci: VideoDigitizerComponent, h: VDCompressionListHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x004B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetTimeBase")] pub fn VDSetTimeBase(ci: VideoDigitizerComponent, t: TimeBase) -> VideoDigitizerError;
}
/// `VDSetTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetTimeBase(ci: VideoDigitizerComponent, t: TimeBase) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x004C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) t as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetFrameRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetFrameRate")] pub fn VDSetFrameRate(ci: VideoDigitizerComponent, framesPerSecond: Fixed) -> VideoDigitizerError;
}
/// `VDSetFrameRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetFrameRate(ci: VideoDigitizerComponent, framesPerSecond: Fixed) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x004D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) framesPerSecond as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetDataRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetDataRate")] pub fn VDGetDataRate(ci: VideoDigitizerComponent, milliSecPerFrame: *mut i32, framesPerSecond: *mut Fixed, bytesPerSecond: *mut i32) -> VideoDigitizerError;
}
/// `VDGetDataRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetDataRate(ci: VideoDigitizerComponent, milliSecPerFrame: *mut i32, framesPerSecond: *mut Fixed, bytesPerSecond: *mut i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x004E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) milliSecPerFrame as usize as u32,
        a2 = in(reg) framesPerSecond as usize as u32,
        a3 = in(reg) bytesPerSecond as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetSoundInputDriver`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetSoundInputDriver")] pub fn VDGetSoundInputDriver(ci: VideoDigitizerComponent, soundDriverName: *mut u8) -> VideoDigitizerError;
}
/// `VDGetSoundInputDriver`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetSoundInputDriver(ci: VideoDigitizerComponent, soundDriverName: *mut u8) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x004F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) soundDriverName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetDMADepths`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetDMADepths")] pub fn VDGetDMADepths(ci: VideoDigitizerComponent, depthArray: *mut i32, preferredDepth: *mut i32) -> VideoDigitizerError;
}
/// `VDGetDMADepths`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetDMADepths(ci: VideoDigitizerComponent, depthArray: *mut i32, preferredDepth: *mut i32) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0050, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) depthArray as usize as u32,
        a2 = in(reg) preferredDepth as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetPreferredTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetPreferredTimeScale")] pub fn VDGetPreferredTimeScale(ci: VideoDigitizerComponent, preferred: *mut TimeScale) -> VideoDigitizerError;
}
/// `VDGetPreferredTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetPreferredTimeScale(ci: VideoDigitizerComponent, preferred: *mut TimeScale) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0051, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) preferred as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDReleaseAsyncBuffers`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDReleaseAsyncBuffers")] pub fn VDReleaseAsyncBuffers(ci: VideoDigitizerComponent) -> VideoDigitizerError;
}
/// `VDReleaseAsyncBuffers`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDReleaseAsyncBuffers(ci: VideoDigitizerComponent) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0052, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCPositionRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCPositionRect")] pub fn SCPositionRect(ci: ComponentInstance, rp: *mut Rect, where_: *mut Point) -> ComponentResult;
}
/// `SCPositionRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCPositionRect(ci: ComponentInstance, rp: *mut Rect, where_: *mut Point) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) rp as usize as u32,
        a2 = in(reg) where_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCPositionDialog`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCPositionDialog")] pub fn SCPositionDialog(ci: ComponentInstance, id: INTEGER, where_: *mut Point) -> ComponentResult;
}
/// `SCPositionDialog`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCPositionDialog(ci: ComponentInstance, id: INTEGER, where_: *mut Point) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) id as u16,
        a2 = in(reg) where_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCSetTestImagePictHandle`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSetTestImagePictHandle")] pub fn SCSetTestImagePictHandle(ci: ComponentInstance, testPict: PicHandle, testRect: *mut Rect, testFlags: INTEGER) -> ComponentResult;
}
/// `SCSetTestImagePictHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSetTestImagePictHandle(ci: ComponentInstance, testPict: PicHandle, testRect: *mut Rect, testFlags: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) testPict as usize as u32,
        a2 = in(reg) testRect as usize as u32,
        a3 = in(reg) testFlags as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCSetTestImagePictFile`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSetTestImagePictFile")] pub fn SCSetTestImagePictFile(ci: ComponentInstance, testFileRef: INTEGER, testRect: *mut Rect, testFlags: INTEGER) -> ComponentResult;
}
/// `SCSetTestImagePictFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSetTestImagePictFile(ci: ComponentInstance, testFileRef: INTEGER, testRect: *mut Rect, testFlags: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) testFileRef as u16,
        a2 = in(reg) testRect as usize as u32,
        a3 = in(reg) testFlags as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCSetTestImagePixMap`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSetTestImagePixMap")] pub fn SCSetTestImagePixMap(ci: ComponentInstance, testPixMap: PixMapHandle, testRect: *mut Rect, testFlags: INTEGER) -> ComponentResult;
}
/// `SCSetTestImagePixMap`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSetTestImagePixMap(ci: ComponentInstance, testPixMap: PixMapHandle, testRect: *mut Rect, testFlags: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) testPixMap as usize as u32,
        a2 = in(reg) testRect as usize as u32,
        a3 = in(reg) testFlags as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCGetBestDeviceRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCGetBestDeviceRect")] pub fn SCGetBestDeviceRect(ci: ComponentInstance, r: *mut Rect) -> ComponentResult;
}
/// `SCGetBestDeviceRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCGetBestDeviceRect(ci: ComponentInstance, r: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCRequestImageSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCRequestImageSettings")] pub fn SCRequestImageSettings(ci: ComponentInstance) -> ComponentResult;
}
/// `SCRequestImageSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCRequestImageSettings(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x000A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressImage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressImage")] pub fn SCCompressImage(ci: ComponentInstance, src: PixMapHandle, srcRect: *mut Rect, desc: *mut ImageDescriptionHandle, data: *mut Handle) -> ComponentResult;
}
/// `SCCompressImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCCompressImage(ci: ComponentInstance, src: PixMapHandle, srcRect: *mut Rect, desc: *mut ImageDescriptionHandle, data: *mut Handle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x000B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) src as usize as u32,
        a2 = in(reg) srcRect as usize as u32,
        a3 = in(reg) desc as usize as u32,
        a4 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressPicture`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressPicture")] pub fn SCCompressPicture(ci: ComponentInstance, srcPicture: PicHandle, dstPicture: PicHandle) -> ComponentResult;
}
/// `SCCompressPicture`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCCompressPicture(ci: ComponentInstance, srcPicture: PicHandle, dstPicture: PicHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x000C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) srcPicture as usize as u32,
        a2 = in(reg) dstPicture as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressPictureFile`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressPictureFile")] pub fn SCCompressPictureFile(ci: ComponentInstance, srcRefNum: INTEGER, dstRefNum: INTEGER) -> ComponentResult;
}
/// `SCCompressPictureFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCCompressPictureFile(ci: ComponentInstance, srcRefNum: INTEGER, dstRefNum: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) srcRefNum as u16,
        a2 = in(reg) dstRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCRequestSequenceSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCRequestSequenceSettings")] pub fn SCRequestSequenceSettings(ci: ComponentInstance) -> ComponentResult;
}
/// `SCRequestSequenceSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCRequestSequenceSettings(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x000E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressSequenceBegin`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressSequenceBegin")] pub fn SCCompressSequenceBegin(ci: ComponentInstance, src: PixMapHandle, srcRect: *mut Rect, desc: *mut ImageDescriptionHandle) -> ComponentResult;
}
/// `SCCompressSequenceBegin`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCCompressSequenceBegin(ci: ComponentInstance, src: PixMapHandle, srcRect: *mut Rect, desc: *mut ImageDescriptionHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x000F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) src as usize as u32,
        a2 = in(reg) srcRect as usize as u32,
        a3 = in(reg) desc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressSequenceFrame`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressSequenceFrame")] pub fn SCCompressSequenceFrame(ci: ComponentInstance, src: PixMapHandle, srcRect: *mut Rect, data: *mut Handle, dataSize: *mut i32, notSyncFlag: *mut INTEGER) -> ComponentResult;
}
/// `SCCompressSequenceFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCCompressSequenceFrame(ci: ComponentInstance, src: PixMapHandle, srcRect: *mut Rect, data: *mut Handle, dataSize: *mut i32, notSyncFlag: *mut INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0010, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) src as usize as u32,
        a2 = in(reg) srcRect as usize as u32,
        a3 = in(reg) data as usize as u32,
        a4 = in(reg) dataSize as usize as u32,
        a5 = in(reg) notSyncFlag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressSequenceEnd`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressSequenceEnd")] pub fn SCCompressSequenceEnd(ci: ComponentInstance) -> ComponentResult;
}
/// `SCCompressSequenceEnd`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCCompressSequenceEnd(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0011, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCDefaultPictHandleSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCDefaultPictHandleSettings")] pub fn SCDefaultPictHandleSettings(ci: ComponentInstance, srcPicture: PicHandle, motion: INTEGER) -> ComponentResult;
}
/// `SCDefaultPictHandleSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCDefaultPictHandleSettings(ci: ComponentInstance, srcPicture: PicHandle, motion: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0012, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) srcPicture as usize as u32,
        a2 = in(reg) motion as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCDefaultPictFileSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCDefaultPictFileSettings")] pub fn SCDefaultPictFileSettings(ci: ComponentInstance, srcRef: INTEGER, motion: INTEGER) -> ComponentResult;
}
/// `SCDefaultPictFileSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCDefaultPictFileSettings(ci: ComponentInstance, srcRef: INTEGER, motion: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0013, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) srcRef as u16,
        a2 = in(reg) motion as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCDefaultPixMapSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCDefaultPixMapSettings")] pub fn SCDefaultPixMapSettings(ci: ComponentInstance, src: PixMapHandle, motion: INTEGER) -> ComponentResult;
}
/// `SCDefaultPixMapSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCDefaultPixMapSettings(ci: ComponentInstance, src: PixMapHandle, motion: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0014, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) src as usize as u32,
        a2 = in(reg) motion as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCGetInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCGetInfo")] pub fn SCGetInfo(ci: ComponentInstance, type_: OSType, info: *mut c_void) -> ComponentResult;
}
/// `SCGetInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCGetInfo(ci: ComponentInstance, type_: OSType, info: *mut c_void) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0015, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) type_ as u32,
        a2 = in(reg) info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCSetInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSetInfo")] pub fn SCSetInfo(ci: ComponentInstance, type_: OSType, info: *mut c_void) -> ComponentResult;
}
/// `SCSetInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSetInfo(ci: ComponentInstance, type_: OSType, info: *mut c_void) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0016, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) type_ as u32,
        a2 = in(reg) info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCNewGWorld`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCNewGWorld")] pub fn SCNewGWorld(ci: ComponentInstance, gwp: *mut GWorldPtr, rp: *mut Rect, flags: GWorldFlags) -> ComponentResult;
}
/// `SCNewGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCNewGWorld(ci: ComponentInstance, gwp: *mut GWorldPtr, rp: *mut Rect, flags: GWorldFlags) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0017, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) gwp as usize as u32,
        a2 = in(reg) rp as usize as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportHandle`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportHandle")] pub fn MovieImportHandle(ci: MovieImportComponent, dataH: Handle, theMovie: Movie, targetTrack: Track, usedTrack: *mut Track, atTime: TimeValue, addedDuration: *mut TimeValue, inFlags: i32, outFlags: *mut i32) -> ComponentResult;
}
/// `MovieImportHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportHandle(ci: MovieImportComponent, dataH: Handle, theMovie: Movie, targetTrack: Track, usedTrack: *mut Track, atTime: TimeValue, addedDuration: *mut TimeValue, inFlags: i32, outFlags: *mut i32) -> ComponentResult {
    let __a: [u32; 9] = [ci as usize as u32, dataH as usize as u32, theMovie as usize as u32, targetTrack as usize as u32, usedTrack as usize as u32, atTime as u32, addedDuration as usize as u32, inFlags as u32, outFlags as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x2F3C, 0x0020, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportFile`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportFile")] pub fn MovieImportFile(ci: MovieImportComponent, theFile: *const FSSpec, theMovie: Movie, targetTrack: Track, usedTrack: *mut Track, atTime: TimeValue, addedDuration: *mut TimeValue, inFlags: i32, outFlags: *mut i32) -> ComponentResult;
}
/// `MovieImportFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportFile(ci: MovieImportComponent, theFile: *const FSSpec, theMovie: Movie, targetTrack: Track, usedTrack: *mut Track, atTime: TimeValue, addedDuration: *mut TimeValue, inFlags: i32, outFlags: *mut i32) -> ComponentResult {
    let __a: [u32; 9] = [ci as usize as u32, theFile as usize as u32, theMovie as usize as u32, targetTrack as usize as u32, usedTrack as usize as u32, atTime as u32, addedDuration as usize as u32, inFlags as u32, outFlags as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x2F3C, 0x0020, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetSampleDuration`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetSampleDuration")] pub fn MovieImportSetSampleDuration(ci: MovieImportComponent, duration: TimeValue, scale: TimeScale) -> ComponentResult;
}
/// `MovieImportSetSampleDuration`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetSampleDuration(ci: MovieImportComponent, duration: TimeValue, scale: TimeScale) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) duration as u32,
        a2 = in(reg) scale as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetSampleDescription`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetSampleDescription")] pub fn MovieImportSetSampleDescription(ci: MovieImportComponent, desc: SampleDescriptionHandle, mediaType: OSType) -> ComponentResult;
}
/// `MovieImportSetSampleDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetSampleDescription(ci: MovieImportComponent, desc: SampleDescriptionHandle, mediaType: OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) desc as usize as u32,
        a2 = in(reg) mediaType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetMediaFile`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetMediaFile")] pub fn MovieImportSetMediaFile(ci: MovieImportComponent, alias: AliasHandle) -> ComponentResult;
}
/// `MovieImportSetMediaFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetMediaFile(ci: MovieImportComponent, alias: AliasHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) alias as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetDimensions`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetDimensions")] pub fn MovieImportSetDimensions(ci: MovieImportComponent, width: Fixed, height: Fixed) -> ComponentResult;
}
/// `MovieImportSetDimensions`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetDimensions(ci: MovieImportComponent, width: Fixed, height: Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) width as u32,
        a2 = in(reg) height as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetChunkSize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetChunkSize")] pub fn MovieImportSetChunkSize(ci: MovieImportComponent, chunkSize: i32) -> ComponentResult;
}
/// `MovieImportSetChunkSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetChunkSize(ci: MovieImportComponent, chunkSize: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) chunkSize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetProgressProc`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetProgressProc")] pub fn MovieImportSetProgressProc(ci: MovieImportComponent, proc: MovieProgressProcPtr, refcon: i32) -> ComponentResult;
}
/// `MovieImportSetProgressProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetProgressProc(ci: MovieImportComponent, proc: MovieProgressProcPtr, refcon: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0008, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<MovieProgressProcPtr, u32>(proc),
        a2 = in(reg) refcon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetAuxiliaryData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetAuxiliaryData")] pub fn MovieImportSetAuxiliaryData(ci: MovieImportComponent, data: Handle, handleType: OSType) -> ComponentResult;
}
/// `MovieImportSetAuxiliaryData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetAuxiliaryData(ci: MovieImportComponent, data: Handle, handleType: OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0009, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) handleType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetFromScrap`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetFromScrap")] pub fn MovieImportSetFromScrap(ci: MovieImportComponent, fromScrap: Boolean) -> ComponentResult;
}
/// `MovieImportSetFromScrap`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetFromScrap(ci: MovieImportComponent, fromScrap: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x000A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg_data) fromScrap as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportDoUserDialog`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportDoUserDialog")] pub fn MovieImportDoUserDialog(ci: MovieImportComponent, theFile: *const FSSpec, theData: Handle, canceled: *mut Boolean) -> ComponentResult;
}
/// `MovieImportDoUserDialog`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportDoUserDialog(ci: MovieImportComponent, theFile: *const FSSpec, theData: Handle, canceled: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x000B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) theFile as usize as u32,
        a2 = in(reg) theData as usize as u32,
        a3 = in(reg) canceled as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetDuration`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetDuration")] pub fn MovieImportSetDuration(ci: MovieImportComponent, duration: TimeValue) -> ComponentResult;
}
/// `MovieImportSetDuration`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieImportSetDuration(ci: MovieImportComponent, duration: TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportToHandle`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportToHandle")] pub fn MovieExportToHandle(ci: MovieExportComponent, dataH: Handle, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue) -> ComponentResult;
}
/// `MovieExportToHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieExportToHandle(ci: MovieExportComponent, dataH: Handle, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0080, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) dataH as usize as u32,
        a2 = in(reg) theMovie as usize as u32,
        a3 = in(reg) onlyThisTrack as usize as u32,
        a4 = in(reg) startTime as u32,
        a5 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportToFile`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportToFile")] pub fn MovieExportToFile(ci: MovieExportComponent, theFile: *const FSSpec, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue) -> ComponentResult;
}
/// `MovieExportToFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieExportToFile(ci: MovieExportComponent, theFile: *const FSSpec, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0081, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) theFile as usize as u32,
        a2 = in(reg) theMovie as usize as u32,
        a3 = in(reg) onlyThisTrack as usize as u32,
        a4 = in(reg) startTime as u32,
        a5 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportDoUserDialog`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportDoUserDialog")] pub fn MovieExportDoUserDialog(ci: MovieExportComponent, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue, canceled: *mut Boolean) -> ComponentResult;
}
/// `MovieExportDoUserDialog`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieExportDoUserDialog(ci: MovieExportComponent, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue, canceled: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0082, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) theMovie as usize as u32,
        a2 = in(reg) onlyThisTrack as usize as u32,
        a3 = in(reg) startTime as u32,
        a4 = in(reg) duration as u32,
        a5 = in(reg) canceled as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportGetAuxiliaryData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportGetAuxiliaryData")] pub fn MovieExportGetAuxiliaryData(ci: MovieExportComponent, dataH: Handle, handleType: *mut OSType) -> ComponentResult;
}
/// `MovieExportGetAuxiliaryData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieExportGetAuxiliaryData(ci: MovieExportComponent, dataH: Handle, handleType: *mut OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0083, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) dataH as usize as u32,
        a2 = in(reg) handleType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportSetProgressProc`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportSetProgressProc")] pub fn MovieExportSetProgressProc(ci: MovieExportComponent, proc: MovieProgressProcPtr, refcon: i32) -> ComponentResult;
}
/// `MovieExportSetProgressProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MovieExportSetProgressProc(ci: MovieExportComponent, proc: MovieProgressProcPtr, refcon: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0084, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<MovieProgressProcPtr, u32>(proc),
        a2 = in(reg) refcon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PreviewShowData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PreviewShowData")] pub fn PreviewShowData(p: pnotComponent, dataType: OSType, data: Handle, inHere: *const Rect) -> ComponentResult;
}
/// `PreviewShowData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PreviewShowData(p: pnotComponent, dataType: OSType, data: Handle, inHere: *const Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) dataType as u32,
        a2 = in(reg) data as usize as u32,
        a3 = in(reg) inHere as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PreviewMakePreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PreviewMakePreview")] pub fn PreviewMakePreview(p: pnotComponent, previewType: *mut OSType, previewResult: *mut Handle, sourceFile: *const FSSpec, progress: ProgressProcRecordPtr) -> ComponentResult;
}
/// `PreviewMakePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PreviewMakePreview(p: pnotComponent, previewType: *mut OSType, previewResult: *mut Handle, sourceFile: *const FSSpec, progress: ProgressProcRecordPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) previewType as usize as u32,
        a2 = in(reg) previewResult as usize as u32,
        a3 = in(reg) sourceFile as usize as u32,
        a4 = in(reg) progress as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PreviewMakePreviewReference`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PreviewMakePreviewReference")] pub fn PreviewMakePreviewReference(p: pnotComponent, previewType: *mut OSType, resID: *mut INTEGER, sourceFile: *const FSSpec) -> ComponentResult;
}
/// `PreviewMakePreviewReference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PreviewMakePreviewReference(p: pnotComponent, previewType: *mut OSType, resID: *mut INTEGER, sourceFile: *const FSSpec) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) previewType as usize as u32,
        a2 = in(reg) resID as usize as u32,
        a3 = in(reg) sourceFile as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PreviewEvent`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PreviewEvent")] pub fn PreviewEvent(p: pnotComponent, e: *mut EventRecord, handledEvent: *mut Boolean) -> ComponentResult;
}
/// `PreviewEvent`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PreviewEvent(p: pnotComponent, e: *mut EventRecord, handledEvent: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) p as usize as u32,
        a1 = in(reg) e as usize as u32,
        a2 = in(reg) handledEvent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaInitialize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaInitialize")] pub fn MediaInitialize(ci: ComponentInstance, gmc: *mut GetMovieCompleteParams) -> ComponentResult;
}
/// `MediaInitialize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaInitialize(ci: ComponentInstance, gmc: *mut GetMovieCompleteParams) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0501, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) gmc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetHandlerCapabilities`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetHandlerCapabilities")] pub fn MediaSetHandlerCapabilities(ci: ComponentInstance, flags: i32, flagsMask: i32) -> ComponentResult;
}
/// `MediaSetHandlerCapabilities`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetHandlerCapabilities(ci: ComponentInstance, flags: i32, flagsMask: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0502, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) flags as u32,
        a2 = in(reg) flagsMask as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaIdle`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaIdle")] pub fn MediaIdle(ci: ComponentInstance, atMediaTime: TimeValue, flagsIn: i32, flagsOut: *mut i32, movieTime: *const TimeRecord) -> ComponentResult;
}
/// `MediaIdle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaIdle(ci: ComponentInstance, atMediaTime: TimeValue, flagsIn: i32, flagsOut: *mut i32, movieTime: *const TimeRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0503, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) atMediaTime as u32,
        a2 = in(reg) flagsIn as u32,
        a3 = in(reg) flagsOut as usize as u32,
        a4 = in(reg) movieTime as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetMediaInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetMediaInfo")] pub fn MediaGetMediaInfo(ci: ComponentInstance, h: Handle) -> ComponentResult;
}
/// `MediaGetMediaInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaGetMediaInfo(ci: ComponentInstance, h: Handle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0504, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaPutMediaInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaPutMediaInfo")] pub fn MediaPutMediaInfo(ci: ComponentInstance, h: Handle) -> ComponentResult;
}
/// `MediaPutMediaInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaPutMediaInfo(ci: ComponentInstance, h: Handle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0505, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetActive`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetActive")] pub fn MediaSetActive(ci: ComponentInstance, enableMedia: Boolean) -> ComponentResult;
}
/// `MediaSetActive`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetActive(ci: ComponentInstance, enableMedia: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0506, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg_data) enableMedia as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetRate")] pub fn MediaSetRate(ci: ComponentInstance, rate: Fixed) -> ComponentResult;
}
/// `MediaSetRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetRate(ci: ComponentInstance, rate: Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0507, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) rate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGGetStatus`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGGetStatus")] pub fn MediaGGetStatus(ci: ComponentInstance, statusErr: *mut ComponentResult) -> ComponentResult;
}
/// `MediaGGetStatus`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaGGetStatus(ci: ComponentInstance, statusErr: *mut ComponentResult) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0508, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) statusErr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaTrackEdited`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaTrackEdited")] pub fn MediaTrackEdited(ci: ComponentInstance) -> ComponentResult;
}
/// `MediaTrackEdited`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaTrackEdited(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0509, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetMediaTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetMediaTimeScale")] pub fn MediaSetMediaTimeScale(ci: ComponentInstance, newTimeScale: TimeScale) -> ComponentResult;
}
/// `MediaSetMediaTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetMediaTimeScale(ci: ComponentInstance, newTimeScale: TimeScale) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x050A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) newTimeScale as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetMovieTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetMovieTimeScale")] pub fn MediaSetMovieTimeScale(ci: ComponentInstance, newTimeScale: TimeScale) -> ComponentResult;
}
/// `MediaSetMovieTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetMovieTimeScale(ci: ComponentInstance, newTimeScale: TimeScale) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x050B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) newTimeScale as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetGWorld`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetGWorld")] pub fn MediaSetGWorld(ci: ComponentInstance, aPort: CGrafPtr, aGD: GDHandle) -> ComponentResult;
}
/// `MediaSetGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetGWorld(ci: ComponentInstance, aPort: CGrafPtr, aGD: GDHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x050C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) aPort as usize as u32,
        a2 = in(reg) aGD as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetDimensions`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetDimensions")] pub fn MediaSetDimensions(ci: ComponentInstance, width: Fixed, height: Fixed) -> ComponentResult;
}
/// `MediaSetDimensions`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetDimensions(ci: ComponentInstance, width: Fixed, height: Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x050D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) width as u32,
        a2 = in(reg) height as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetClip`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetClip")] pub fn MediaSetClip(ci: ComponentInstance, theClip: RgnHandle) -> ComponentResult;
}
/// `MediaSetClip`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetClip(ci: ComponentInstance, theClip: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x050E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetMatrix")] pub fn MediaSetMatrix(ci: ComponentInstance, trackMovieMatrix: *mut MatrixRecord) -> ComponentResult;
}
/// `MediaSetMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSetMatrix(ci: ComponentInstance, trackMovieMatrix: *mut MatrixRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x050F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) trackMovieMatrix as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetTrackOpaque`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetTrackOpaque")] pub fn MediaGetTrackOpaque(ci: ComponentInstance, trackIsOpaque: *mut Boolean) -> ComponentResult;
}
/// `MediaGetTrackOpaque`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaGetTrackOpaque(ci: ComponentInstance, trackIsOpaque: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0510, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) trackIsOpaque as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGSetVolume`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGSetVolume")] pub fn MediaGSetVolume(ci: ComponentInstance, volume: INTEGER) -> ComponentResult;
}
/// `MediaGSetVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaGSetVolume(ci: ComponentInstance, volume: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0513, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) volume as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetNextBoundsChange`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetNextBoundsChange")] pub fn MediaGetNextBoundsChange(ci: ComponentInstance, when: *mut TimeValue) -> ComponentResult;
}
/// `MediaGetNextBoundsChange`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaGetNextBoundsChange(ci: ComponentInstance, when: *mut TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0516, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) when as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSrcRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSrcRgn")] pub fn MediaGetSrcRgn(ci: ComponentInstance, rgn: RgnHandle, atMediaTime: TimeValue) -> ComponentResult;
}
/// `MediaGetSrcRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaGetSrcRgn(ci: ComponentInstance, rgn: RgnHandle, atMediaTime: TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0517, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) rgn as usize as u32,
        a2 = in(reg) atMediaTime as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaPreroll`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaPreroll")] pub fn MediaPreroll(ci: ComponentInstance, time: TimeValue, rate: Fixed) -> ComponentResult;
}
/// `MediaPreroll`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaPreroll(ci: ComponentInstance, time: TimeValue, rate: Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0518, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) rate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSampleDescriptionChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSampleDescriptionChanged")] pub fn MediaSampleDescriptionChanged(ci: ComponentInstance, index: i32) -> ComponentResult;
}
/// `MediaSampleDescriptionChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaSampleDescriptionChanged(ci: ComponentInstance, index: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0519, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaHasCharacteristic`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaHasCharacteristic")] pub fn MediaHasCharacteristic(ci: ComponentInstance, characteristic: OSType, hasIt: *mut Boolean) -> ComponentResult;
}
/// `MediaHasCharacteristic`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaHasCharacteristic(ci: ComponentInstance, characteristic: OSType, hasIt: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x051A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) characteristic as u32,
        a2 = in(reg) hasIt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}
