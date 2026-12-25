#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateWindowFromCollection`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateWindowFromCollection")] pub fn CreateWindowFromCollection(collection: Collection, outWindow: *mut WindowRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowOwnerCount`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowOwnerCount")] pub fn GetWindowOwnerCount(window: WindowRef, outCount: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloneWindow`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloneWindow")] pub fn CloneWindow(window: WindowRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowClass`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowClass")] pub fn GetWindowClass(window: WindowRef, outClass: *mut WindowClass) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowAttributes`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowAttributes")] pub fn GetWindowAttributes(window: WindowRef, outAttributes: *mut WindowAttributes) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowContentColor`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowContentColor")] pub fn SetWindowContentColor(window: WindowRef, color: *const RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowContentColor`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowContentColor")] pub fn GetWindowContentColor(window: WindowRef, color: *mut RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowContentPattern`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowContentPattern")] pub fn GetWindowContentPattern(window: WindowRef, outPixPat: PixPatHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowContentPattern`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowContentPattern")] pub fn SetWindowContentPattern(window: WindowRef, pixPat: PixPatHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvalWindowRgn`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalWindowRgn")] pub fn InvalWindowRgn(window: WindowRef, region: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ValidWindowRgn`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ValidWindowRgn")] pub fn ValidWindowRgn(window: WindowRef, region: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ValidWindowRect`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ValidWindowRect")] pub fn ValidWindowRect(window: WindowRef, bounds: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowProxyFSSpec`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowProxyFSSpec")] pub fn SetWindowProxyFSSpec(window: WindowRef, inFile: *const FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowProxyFSSpec`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowProxyFSSpec")] pub fn GetWindowProxyFSSpec(window: WindowRef, outFile: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowProxyAlias`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowProxyAlias")] pub fn SetWindowProxyAlias(window: WindowRef, alias: AliasHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowProxyAlias`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowProxyAlias")] pub fn GetWindowProxyAlias(window: WindowRef, alias: *mut AliasHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowProxyCreatorAndType`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowProxyCreatorAndType")] pub fn SetWindowProxyCreatorAndType(window: WindowRef, fileCreator: OSType, fileType: OSType, vRefNum: SInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowProxyIcon`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowProxyIcon")] pub fn GetWindowProxyIcon(window: WindowRef, outIcon: *mut IconRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowProxyIcon`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowProxyIcon")] pub fn SetWindowProxyIcon(window: WindowRef, icon: IconRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveWindowProxy`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveWindowProxy")] pub fn RemoveWindowProxy(window: WindowRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TrackWindowProxyDrag`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackWindowProxyDrag")] pub fn TrackWindowProxyDrag(window: WindowRef, startPt: Point) -> OSStatus;
}

/// `IsWindowModified`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsWindowModified(window: WindowRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsWindowModified")] fn IsWindowModified(window: WindowRef) -> u32; }
    let __r = IsWindowModified(window);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowModified`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowModified")] pub fn SetWindowModified(window: WindowRef, modified: Boolean) -> OSStatus;
}

/// `IsWindowPathSelectClick`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsWindowPathSelectClick(window: WindowRef, event: *const EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsWindowPathSelectClick")] fn IsWindowPathSelectClick(window: WindowRef, event: *const EventRecord) -> u32; }
    let __r = IsWindowPathSelectClick(window, event);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WindowPathSelect`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WindowPathSelect")] pub fn WindowPathSelect(window: WindowRef, menu: MenuHandle, outMenuResult: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HiliteWindowFrameForDrag`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HiliteWindowFrameForDrag")] pub fn HiliteWindowFrameForDrag(window: WindowRef, hilited: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TransitionWindow`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransitionWindow")] pub fn TransitionWindow(window: WindowRef, effect: WindowTransitionEffect, action: WindowTransitionAction, rect: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveWindowStructure`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveWindowStructure")] pub fn MoveWindowStructure(window: WindowRef, hGlobal: INTEGER, vGlobal: INTEGER) -> OSStatus;
}

/// `IsWindowInStandardState`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsWindowInStandardState(window: WindowRef, idealSize: *mut Point, idealStandardState: *mut Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsWindowInStandardState")] fn IsWindowInStandardState(window: WindowRef, idealSize: *mut Point, idealStandardState: *mut Rect) -> u32; }
    let __r = IsWindowInStandardState(window, idealSize, idealStandardState);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ZoomWindowIdeal`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ZoomWindowIdeal")] pub fn ZoomWindowIdeal(window: WindowRef, partCode: SInt16, ioIdealSize: *mut Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowIdealUserState`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowIdealUserState")] pub fn GetWindowIdealUserState(window: WindowRef, userState: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowIdealUserState`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowIdealUserState")] pub fn SetWindowIdealUserState(window: WindowRef, userState: *mut Rect) -> OSStatus;
}

/// `ResizeWindow`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ResizeWindow(window: WindowRef, startPoint: Point, sizeConstraints: *const Rect, newContentRect: *mut Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResizeWindow")] fn ResizeWindow(window: WindowRef, startPoint: Point, sizeConstraints: *const Rect, newContentRect: *mut Rect) -> u32; }
    let __r = ResizeWindow(window, startPoint, sizeConstraints, newContentRect);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowBounds`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowBounds")] pub fn GetWindowBounds(window: WindowRef, regionCode: WindowRegionCode, globalBounds: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowBounds`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowBounds")] pub fn SetWindowBounds(window: WindowRef, regionCode: WindowRegionCode, globalBounds: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RepositionWindow`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RepositionWindow")] pub fn RepositionWindow(window: WindowRef, parentWindow: WindowRef, method: WindowPositionMethod) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowProperty`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowProperty")] pub fn GetWindowProperty(window: WindowRef, propertyCreator: PropertyCreator, propertyTag: PropertyTag, bufferSize: UInt32, actualSize: *mut UInt32, propertyBuffer: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowPropertySize`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowPropertySize")] pub fn GetWindowPropertySize(window: WindowRef, creator: PropertyCreator, tag: PropertyTag, size: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWindowProperty`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWindowProperty")] pub fn SetWindowProperty(window: WindowRef, propertyCreator: PropertyCreator, propertyTag: PropertyTag, propertySize: UInt32, propertyBuffer: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveWindowProperty`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveWindowProperty")] pub fn RemoveWindowProperty(window: WindowRef, propertyCreator: PropertyCreator, propertyTag: PropertyTag) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitFloatingWindows`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitFloatingWindows")] pub fn InitFloatingWindows() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowFloatingWindows`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowFloatingWindows")] pub fn ShowFloatingWindows() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HideFloatingWindows`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideFloatingWindows")] pub fn HideFloatingWindows() -> OSStatus;
}

/// `AreFloatingWindowsVisible`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AreFloatingWindowsVisible() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AreFloatingWindowsVisible")] fn AreFloatingWindowsVisible() -> u32; }
    let __r = AreFloatingWindowsVisible();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FrontNonFloatingWindow`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FrontNonFloatingWindow")] pub fn FrontNonFloatingWindow() -> WindowRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowStructureWidths`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowStructureWidths")] pub fn GetWindowStructureWidths(inWindow: WindowRef, outRect: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWindowWidgetHilite`, from the SDK's `WindowMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWindowWidgetHilite")] pub fn GetWindowWidgetHilite(inWindow: WindowRef, outHilite: *mut WindowDefPartCode) -> OSStatus;
}

/// `IsValidWindowPtr`, from the SDK's `WindowMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsValidWindowPtr(possibleWindow: WindowRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsValidWindowPtr")] fn IsValidWindowPtr(possibleWindow: WindowRef) -> u32; }
    let __r = IsValidWindowPtr(possibleWindow);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetBLASParamErrorProc`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetBLASParamErrorProc")] pub fn SetBLASParamErrorProc(ErrorProc: BLASParamErrorProc);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_sdot`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_sdot")] pub fn cblas_sdot(N: i32, X: *const f32, incX: i32, Y: *const f32, incY: i32) -> f32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_snrm2`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_snrm2")] pub fn cblas_snrm2(N: i32, X: *const f32, incX: i32) -> f32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_sasum`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_sasum")] pub fn cblas_sasum(N: i32, X: *const f32, incX: i32) -> f32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_isamax`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_isamax")] pub fn cblas_isamax(N: i32, X: *const f32, incX: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_sswap`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_sswap")] pub fn cblas_sswap(N: i32, X: *mut f32, incX: i32, Y: *mut f32, incY: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_scopy`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_scopy")] pub fn cblas_scopy(N: i32, X: *const f32, incX: i32, Y: *mut f32, incY: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_saxpy`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_saxpy")] pub fn cblas_saxpy(N: i32, alpha: f32, X: *const f32, incX: i32, Y: *mut f32, incY: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_srot`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_srot")] pub fn cblas_srot(N: i32, X: *mut f32, incX: i32, Y: *mut f32, incY: i32, c: f32, s: f32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `cblas_sscal`, from the SDK's `vBLAS`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_cblas_sscal")] pub fn cblas_sscal(N: i32, alpha: f32, X: *mut f32, incX: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `conv`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_conv")] pub fn conv(A: *const f32, IA: vDSP_Stride, F: *const f32, IF: vDSP_Stride, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length, P: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `create_fftsetup`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_create_fftsetup")] pub fn create_fftsetup(Log2n: vDSP_Length, Radix: FFTRadix) -> FFTSetup;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ctoz`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ctoz")] pub fn ctoz(C: *const DSPComplex, IC: vDSP_Stride, Z: *const DSPSplitComplex, IZ: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `destroy_fftsetup`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_destroy_fftsetup")] pub fn destroy_fftsetup(setup: FFTSetup);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `dotpr`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_dotpr")] pub fn dotpr(A: *const f32, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *mut f32, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zip`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zip")] pub fn fft2d_zip(Setup: FFTSetup, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zipt`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zipt")] pub fn fft2d_zipt(Setup: FFTSetup, C: *const DSPSplitComplex, IC1: vDSP_Stride, IC0: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zop`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zop")] pub fn fft2d_zop(Setup: FFTSetup, A: *const DSPSplitComplex, IA0: vDSP_Stride, IA1: vDSP_Stride, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zopt`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zopt")] pub fn fft2d_zopt(Setup: FFTSetup, A: *const DSPSplitComplex, IA0: vDSP_Stride, IA1: vDSP_Stride, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zrip`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zrip")] pub fn fft2d_zrip(Setup: FFTSetup, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zript`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zript")] pub fn fft2d_zript(Setup: FFTSetup, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zrop`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zrop")] pub fn fft2d_zrop(Setup: FFTSetup, A: *const DSPSplitComplex, IA0: vDSP_Stride, IA1: vDSP_Stride, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft2d_zropt`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft2d_zropt")] pub fn fft2d_zropt(Setup: FFTSetup, A: *const DSPSplitComplex, IA0: vDSP_Stride, IA1: vDSP_Stride, C: *const DSPSplitComplex, IC0: vDSP_Stride, IC1: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N0: vDSP_Length, Log2N1: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zip`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zip")] pub fn fft_zip(Setup: FFTSetup, C: *const DSPSplitComplex, IC: vDSP_Stride, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zipt`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zipt")] pub fn fft_zipt(Setup: FFTSetup, C: *const DSPSplitComplex, IC: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zop`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zop")] pub fn fft_zop(Setup: FFTSetup, A: *const DSPSplitComplex, IA: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zopt`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zopt")] pub fn fft_zopt(Setup: FFTSetup, A: *const DSPSplitComplex, IA: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zrip`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zrip")] pub fn fft_zrip(Setup: FFTSetup, C: *const DSPSplitComplex, IC: vDSP_Stride, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zript`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zript")] pub fn fft_zript(Setup: FFTSetup, C: *const DSPSplitComplex, IC: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zrop`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zrop")] pub fn fft_zrop(Setup: FFTSetup, A: *const DSPSplitComplex, IA: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `fft_zropt`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fft_zropt")] pub fn fft_zropt(Setup: FFTSetup, A: *const DSPSplitComplex, IA: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, Buffer: *const DSPSplitComplex, Log2N: vDSP_Length, Direction: FFTDirection);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vadd`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vadd")] pub fn vadd(A: *const f32, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vam`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vam")] pub fn vam(A: *const f32, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *const f32, IC: vDSP_Stride, D: *mut f32, ID: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vmul`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vmul")] pub fn vmul(A: *const f32, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vsmul`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vsmul")] pub fn vsmul(A: *const f32, IA: vDSP_Stride, B: *const f32, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vsq`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vsq")] pub fn vsq(A: *const f32, IA: vDSP_Stride, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vssq`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vssq")] pub fn vssq(A: *const f32, IA: vDSP_Stride, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `vsub`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_vsub")] pub fn vsub(B: *const f32, IB: vDSP_Stride, A: *const f32, IA: vDSP_Stride, C: *mut f32, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zconv`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zconv")] pub fn zconv(A: *const DSPSplitComplex, IA: vDSP_Stride, F: *const DSPSplitComplex, IF: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length, P: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zdotpr`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zdotpr")] pub fn zdotpr(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const DSPSplitComplex, IB: vDSP_Stride, C: *const DSPSplitComplex, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zidotpr`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zidotpr")] pub fn zidotpr(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const DSPSplitComplex, IB: vDSP_Stride, C: *const DSPSplitComplex, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zrdotpr`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zrdotpr")] pub fn zrdotpr(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *const DSPSplitComplex, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zrvadd`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zrvadd")] pub fn zrvadd(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zrvmul`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zrvmul")] pub fn zrvmul(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zrvsub`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zrvsub")] pub fn zrvsub(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const f32, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ztoc`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ztoc")] pub fn ztoc(Z: *const DSPSplitComplex, IZ: vDSP_Stride, C: *mut DSPComplex, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zvadd`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zvadd")] pub fn zvadd(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const DSPSplitComplex, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zvcma`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zvcma")] pub fn zvcma(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const DSPSplitComplex, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, D: *const DSPSplitComplex, ID: vDSP_Stride, N: vDSP_Length);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zvmul`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zvmul")] pub fn zvmul(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const DSPSplitComplex, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length, Conjugate: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `zvsub`, from the SDK's `vDSP`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_zvsub")] pub fn zvsub(A: *const DSPSplitComplex, IA: vDSP_Stride, B: *const DSPSplitComplex, IB: vDSP_Stride, C: *const DSPSplitComplex, IC: vDSP_Stride, N: vDSP_Length);
}

