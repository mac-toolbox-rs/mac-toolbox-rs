/// `QTSGetOrMakeStatAtomForStream`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSGetOrMakeStatAtomForStream(inContainer: QTAtomContainer, inStream: QTSStream, outParentAtom: *mut QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSGetOrMakeStatAtomForStream")] fn QTSGetOrMakeStatAtomForStream(inContainer: QTAtomContainer, inStream: QTSStream, outParentAtom: *mut QTAtom) -> u32; }
    let __r = QTSGetOrMakeStatAtomForStream(inContainer, inStream, outParentAtom);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSGetStreamPresentation`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSGetStreamPresentation")] pub fn QTSGetStreamPresentation(inStream: QTSStream) -> QTSPresentation;
}

/// `QTSInitializeMediaParams`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSInitializeMediaParams(inMediaParams: *mut QTSMediaParams) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSInitializeMediaParams")] fn QTSInitializeMediaParams(inMediaParams: *mut QTSMediaParams) -> u32; }
    let __r = QTSInitializeMediaParams(inMediaParams);
    __r as OSErr
}

/// `QTSInsertStatistic`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSInsertStatistic(inContainer: QTAtomContainer, inParentAtom: QTAtom, inStatType: OSType, inStatData: *mut c_void, inStatDataLength: UInt32, inStatDataFormat: OSType, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSInsertStatistic")] fn QTSInsertStatistic(inContainer: QTAtomContainer, inParentAtom: QTAtom, inStatType: OSType, inStatData: *mut c_void, inStatDataLength: UInt32, inStatDataFormat: OSType, inFlags: SInt32) -> u32; }
    let __r = QTSInsertStatistic(inContainer, inParentAtom, inStatType, inStatData, inStatDataLength, inStatDataFormat, inFlags);
    __r as OSErr
}

/// `QTSInsertStatisticName`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSInsertStatisticName(inContainer: QTAtomContainer, inParentAtom: QTAtom, inStatType: OSType, inStatName: *const c_char, inStatNameLength: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSInsertStatisticName")] fn QTSInsertStatisticName(inContainer: QTAtomContainer, inParentAtom: QTAtom, inStatType: OSType, inStatName: *const c_char, inStatNameLength: UInt32) -> u32; }
    let __r = QTSInsertStatisticName(inContainer, inParentAtom, inStatType, inStatName, inStatNameLength);
    __r as OSErr
}

/// `QTSInsertStatisticUnits`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSInsertStatisticUnits(inContainer: QTAtomContainer, inParentAtom: QTAtom, inStatType: OSType, inUnitsType: OSType, inUnitsName: *const c_char, inUnitsNameLength: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSInsertStatisticUnits")] fn QTSInsertStatisticUnits(inContainer: QTAtomContainer, inParentAtom: QTAtom, inStatType: OSType, inUnitsType: OSType, inUnitsName: *const c_char, inUnitsNameLength: UInt32) -> u32; }
    let __r = QTSInsertStatisticUnits(inContainer, inParentAtom, inStatType, inUnitsType, inUnitsName, inUnitsNameLength);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSMediaGetIndStreamInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSMediaGetIndStreamInfo")] pub fn QTSMediaGetIndStreamInfo(mh: MediaHandler, inIndex: SInt32, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSMediaGetInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSMediaGetInfo")] pub fn QTSMediaGetInfo(mh: MediaHandler, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSMediaSetIndStreamInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSMediaSetIndStreamInfo")] pub fn QTSMediaSetIndStreamInfo(mh: MediaHandler, inIndex: SInt32, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSMediaSetInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSMediaSetInfo")] pub fn QTSMediaSetInfo(mh: MediaHandler, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSNewHandle`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSNewHandle")] pub fn QTSNewHandle(inByteCount: UInt32, inFlags: SInt32, outFlags: *mut SInt32) -> Handle;
}

/// `QTSNewPresentation`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSNewPresentation(inParams: *const QTSNewPresentationParams, outPresentation: *mut QTSPresentation) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSNewPresentation")] fn QTSNewPresentation(inParams: *const QTSNewPresentationParams, outPresentation: *mut QTSPresentation) -> u32; }
    let __r = QTSNewPresentation(inParams, outPresentation);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSNewPtr`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSNewPtr")] pub fn QTSNewPtr(inByteCount: UInt32, inFlags: SInt32, outFlags: *mut SInt32) -> Ptr;
}

/// `QTSNewStatHelper`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSNewStatHelper(inPresentation: QTSPresentation, inStream: QTSStream, inStatType: OSType, inFlags: SInt32, outStatHelper: *mut QTSStatHelper) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSNewStatHelper")] fn QTSNewStatHelper(inPresentation: QTSPresentation, inStream: QTSStream, inStatType: OSType, inFlags: SInt32, outStatHelper: *mut QTSStatHelper) -> u32; }
    let __r = QTSNewStatHelper(inPresentation, inStream, inStatType, inFlags, outStatHelper);
    __r as OSErr
}

/// `QTSPrefsAddConnectionSetting`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsAddConnectionSetting(protocol: OSType, portID: SInt32, flags: UInt32, seed: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsAddConnectionSetting")] fn QTSPrefsAddConnectionSetting(protocol: OSType, portID: SInt32, flags: UInt32, seed: UInt32) -> u32; }
    let __r = QTSPrefsAddConnectionSetting(protocol, portID, flags, seed);
    __r as OSErr
}

/// `QTSPrefsAddProxySetting`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsAddProxySetting(proxyType: OSType, portID: SInt32, flags: UInt32, seed: UInt32, srvrURL: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsAddProxySetting")] fn QTSPrefsAddProxySetting(proxyType: OSType, portID: SInt32, flags: UInt32, seed: UInt32, srvrURL: *mut Byte) -> u32; }
    let __r = QTSPrefsAddProxySetting(proxyType, portID, flags, seed, srvrURL);
    __r as OSErr
}

/// `QTSPrefsAddProxyUserInfo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsAddProxyUserInfo(proxyType: OSType, flags: SInt32, flagsMask: SInt32, username: StringPtr, password: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsAddProxyUserInfo")] fn QTSPrefsAddProxyUserInfo(proxyType: OSType, flags: SInt32, flagsMask: SInt32, username: StringPtr, password: StringPtr) -> u32; }
    let __r = QTSPrefsAddProxyUserInfo(proxyType, flags, flagsMask, username, password);
    __r as OSErr
}

/// `QTSPrefsFindConnectionByType`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsFindConnectionByType(protocol: OSType, flags: UInt32, flagsMask: UInt32, connectionHndl: *mut *mut QTSTransportPref, count: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsFindConnectionByType")] fn QTSPrefsFindConnectionByType(protocol: OSType, flags: UInt32, flagsMask: UInt32, connectionHndl: *mut *mut QTSTransportPref, count: *mut SInt16) -> u32; }
    let __r = QTSPrefsFindConnectionByType(protocol, flags, flagsMask, connectionHndl, count);
    __r as OSErr
}

/// `QTSPrefsFindProxyByType`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsFindProxyByType(proxyType: OSType, flags: UInt32, flagsMask: UInt32, proxyHndl: *mut *mut QTSProxyPref, count: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsFindProxyByType")] fn QTSPrefsFindProxyByType(proxyType: OSType, flags: UInt32, flagsMask: UInt32, proxyHndl: *mut *mut QTSProxyPref, count: *mut SInt16) -> u32; }
    let __r = QTSPrefsFindProxyByType(proxyType, flags, flagsMask, proxyHndl, count);
    __r as OSErr
}

/// `QTSPrefsFindProxyUserInfoByType`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsFindProxyUserInfoByType(proxyType: OSType, flags: SInt32, flagsMask: SInt32, username: StringPtr, password: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsFindProxyUserInfoByType")] fn QTSPrefsFindProxyUserInfoByType(proxyType: OSType, flags: SInt32, flagsMask: SInt32, username: StringPtr, password: StringPtr) -> u32; }
    let __r = QTSPrefsFindProxyUserInfoByType(proxyType, flags, flagsMask, username, password);
    __r as OSErr
}

/// `QTSPrefsGetActiveConnection`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsGetActiveConnection(protocol: OSType, connectInfo: *mut QTSTransportPref) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsGetActiveConnection")] fn QTSPrefsGetActiveConnection(protocol: OSType, connectInfo: *mut QTSTransportPref) -> u32; }
    let __r = QTSPrefsGetActiveConnection(protocol, connectInfo);
    __r as OSErr
}

/// `QTSPrefsGetNoProxyURLs`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsGetNoProxyURLs(noProxyHndl: *mut *mut QTSNoProxyPref) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsGetNoProxyURLs")] fn QTSPrefsGetNoProxyURLs(noProxyHndl: *mut *mut QTSNoProxyPref) -> u32; }
    let __r = QTSPrefsGetNoProxyURLs(noProxyHndl);
    __r as OSErr
}

/// `QTSPrefsSetNoProxyURLs`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPrefsSetNoProxyURLs(urls: *mut c_char, flags: UInt32, seed: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPrefsSetNoProxyURLs")] fn QTSPrefsSetNoProxyURLs(urls: *mut c_char, flags: UInt32, seed: UInt32) -> u32; }
    let __r = QTSPrefsSetNoProxyURLs(urls, flags, seed);
    __r as OSErr
}

