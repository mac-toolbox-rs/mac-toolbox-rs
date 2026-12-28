#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VectorMultiply`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VectorMultiply")] pub fn VectorMultiply(count: i32, vector1: *const i32, step1: i32, vector2: *const i32, step2: i32, dot: *mut wide) -> *mut wide;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VectorMultiplyDivide`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VectorMultiplyDivide")] pub fn VectorMultiplyDivide(count: i32, vector1: *const i32, step1: i32, vector2: *const i32, step2: i32, divisor: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PolarToPoint`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PolarToPoint")] pub fn PolarToPoint(ra: *const gxPolar, xy: *mut gxPoint) -> *mut gxPoint;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PointToPolar`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PointToPolar")] pub fn PointToPolar(xy: *const gxPoint, ra: *mut gxPolar) -> *mut gxPolar;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RandomBits`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RandomBits")] pub fn RandomBits(count: i32, focus: i32) -> u32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetRandomSeed`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetRandomSeed")] pub fn SetRandomSeed(seed: *const wide);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetRandomSeed`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetRandomSeed")] pub fn GetRandomSeed(seed: *mut wide) -> *mut wide;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LinearRoot`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LinearRoot")] pub fn LinearRoot(first: Fixed, last: Fixed, t: *mut fract) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QuadraticRoot`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QuadraticRoot")] pub fn QuadraticRoot(first: Fixed, control: Fixed, last: Fixed, t: *mut fract) -> i32;
}

/// `FirstBit`, from the SDK's `GXMath`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FirstBit(x: u32) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FirstBit")] fn FirstBit(x: u32) -> u32; }
    let __r = FirstBit(x);
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyToMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyToMapping")] pub fn CopyToMapping(target: *mut gxMapping, source: *const gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NormalizeMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NormalizeMapping")] pub fn NormalizeMapping(target: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResetMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResetMapping")] pub fn ResetMapping(target: *mut gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvertMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvertMapping")] pub fn InvertMapping(target: *mut gxMapping, source: *const gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapMapping")] pub fn MapMapping(target: *mut gxMapping, source: *const gxMapping) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapPoints`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapPoints")] pub fn MapPoints(source: *const gxMapping, count: i32, vector: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveMapping")] pub fn MoveMapping(target: *mut gxMapping, hOffset: Fixed, vOffset: Fixed) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveMappingTo`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveMappingTo")] pub fn MoveMappingTo(target: *mut gxMapping, hPosition: Fixed, vPosition: Fixed) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ScaleMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScaleMapping")] pub fn ScaleMapping(target: *mut gxMapping, hFactor: Fixed, vFactor: Fixed, xCenter: Fixed, yCenter: Fixed) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RotateMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RotateMapping")] pub fn RotateMapping(target: *mut gxMapping, angle: Fixed, xCenter: Fixed, yCenter: Fixed) -> *mut gxMapping;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SkewMapping`, from the SDK's `GXMath`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SkewMapping")] pub fn SkewMapping(target: *mut gxMapping, skewX: Fixed, skewY: Fixed, xCenter: Fixed, yCenter: Fixed) -> *mut gxMapping;
}

/// `Gestalt` (trap `0xA1AD`), from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Gestalt(selector: OSType, responsep: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Gestalt")] fn Gestalt(selector: OSType, responsep: *mut LONGINT) -> u32; }
    let __r = Gestalt(selector, responsep);
    __r as OSErr
}
/// `Gestalt` (trap `0xA1AD`), from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Gestalt(selector: OSType, responsep: *mut LONGINT) -> OSErr {
    let __r: u32;
    let __o_responsep: u32;
    ::core::arch::asm!(
        ".short 0xA1AD",
        lateout("a0") __o_responsep,
        lateout("a1") _,
        inout("d0") selector as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !responsep.is_null() { *(responsep as *mut u32) = __o_responsep as u32; }
    (__r as u16) as OSErr
}

/// `NewGestalt` (trap `0xA3AD`), from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewGestalt(selector: OSType, selFunc: SelectorFunctionUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewGestalt")] fn NewGestalt(selector: OSType, selFunc: SelectorFunctionUPP) -> u32; }
    let __r = NewGestalt(selector, selFunc);
    __r as OSErr
}
/// `NewGestalt` (trap `0xA3AD`), from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewGestalt(selector: OSType, selFunc: SelectorFunctionUPP) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA3AD",
        inout("a0") selFunc as usize as u32 => _,
        lateout("a1") _,
        inout("d0") selector as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `ReplaceGestalt` (trap `0xA5AD`), from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReplaceGestalt(selector: OSType, selFunc: SelectorFunctionUPP, oldSelFuncp: *mut SelectorFunctionUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReplaceGestalt")] fn ReplaceGestalt(selector: OSType, selFunc: SelectorFunctionUPP, oldSelFuncp: *mut SelectorFunctionUPP) -> u32; }
    let __r = ReplaceGestalt(selector, selFunc, oldSelFuncp);
    __r as OSErr
}
/// `ReplaceGestalt` (trap `0xA5AD`), from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReplaceGestalt(selector: OSType, selFunc: SelectorFunctionUPP, oldSelFuncp: *mut SelectorFunctionUPP) -> OSErr {
    let __r: u32;
    let __o_oldSelFuncp: u32;
    ::core::arch::asm!(
        ".short 0xA5AD",
        inout("a0") selFunc as usize as u32 => __o_oldSelFuncp,
        lateout("a1") _,
        inout("d0") selector as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !oldSelFuncp.is_null() { *(oldSelFuncp as *mut u32) = __o_oldSelFuncp as u32; }
    (__r as u16) as OSErr
}

/// `NewGestaltValue`, from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewGestaltValue(selector: OSType, newValue: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewGestaltValue")] fn NewGestaltValue(selector: OSType, newValue: i32) -> u32; }
    let __r = NewGestaltValue(selector, newValue);
    __r as OSErr
}
/// `NewGestaltValue`, from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewGestaltValue(selector: OSType, newValue: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0401, 0xABF1",
        "move.w (%sp)+, %d0",
        a0 = in(reg) selector as u32,
        a1 = in(reg) newValue as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReplaceGestaltValue`, from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReplaceGestaltValue(selector: OSType, replacementValue: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReplaceGestaltValue")] fn ReplaceGestaltValue(selector: OSType, replacementValue: i32) -> u32; }
    let __r = ReplaceGestaltValue(selector, replacementValue);
    __r as OSErr
}
/// `ReplaceGestaltValue`, from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReplaceGestaltValue(selector: OSType, replacementValue: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0402, 0xABF1",
        "move.w (%sp)+, %d0",
        a0 = in(reg) selector as u32,
        a1 = in(reg) replacementValue as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetGestaltValue`, from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetGestaltValue(selector: OSType, newValue: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetGestaltValue")] fn SetGestaltValue(selector: OSType, newValue: i32) -> u32; }
    let __r = SetGestaltValue(selector, newValue);
    __r as OSErr
}
/// `SetGestaltValue`, from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetGestaltValue(selector: OSType, newValue: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0404, 0xABF1",
        "move.w (%sp)+, %d0",
        a0 = in(reg) selector as u32,
        a1 = in(reg) newValue as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteGestaltValue`, from the SDK's `Gestalt`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteGestaltValue(selector: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteGestaltValue")] fn DeleteGestaltValue(selector: OSType) -> u32; }
    let __r = DeleteGestaltValue(selector);
    __r as OSErr
}
/// `DeleteGestaltValue`, from the SDK's `Gestalt`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteGestaltValue(selector: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0203, 0xABF1",
        "move.w (%sp)+, %d0",
        a0 = in(reg) selector as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDCloseReportDescriptor`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDCloseReportDescriptor")] pub fn HIDCloseReportDescriptor(preparsedDataRef: HIDPreparsedDataRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetButtonCaps`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetButtonCaps")] pub fn HIDGetButtonCaps(reportType: HIDReportType, buttonCaps: HIDButtonCapsPtr, buttonCapsSize: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetButtons`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetButtons")] pub fn HIDGetButtons(reportType: HIDReportType, collection: UInt32, usageList: *mut HIDUsageAndPagePtr, usageListSize: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetCaps`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetCaps")] pub fn HIDGetCaps(preparsedDataRef: HIDPreparsedDataRef, capabilities: HIDCapsPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetCollectionNodes`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetCollectionNodes")] pub fn HIDGetCollectionNodes(collectionNodes: HIDCollectionNodePtr, collectionNodesLength: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetScaledUsageValue`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetScaledUsageValue")] pub fn HIDGetScaledUsageValue(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, usageValue: *mut SInt32, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetSpecificButtonCaps`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetSpecificButtonCaps")] pub fn HIDGetSpecificButtonCaps(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, buttonCaps: HIDButtonCapsPtr, buttonCapsLength: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetSpecificValueCaps`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetSpecificValueCaps")] pub fn HIDGetSpecificValueCaps(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, valueCaps: HIDValueCapsPtr, valueCapsLength: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetUsageValue`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetUsageValue")] pub fn HIDGetUsageValue(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, usageValue: *mut SInt32, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetUsageValueArray`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetUsageValueArray")] pub fn HIDGetUsageValueArray(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, usageValueBuffer: *mut Byte, usageValueBufferSize: ByteCount, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDGetValueCaps`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDGetValueCaps")] pub fn HIDGetValueCaps(reportType: HIDReportType, valueCaps: HIDValueCapsPtr, valueCapsSize: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDMaxUsageListLength`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDMaxUsageListLength")] pub fn HIDMaxUsageListLength(reportType: HIDReportType, usagePage: HIDUsage, preparsedDataRef: HIDPreparsedDataRef) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDOpenReportDescriptor`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDOpenReportDescriptor")] pub fn HIDOpenReportDescriptor(hidReportDescriptor: *mut c_void, descriptorLength: ByteCount, preparsedDataRef: *mut HIDPreparsedDataRef, flags: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDSetButton`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDSetButton")] pub fn HIDSetButton(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDSetButtons`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDSetButtons")] pub fn HIDSetButtons(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usageList: *mut HIDUsage, usageListSize: *mut UInt32, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDSetScaledUsageValue`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDSetScaledUsageValue")] pub fn HIDSetScaledUsageValue(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, usageValue: SInt32, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDSetUsageValue`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDSetUsageValue")] pub fn HIDSetUsageValue(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, usageValue: SInt32, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDSetUsageValueArray`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDSetUsageValueArray")] pub fn HIDSetUsageValueArray(reportType: HIDReportType, usagePage: HIDUsage, collection: UInt32, usage: HIDUsage, usageValueBuffer: *mut Byte, usageValueBufferLength: ByteCount, preparsedDataRef: HIDPreparsedDataRef, report: *mut c_void, reportLength: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HIDUsageListDifference`, from the SDK's `HID`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HIDUsageListDifference")] pub fn HIDUsageListDifference(previousUsageList: *mut HIDUsage, currentUsageList: *mut HIDUsage, breakUsageList: *mut HIDUsage, makeUsageList: *mut HIDUsage, usageListsLength: HIDUsage) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetHTMLRenderingLibVersion`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetHTMLRenderingLibVersion")] pub fn HRGetHTMLRenderingLibVersion(returnVers: *mut NumVersion) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRNewReference`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRNewReference")] pub fn HRNewReference(hrRef: *mut HRReference, rendererType: OSType, grafPtr: GrafPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRDisposeReference`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRDisposeReference")] pub fn HRDisposeReference(hrRef: HRReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRFreeMemory`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRFreeMemory")] pub fn HRFreeMemory(inBytesNeeded: Size) -> SInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRScreenConfigurationChanged`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRScreenConfigurationChanged")] pub fn HRScreenConfigurationChanged();
}