// ---- low-memory globals ----

// On 68k every global of two bytes or more is at an even address, which is
// all the alignment the CPU and the types need. PowerPC types want more.
#[inline(always)]
unsafe fn __lm_get<T: Copy>(addr: usize) -> T {
    #[cfg(target_arch = "m68k")]
    { *(addr as *const T) }
    #[cfg(not(target_arch = "m68k"))]
    { ::core::ptr::read_unaligned(addr as *const T) }
}
#[inline(always)]
unsafe fn __lm_set<T: Copy>(addr: usize, value: T) {
    #[cfg(target_arch = "m68k")]
    { *(addr as *mut T) = value }
    #[cfg(not(target_arch = "m68k"))]
    { ::core::ptr::write_unaligned(addr as *mut T, value) }
}

/// Low-memory global `KbdLast` at `0x0218`.
#[inline(always)]
pub unsafe fn LMGetKbdLast() -> Byte { __lm_get(0x0218) }
#[inline(always)]
pub unsafe fn LMSetKbdLast(value: Byte) { __lm_set(0x0218, value) }

/// Low-memory global `KbdType` at `0x021E`.
#[inline(always)]
pub unsafe fn LMGetKbdType() -> Byte { __lm_get(0x021E) }
#[inline(always)]
pub unsafe fn LMSetKbdType(value: Byte) { __lm_set(0x021E, value) }

/// Low-memory global `AE_info` at `0x02B6`.
#[inline(always)]
pub unsafe fn LMGetAE_info() -> AE_info_ptr { __lm_get(0x02B6) }
#[inline(always)]
pub unsafe fn LMSetAE_info(value: AE_info_ptr) { __lm_set(0x02B6, value) }

/// Low-memory global `PortBUse` at `0x0291`.
#[inline(always)]
pub unsafe fn LMGetPortBUse() -> Byte { __lm_get(0x0291) }
#[inline(always)]
pub unsafe fn LMSetPortBUse(value: Byte) { __lm_set(0x0291, value) }

/// Low-memory global `ABusVars` at `0x02D8`.
#[inline(always)]
pub unsafe fn LMGetABusVars() -> Ptr { __lm_get(0x02D8) }
#[inline(always)]
pub unsafe fn LMSetABusVars(value: Ptr) { __lm_set(0x02D8, value) }

/// Low-memory global `ABusDCE` at `0x02DC`.
#[inline(always)]
pub unsafe fn LMGetABusDCE() -> Ptr { __lm_get(0x02DC) }
#[inline(always)]
pub unsafe fn LMSetABusDCE(value: Ptr) { __lm_set(0x02DC, value) }

/// Low-memory global `ATalkHk2` at `0x0B18`.
#[inline(always)]
pub unsafe fn LMGetATalkHk2() -> Ptr { __lm_get(0x0B18) }
#[inline(always)]
pub unsafe fn LMSetATalkHk2(value: Ptr) { __lm_set(0x0B18, value) }

/// Low-memory global `TheGDevice` at `0x0CC8`.
#[inline(always)]
pub unsafe fn LMGetTheGDevice() -> GDHandle { __lm_get(0x0CC8) }
#[inline(always)]
pub unsafe fn LMSetTheGDevice(value: GDHandle) { __lm_set(0x0CC8, value) }

/// Low-memory global `MainDevice` at `0x08A4`.
#[inline(always)]
pub unsafe fn LMGetMainDevice() -> GDHandle { __lm_get(0x08A4) }
#[inline(always)]
pub unsafe fn LMSetMainDevice(value: GDHandle) { __lm_set(0x08A4, value) }

/// Low-memory global `DeviceList` at `0x08A8`.
#[inline(always)]
pub unsafe fn LMGetDeviceList() -> GDHandle { __lm_get(0x08A8) }
#[inline(always)]
pub unsafe fn LMSetDeviceList(value: GDHandle) { __lm_set(0x08A8, value) }

/// Low-memory global `HiliteRGB` at `0x0DA0`.
#[inline(always)]
pub unsafe fn LMGetHiliteRGB() -> RGBColor { __lm_get(0x0DA0) }
#[inline(always)]
pub unsafe fn LMSetHiliteRGB(value: RGBColor) { __lm_set(0x0DA0, value) }

/// Low-memory global `AuxCtlHead` at `0x0CD4`.
#[inline(always)]
pub unsafe fn LMGetAuxCtlHead() -> AuxCtlHandle { __lm_get(0x0CD4) }
#[inline(always)]
pub unsafe fn LMSetAuxCtlHead(value: AuxCtlHandle) { __lm_set(0x0CD4, value) }

/// Low-memory global `SEvtEnb` at `0x015C`.
#[inline(always)]
pub unsafe fn LMGetSEvtEnb() -> Byte { __lm_get(0x015C) }
#[inline(always)]
pub unsafe fn LMSetSEvtEnb(value: Byte) { __lm_set(0x015C, value) }

/// Low-memory global `UTableBase` at `0x011C`.
#[inline(always)]
pub unsafe fn LMGetUTableBase() -> DCtlHandlePtr { __lm_get(0x011C) }
#[inline(always)]
pub unsafe fn LMSetUTableBase(value: DCtlHandlePtr) { __lm_set(0x011C, value) }

/// Low-memory global `Lvl1DT` at `0x0192`.
#[inline(always)]
pub unsafe fn LMGetLvl1DT() -> *mut ProcPtr { 0x0192 as *mut ProcPtr }

/// Low-memory global `Lvl2DT` at `0x01B2`.
#[inline(always)]
pub unsafe fn LMGetLvl2DT() -> *mut ProcPtr { 0x01B2 as *mut ProcPtr }

/// Low-memory global `UnitNtryCnt` at `0x01D2`.
#[inline(always)]
pub unsafe fn LMGetUnitNtryCnt() -> INTEGER { __lm_get(0x01D2) }
#[inline(always)]
pub unsafe fn LMSetUnitNtryCnt(value: INTEGER) { __lm_set(0x01D2, value) }

/// Low-memory global `VIA` at `0x01D4`.
#[inline(always)]
pub unsafe fn LMGetVIA() -> Ptr { __lm_get(0x01D4) }
#[inline(always)]
pub unsafe fn LMSetVIA(value: Ptr) { __lm_set(0x01D4, value) }

/// Low-memory global `SCCRd` at `0x01D8`.
#[inline(always)]
pub unsafe fn LMGetSCCRd() -> Ptr { __lm_get(0x01D8) }
#[inline(always)]
pub unsafe fn LMSetSCCRd(value: Ptr) { __lm_set(0x01D8, value) }

/// Low-memory global `SCCWr` at `0x01DC`.
#[inline(always)]
pub unsafe fn LMGetSCCWr() -> Ptr { __lm_get(0x01DC) }
#[inline(always)]
pub unsafe fn LMSetSCCWr(value: Ptr) { __lm_set(0x01DC, value) }

/// Low-memory global `IWM` at `0x01E0`.
#[inline(always)]
pub unsafe fn LMGetIWM() -> Ptr { __lm_get(0x01E0) }
#[inline(always)]
pub unsafe fn LMSetIWM(value: Ptr) { __lm_set(0x01E0, value) }

/// Low-memory global `ExtStsDT` at `0x02BE`.
#[inline(always)]
pub unsafe fn LMGetExtStsDT() -> *mut ProcPtr { 0x02BE as *mut ProcPtr }

/// Low-memory global `JFetch` at `0x08F4`.
#[inline(always)]
pub unsafe fn LMGetJFetch() -> Ptr { __lm_get(0x08F4) }
#[inline(always)]
pub unsafe fn LMSetJFetch(value: Ptr) { __lm_set(0x08F4, value) }

/// Low-memory global `JStash` at `0x08F8`.
#[inline(always)]
pub unsafe fn LMGetJStash() -> Ptr { __lm_get(0x08F8) }
#[inline(always)]
pub unsafe fn LMSetJStash(value: Ptr) { __lm_set(0x08F8, value) }

/// Low-memory global `JIODone` at `0x08FC`.
#[inline(always)]
pub unsafe fn LMGetJIODone() -> Ptr { __lm_get(0x08FC) }
#[inline(always)]
pub unsafe fn LMSetJIODone(value: Ptr) { __lm_set(0x08FC, value) }

/// Low-memory global `ResumeProc` at `0x0A8C`.
#[inline(always)]
pub unsafe fn LMGetResumeProc() -> ProcPtr { __lm_get(0x0A8C) }
#[inline(always)]
pub unsafe fn LMSetResumeProc(value: ProcPtr) { __lm_set(0x0A8C, value) }

/// Low-memory global `ANumber` at `0x0A98`.
#[inline(always)]
pub unsafe fn LMGetANumber() -> INTEGER { __lm_get(0x0A98) }
#[inline(always)]
pub unsafe fn LMSetANumber(value: INTEGER) { __lm_set(0x0A98, value) }

/// Low-memory global `ACount` at `0x0A9A`.
#[inline(always)]
pub unsafe fn LMGetACount() -> INTEGER { __lm_get(0x0A9A) }
#[inline(always)]
pub unsafe fn LMSetACount(value: INTEGER) { __lm_set(0x0A9A, value) }

/// Low-memory global `DABeeper` at `0x0A9C`.
#[inline(always)]
pub unsafe fn LMGetDABeeper() -> SoundUPP { __lm_get(0x0A9C) }
#[inline(always)]
pub unsafe fn LMSetDABeeper(value: SoundUPP) { __lm_set(0x0A9C, value) }

/// Low-memory global `DAStrings` at `0x0AA0`.
#[inline(always)]
pub unsafe fn LMGetDAStrings() -> *mut Handle { 0x0AA0 as *mut Handle }