/// `QTSPresAddSourcer`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresAddSourcer(inPresentation: QTSPresentation, inStream: QTSStream, inSourcer: ComponentInstance, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresAddSourcer")] fn QTSPresAddSourcer(inPresentation: QTSPresentation, inStream: QTSStream, inSourcer: ComponentInstance, inFlags: SInt32) -> u32; }
    let __r = QTSPresAddSourcer(inPresentation, inStream, inSourcer, inFlags);
    __r as OSErr
}

/// `QTSPresGetActiveSegment`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetActiveSegment(inPresentation: QTSPresentation, inStream: QTSStream, outStartTime: *mut TimeValue64, outDuration: *mut TimeValue64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetActiveSegment")] fn QTSPresGetActiveSegment(inPresentation: QTSPresentation, inStream: QTSStream, outStartTime: *mut TimeValue64, outDuration: *mut TimeValue64) -> u32; }
    let __r = QTSPresGetActiveSegment(inPresentation, inStream, outStartTime, outDuration);
    __r as OSErr
}

/// `QTSPresGetClip`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetClip(inPresentation: QTSPresentation, inStream: QTSStream, outClip: *mut RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetClip")] fn QTSPresGetClip(inPresentation: QTSPresentation, inStream: QTSStream, outClip: *mut RgnHandle) -> u32; }
    let __r = QTSPresGetClip(inPresentation, inStream, outClip);
    __r as OSErr
}

/// `QTSPresGetDimensions`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetDimensions(inPresentation: QTSPresentation, inStream: QTSStream, outWidth: *mut Fixed, outHeight: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetDimensions")] fn QTSPresGetDimensions(inPresentation: QTSPresentation, inStream: QTSStream, outWidth: *mut Fixed, outHeight: *mut Fixed) -> u32; }
    let __r = QTSPresGetDimensions(inPresentation, inStream, outWidth, outHeight);
    __r as OSErr
}

/// `QTSPresGetEnable`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetEnable(inPresentation: QTSPresentation, inStream: QTSStream, outEnableMode: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetEnable")] fn QTSPresGetEnable(inPresentation: QTSPresentation, inStream: QTSStream, outEnableMode: *mut Boolean) -> u32; }
    let __r = QTSPresGetEnable(inPresentation, inStream, outEnableMode);
    __r as OSErr
}

/// `QTSPresGetFlags`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetFlags(inPresentation: QTSPresentation, outFlags: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetFlags")] fn QTSPresGetFlags(inPresentation: QTSPresentation, outFlags: *mut SInt32) -> u32; }
    let __r = QTSPresGetFlags(inPresentation, outFlags);
    __r as OSErr
}

/// `QTSPresGetGWorld`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetGWorld(inPresentation: QTSPresentation, inStream: QTSStream, outGWorld: *mut CGrafPtr, outGDHandle: *mut GDHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetGWorld")] fn QTSPresGetGWorld(inPresentation: QTSPresentation, inStream: QTSStream, outGWorld: *mut CGrafPtr, outGDHandle: *mut GDHandle) -> u32; }
    let __r = QTSPresGetGWorld(inPresentation, inStream, outGWorld, outGDHandle);
    __r as OSErr
}

/// `QTSPresGetGraphicsMode`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetGraphicsMode(inPresentation: QTSPresentation, inStream: QTSStream, outMode: *mut INTEGER, outOpColor: *mut RGBColor) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetGraphicsMode")] fn QTSPresGetGraphicsMode(inPresentation: QTSPresentation, inStream: QTSStream, outMode: *mut INTEGER, outOpColor: *mut RGBColor) -> u32; }
    let __r = QTSPresGetGraphicsMode(inPresentation, inStream, outMode, outOpColor);
    __r as OSErr
}

/// `QTSPresGetIndSourcer`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetIndSourcer(inPresentation: QTSPresentation, inStream: QTSStream, inIndex: UInt32, outSourcer: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetIndSourcer")] fn QTSPresGetIndSourcer(inPresentation: QTSPresentation, inStream: QTSStream, inIndex: UInt32, outSourcer: *mut ComponentInstance) -> u32; }
    let __r = QTSPresGetIndSourcer(inPresentation, inStream, inIndex, outSourcer);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSPresGetIndStream`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetIndStream")] pub fn QTSPresGetIndStream(inPresentation: QTSPresentation, inIndex: UInt32) -> QTSStream;
}

/// `QTSPresGetInfo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetInfo(inPresentation: QTSPresentation, inStream: QTSStream, inSelector: OSType, ioParam: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetInfo")] fn QTSPresGetInfo(inPresentation: QTSPresentation, inStream: QTSStream, inSelector: OSType, ioParam: *mut c_void) -> u32; }
    let __r = QTSPresGetInfo(inPresentation, inStream, inSelector, ioParam);
    __r as OSErr
}

/// `QTSPresGetMatrix`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetMatrix(inPresentation: QTSPresentation, inStream: QTSStream, outMatrix: *mut MatrixRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetMatrix")] fn QTSPresGetMatrix(inPresentation: QTSPresentation, inStream: QTSStream, outMatrix: *mut MatrixRecord) -> u32; }
    let __r = QTSPresGetMatrix(inPresentation, inStream, outMatrix);
    __r as OSErr
}

/// `QTSPresGetNotificationProc`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetNotificationProc(inPresentation: QTSPresentation, outNotificationProc: *mut QTSNotificationUPP, outRefCon: *mut *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetNotificationProc")] fn QTSPresGetNotificationProc(inPresentation: QTSPresentation, outNotificationProc: *mut QTSNotificationUPP, outRefCon: *mut *mut c_void) -> u32; }
    let __r = QTSPresGetNotificationProc(inPresentation, outNotificationProc, outRefCon);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSPresGetNumSourcers`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetNumSourcers")] pub fn QTSPresGetNumSourcers(inPresentation: QTSPresentation, inStream: QTSStream) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSPresGetNumStreams`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetNumStreams")] pub fn QTSPresGetNumStreams(inPresentation: QTSPresentation) -> UInt32;
}

/// `QTSPresGetPicture`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetPicture(inPresentation: QTSPresentation, inStream: QTSStream, outPicture: *mut PicHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetPicture")] fn QTSPresGetPicture(inPresentation: QTSPresentation, inStream: QTSStream, outPicture: *mut PicHandle) -> u32; }
    let __r = QTSPresGetPicture(inPresentation, inStream, outPicture);
    __r as OSErr
}

/// `QTSPresGetPlayHints`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetPlayHints(inPresentation: QTSPresentation, inStream: QTSStream, outFlags: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetPlayHints")] fn QTSPresGetPlayHints(inPresentation: QTSPresentation, inStream: QTSStream, outFlags: *mut SInt32) -> u32; }
    let __r = QTSPresGetPlayHints(inPresentation, inStream, outFlags);
    __r as OSErr
}

/// `QTSPresGetPreferredRate`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetPreferredRate(inPresentation: QTSPresentation, outRate: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetPreferredRate")] fn QTSPresGetPreferredRate(inPresentation: QTSPresentation, outRate: *mut Fixed) -> u32; }
    let __r = QTSPresGetPreferredRate(inPresentation, outRate);
    __r as OSErr
}

/// `QTSPresGetPresenting`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetPresenting(inPresentation: QTSPresentation, inStream: QTSStream, outPresentingMode: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetPresenting")] fn QTSPresGetPresenting(inPresentation: QTSPresentation, inStream: QTSStream, outPresentingMode: *mut Boolean) -> u32; }
    let __r = QTSPresGetPresenting(inPresentation, inStream, outPresentingMode);
    __r as OSErr
}

/// `QTSPresGetSettings`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetSettings(inPresentation: QTSPresentation, inStream: QTSStream, outSettings: *mut QTAtomContainer, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetSettings")] fn QTSPresGetSettings(inPresentation: QTSPresentation, inStream: QTSStream, outSettings: *mut QTAtomContainer, inFlags: SInt32) -> u32; }
    let __r = QTSPresGetSettings(inPresentation, inStream, outSettings, inFlags);
    __r as OSErr
}

/// `QTSPresGetSettingsAsText`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetSettingsAsText(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inSettingsType: OSType, outText: *mut Handle, inPanelFilterProc: QTSPanelFilterUPP, inPanelFilterProcRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetSettingsAsText")] fn QTSPresGetSettingsAsText(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inSettingsType: OSType, outText: *mut Handle, inPanelFilterProc: QTSPanelFilterUPP, inPanelFilterProcRefCon: *mut c_void) -> u32; }
    let __r = QTSPresGetSettingsAsText(inPresentation, inStream, inFlags, inSettingsType, outText, inPanelFilterProc, inPanelFilterProcRefCon);
    __r as OSErr
}

/// `QTSPresGetTimeBase`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetTimeBase(inPresentation: QTSPresentation, outTimeBase: *mut TimeBase) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetTimeBase")] fn QTSPresGetTimeBase(inPresentation: QTSPresentation, outTimeBase: *mut TimeBase) -> u32; }
    let __r = QTSPresGetTimeBase(inPresentation, outTimeBase);
    __r as OSErr
}

/// `QTSPresGetTimeScale`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetTimeScale(inPresentation: QTSPresentation, outTimeScale: *mut TimeScale) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetTimeScale")] fn QTSPresGetTimeScale(inPresentation: QTSPresentation, outTimeScale: *mut TimeScale) -> u32; }
    let __r = QTSPresGetTimeScale(inPresentation, outTimeScale);
    __r as OSErr
}