/// `HRIsHREvent`, from the SDK's `HTMLRendering`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HRIsHREvent(eventRecord: *const EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRIsHREvent")] fn HRIsHREvent(eventRecord: *const EventRecord) -> u32; }
    let __r = HRIsHREvent(eventRecord);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRSetGrafPtr`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRSetGrafPtr")] pub fn HRSetGrafPtr(hrRef: HRReference, grafPtr: GrafPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRActivate`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRActivate")] pub fn HRActivate(hrRef: HRReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRDeactivate`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRDeactivate")] pub fn HRDeactivate(hrRef: HRReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRDraw`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRDraw")] pub fn HRDraw(hrRef: HRReference, updateRgnH: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRSetRenderingRect`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRSetRenderingRect")] pub fn HRSetRenderingRect(hrRef: HRReference, renderingRect: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetRenderedImageSize`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetRenderedImageSize")] pub fn HRGetRenderedImageSize(hrRef: HRReference, renderingSize: *mut Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRScrollToLocation`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRScrollToLocation")] pub fn HRScrollToLocation(hrRef: HRReference, location: *mut Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRForceQuickdraw`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRForceQuickdraw")] pub fn HRForceQuickdraw(hrRef: HRReference, forceQuickdraw: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRSetScrollbarState`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRSetScrollbarState")] pub fn HRSetScrollbarState(hrRef: HRReference, hScrollbarState: HRScrollbarState, vScrollbarState: HRScrollbarState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRSetDrawBorder`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRSetDrawBorder")] pub fn HRSetDrawBorder(hrRef: HRReference, drawBorder: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRSetGrowboxCutout`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRSetGrowboxCutout")] pub fn HRSetGrowboxCutout(hrRef: HRReference, allowCutout: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGoToFile`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGoToFile")] pub fn HRGoToFile(hrRef: HRReference, fsspec: *const FSSpec, addToHistory: Boolean, forceRefresh: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGoToURL`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGoToURL")] pub fn HRGoToURL(hrRef: HRReference, url: *const c_char, addToHistory: Boolean, forceRefresh: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGoToAnchor`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGoToAnchor")] pub fn HRGoToAnchor(hrRef: HRReference, anchorName: *const c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGoToPtr`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGoToPtr")] pub fn HRGoToPtr(hrRef: HRReference, buffer: *mut c_char, bufferSize: UInt32, addToHistory: Boolean, forceRefresh: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetRootURL`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetRootURL")] pub fn HRGetRootURL(hrRef: HRReference, rootURLH: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetBaseURL`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetBaseURL")] pub fn HRGetBaseURL(hrRef: HRReference, baseURLH: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetHTMLURL`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetHTMLURL")] pub fn HRGetHTMLURL(hrRef: HRReference, HTMLURLH: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetTitle`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetTitle")] pub fn HRGetTitle(hrRef: HRReference, title: StringPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRGetHTMLFile`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRGetHTMLFile")] pub fn HRGetHTMLFile(hrRef: HRReference, fsspec: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRUtilCreateFullURL`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRUtilCreateFullURL")] pub fn HRUtilCreateFullURL(rootURL: *const c_char, linkURL: *const c_char, fullURLH: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRUtilGetFSSpecFromURL`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRUtilGetFSSpecFromURL")] pub fn HRUtilGetFSSpecFromURL(rootURL: *const c_char, linkURL: *const c_char, destSpec: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRUtilGetURLFromFSSpec`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRUtilGetURLFromFSSpec")] pub fn HRUtilGetURLFromFSSpec(fsspec: *const FSSpec, urlHandle: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRRegisterWasURLVisitedUPP`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRRegisterWasURLVisitedUPP")] pub fn HRRegisterWasURLVisitedUPP(inProc: HRWasURLVisitedUPP, hrRef: HRReference, inRefCon: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRUnregisterWasURLVisitedUPP`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRUnregisterWasURLVisitedUPP")] pub fn HRUnregisterWasURLVisitedUPP(hrRef: HRReference);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRRegisterNewURLUPP`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRRegisterNewURLUPP")] pub fn HRRegisterNewURLUPP(inProc: HRNewURLUPP, hrRef: HRReference, inRefCon: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRUnregisterNewURLUPP`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRUnregisterNewURLUPP")] pub fn HRUnregisterNewURLUPP(hrRef: HRReference);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRRegisterURLToFSSpecUPP`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRRegisterURLToFSSpecUPP")] pub fn HRRegisterURLToFSSpecUPP(inProc: HRURLToFSSpecUPP, hrRef: HRReference, inRefCon: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HRUnregisterURLToFSSpecUPP`, from the SDK's `HTMLRendering`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRUnregisterURLToFSSpecUPP")] pub fn HRUnregisterURLToFSSpecUPP(hrRef: HRReference);
}