/// Low-memory global `DlgFont` at `0x0AFA`.
#[inline(always)]
pub unsafe fn LMGetDlgFont() -> INTEGER { __lm_get(0x0AFA) }
#[inline(always)]
pub unsafe fn LMSetDlgFont(value: INTEGER) { __lm_set(0x0AFA, value) }

/// Low-memory global `KeyMap` at `0x0174`.
#[inline(always)]
pub unsafe fn LMGetKeyMap() -> *mut u8 { 0x0174 as *mut u8 }

/// Low-memory global `BootDrive` at `0x0210`.
#[inline(always)]
pub unsafe fn LMGetBootDrive() -> INTEGER { __lm_get(0x0210) }
#[inline(always)]
pub unsafe fn LMSetBootDrive(value: INTEGER) { __lm_set(0x0210, value) }

/// Low-memory global `DrvQHdr` at `0x0308`.
#[inline(always)]
pub unsafe fn LMGetDrvQHdr() -> QHdr { __lm_get(0x0308) }
#[inline(always)]
pub unsafe fn LMSetDrvQHdr(value: QHdr) { __lm_set(0x0308, value) }

/// Low-memory global `EjectNotify` at `0x0338`.
#[inline(always)]
pub unsafe fn LMGetEjectNotify() -> ProcPtr { __lm_get(0x0338) }
#[inline(always)]
pub unsafe fn LMSetEjectNotify(value: ProcPtr) { __lm_set(0x0338, value) }

/// Low-memory global `FCBSPtr` at `0x034E`.
#[inline(always)]
pub unsafe fn LMGetFCBSPtr() -> Ptr { __lm_get(0x034E) }
#[inline(always)]
pub unsafe fn LMSetFCBSPtr(value: Ptr) { __lm_set(0x034E, value) }

/// Low-memory global `DefVCBPtr` at `0x0352`.
#[inline(always)]
pub unsafe fn LMGetDefVCBPtr() -> VCBPtr { __lm_get(0x0352) }
#[inline(always)]
pub unsafe fn LMSetDefVCBPtr(value: VCBPtr) { __lm_set(0x0352, value) }

/// Low-memory global `VCBQHdr` at `0x0356`.
#[inline(always)]
pub unsafe fn LMGetVCBQHdr() -> QHdr { __lm_get(0x0356) }
#[inline(always)]
pub unsafe fn LMSetVCBQHdr(value: QHdr) { __lm_set(0x0356, value) }

/// Low-memory global `FSQHdr` at `0x0360`.
#[inline(always)]
pub unsafe fn LMGetFSQHdr() -> QHdr { __lm_get(0x0360) }
#[inline(always)]
pub unsafe fn LMSetFSQHdr(value: QHdr) { __lm_set(0x0360, value) }

/// Low-memory global `WDCBsPtr` at `0x0372`.
#[inline(always)]
pub unsafe fn LMGetWDCBsPtr() -> Ptr { __lm_get(0x0372) }
#[inline(always)]
pub unsafe fn LMSetWDCBsPtr(value: Ptr) { __lm_set(0x0372, value) }

/// Low-memory global `DefVRefNum` at `0x0384`.
#[inline(always)]
pub unsafe fn LMGetDefVRefNum() -> INTEGER { __lm_get(0x0384) }
#[inline(always)]
pub unsafe fn LMSetDefVRefNum(value: INTEGER) { __lm_set(0x0384, value) }

/// Low-memory global `ToExtFS` at `0x03F2`.
#[inline(always)]
pub unsafe fn LMGetToExtFS() -> Ptr { __lm_get(0x03F2) }
#[inline(always)]
pub unsafe fn LMSetToExtFS(value: Ptr) { __lm_set(0x03F2, value) }

/// Low-memory global `FSFCBLen` at `0x03F6`.
#[inline(always)]
pub unsafe fn LMGetFSFCBLen() -> INTEGER { __lm_get(0x03F6) }
#[inline(always)]
pub unsafe fn LMSetFSFCBLen(value: INTEGER) { __lm_set(0x03F6, value) }

/// Low-memory global `JSwapFont` at `0x08E0`.
#[inline(always)]
pub unsafe fn LMGetJSwapFont() -> ProcPtr { __lm_get(0x08E0) }
#[inline(always)]
pub unsafe fn LMSetJSwapFont(value: ProcPtr) { __lm_set(0x08E0, value) }

/// Low-memory global `WidthListHand` at `0x08E4`.
#[inline(always)]
pub unsafe fn LMGetWidthListHand() -> Handle { __lm_get(0x08E4) }
#[inline(always)]
pub unsafe fn LMSetWidthListHand(value: Handle) { __lm_set(0x08E4, value) }

/// Low-memory global `ROMFont0` at `0x0980`.
#[inline(always)]
pub unsafe fn LMGetROMFont0() -> Handle { __lm_get(0x0980) }
#[inline(always)]
pub unsafe fn LMSetROMFont0(value: Handle) { __lm_set(0x0980, value) }

/// Low-memory global `ApFontID` at `0x0984`.
#[inline(always)]
pub unsafe fn LMGetApFontID() -> INTEGER { __lm_get(0x0984) }
#[inline(always)]
pub unsafe fn LMSetApFontID(value: INTEGER) { __lm_set(0x0984, value) }

/// Low-memory global `ROMlib_myfmi` at `0x0988`.
#[inline(always)]
pub unsafe fn LMGetROMlib_myfmi() -> FMInput { __lm_get(0x0988) }
#[inline(always)]
pub unsafe fn LMSetROMlib_myfmi(value: FMInput) { __lm_set(0x0988, value) }

/// Low-memory global `ROMlib_fmo` at `0x0998`.
#[inline(always)]
pub unsafe fn LMGetROMlib_fmo() -> FMOutput { __lm_get(0x0998) }
#[inline(always)]
pub unsafe fn LMSetROMlib_fmo(value: FMOutput) { __lm_set(0x0998, value) }

/// Low-memory global `FScaleDisable` at `0x0A63`.
#[inline(always)]
pub unsafe fn LMGetFScaleDisable() -> Byte { __lm_get(0x0A63) }
#[inline(always)]
pub unsafe fn LMSetFScaleDisable(value: Byte) { __lm_set(0x0A63, value) }

/// Low-memory global `WidthPtr` at `0x0B10`.
#[inline(always)]
pub unsafe fn LMGetWidthPtr() -> WidthTablePtr { __lm_get(0x0B10) }
#[inline(always)]
pub unsafe fn LMSetWidthPtr(value: WidthTablePtr) { __lm_set(0x0B10, value) }

/// Low-memory global `WidthTabHandle` at `0x0B2A`.
#[inline(always)]
pub unsafe fn LMGetWidthTabHandle() -> WidthTableHandle { __lm_get(0x0B2A) }
#[inline(always)]
pub unsafe fn LMSetWidthTabHandle(value: WidthTableHandle) { __lm_set(0x0B2A, value) }

/// Low-memory global `IntlSpec` at `0x0BA0`.
#[inline(always)]
pub unsafe fn LMGetIntlSpec() -> LONGINT { __lm_get(0x0BA0) }
#[inline(always)]
pub unsafe fn LMSetIntlSpec(value: LONGINT) { __lm_set(0x0BA0, value) }

/// Low-memory global `SysFontFam` at `0x0BA6`.
#[inline(always)]
pub unsafe fn LMGetSysFontFam() -> INTEGER { __lm_get(0x0BA6) }
#[inline(always)]
pub unsafe fn LMSetSysFontFam(value: INTEGER) { __lm_set(0x0BA6, value) }

/// Low-memory global `SysFontSiz` at `0x0BA8`.
#[inline(always)]
pub unsafe fn LMGetSysFontSiz() -> INTEGER { __lm_get(0x0BA8) }
#[inline(always)]
pub unsafe fn LMSetSysFontSiz(value: INTEGER) { __lm_set(0x0BA8, value) }

/// Low-memory global `LastFOND` at `0x0BC2`.
#[inline(always)]
pub unsafe fn LMGetLastFOND() -> FamRecHandle { __lm_get(0x0BC2) }
#[inline(always)]
pub unsafe fn LMSetLastFOND(value: FamRecHandle) { __lm_set(0x0BC2, value) }

/// Low-memory global `fondid` at `0x0BC6`.
#[inline(always)]
pub unsafe fn LMGetfondid() -> INTEGER { __lm_get(0x0BC6) }
#[inline(always)]
pub unsafe fn LMSetfondid(value: INTEGER) { __lm_set(0x0BC6, value) }

/// Low-memory global `FractEnable` at `0x0BF4`.
#[inline(always)]
pub unsafe fn LMGetFractEnable() -> Byte { __lm_get(0x0BF4) }
#[inline(always)]
pub unsafe fn LMSetFractEnable(value: Byte) { __lm_set(0x0BF4, value) }

/// Low-memory global `SynListHandle` at `0x0D32`.
#[inline(always)]
pub unsafe fn LMGetSynListHandle() -> Handle { __lm_get(0x0D32) }
#[inline(always)]
pub unsafe fn LMSetSynListHandle(value: Handle) { __lm_set(0x0D32, value) }

/// Low-memory global `trapvectors` at `0x0080`.
#[inline(always)]
pub unsafe fn LMGettrapvectors() -> *mut LONGINT { 0x0080 as *mut LONGINT }

/// Low-memory global `dodusesit` at `0x00E4`.
#[inline(always)]
pub unsafe fn LMGetdodusesit() -> Ptr { __lm_get(0x00E4) }
#[inline(always)]
pub unsafe fn LMSetdodusesit(value: Ptr) { __lm_set(0x00E4, value) }

/// Low-memory global `hyperlong` at `0x01AA`.
#[inline(always)]
pub unsafe fn LMGethyperlong() -> LONGINT { __lm_get(0x01AA) }
#[inline(always)]
pub unsafe fn LMSethyperlong(value: LONGINT) { __lm_set(0x01AA, value) }

/// Low-memory global `mathones` at `0x0282`.
#[inline(always)]
pub unsafe fn LMGetmathones() -> LONGINT { __lm_get(0x0282) }
#[inline(always)]
pub unsafe fn LMSetmathones(value: LONGINT) { __lm_set(0x0282, value) }

/// Low-memory global `ROM85` at `0x028E`.
#[inline(always)]
pub unsafe fn LMGetROM85() -> INTEGER { __lm_get(0x028E) }
#[inline(always)]
pub unsafe fn LMSetROM85(value: INTEGER) { __lm_set(0x028E, value) }

/// Low-memory global `BufTgFNum` at `0x02FC`.
#[inline(always)]
pub unsafe fn LMGetBufTgFNum() -> LONGINT { __lm_get(0x02FC) }
#[inline(always)]
pub unsafe fn LMSetBufTgFNum(value: LONGINT) { __lm_set(0x02FC, value) }

/// Low-memory global `BufTgFFlg` at `0x0300`.
#[inline(always)]
pub unsafe fn LMGetBufTgFFlg() -> INTEGER { __lm_get(0x0300) }
#[inline(always)]
pub unsafe fn LMSetBufTgFFlg(value: INTEGER) { __lm_set(0x0300, value) }

/// Low-memory global `BufTgFBkNum` at `0x0302`.
#[inline(always)]
pub unsafe fn LMGetBufTgFBkNum() -> INTEGER { __lm_get(0x0302) }
#[inline(always)]
pub unsafe fn LMSetBufTgFBkNum(value: INTEGER) { __lm_set(0x0302, value) }

/// Low-memory global `BufTgDate` at `0x0304`.
#[inline(always)]
pub unsafe fn LMGetBufTgDate() -> LONGINT { __lm_get(0x0304) }
#[inline(always)]
pub unsafe fn LMSetBufTgDate(value: LONGINT) { __lm_set(0x0304, value) }

/// Low-memory global `MCLKPCmiss1` at `0x03A0`.
#[inline(always)]
pub unsafe fn LMGetMCLKPCmiss1() -> INTEGER { __lm_get(0x03A0) }
#[inline(always)]
pub unsafe fn LMSetMCLKPCmiss1(value: INTEGER) { __lm_set(0x03A0, value) }