/// `QTSPresGetVolumes`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresGetVolumes(inPresentation: QTSPresentation, inStream: QTSStream, outLeftVolume: *mut INTEGER, outRightVolume: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresGetVolumes")] fn QTSPresGetVolumes(inPresentation: QTSPresentation, inStream: QTSStream, outLeftVolume: *mut INTEGER, outRightVolume: *mut INTEGER) -> u32; }
    let __r = QTSPresGetVolumes(inPresentation, inStream, outLeftVolume, outRightVolume);
    __r as OSErr
}

/// `QTSPresHasCharacteristic`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresHasCharacteristic(inPresentation: QTSPresentation, inStream: QTSStream, inCharacteristic: OSType, outHasIt: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresHasCharacteristic")] fn QTSPresHasCharacteristic(inPresentation: QTSPresentation, inStream: QTSStream, inCharacteristic: OSType, outHasIt: *mut Boolean) -> u32; }
    let __r = QTSPresHasCharacteristic(inPresentation, inStream, inCharacteristic, outHasIt);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSPresIdle`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresIdle")] pub fn QTSPresIdle(inPresentation: QTSPresentation, ioParams: *mut QTSPresIdleParams);
}

/// `QTSPresInvalidateRegion`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresInvalidateRegion(inPresentation: QTSPresentation, inRegion: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresInvalidateRegion")] fn QTSPresInvalidateRegion(inPresentation: QTSPresentation, inRegion: RgnHandle) -> u32; }
    let __r = QTSPresInvalidateRegion(inPresentation, inRegion);
    __r as OSErr
}

/// `QTSPresNewStream`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresNewStream(inPresentation: QTSPresentation, inDataType: OSType, inData: *const c_void, inDataLength: UInt32, inFlags: SInt32, outStream: *mut QTSStream) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresNewStream")] fn QTSPresNewStream(inPresentation: QTSPresentation, inDataType: OSType, inData: *const c_void, inDataLength: UInt32, inFlags: SInt32, outStream: *mut QTSStream) -> u32; }
    let __r = QTSPresNewStream(inPresentation, inDataType, inData, inDataLength, inFlags, outStream);
    __r as OSErr
}

/// `QTSPresPreroll`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresPreroll(inPresentation: QTSPresentation, inStream: QTSStream, inTimeValue: UInt32, inRate: Fixed, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresPreroll")] fn QTSPresPreroll(inPresentation: QTSPresentation, inStream: QTSStream, inTimeValue: UInt32, inRate: Fixed, inFlags: SInt32) -> u32; }
    let __r = QTSPresPreroll(inPresentation, inStream, inTimeValue, inRate, inFlags);
    __r as OSErr
}

/// `QTSPresPreroll64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresPreroll64(inPresentation: QTSPresentation, inStream: QTSStream, inPrerollTime: *const TimeValue64, inRate: Fixed, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresPreroll64")] fn QTSPresPreroll64(inPresentation: QTSPresentation, inStream: QTSStream, inPrerollTime: *const TimeValue64, inRate: Fixed, inFlags: SInt32) -> u32; }
    let __r = QTSPresPreroll64(inPresentation, inStream, inPrerollTime, inRate, inFlags);
    __r as OSErr
}

/// `QTSPresPreview`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresPreview(inPresentation: QTSPresentation, inStream: QTSStream, inTimeValue: *const TimeValue64, inRate: Fixed, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresPreview")] fn QTSPresPreview(inPresentation: QTSPresentation, inStream: QTSStream, inTimeValue: *const TimeValue64, inRate: Fixed, inFlags: SInt32) -> u32; }
    let __r = QTSPresPreview(inPresentation, inStream, inTimeValue, inRate, inFlags);
    __r as OSErr
}

/// `QTSPresRemoveSourcer`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresRemoveSourcer(inPresentation: QTSPresentation, inStream: QTSStream, inSourcer: ComponentInstance, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresRemoveSourcer")] fn QTSPresRemoveSourcer(inPresentation: QTSPresentation, inStream: QTSStream, inSourcer: ComponentInstance, inFlags: SInt32) -> u32; }
    let __r = QTSPresRemoveSourcer(inPresentation, inStream, inSourcer, inFlags);
    __r as OSErr
}

/// `QTSPresSetActiveSegment`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetActiveSegment(inPresentation: QTSPresentation, inStream: QTSStream, inStartTime: *const TimeValue64, inDuration: *const TimeValue64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetActiveSegment")] fn QTSPresSetActiveSegment(inPresentation: QTSPresentation, inStream: QTSStream, inStartTime: *const TimeValue64, inDuration: *const TimeValue64) -> u32; }
    let __r = QTSPresSetActiveSegment(inPresentation, inStream, inStartTime, inDuration);
    __r as OSErr
}

/// `QTSPresSetClip`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetClip(inPresentation: QTSPresentation, inStream: QTSStream, inClip: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetClip")] fn QTSPresSetClip(inPresentation: QTSPresentation, inStream: QTSStream, inClip: RgnHandle) -> u32; }
    let __r = QTSPresSetClip(inPresentation, inStream, inClip);
    __r as OSErr
}

/// `QTSPresSetDimensions`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetDimensions(inPresentation: QTSPresentation, inStream: QTSStream, inWidth: Fixed, inHeight: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetDimensions")] fn QTSPresSetDimensions(inPresentation: QTSPresentation, inStream: QTSStream, inWidth: Fixed, inHeight: Fixed) -> u32; }
    let __r = QTSPresSetDimensions(inPresentation, inStream, inWidth, inHeight);
    __r as OSErr
}

/// `QTSPresSetEnable`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetEnable(inPresentation: QTSPresentation, inStream: QTSStream, inEnableMode: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetEnable")] fn QTSPresSetEnable(inPresentation: QTSPresentation, inStream: QTSStream, inEnableMode: Boolean) -> u32; }
    let __r = QTSPresSetEnable(inPresentation, inStream, inEnableMode);
    __r as OSErr
}

/// `QTSPresSetFlags`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetFlags(inPresentation: QTSPresentation, inFlags: SInt32, inFlagsMask: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetFlags")] fn QTSPresSetFlags(inPresentation: QTSPresentation, inFlags: SInt32, inFlagsMask: SInt32) -> u32; }
    let __r = QTSPresSetFlags(inPresentation, inFlags, inFlagsMask);
    __r as OSErr
}

/// `QTSPresSetGWorld`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetGWorld(inPresentation: QTSPresentation, inStream: QTSStream, inGWorld: CGrafPtr, inGDHandle: GDHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetGWorld")] fn QTSPresSetGWorld(inPresentation: QTSPresentation, inStream: QTSStream, inGWorld: CGrafPtr, inGDHandle: GDHandle) -> u32; }
    let __r = QTSPresSetGWorld(inPresentation, inStream, inGWorld, inGDHandle);
    __r as OSErr
}

/// `QTSPresSetGraphicsMode`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetGraphicsMode(inPresentation: QTSPresentation, inStream: QTSStream, inMode: INTEGER, inOpColor: *const RGBColor) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetGraphicsMode")] fn QTSPresSetGraphicsMode(inPresentation: QTSPresentation, inStream: QTSStream, inMode: INTEGER, inOpColor: *const RGBColor) -> u32; }
    let __r = QTSPresSetGraphicsMode(inPresentation, inStream, inMode, inOpColor);
    __r as OSErr
}

/// `QTSPresSetInfo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetInfo(inPresentation: QTSPresentation, inStream: QTSStream, inSelector: OSType, ioParam: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetInfo")] fn QTSPresSetInfo(inPresentation: QTSPresentation, inStream: QTSStream, inSelector: OSType, ioParam: *mut c_void) -> u32; }
    let __r = QTSPresSetInfo(inPresentation, inStream, inSelector, ioParam);
    __r as OSErr
}

/// `QTSPresSetMatrix`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetMatrix(inPresentation: QTSPresentation, inStream: QTSStream, inMatrix: *const MatrixRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetMatrix")] fn QTSPresSetMatrix(inPresentation: QTSPresentation, inStream: QTSStream, inMatrix: *const MatrixRecord) -> u32; }
    let __r = QTSPresSetMatrix(inPresentation, inStream, inMatrix);
    __r as OSErr
}

/// `QTSPresSetNotificationProc`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetNotificationProc(inPresentation: QTSPresentation, inNotificationProc: QTSNotificationUPP, inRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetNotificationProc")] fn QTSPresSetNotificationProc(inPresentation: QTSPresentation, inNotificationProc: QTSNotificationUPP, inRefCon: *mut c_void) -> u32; }
    let __r = QTSPresSetNotificationProc(inPresentation, inNotificationProc, inRefCon);
    __r as OSErr
}

/// `QTSPresSetPlayHints`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetPlayHints(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inFlagsMask: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetPlayHints")] fn QTSPresSetPlayHints(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inFlagsMask: SInt32) -> u32; }
    let __r = QTSPresSetPlayHints(inPresentation, inStream, inFlags, inFlagsMask);
    __r as OSErr
}

/// `QTSPresSetPreferredRate`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetPreferredRate(inPresentation: QTSPresentation, inRate: Fixed, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetPreferredRate")] fn QTSPresSetPreferredRate(inPresentation: QTSPresentation, inRate: Fixed, inFlags: SInt32) -> u32; }
    let __r = QTSPresSetPreferredRate(inPresentation, inRate, inFlags);
    __r as OSErr
}