/// `HMGetBalloons`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetBalloons() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetBalloons")] fn HMGetBalloons() -> u32; }
    let __r = HMGetBalloons();
    __r as Boolean
}
/// `HMGetBalloons`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetBalloons() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7003, 0xA830",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `HMSetBalloons`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMSetBalloons(flag: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMSetBalloons")] fn HMSetBalloons(flag: Boolean) -> u32; }
    let __r = HMSetBalloons(flag);
    __r as OSErr
}
/// `HMSetBalloons`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMSetBalloons(flag: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        ".short 0x303C, 0x0104, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) flag as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMIsBalloon`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMIsBalloon() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMIsBalloon")] fn HMIsBalloon() -> u32; }
    let __r = HMIsBalloon();
    __r as Boolean
}
/// `HMIsBalloon`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMIsBalloon() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7007, 0xA830",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `HMShowBalloon`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMShowBalloon(msgp: *mut HMMessageRecord, tip: Point, alternaterectp: RectPtr, tipprocptr: Ptr, proc: INTEGER, variant: INTEGER, method: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMShowBalloon")] fn HMShowBalloon(msgp: *mut HMMessageRecord, tip: Point, alternaterectp: RectPtr, tipprocptr: Ptr, proc: INTEGER, variant: INTEGER, method: INTEGER) -> u32; }
    let __r = HMShowBalloon(msgp, tip, alternaterectp, tipprocptr, proc, variant, method);
    __r as OSErr
}
/// `HMShowBalloon`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMShowBalloon(msgp: *mut HMMessageRecord, tip: Point, alternaterectp: RectPtr, tipprocptr: Ptr, proc: INTEGER, variant: INTEGER, method: INTEGER) -> OSErr {
    let __a: [u32; 7] = [msgp as usize as u32, tip as u32, alternaterectp as usize as u32, tipprocptr as usize as u32, proc as i32 as u32, variant as i32 as u32, method as i32 as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        ".short 0x303C, 0x0B01, 0xA830",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMShowMenuBalloon`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMShowMenuBalloon(item: INTEGER, menuid: INTEGER, flags: LONGINT, itemreserved: LONGINT, tip: Point, alternaterectp: RectPtr, tipproc: Ptr, proc: INTEGER, variant: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMShowMenuBalloon")] fn HMShowMenuBalloon(item: INTEGER, menuid: INTEGER, flags: LONGINT, itemreserved: LONGINT, tip: Point, alternaterectp: RectPtr, tipproc: Ptr, proc: INTEGER, variant: INTEGER) -> u32; }
    let __r = HMShowMenuBalloon(item, menuid, flags, itemreserved, tip, alternaterectp, tipproc, proc, variant);
    __r as OSErr
}
/// `HMShowMenuBalloon`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMShowMenuBalloon(item: INTEGER, menuid: INTEGER, flags: LONGINT, itemreserved: LONGINT, tip: Point, alternaterectp: RectPtr, tipproc: Ptr, proc: INTEGER, variant: INTEGER) -> OSErr {
    let __a: [u32; 9] = [item as i32 as u32, menuid as i32 as u32, flags as u32, itemreserved as u32, tip as u32, alternaterectp as usize as u32, tipproc as usize as u32, proc as i32 as u32, variant as i32 as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w (2,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        "move.w (34,%a0), -(%sp)",
        ".short 0x303C, 0x0E05, 0xA830",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMRemoveBalloon`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMRemoveBalloon() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMRemoveBalloon")] fn HMRemoveBalloon() -> u32; }
    let __r = HMRemoveBalloon();
    __r as OSErr
}
/// `HMRemoveBalloon`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMRemoveBalloon() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7002, 0xA830",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetHelpMenuHandle`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetHelpMenuHandle(mhp: *mut MenuHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetHelpMenuHandle")] fn HMGetHelpMenuHandle(mhp: *mut MenuHandle) -> u32; }
    let __r = HMGetHelpMenuHandle(mhp);
    __r as OSErr
}
/// `HMGetHelpMenuHandle`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetHelpMenuHandle(mhp: *mut MenuHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0200, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) mhp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetFont`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetFont(fontp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetFont")] fn HMGetFont(fontp: *mut INTEGER) -> u32; }
    let __r = HMGetFont(fontp);
    __r as OSErr
}
/// `HMGetFont`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetFont(fontp: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020A, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fontp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetFontSize`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetFontSize(sizep: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetFontSize")] fn HMGetFontSize(sizep: *mut INTEGER) -> u32; }
    let __r = HMGetFontSize(sizep);
    __r as OSErr
}
/// `HMGetFontSize`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetFontSize(sizep: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020B, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sizep as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMSetFont`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMSetFont(font: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMSetFont")] fn HMSetFont(font: INTEGER) -> u32; }
    let __r = HMSetFont(font);
    __r as OSErr
}
/// `HMSetFont`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMSetFont(font: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x303C, 0x0108, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) font as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMSetFontSize`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMSetFontSize(size: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMSetFontSize")] fn HMSetFontSize(size: INTEGER) -> u32; }
    let __r = HMSetFontSize(size);
    __r as OSErr
}
/// `HMSetFontSize`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMSetFontSize(size: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x303C, 0x0109, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) size as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMSetDialogResID`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMSetDialogResID(resid: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMSetDialogResID")] fn HMSetDialogResID(resid: INTEGER) -> u32; }
    let __r = HMSetDialogResID(resid);
    __r as OSErr
}
/// `HMSetDialogResID`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMSetDialogResID(resid: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x303C, 0x010C, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) resid as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetDialogResID`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetDialogResID(residp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetDialogResID")] fn HMGetDialogResID(residp: *mut INTEGER) -> u32; }
    let __r = HMGetDialogResID(residp);
    __r as OSErr
}
/// `HMGetDialogResID`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetDialogResID(residp: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0213, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) residp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMSetMenuResID`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMSetMenuResID(menuid: INTEGER, resid: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMSetMenuResID")] fn HMSetMenuResID(menuid: INTEGER, resid: INTEGER) -> u32; }
    let __r = HMSetMenuResID(menuid, resid);
    __r as OSErr
}
/// `HMSetMenuResID`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMSetMenuResID(menuid: INTEGER, resid: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x020D, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) menuid as u16,
        a1 = in(reg) resid as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetMenuResID`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetMenuResID(menuID: INTEGER, residp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetMenuResID")] fn HMGetMenuResID(menuID: INTEGER, residp: *mut INTEGER) -> u32; }
    let __r = HMGetMenuResID(menuID, residp);
    __r as OSErr
}
/// `HMGetMenuResID`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetMenuResID(menuID: INTEGER, residp: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0314, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) menuID as u16,
        a1 = in(reg) residp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMScanTemplateItems`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMScanTemplateItems(whichid: INTEGER, whicresfile: INTEGER, whictype: ResType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMScanTemplateItems")] fn HMScanTemplateItems(whichid: INTEGER, whicresfile: INTEGER, whictype: ResType) -> u32; }
    let __r = HMScanTemplateItems(whichid, whicresfile, whictype);
    __r as OSErr
}
/// `HMScanTemplateItems`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMScanTemplateItems(whichid: INTEGER, whicresfile: INTEGER, whictype: ResType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0410, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) whichid as u16,
        a1 = in(reg) whicresfile as u16,
        a2 = in(reg) whictype as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMBalloonRect`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMBalloonRect(messp: *mut HMMessageRecord, rectp: *mut Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMBalloonRect")] fn HMBalloonRect(messp: *mut HMMessageRecord, rectp: *mut Rect) -> u32; }
    let __r = HMBalloonRect(messp, rectp);
    __r as OSErr
}
/// `HMBalloonRect`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMBalloonRect(messp: *mut HMMessageRecord, rectp: *mut Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040E, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) messp as usize as u32,
        a1 = in(reg) rectp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMBalloonPict`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMBalloonPict(messp: *mut HMMessageRecord, pictp: *mut PicHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMBalloonPict")] fn HMBalloonPict(messp: *mut HMMessageRecord, pictp: *mut PicHandle) -> u32; }
    let __r = HMBalloonPict(messp, pictp);
    __r as OSErr
}
/// `HMBalloonPict`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMBalloonPict(messp: *mut HMMessageRecord, pictp: *mut PicHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040F, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) messp as usize as u32,
        a1 = in(reg) pictp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetBalloonWindow`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetBalloonWindow(windowpp: *mut WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetBalloonWindow")] fn HMGetBalloonWindow(windowpp: *mut WindowPtr) -> u32; }
    let __r = HMGetBalloonWindow(windowpp);
    __r as OSErr
}
/// `HMGetBalloonWindow`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetBalloonWindow(windowpp: *mut WindowPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0215, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) windowpp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMExtractHelpMsg`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMExtractHelpMsg(type_: ResType, resid: INTEGER, msg: INTEGER, state: INTEGER, helpmsgp: *mut HMMessageRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMExtractHelpMsg")] fn HMExtractHelpMsg(type_: ResType, resid: INTEGER, msg: INTEGER, state: INTEGER, helpmsgp: *mut HMMessageRecord) -> u32; }
    let __r = HMExtractHelpMsg(type_, resid, msg, state, helpmsgp);
    __r as OSErr
}
/// `HMExtractHelpMsg`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMExtractHelpMsg(type_: ResType, resid: INTEGER, msg: INTEGER, state: INTEGER, helpmsgp: *mut HMMessageRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0711, 0xA830",
        "move.w (%sp)+, %d0",
        a0 = in(reg) type_ as u32,
        a1 = in(reg) resid as u16,
        a2 = in(reg) msg as u16,
        a3 = in(reg) state as u16,
        a4 = in(reg) helpmsgp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HMGetIndHelpMsg`, from the SDK's `HelpMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HMGetIndHelpMsg(type_: ResType, resid: INTEGER, msg: INTEGER, state: INTEGER, options: *mut LONGINT, tip: *mut Point, altrectp: *mut Rect, theprocp: *mut INTEGER, variantp: *mut INTEGER, helpmsgp: *mut HMMessageRecord, count: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HMGetIndHelpMsg")] fn HMGetIndHelpMsg(type_: ResType, resid: INTEGER, msg: INTEGER, state: INTEGER, options: *mut LONGINT, tip: *mut Point, altrectp: *mut Rect, theprocp: *mut INTEGER, variantp: *mut INTEGER, helpmsgp: *mut HMMessageRecord, count: *mut INTEGER) -> u32; }
    let __r = HMGetIndHelpMsg(type_, resid, msg, state, options, tip, altrectp, theprocp, variantp, helpmsgp, count);
    __r as OSErr
}
/// `HMGetIndHelpMsg`, from the SDK's `HelpMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HMGetIndHelpMsg(type_: ResType, resid: INTEGER, msg: INTEGER, state: INTEGER, options: *mut LONGINT, tip: *mut Point, altrectp: *mut Rect, theprocp: *mut INTEGER, variantp: *mut INTEGER, helpmsgp: *mut HMMessageRecord, count: *mut INTEGER) -> OSErr {
    let __a: [u32; 11] = [type_ as u32, resid as i32 as u32, msg as i32 as u32, state as i32 as u32, options as usize as u32, tip as usize as u32, altrectp as usize as u32, theprocp as usize as u32, variantp as usize as u32, helpmsgp as usize as u32, count as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        ".short 0x303C, 0x1306, 0xA830",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PlotIconID`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotIconID(rect: *const Rect, align: IconAlignmentType, tranform: IconTransformType, res_id: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotIconID")] fn PlotIconID(rect: *const Rect, align: IconAlignmentType, tranform: IconTransformType, res_id: i16) -> u32; }
    let __r = PlotIconID(rect, align, tranform, res_id);
    __r as OSErr
}
/// `PlotIconID`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotIconID(rect: *const Rect, align: IconAlignmentType, tranform: IconTransformType, res_id: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0500, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) tranform as u16,
        a3 = in(reg) res_id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PlotIconMethod`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotIconMethod(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, method: IconGetterUPP, data: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotIconMethod")] fn PlotIconMethod(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, method: IconGetterUPP, data: *mut c_void) -> u32; }
    let __r = PlotIconMethod(rect, align, transform, method, data);
    __r as OSErr
}
/// `PlotIconMethod`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotIconMethod(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, method: IconGetterUPP, data: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0805, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) ::core::mem::transmute::<IconGetterUPP, u32>(method),
        a4 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PlotCIcon` (trap `0xAA1F`), from the SDK's `Iconutil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotCIcon")] pub fn PlotCIcon(rect: *const Rect, icon: CIconHandle);
}
/// `PlotCIcon` (trap `0xAA1F`), from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotCIcon(rect: *const Rect, icon: CIconHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA1F",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) icon as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PlotIcon` (trap `0xA94B`), from the SDK's `Iconutil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotIcon")] pub fn PlotIcon(rect: *const Rect, icon: Handle);
}
/// `PlotIcon` (trap `0xA94B`), from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotIcon(rect: *const Rect, icon: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA94B",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) icon as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PlotIconHandle`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotIconHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotIconHandle")] fn PlotIconHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: Handle) -> u32; }
    let __r = PlotIconHandle(rect, align, transform, icon);
    __r as OSErr
}
/// `PlotIconHandle`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotIconHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x061D, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) icon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PlotCIconHandle`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotCIconHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: CIconHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotCIconHandle")] fn PlotCIconHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: CIconHandle) -> u32; }
    let __r = PlotCIconHandle(rect, align, transform, icon);
    __r as OSErr
}
/// `PlotCIconHandle`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotCIconHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: CIconHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x061F, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) icon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PlotSICNHandle`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotSICNHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotSICNHandle")] fn PlotSICNHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: Handle) -> u32; }
    let __r = PlotSICNHandle(rect, align, transform, icon);
    __r as OSErr
}
/// `PlotSICNHandle`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotSICNHandle(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, icon: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x061E, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) icon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIcon` (trap `0xA9BB`), from the SDK's `Iconutil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIcon")] pub fn GetIcon(icon_id: i16) -> Handle;
}
/// `GetIcon` (trap `0xA9BB`), from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIcon(icon_id: i16) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9BB",
        "move.l (%sp)+, %d0",
        a0 = in(reg) icon_id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCIcon` (trap `0xAA1E`), from the SDK's `Iconutil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCIcon")] pub fn GetCIcon(icon_id: i16) -> CIconHandle;
}
/// `GetCIcon` (trap `0xAA1E`), from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCIcon(icon_id: i16) -> CIconHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xAA1E",
        "move.l (%sp)+, %d0",
        a0 = in(reg) icon_id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CIconHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeCIcon` (trap `0xAA25`), from the SDK's `Iconutil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeCIcon")] pub fn DisposeCIcon(icon: CIconHandle);
}
/// `DisposeCIcon` (trap `0xAA25`), from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeCIcon(icon: CIconHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA25",
        a0 = in(reg) icon as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconSuite(suite: *mut Handle, res_id: i16, selector: IconSelectorValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconSuite")] fn GetIconSuite(suite: *mut Handle, res_id: i16, selector: IconSelectorValue) -> u32; }
    let __r = GetIconSuite(suite, res_id, selector);
    __r as OSErr
}
/// `GetIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconSuite(suite: *mut Handle, res_id: i16, selector: IconSelectorValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0501, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suite as usize as u32,
        a1 = in(reg) res_id as u16,
        a2 = in(reg) selector as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewIconSuite(suite: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewIconSuite")] fn NewIconSuite(suite: *mut Handle) -> u32; }
    let __r = NewIconSuite(suite);
    __r as OSErr
}
/// `NewIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewIconSuite(suite: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0207, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddIconToSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddIconToSuite(icon_data: Handle, suite: Handle, type_: ResType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddIconToSuite")] fn AddIconToSuite(icon_data: Handle, suite: Handle, type_: ResType) -> u32; }
    let __r = AddIconToSuite(icon_data, suite, type_);
    __r as OSErr
}
/// `AddIconToSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddIconToSuite(icon_data: Handle, suite: Handle, type_: ResType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0608, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) icon_data as usize as u32,
        a1 = in(reg) suite as usize as u32,
        a2 = in(reg) type_ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconFromSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconFromSuite(icon_data: *mut Handle, suite: Handle, type_: ResType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconFromSuite")] fn GetIconFromSuite(icon_data: *mut Handle, suite: Handle, type_: ResType) -> u32; }
    let __r = GetIconFromSuite(icon_data, suite, type_);
    __r as OSErr
}
/// `GetIconFromSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconFromSuite(icon_data: *mut Handle, suite: Handle, type_: ResType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0609, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) icon_data as usize as u32,
        a1 = in(reg) suite as usize as u32,
        a2 = in(reg) type_ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PlotIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotIconSuite(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, suite: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotIconSuite")] fn PlotIconSuite(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, suite: Handle) -> u32; }
    let __r = PlotIconSuite(rect, align, transform, suite);
    __r as OSErr
}
/// `PlotIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotIconSuite(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, suite: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0603, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) suite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ForEachIconDo`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ForEachIconDo(suite: Handle, selector: IconSelectorValue, action: IconActionUPP, data: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ForEachIconDo")] fn ForEachIconDo(suite: Handle, selector: IconSelectorValue, action: IconActionUPP, data: *mut c_void) -> u32; }
    let __r = ForEachIconDo(suite, selector, action, data);
    __r as OSErr
}
/// `ForEachIconDo`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ForEachIconDo(suite: Handle, selector: IconSelectorValue, action: IconActionUPP, data: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x080A, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suite as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) ::core::mem::transmute::<IconActionUPP, u32>(action),
        a3 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSuiteLabel`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSuiteLabel(suite: Handle) -> i16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSuiteLabel")] fn GetSuiteLabel(suite: Handle) -> u32; }
    let __r = GetSuiteLabel(suite);
    __r as i16
}
/// `GetSuiteLabel`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSuiteLabel(suite: Handle) -> i16 {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0217, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i16
}

/// `SetSuiteLabel`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSuiteLabel(suite: Handle, label: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSuiteLabel")] fn SetSuiteLabel(suite: Handle, label: i16) -> u32; }
    let __r = SetSuiteLabel(suite, label);
    __r as OSErr
}
/// `SetSuiteLabel`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSuiteLabel(suite: Handle, label: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0316, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suite as usize as u32,
        a1 = in(reg) label as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetLabel`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetLabel(label: i16, label_color: *mut RGBColor, label_string: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetLabel")] fn GetLabel(label: i16, label_color: *mut RGBColor, label_string: *mut Byte) -> u32; }
    let __r = GetLabel(label, label_color, label_string);
    __r as OSErr
}
/// `GetLabel`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetLabel(label: i16, label_color: *mut RGBColor, label_string: *mut Byte) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x050B, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) label as u16,
        a1 = in(reg) label_color as usize as u32,
        a2 = in(reg) label_string as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeIconSuite(suite: Handle, dispose_data_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeIconSuite")] fn DisposeIconSuite(suite: Handle, dispose_data_p: Boolean) -> u32; }
    let __r = DisposeIconSuite(suite, dispose_data_p);
    __r as OSErr
}
/// `DisposeIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeIconSuite(suite: Handle, dispose_data_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x303C, 0x0302, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) suite as usize as u32,
        a1 = in(reg_data) dispose_data_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IconSuiteToRgn`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconSuiteToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconSuiteToRgn")] fn IconSuiteToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> u32; }
    let __r = IconSuiteToRgn(rgn, rect, align, suite);
    __r as OSErr
}
/// `IconSuiteToRgn`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconSuiteToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0714, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rgn as usize as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) suite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IconIDToRgn`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconIDToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconIDToRgn")] fn IconIDToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> u32; }
    let __r = IconIDToRgn(rgn, rect, align, icon_id);
    __r as OSErr
}
/// `IconIDToRgn`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconIDToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0613, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rgn as usize as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) icon_id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IconMethodToRgn`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconMethodToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconMethodToRgn")] fn IconMethodToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> u32; }
    let __r = IconMethodToRgn(rgn, rect, align, method, data);
    __r as OSErr
}
/// `IconMethodToRgn`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconMethodToRgn(rgn: RgnHandle, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0915, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rgn as usize as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) ::core::mem::transmute::<IconGetterUPP, u32>(method),
        a4 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PtInIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInIconSuite(test_pt: Point, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInIconSuite")] fn PtInIconSuite(test_pt: Point, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> u32; }
    let __r = PtInIconSuite(test_pt, rect, align, suite);
    __r as Boolean
}
/// `PtInIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInIconSuite(test_pt: Point, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x070E, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) test_pt as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) suite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PtInIconID`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInIconID(test_pt: Point, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInIconID")] fn PtInIconID(test_pt: Point, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> u32; }
    let __r = PtInIconID(test_pt, rect, align, icon_id);
    __r as Boolean
}
/// `PtInIconID`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInIconID(test_pt: Point, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x060D, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) test_pt as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) icon_id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PtInIconMethod`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInIconMethod(test_pt: Point, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInIconMethod")] fn PtInIconMethod(test_pt: Point, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> u32; }
    let __r = PtInIconMethod(test_pt, rect, align, method, data);
    __r as Boolean
}
/// `PtInIconMethod`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInIconMethod(test_pt: Point, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x090F, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) test_pt as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) ::core::mem::transmute::<IconGetterUPP, u32>(method),
        a4 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `RectInIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RectInIconSuite(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectInIconSuite")] fn RectInIconSuite(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> u32; }
    let __r = RectInIconSuite(test_rect, rect, align, suite);
    __r as Boolean
}
/// `RectInIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectInIconSuite(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, suite: Handle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0711, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) test_rect as usize as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) suite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `RectInIconID`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RectInIconID(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectInIconID")] fn RectInIconID(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> u32; }
    let __r = RectInIconID(test_rect, rect, align, icon_id);
    __r as Boolean
}
/// `RectInIconID`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectInIconID(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, icon_id: i16) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0610, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) test_rect as usize as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) icon_id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `RectInIconMethod`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RectInIconMethod(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectInIconMethod")] fn RectInIconMethod(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> u32; }
    let __r = RectInIconMethod(test_rect, rect, align, method, data);
    __r as Boolean
}
/// `RectInIconMethod`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectInIconMethod(test_rect: *const Rect, rect: *const Rect, align: IconAlignmentType, method: IconGetterUPP, data: *mut c_void) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0912, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) test_rect as usize as u32,
        a1 = in(reg) rect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) ::core::mem::transmute::<IconGetterUPP, u32>(method),
        a4 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `MakeIconCache`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeIconCache(cache: *mut Handle, make_icon: IconGetterUPP, data: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeIconCache")] fn MakeIconCache(cache: *mut Handle, make_icon: IconGetterUPP, data: *mut c_void) -> u32; }
    let __r = MakeIconCache(cache, make_icon, data);
    __r as OSErr
}
/// `MakeIconCache`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeIconCache(cache: *mut Handle, make_icon: IconGetterUPP, data: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0604, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cache as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<IconGetterUPP, u32>(make_icon),
        a2 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `LoadIconCache`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LoadIconCache(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, cache: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LoadIconCache")] fn LoadIconCache(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, cache: Handle) -> u32; }
    let __r = LoadIconCache(rect, align, transform, cache);
    __r as OSErr
}
/// `LoadIconCache`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoadIconCache(rect: *const Rect, align: IconAlignmentType, transform: IconTransformType, cache: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0606, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) cache as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconCacheData`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconCacheData(cache: Handle, data: *mut *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconCacheData")] fn GetIconCacheData(cache: Handle, data: *mut *mut c_void) -> u32; }
    let __r = GetIconCacheData(cache, data);
    __r as OSErr
}
/// `GetIconCacheData`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconCacheData(cache: Handle, data: *mut *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0419, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cache as usize as u32,
        a1 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetIconCacheData`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetIconCacheData(cache: Handle, data: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIconCacheData")] fn SetIconCacheData(cache: Handle, data: *mut c_void) -> u32; }
    let __r = SetIconCacheData(cache, data);
    __r as OSErr
}
/// `SetIconCacheData`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIconCacheData(cache: Handle, data: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x041A, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cache as usize as u32,
        a1 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconCacheProc`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconCacheProc(cache: Handle, proc: *mut IconGetterUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconCacheProc")] fn GetIconCacheProc(cache: Handle, proc: *mut IconGetterUPP) -> u32; }
    let __r = GetIconCacheProc(cache, proc);
    __r as OSErr
}
/// `GetIconCacheProc`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconCacheProc(cache: Handle, proc: *mut IconGetterUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x041B, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cache as usize as u32,
        a1 = in(reg) proc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetIconCacheProc`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetIconCacheProc(cache: Handle, proc: IconGetterUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIconCacheProc")] fn SetIconCacheProc(cache: Handle, proc: IconGetterUPP) -> u32; }
    let __r = SetIconCacheProc(cache, proc);
    __r as OSErr
}
/// `SetIconCacheProc`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIconCacheProc(cache: Handle, proc: IconGetterUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x041C, 0xABC9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cache as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<IconGetterUPP, u32>(proc),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IconRefToIconFamily`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconRefToIconFamily(theIconRef: IconRef, whichIcons: IconSelectorValue, iconFamily: *mut IconFamilyHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconRefToIconFamily")] fn IconRefToIconFamily(theIconRef: IconRef, whichIcons: IconSelectorValue, iconFamily: *mut IconFamilyHandle) -> u32; }
    let __r = IconRefToIconFamily(theIconRef, whichIcons, iconFamily);
    __r as OSErr
}
/// `IconRefToIconFamily`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconRefToIconFamily(theIconRef: IconRef, whichIcons: IconSelectorValue, iconFamily: *mut IconFamilyHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7024, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        a1 = in(reg) whichIcons as u32,
        a2 = in(reg) iconFamily as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IconFamilyToIconSuite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconFamilyToIconSuite(iconFamily: IconFamilyHandle, whichIcons: IconSelectorValue, iconSuite: *mut IconSuiteRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconFamilyToIconSuite")] fn IconFamilyToIconSuite(iconFamily: IconFamilyHandle, whichIcons: IconSelectorValue, iconSuite: *mut IconSuiteRef) -> u32; }
    let __r = IconFamilyToIconSuite(iconFamily, whichIcons, iconSuite);
    __r as OSErr
}
/// `IconFamilyToIconSuite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconFamilyToIconSuite(iconFamily: IconFamilyHandle, whichIcons: IconSelectorValue, iconSuite: *mut IconSuiteRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7025, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconFamily as usize as u32,
        a1 = in(reg) whichIcons as u32,
        a2 = in(reg) iconSuite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IconSuiteToIconFamily`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconSuiteToIconFamily(iconSuite: IconSuiteRef, whichIcons: IconSelectorValue, iconFamily: *mut IconFamilyHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconSuiteToIconFamily")] fn IconSuiteToIconFamily(iconSuite: IconSuiteRef, whichIcons: IconSelectorValue, iconFamily: *mut IconFamilyHandle) -> u32; }
    let __r = IconSuiteToIconFamily(iconSuite, whichIcons, iconFamily);
    __r as OSErr
}
/// `IconSuiteToIconFamily`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconSuiteToIconFamily(iconSuite: IconSuiteRef, whichIcons: IconSelectorValue, iconFamily: *mut IconFamilyHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7026, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconSuite as usize as u32,
        a1 = in(reg) whichIcons as u32,
        a2 = in(reg) iconFamily as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetIconFamilyData`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetIconFamilyData(iconFamily: IconFamilyHandle, iconType: OSType, h: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIconFamilyData")] fn SetIconFamilyData(iconFamily: IconFamilyHandle, iconType: OSType, h: Handle) -> u32; }
    let __r = SetIconFamilyData(iconFamily, iconType, h);
    __r as OSErr
}
/// `SetIconFamilyData`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIconFamilyData(iconFamily: IconFamilyHandle, iconType: OSType, h: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7030, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconFamily as usize as u32,
        a1 = in(reg) iconType as u32,
        a2 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconFamilyData`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconFamilyData(iconFamily: IconFamilyHandle, iconType: OSType, h: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconFamilyData")] fn GetIconFamilyData(iconFamily: IconFamilyHandle, iconType: OSType, h: Handle) -> u32; }
    let __r = GetIconFamilyData(iconFamily, iconType, h);
    __r as OSErr
}
/// `GetIconFamilyData`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconFamilyData(iconFamily: IconFamilyHandle, iconType: OSType, h: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7031, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconFamily as usize as u32,
        a1 = in(reg) iconType as u32,
        a2 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconRefOwners`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconRefOwners(theIconRef: IconRef, owners: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconRefOwners")] fn GetIconRefOwners(theIconRef: IconRef, owners: *mut UInt16) -> u32; }
    let __r = GetIconRefOwners(theIconRef, owners);
    __r as OSErr
}
/// `GetIconRefOwners`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconRefOwners(theIconRef: IconRef, owners: *mut UInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700B, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        a1 = in(reg) owners as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AcquireIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AcquireIconRef(theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AcquireIconRef")] fn AcquireIconRef(theIconRef: IconRef) -> u32; }
    let __r = AcquireIconRef(theIconRef);
    __r as OSErr
}
/// `AcquireIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AcquireIconRef(theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7027, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReleaseIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReleaseIconRef(theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReleaseIconRef")] fn ReleaseIconRef(theIconRef: IconRef) -> u32; }
    let __r = ReleaseIconRef(theIconRef);
    __r as OSErr
}
/// `ReleaseIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReleaseIconRef(theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7028, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconRefFromFile`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconRefFromFile(theFile: *const FSSpec, theIconRef: *mut IconRef, theLabel: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconRefFromFile")] fn GetIconRefFromFile(theFile: *const FSSpec, theIconRef: *mut IconRef, theLabel: *mut SInt16) -> u32; }
    let __r = GetIconRefFromFile(theFile, theIconRef, theLabel);
    __r as OSErr
}
/// `GetIconRefFromFile`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconRefFromFile(theFile: *const FSSpec, theIconRef: *mut IconRef, theLabel: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7002, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theFile as usize as u32,
        a1 = in(reg) theIconRef as usize as u32,
        a2 = in(reg) theLabel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconRef(vRefNum: SInt16, creator: OSType, iconType: OSType, theIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconRef")] fn GetIconRef(vRefNum: SInt16, creator: OSType, iconType: OSType, theIconRef: *mut IconRef) -> u32; }
    let __r = GetIconRef(vRefNum, creator, iconType, theIconRef);
    __r as OSErr
}
/// `GetIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconRef(vRefNum: SInt16, creator: OSType, iconType: OSType, theIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7021, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) creator as u32,
        a2 = in(reg) iconType as u32,
        a3 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconRefFromFolder`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconRefFromFolder(vRefNum: SInt16, parentFolderID: SInt32, folderID: SInt32, attributes: SInt8, accessPrivileges: SInt8, theIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconRefFromFolder")] fn GetIconRefFromFolder(vRefNum: SInt16, parentFolderID: SInt32, folderID: SInt32, attributes: SInt8, accessPrivileges: SInt8, theIconRef: *mut IconRef) -> u32; }
    let __r = GetIconRefFromFolder(vRefNum, parentFolderID, folderID, attributes, accessPrivileges, theIconRef);
    __r as OSErr
}
/// `GetIconRefFromFolder`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconRefFromFolder(vRefNum: SInt16, parentFolderID: SInt32, folderID: SInt32, attributes: SInt8, accessPrivileges: SInt8, theIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7022, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) parentFolderID as u32,
        a2 = in(reg) folderID as u32,
        a3 = in(reg_data) attributes as u8,
        a4 = in(reg_data) accessPrivileges as u8,
        a5 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RegisterIconRefFromIconFamily`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RegisterIconRefFromIconFamily(creator: OSType, iconType: OSType, iconFamily: IconFamilyHandle, theIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterIconRefFromIconFamily")] fn RegisterIconRefFromIconFamily(creator: OSType, iconType: OSType, iconFamily: IconFamilyHandle, theIconRef: *mut IconRef) -> u32; }
    let __r = RegisterIconRefFromIconFamily(creator, iconType, iconFamily, theIconRef);
    __r as OSErr
}
/// `RegisterIconRefFromIconFamily`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterIconRefFromIconFamily(creator: OSType, iconType: OSType, iconFamily: IconFamilyHandle, theIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x701C, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) creator as u32,
        a1 = in(reg) iconType as u32,
        a2 = in(reg) iconFamily as usize as u32,
        a3 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RegisterIconRefFromResource`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RegisterIconRefFromResource(creator: OSType, iconType: OSType, resourceFile: *const FSSpec, resourceID: SInt16, theIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterIconRefFromResource")] fn RegisterIconRefFromResource(creator: OSType, iconType: OSType, resourceFile: *const FSSpec, resourceID: SInt16, theIconRef: *mut IconRef) -> u32; }
    let __r = RegisterIconRefFromResource(creator, iconType, resourceFile, resourceID, theIconRef);
    __r as OSErr
}
/// `RegisterIconRefFromResource`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterIconRefFromResource(creator: OSType, iconType: OSType, resourceFile: *const FSSpec, resourceID: SInt16, theIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7023, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) creator as u32,
        a1 = in(reg) iconType as u32,
        a2 = in(reg) resourceFile as usize as u32,
        a3 = in(reg) resourceID as u16,
        a4 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UnregisterIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnregisterIconRef(creator: OSType, iconType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnregisterIconRef")] fn UnregisterIconRef(creator: OSType, iconType: OSType) -> u32; }
    let __r = UnregisterIconRef(creator, iconType);
    __r as OSErr
}
/// `UnregisterIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnregisterIconRef(creator: OSType, iconType: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7008, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) creator as u32,
        a1 = in(reg) iconType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UpdateIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateIconRef(theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateIconRef")] fn UpdateIconRef(theIconRef: IconRef) -> u32; }
    let __r = UpdateIconRef(theIconRef);
    __r as OSErr
}
/// `UpdateIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateIconRef(theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7009, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OverrideIconRefFromResource`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OverrideIconRefFromResource(theIconRef: IconRef, resourceFile: *const FSSpec, resourceID: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OverrideIconRefFromResource")] fn OverrideIconRefFromResource(theIconRef: IconRef, resourceFile: *const FSSpec, resourceID: SInt16) -> u32; }
    let __r = OverrideIconRefFromResource(theIconRef, resourceFile, resourceID);
    __r as OSErr
}
/// `OverrideIconRefFromResource`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OverrideIconRefFromResource(theIconRef: IconRef, resourceFile: *const FSSpec, resourceID: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x702A, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        a1 = in(reg) resourceFile as usize as u32,
        a2 = in(reg) resourceID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OverrideIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OverrideIconRef(oldIconRef: IconRef, newIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OverrideIconRef")] fn OverrideIconRef(oldIconRef: IconRef, newIconRef: IconRef) -> u32; }
    let __r = OverrideIconRef(oldIconRef, newIconRef);
    __r as OSErr
}
/// `OverrideIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OverrideIconRef(oldIconRef: IconRef, newIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x702B, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) oldIconRef as usize as u32,
        a1 = in(reg) newIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveIconRefOverride`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveIconRefOverride(theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveIconRefOverride")] fn RemoveIconRefOverride(theIconRef: IconRef) -> u32; }
    let __r = RemoveIconRefOverride(theIconRef);
    __r as OSErr
}
/// `RemoveIconRefOverride`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveIconRefOverride(theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701E, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompositeIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompositeIconRef(backgroundIconRef: IconRef, foregroundIconRef: IconRef, compositeIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompositeIconRef")] fn CompositeIconRef(backgroundIconRef: IconRef, foregroundIconRef: IconRef, compositeIconRef: *mut IconRef) -> u32; }
    let __r = CompositeIconRef(backgroundIconRef, foregroundIconRef, compositeIconRef);
    __r as OSErr
}
/// `CompositeIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompositeIconRef(backgroundIconRef: IconRef, foregroundIconRef: IconRef, compositeIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7014, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) backgroundIconRef as usize as u32,
        a1 = in(reg) foregroundIconRef as usize as u32,
        a2 = in(reg) compositeIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsIconRefComposite`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsIconRefComposite(compositeIconRef: IconRef, backgroundIconRef: *mut IconRef, foregroundIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsIconRefComposite")] fn IsIconRefComposite(compositeIconRef: IconRef, backgroundIconRef: *mut IconRef, foregroundIconRef: *mut IconRef) -> u32; }
    let __r = IsIconRefComposite(compositeIconRef, backgroundIconRef, foregroundIconRef);
    __r as OSErr
}
/// `IsIconRefComposite`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsIconRefComposite(compositeIconRef: IconRef, backgroundIconRef: *mut IconRef, foregroundIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701A, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) compositeIconRef as usize as u32,
        a1 = in(reg) backgroundIconRef as usize as u32,
        a2 = in(reg) foregroundIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsValidIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsValidIconRef(theIconRef: IconRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsValidIconRef")] fn IsValidIconRef(theIconRef: IconRef) -> u32; }
    let __r = IsValidIconRef(theIconRef);
    __r as Boolean
}
/// `IsValidIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsValidIconRef(theIconRef: IconRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7032, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PlotIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PlotIconRef(theRect: *const Rect, align: IconAlignmentType, transform: IconTransformType, theIconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlotIconRef")] fn PlotIconRef(theRect: *const Rect, align: IconAlignmentType, transform: IconTransformType, theIconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> u32; }
    let __r = PlotIconRef(theRect, align, transform, theIconServicesUsageFlags, theIconRef);
    __r as OSErr
}
/// `PlotIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlotIconRef(theRect: *const Rect, align: IconAlignmentType, transform: IconTransformType, theIconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x700E, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theRect as usize as u32,
        a1 = in(reg) align as u16,
        a2 = in(reg) transform as u16,
        a3 = in(reg) theIconServicesUsageFlags as u32,
        a4 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PtInIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInIconRef(testPt: *const Point, iconRect: *const Rect, align: IconAlignmentType, theIconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInIconRef")] fn PtInIconRef(testPt: *const Point, iconRect: *const Rect, align: IconAlignmentType, theIconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> u32; }
    let __r = PtInIconRef(testPt, iconRect, align, theIconServicesUsageFlags, theIconRef);
    __r as Boolean
}
/// `PtInIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInIconRef(testPt: *const Point, iconRect: *const Rect, align: IconAlignmentType, theIconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x700F, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) testPt as usize as u32,
        a1 = in(reg) iconRect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) theIconServicesUsageFlags as u32,
        a4 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `RectInIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RectInIconRef(testRect: *const Rect, iconRect: *const Rect, align: IconAlignmentType, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectInIconRef")] fn RectInIconRef(testRect: *const Rect, iconRect: *const Rect, align: IconAlignmentType, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> u32; }
    let __r = RectInIconRef(testRect, iconRect, align, iconServicesUsageFlags, theIconRef);
    __r as Boolean
}
/// `RectInIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectInIconRef(testRect: *const Rect, iconRect: *const Rect, align: IconAlignmentType, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7010, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) testRect as usize as u32,
        a1 = in(reg) iconRect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) iconServicesUsageFlags as u32,
        a4 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `IconRefToRgn`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IconRefToRgn(theRgn: RgnHandle, iconRect: *const Rect, align: IconAlignmentType, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconRefToRgn")] fn IconRefToRgn(theRgn: RgnHandle, iconRect: *const Rect, align: IconAlignmentType, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> u32; }
    let __r = IconRefToRgn(theRgn, iconRect, align, iconServicesUsageFlags, theIconRef);
    __r as OSErr
}
/// `IconRefToRgn`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IconRefToRgn(theRgn: RgnHandle, iconRect: *const Rect, align: IconAlignmentType, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7011, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theRgn as usize as u32,
        a1 = in(reg) iconRect as usize as u32,
        a2 = in(reg) align as u16,
        a3 = in(reg) iconServicesUsageFlags as u32,
        a4 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIconSizesFromIconRef`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIconSizesFromIconRef(iconSelectorInput: IconSelectorValue, iconSelectorOutputPtr: *mut IconSelectorValue, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconSizesFromIconRef")] fn GetIconSizesFromIconRef(iconSelectorInput: IconSelectorValue, iconSelectorOutputPtr: *mut IconSelectorValue, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> u32; }
    let __r = GetIconSizesFromIconRef(iconSelectorInput, iconSelectorOutputPtr, iconServicesUsageFlags, theIconRef);
    __r as OSErr
}
/// `GetIconSizesFromIconRef`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconSizesFromIconRef(iconSelectorInput: IconSelectorValue, iconSelectorOutputPtr: *mut IconSelectorValue, iconServicesUsageFlags: IconServicesUsageFlags, theIconRef: IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7012, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconSelectorInput as u32,
        a1 = in(reg) iconSelectorOutputPtr as usize as u32,
        a2 = in(reg) iconServicesUsageFlags as u32,
        a3 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FlushIconRefs`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlushIconRefs(creator: OSType, iconType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushIconRefs")] fn FlushIconRefs(creator: OSType, iconType: OSType) -> u32; }
    let __r = FlushIconRefs(creator, iconType);
    __r as OSErr
}
/// `FlushIconRefs`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushIconRefs(creator: OSType, iconType: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7029, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) creator as u32,
        a1 = in(reg) iconType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FlushIconRefsByVolume`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlushIconRefsByVolume(vRefNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushIconRefsByVolume")] fn FlushIconRefsByVolume(vRefNum: SInt16) -> u32; }
    let __r = FlushIconRefsByVolume(vRefNum);
    __r as OSErr
}
/// `FlushIconRefsByVolume`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushIconRefsByVolume(vRefNum: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7018, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCustomIconsEnabled`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCustomIconsEnabled(vRefNum: SInt16, enableCustomIcons: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCustomIconsEnabled")] fn SetCustomIconsEnabled(vRefNum: SInt16, enableCustomIcons: Boolean) -> u32; }
    let __r = SetCustomIconsEnabled(vRefNum, enableCustomIcons);
    __r as OSErr
}
/// `SetCustomIconsEnabled`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCustomIconsEnabled(vRefNum: SInt16, enableCustomIcons: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x701F, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg_data) enableCustomIcons as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCustomIconsEnabled`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCustomIconsEnabled(vRefNum: SInt16, customIconsEnabled: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCustomIconsEnabled")] fn GetCustomIconsEnabled(vRefNum: SInt16, customIconsEnabled: *mut Boolean) -> u32; }
    let __r = GetCustomIconsEnabled(vRefNum, customIconsEnabled);
    __r as OSErr
}
/// `GetCustomIconsEnabled`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCustomIconsEnabled(vRefNum: SInt16, customIconsEnabled: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7020, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) customIconsEnabled as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsIconRefMaskEmpty`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsIconRefMaskEmpty(iconRef: IconRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsIconRefMaskEmpty")] fn IsIconRefMaskEmpty(iconRef: IconRef) -> u32; }
    let __r = IsIconRefMaskEmpty(iconRef);
    __r as Boolean
}
/// `IsIconRefMaskEmpty`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsIconRefMaskEmpty(iconRef: IconRef) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7033, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIconRefVariant`, from the SDK's `Iconutil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIconRefVariant")] pub fn GetIconRefVariant(inIconRef: IconRef, inVariant: OSType, outTransform: *mut IconTransformType) -> IconRef;
}
/// `GetIconRefVariant`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIconRefVariant(inIconRef: IconRef, inVariant: OSType, outTransform: *mut IconTransformType) -> IconRef {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7034, 0xAA75",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inIconRef as usize as u32,
        a1 = in(reg) inVariant as u32,
        a2 = in(reg) outTransform as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as IconRef
}

/// `RegisterIconRefFromIconFile`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RegisterIconRefFromIconFile(creator: OSType, iconType: OSType, iconFile: *const FSSpec, theIconRef: *mut IconRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterIconRefFromIconFile")] fn RegisterIconRefFromIconFile(creator: OSType, iconType: OSType, iconFile: *const FSSpec, theIconRef: *mut IconRef) -> u32; }
    let __r = RegisterIconRefFromIconFile(creator, iconType, iconFile, theIconRef);
    __r as OSErr
}
/// `RegisterIconRefFromIconFile`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterIconRefFromIconFile(creator: OSType, iconType: OSType, iconFile: *const FSSpec, theIconRef: *mut IconRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7035, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) creator as u32,
        a1 = in(reg) iconType as u32,
        a2 = in(reg) iconFile as usize as u32,
        a3 = in(reg) theIconRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReadIconFile`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReadIconFile(iconFile: *const FSSpec, iconFamily: *mut IconFamilyHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReadIconFile")] fn ReadIconFile(iconFile: *const FSSpec, iconFamily: *mut IconFamilyHandle) -> u32; }
    let __r = ReadIconFile(iconFile, iconFamily);
    __r as OSErr
}