/// Low-memory global `MCLKPCmiss2` at `0x03A6`.
#[inline(always)]
pub unsafe fn LMGetMCLKPCmiss2() -> INTEGER { __lm_get(0x03A6) }
#[inline(always)]
pub unsafe fn LMSetMCLKPCmiss2(value: INTEGER) { __lm_set(0x03A6, value) }

/// Low-memory global `JFLUSH` at `0x06F4`.
#[inline(always)]
pub unsafe fn LMGetJFLUSH() -> VoidUPP { __lm_get(0x06F4) }
#[inline(always)]
pub unsafe fn LMSetJFLUSH(value: VoidUPP) { __lm_set(0x06F4, value) }

/// Low-memory global `JResUnknown1` at `0x0700`.
#[inline(always)]
pub unsafe fn LMGetJResUnknown1() -> VoidUPP { __lm_get(0x0700) }
#[inline(always)]
pub unsafe fn LMSetJResUnknown1(value: VoidUPP) { __lm_set(0x0700, value) }

/// Low-memory global `JResUnknown2` at `0x0714`.
#[inline(always)]
pub unsafe fn LMGetJResUnknown2() -> VoidUPP { __lm_get(0x0714) }
#[inline(always)]
pub unsafe fn LMSetJResUnknown2(value: VoidUPP) { __lm_set(0x0714, value) }

/// Low-memory global `graphlooksat` at `0x0952`.
#[inline(always)]
pub unsafe fn LMGetgraphlooksat() -> INTEGER { __lm_get(0x0952) }
#[inline(always)]
pub unsafe fn LMSetgraphlooksat(value: INTEGER) { __lm_set(0x0952, value) }

/// Low-memory global `macwritespace` at `0x0954`.
#[inline(always)]
pub unsafe fn LMGetmacwritespace() -> LONGINT { __lm_get(0x0954) }
#[inline(always)]
pub unsafe fn LMSetmacwritespace(value: LONGINT) { __lm_set(0x0954, value) }

/// Low-memory global `DSErrCode` at `0x0AF0`.
#[inline(always)]
pub unsafe fn LMGetDSErrCode() -> INTEGER { __lm_get(0x0AF0) }
#[inline(always)]
pub unsafe fn LMSetDSErrCode(value: INTEGER) { __lm_set(0x0AF0, value) }

/// Low-memory global `SCSIFlags` at `0x0B22`.
#[inline(always)]
pub unsafe fn LMGetSCSIFlags() -> INTEGER { __lm_get(0x0B22) }
#[inline(always)]
pub unsafe fn LMSetSCSIFlags(value: INTEGER) { __lm_set(0x0B22, value) }

/// Low-memory global `LastSPExtra` at `0x0B4C`.
#[inline(always)]
pub unsafe fn LMGetLastSPExtra() -> LONGINT { __lm_get(0x0B4C) }
#[inline(always)]
pub unsafe fn LMSetLastSPExtra(value: LONGINT) { __lm_set(0x0B4C, value) }

/// Low-memory global `lastlowglobal` at `0x2000`.
#[inline(always)]
pub unsafe fn LMGetlastlowglobal() -> LONGINT { __lm_get(0x2000) }
#[inline(always)]
pub unsafe fn LMSetlastlowglobal(value: LONGINT) { __lm_set(0x2000, value) }

/// Low-memory global `SysFontSize` at `0x0BA8`.
#[inline(always)]
pub unsafe fn LMGetSysFontSize() -> INTEGER { __lm_get(0x0BA8) }
#[inline(always)]
pub unsafe fn LMSetSysFontSize(value: INTEGER) { __lm_set(0x0BA8, value) }

/// Low-memory global `UnitTableEntryCount` at `0x01D2`.
#[inline(always)]
pub unsafe fn LMGetUnitTableEntryCount() -> INTEGER { __lm_get(0x01D2) }
#[inline(always)]
pub unsafe fn LMSetUnitTableEntryCount(value: INTEGER) { __lm_set(0x01D2, value) }

/// Low-memory global `ROMMapInsert` at `0x0B9E`.
#[inline(always)]
pub unsafe fn LMGetROMMapInsert() -> u8 { __lm_get(0x0B9E) }
#[inline(always)]
pub unsafe fn LMSetROMMapInsert(value: u8) { __lm_set(0x0B9E, value) }

/// Low-memory global `MBTicks` at `0x016E`.
#[inline(always)]
pub unsafe fn LMGetMBTicks() -> i32 { __lm_get(0x016E) }
#[inline(always)]
pub unsafe fn LMSetMBTicks(value: i32) { __lm_set(0x016E, value) }

/// Low-memory global `DSWndUpdate` at `0x015D`.
#[inline(always)]
pub unsafe fn LMGetDSWndUpdate() -> u8 { __lm_get(0x015D) }
#[inline(always)]
pub unsafe fn LMSetDSWndUpdate(value: u8) { __lm_set(0x015D, value) }

/// Low-memory global `CursorNew` at `0x08CE`.
#[inline(always)]
pub unsafe fn LMGetCursorNew() -> u8 { __lm_get(0x08CE) }
#[inline(always)]
pub unsafe fn LMSetCursorNew(value: u8) { __lm_set(0x08CE, value) }

/// Low-memory global `WordRedraw` at `0x0BA5`.
#[inline(always)]
pub unsafe fn LMGetWordRedraw() -> u8 { __lm_get(0x0BA5) }
#[inline(always)]
pub unsafe fn LMSetWordRedraw(value: u8) { __lm_set(0x0BA5, value) }

/// Low-memory global `HWCfgFlags` at `0x0B22`.
#[inline(always)]
pub unsafe fn LMGetHWCfgFlags() -> INTEGER { __lm_get(0x0B22) }
#[inline(always)]
pub unsafe fn LMSetHWCfgFlags(value: INTEGER) { __lm_set(0x0B22, value) }

/// Low-memory global `RawMouseLocation` at `0x082C`.
#[inline(always)]
pub unsafe fn LMGetRawMouseLocation() -> Point { __lm_get(0x082C) }
#[inline(always)]
pub unsafe fn LMSetRawMouseLocation(value: Point) { __lm_set(0x082C, value) }

/// Low-memory global `MouseTemp` at `0x0828`.
#[inline(always)]
pub unsafe fn LMGetMouseTemp() -> Point { __lm_get(0x0828) }
#[inline(always)]
pub unsafe fn LMSetMouseTemp(value: Point) { __lm_set(0x0828, value) }

/// Low-memory global `GNEFilter` at `0x029A`.
#[inline(always)]
pub unsafe fn LMGetGNEFilter() -> ProcPtr { __lm_get(0x029A) }
#[inline(always)]
pub unsafe fn LMSetGNEFilter(value: ProcPtr) { __lm_set(0x029A, value) }

/// Low-memory global `HighHeapMark` at `0x0BAE`.
#[inline(always)]
pub unsafe fn LMGetHighHeapMark() -> Ptr { __lm_get(0x0BAE) }
#[inline(always)]
pub unsafe fn LMSetHighHeapMark(value: Ptr) { __lm_set(0x0BAE, value) }

/// Low-memory global `KeyTime` at `0x0186`.
#[inline(always)]
pub unsafe fn LMGetKeyTime() -> i32 { __lm_get(0x0186) }
#[inline(always)]
pub unsafe fn LMSetKeyTime(value: i32) { __lm_set(0x0186, value) }

/// Low-memory global `MouseButtonState` at `0x0172`.
#[inline(always)]
pub unsafe fn LMGetMouseButtonState() -> u8 { __lm_get(0x0172) }
#[inline(always)]
pub unsafe fn LMSetMouseButtonState(value: u8) { __lm_set(0x0172, value) }

/// Low-memory global `PortAInfo` at `0x0290`.
#[inline(always)]
pub unsafe fn LMGetPortAInfo() -> u8 { __lm_get(0x0290) }
#[inline(always)]
pub unsafe fn LMSetPortAInfo(value: u8) { __lm_set(0x0290, value) }

/// Low-memory global `ROMMapHandle` at `0x0B06`.
#[inline(always)]
pub unsafe fn LMGetROMMapHandle() -> Handle { __lm_get(0x0B06) }
#[inline(always)]
pub unsafe fn LMSetROMMapHandle(value: Handle) { __lm_set(0x0B06, value) }

/// Low-memory global `StackLowPoint` at `0x0110`.
#[inline(always)]
pub unsafe fn LMGetStackLowPoint() -> Ptr { __lm_get(0x0110) }
#[inline(always)]
pub unsafe fn LMSetStackLowPoint(value: Ptr) { __lm_set(0x0110, value) }

/// Low-memory global `ABusGlobals` at `0x02D8`.
#[inline(always)]
pub unsafe fn LMGetABusGlobals() -> Ptr { __lm_get(0x02D8) }
#[inline(always)]
pub unsafe fn LMSetABusGlobals(value: Ptr) { __lm_set(0x02D8, value) }

/// Low-memory global `MacPgm` at `0x0316`.
#[inline(always)]
pub unsafe fn LMGetMacPgm() -> *mut PgmInfo1 { __lm_get(0x0316) }
#[inline(always)]
pub unsafe fn LMSetMacPgm(value: *mut PgmInfo1) { __lm_set(0x0316, value) }

/// Low-memory global `MemTop` at `0x0108`.
#[inline(always)]
pub unsafe fn LMGetMemTop() -> Ptr { __lm_get(0x0108) }
#[inline(always)]
pub unsafe fn LMSetMemTop(value: Ptr) { __lm_set(0x0108, value) }

/// Low-memory global `BufPtr` at `0x010C`.
#[inline(always)]
pub unsafe fn LMGetBufPtr() -> Ptr { __lm_get(0x010C) }
#[inline(always)]
pub unsafe fn LMSetBufPtr(value: Ptr) { __lm_set(0x010C, value) }

/// Low-memory global `HeapEnd` at `0x0114`.
#[inline(always)]
pub unsafe fn LMGetHeapEnd() -> Ptr { __lm_get(0x0114) }
#[inline(always)]
pub unsafe fn LMSetHeapEnd(value: Ptr) { __lm_set(0x0114, value) }

/// Low-memory global `TheZone` at `0x0118`.
#[inline(always)]
pub unsafe fn LMGetTheZone() -> THz { __lm_get(0x0118) }
#[inline(always)]
pub unsafe fn LMSetTheZone(value: THz) { __lm_set(0x0118, value) }

/// Low-memory global `ApplLimit` at `0x0130`.
#[inline(always)]
pub unsafe fn LMGetApplLimit() -> Ptr { __lm_get(0x0130) }
#[inline(always)]
pub unsafe fn LMSetApplLimit(value: Ptr) { __lm_set(0x0130, value) }

/// Low-memory global `MemErr` at `0x0220`.
#[inline(always)]
pub unsafe fn LMGetMemErr() -> INTEGER { __lm_get(0x0220) }
#[inline(always)]
pub unsafe fn LMSetMemErr(value: INTEGER) { __lm_set(0x0220, value) }

/// Low-memory global `SysZone` at `0x02A6`.
#[inline(always)]
pub unsafe fn LMGetSysZone() -> THz { __lm_get(0x02A6) }
#[inline(always)]
pub unsafe fn LMSetSysZone(value: THz) { __lm_set(0x02A6, value) }

/// Low-memory global `ApplZone` at `0x02AA`.
#[inline(always)]
pub unsafe fn LMGetApplZone() -> THz { __lm_get(0x02AA) }
#[inline(always)]
pub unsafe fn LMSetApplZone(value: THz) { __lm_set(0x02AA, value) }

/// Low-memory global `ROMBase` at `0x02AE`.
#[inline(always)]
pub unsafe fn LMGetROMBase() -> Ptr { __lm_get(0x02AE) }
#[inline(always)]
pub unsafe fn LMSetROMBase(value: Ptr) { __lm_set(0x02AE, value) }

/// Low-memory global `RAMBase` at `0x02B2`.
#[inline(always)]
pub unsafe fn LMGetRAMBase() -> Ptr { __lm_get(0x02B2) }
#[inline(always)]
pub unsafe fn LMSetRAMBase(value: Ptr) { __lm_set(0x02B2, value) }