/// `QTSPresSetPresenting`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetPresenting(inPresentation: QTSPresentation, inStream: QTSStream, inPresentingMode: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetPresenting")] fn QTSPresSetPresenting(inPresentation: QTSPresentation, inStream: QTSStream, inPresentingMode: Boolean) -> u32; }
    let __r = QTSPresSetPresenting(inPresentation, inStream, inPresentingMode);
    __r as OSErr
}

/// `QTSPresSetSettings`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetSettings(inPresentation: QTSPresentation, inStream: QTSStream, inSettings: QTAtomSpecPtr, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetSettings")] fn QTSPresSetSettings(inPresentation: QTSPresentation, inStream: QTSStream, inSettings: QTAtomSpecPtr, inFlags: SInt32) -> u32; }
    let __r = QTSPresSetSettings(inPresentation, inStream, inSettings, inFlags);
    __r as OSErr
}

/// `QTSPresSetVolumes`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSetVolumes(inPresentation: QTSPresentation, inStream: QTSStream, inLeftVolume: INTEGER, inRightVolume: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSetVolumes")] fn QTSPresSetVolumes(inPresentation: QTSPresentation, inStream: QTSStream, inLeftVolume: INTEGER, inRightVolume: INTEGER) -> u32; }
    let __r = QTSPresSetVolumes(inPresentation, inStream, inLeftVolume, inRightVolume);
    __r as OSErr
}

/// `QTSPresSettingsDialog`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSettingsDialog(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inFilterProc: QTSModalFilterUPP, inFilterProcRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSettingsDialog")] fn QTSPresSettingsDialog(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inFilterProc: QTSModalFilterUPP, inFilterProcRefCon: *mut c_void) -> u32; }
    let __r = QTSPresSettingsDialog(inPresentation, inStream, inFlags, inFilterProc, inFilterProcRefCon);
    __r as OSErr
}

/// `QTSPresSettingsDialogWithFilters`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSettingsDialogWithFilters(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inFilterProc: QTSModalFilterUPP, inFilterProcRefCon: *mut c_void, inPanelFilterProc: QTSPanelFilterUPP, inPanelFilterProcRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSettingsDialogWithFilters")] fn QTSPresSettingsDialogWithFilters(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32, inFilterProc: QTSModalFilterUPP, inFilterProcRefCon: *mut c_void, inPanelFilterProc: QTSPanelFilterUPP, inPanelFilterProcRefCon: *mut c_void) -> u32; }
    let __r = QTSPresSettingsDialogWithFilters(inPresentation, inStream, inFlags, inFilterProc, inFilterProcRefCon, inPanelFilterProc, inPanelFilterProcRefCon);
    __r as OSErr
}

/// `QTSPresSkipTo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSkipTo(inPresentation: QTSPresentation, inTimeValue: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSkipTo")] fn QTSPresSkipTo(inPresentation: QTSPresentation, inTimeValue: UInt32) -> u32; }
    let __r = QTSPresSkipTo(inPresentation, inTimeValue);
    __r as OSErr
}

/// `QTSPresSkipTo64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresSkipTo64(inPresentation: QTSPresentation, inTimeValue: *const TimeValue64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresSkipTo64")] fn QTSPresSkipTo64(inPresentation: QTSPresentation, inTimeValue: *const TimeValue64) -> u32; }
    let __r = QTSPresSkipTo64(inPresentation, inTimeValue);
    __r as OSErr
}

/// `QTSPresStart`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresStart(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresStart")] fn QTSPresStart(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32) -> u32; }
    let __r = QTSPresStart(inPresentation, inStream, inFlags);
    __r as OSErr
}

/// `QTSPresStop`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSPresStop(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSPresStop")] fn QTSPresStop(inPresentation: QTSPresentation, inStream: QTSStream, inFlags: SInt32) -> u32; }
    let __r = QTSPresStop(inPresentation, inStream, inFlags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSReleaseMemPtr`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSReleaseMemPtr")] pub fn QTSReleaseMemPtr(inMemPtr: QTSMemPtr, inFlags: SInt32);
}

/// `QTSSetNetworkAppName`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSSetNetworkAppName(inAppName: *const c_char, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSetNetworkAppName")] fn QTSSetNetworkAppName(inAppName: *const c_char, inFlags: SInt32) -> u32; }
    let __r = QTSSetNetworkAppName(inAppName, inFlags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerGetEnable`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerGetEnable")] pub fn QTSSourcerGetEnable(inSourcer: QTSSourcer, outEnableMode: *mut Boolean, inFlags: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerGetInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerGetInfo")] pub fn QTSSourcerGetInfo(inSourcer: QTSSourcer, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerGetTimeScale`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerGetTimeScale")] pub fn QTSSourcerGetTimeScale(inSourcer: QTSSourcer, outTimeScale: *mut TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerIdle`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerIdle")] pub fn QTSSourcerIdle(inSourcer: QTSSourcer, inTime: *const TimeValue64, inFlags: SInt32, outFlags: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerSetEnable`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerSetEnable")] pub fn QTSSourcerSetEnable(inSourcer: QTSSourcer, inEnableMode: Boolean, inFlags: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerSetInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerSetInfo")] pub fn QTSSourcerSetInfo(inSourcer: QTSSourcer, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSSourcerSetTimeScale`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSSourcerSetTimeScale")] pub fn QTSSourcerSetTimeScale(inSourcer: QTSSourcer, inTimeScale: TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSStatHelperGetNumStats`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSStatHelperGetNumStats")] pub fn QTSStatHelperGetNumStats(inStatHelper: QTSStatHelper) -> UInt32;
}

/// `QTSStatHelperGetStats`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSStatHelperGetStats(inStatHelper: QTSStatHelper) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSStatHelperGetStats")] fn QTSStatHelperGetStats(inStatHelper: QTSStatHelper) -> u32; }
    let __r = QTSStatHelperGetStats(inStatHelper);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBAddPacketSampleData64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBAddPacketSampleData64")] pub fn RTPPBAddPacketSampleData64(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inSampleDataParams: *mut RTPMPSampleDataParams, inSampleOffset: *const UInt64, inSampleDataLength: UInt32, outDataRef: *mut RTPPacketRepeatedDataRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBAddRepeatPacket`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBAddRepeatPacket")] pub fn RTPPBAddRepeatPacket(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inTransmissionOffset: TimeValue, inSequenceNumber: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBGetCallback`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBGetCallback")] pub fn RTPPBGetCallback(rtpb: RTPPacketBuilder, outCallback: *mut RTPPBCallbackUPP, outRefCon: *mut *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBGetInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBGetInfo")] pub fn RTPPBGetInfo(rtpb: RTPPacketBuilder, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBGetPacketSequenceNumber`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBGetPacketSequenceNumber")] pub fn RTPPBGetPacketSequenceNumber(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, outSequenceNumber: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBGetPacketTimeStampOffset`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBGetPacketTimeStampOffset")] pub fn RTPPBGetPacketTimeStampOffset(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, outTimeStampOffset: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBGetSampleData`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBGetSampleData")] pub fn RTPPBGetSampleData(rtpb: RTPPacketBuilder, inParams: *mut RTPMPSampleDataParams, inStartOffset: *const UInt64, outDataBuffer: *mut UInt8, inBytesToRead: UInt32, outBytesRead: *mut UInt32, outFlags: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBSetCallback`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBSetCallback")] pub fn RTPPBSetCallback(rtpb: RTPPacketBuilder, inCallback: RTPPBCallbackUPP, inRefCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBSetInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBSetInfo")] pub fn RTPPBSetInfo(rtpb: RTPPacketBuilder, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBSetPacketSequenceNumber`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBSetPacketSequenceNumber")] pub fn RTPPBSetPacketSequenceNumber(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inSequenceNumber: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBSetPacketTimeStampOffset`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBSetPacketTimeStampOffset")] pub fn RTPPBSetPacketTimeStampOffset(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inTimeStampOffset: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmClearCachedPackets`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmClearCachedPackets")] pub fn RTPRssmClearCachedPackets(rtpr: RTPReassembler, inFlags: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmGetStreamHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmGetStreamHandler")] pub fn RTPRssmGetStreamHandler(rtpr: RTPReassembler, outStreamHandler: *mut ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSendStreamBufferRange`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSendStreamBufferRange")] pub fn RTPRssmSendStreamBufferRange(rtpr: RTPReassembler, inParams: *mut RTPSendStreamBufferRangeParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSetStreamHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSetStreamHandler")] pub fn RTPRssmSetStreamHandler(rtpr: RTPReassembler, inStreamHandler: ComponentInstance) -> ComponentResult;
}

/// `TerminateQTS`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TerminateQTS() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TerminateQTS")] fn TerminateQTS() -> u32; }
    let __r = TerminateQTS();
    __r as OSErr
}

/// `CanQuickTimeOpenFile`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CanQuickTimeOpenFile(fileSpec: FSSpecPtr, fileType: OSType, fileNameExtension: OSType, outCanOpenWithGraphicsImporter: *mut Boolean, outCanOpenAsMovie: *mut Boolean, outPreferGraphicsImporter: *mut Boolean, inFlags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CanQuickTimeOpenFile")] fn CanQuickTimeOpenFile(fileSpec: FSSpecPtr, fileType: OSType, fileNameExtension: OSType, outCanOpenWithGraphicsImporter: *mut Boolean, outCanOpenAsMovie: *mut Boolean, outPreferGraphicsImporter: *mut Boolean, inFlags: UInt32) -> u32; }
    let __r = CanQuickTimeOpenFile(fileSpec, fileType, fileNameExtension, outCanOpenWithGraphicsImporter, outCanOpenAsMovie, outPreferGraphicsImporter, inFlags);
    __r as OSErr
}

/// `GetMovieDataSize64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieDataSize64(theMovie: Movie, startTime: TimeValue, duration: TimeValue, dataSize: *mut wide) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieDataSize64")] fn GetMovieDataSize64(theMovie: Movie, startTime: TimeValue, duration: TimeValue, dataSize: *mut wide) -> u32; }
    let __r = GetMovieDataSize64(theMovie, startTime, duration, dataSize);
    __r as OSErr
}

/// `GetTrackDataSize64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTrackDataSize64(theTrack: Track, startTime: TimeValue, duration: TimeValue, dataSize: *mut wide) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackDataSize64")] fn GetTrackDataSize64(theTrack: Track, startTime: TimeValue, duration: TimeValue, dataSize: *mut wide) -> u32; }
    let __r = GetTrackDataSize64(theTrack, startTime, duration, dataSize);
    __r as OSErr
}

/// `ICMDecompressCompleteS`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMDecompressCompleteS(seqID: ImageSequence, err: OSErr, flag: INTEGER, completionRtn: ICMCompletionProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMDecompressCompleteS")] fn ICMDecompressCompleteS(seqID: ImageSequence, err: OSErr, flag: INTEGER, completionRtn: ICMCompletionProcRecordPtr) -> u32; }
    let __r = ICMDecompressCompleteS(seqID, err, flag, completionRtn);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecPreDecompress`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecPreDecompress")] pub fn ImageCodecPreDecompress(ci: ComponentInstance, params: *mut CodecDecompressParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecRequestGammaLevel`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecRequestGammaLevel")] pub fn ImageCodecRequestGammaLevel(ci: ComponentInstance, srcGammaLevel: Fixed, dstGammaLevel: Fixed, codecCanMatch: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartInstrumentNumberInterruptSafe`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartInstrumentNumberInterruptSafe")] pub fn MusicSetPartInstrumentNumberInterruptSafe(mc: MusicComponent, part: i32, instrumentNumber: i32) -> ComponentResult;
}

/// `PrePrerollMovie`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrePrerollMovie(m: Movie, time: TimeValue, rate: Fixed, proc: MoviePrePrerollCompleteUPP, refcon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrePrerollMovie")] fn PrePrerollMovie(m: Movie, time: TimeValue, rate: Fixed, proc: MoviePrePrerollCompleteUPP, refcon: *mut c_void) -> u32; }
    let __r = PrePrerollMovie(m, time, rate, proc, refcon);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCCompressSequenceFrameAsync`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCCompressSequenceFrameAsync")] pub fn SCCompressSequenceFrameAsync(ci: ComponentInstance, src: PixMapHandle, srcRect: *const Rect, data: *mut Handle, dataSize: *mut i32, notSyncFlag: *mut INTEGER, asyncCompletionProc: ICMCompletionProcRecordPtr) -> ComponentResult;
}

/// `QTSStatHelperNext`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSStatHelperNext(inStatHelper: QTSStatHelper, ioParams: *mut QTSStatHelperNextParams) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSStatHelperNext")] fn QTSStatHelperNext(inStatHelper: QTSStatHelper, ioParams: *mut QTSStatHelperNextParams) -> u32; }
    let __r = QTSStatHelperNext(inStatHelper, ioParams);
    __r as Boolean
}

/// `QTSStatHelperResetIter`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSStatHelperResetIter(inStatHelper: QTSStatHelper) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSStatHelperResetIter")] fn QTSStatHelperResetIter(inStatHelper: QTSStatHelper) -> u32; }
    let __r = QTSStatHelperResetIter(inStatHelper);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QADrawContextDelete`, from the SDK's `RAVE`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QADrawContextDelete")] pub fn QADrawContextDelete(drawContext: *mut TQADrawContext);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QAEngineEnable`, from the SDK's `RAVE`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QAEngineEnable")] pub fn QAEngineEnable(vendorID: i32, engineID: i32) -> TQAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QAEngineDisable`, from the SDK's `RAVE`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QAEngineDisable")] pub fn QAEngineDisable(vendorID: i32, engineID: i32) -> TQAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QARegisterEngine`, from the SDK's `RAVE`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QARegisterEngine")] pub fn QARegisterEngine(engineGetMethod: TQAEngineGetMethod) -> TQAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QARegisterDrawMethod`, from the SDK's `RAVE`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QARegisterDrawMethod")] pub fn QARegisterDrawMethod(drawContext: *mut TQADrawContext, methodTag: TQADrawMethodTag, method: TQADrawMethod) -> TQAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetResLoad` (trap `0xA99B`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetResLoad")] pub fn SetResLoad(load: Boolean);
}
/// `SetResLoad` (trap `0xA99B`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetResLoad(load: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0xA99B",
        a0 = in(reg_data) load as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CountResources` (trap `0xA99C`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountResources(typ: ResType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountResources")] fn CountResources(typ: ResType) -> u32; }
    let __r = CountResources(typ);
    __r as INTEGER
}
/// `CountResources` (trap `0xA99C`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountResources(typ: ResType) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA99C",
        "move.w (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `Count1Resources` (trap `0xA80D`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Count1Resources(typ: ResType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Count1Resources")] fn Count1Resources(typ: ResType) -> u32; }
    let __r = Count1Resources(typ);
    __r as INTEGER
}
/// `Count1Resources` (trap `0xA80D`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Count1Resources(typ: ResType) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA80D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIndResource` (trap `0xA99D`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndResource")] pub fn GetIndResource(typ: ResType, indx: INTEGER) -> Handle;
}
/// `GetIndResource` (trap `0xA99D`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndResource(typ: ResType, indx: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA99D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) indx as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Get1IndResource` (trap `0xA80E`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Get1IndResource")] pub fn Get1IndResource(typ: ResType, i: INTEGER) -> Handle;
}
/// `Get1IndResource` (trap `0xA80E`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Get1IndResource(typ: ResType, i: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA80E",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) i as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetResource` (trap `0xA9A0`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetResource")] pub fn GetResource(typ: ResType, id: INTEGER) -> Handle;
}
/// `GetResource` (trap `0xA9A0`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetResource(typ: ResType, id: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA9A0",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Get1Resource` (trap `0xA81F`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Get1Resource")] pub fn Get1Resource(typ: ResType, id: INTEGER) -> Handle;
}
/// `Get1Resource` (trap `0xA81F`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Get1Resource(typ: ResType, id: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA81F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNamedResource` (trap `0xA9A1`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNamedResource")] pub fn GetNamedResource(typ: ResType, nam: ConstStringPtr) -> Handle;
}
/// `GetNamedResource` (trap `0xA9A1`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNamedResource(typ: ResType, nam: ConstStringPtr) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9A1",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) nam as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Get1NamedResource` (trap `0xA820`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Get1NamedResource")] pub fn Get1NamedResource(typ: ResType, s: ConstStringPtr) -> Handle;
}
/// `Get1NamedResource` (trap `0xA820`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Get1NamedResource(typ: ResType, s: ConstStringPtr) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA820",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LoadResource` (trap `0xA9A2`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LoadResource")] pub fn LoadResource(res: Handle);
}
/// `LoadResource` (trap `0xA9A2`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoadResource(res: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9A2",
        a0 = in(reg) res as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReleaseResource` (trap `0xA9A3`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReleaseResource")] pub fn ReleaseResource(res: Handle);
}
/// `ReleaseResource` (trap `0xA9A3`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReleaseResource(res: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9A3",
        a0 = in(reg) res as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DetachResource` (trap `0xA992`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DetachResource")] pub fn DetachResource(res: Handle);
}
/// `DetachResource` (trap `0xA992`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DetachResource(res: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA992",
        a0 = in(reg) res as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `UniqueID` (trap `0xA9C1`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UniqueID(typ: ResType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UniqueID")] fn UniqueID(typ: ResType) -> u32; }
    let __r = UniqueID(typ);
    __r as INTEGER
}
/// `UniqueID` (trap `0xA9C1`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UniqueID(typ: ResType) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9C1",
        "move.w (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `Unique1ID` (trap `0xA810`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Unique1ID(typ: ResType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Unique1ID")] fn Unique1ID(typ: ResType) -> u32; }
    let __r = Unique1ID(typ);
    __r as INTEGER
}
/// `Unique1ID` (trap `0xA810`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Unique1ID(typ: ResType) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA810",
        "move.w (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetResInfo` (trap `0xA9A8`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetResInfo")] pub fn GetResInfo(res: Handle, id1: *mut INTEGER, typ: *mut ResType, name: StringPtr);
}
/// `GetResInfo` (trap `0xA9A8`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetResInfo(res: Handle, id1: *mut INTEGER, typ: *mut ResType, name: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA9A8",
        a0 = in(reg) res as usize as u32,
        a1 = in(reg) id1 as usize as u32,
        a2 = in(reg) typ as usize as u32,
        a3 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetResAttrs` (trap `0xA9A6`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetResAttrs(res: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetResAttrs")] fn GetResAttrs(res: Handle) -> u32; }
    let __r = GetResAttrs(res);
    __r as INTEGER
}
/// `GetResAttrs` (trap `0xA9A6`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetResAttrs(res: Handle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9A6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) res as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetResourceSizeOnDisk` (trap `0xA9A5`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetResourceSizeOnDisk")] pub fn GetResourceSizeOnDisk(res: Handle) -> LONGINT;
}
/// `GetResourceSizeOnDisk` (trap `0xA9A5`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetResourceSizeOnDisk(res: Handle) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9A5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) res as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