/// Low-memory global `heapcheck` at `0x0316`.
#[inline(always)]
pub unsafe fn LMGetheapcheck() -> Ptr { __lm_get(0x0316) }
#[inline(always)]
pub unsafe fn LMSetheapcheck(value: Ptr) { __lm_set(0x0316, value) }

/// Low-memory global `Lo3Bytes` at `0x031A`.
#[inline(always)]
pub unsafe fn LMGetLo3Bytes() -> LONGINT { __lm_get(0x031A) }
#[inline(always)]
pub unsafe fn LMSetLo3Bytes(value: LONGINT) { __lm_set(0x031A, value) }

/// Low-memory global `MinStack` at `0x031E`.
#[inline(always)]
pub unsafe fn LMGetMinStack() -> LONGINT { __lm_get(0x031E) }
#[inline(always)]
pub unsafe fn LMSetMinStack(value: LONGINT) { __lm_set(0x031E, value) }

/// Low-memory global `DefltStack` at `0x0322`.
#[inline(always)]
pub unsafe fn LMGetDefltStack() -> LONGINT { __lm_get(0x0322) }
#[inline(always)]
pub unsafe fn LMSetDefltStack(value: LONGINT) { __lm_set(0x0322, value) }

/// Low-memory global `GZRootHnd` at `0x0328`.
#[inline(always)]
pub unsafe fn LMGetGZRootHnd() -> Handle { __lm_get(0x0328) }
#[inline(always)]
pub unsafe fn LMSetGZRootHnd(value: Handle) { __lm_set(0x0328, value) }

/// Low-memory global `GZMoveHnd` at `0x0330`.
#[inline(always)]
pub unsafe fn LMGetGZMoveHnd() -> Handle { __lm_get(0x0330) }
#[inline(always)]
pub unsafe fn LMSetGZMoveHnd(value: Handle) { __lm_set(0x0330, value) }

/// Low-memory global `IAZNotify` at `0x033C`.
#[inline(always)]
pub unsafe fn LMGetIAZNotify() -> ProcPtr { __lm_get(0x033C) }
#[inline(always)]
pub unsafe fn LMSetIAZNotify(value: ProcPtr) { __lm_set(0x033C, value) }

/// Low-memory global `CurrentA5` at `0x0904`.
#[inline(always)]
pub unsafe fn LMGetCurrentA5() -> Ptr { __lm_get(0x0904) }
#[inline(always)]
pub unsafe fn LMSetCurrentA5(value: Ptr) { __lm_set(0x0904, value) }

/// Low-memory global `CurStackBase` at `0x0908`.
#[inline(always)]
pub unsafe fn LMGetCurStackBase() -> Ptr { __lm_get(0x0908) }
#[inline(always)]
pub unsafe fn LMSetCurStackBase(value: Ptr) { __lm_set(0x0908, value) }

/// Low-memory global `Scratch20` at `0x01E4`.
#[inline(always)]
pub unsafe fn LMGetScratch20() -> *mut Byte { 0x01E4 as *mut Byte }

/// Low-memory global `ToolScratch` at `0x09CE`.
#[inline(always)]
pub unsafe fn LMGetToolScratch() -> *mut Byte { 0x09CE as *mut Byte }

/// Low-memory global `Scratch8` at `0x09FA`.
#[inline(always)]
pub unsafe fn LMGetScratch8() -> *mut Byte { 0x09FA as *mut Byte }

/// Low-memory global `OneOne` at `0x0A02`.
#[inline(always)]
pub unsafe fn LMGetOneOne() -> LONGINT { __lm_get(0x0A02) }
#[inline(always)]
pub unsafe fn LMSetOneOne(value: LONGINT) { __lm_set(0x0A02, value) }

/// Low-memory global `MinusOne` at `0x0A06`.
#[inline(always)]
pub unsafe fn LMGetMinusOne() -> LONGINT { __lm_get(0x0A06) }
#[inline(always)]
pub unsafe fn LMSetMinusOne(value: LONGINT) { __lm_set(0x0A06, value) }

/// Low-memory global `ApplScratch` at `0x0A78`.
#[inline(always)]
pub unsafe fn LMGetApplScratch() -> *mut Byte { 0x0A78 as *mut Byte }

/// Low-memory global `TopMenuItem` at `0x0A0A`.
#[inline(always)]
pub unsafe fn LMGetTopMenuItem() -> INTEGER { __lm_get(0x0A0A) }
#[inline(always)]
pub unsafe fn LMSetTopMenuItem(value: INTEGER) { __lm_set(0x0A0A, value) }

/// Low-memory global `AtMenuBottom` at `0x0A0C`.
#[inline(always)]
pub unsafe fn LMGetAtMenuBottom() -> INTEGER { __lm_get(0x0A0C) }
#[inline(always)]
pub unsafe fn LMSetAtMenuBottom(value: INTEGER) { __lm_set(0x0A0C, value) }

/// Low-memory global `MenuList` at `0x0A1C`.
#[inline(always)]
pub unsafe fn LMGetMenuList() -> Handle { __lm_get(0x0A1C) }
#[inline(always)]
pub unsafe fn LMSetMenuList(value: Handle) { __lm_set(0x0A1C, value) }

/// Low-memory global `MBarEnable` at `0x0A20`.
#[inline(always)]
pub unsafe fn LMGetMBarEnable() -> INTEGER { __lm_get(0x0A20) }
#[inline(always)]
pub unsafe fn LMSetMBarEnable(value: INTEGER) { __lm_set(0x0A20, value) }

/// Low-memory global `MenuFlash` at `0x0A24`.
#[inline(always)]
pub unsafe fn LMGetMenuFlash() -> INTEGER { __lm_get(0x0A24) }
#[inline(always)]
pub unsafe fn LMSetMenuFlash(value: INTEGER) { __lm_set(0x0A24, value) }

/// Low-memory global `TheMenu` at `0x0A26`.
#[inline(always)]
pub unsafe fn LMGetTheMenu() -> INTEGER { __lm_get(0x0A26) }
#[inline(always)]
pub unsafe fn LMSetTheMenu(value: INTEGER) { __lm_set(0x0A26, value) }

/// Low-memory global `MBarHook` at `0x0A2C`.
#[inline(always)]
pub unsafe fn LMGetMBarHook() -> ProcPtr { __lm_get(0x0A2C) }
#[inline(always)]
pub unsafe fn LMSetMBarHook(value: ProcPtr) { __lm_set(0x0A2C, value) }

/// Low-memory global `MenuHook` at `0x0A30`.
#[inline(always)]
pub unsafe fn LMGetMenuHook() -> ProcPtr { __lm_get(0x0A30) }
#[inline(always)]
pub unsafe fn LMSetMenuHook(value: ProcPtr) { __lm_set(0x0A30, value) }

/// Low-memory global `MenuDisable` at `0x0B54`.
#[inline(always)]
pub unsafe fn LMGetMenuDisable() -> LONGINT { __lm_get(0x0B54) }
#[inline(always)]
pub unsafe fn LMSetMenuDisable(value: LONGINT) { __lm_set(0x0B54, value) }

/// Low-memory global `MBDFHndl` at `0x0B58`.
#[inline(always)]
pub unsafe fn LMGetMBDFHndl() -> Handle { __lm_get(0x0B58) }
#[inline(always)]
pub unsafe fn LMSetMBDFHndl(value: Handle) { __lm_set(0x0B58, value) }

/// Low-memory global `MBSaveLoc` at `0x0B5C`.
#[inline(always)]
pub unsafe fn LMGetMBSaveLoc() -> Handle { __lm_get(0x0B5C) }
#[inline(always)]
pub unsafe fn LMSetMBSaveLoc(value: Handle) { __lm_set(0x0B5C, value) }

/// Low-memory global `MBarHeight` at `0x0BAA`.
#[inline(always)]
pub unsafe fn LMGetMBarHeight() -> INTEGER { __lm_get(0x0BAA) }
#[inline(always)]
pub unsafe fn LMSetMBarHeight(value: INTEGER) { __lm_set(0x0BAA, value) }

/// Low-memory global `MenuCInfo` at `0x0D50`.
#[inline(always)]
pub unsafe fn LMGetMenuCInfo() -> MCTableHandle { __lm_get(0x0D50) }
#[inline(always)]
pub unsafe fn LMSetMenuCInfo(value: MCTableHandle) { __lm_set(0x0D50, value) }

/// Low-memory global `monkeylives` at `0x0100`.
#[inline(always)]
pub unsafe fn LMGetmonkeylives() -> INTEGER { __lm_get(0x0100) }
#[inline(always)]
pub unsafe fn LMSetmonkeylives(value: INTEGER) { __lm_set(0x0100, value) }

/// Low-memory global `SysEvtMask` at `0x0144`.
#[inline(always)]
pub unsafe fn LMGetSysEvtMask() -> INTEGER { __lm_get(0x0144) }
#[inline(always)]
pub unsafe fn LMSetSysEvtMask(value: INTEGER) { __lm_set(0x0144, value) }

/// Low-memory global `EventQueue` at `0x014A`.
#[inline(always)]
pub unsafe fn LMGetEventQueue() -> QHdr { __lm_get(0x014A) }
#[inline(always)]
pub unsafe fn LMSetEventQueue(value: QHdr) { __lm_set(0x014A, value) }

/// Low-memory global `Ticks` at `0x016A`.
#[inline(always)]
pub unsafe fn LMGetTicks() -> ULONGINT { __lm_get(0x016A) }
#[inline(always)]
pub unsafe fn LMSetTicks(value: ULONGINT) { __lm_set(0x016A, value) }

/// Low-memory global `MBState` at `0x0172`.
#[inline(always)]
pub unsafe fn LMGetMBState() -> Byte { __lm_get(0x0172) }
#[inline(always)]
pub unsafe fn LMSetMBState(value: Byte) { __lm_set(0x0172, value) }

/// Low-memory global `MTemp` at `0x0828`.
#[inline(always)]
pub unsafe fn LMGetMTemp() -> Point { __lm_get(0x0828) }
#[inline(always)]
pub unsafe fn LMSetMTemp(value: Point) { __lm_set(0x0828, value) }

/// Low-memory global `MouseLocation` at `0x082C`.
#[inline(always)]
pub unsafe fn LMGetMouseLocation() -> Point { __lm_get(0x082C) }
#[inline(always)]
pub unsafe fn LMSetMouseLocation(value: Point) { __lm_set(0x082C, value) }

/// Low-memory global `MouseLocation2` at `0x0830`.
#[inline(always)]
pub unsafe fn LMGetMouseLocation2() -> Point { __lm_get(0x0830) }
#[inline(always)]
pub unsafe fn LMSetMouseLocation2(value: Point) { __lm_set(0x0830, value) }

/// Low-memory global `SysVersion` at `0x015A`.
#[inline(always)]
pub unsafe fn LMGetSysVersion() -> INTEGER { __lm_get(0x015A) }
#[inline(always)]
pub unsafe fn LMSetSysVersion(value: INTEGER) { __lm_set(0x015A, value) }

/// Low-memory global `SPValid` at `0x01F8`.
#[inline(always)]
pub unsafe fn LMGetSPValid() -> Byte { __lm_get(0x01F8) }
#[inline(always)]
pub unsafe fn LMSetSPValid(value: Byte) { __lm_set(0x01F8, value) }

/// Low-memory global `SPATalkA` at `0x01F9`.
#[inline(always)]
pub unsafe fn LMGetSPATalkA() -> Byte { __lm_get(0x01F9) }
#[inline(always)]
pub unsafe fn LMSetSPATalkA(value: Byte) { __lm_set(0x01F9, value) }

/// Low-memory global `SPATalkB` at `0x01FA`.
#[inline(always)]
pub unsafe fn LMGetSPATalkB() -> Byte { __lm_get(0x01FA) }
#[inline(always)]
pub unsafe fn LMSetSPATalkB(value: Byte) { __lm_set(0x01FA, value) }