/// `CountTypes` (trap `0xA99E`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountTypes() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountTypes")] fn CountTypes() -> u32; }
    let __r = CountTypes();
    __r as INTEGER
}
/// `CountTypes` (trap `0xA99E`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountTypes() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA99E",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `Count1Types` (trap `0xA81C`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Count1Types() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Count1Types")] fn Count1Types() -> u32; }
    let __r = Count1Types();
    __r as INTEGER
}
/// `Count1Types` (trap `0xA81C`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Count1Types() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA81C",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIndType` (trap `0xA99F`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndType")] pub fn GetIndType(typ: *mut ResType, indx: INTEGER);
}
/// `GetIndType` (trap `0xA99F`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndType(typ: *mut ResType, indx: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA99F",
        a0 = in(reg) typ as usize as u32,
        a1 = in(reg) indx as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Get1IndType` (trap `0xA80F`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Get1IndType")] pub fn Get1IndType(typ: *mut ResType, indx: INTEGER);
}
/// `Get1IndType` (trap `0xA80F`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Get1IndType(typ: *mut ResType, indx: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA80F",
        a0 = in(reg) typ as usize as u32,
        a1 = in(reg) indx as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMaxResourceSize` (trap `0xA821`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMaxResourceSize")] pub fn GetMaxResourceSize(h: Handle) -> LONGINT;
}
/// `GetMaxResourceSize` (trap `0xA821`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMaxResourceSize(h: Handle) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA821",
        "move.l (%sp)+, %d0",
        a0 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RsrcMapEntry` (trap `0xA9C5`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RsrcMapEntry")] pub fn RsrcMapEntry(h: Handle) -> LONGINT;
}
/// `RsrcMapEntry` (trap `0xA9C5`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RsrcMapEntry(h: Handle) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9C5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RGetResource` (trap `0xA80C`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RGetResource")] pub fn RGetResource(typ: ResType, id: INTEGER) -> Handle;
}
/// `RGetResource` (trap `0xA80C`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RGetResource(typ: ResType, id: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA80C",
        "move.l (%sp)+, %d0",
        a0 = in(reg) typ as u32,
        a1 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `InitResources` (trap `0xA995`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitResources() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitResources")] fn InitResources() -> u32; }
    let __r = InitResources();
    __r as INTEGER
}
/// `InitResources` (trap `0xA995`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitResources() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA995",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RsrcZoneInit` (trap `0xA996`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RsrcZoneInit")] pub fn RsrcZoneInit();
}
/// `RsrcZoneInit` (trap `0xA996`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RsrcZoneInit() {
    ::core::arch::asm!(
        ".short 0xA996",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `ResError` (trap `0xA9AF`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ResError() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResError")] fn ResError() -> u32; }
    let __r = ResError();
    __r as INTEGER
}
/// `ResError` (trap `0xA9AF`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResError() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA9AF",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `GetResFileAttrs` (trap `0xA9F6`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetResFileAttrs(rn: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetResFileAttrs")] fn GetResFileAttrs(rn: INTEGER) -> u32; }
    let __r = GetResFileAttrs(rn);
    __r as INTEGER
}
/// `GetResFileAttrs` (trap `0xA9F6`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetResFileAttrs(rn: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9F6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) rn as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetResFileAttrs` (trap `0xA9F7`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetResFileAttrs")] pub fn SetResFileAttrs(rn: INTEGER, attrs: INTEGER);
}
/// `SetResFileAttrs` (trap `0xA9F7`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetResFileAttrs(rn: INTEGER, attrs: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA9F7",
        a0 = in(reg) rn as u16,
        a1 = in(reg) attrs as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetResInfo` (trap `0xA9A9`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetResInfo")] pub fn SetResInfo(res: Handle, id: INTEGER, name: ConstStringPtr);
}
/// `SetResInfo` (trap `0xA9A9`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetResInfo(res: Handle, id: INTEGER, name: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9A9",
        a0 = in(reg) res as usize as u32,
        a1 = in(reg) id as u16,
        a2 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetResAttrs` (trap `0xA9A7`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetResAttrs")] pub fn SetResAttrs(res: Handle, attrs: INTEGER);
}
/// `SetResAttrs` (trap `0xA9A7`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetResAttrs(res: Handle, attrs: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA9A7",
        a0 = in(reg) res as usize as u32,
        a1 = in(reg) attrs as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ChangedResource` (trap `0xA9AA`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ChangedResource")] pub fn ChangedResource(res: Handle);
}
/// `ChangedResource` (trap `0xA9AA`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ChangedResource(res: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9AA",
        a0 = in(reg) res as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddResource` (trap `0xA9AB`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddResource")] pub fn AddResource(data: Handle, typ: ResType, id: INTEGER, name: ConstStringPtr);
}
/// `AddResource` (trap `0xA9AB`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddResource(data: Handle, typ: ResType, id: INTEGER, name: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA9AB",
        a0 = in(reg) data as usize as u32,
        a1 = in(reg) typ as u32,
        a2 = in(reg) id as u16,
        a3 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveResource` (trap `0xA9AD`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveResource")] pub fn RemoveResource(res: Handle);
}
/// `RemoveResource` (trap `0xA9AD`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveResource(res: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9AD",
        a0 = in(reg) res as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpdateResFile` (trap `0xA999`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateResFile")] pub fn UpdateResFile(rn: INTEGER);
}
/// `UpdateResFile` (trap `0xA999`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateResFile(rn: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA999",
        a0 = in(reg) rn as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WriteResource` (trap `0xA9B0`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WriteResource")] pub fn WriteResource(res: Handle);
}
/// `WriteResource` (trap `0xA9B0`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WriteResource(res: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9B0",
        a0 = in(reg) res as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetResPurge` (trap `0xA993`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetResPurge")] pub fn SetResPurge(install: Boolean);
}
/// `SetResPurge` (trap `0xA993`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetResPurge(install: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0xA993",
        a0 = in(reg_data) install as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateResFile` (trap `0xA9B1`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateResFile")] pub fn CreateResFile(fn_: ConstStringPtr);
}
/// `CreateResFile` (trap `0xA9B1`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CreateResFile(fn_: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9B1",
        a0 = in(reg) fn_ as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `OpenRFPerm` (trap `0xA9C4`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenRFPerm(fn_: ConstStringPtr, vref: INTEGER, perm: Byte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenRFPerm")] fn OpenRFPerm(fn_: ConstStringPtr, vref: INTEGER, perm: Byte) -> u32; }
    let __r = OpenRFPerm(fn_, vref, perm);
    __r as INTEGER
}
/// `OpenRFPerm` (trap `0xA9C4`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenRFPerm(fn_: ConstStringPtr, vref: INTEGER, perm: Byte) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xA9C4",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fn_ as usize as u32,
        a1 = in(reg) vref as u16,
        a2 = in(reg_data) perm as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `OpenResFile` (trap `0xA997`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenResFile(fn_: ConstStringPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenResFile")] fn OpenResFile(fn_: ConstStringPtr) -> u32; }
    let __r = OpenResFile(fn_);
    __r as INTEGER
}
/// `OpenResFile` (trap `0xA997`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenResFile(fn_: ConstStringPtr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA997",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fn_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloseResFile` (trap `0xA99A`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseResFile")] pub fn CloseResFile(rn: INTEGER);
}
/// `CloseResFile` (trap `0xA99A`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseResFile(rn: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA99A",
        a0 = in(reg) rn as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CurResFile` (trap `0xA994`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CurResFile() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurResFile")] fn CurResFile() -> u32; }
    let __r = CurResFile();
    __r as INTEGER
}
/// `CurResFile` (trap `0xA994`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CurResFile() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0xA994",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `HomeResFile` (trap `0xA9A4`), from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HomeResFile(res: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HomeResFile")] fn HomeResFile(res: Handle) -> u32; }
    let __r = HomeResFile(res);
    __r as INTEGER
}
/// `HomeResFile` (trap `0xA9A4`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HomeResFile(res: Handle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9A4",
        "move.w (%sp)+, %d0",
        a0 = in(reg) res as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UseResFile` (trap `0xA998`), from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UseResFile")] pub fn UseResFile(rn: INTEGER);
}
/// `UseResFile` (trap `0xA998`), from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UseResFile(rn: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA998",
        a0 = in(reg) rn as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReadPartialResource`, from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReadPartialResource")] pub fn ReadPartialResource(resource: Handle, offset: i32, buffer: Ptr, count: i32);
}
/// `ReadPartialResource`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReadPartialResource(resource: Handle, offset: i32, buffer: Ptr, count: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7001, 0xA822",
        a0 = in(reg) resource as usize as u32,
        a1 = in(reg) offset as u32,
        a2 = in(reg) buffer as usize as u32,
        a3 = in(reg) count as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WritePartialResource`, from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WritePartialResource")] pub fn WritePartialResource(resource: Handle, offset: i32, buffer: Ptr, count: i32);
}
/// `WritePartialResource`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WritePartialResource(resource: Handle, offset: i32, buffer: Ptr, count: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7002, 0xA822",
        a0 = in(reg) resource as usize as u32,
        a1 = in(reg) offset as u32,
        a2 = in(reg) buffer as usize as u32,
        a3 = in(reg) count as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetResourceSize`, from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetResourceSize")] pub fn SetResourceSize(resource: Handle, size: i32);
}
/// `SetResourceSize`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetResourceSize(resource: Handle, size: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7003, 0xA822",
        a0 = in(reg) resource as usize as u32,
        a1 = in(reg) size as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNextFOND`, from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextFOND")] pub fn GetNextFOND(fondHandle: Handle) -> Handle;
}
/// `GetNextFOND`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextFOND(fondHandle: Handle) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700A, 0xA822",
        "move.l (%sp)+, %d0",
        a0 = in(reg) fondHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `FSOpenResFile`, from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSOpenResFile(ref_: *const FSRef, permission: SInt8) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSOpenResFile")] fn FSOpenResFile(ref_: *const FSRef, permission: SInt8) -> u32; }
    let __r = FSOpenResFile(ref_, permission);
    __r as INTEGER
}
/// `FSOpenResFile`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSOpenResFile(ref_: *const FSRef, permission: SInt8) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7013, 0xA822",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ref_ as usize as u32,
        a1 = in(reg_data) permission as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FSCreateResFile`, from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCreateResFile")] pub fn FSCreateResFile(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec);
}
/// `FSCreateResFile`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSCreateResFile(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec) {
    let __a: [u32; 7] = [parentRef as usize as u32, nameLength as u32, name as usize as u32, whichInfo as u32, catalogInfo as usize as u32, newRef as usize as u32, newSpec as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x7014, 0xA822",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FSCreateResourceFile`, from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCreateResourceFile(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, forkNameLength: UniCharCount, forkName: *const UniChar, newRef: *mut FSRef, newSpec: *mut FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCreateResourceFile")] fn FSCreateResourceFile(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, forkNameLength: UniCharCount, forkName: *const UniChar, newRef: *mut FSRef, newSpec: *mut FSSpec) -> u32; }
    let __r = FSCreateResourceFile(parentRef, nameLength, name, whichInfo, catalogInfo, forkNameLength, forkName, newRef, newSpec);
    __r as OSErr
}

/// `FSOpenResourceFile`, from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSOpenResourceFile(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar, permissions: SInt8, refNum: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSOpenResourceFile")] fn FSOpenResourceFile(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar, permissions: SInt8, refNum: *mut SInt16) -> u32; }
    let __r = FSOpenResourceFile(ref_, forkNameLength, forkName, permissions, refNum);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempInsertROMMap`, from the SDK's `ResourceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempInsertROMMap")] pub fn TempInsertROMMap(tempResLoad: Boolean);
}
/// `TempInsertROMMap`, from the SDK's `ResourceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TempInsertROMMap(tempResLoad: Boolean) {
    extern "C" { fn __mtb_TempInsertROMMap(_a0: u32); }
    __mtb_TempInsertROMMap(tempResLoad as u32);
}

/// `FSpResourceFileAlreadyOpen`, from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpResourceFileAlreadyOpen(resourceFile: *const FSSpec, inChain: *mut Boolean, refNum: *mut SInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpResourceFileAlreadyOpen")] fn FSpResourceFileAlreadyOpen(resourceFile: *const FSSpec, inChain: *mut Boolean, refNum: *mut SInt16) -> u32; }
    let __r = FSpResourceFileAlreadyOpen(resourceFile, inChain, refNum);
    __r as Boolean
}
/// `FSpResourceFileAlreadyOpen`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpResourceFileAlreadyOpen(resourceFile: *const FSSpec, inChain: *mut Boolean, refNum: *mut SInt16) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7010, 0xA822",
        "move.w (%sp)+, %d0",
        a0 = in(reg) resourceFile as usize as u32,
        a1 = in(reg) inChain as usize as u32,
        a2 = in(reg) refNum as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `FSResourceFileAlreadyOpen`, from the SDK's `ResourceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSResourceFileAlreadyOpen(resourceFileRef: *const FSRef, inChain: *mut Boolean, refNum: *mut SInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSResourceFileAlreadyOpen")] fn FSResourceFileAlreadyOpen(resourceFileRef: *const FSRef, inChain: *mut Boolean, refNum: *mut SInt16) -> u32; }
    let __r = FSResourceFileAlreadyOpen(resourceFileRef, inChain, refNum);
    __r as Boolean
}
/// `FSResourceFileAlreadyOpen`, from the SDK's `ResourceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSResourceFileAlreadyOpen(resourceFileRef: *const FSRef, inChain: *mut Boolean, refNum: *mut SInt16) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7015, 0xA822",
        "move.w (%sp)+, %d0",
        a0 = in(reg) resourceFileRef as usize as u32,
        a1 = in(reg) inChain as usize as u32,
        a2 = in(reg) refNum as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `SCSIReset`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIReset() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIReset")] fn SCSIReset() -> u32; }
    let __r = SCSIReset();
    __r as OSErr
}
/// `SCSIReset`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIReset() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x3F3C, 0x0000, 0xA815",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIGet`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIGet() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIGet")] fn SCSIGet() -> u32; }
    let __r = SCSIGet();
    __r as OSErr
}
/// `SCSIGet`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIGet() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x3F3C, 0x0001, 0xA815",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSISelect`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSISelect(targetID: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSISelect")] fn SCSISelect(targetID: INTEGER) -> u32; }
    let __r = SCSISelect(targetID);
    __r as OSErr
}
/// `SCSISelect`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSISelect(targetID: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x0002, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) targetID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSICmd`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSICmd(buffer: Ptr, count: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSICmd")] fn SCSICmd(buffer: Ptr, count: INTEGER) -> u32; }
    let __r = SCSICmd(buffer, count);
    __r as OSErr
}
/// `SCSICmd`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSICmd(buffer: Ptr, count: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x3F3C, 0x0003, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) buffer as usize as u32,
        a1 = in(reg) count as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIRead`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIRead(tibPtr: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIRead")] fn SCSIRead(tibPtr: Ptr) -> u32; }
    let __r = SCSIRead(tibPtr);
    __r as OSErr
}
/// `SCSIRead`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIRead(tibPtr: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0005, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tibPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIRBlind`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIRBlind(tibPtr: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIRBlind")] fn SCSIRBlind(tibPtr: Ptr) -> u32; }
    let __r = SCSIRBlind(tibPtr);
    __r as OSErr
}
/// `SCSIRBlind`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIRBlind(tibPtr: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0008, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tibPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIWrite`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIWrite(tibPtr: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIWrite")] fn SCSIWrite(tibPtr: Ptr) -> u32; }
    let __r = SCSIWrite(tibPtr);
    __r as OSErr
}
/// `SCSIWrite`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIWrite(tibPtr: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tibPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIWBlind`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIWBlind(tibPtr: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIWBlind")] fn SCSIWBlind(tibPtr: Ptr) -> u32; }
    let __r = SCSIWBlind(tibPtr);
    __r as OSErr
}
/// `SCSIWBlind`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIWBlind(tibPtr: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0009, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tibPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIComplete`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIComplete(stat: *mut INTEGER, message: *mut INTEGER, wait: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIComplete")] fn SCSIComplete(stat: *mut INTEGER, message: *mut INTEGER, wait: u32) -> u32; }
    let __r = SCSIComplete(stat, message, wait);
    __r as OSErr
}
/// `SCSIComplete`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIComplete(stat: *mut INTEGER, message: *mut INTEGER, wait: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0004, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) stat as usize as u32,
        a1 = in(reg) message as usize as u32,
        a2 = in(reg) wait as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIStat`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIStat() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIStat")] fn SCSIStat() -> u32; }
    let __r = SCSIStat();
    __r as INTEGER
}
/// `SCSIStat`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIStat() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x3F3C, 0x000A, 0xA815",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `SCSISelAtn`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSISelAtn(targetID: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSISelAtn")] fn SCSISelAtn(targetID: INTEGER) -> u32; }
    let __r = SCSISelAtn(targetID);
    __r as OSErr
}
/// `SCSISelAtn`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSISelAtn(targetID: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x000B, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) targetID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIMsgIn`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIMsgIn(message: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIMsgIn")] fn SCSIMsgIn(message: *mut INTEGER) -> u32; }
    let __r = SCSIMsgIn(message);
    __r as OSErr
}
/// `SCSIMsgIn`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIMsgIn(message: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x000C, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) message as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIMsgOut`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIMsgOut(message: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIMsgOut")] fn SCSIMsgOut(message: INTEGER) -> u32; }
    let __r = SCSIMsgOut(message);
    __r as OSErr
}
/// `SCSIMsgOut`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIMsgOut(message: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x000D, 0xA815",
        "move.w (%sp)+, %d0",
        a0 = in(reg) message as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SCSIAction`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIAction(parameterBlock: *mut SCSI_PB) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIAction")] fn SCSIAction(parameterBlock: *mut SCSI_PB) -> u32; }
    let __r = SCSIAction(parameterBlock);
    __r as OSErr
}
/// `SCSIAction`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIAction(parameterBlock: *mut SCSI_PB) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA089",
        inout("a0") parameterBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCSIRegisterBus`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIRegisterBus(SIMinfoPtr: *mut SIMInitInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIRegisterBus")] fn SCSIRegisterBus(SIMinfoPtr: *mut SIMInitInfo) -> u32; }
    let __r = SCSIRegisterBus(SIMinfoPtr);
    __r as OSErr
}
/// `SCSIRegisterBus`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIRegisterBus(SIMinfoPtr: *mut SIMInitInfo) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA089",
        inout("a0") SIMinfoPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCSIDeregisterBus`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIDeregisterBus(parameterBlock: *mut SCSI_PB) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIDeregisterBus")] fn SCSIDeregisterBus(parameterBlock: *mut SCSI_PB) -> u32; }
    let __r = SCSIDeregisterBus(parameterBlock);
    __r as OSErr
}
/// `SCSIDeregisterBus`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIDeregisterBus(parameterBlock: *mut SCSI_PB) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7003, 0xA089",
        inout("a0") parameterBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCSIReregisterBus`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIReregisterBus(SIMinfoPtr: *mut SIMInitInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIReregisterBus")] fn SCSIReregisterBus(SIMinfoPtr: *mut SIMInitInfo) -> u32; }
    let __r = SCSIReregisterBus(SIMinfoPtr);
    __r as OSErr
}
/// `SCSIReregisterBus`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIReregisterBus(SIMinfoPtr: *mut SIMInitInfo) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7004, 0xA089",
        inout("a0") SIMinfoPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SCSIKillXPT`, from the SDK's `SCSI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SCSIKillXPT(SIMinfoPtr: *mut SIMInitInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSIKillXPT")] fn SCSIKillXPT(SIMinfoPtr: *mut SIMInitInfo) -> u32; }
    let __r = SCSIKillXPT(SIMinfoPtr);
    __r as OSErr
}
/// `SCSIKillXPT`, from the SDK's `SCSI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SCSIKillXPT(SIMinfoPtr: *mut SIMInitInfo) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA089",
        inout("a0") SIMinfoPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InfoScrap` (trap `0xA9F9`), from the SDK's `ScrapMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InfoScrap")] pub fn InfoScrap() -> PScrapStuff;
}
/// `InfoScrap` (trap `0xA9F9`), from the SDK's `ScrapMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InfoScrap() -> PScrapStuff {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA9F9",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PScrapStuff
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnloadScrap` (trap `0xA9FA`), from the SDK's `ScrapMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnloadScrap")] pub fn UnloadScrap() -> LONGINT;
}
/// `UnloadScrap` (trap `0xA9FA`), from the SDK's `ScrapMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnloadScrap() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA9FA",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LoadScrap` (trap `0xA9FB`), from the SDK's `ScrapMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LoadScrap")] pub fn LoadScrap() -> LONGINT;
}
/// `LoadScrap` (trap `0xA9FB`), from the SDK's `ScrapMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoadScrap() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA9FB",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ZeroScrap` (trap `0xA9FC`), from the SDK's `ScrapMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ZeroScrap")] pub fn ZeroScrap() -> LONGINT;
}
/// `ZeroScrap` (trap `0xA9FC`), from the SDK's `ScrapMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ZeroScrap() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA9FC",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PutScrap` (trap `0xA9FE`), from the SDK's `ScrapMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutScrap")] pub fn PutScrap(len: LONGINT, rest: ResType, p: Ptr) -> LONGINT;
}
/// `PutScrap` (trap `0xA9FE`), from the SDK's `ScrapMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PutScrap(len: LONGINT, rest: ResType, p: Ptr) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9FE",
        "move.l (%sp)+, %d0",
        a0 = in(reg) len as u32,
        a1 = in(reg) rest as u32,
        a2 = in(reg) p as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScrap` (trap `0xA9FD`), from the SDK's `ScrapMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScrap")] pub fn GetScrap(h: Handle, rest: ResType, off: *mut LONGINT) -> LONGINT;
}
/// `GetScrap` (trap `0xA9FD`), from the SDK's `ScrapMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetScrap(h: Handle, rest: ResType, off: *mut LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA9FD",
        "move.l (%sp)+, %d0",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) rest as u32,
        a2 = in(reg) off as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VisibleLength`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VisibleLength")] pub fn VisibleLength(textp: Ptr, len: LONGINT) -> LONGINT;
}
/// `VisibleLength`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VisibleLength(textp: Ptr, len: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x8408, 0x0028, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) textp as usize as u32,
        a1 = in(reg) len as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LongDateToSeconds`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LongDateToSeconds")] pub fn LongDateToSeconds(ldatep: *mut LongDateRec, secs_outp: *mut ULONGINT);
}
/// `LongDateToSeconds`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LongDateToSeconds(ldatep: *mut LongDateRec, secs_outp: *mut ULONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x8008, 0xFFF2, 0xA8B5",
        a0 = in(reg) ldatep as usize as u32,
        a1 = in(reg) secs_outp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LongSecondsToDate`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LongSecondsToDate")] pub fn LongSecondsToDate(secs_inp: *mut ULONGINT, ldatep: *mut LongDateRec);
}
/// `LongSecondsToDate`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LongSecondsToDate(secs_inp: *mut ULONGINT, ldatep: *mut LongDateRec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x8008, 0xFFF0, 0xA8B5",
        a0 = in(reg) secs_inp as usize as u32,
        a1 = in(reg) ldatep as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScriptManagerVariable`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScriptManagerVariable")] pub fn GetScriptManagerVariable(verb: INTEGER) -> LONGINT;
}
/// `GetScriptManagerVariable`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetScriptManagerVariable(verb: INTEGER) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x2F3C, 0x8402, 0x0008, 0xA8B5",
        "move.l (%sp)+, %d0",
        a0 = in(reg) verb as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