/// Low-memory global `SPConfig` at `0x01FB`.
#[inline(always)]
pub unsafe fn LMGetSPConfig() -> Byte { __lm_get(0x01FB) }
#[inline(always)]
pub unsafe fn LMSetSPConfig(value: Byte) { __lm_set(0x01FB, value) }

/// Low-memory global `SPPortA` at `0x01FC`.
#[inline(always)]
pub unsafe fn LMGetSPPortA() -> INTEGER { __lm_get(0x01FC) }
#[inline(always)]
pub unsafe fn LMSetSPPortA(value: INTEGER) { __lm_set(0x01FC, value) }

/// Low-memory global `SPPortB` at `0x01FE`.
#[inline(always)]
pub unsafe fn LMGetSPPortB() -> INTEGER { __lm_get(0x01FE) }
#[inline(always)]
pub unsafe fn LMSetSPPortB(value: INTEGER) { __lm_set(0x01FE, value) }

/// Low-memory global `SPAlarm` at `0x0200`.
#[inline(always)]
pub unsafe fn LMGetSPAlarm() -> LONGINT { __lm_get(0x0200) }
#[inline(always)]
pub unsafe fn LMSetSPAlarm(value: LONGINT) { __lm_set(0x0200, value) }

/// Low-memory global `SPFont` at `0x0204`.
#[inline(always)]
pub unsafe fn LMGetSPFont() -> INTEGER { __lm_get(0x0204) }
#[inline(always)]
pub unsafe fn LMSetSPFont(value: INTEGER) { __lm_set(0x0204, value) }

/// Low-memory global `SPKbd` at `0x0206`.
#[inline(always)]
pub unsafe fn LMGetSPKbd() -> Byte { __lm_get(0x0206) }
#[inline(always)]
pub unsafe fn LMSetSPKbd(value: Byte) { __lm_set(0x0206, value) }

/// Low-memory global `SPPrint` at `0x0207`.
#[inline(always)]
pub unsafe fn LMGetSPPrint() -> Byte { __lm_get(0x0207) }
#[inline(always)]
pub unsafe fn LMSetSPPrint(value: Byte) { __lm_set(0x0207, value) }

/// Low-memory global `SPVolCtl` at `0x0208`.
#[inline(always)]
pub unsafe fn LMGetSPVolCtl() -> Byte { __lm_get(0x0208) }
#[inline(always)]
pub unsafe fn LMSetSPVolCtl(value: Byte) { __lm_set(0x0208, value) }

/// Low-memory global `SPClikCaret` at `0x0209`.
#[inline(always)]
pub unsafe fn LMGetSPClikCaret() -> Byte { __lm_get(0x0209) }
#[inline(always)]
pub unsafe fn LMSetSPClikCaret(value: Byte) { __lm_set(0x0209, value) }

/// Low-memory global `SPMisc2` at `0x020B`.
#[inline(always)]
pub unsafe fn LMGetSPMisc2() -> Byte { __lm_get(0x020B) }
#[inline(always)]
pub unsafe fn LMSetSPMisc2(value: Byte) { __lm_set(0x020B, value) }

/// Low-memory global `Time` at `0x020C`.
#[inline(always)]
pub unsafe fn LMGetTime() -> ULONGINT { __lm_get(0x020C) }
#[inline(always)]
pub unsafe fn LMSetTime(value: ULONGINT) { __lm_set(0x020C, value) }

/// Low-memory global `CrsrThresh` at `0x08EC`.
#[inline(always)]
pub unsafe fn LMGetCrsrThresh() -> INTEGER { __lm_get(0x08EC) }
#[inline(always)]
pub unsafe fn LMSetCrsrThresh(value: INTEGER) { __lm_set(0x08EC, value) }

/// Low-memory global `MMUType` at `0x0CB1`.
#[inline(always)]
pub unsafe fn LMGetMMUType() -> Byte { __lm_get(0x0CB1) }
#[inline(always)]
pub unsafe fn LMSetMMUType(value: Byte) { __lm_set(0x0CB1, value) }

/// Low-memory global `MMU32Bit` at `0x0CB2`.
#[inline(always)]
pub unsafe fn LMGetMMU32Bit() -> Byte { __lm_get(0x0CB2) }
#[inline(always)]
pub unsafe fn LMSetMMU32Bit(value: Byte) { __lm_set(0x0CB2, value) }

/// Low-memory global `DTQueue` at `0x0D92`.
#[inline(always)]
pub unsafe fn LMGetDTQueue() -> QHdr { __lm_get(0x0D92) }
#[inline(always)]
pub unsafe fn LMSetDTQueue(value: QHdr) { __lm_set(0x0D92, value) }

/// Low-memory global `JDTInstall` at `0x0D9C`.
#[inline(always)]
pub unsafe fn LMGetJDTInstall() -> ProcPtr { __lm_get(0x0D9C) }
#[inline(always)]
pub unsafe fn LMSetJDTInstall(value: ProcPtr) { __lm_set(0x0D9C, value) }

/// Low-memory global `AppPacks` at `0x0AB8`.
#[inline(always)]
pub unsafe fn LMGetAppPacks() -> *mut Handle { 0x0AB8 as *mut Handle }

/// Low-memory global `PrintErr` at `0x0944`.
#[inline(always)]
pub unsafe fn LMGetPrintErr() -> INTEGER { __lm_get(0x0944) }
#[inline(always)]
pub unsafe fn LMSetPrintErr(value: INTEGER) { __lm_set(0x0944, value) }

/// Low-memory global `ScrVRes` at `0x0102`.
#[inline(always)]
pub unsafe fn LMGetScrVRes() -> INTEGER { __lm_get(0x0102) }
#[inline(always)]
pub unsafe fn LMSetScrVRes(value: INTEGER) { __lm_set(0x0102, value) }

/// Low-memory global `ScrHRes` at `0x0104`.
#[inline(always)]
pub unsafe fn LMGetScrHRes() -> INTEGER { __lm_get(0x0104) }
#[inline(always)]
pub unsafe fn LMSetScrHRes(value: INTEGER) { __lm_set(0x0104, value) }

/// Low-memory global `ScreenRow` at `0x0106`.
#[inline(always)]
pub unsafe fn LMGetScreenRow() -> INTEGER { __lm_get(0x0106) }
#[inline(always)]
pub unsafe fn LMSetScreenRow(value: INTEGER) { __lm_set(0x0106, value) }

/// Low-memory global `RndSeed` at `0x0156`.
#[inline(always)]
pub unsafe fn LMGetRndSeed() -> LONGINT { __lm_get(0x0156) }
#[inline(always)]
pub unsafe fn LMSetRndSeed(value: LONGINT) { __lm_set(0x0156, value) }

/// Low-memory global `ScreenVars` at `0x0292`.
#[inline(always)]
pub unsafe fn LMGetScreenVars() -> *mut Byte { 0x0292 as *mut Byte }

/// Low-memory global `Key1Trans` at `0x029E`.
#[inline(always)]
pub unsafe fn LMGetKey1Trans() -> Ptr { __lm_get(0x029E) }
#[inline(always)]
pub unsafe fn LMSetKey1Trans(value: Ptr) { __lm_set(0x029E, value) }

/// Low-memory global `Key2Trans` at `0x02A2`.
#[inline(always)]
pub unsafe fn LMGetKey2Trans() -> Ptr { __lm_get(0x02A2) }
#[inline(always)]
pub unsafe fn LMSetKey2Trans(value: Ptr) { __lm_set(0x02A2, value) }

/// Low-memory global `JUnknown574` at `0x0574`.
#[inline(always)]
pub unsafe fn LMGetJUnknown574() -> ProcPtr { __lm_get(0x0574) }
#[inline(always)]
pub unsafe fn LMSetJUnknown574(value: ProcPtr) { __lm_set(0x0574, value) }

/// Low-memory global `JADBProc` at `0x06B8`.
#[inline(always)]
pub unsafe fn LMGetJADBProc() -> ProcPtr { __lm_get(0x06B8) }
#[inline(always)]
pub unsafe fn LMSetJADBProc(value: ProcPtr) { __lm_set(0x06B8, value) }

/// Low-memory global `JHideCursor` at `0x0800`.
#[inline(always)]
pub unsafe fn LMGetJHideCursor() -> ProcPtr { __lm_get(0x0800) }
#[inline(always)]
pub unsafe fn LMSetJHideCursor(value: ProcPtr) { __lm_set(0x0800, value) }

/// Low-memory global `JShowCursor` at `0x0804`.
#[inline(always)]
pub unsafe fn LMGetJShowCursor() -> ProcPtr { __lm_get(0x0804) }
#[inline(always)]
pub unsafe fn LMSetJShowCursor(value: ProcPtr) { __lm_set(0x0804, value) }

/// Low-memory global `JShieldCursor` at `0x0808`.
#[inline(always)]
pub unsafe fn LMGetJShieldCursor() -> ProcPtr { __lm_get(0x0808) }
#[inline(always)]
pub unsafe fn LMSetJShieldCursor(value: ProcPtr) { __lm_set(0x0808, value) }

/// Low-memory global `JScrnAddr` at `0x080C`.
#[inline(always)]
pub unsafe fn LMGetJScrnAddr() -> ProcPtr { __lm_get(0x080C) }
#[inline(always)]
pub unsafe fn LMSetJScrnAddr(value: ProcPtr) { __lm_set(0x080C, value) }

/// Low-memory global `JScrnSize` at `0x0810`.
#[inline(always)]
pub unsafe fn LMGetJScrnSize() -> ProcPtr { __lm_get(0x0810) }
#[inline(always)]
pub unsafe fn LMSetJScrnSize(value: ProcPtr) { __lm_set(0x0810, value) }

/// Low-memory global `JInitCrsr` at `0x0814`.
#[inline(always)]
pub unsafe fn LMGetJInitCrsr() -> ProcPtr { __lm_get(0x0814) }
#[inline(always)]
pub unsafe fn LMSetJInitCrsr(value: ProcPtr) { __lm_set(0x0814, value) }

/// Low-memory global `JSetCrsr` at `0x0818`.
#[inline(always)]
pub unsafe fn LMGetJSetCrsr() -> ProcPtr { __lm_get(0x0818) }
#[inline(always)]
pub unsafe fn LMSetJSetCrsr(value: ProcPtr) { __lm_set(0x0818, value) }

/// Low-memory global `JCrsrObscure` at `0x081C`.
#[inline(always)]
pub unsafe fn LMGetJCrsrObscure() -> ProcPtr { __lm_get(0x081C) }
#[inline(always)]
pub unsafe fn LMSetJCrsrObscure(value: ProcPtr) { __lm_set(0x081C, value) }

/// Low-memory global `JUpdateProc` at `0x0820`.
#[inline(always)]
pub unsafe fn LMGetJUpdateProc() -> ProcPtr { __lm_get(0x0820) }
#[inline(always)]
pub unsafe fn LMSetJUpdateProc(value: ProcPtr) { __lm_set(0x0820, value) }

/// Low-memory global `ScrnBase` at `0x0824`.
#[inline(always)]
pub unsafe fn LMGetScrnBase() -> Ptr { __lm_get(0x0824) }
#[inline(always)]
pub unsafe fn LMSetScrnBase(value: Ptr) { __lm_set(0x0824, value) }

/// Low-memory global `CrsrPin` at `0x0834`.
#[inline(always)]
pub unsafe fn LMGetCrsrPin() -> Rect { __lm_get(0x0834) }
#[inline(always)]
pub unsafe fn LMSetCrsrPin(value: Rect) { __lm_set(0x0834, value) }

/// Low-memory global `QDColors` at `0x08B0`.
#[inline(always)]
pub unsafe fn LMGetQDColors() -> Byte { __lm_get(0x08B0) }
#[inline(always)]
pub unsafe fn LMSetQDColors(value: Byte) { __lm_set(0x08B0, value) }

/// Low-memory global `CrsrVis` at `0x08CC`.
#[inline(always)]
pub unsafe fn LMGetCrsrVis() -> Boolean { __lm_get(0x08CC) }
#[inline(always)]
pub unsafe fn LMSetCrsrVis(value: Boolean) { __lm_set(0x08CC, value) }