/// `SetScriptManagerVariable`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetScriptManagerVariable(verb: INTEGER, param: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetScriptManagerVariable")] fn SetScriptManagerVariable(verb: INTEGER, param: LONGINT) -> u32; }
    let __r = SetScriptManagerVariable(verb, param);
    __r as OSErr
}
/// `SetScriptManagerVariable`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetScriptManagerVariable(verb: INTEGER, param: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x8206, 0x000A, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) verb as u16,
        a1 = in(reg) param as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScriptVariable`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScriptVariable")] pub fn GetScriptVariable(script: INTEGER, verb: INTEGER) -> LONGINT;
}
/// `GetScriptVariable`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetScriptVariable(script: INTEGER, verb: INTEGER) -> LONGINT {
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
    __r as LONGINT
}

/// `SetScriptVariable`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetScriptVariable(script: INTEGER, verb: INTEGER, param: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetScriptVariable")] fn SetScriptVariable(script: INTEGER, verb: INTEGER, param: LONGINT) -> u32; }
    let __r = SetScriptVariable(script, verb, param);
    __r as OSErr
}
/// `SetScriptVariable`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetScriptVariable(script: INTEGER, verb: INTEGER, param: LONGINT) -> OSErr {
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

/// `FontToScript`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FontToScript(fontnum: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FontToScript")] fn FontToScript(fontnum: INTEGER) -> u32; }
    let __r = FontToScript(fontnum);
    __r as INTEGER
}
/// `FontToScript`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FontToScript(fontnum: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x2F3C, 0x8202, 0x0006, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fontnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `Transliterate`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Transliterate(srch: Handle, dsth: Handle, target: INTEGER, srcmask: LONGINT) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Transliterate")] fn Transliterate(srch: Handle, dsth: Handle, target: INTEGER, srcmask: LONGINT) -> u32; }
    let __r = Transliterate(srch, dsth, target, srcmask);
    __r as INTEGER
}
/// `Transliterate`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Transliterate(srch: Handle, dsth: Handle, target: INTEGER, srcmask: LONGINT) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x820E, 0x0018, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srch as usize as u32,
        a1 = in(reg) dsth as usize as u32,
        a2 = in(reg) target as u16,
        a3 = in(reg) srcmask as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `FontScript`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FontScript() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FontScript")] fn FontScript() -> u32; }
    let __r = FontScript();
    __r as INTEGER
}
/// `FontScript`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FontScript() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x2F3C, 0x8200, 0x0000, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IntlScript`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IntlScript() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IntlScript")] fn IntlScript() -> u32; }
    let __r = IntlScript();
    __r as INTEGER
}
/// `IntlScript`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IntlScript() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x2F3C, 0x8200, 0x0002, 0xA8B5",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KeyScript`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KeyScript")] pub fn KeyScript(scriptcode: INTEGER);
}
/// `KeyScript`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn KeyScript(scriptcode: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0x2F3C, 0x8002, 0x0004, 0xA8B5",
        a0 = in(reg) scriptcode as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CharType`, from the SDK's `ScriptMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CharType(textbufp: Ptr, offset: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CharType")] fn CharType(textbufp: Ptr, offset: INTEGER) -> u32; }
    let __r = CharType(textbufp, offset);
    __r as INTEGER
}
/// `CharType`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CharType(textbufp: Ptr, offset: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x8206, 0x0012, 0xA8B5",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) offset as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MeasureJust`, from the SDK's `ScriptMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MeasureJust")] pub fn MeasureJust(textbufp: Ptr, length: INTEGER, slop: INTEGER, charlocs: Ptr);
}
/// `MeasureJust`, from the SDK's `ScriptMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MeasureJust(textbufp: Ptr, length: INTEGER, slop: INTEGER, charlocs: Ptr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x800C, 0x0020, 0xA8B5",
        a0 = in(reg) textbufp as usize as u32,
        a1 = in(reg) length as u16,
        a2 = in(reg) slop as u16,
        a3 = in(reg) charlocs as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}