/// Low-memory global `CrsrBusy` at `0x08CD`.
#[inline(always)]
pub unsafe fn LMGetCrsrBusy() -> Byte { __lm_get(0x08CD) }
#[inline(always)]
pub unsafe fn LMSetCrsrBusy(value: Byte) { __lm_set(0x08CD, value) }

/// Low-memory global `CrsrState` at `0x08D0`.
#[inline(always)]
pub unsafe fn LMGetCrsrState() -> INTEGER { __lm_get(0x08D0) }
#[inline(always)]
pub unsafe fn LMSetCrsrState(value: INTEGER) { __lm_set(0x08D0, value) }

/// Low-memory global `mousemask` at `0x08D6`.
#[inline(always)]
pub unsafe fn LMGetmousemask() -> LONGINT { __lm_get(0x08D6) }
#[inline(always)]
pub unsafe fn LMSetmousemask(value: LONGINT) { __lm_set(0x08D6, value) }

/// Low-memory global `mouseoffset` at `0x08DA`.
#[inline(always)]
pub unsafe fn LMGetmouseoffset() -> LONGINT { __lm_get(0x08DA) }
#[inline(always)]
pub unsafe fn LMSetmouseoffset(value: LONGINT) { __lm_set(0x08DA, value) }

/// Low-memory global `JCrsrTask` at `0x08EE`.
#[inline(always)]
pub unsafe fn LMGetJCrsrTask() -> ProcPtr { __lm_get(0x08EE) }
#[inline(always)]
pub unsafe fn LMSetJCrsrTask(value: ProcPtr) { __lm_set(0x08EE, value) }

/// Low-memory global `HiliteMode` at `0x0938`.
#[inline(always)]
pub unsafe fn LMGetHiliteMode() -> Byte { __lm_get(0x0938) }
#[inline(always)]
pub unsafe fn LMSetHiliteMode(value: Byte) { __lm_set(0x0938, value) }

/// Low-memory global `PortList` at `0x0D66`.
#[inline(always)]
pub unsafe fn LMGetPortList() -> Handle { __lm_get(0x0D66) }
#[inline(always)]
pub unsafe fn LMSetPortList(value: Handle) { __lm_set(0x0D66, value) }

/// Low-memory global `TopMapHndl` at `0x0A50`.
#[inline(always)]
pub unsafe fn LMGetTopMapHndl() -> Handle { __lm_get(0x0A50) }
#[inline(always)]
pub unsafe fn LMSetTopMapHndl(value: Handle) { __lm_set(0x0A50, value) }

/// Low-memory global `SysMapHndl` at `0x0A54`.
#[inline(always)]
pub unsafe fn LMGetSysMapHndl() -> Handle { __lm_get(0x0A54) }
#[inline(always)]
pub unsafe fn LMSetSysMapHndl(value: Handle) { __lm_set(0x0A54, value) }

/// Low-memory global `SysMap` at `0x0A58`.
#[inline(always)]
pub unsafe fn LMGetSysMap() -> INTEGER { __lm_get(0x0A58) }
#[inline(always)]
pub unsafe fn LMSetSysMap(value: INTEGER) { __lm_set(0x0A58, value) }

/// Low-memory global `CurMap` at `0x0A5A`.
#[inline(always)]
pub unsafe fn LMGetCurMap() -> INTEGER { __lm_get(0x0A5A) }
#[inline(always)]
pub unsafe fn LMSetCurMap(value: INTEGER) { __lm_set(0x0A5A, value) }

/// Low-memory global `resreadonly` at `0x0A5C`.
#[inline(always)]
pub unsafe fn LMGetresreadonly() -> INTEGER { __lm_get(0x0A5C) }
#[inline(always)]
pub unsafe fn LMSetresreadonly(value: INTEGER) { __lm_set(0x0A5C, value) }

/// Low-memory global `ResLoad` at `0x0A5E`.
#[inline(always)]
pub unsafe fn LMGetResLoad() -> Boolean { __lm_get(0x0A5E) }
#[inline(always)]
pub unsafe fn LMSetResLoad(value: Boolean) { __lm_set(0x0A5E, value) }

/// Low-memory global `ResErr` at `0x0A60`.
#[inline(always)]
pub unsafe fn LMGetResErr() -> INTEGER { __lm_get(0x0A60) }
#[inline(always)]
pub unsafe fn LMSetResErr(value: INTEGER) { __lm_set(0x0A60, value) }

/// Low-memory global `ResErrProc` at `0x0AF2`.
#[inline(always)]
pub unsafe fn LMGetResErrProc() -> ProcPtr { __lm_get(0x0AF2) }
#[inline(always)]
pub unsafe fn LMSetResErrProc(value: ProcPtr) { __lm_set(0x0AF2, value) }

/// Low-memory global `SysResName` at `0x0AD8`.
#[inline(always)]
pub unsafe fn LMGetSysResName() -> *mut Byte { 0x0AD8 as *mut Byte }

/// Low-memory global `RomMapInsert` at `0x0B9E`.
#[inline(always)]
pub unsafe fn LMGetRomMapInsert() -> Byte { __lm_get(0x0B9E) }
#[inline(always)]
pub unsafe fn LMSetRomMapInsert(value: Byte) { __lm_set(0x0B9E, value) }

/// Low-memory global `TmpResLoad` at `0x0B9F`.
#[inline(always)]
pub unsafe fn LMGetTmpResLoad() -> Byte { __lm_get(0x0B9F) }
#[inline(always)]
pub unsafe fn LMSetTmpResLoad(value: Byte) { __lm_set(0x0B9F, value) }

/// Low-memory global `ScrapSize` at `0x0960`.
#[inline(always)]
pub unsafe fn LMGetScrapSize() -> LONGINT { __lm_get(0x0960) }
#[inline(always)]
pub unsafe fn LMSetScrapSize(value: LONGINT) { __lm_set(0x0960, value) }

/// Low-memory global `ScrapHandle` at `0x0964`.
#[inline(always)]
pub unsafe fn LMGetScrapHandle() -> Handle { __lm_get(0x0964) }
#[inline(always)]
pub unsafe fn LMSetScrapHandle(value: Handle) { __lm_set(0x0964, value) }

/// Low-memory global `ScrapCount` at `0x0968`.
#[inline(always)]
pub unsafe fn LMGetScrapCount() -> INTEGER { __lm_get(0x0968) }
#[inline(always)]
pub unsafe fn LMSetScrapCount(value: INTEGER) { __lm_set(0x0968, value) }

/// Low-memory global `ScrapState` at `0x096A`.
#[inline(always)]
pub unsafe fn LMGetScrapState() -> INTEGER { __lm_get(0x096A) }
#[inline(always)]
pub unsafe fn LMSetScrapState(value: INTEGER) { __lm_set(0x096A, value) }

/// Low-memory global `ScrapName` at `0x096C`.
#[inline(always)]
pub unsafe fn LMGetScrapName() -> StringPtr { __lm_get(0x096C) }
#[inline(always)]
pub unsafe fn LMSetScrapName(value: StringPtr) { __lm_set(0x096C, value) }

/// Low-memory global `TESysJust` at `0x0BAC`.
#[inline(always)]
pub unsafe fn LMGetTESysJust() -> INTEGER { __lm_get(0x0BAC) }
#[inline(always)]
pub unsafe fn LMSetTESysJust(value: INTEGER) { __lm_set(0x0BAC, value) }

/// Low-memory global `loadtrap` at `0x012D`.
#[inline(always)]
pub unsafe fn LMGetloadtrap() -> Byte { __lm_get(0x012D) }
#[inline(always)]
pub unsafe fn LMSetloadtrap(value: Byte) { __lm_set(0x012D, value) }

/// Low-memory global `FinderName` at `0x02E0`.
#[inline(always)]
pub unsafe fn LMGetFinderName() -> *mut Byte { 0x02E0 as *mut Byte }

/// Low-memory global `CurApRefNum` at `0x0900`.
#[inline(always)]
pub unsafe fn LMGetCurApRefNum() -> INTEGER { __lm_get(0x0900) }
#[inline(always)]
pub unsafe fn LMSetCurApRefNum(value: INTEGER) { __lm_set(0x0900, value) }

/// Low-memory global `CurApName` at `0x0910`.
#[inline(always)]
pub unsafe fn LMGetCurApName() -> *mut Byte { 0x0910 as *mut Byte }

/// Low-memory global `CurJTOffset` at `0x0934`.
#[inline(always)]
pub unsafe fn LMGetCurJTOffset() -> INTEGER { __lm_get(0x0934) }
#[inline(always)]
pub unsafe fn LMSetCurJTOffset(value: INTEGER) { __lm_set(0x0934, value) }

/// Low-memory global `CurPageOption` at `0x0936`.
#[inline(always)]
pub unsafe fn LMGetCurPageOption() -> INTEGER { __lm_get(0x0936) }
#[inline(always)]
pub unsafe fn LMSetCurPageOption(value: INTEGER) { __lm_set(0x0936, value) }

/// Low-memory global `AppParmHandle` at `0x0AEC`.
#[inline(always)]
pub unsafe fn LMGetAppParmHandle() -> Handle { __lm_get(0x0AEC) }
#[inline(always)]
pub unsafe fn LMSetAppParmHandle(value: Handle) { __lm_set(0x0AEC, value) }

/// Low-memory global `SdVolume` at `0x0260`.
#[inline(always)]
pub unsafe fn LMGetSdVolume() -> Byte { __lm_get(0x0260) }
#[inline(always)]
pub unsafe fn LMSetSdVolume(value: Byte) { __lm_set(0x0260, value) }

/// Low-memory global `SoundPtr` at `0x0262`.
#[inline(always)]
pub unsafe fn LMGetSoundPtr() -> FTSndRecPtr { __lm_get(0x0262) }
#[inline(always)]
pub unsafe fn LMSetSoundPtr(value: FTSndRecPtr) { __lm_set(0x0262, value) }

/// Low-memory global `SoundBase` at `0x0266`.
#[inline(always)]
pub unsafe fn LMGetSoundBase() -> Ptr { __lm_get(0x0266) }
#[inline(always)]
pub unsafe fn LMSetSoundBase(value: Ptr) { __lm_set(0x0266, value) }

/// Low-memory global `SoundLevel` at `0x027F`.
#[inline(always)]
pub unsafe fn LMGetSoundLevel() -> Byte { __lm_get(0x027F) }
#[inline(always)]
pub unsafe fn LMSetSoundLevel(value: Byte) { __lm_set(0x027F, value) }

/// Low-memory global `CurPitch` at `0x0280`.
#[inline(always)]
pub unsafe fn LMGetCurPitch() -> INTEGER { __lm_get(0x0280) }
#[inline(always)]
pub unsafe fn LMSetCurPitch(value: INTEGER) { __lm_set(0x0280, value) }

/// Low-memory global `SoundActive` at `0x027E`.
#[inline(always)]
pub unsafe fn LMGetSoundActive() -> Byte { __lm_get(0x027E) }
#[inline(always)]
pub unsafe fn LMSetSoundActive(value: Byte) { __lm_set(0x027E, value) }

/// Low-memory global `CPUFlag` at `0x012F`.
#[inline(always)]
pub unsafe fn LMGetCPUFlag() -> Byte { __lm_get(0x012F) }
#[inline(always)]
pub unsafe fn LMSetCPUFlag(value: Byte) { __lm_set(0x012F, value) }

/// Low-memory global `TimeDBRA` at `0x0D00`.
#[inline(always)]
pub unsafe fn LMGetTimeDBRA() -> INTEGER { __lm_get(0x0D00) }
#[inline(always)]
pub unsafe fn LMSetTimeDBRA(value: INTEGER) { __lm_set(0x0D00, value) }

/// Low-memory global `TimeSCCDB` at `0x0D02`.
#[inline(always)]
pub unsafe fn LMGetTimeSCCDB() -> INTEGER { __lm_get(0x0D02) }
#[inline(always)]
pub unsafe fn LMSetTimeSCCDB(value: INTEGER) { __lm_set(0x0D02, value) }

/// Low-memory global `TimeSCSIDB` at `0x0DA6`.
#[inline(always)]
pub unsafe fn LMGetTimeSCSIDB() -> INTEGER { __lm_get(0x0DA6) }
#[inline(always)]
pub unsafe fn LMSetTimeSCSIDB(value: INTEGER) { __lm_set(0x0DA6, value) }

/// Low-memory global `SFSaveDisk` at `0x0214`.
#[inline(always)]
pub unsafe fn LMGetSFSaveDisk() -> INTEGER { __lm_get(0x0214) }
#[inline(always)]
pub unsafe fn LMSetSFSaveDisk(value: INTEGER) { __lm_set(0x0214, value) }

/// Low-memory global `CurDirStore` at `0x0398`.
#[inline(always)]
pub unsafe fn LMGetCurDirStore() -> LONGINT { __lm_get(0x0398) }
#[inline(always)]
pub unsafe fn LMSetCurDirStore(value: LONGINT) { __lm_set(0x0398, value) }

/// Low-memory global `DSAlertTab` at `0x02BA`.
#[inline(always)]
pub unsafe fn LMGetDSAlertTab() -> Ptr { __lm_get(0x02BA) }
#[inline(always)]
pub unsafe fn LMSetDSAlertTab(value: Ptr) { __lm_set(0x02BA, value) }

/// Low-memory global `DSAlertRect` at `0x03F8`.
#[inline(always)]
pub unsafe fn LMGetDSAlertRect() -> Rect { __lm_get(0x03F8) }
#[inline(always)]
pub unsafe fn LMSetDSAlertRect(value: Rect) { __lm_set(0x03F8, value) }

/// Low-memory global `WWExist` at `0x08F2`.
#[inline(always)]
pub unsafe fn LMGetWWExist() -> Byte { __lm_get(0x08F2) }
#[inline(always)]
pub unsafe fn LMSetWWExist(value: Byte) { __lm_set(0x08F2, value) }

/// Low-memory global `QDExist` at `0x08F3`.
#[inline(always)]
pub unsafe fn LMGetQDExist() -> Byte { __lm_get(0x08F3) }
#[inline(always)]
pub unsafe fn LMSetQDExist(value: Byte) { __lm_set(0x08F3, value) }

/// Low-memory global `TEDoText` at `0x0A70`.
#[inline(always)]
pub unsafe fn LMGetTEDoText() -> ProcPtr { __lm_get(0x0A70) }
#[inline(always)]
pub unsafe fn LMSetTEDoText(value: ProcPtr) { __lm_set(0x0A70, value) }

/// Low-memory global `TERecal` at `0x0A74`.
#[inline(always)]
pub unsafe fn LMGetTERecal() -> ProcPtr { __lm_get(0x0A74) }
#[inline(always)]
pub unsafe fn LMSetTERecal(value: ProcPtr) { __lm_set(0x0A74, value) }

/// Low-memory global `TEScrpLength` at `0x0AB0`.
#[inline(always)]
pub unsafe fn LMGetTEScrpLength() -> INTEGER { __lm_get(0x0AB0) }
#[inline(always)]
pub unsafe fn LMSetTEScrpLength(value: INTEGER) { __lm_set(0x0AB0, value) }

/// Low-memory global `TEScrpHandle` at `0x0AB4`.
#[inline(always)]
pub unsafe fn LMGetTEScrpHandle() -> Handle { __lm_get(0x0AB4) }
#[inline(always)]
pub unsafe fn LMSetTEScrpHandle(value: Handle) { __lm_set(0x0AB4, value) }

/// Low-memory global `KeyThresh` at `0x018E`.
#[inline(always)]
pub unsafe fn LMGetKeyThresh() -> INTEGER { __lm_get(0x018E) }
#[inline(always)]
pub unsafe fn LMSetKeyThresh(value: INTEGER) { __lm_set(0x018E, value) }

/// Low-memory global `KeyRepThresh` at `0x0190`.
#[inline(always)]
pub unsafe fn LMGetKeyRepThresh() -> INTEGER { __lm_get(0x0190) }
#[inline(always)]
pub unsafe fn LMSetKeyRepThresh(value: INTEGER) { __lm_set(0x0190, value) }

/// Low-memory global `DoubleTime` at `0x02F0`.
#[inline(always)]
pub unsafe fn LMGetDoubleTime() -> LONGINT { __lm_get(0x02F0) }
#[inline(always)]
pub unsafe fn LMSetDoubleTime(value: LONGINT) { __lm_set(0x02F0, value) }

/// Low-memory global `CaretTime` at `0x02F4`.
#[inline(always)]
pub unsafe fn LMGetCaretTime() -> LONGINT { __lm_get(0x02F4) }
#[inline(always)]
pub unsafe fn LMSetCaretTime(value: LONGINT) { __lm_set(0x02F4, value) }

/// Low-memory global `ScrDmpEnb` at `0x02F8`.
#[inline(always)]
pub unsafe fn LMGetScrDmpEnb() -> Byte { __lm_get(0x02F8) }
#[inline(always)]
pub unsafe fn LMSetScrDmpEnb(value: Byte) { __lm_set(0x02F8, value) }

/// Low-memory global `JournalFlag` at `0x08DE`.
#[inline(always)]
pub unsafe fn LMGetJournalFlag() -> INTEGER { __lm_get(0x08DE) }
#[inline(always)]
pub unsafe fn LMSetJournalFlag(value: INTEGER) { __lm_set(0x08DE, value) }

/// Low-memory global `JournalRef` at `0x08E8`.
#[inline(always)]
pub unsafe fn LMGetJournalRef() -> INTEGER { __lm_get(0x08E8) }
#[inline(always)]
pub unsafe fn LMSetJournalRef(value: INTEGER) { __lm_set(0x08E8, value) }

/// Low-memory global `VBLQueue` at `0x0160`.
#[inline(always)]
pub unsafe fn LMGetVBLQueue() -> QHdr { __lm_get(0x0160) }
#[inline(always)]
pub unsafe fn LMSetVBLQueue(value: QHdr) { __lm_set(0x0160, value) }

/// Low-memory global `JVBLTask` at `0x0D28`.
#[inline(always)]
pub unsafe fn LMGetJVBLTask() -> ProcPtr { __lm_get(0x0D28) }
#[inline(always)]
pub unsafe fn LMSetJVBLTask(value: ProcPtr) { __lm_set(0x0D28, value) }

/// Low-memory global `WindowList` at `0x09D6`.
#[inline(always)]
pub unsafe fn LMGetWindowList() -> WindowPeek { __lm_get(0x09D6) }
#[inline(always)]
pub unsafe fn LMSetWindowList(value: WindowPeek) { __lm_set(0x09D6, value) }

/// Low-memory global `SaveUpdate` at `0x09DA`.
#[inline(always)]
pub unsafe fn LMGetSaveUpdate() -> INTEGER { __lm_get(0x09DA) }
#[inline(always)]
pub unsafe fn LMSetSaveUpdate(value: INTEGER) { __lm_set(0x09DA, value) }

/// Low-memory global `PaintWhite` at `0x09DC`.
#[inline(always)]
pub unsafe fn LMGetPaintWhite() -> INTEGER { __lm_get(0x09DC) }
#[inline(always)]
pub unsafe fn LMSetPaintWhite(value: INTEGER) { __lm_set(0x09DC, value) }

/// Low-memory global `WMgrPort` at `0x09DE`.
#[inline(always)]
pub unsafe fn LMGetWMgrPort() -> GrafPtr { __lm_get(0x09DE) }
#[inline(always)]
pub unsafe fn LMSetWMgrPort(value: GrafPtr) { __lm_set(0x09DE, value) }

/// Low-memory global `WMgrCPort` at `0x0D2C`.
#[inline(always)]
pub unsafe fn LMGetWMgrCPort() -> CGrafPtr { __lm_get(0x0D2C) }
#[inline(always)]
pub unsafe fn LMSetWMgrCPort(value: CGrafPtr) { __lm_set(0x0D2C, value) }

/// Low-memory global `OldStructure` at `0x09E6`.
#[inline(always)]
pub unsafe fn LMGetOldStructure() -> RgnHandle { __lm_get(0x09E6) }
#[inline(always)]
pub unsafe fn LMSetOldStructure(value: RgnHandle) { __lm_set(0x09E6, value) }

/// Low-memory global `OldContent` at `0x09EA`.
#[inline(always)]
pub unsafe fn LMGetOldContent() -> RgnHandle { __lm_get(0x09EA) }
#[inline(always)]
pub unsafe fn LMSetOldContent(value: RgnHandle) { __lm_set(0x09EA, value) }

/// Low-memory global `GrayRgn` at `0x09EE`.
#[inline(always)]
pub unsafe fn LMGetGrayRgn() -> RgnHandle { __lm_get(0x09EE) }
#[inline(always)]
pub unsafe fn LMSetGrayRgn(value: RgnHandle) { __lm_set(0x09EE, value) }

/// Low-memory global `SaveVisRgn` at `0x09F2`.
#[inline(always)]
pub unsafe fn LMGetSaveVisRgn() -> RgnHandle { __lm_get(0x09F2) }
#[inline(always)]
pub unsafe fn LMSetSaveVisRgn(value: RgnHandle) { __lm_set(0x09F2, value) }

/// Low-memory global `DragHook` at `0x09F6`.
#[inline(always)]
pub unsafe fn LMGetDragHook() -> ProcPtr { __lm_get(0x09F6) }
#[inline(always)]
pub unsafe fn LMSetDragHook(value: ProcPtr) { __lm_set(0x09F6, value) }

/// Low-memory global `DragPattern` at `0x0A34`.
#[inline(always)]
pub unsafe fn LMGetDragPattern() -> Pattern { __lm_get(0x0A34) }
#[inline(always)]
pub unsafe fn LMSetDragPattern(value: Pattern) { __lm_set(0x0A34, value) }

/// Low-memory global `DeskPattern` at `0x0A3C`.
#[inline(always)]
pub unsafe fn LMGetDeskPattern() -> Pattern { __lm_get(0x0A3C) }
#[inline(always)]
pub unsafe fn LMSetDeskPattern(value: Pattern) { __lm_set(0x0A3C, value) }

/// Low-memory global `CurActivate` at `0x0A64`.
#[inline(always)]
pub unsafe fn LMGetCurActivate() -> WindowPtr { __lm_get(0x0A64) }
#[inline(always)]
pub unsafe fn LMSetCurActivate(value: WindowPtr) { __lm_set(0x0A64, value) }

/// Low-memory global `CurDeactive` at `0x0A68`.
#[inline(always)]
pub unsafe fn LMGetCurDeactive() -> WindowPtr { __lm_get(0x0A68) }
#[inline(always)]
pub unsafe fn LMSetCurDeactive(value: WindowPtr) { __lm_set(0x0A68, value) }

/// Low-memory global `DeskHook` at `0x0A6C`.
#[inline(always)]
pub unsafe fn LMGetDeskHook() -> ProcPtr { __lm_get(0x0A6C) }
#[inline(always)]
pub unsafe fn LMSetDeskHook(value: ProcPtr) { __lm_set(0x0A6C, value) }

/// Low-memory global `GhostWindow` at `0x0A84`.
#[inline(always)]
pub unsafe fn LMGetGhostWindow() -> WindowPtr { __lm_get(0x0A84) }
#[inline(always)]
pub unsafe fn LMSetGhostWindow(value: WindowPtr) { __lm_set(0x0A84, value) }

/// Low-memory global `AuxWinHead` at `0x0CD0`.
#[inline(always)]
pub unsafe fn LMGetAuxWinHead() -> AuxWinHandle { __lm_get(0x0CD0) }
#[inline(always)]
pub unsafe fn LMSetAuxWinHead(value: AuxWinHandle) { __lm_set(0x0CD0, value) }

/// Low-memory global `DeskCPat` at `0x0CD8`.
#[inline(always)]
pub unsafe fn LMGetDeskCPat() -> PixPatHandle { __lm_get(0x0CD8) }
#[inline(always)]
pub unsafe fn LMSetDeskCPat(value: PixPatHandle) { __lm_set(0x0CD8, value) }

// ---- constants ----
