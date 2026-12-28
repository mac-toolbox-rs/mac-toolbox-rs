pub type c_void = ::core::ffi::c_void;
pub type c_char = i8;
pub type c_long = i32;

// ---- types ----

pub type Boolean = u8;
pub type Style = u8;
pub type OSType = u32;
pub type ResType = u32;
pub type Point = u32;
pub type ProcPtr = ::core::option::Option<unsafe extern "C" fn() -> c_long>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ADBDataBlock {
    pub devType: SignedByte,
    pub origADBAddr: SignedByte,
    pub dbServiceRtPtr: ProcPtr,
    pub dbDataAreaAddr: Ptr,
}
impl Default for ADBDataBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ADBDataBlock>() == 10);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ADBSetInfoBlock {
    pub siServiceRtPtr: ProcPtr,
    pub siDataAreaAddr: Ptr,
}
impl Default for ADBSetInfoBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ADBSetInfoBlock>() == 8);

/// The connection control block
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRCCB {
    pub ccbLink: *mut TRCCB,
    pub refNum: u16,
    pub state: u16,
    pub userFlags: u8,
    pub localSocket: u8,
    pub remoteAddress: AddrBlock,
    pub attnCode: u16,
    pub attnSize: u16,
    pub attnPtr: *mut c_void,
    pub reserved: [u8; 220],
}
impl Default for TRCCB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRCCB>() == 242);

pub type TPCCB = *mut TRCCB;

pub type ADSPConnectionEventUPP = UniversalProcPtr;

pub type ADSPCompletionUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRinitParams {
    pub ccbPtr: TPCCB,
    pub userRoutine: ADSPConnectionEventUPP,
    pub sendQSize: u16,
    pub sendQueue: Ptr,
    pub recvQSize: u16,
    pub recvQueue: Ptr,
    pub attnPtr: Ptr,
    pub localSocket: u8,
    pub filler1: u8,
}
impl Default for TRinitParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRinitParams>() == 26);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TRopenParams {
    pub localCID: u16,
    pub remoteCID: u16,
    pub remoteAddress: AddrBlock,
    pub filterAddress: AddrBlock,
    pub sendSeq: u32,
    pub sendWindow: u16,
    pub recvSeq: u32,
    pub attnSendSeq: u32,
    pub attnRecvSeq: u32,
    pub ocMode: u8,
    pub ocInterval: u8,
    pub ocMaximum: u8,
    pub filler2: u8,
}
impl Default for TRopenParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRopenParams>() == 34);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TRcloseParams {
    pub abort: u8,
    pub filler3: u8,
    pub _align: [u16; 0],
}
impl Default for TRcloseParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRcloseParams>() == 2);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRioParams {
    pub reqCount: u16,
    pub actCount: u16,
    pub dataPtr: Ptr,
    pub eom: u8,
    pub flush: u8,
}
impl Default for TRioParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRioParams>() == 10);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRattnParams {
    pub attnCode: u16,
    pub attnSize: u16,
    pub attnData: Ptr,
    pub attnInterval: u8,
    pub filler4: u8,
}
impl Default for TRattnParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRattnParams>() == 10);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRstatusParams {
    pub statusCCB: TPCCB,
    pub sendQPending: u16,
    pub sendQFree: u16,
    pub recvQPending: u16,
    pub recvQFree: u16,
}
impl Default for TRstatusParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRstatusParams>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TRoptionParams {
    pub sendBlocking: u16,
    pub sendTimer: u8,
    pub rtmtTimer: u8,
    pub badSeqMax: u8,
    pub useCheckSum: u8,
}
impl Default for TRoptionParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRoptionParams>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TRnewcidParams {
    pub newcid: u16,
}
impl Default for TRnewcidParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TRnewcidParams>() == 2);

/// The .DSP driver parameter block. Open the driver with OpenDriver(".DSP")
/// and pass its reference number in ioCRefNum; csCode is one of dspInit, dspOpen, ...
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DSPParamBlock {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ADSPCompletionUPP,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioCRefNum: INTEGER,
    pub csCode: INTEGER,
    pub qStatus: i32,
    pub ccbRefNum: INTEGER,
    pub u: DSPParamBlock_u,
}
impl Default for DSPParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DSPParamBlock>() == 68);

pub type DSPPBPtr = *mut DSPParamBlock;

pub type FontScriptCode = UInt32;

pub type BslnBaselineClass = UInt32;

pub type ATSUCursorMovementType = UInt16;

pub type ATSUFontFallbackMethod = UInt16;

pub type FontLanguageCode = UInt32;

pub type FontNameCode = UInt32;

pub type FontPlatformCode = UInt32;

pub type ATSUVerticalCharacterType = UInt16;

pub type ATSUHeapSpec = UInt16;

pub type JustificationFlags = UInt16;

pub type JustPCActionType = UInt16;

pub type ATSLineLayoutOptions = UInt32;

pub type ATSUStyleComparison = UInt16;

pub type ATSUAttributeTag = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATSJustWidthDeltaEntryOverride {
    pub beforeGrowLimit: Fixed,
    pub beforeShrinkLimit: Fixed,
    pub afterGrowLimit: Fixed,
    pub afterShrinkLimit: Fixed,
    pub growFlags: JustificationFlags,
    pub shrinkFlags: JustificationFlags,
}
impl Default for ATSJustWidthDeltaEntryOverride {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATSJustWidthDeltaEntryOverride>() == 20);

pub type ATSJustPriorityWidthDeltaOverrides = [ATSJustWidthDeltaEntryOverride; 4];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATSTrapezoid {
    pub upperLeft: FixedPoint,
    pub upperRight: FixedPoint,
    pub lowerRight: FixedPoint,
    pub lowerLeft: FixedPoint,
}
impl Default for ATSTrapezoid {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATSTrapezoid>() == 32);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATSUAttributeInfo {
    pub fTag: ATSUAttributeTag,
    pub fValueSize: ByteCount,
}
impl Default for ATSUAttributeInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATSUAttributeInfo>() == 8);

pub type ATSUAttributeValuePtr = *mut c_void;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATSUCaret {
    pub fX: Fixed,
    pub fY: Fixed,
    pub fDeltaX: Fixed,
    pub fDeltaY: Fixed,
}
impl Default for ATSUCaret {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATSUCaret>() == 16);

pub type ATSUCustomAllocFunc = ::core::option::Option<unsafe extern "C" fn(*mut c_void, ByteCount) -> *mut c_void>;

pub type ATSUCustomFreeFunc = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>;

pub type ATSUCustomGrowFunc = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void, ByteCount, ByteCount) -> *mut c_void>;

pub type ATSUFontFeatureType = UInt16;

pub type ATSUFontFeatureSelector = UInt16;

pub type ATSUFontID = UInt32;

pub type ATSUFontVariationAxis = FourCharCode;

pub type ATSUFontVariationValue = Fixed;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union ATSUMemoryCallbacks {
    pub callbacks: ATSUMemoryCallbacks_callbacks,
    pub heapToUse: THz,
}
impl Default for ATSUMemoryCallbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATSUMemoryCallbacks>() == 16);

pub type ATSUMemorySetting = *mut OpaqueATSUMemorySetting;

pub type ATSUStyle = *mut OpaqueATSUStyle;

pub type ATSUTextLayout = *mut OpaqueATSUTextLayout;

pub type ATSUTextMeasurement = Fixed;

pub type BslnBaselineRecord = [Fixed; 32];

pub type UniCharArrayHandle = *mut UniCharArrayPtr;

pub type ATSGlyph = UInt16;

pub type GlyphID = ATSGlyph;

pub type ATSCurveType = UInt16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSUCurvePath {
    pub vectors: UInt32,
    pub controlBits: [UInt32; 1],
    pub vector: [Float32Point; 1],
}
impl Default for ATSUCurvePath {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSUCurvePaths {
    pub contours: UInt32,
    pub contour: [ATSUCurvePath; 1],
}
impl Default for ATSUCurvePaths {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSUGlyphInfo {
    pub glyphID: GlyphID,
    pub reserved: UInt16,
    pub layoutFlags: UInt32,
    pub charIndex: UniCharArrayOffset,
    pub style: ATSUStyle,
    pub deltaY: Float32,
    pub idealX: Float32,
    pub screenX: SInt16,
    pub caretX: SInt16,
}
impl Default for ATSUGlyphInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSUGlyphInfoArray {
    pub layout: ATSUTextLayout,
    pub numGlyphs: ItemCount,
    pub glyphs: [ATSUGlyphInfo; 1],
}
impl Default for ATSUGlyphInfoArray {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSGlyphIdealMetrics {
    pub advance: Float32Point,
    pub sideBearing: Float32Point,
    pub otherSideBearing: Float32Point,
}
impl Default for ATSGlyphIdealMetrics {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSGlyphScreenMetrics {
    pub deviceAdvance: Float32Point,
    pub topLeft: Float32Point,
    pub height: UInt32,
    pub width: UInt32,
    pub sideBearing: Float32Point,
    pub otherSideBearing: Float32Point,
}
impl Default for ATSGlyphScreenMetrics {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ATSCubicMoveToProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *mut c_void) -> OSStatus>;

pub type ATSCubicLineToProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *mut c_void) -> OSStatus>;

pub type ATSCubicCurveToProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *const Float32Point, *const Float32Point, *mut c_void) -> OSStatus>;

pub type ATSCubicClosePathProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> OSStatus>;

pub type ATSQuadraticNewPathProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> OSStatus>;

pub type ATSQuadraticLineProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *const Float32Point, *mut c_void) -> OSStatus>;

pub type ATSQuadraticCurveProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *const Float32Point, *const Float32Point, *mut c_void) -> OSStatus>;

pub type ATSQuadraticClosePathProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> OSStatus>;

pub type AVLVisitStage = UInt16;

pub type AVLOrder = UInt16;

pub type AVLNodeType = UInt16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AVLTreeStruct {
    pub signature: OSType,
    pub privateStuff: [UInt32; 8],
}
impl Default for AVLTreeStruct {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AVLTreePtr = *mut AVLTreeStruct;

pub type AVLCompareItemsProcPtr = ::core::option::Option<unsafe extern "pascal" fn(AVLTreePtr, *const c_void, *const c_void, AVLNodeType) -> SInt32>;

pub type AVLItemSizeProcPtr = ::core::option::Option<unsafe extern "pascal" fn(AVLTreePtr, *const c_void) -> UInt32>;

pub type AVLDisposeItemProcPtr = ::core::option::Option<unsafe extern "pascal" fn(AVLTreePtr, *const c_void)>;

pub type AVLWalkProcPtr = ::core::option::Option<unsafe extern "pascal" fn(AVLTreePtr, *const c_void, AVLVisitStage, AVLNodeType, UInt32, SInt32, *mut c_void) -> OSErr>;

/// The result of StrToAddr and AddrToName.  cname is a C string
/// (the resolver ends a domain name with a dot).
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct hostInfo {
    pub rtnCode: i32,
    pub cname: [c_char; 255],
    pub addr: [u32; 4],
}
impl Default for hostInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<hostInfo>() == 276);

pub type AddrClasses = i32;

/// A host information record: CPU and system names (C strings).
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HInfoRec {
    pub cpuType: [c_char; 30],
    pub osType: [c_char; 30],
    pub _align: [u16; 0],
}
impl Default for HInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HInfoRec>() == 60);

/// A mail exchange record.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MXRec {
    pub preference: u16,
    pub exchange: [c_char; 255],
}
impl Default for MXRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MXRec>() == 258);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union returnRecData {
    pub addr: [u32; 4],
    pub hinfo: HInfoRec,
    pub mx: MXRec,
}
impl Default for returnRecData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<returnRecData>() == 258);

/// The result of HInfo and MXInfo.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct returnRec {
    pub rtnCode: i32,
    pub cname: [c_char; 255],
    pub rdata: returnRecData,
}
impl Default for returnRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<returnRec>() == 518);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union cacheEntryRecordData {
    pub name: *mut c_char,
    pub addr: ip_addr,
}
impl Default for cacheEntryRecordData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<cacheEntryRecordData>() == 4);

/// One entry of the resolver's cache, which EnumCache gives.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct cacheEntryRecord {
    pub cname: *mut c_char,
    pub type_: u16,
    pub cacheClass: u16,
    pub ttl: u32,
    pub rdata: cacheEntryRecordData,
}
impl Default for cacheEntryRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<cacheEntryRecord>() == 16);

pub type ResultUPP = UniversalProcPtr;
/// How a `ResultProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppResultProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `ResultProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewResultUPP(userRoutine: ResultProcPtr) -> ResultUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ResultProcPtr, ResultUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ResultProcPtr, ProcPtr>(userRoutine), uppResultProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeResultUPP(userUPP: ResultUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ResultProc2UPP = UniversalProcPtr;
/// How a `ResultProc2ProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppResultProc2ProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `ResultProc2ProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewResultProc2UPP(userRoutine: ResultProc2ProcPtr) -> ResultProc2UPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ResultProc2ProcPtr, ResultProc2UPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ResultProc2ProcPtr, ProcPtr>(userRoutine), uppResultProc2ProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeResultProc2UPP(userUPP: ResultProc2UPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type EnumResultUPP = UniversalProcPtr;
/// How a `EnumResultProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppEnumResultProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `EnumResultProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewEnumResultUPP(userRoutine: EnumResultProcPtr) -> EnumResultUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<EnumResultProcPtr, EnumResultUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<EnumResultProcPtr, ProcPtr>(userRoutine), uppEnumResultProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeEnumResultUPP(userUPP: EnumResultUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AliasFilterUPP = ProcPtr;

pub type AliasHandle = Handle;

/// The public header of an alias record (Inside Macintosh: Files,
/// Alias Manager). The Alias Manager keeps private data after it.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AliasRecord {
    pub userType: OSType,
    pub aliasSize: u16,
}
impl Default for AliasRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AliasRecord>() == 6);

pub type AliasTypeInfo = i16;

pub type FolderType = OSType;

pub type FolderClass = OSType;

pub type FolderLocation = OSType;

pub type FolderDescFlags = UInt32;

pub type RoutingFlags = UInt32;

/// What GetFolderDescriptor returns about a folder type.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderDesc {
    pub descSize: Size,
    pub foldType: FolderType,
    pub flags: FolderDescFlags,
    pub foldClass: FolderClass,
    pub foldLocation: FolderType,
    pub badgeSignature: OSType,
    pub badgeType: OSType,
    pub reserved: UInt32,
    pub name: Str63,
}
impl Default for FolderDesc {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FolderDesc>() == 96);

/// Where files of one type dropped on a folder go instead.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderRouting {
    pub descSize: Size,
    pub fileType: OSType,
    pub routeFromFolder: FolderType,
    pub routeToFolder: FolderType,
    pub flags: RoutingFlags,
}
impl Default for FolderRouting {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FolderRouting>() == 20);

pub type FolderManagerNotificationProcPtr = ::core::option::Option<unsafe extern "pascal" fn(OSType, *mut c_void, *mut c_void) -> OSStatus>;

pub type ThemeBrush = SInt16;

pub type ThemeTextColor = SInt16;

pub type ThemeDrawState = UInt32;

pub type ThemeFontID = UInt16;

pub type ThemeTabStyle = UInt16;

pub type ThemeTabDirection = UInt16;

pub type ThemeTrackKind = UInt16;

pub type ThemeTrackEnableState = UInt8;

pub type ThemeTrackPressState = UInt8;

pub type ThemeThumbDirection = UInt8;

pub type ThemeTrackAttributes = UInt16;

pub type ThemeWindowAttributes = UInt32;

pub type ThemeWindowType = UInt16;

pub type ThemeTitleBarWidget = UInt16;

pub type ThemeArrowOrientation = UInt16;

pub type ThemePopupArrowSize = UInt16;

pub type ThemeGrowDirection = UInt16;

pub type ThemeButtonKind = UInt16;

pub type ThemeButtonValue = UInt16;

pub type ThemeButtonAdornment = UInt16;

pub type ThemeMenuBarState = UInt16;

pub type ThemeMenuState = UInt16;

pub type ThemeMenuType = UInt16;

pub type ThemeMenuItemType = UInt16;

pub type ThemeBackgroundKind = UInt32;

pub type ThemeCursor = UInt32;

pub type ThemeCheckBoxStyle = UInt16;

pub type ThemeScrollBarArrowStyle = UInt16;

pub type ThemeScrollBarThumbStyle = UInt16;

pub type ThemeSoundKind = OSType;

pub type ThemeDragSoundKind = OSType;

pub type AppearancePartCode = SInt16;

pub type ThemeDrawingState = *mut OpaqueThemeDrawingState;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollBarTrackInfo {
    pub viewsize: SInt32,
    pub pressState: ThemeTrackPressState,
}
impl Default for ScrollBarTrackInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ScrollBarTrackInfo>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliderTrackInfo {
    pub thumbDir: ThemeThumbDirection,
    pub pressState: ThemeTrackPressState,
    pub _align: [u16; 0],
}
impl Default for SliderTrackInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SliderTrackInfo>() == 2);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressTrackInfo {
    pub phase: UInt8,
    pub _align: [u16; 0],
}
impl Default for ProgressTrackInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ProgressTrackInfo>() == 2);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union ThemeTrackInfo {
    pub scrollbar: ScrollBarTrackInfo,
    pub slider: SliderTrackInfo,
    pub progress: ProgressTrackInfo,
}
impl Default for ThemeTrackInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ThemeTrackInfo>() == 6);

/// What DrawThemeTrack and the other track calls draw.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ThemeTrackDrawInfo {
    pub kind: ThemeTrackKind,
    pub bounds: Rect,
    pub min: SInt32,
    pub max: SInt32,
    pub value: SInt32,
    pub reserved: UInt32,
    pub attributes: ThemeTrackAttributes,
    pub enableState: ThemeTrackEnableState,
    pub filler1: UInt8,
    pub trackInfo: ThemeTrackInfo,
}
impl Default for ThemeTrackDrawInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ThemeTrackDrawInfo>() == 36);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeWindowMetrics {
    pub metricSize: UInt16,
    pub titleHeight: SInt16,
    pub titleWidth: SInt16,
    pub popupTabOffset: SInt16,
    pub popupTabWidth: SInt16,
    pub popupTabPosition: UInt16,
}
impl Default for ThemeWindowMetrics {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ThemeWindowMetrics>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeButtonDrawInfo {
    pub state: ThemeDrawState,
    pub value: ThemeButtonValue,
    pub adornment: ThemeButtonAdornment,
}
impl Default for ThemeButtonDrawInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ThemeButtonDrawInfo>() == 8);

pub type ThemeButtonDrawInfoPtr = *mut ThemeButtonDrawInfo;

pub type MenuTitleDrawingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Rect, SInt16, Boolean, SInt32)>;

pub type MenuItemDrawingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Rect, SInt16, Boolean, SInt32)>;

pub type ThemeTabTitleDrawProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Rect, ThemeTabStyle, ThemeTabDirection, SInt16, Boolean, UInt32)>;

pub type ThemeEraseProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Rect, UInt32, SInt16, Boolean)>;

pub type ThemeButtonDrawProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Rect, ThemeButtonKind, *const ThemeButtonDrawInfo, UInt32, SInt16, Boolean)>;

pub type WindowTitleDrawingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const Rect, SInt16, Boolean, UInt32)>;

pub type ThemeIteratorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ConstStr255Param, SInt16, Collection, *mut c_void) -> Boolean>;

pub type WindowPaintProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GDHandle, GrafPtr, WindowRef, RgnHandle, RgnHandle, *mut c_void) -> OSStatus>;

pub type AEEventClass = i32;

pub type AEEventID = i32;

pub type AEKeyword = i32;

pub type DescType = ResType;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AEDesc {
    pub descriptorType: DescType,
    pub dataHandle: Handle,
}
impl Default for AEDesc {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AEDesc>() == 8);

pub type descriptor_t = AEDesc;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AEKeyDesc {
    pub descKey: AEKeyword,
    pub descContent: AEDesc,
}
impl Default for AEKeyDesc {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AEKeyDesc>() == 12);

pub type key_desc_t = AEKeyDesc;

pub type AEAddressDesc = AEDesc;

pub type AEDescList = AEDesc;

pub type AERecord = AEDescList;

pub type AppleEvent = AERecord;

pub type AESendMode = i32;

pub type AESendPriority = i16;

pub type AEEventSource = u8;

pub type AEInteractionAllowed = u8;

pub type AEArrayType = i8;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union AEArrayData {
    pub AEDataArray: [i16; 1],
    pub AEPackedArray: [i8; 1],
    pub AEHandleArray: [Handle; 1],
    pub AEDescArray: [AEDesc; 1],
    pub AEKeyDescArray: [AEKeyDesc; 1],
}
impl Default for AEArrayData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AEArrayData>() == 12);

pub type AEArrayDataPointer = *mut AEArrayData;

pub type IdleUPP = ProcPtr;

pub type EventFilterUPP = ProcPtr;

pub type AEEventHandlerUPP = UniversalProcPtr;
/// How a `AEEventHandlerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAEEventHandlerProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `AEEventHandlerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAEEventHandlerUPP(userRoutine: AEEventHandlerProcPtr) -> AEEventHandlerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AEEventHandlerProcPtr, AEEventHandlerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AEEventHandlerProcPtr, ProcPtr>(userRoutine), uppAEEventHandlerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAEEventHandlerUPP(userUPP: AEEventHandlerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AECoercePtrUPP = UniversalProcPtr;
/// How a `AECoercePtrProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAECoercePtrProcInfo: ProcInfoType = 0x0003FFE0;
/// What the Toolbox takes for a `AECoercePtrProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAECoercePtrUPP(userRoutine: AECoercePtrProcPtr) -> AECoercePtrUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AECoercePtrProcPtr, AECoercePtrUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AECoercePtrProcPtr, ProcPtr>(userRoutine), uppAECoercePtrProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAECoercePtrUPP(userUPP: AECoercePtrUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AECoerceDescUPP = UniversalProcPtr;
/// How a `AECoerceDescProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAECoerceDescProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `AECoerceDescProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAECoerceDescUPP(userRoutine: AECoerceDescProcPtr) -> AECoerceDescUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AECoerceDescProcPtr, AECoerceDescUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AECoerceDescProcPtr, ProcPtr>(userRoutine), uppAECoerceDescProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAECoerceDescUPP(userUPP: AECoerceDescUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AE_hdlr {
    pub fn_: *mut c_void,
    pub refcon: i32,
}
impl Default for AE_hdlr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AE_hdlr_t = AE_hdlr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AE_hdlr_selector {
    pub sel0: i32,
    pub sel1: i32,
}
impl Default for AE_hdlr_selector {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AE_hdlr_selector_t = AE_hdlr_selector;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AE_hdlr_table_elt {
    pub pad_1: i32,
    pub selector: AE_hdlr_selector_t,
    pub hdlr: AE_hdlr_t,
    pub pad_2: i32,
}
impl Default for AE_hdlr_table_elt {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AE_hdlr_table_elt_t = AE_hdlr_table_elt;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AE_hdlr_table {
    pub pad_1: i32,
    pub n_allocated_bytes: i32,
    pub n_elts: i32,
    pub pad_2: [i32; 10],
    pub elts: [AE_hdlr_table_elt_t; 0],
}
impl Default for AE_hdlr_table {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AE_hdlr_table_t = AE_hdlr_table;

pub type AE_hdlr_table_ptr = *mut AE_hdlr_table_t;

pub type AE_hdlr_table_h = *mut AE_hdlr_table_ptr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AE_zone_tables {
    pub event_hdlr_table: AE_hdlr_table_h,
    pub coercion_hdlr_table: AE_hdlr_table_h,
    pub special_hdlr_table: AE_hdlr_table_h,
    pub pad_1: [c_char; 28],
    pub unknown_appl_value: [c_char; 4],
    pub pad_2: [c_char; 8],
    pub unknown_sys_handle: Handle,
}
impl Default for AE_zone_tables {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AE_zone_tables_t = AE_zone_tables;

pub type AE_zone_tables_ptr = *mut AE_zone_tables_t;

pub type AE_zone_tables_h = *mut AE_zone_tables_ptr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AE_info_t {
    pub pad_1: [c_char; 340],
    pub appl_zone_tables: AE_zone_tables_h,
    pub pad_2: [c_char; 36],
    pub system_zone_tables: AE_zone_tables_h,
    pub pad_3: [c_char; 212],
}
impl Default for AE_info_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AE_info_t>() == 596);

pub type AE_info_ptr = *mut AE_info_t;

pub type AEIdleUPP = IdleUPP;

pub type AEFilterUPP = EventFilterUPP;

pub type AGRefNum = UInt32;

pub type AGCoachRefNum = UInt32;

pub type AGContextRefNum = UInt32;

pub type AGStatus = UInt16;

pub type AGWindowKind = UInt16;

pub type AGEvent = UInt32;

pub type AGErr = SInt16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AGAppInfo {
    pub eventId: AEEventID,
    pub refCon: i32,
    pub contextObj: *mut c_void,
}
impl Default for AGAppInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AGAppInfo>() == 12);

pub type AGAppInfoPtr = *mut AGAppInfo;

pub type AGAppInfoHdl = *mut AGAppInfoPtr;

pub type CoachReplyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut Rect, Ptr, i32) -> OSErr>;

pub type ContextReplyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Ptr, Size, *mut Ptr, *mut Size, AGAppInfoHdl) -> OSErr>;

pub type AGFileFSSpecType = FSSpec;

pub type AGFileSelectorCountType = INTEGER;

pub type AGFileSelectorIndexType = INTEGER;

pub type AGFileSelectorType = OSType;

pub type AGFileSelectorValueType = i32;

pub type AGFileDBType = INTEGER;

pub type AGFileDBMenuNamePtr = ConstStr63Param;

pub type AGFileDBScriptType = INTEGER;

pub type AGFileDBRegionType = INTEGER;

pub type AGFileMajorRevType = INTEGER;

pub type AGFileMinorRevType = INTEGER;

pub type AGFileCountType = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddrBlock {
    pub aNet: u16,
    pub aNode: u8,
    pub aSocket: u8,
}
impl Default for AddrBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AddrBlock>() == 4);

pub type Str32Field = [u8; 34];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityName {
    pub objStr: Str32Field,
    pub typeStr: Str32Field,
    pub zoneStr: Str32Field,
    pub _align: [u16; 0],
}
impl Default for EntityName {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<EntityName>() == 102);

pub type EntityPtr = *mut EntityName;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetransType {
    pub retransInterval: u8,
    pub retransCount: u8,
    pub _align: [u16; 0],
}
impl Default for RetransType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RetransType>() == 2);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct BDSElement {
    pub buffSize: INTEGER,
    pub buffPtr: Ptr,
    pub dataSize: INTEGER,
    pub userBytes: i32,
}
impl Default for BDSElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BDSElement>() == 12);

pub type BDSType = [BDSElement; 8];

pub type BDSPtr = *mut BDSElement;

pub type BitMapType = u8;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct WDSElement {
    pub entryLength: INTEGER,
    pub entryPtr: Ptr,
}
impl Default for WDSElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WDSElement>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NTElement {
    pub nteAddress: AddrBlock,
    pub filler: c_char,
    pub entityData: [c_char; 99],
}
impl Default for NTElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NTElement>() == 104);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NamesTableEntry {
    pub qNext: Ptr,
    pub nt: NTElement,
}
impl Default for NamesTableEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NamesTableEntry>() == 108);

pub type NamesTableEntryPtr = *mut NamesTableEntry;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATQEntry {
    pub qLink: *mut ATQEntry,
    pub qType: INTEGER,
    pub CallAddr: ProcPtr,
}
impl Default for ATQEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATQEntry>() == 10);

pub type ATQEntryPtr = *mut ATQEntry;

pub type MPPCompletionUPP = UniversalProcPtr;

pub type ATPCompletionUPP = UniversalProcPtr;

pub type XPPCompletionUPP = UniversalProcPtr;

pub type ENETCompletionUPP = UniversalProcPtr;

pub type AttnRoutineUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPPparms {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
}
impl Default for MPPparms {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MPPparms>() == 28);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LAPparms {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub protType: u8,
    pub filler: u8,
    pub LAPptrs: LAPparms_LAPptrs,
}
impl Default for LAPparms {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LAPparms>() == 34);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DDPparms {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub socket: u8,
    pub checksumFlag: u8,
    pub DDPptrs: DDPparms_DDPptrs,
}
impl Default for DDPparms {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DDPparms>() == 34);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NBPparms {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub interval: u8,
    pub count: u8,
    pub NBPPtrs: NBPparms_NBPPtrs,
    pub parm: NBPparms_parm,
}
impl Default for NBPparms {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NBPparms>() == 44);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SetSelfparms {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub newSelfFlag: u8,
    pub oldSelfFlag: u8,
}
impl Default for SetSelfparms {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SetSelfparms>() == 30);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NBPKillparms {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub nKillQEl: Ptr,
}
impl Default for NBPKillparms {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NBPKillparms>() == 32);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct GetAppTlkInfoParm {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub version: INTEGER,
    pub varsPtr: Ptr,
    pub DCEPtr: Ptr,
    pub portID: INTEGER,
    pub configuration: i32,
    pub selfSend: INTEGER,
    pub netLo: INTEGER,
    pub netHi: INTEGER,
    pub ourAdd: i32,
    pub routerAddr: i32,
    pub numOfPHs: INTEGER,
    pub numOfSkts: INTEGER,
    pub numNBPEs: INTEGER,
    pub nTQueue: Ptr,
    pub LAlength: INTEGER,
    pub linkAddr: Ptr,
    pub zoneName: Ptr,
}
impl Default for GetAppTlkInfoParm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<GetAppTlkInfoParm>() == 78);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATalkClosePrepParm {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub appName: Ptr,
}
impl Default for ATalkClosePrepParm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATalkClosePrepParm>() == 32);

/// The .MPP driver parameter block (LAP, DDP and NBP calls)
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union MPPParamBlock {
    pub MPP: MPPparms,
    pub LAP: LAPparms,
    pub DDP: DDPparms,
    pub NBP: NBPparms,
    pub SETSELF: SetSelfparms,
    pub NBPKILL: NBPKillparms,
    pub GAIINFO: GetAppTlkInfoParm,
    pub ATALKCLOSE: ATalkClosePrepParm,
}
impl Default for MPPParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MPPParamBlock>() == 78);

pub type MPPPBPtr = *mut MPPParamBlock;

/// The .ATP driver parameter block. The fields after bdsPointer
/// overlap: numOfBuffs, timeOutVal, numOfResps and retryCount for
/// PSendRequest; bitMap and transID for PGetRequest and PSendResponse;
/// rspNum for PAddResponse; aKillQEl for PKillSendReq and PKillGetReq.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATPParamBlock {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub userData: i32,
    pub reqTID: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub atpSocket: u8,
    pub atpFlags: u8,
    pub addrBlock: AddrBlock,
    pub reqLength: INTEGER,
    pub reqPointer: Ptr,
    pub bdsPointer: Ptr,
    pub anon16: ATPParamBlock_anon16,
    pub intBuff: INTEGER,
    pub TRelTime: u8,
    pub filler0: u8,
}
impl Default for ATPParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ATPParamBlock>() == 52);

pub type ATPPBPtr = *mut ATPParamBlock;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XPPPrmBlk {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub cmdResult: i32,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub sessRefnum: INTEGER,
    pub aspTimeout: u8,
    pub aspRetry: u8,
    pub cbSize: INTEGER,
    pub cbPtr: Ptr,
    pub rbSize: INTEGER,
    pub rbPtr: Ptr,
    pub wdSize: INTEGER,
    pub wdPtr: Ptr,
    pub ccbStart: [u8; 296],
}
impl Default for XPPPrmBlk {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XPPPrmBlk>() == 346);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ASPOpenPrm {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub cmdResult: i32,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub sessRefnum: INTEGER,
    pub aspTimeout: u8,
    pub aspRetry: u8,
    pub serverAddr: AddrBlock,
    pub scbPointer: Ptr,
    pub attnRoutine: AttnRoutineUPP,
}
impl Default for ASPOpenPrm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ASPOpenPrm>() == 44);

pub type ASPOpenPrmPtr = *mut ASPOpenPrm;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ASPAbortPrm {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub cmdResult: i32,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub abortSCBPtr: Ptr,
}
impl Default for ASPAbortPrm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ASPAbortPrm>() == 32);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ASPGetparmsBlk {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub cmdResult: i32,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub aspMaxCmdSize: INTEGER,
    pub aspQuantumSize: INTEGER,
    pub numSesss: INTEGER,
}
impl Default for ASPGetparmsBlk {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ASPGetparmsBlk>() == 34);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XCallParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: UniversalProcPtr,
    pub ioResult: OSErr,
    pub cmdResult: i32,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub xppSubCode: INTEGER,
    pub xppTimeout: u8,
    pub xppRetry: u8,
    pub filler1: INTEGER,
    pub zipBuffPtr: Ptr,
    pub zipNumZones: INTEGER,
    pub zipLastFlag: u8,
    pub filler2: u8,
    pub zipInfoField: [u8; 70],
}
impl Default for XCallParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XCallParam>() == 112);

/// The .XPP driver parameter block (ASP, AFP and the ZIP calls)
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union XPPParamBlock {
    pub XPP: XPPPrmBlk,
    pub OPEN: ASPOpenPrm,
    pub ABORT: ASPAbortPrm,
    pub GETPARM: ASPGetparmsBlk,
    pub XCALL: XCallParam,
}
impl Default for XPPParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XPPParamBlock>() == 346);

pub type XPPParmBlkPtr = *mut XPPParamBlock;

pub type CMError = i32;

pub type CMMatchFlag = i32;

pub type CMMatchOption = i32;

pub type CMBitmapColorSpace = u32;

pub type CMXYZComponent = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMXYZColor {
    pub X: CMXYZComponent,
    pub Y: CMXYZComponent,
    pub Z: CMXYZComponent,
}
impl Default for CMXYZColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMXYZColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMFixedXYZColor {
    pub X: Fixed,
    pub Y: Fixed,
    pub Z: Fixed,
}
impl Default for CMFixedXYZColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMFixedXYZColor>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMDateTime {
    pub year: u16,
    pub month: u16,
    pub dayOfTheMonth: u16,
    pub hours: u16,
    pub minutes: u16,
    pub seconds: u16,
}
impl Default for CMDateTime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMDateTime>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMHeader {
    pub size: u32,
    pub CMMType: OSType,
    pub applProfileVersion: u32,
    pub dataType: OSType,
    pub deviceType: OSType,
    pub deviceManufacturer: OSType,
    pub deviceModel: u32,
    pub deviceAttributes: [u32; 2],
    pub profileNameOffset: u32,
    pub customDataOffset: u32,
    pub flags: CMMatchFlag,
    pub options: CMMatchOption,
    pub white: CMXYZColor,
    pub black: CMXYZColor,
}
impl Default for CMHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMHeader>() == 64);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CM2Header {
    pub size: u32,
    pub CMMType: OSType,
    pub profileVersion: u32,
    pub profileClass: OSType,
    pub dataColorSpace: OSType,
    pub profileConnectionSpace: OSType,
    pub dateTime: CMDateTime,
    pub CS2profileSignature: OSType,
    pub platform: OSType,
    pub flags: u32,
    pub deviceManufacturer: OSType,
    pub deviceModel: u32,
    pub deviceAttributes: [u32; 2],
    pub renderingIntent: u32,
    pub white: CMFixedXYZColor,
    pub creator: OSType,
    pub reserved: [c_char; 44],
}
impl Default for CM2Header {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CM2Header>() == 128);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union CMAppleProfileHeader {
    pub cm1: CMHeader,
    pub cm2: CM2Header,
}
impl Default for CMAppleProfileHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMAppleProfileHeader>() == 128);

pub type CMProfileRef = *mut OpaqueCMProfileRef;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMProfileIdentifier {
    pub profileHeader: CM2Header,
    pub calibrationDate: CMDateTime,
    pub ASCIIProfileDescriptionLen: u32,
    pub ASCIIProfileDescription: [c_char; 1],
}
impl Default for CMProfileIdentifier {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMProfileIdentifier>() == 146);

pub type CMProfileIdentifierPtr = *mut CMProfileIdentifier;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMFileLocation {
    pub spec: FSSpec,
}
impl Default for CMFileLocation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMFileLocation>() == 70);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMHandleLocation {
    pub h: Handle,
}
impl Default for CMHandleLocation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMHandleLocation>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMPtrLocation {
    pub p: Ptr,
}
impl Default for CMPtrLocation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMPtrLocation>() == 4);

pub type CMProfileAccessProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, i32, *mut i32, *mut c_void, *mut c_void) -> OSErr>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMProcedureLocation {
    pub proc: CMProfileAccessUPP,
    pub refCon: *mut c_void,
}
impl Default for CMProcedureLocation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMProcedureLocation>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMPathLocation { _opaque: [u8; 0] }

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMBufferLocation {
    pub buffer: *mut c_void,
    pub size: UInt32,
}
impl Default for CMBufferLocation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// Technote 1160 adds pathLoc and bufferLoc in ColorSync 2.6, so the
/// union is 256 bytes and CMProfileLocation is 258 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMProfLoc { _opaque: [u8; 0] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMProfileLocation { _opaque: [u8; 0] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMProfileIterateData { _opaque: [u8; 0] }

pub type CMProfileIterateProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut CMProfileIterateData, *mut c_void) -> OSErr>;

pub type CMFlattenProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut i32, *mut c_void, *mut c_void) -> OSErr>;

pub type CMBitmapCallBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut c_void) -> Boolean>;

pub type CMProfileFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(CMProfileRef, *mut c_void) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMSearchRecord {
    pub CMMType: OSType,
    pub profileClass: OSType,
    pub dataColorSpace: OSType,
    pub profileConnectionSpace: OSType,
    pub deviceManufacturer: u32,
    pub deviceModel: u32,
    pub deviceAttributes: [u32; 2],
    pub profileFlags: u32,
    pub searchMask: u32,
    pub filter: CMProfileFilterUPP,
}
impl Default for CMSearchRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMSearchRecord>() == 44);

pub type CMProfileSearchRef = *mut OpaqueCMProfileSearchRef;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMLabColor {
    pub L: u16,
    pub a: u16,
    pub b: u16,
}
impl Default for CMLabColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMLabColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMLuvColor {
    pub L: u16,
    pub u: u16,
    pub v: u16,
}
impl Default for CMLuvColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMLuvColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMYxyColor {
    pub capY: u16,
    pub x: u16,
    pub y: u16,
}
impl Default for CMYxyColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMYxyColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMRGBColor {
    pub red: u16,
    pub green: u16,
    pub blue: u16,
}
impl Default for CMRGBColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMRGBColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMHLSColor {
    pub hue: u16,
    pub lightness: u16,
    pub saturation: u16,
}
impl Default for CMHLSColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMHLSColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMHSVColor {
    pub hue: u16,
    pub saturation: u16,
    pub value: u16,
}
impl Default for CMHSVColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMHSVColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMCMYKColor {
    pub cyan: u16,
    pub magenta: u16,
    pub yellow: u16,
    pub black: u16,
}
impl Default for CMCMYKColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMCMYKColor>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMCMYColor {
    pub cyan: u16,
    pub magenta: u16,
    pub yellow: u16,
}
impl Default for CMCMYColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMCMYColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMMultichannel5Color {
    pub components: [u8; 5],
    pub _align: [u16; 0],
}
impl Default for CMMultichannel5Color {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMMultichannel5Color>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMMultichannel6Color {
    pub components: [u8; 6],
    pub _align: [u16; 0],
}
impl Default for CMMultichannel6Color {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMMultichannel6Color>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMMultichannel7Color {
    pub components: [u8; 7],
    pub _align: [u16; 0],
}
impl Default for CMMultichannel7Color {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMMultichannel7Color>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMMultichannel8Color {
    pub components: [u8; 8],
    pub _align: [u16; 0],
}
impl Default for CMMultichannel8Color {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMMultichannel8Color>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMGrayColor {
    pub gray: u16,
}
impl Default for CMGrayColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMGrayColor>() == 2);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMNamedColor {
    pub namedColorIndex: u32,
}
impl Default for CMNamedColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMNamedColor>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union CMColor {
    pub rgb: CMRGBColor,
    pub hsv: CMHSVColor,
    pub hls: CMHLSColor,
    pub XYZ: CMXYZColor,
    pub Lab: CMLabColor,
    pub Luv: CMLuvColor,
    pub Yxy: CMYxyColor,
    pub cmyk: CMCMYKColor,
    pub cmy: CMCMYColor,
    pub gray: CMGrayColor,
    pub mc5: CMMultichannel5Color,
    pub mc6: CMMultichannel6Color,
    pub mc7: CMMultichannel7Color,
    pub mc8: CMMultichannel8Color,
    pub namedColor: CMNamedColor,
}
impl Default for CMColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMColor>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMBitmap {
    pub image: *mut c_char,
    pub width: i32,
    pub height: i32,
    pub rowBytes: i32,
    pub pixelSize: i32,
    pub space: CMBitmapColorSpace,
    pub user1: i32,
    pub user2: i32,
}
impl Default for CMBitmap {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMBitmap>() == 32);

pub type CMMatchRef = *mut OpaqueCMMatchRef;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMMInfoRecord {
    pub CMMType: OSType,
    pub CMMVersion: i32,
}
impl Default for CMMInfoRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMMInfoRecord>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMCWInfoRecord {
    pub cmmCount: u32,
    pub cmmInfo: [CMMInfoRecord; 2],
}
impl Default for CMCWInfoRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMCWInfoRecord>() == 20);

pub type CMWorldRef = *mut OpaqueCMWorldRef;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMConcatProfileSet {
    pub keyIndex: u16,
    pub count: u16,
    pub profileSet: [CMProfileRef; 1],
}
impl Default for CMConcatProfileSet {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMConcatProfileSet>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMVideoCardGammaTable {
    pub channels: u16,
    pub entryCount: u16,
    pub entrySize: u16,
    pub data: [c_char; 1],
}
impl Default for CMVideoCardGammaTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMVideoCardGammaTable>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMVideoCardGammaFormula {
    pub redGamma: Fixed,
    pub redMin: Fixed,
    pub redMax: Fixed,
    pub greenGamma: Fixed,
    pub greenMin: Fixed,
    pub greenMax: Fixed,
    pub blueGamma: Fixed,
    pub blueMin: Fixed,
    pub blueMax: Fixed,
}
impl Default for CMVideoCardGammaFormula {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMVideoCardGammaFormula>() == 36);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMVideoCardGamma {
    pub tagType: u32,
    pub u: CMVideoCardGamma_u,
}
impl Default for CMVideoCardGamma {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMVideoCardGamma>() == 40);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMVideoCardGammaType {
    pub typeDescriptor: OSType,
    pub reserved: u32,
    pub gamma: CMVideoCardGamma,
}
impl Default for CMVideoCardGammaType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMVideoCardGammaType>() == 48);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TEnableColorMatchingBlk {
    pub iOpCode: INTEGER,
    pub iError: INTEGER,
    pub lReserved: i32,
    pub hPrint: THPrint,
    pub fEnableIt: Boolean,
    pub filler: SInt8,
}
impl Default for TEnableColorMatchingBlk {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TEnableColorMatchingBlk>() == 14);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMIntentCRDVMSize {
    pub renderingIntent: i32,
    pub VMSize: u32,
}
impl Default for CMIntentCRDVMSize {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMIntentCRDVMSize>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMPS2CRDVMSizeType {
    pub typeDescriptor: OSType,
    pub reserved: u32,
    pub count: u32,
    pub intentCRD: [CMIntentCRDVMSize; 1],
}
impl Default for CMPS2CRDVMSizeType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMPS2CRDVMSizeType>() == 20);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NCMConcatProfileSpec {
    pub renderingIntent: u32,
    pub transformTag: u32,
    pub profile: CMProfileRef,
}
impl Default for NCMConcatProfileSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NCMConcatProfileSet {
    pub cmm: OSType,
    pub flags: u32,
    pub flagsMask: u32,
    pub profileCount: u32,
    pub profileSpecs: [NCMConcatProfileSpec; 1],
}
impl Default for NCMConcatProfileSet {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CMConcatCallBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut c_void) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMMInfo {
    pub dataSize: u32,
    pub CMMType: OSType,
    pub CMMMfr: OSType,
    pub CMMVersion: u32,
    pub ASCIIName: [u8; 32],
    pub ASCIIDesc: [u8; 256],
    pub UniCodeNameCount: UniCharCount,
    pub UniCodeName: [UniChar; 32],
    pub UniCodeDescCount: UniCharCount,
    pub UniCodeDesc: [UniChar; 256],
}
impl Default for CMMInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CMMIterateProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut CMMInfo, *mut c_void) -> OSErr>;

pub type CMDisplayIDType = AVIDType;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMIString {
    pub theScript: ScriptCode,
    pub theString: Str63,
}
impl Default for CMIString {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type IString = CMIString;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMProfileSearchRecord {
    pub header: CMHeader,
    pub fieldMask: UInt32,
    pub reserved: [UInt32; 2],
}
impl Default for CMProfileSearchRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CMProfileSearchRecordPtr = *mut CMProfileSearchRecord;

pub type CMProfileSearchRecordHandle = *mut CMProfileSearchRecordPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ITab {
    pub iTabSeed: LONGINT,
    pub iTabRes: INTEGER,
    pub iTTable: [u8; 1],
}
impl Default for ITab {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ITab>() == 8);

pub type ITabPtr = *mut ITab;

pub type ITabHandle = *mut ITabPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct GDevice {
    pub gdRefNum: INTEGER,
    pub gdID: INTEGER,
    pub gdType: INTEGER,
    pub gdITable: ITabHandle,
    pub gdResPref: INTEGER,
    pub gdSearchProc: SProcHndl,
    pub gdCompProc: CProcHndl,
    pub gdFlags: INTEGER,
    pub gdPMap: PixMapHandle,
    pub gdRefCon: LONGINT,
    pub gdNextGD: GDHandle,
    pub gdRect: Rect,
    pub gdMode: LONGINT,
    pub gdCCBytes: INTEGER,
    pub gdCCDepth: INTEGER,
    pub gdCCXData: Handle,
    pub gdCCXMask: Handle,
    pub gdReserved: LONGINT,
}
impl Default for GDevice {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<GDevice>() == 62);

pub type GDPtr = *mut GDevice;

pub type GDevicePtr = GDPtr;

pub type GDHandle = *mut GDevicePtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SProcRec {
    pub nxtSrch: SProcHndl,
    pub srchProc: ProcPtr,
}
impl Default for SProcRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SProcRec>() == 8);

pub type SProcPtr = *mut SProcRec;

pub type SProcHndl = *mut SProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CProcRec {
    pub nxtComp: CProcHndl,
    pub compProc: ProcPtr,
}
impl Default for CProcRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CProcRec>() == 8);

pub type CProcPtr = *mut CProcRec;

pub type CProcHndl = *mut CProcPtr;

pub type DeviceLoopDrawingUPP = UniversalProcPtr;
/// How a `DeviceLoopDrawingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDeviceLoopDrawingProcInfo: ProcInfoType = 0x00003E80;
/// What the Toolbox takes for a `DeviceLoopDrawingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDeviceLoopDrawingUPP(userRoutine: DeviceLoopDrawingProcPtr) -> DeviceLoopDrawingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DeviceLoopDrawingProcPtr, DeviceLoopDrawingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DeviceLoopDrawingProcPtr, ProcPtr>(userRoutine), uppDeviceLoopDrawingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDeviceLoopDrawingUPP(userUPP: DeviceLoopDrawingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DeviceLoopFlags = u32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorInfo {
    pub ciRGB: RGBColor,
    pub ciUsage: INTEGER,
    pub ciTolerance: INTEGER,
    pub ciFlags: INTEGER,
    pub ciPrivate: LONGINT,
}
impl Default for ColorInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ColorInfo>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct Palette {
    pub pmEntries: INTEGER,
    pub pmWindow: GrafPtr,
    pub pmPrivate: INTEGER,
    /// Handle?
    pub pmDevices: LONGINT,
    pub pmSeeds: Handle,
    pub pmInfo: [ColorInfo; 1],
}
impl Default for Palette {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Palette>() == 32);

pub type PalettePtr = *mut Palette;

pub type pmColorUsage = i32;

pub type pmUpdates = i32;

pub type PaletteHandle = *mut PalettePtr;

pub type GWorldFlags = LONGINT;

pub type GWorld = CGrafPort;

pub type GWorldPtr = *mut CGrafPort;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReqListRec {
    pub reqLSize: INTEGER,
    pub reqLData: [INTEGER; 1],
}
impl Default for ReqListRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ReqListRec>() == 4);

/// extended version 2 picture datastructures
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenCPicParams {
    pub srcRect: Rect,
    pub hRes: Fixed,
    pub vRes: Fixed,
    pub version: i16,
    pub reserved1: i16,
    pub reserved2: i32,
}
impl Default for OpenCPicParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OpenCPicParams>() == 24);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommonSpec {
    pub count: i16,
    pub ID: i16,
}
impl Default for CommonSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CommentSpec = CommonSpec;

pub type CommentSpecPtr = *mut CommentSpec;

pub type CommentSpecHandle = *mut CommentSpecPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSpec {
    pub pictFontID: i16,
    pub sysFontID: i16,
    pub size: [i32; 4],
    pub style: i16,
    pub nameOffset: i32,
}
impl Default for FontSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FontSpec>() == 26);

pub type FontSpecPtr = *mut FontSpec;

pub type FontSpecHandle = *mut FontSpecPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PictInfo {
    /// 0
    pub version: i16,
    /// 2
    pub uniqueColors: i32,
    /// 6
    pub thePalette: PaletteHandle,
    /// 10
    pub theColorTable: CTabHandle,
    /// 14
    pub hRes: Fixed,
    /// 18
    pub vRes: Fixed,
    /// 22
    pub depth: INTEGER,
    /// top24, left26, bottom28, right30
    pub sourceRect: Rect,
    /// 32
    pub textCount: i32,
    pub lineCount: i32,
    pub rectCount: i32,
    pub rRectCount: i32,
    pub ovalCount: i32,
    pub arcCount: i32,
    pub polyCount: i32,
    pub regionCount: i32,
    pub bitMapCount: i32,
    pub pixMapCount: i32,
    pub commentCount: i32,
    pub uniqueComments: i32,
    pub commentHandle: CommentSpecHandle,
    pub uniqueFonts: i32,
    pub fontHandle: FontSpecHandle,
    pub fontNamesHandle: Handle,
    pub reserved1: i32,
    pub reserved2: i32,
}
impl Default for PictInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PictInfo>() == 104);

pub type PictInfoPtr = *mut PictInfo;

pub type PictInfoHandle = *mut PictInfoPtr;

pub type PictInfoID = i32;

pub type QDErr = i16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CustomXFerRec {
    pub version: UInt32,
    pub srcPixels: *mut c_void,
    pub destPixels: *mut c_void,
    pub resultPixels: *mut c_void,
    pub refCon: UInt32,
    pub pixelSize: UInt32,
    pub pixelCount: UInt32,
    pub firstPixelHV: Point,
    pub destBounds: Rect,
}
impl Default for CustomXFerRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CustomXFerRecPtr = *mut CustomXFerRec;

pub type CustomXFerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(CustomXFerRecPtr)>;

pub type CTBUErr = OSErr;

pub type NLTypeEntry = Str32;

pub type NLType = [NLTypeEntry; 4];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NBPReply {
    pub theEntity: EntityName,
    pub theAddr: AddrBlock,
}
impl Default for NBPReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NBPReply>() == 106);

pub type NameFilterUPP = UniversalProcPtr;
/// How a `NameFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNameFilterProcInfo: ProcInfoType = 0x000000E0;
/// What the Toolbox takes for a `NameFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNameFilterUPP(userRoutine: NameFilterProcPtr) -> NameFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NameFilterProcPtr, NameFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NameFilterProcPtr, ProcPtr>(userRoutine), uppNameFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNameFilterUPP(userUPP: NameFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ZoneFilterUPP = UniversalProcPtr;
/// How a `ZoneFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppZoneFilterProcInfo: ProcInfoType = 0x000000E0;
/// What the Toolbox takes for a `ZoneFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewZoneFilterUPP(userRoutine: ZoneFilterProcPtr) -> ZoneFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ZoneFilterProcPtr, ZoneFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ZoneFilterProcPtr, ProcPtr>(userRoutine), uppZoneFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeZoneFilterUPP(userUPP: ZoneFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct cfrg_resource_t {
    pub reserved0: u32,
    pub reserved1: u32,
    pub version: u32,
    pub reserved2: u32,
    pub reserved3: u32,
    pub reserved4: u32,
    pub reserved5: u32,
    pub n_descripts: i32,
}
impl Default for cfrg_resource_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<cfrg_resource_t>() == 32);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct cfir_t {
    pub isa: OSType,
    pub update_level: u32,
    pub current_version: u32,
    pub oldest_definition_version: u32,
    pub stack_size: u32,
    pub appl_library_dir: i16,
    pub fragment_type: u8,
    pub fragment_location: u8,
    pub offset_to_fragment: i32,
    pub fragment_length: i32,
    pub reserved0: u32,
    pub reserved1: u32,
    pub cfir_length: u16,
    pub name: [u8; 1],
}
impl Default for cfir_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<cfir_t>() == 44);

pub type LoadFlags = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MemFragment {
    pub address: Ptr,
    pub length: u32,
    pub inPlace: Boolean,
    pub reservedA: u8,
    pub reservedB: u16,
}
impl Default for MemFragment {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MemFragment>() == 12);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DiskFragment {
    pub fileSpec: FSSpecPtr,
    pub offset: u32,
    pub length: u32,
}
impl Default for DiskFragment {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DiskFragment>() == 12);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SegmentedFragment {
    pub fileSpec: FSSpecPtr,
    pub rsrcType: OSType,
    pub rsrcID: INTEGER,
    pub reservedA: u16,
}
impl Default for SegmentedFragment {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SegmentedFragment>() == 12);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FragmentLocator {
    pub where_: u32,
    pub u: FragmentLocator_u,
}
impl Default for FragmentLocator {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FragmentLocator>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct InitBlock {
    pub contextID: u32,
    pub closureID: u32,
    pub connectionID: u32,
    pub fragLocator: FragmentLocator,
    pub libName: StringPtr,
    pub reserved4: u32,
}
impl Default for InitBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InitBlock>() == 36);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFragConnection { _opaque: [u8; 0] }

pub type ConnectionID = *mut CFragConnection;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFragClosure { _opaque: [u8; 0] }

pub type CFragClosureID = *mut CFragClosure;

pub type SymClass = u8;

pub type Collection = *mut OpaqueCollection;

pub type CollectionTag = OSType;

pub type CollectionFlattenProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SInt32, *mut c_void, *mut c_void) -> OSErr>;

pub type CollectionExceptionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Collection, OSErr) -> OSErr>;

pub type DialogPlacementSpec = i16;

pub type ColorType = i16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PMColor { _opaque: [u8; 0] }

pub type PMColorPtr = *mut PMColor;

/// Color Picker 2.1 form of PMColor. It uses a ColorSync 2 profile
/// reference instead of a profile handle.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NPMColor {
    pub profile: CMProfileRef,
    pub color: CMColor,
}
impl Default for NPMColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NPMColorPtr = *mut NPMColor;

/// Advanced Color Imaging Reference calls this structure MenuItemInfo.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickerMenuItemInfo {
    pub editMenuID: i16,
    pub cutItem: i16,
    pub copyItem: i16,
    pub pasteItem: i16,
    pub clearItem: i16,
    pub undoItem: i16,
}
impl Default for PickerMenuItemInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ColorChangedProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut PMColor)>;

pub type NColorChangedProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut NPMColor)>;

pub type UserEventProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut EventRecord) -> Boolean>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ColorPickerInfo { _opaque: [u8; 0] }

/// Technote 1100 gives this block the same fields as ColorPickerInfo,
/// with profile references and NColorChangedUPP. Set reserved to 0.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NColorPickerInfo {
    pub theColor: NPMColor,
    pub dstProfile: CMProfileRef,
    pub flags: u32,
    pub placeWhere: DialogPlacementSpec,
    pub dialogOrigin: Point,
    pub pickerType: OSType,
    pub eventProc: UserEventUPP,
    pub colorProc: NColorChangedUPP,
    pub colorProcData: u32,
    pub prompt: Str255,
    pub mInfo: PickerMenuItemInfo,
    pub newColorChosen: Boolean,
    pub reserved: UInt8,
}
impl Default for NColorPickerInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CRMRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub crmVersion: INTEGER,
    pub crmPrivate: LONGINT,
    pub crmReserved: INTEGER,
    pub crmDeviceType: LONGINT,
    pub crmDeviceID: LONGINT,
    pub crmAttributes: LONGINT,
    pub crmStatus: LONGINT,
    pub crmRefCon: LONGINT,
}
impl Default for CRMRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CRMRec>() == 34);

pub type CRMRecPtr = *mut CRMRec;

pub type CRMErr = OSErr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CRMSerialRecord {
    pub version: INTEGER,
    pub inputDriverName: StringHandle,
    pub outputDriverName: StringHandle,
    pub name: StringHandle,
    pub deviceIcon: Handle,
    pub ratedSpeed: LONGINT,
    pub maxSpeed: LONGINT,
    pub reserved: LONGINT,
}
impl Default for CRMSerialRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CRMSerialRecord>() == 30);

pub type CRMSerialPtr = *mut CRMSerialRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentRecord {
    pub data: [LONGINT; 1],
}
impl Default for ComponentRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ComponentRecord>() == 4);

pub type Component = *mut ComponentRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentInstanceRecord {
    pub data: [LONGINT; 1],
}
impl Default for ComponentInstanceRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ComponentInstanceRecord>() == 4);

pub type ComponentInstance = *mut ComponentInstanceRecord;

pub type ComponentResult = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentDescription {
    pub componentType: OSType,
    pub componentSubType: OSType,
    pub componentManufacturer: OSType,
    pub componentFlags: u32,
    pub componentFlagsMask: u32,
}
impl Default for ComponentDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ComponentDescription>() == 20);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceSpec {
    pub resType: OSType,
    pub resID: INTEGER,
}
impl Default for ResourceSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ResourceSpec>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentResource {
    pub cd: ComponentDescription,
    pub component: ResourceSpec,
    pub componentName: ResourceSpec,
    pub componentInfo: ResourceSpec,
    pub componentIcon: ResourceSpec,
}
impl Default for ComponentResource {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ComponentResource>() == 44);

pub type ComponentResourcePtr = *mut ComponentResource;

pub type ComponentResourceHandle = *mut ComponentResourcePtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentParameters {
    pub flags: UInt8,
    pub paramSize: UInt8,
    pub what: INTEGER,
    pub params: [i32; 1],
}
impl Default for ComponentParameters {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ComponentParameters>() == 8);

pub type ComponentRoutineProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut ComponentParameters, Handle) -> ComponentResult>;

pub type GetMissingComponentResourceProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Component, OSType, INTEGER, *mut c_void, *mut Handle) -> OSErr>;

pub type ComponentMPWorkFunctionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, *mut c_void) -> ComponentResult>;

pub type ComponentFunctionUPP = UniversalProcPtr;

pub type ComponentRoutine = ComponentRoutineProcPtr;

pub type ComponentFunction = ComponentFunctionUPP;

pub type CMErr = OSErr;

pub type CMRecFlags = u32;

pub type CMChannel = INTEGER;

pub type CMStatFlags = i32;

pub type CMBufFields = u16;

pub type CMBuffers = [Ptr; 8];

pub type CMBufferSizes = [i32; 8];

pub type ConstCMBufferSizesParam = *const i32;

pub type CMSearchFlags = u16;

pub type CMFlags = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnEnvironRec {
    pub version: INTEGER,
    pub baudRate: i32,
    pub dataBits: INTEGER,
    pub channels: CMChannel,
    pub swFlowControl: Boolean,
    pub hwFlowControl: Boolean,
    pub flags: CMFlags,
}
impl Default for ConnEnvironRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ConnEnvironRec>() == 14);

pub type ConnEnvironRecPtr = *mut ConnEnvironRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ConnRecord {
    pub procID: INTEGER,
    pub flags: CMRecFlags,
    pub errCode: CMErr,
    pub refCon: i32,
    pub userData: i32,
    pub defProc: ProcPtr,
    pub config: Ptr,
    pub oldConfig: Ptr,
    pub asyncEOM: i32,
    pub reserved1: i32,
    pub reserved2: i32,
    pub cmPrivate: Ptr,
    pub bufferArray: CMBuffers,
    pub bufSizes: CMBufferSizes,
    pub mluField: i32,
    pub asyncCount: CMBufferSizes,
}
impl Default for ConnRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ConnRecord>() == 144);

pub type ConnPtr = *mut ConnRecord;

pub type ConnHandle = *mut ConnPtr;

pub type ConnectionToolDefUPP = UniversalProcPtr;
/// How a `ConnectionToolDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppConnectionToolDefProcInfo: ProcInfoType = 0x0000FEF0;
/// What the Toolbox takes for a `ConnectionToolDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewConnectionToolDefUPP(userRoutine: ConnectionToolDefProcPtr) -> ConnectionToolDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ConnectionToolDefProcPtr, ConnectionToolDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ConnectionToolDefProcPtr, ProcPtr>(userRoutine), uppConnectionToolDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeConnectionToolDefUPP(userUPP: ConnectionToolDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ConnectionSearchCallBackUPP = UniversalProcPtr;
/// How a `ConnectionSearchCallBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppConnectionSearchCallBackProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `ConnectionSearchCallBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewConnectionSearchCallBackUPP(userRoutine: ConnectionSearchCallBackProcPtr) -> ConnectionSearchCallBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ConnectionSearchCallBackProcPtr, ConnectionSearchCallBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ConnectionSearchCallBackProcPtr, ProcPtr>(userRoutine), uppConnectionSearchCallBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeConnectionSearchCallBackUPP(userUPP: ConnectionSearchCallBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ConnectionCompletionUPP = UniversalProcPtr;
/// How a `ConnectionCompletionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppConnectionCompletionProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `ConnectionCompletionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewConnectionCompletionUPP(userRoutine: ConnectionCompletionProcPtr) -> ConnectionCompletionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ConnectionCompletionProcPtr, ConnectionCompletionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ConnectionCompletionProcPtr, ProcPtr>(userRoutine), uppConnectionCompletionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeConnectionCompletionUPP(userUPP: ConnectionCompletionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ConnectionChooseIdleUPP = UniversalProcPtr;
/// How a `ConnectionChooseIdleProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppConnectionChooseIdleProcInfo: ProcInfoType = 0x00000000;
/// What the Toolbox takes for a `ConnectionChooseIdleProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewConnectionChooseIdleUPP(userRoutine: ConnectionChooseIdleProcPtr) -> ConnectionChooseIdleUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ConnectionChooseIdleProcPtr, ConnectionChooseIdleUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ConnectionChooseIdleProcPtr, ProcPtr>(userRoutine), uppConnectionChooseIdleProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeConnectionChooseIdleUPP(userUPP: ConnectionChooseIdleUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMIOPB {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub hConn: ConnHandle,
    pub theBuffer: Ptr,
    pub count: i32,
    pub flags: CMFlags,
    pub userCompletion: ConnectionCompletionUPP,
    pub timeout: i32,
    pub errCode: CMErr,
    pub channel: CMChannel,
    pub asyncEOM: i32,
    pub reserved1: i32,
    pub reserved2: INTEGER,
    pub version: INTEGER,
    pub refCon: i32,
    pub toolData1: i32,
    pub toolData2: i32,
}
impl Default for CMIOPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMIOPB>() == 56);

pub type CMIOPBPtr = *mut CMIOPB;

pub type ControlActionUPP = UniversalProcPtr;
/// How a `ControlActionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlActionProcInfo: ProcInfoType = 0x000002C0;
/// What the Toolbox takes for a `ControlActionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlActionUPP(userRoutine: ControlActionProcPtr) -> ControlActionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlActionProcPtr, ControlActionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlActionProcPtr, ProcPtr>(userRoutine), uppControlActionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlActionUPP(userUPP: ControlActionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ControlRecord {
    pub nextControl: ControlHandle,
    pub contrlOwner: WindowPtr,
    pub contrlRect: Rect,
    pub contrlVis: Byte,
    pub contrlHilite: Byte,
    pub contrlValue: INTEGER,
    pub contrlMin: INTEGER,
    pub contrlMax: INTEGER,
    pub contrlDefProc: Handle,
    pub contrlData: Handle,
    pub contrlAction: ControlActionUPP,
    pub contrlRfCon: LONGINT,
    pub contrlTitle: Str255,
}
impl Default for ControlRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ControlRecord>() == 296);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CtlCTab {
    pub ccSeed: LONGINT,
    pub ccReserved: INTEGER,
    pub ctSize: INTEGER,
    pub ctTable: cSpecArray,
}
impl Default for CtlCTab {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CtlCTab>() == 16);

pub type CCTabPtr = *mut CtlCTab;

pub type CCTabHandle = *mut CCTabPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AuxCtlRec {
    pub acNext: AuxCtlHandle,
    pub acOwner: ControlHandle,
    pub acCTable: CCTabHandle,
    pub acFlags: INTEGER,
    pub acReserved: LONGINT,
    pub acRefCon: LONGINT,
}
impl Default for AuxCtlRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AuxCtlRec>() == 22);

pub type AuxCtlPtr = *mut AuxCtlRec;

pub type AuxCtlHandle = *mut AuxCtlPtr;

pub type ControlRef = ControlHandle;

pub type ControlDefUPP = UniversalProcPtr;
/// How a `ControlDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlDefProcInfo: ProcInfoType = 0x00003BB0;
/// What the Toolbox takes for a `ControlDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlDefUPP(userRoutine: ControlDefProcPtr) -> ControlDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlDefProcPtr, ControlDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlDefProcPtr, ProcPtr>(userRoutine), uppControlDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlDefUPP(userUPP: ControlDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlPartCode = SInt16;

pub type ControlFocusPart = SInt16;

pub type ControlContentType = SInt16;

pub type ControlButtonGraphicAlignment = SInt16;

pub type ControlButtonTextAlignment = SInt16;

pub type ControlButtonTextPlacement = SInt16;

pub type ControlVariant = SInt16;

pub type EventModifiers = UInt16;

pub type ClickActivationResult = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlFontStyleRec {
    pub flags: SInt16,
    pub font: SInt16,
    pub size: SInt16,
    pub style: SInt16,
    pub mode: SInt16,
    pub just: SInt16,
    pub foreColor: RGBColor,
    pub backColor: RGBColor,
}
impl Default for ControlFontStyleRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ControlFontStyleRec>() == 24);

pub type ControlFontStylePtr = *mut ControlFontStyleRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union ControlButtonContentUnion {
    pub resID: SInt16,
    pub cIconHandle: CIconHandle,
    pub iconSuite: Handle,
    pub iconRef: Handle,
    pub picture: PicHandle,
    pub ICONHandle: Handle,
}
impl Default for ControlButtonContentUnion {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ControlButtonContentUnion>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ControlButtonContentInfo {
    pub contentType: ControlContentType,
    pub u: ControlButtonContentUnion,
}
impl Default for ControlButtonContentInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ControlButtonContentInfo>() == 6);

pub type ControlButtonContentInfoPtr = *mut ControlButtonContentInfo;

pub type ControlImageContentInfo = ControlButtonContentInfo;

pub type ControlImageContentInfoPtr = *mut ControlButtonContentInfo;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlEditTextSelectionRec {
    pub selStart: SInt16,
    pub selEnd: SInt16,
}
impl Default for ControlEditTextSelectionRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ControlEditTextSelectionRec>() == 4);

pub type ControlColorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, SInt16, SInt16, Boolean) -> OSStatus>;

pub type ControlKeyFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, *mut SInt16, *mut SInt16, *mut SInt16) -> SInt16>;

pub type ControlUserPaneDrawProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, SInt16)>;

pub type ControlUserPaneHitTestProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, Point) -> ControlPartCode>;

pub type ControlUserPaneTrackingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, Point, ControlActionUPP) -> ControlPartCode>;

pub type ControlUserPaneIdleProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef)>;

pub type ControlUserPaneKeyDownProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, SInt16, SInt16, SInt16) -> ControlPartCode>;

pub type ControlUserPaneActivateProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, Boolean)>;

pub type ControlUserPaneFocusProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlRef, ControlFocusPart) -> ControlPartCode>;

/// Names a control in its window (Mac OS 8.5).
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlID {
    pub signature: OSType,
    pub id: SInt32,
}
impl Default for ControlID {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ControlID>() == 8);

pub type ControlStripModuleProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, i32, *mut Rect, GrafPtr) -> i32>;

pub type CursorDevicePtr = *mut CursorDevice;

pub type ButtonOpcode = INTEGER;

pub type DBType = OSType;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DBAsyncParamBlockRec {
    pub completionProc: ProcPtr,
    pub result: OSErr,
    pub userRef: i32,
    pub ddevRef: i32,
    pub reserved: i32,
}
impl Default for DBAsyncParamBlockRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DBAsyncParamBlockRec>() == 18);

pub type DBAsyncParmBlkPtr = *mut DBAsyncParamBlockRec;

pub type QueryPtr = *mut QueryRecord;

pub type QueryHandle = *mut QueryPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ResultsRecord {
    pub numRows: INTEGER,
    pub numCols: INTEGER,
    pub colTypes: Handle,
    pub colData: Handle,
    pub colInfo: Handle,
}
impl Default for ResultsRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ResultsRecord>() == 16);

pub type DBStatusUPP = UniversalProcPtr;

pub type DBResultHandlerUPP = UniversalProcPtr;

pub type DebugComponentCallbackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SInt32, UInt32, *mut Boolean)>;

pub type DebugAssertOutputHandlerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(OSType, UInt32, *const c_char, *const c_char, *const c_char, *const c_char, SInt32, *mut c_void, ConstStr255Param)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DCtlEntry {
    /// not just Ptr
    pub dCtlDriver: umacdriverptr,
    pub dCtlFlags: INTEGER,
    pub dCtlQHdr: QHdr,
    pub dCtlPosition: LONGINT,
    pub dCtlStorage: Handle,
    pub dCtlRefNum: INTEGER,
    pub dCtlCurTicks: LONGINT,
    pub dCtlWindow: WindowPtr,
    pub dCtlDelay: INTEGER,
    pub dCtlEMask: INTEGER,
    pub dCtlMenu: INTEGER,
}
impl Default for DCtlEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DCtlEntry>() == 40);

pub type DCtlPtr = *mut DCtlEntry;

pub type DCtlHandle = *mut DCtlPtr;

pub type DCtlHandlePtr = *mut DCtlHandle;

pub type DriverUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct umacdriver {
    pub udrvrOpen: DriverUPP,
    /// read and write
    pub udrvrPrime: DriverUPP,
    /// control and killio
    pub udrvrCtl: DriverUPP,
    pub udrvrStatus: DriverUPP,
    pub udrvrClose: DriverUPP,
    pub udrvrName: Str255,
}
impl Default for umacdriver {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type umacdriverptr = *mut umacdriver;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ramdriver {
    pub drvrFlags: INTEGER,
    pub drvrDelay: INTEGER,
    pub drvrEMask: INTEGER,
    pub drvrMenu: INTEGER,
    pub drvrOpen: INTEGER,
    pub drvrPrime: INTEGER,
    pub drvrCtl: INTEGER,
    pub drvrStatus: INTEGER,
    pub drvrClose: INTEGER,
    pub drvrName: c_char,
}
impl Default for ramdriver {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ramdriver>() == 20);

pub type ramdriverptr = *mut ramdriver;

pub type ramdriverhand = *mut ramdriverptr;

pub type DriverRoutineType = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DRVRHeader {
    pub drvrFlags: INTEGER,
    pub drvrDelay: INTEGER,
    pub drvrEMask: INTEGER,
    pub drvrMenu: INTEGER,
    pub drvrOpen: INTEGER,
    pub drvrPrime: INTEGER,
    pub drvrCtl: INTEGER,
    pub drvrStatus: INTEGER,
    pub drvrClose: INTEGER,
    pub drvrName: Str255,
}
impl Default for DRVRHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DRVRHeader>() == 274);

pub type DRVRHeaderPtr = *mut DRVRHeader;

pub type DRVRHeaderHandle = *mut DRVRHeaderPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DialogRecord {
    pub window: WindowRecord,
    pub items: Handle,
    pub textH: TEHandle,
    pub editField: INTEGER,
    pub editOpen: INTEGER,
    pub aDefItem: INTEGER,
}
impl Default for DialogRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DialogRecord>() == 170);

pub type DialogPeek = *mut DialogRecord;

pub type CDialogPtr = CWindowPtr;

pub type DialogPtr = WindowPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogTemplate {
    pub boundsRect: Rect,
    pub procID: INTEGER,
    pub visible: Boolean,
    pub filler1: Boolean,
    pub goAwayFlag: Boolean,
    pub filler2: Boolean,
    pub refCon: LONGINT,
    pub itemsID: INTEGER,
    pub title: Str255,
}
impl Default for DialogTemplate {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DialogTemplate>() == 276);

pub type DialogTPtr = *mut DialogTemplate;

pub type DialogTHndl = *mut DialogTPtr;

pub type StageList = i16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlertTemplate {
    pub boundsRect: Rect,
    pub itemsID: INTEGER,
    pub stages: StageList,
}
impl Default for AlertTemplate {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AlertTemplate>() == 12);

pub type AlertTPtr = *mut AlertTemplate;

pub type AlertTHndl = *mut AlertTPtr;

pub type DITLMethod = i16;

pub type SoundUPP = UniversalProcPtr;
/// How a `SoundProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSoundProcInfo: ProcInfoType = 0x00000080;
/// What the Toolbox takes for a `SoundProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSoundUPP(userRoutine: SoundProcPtr) -> SoundUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SoundProcPtr, SoundUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SoundProcPtr, ProcPtr>(userRoutine), uppSoundProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSoundUPP(userUPP: SoundUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ModalFilterUPP = UniversalProcPtr;
/// How a `ModalFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppModalFilterProcInfo: ProcInfoType = 0x00000FD0;
/// What the Toolbox takes for a `ModalFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewModalFilterUPP(userRoutine: ModalFilterProcPtr) -> ModalFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ModalFilterProcPtr, ModalFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ModalFilterProcPtr, ProcPtr>(userRoutine), uppModalFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeModalFilterUPP(userUPP: ModalFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ModalFilterYDUPP = UniversalProcPtr;
/// How a `ModalFilterYDProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppModalFilterYDProcInfo: ProcInfoType = 0x00003FD0;
/// What the Toolbox takes for a `ModalFilterYDProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewModalFilterYDUPP(userRoutine: ModalFilterYDProcPtr) -> ModalFilterYDUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ModalFilterYDProcPtr, ModalFilterYDUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ModalFilterYDProcPtr, ProcPtr>(userRoutine), uppModalFilterYDProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeModalFilterYDUPP(userUPP: ModalFilterYDUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type UserItemUPP = UniversalProcPtr;
/// How a `UserItemProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppUserItemProcInfo: ProcInfoType = 0x000002C0;
/// What the Toolbox takes for a `UserItemProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewUserItemUPP(userRoutine: UserItemProcPtr) -> UserItemUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<UserItemProcPtr, UserItemUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<UserItemProcPtr, ProcPtr>(userRoutine), uppUserItemProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeUserItemUPP(userUPP: UserItemUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DialogRef = DialogPtr;

pub type DialogItemIndex = i16;

pub type DialogItemType = i16;

pub type AlertType = SInt16;

/// The buttons and position of a StandardAlert.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AlertStdAlertParamRec {
    pub movable: Boolean,
    pub helpButton: Boolean,
    pub filterProc: ModalFilterUPP,
    pub defaultText: StringPtr,
    pub cancelText: StringPtr,
    pub otherText: StringPtr,
    pub defaultButton: SInt16,
    pub cancelButton: SInt16,
    pub position: UInt16,
}
impl Default for AlertStdAlertParamRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AlertStdAlertParamRec>() == 24);

pub type AlertStdAlertParamPtr = *mut AlertStdAlertParamRec;

pub type DictionaryDataInsertMode = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DictionaryInformation {
    pub dictionaryFSSpec: FSSpec,
    pub numberOfRecords: i32,
    pub currentGarbageSize: i32,
    pub script: ScriptCode,
    pub maximumKeyLength: INTEGER,
    pub keyAttributes: INTEGER,
}
impl Default for DictionaryInformation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DictionaryInformation>() == 84);

pub type DCMObjectID = *mut OpaqueDCMObjectID;

pub type DCMAccessMethodID = DCMObjectID;

pub type DCMDictionaryID = DCMObjectID;

pub type DCMObjectRef = *mut OpaqueDCMObjectRef;

pub type DCMDictionaryRef = DCMObjectRef;

pub type DCMObjectIterator = *mut OpaqueDCMObjectIterator;

pub type DCMDictionaryIterator = DCMObjectIterator;

pub type DCMAccessMethodIterator = DCMObjectIterator;

pub type DCMAccessMethodFeature = OptionBits;

pub type DCMFoundRecordIterator = *mut OpaqueDCMFoundRecordIterator;

pub type DCMUniqueID = UInt32;

pub type DCMFieldTag = DescType;

pub type DCMFieldType = DescType;

pub type DCMFindMethod = OSType;

pub type DCMFieldAttributes = OptionBits;

pub type DCMProgressFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Boolean, UInt16, UInt32) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DCMDictionaryHeader {
    pub headerSignature: FourCharCode,
    pub headerVersion: UInt32,
    pub headerSize: ByteCount,
    pub accessMethod: Str63,
}
impl Default for DCMDictionaryHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DrvSts {
    pub track: INTEGER,
    pub writeProt: SignedByte,
    pub diskInPlace: SignedByte,
    pub installed: SignedByte,
    pub sides: SignedByte,
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub dQDrive: INTEGER,
    pub dQRefNum: INTEGER,
    pub dQFSID: INTEGER,
    pub twoSideFmt: SignedByte,
    pub needsFlush: SignedByte,
    pub diskErrs: INTEGER,
}
impl Default for DrvSts {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DrvSts>() == 22);

pub type DMNotificationUPP = UniversalProcPtr;
/// How a `DMNotificationProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDMNotificationProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `DMNotificationProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDMNotificationUPP(userRoutine: DMNotificationProcPtr) -> DMNotificationUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DMNotificationProcPtr, DMNotificationUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DMNotificationProcPtr, ProcPtr>(userRoutine), uppDMNotificationProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDMNotificationUPP(userUPP: DMNotificationUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DisplayIDType = u32;

pub type DMProcessInfoPtr = *mut ProcessSerialNumber;

pub type AVIDType = UInt32;

pub type DMListType = *mut c_void;

pub type DMListIndexType = UInt32;

pub type DMFidelityType = UInt32;

pub type DMExtendedNotificationProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, i16, *mut c_void)>;

pub type VDSwitchInfoPtr = *mut VDSwitchInfoRec;

pub type VDResolutionInfoPtr = *mut VDResolutionInfoRec;

pub type VDTimingInfoPtr = *mut VDTimingInfoRec;

pub type VPBlockPtr = *mut VPBlock;

pub type AVPowerStatePtr = *mut VDPowerStateRec;

pub type DMModalFilterUPP = *mut c_void;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AVLocationRec {
    pub locationConstant: u32,
}
impl Default for AVLocationRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AVLocationPtr = *mut AVLocationRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DMComponentListEntryRec {
    pub itemID: DisplayIDType,
    pub itemComponent: Component,
    pub itemDescription: ComponentDescription,
    pub itemClass: ResType,
    pub itemFidelity: DMFidelityType,
    pub itemSubClass: ResType,
    pub itemSort: Point,
    pub itemFlags: u32,
    pub itemReserved: ResType,
    pub itemFuture1: u32,
    pub itemFuture2: u32,
    pub itemFuture3: u32,
    pub itemFuture4: u32,
}
impl Default for DMComponentListEntryRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMComponentListEntryPtr = *mut DMComponentListEntryRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DMDepthInfoRec {
    pub depthSwitchInfo: VDSwitchInfoPtr,
    pub depthVPBlock: VPBlockPtr,
    pub depthFlags: UInt32,
    pub depthReserved1: UInt32,
    pub depthReserved2: UInt32,
}
impl Default for DMDepthInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMDepthInfoPtr = *mut DMDepthInfoRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DMDepthInfoBlockRec {
    pub depthBlockCount: u32,
    pub depthVPBlock: DMDepthInfoPtr,
    pub depthBlockFlags: u32,
    pub depthBlockReserved1: u32,
    pub depthBlockReserved2: u32,
}
impl Default for DMDepthInfoBlockRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMDepthInfoBlockPtr = *mut DMDepthInfoBlockRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DMDisplayTimingInfoRec {
    pub timingInfoVersion: UInt32,
    pub timingInfoAttributes: UInt32,
    pub timingInfoRelativeQuality: SInt32,
    pub timingInfoRelativeDefault: SInt32,
    pub timingInfoReserved: [UInt32; 16],
}
impl Default for DMDisplayTimingInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMDisplayTimingInfoPtr = *mut DMDisplayTimingInfoRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DMDisplayModeListEntryRec {
    pub displayModeFlags: UInt32,
    pub displayModeSwitchInfo: VDSwitchInfoPtr,
    pub displayModeResolutionInfo: VDResolutionInfoPtr,
    pub displayModeTimingInfo: VDTimingInfoPtr,
    pub displayModeDepthBlockInfo: DMDepthInfoBlockPtr,
    pub displayModeVersion: UInt32,
    pub displayModeName: StringPtr,
    pub displayModeDisplayInfo: DMDisplayTimingInfoPtr,
}
impl Default for DMDisplayModeListEntryRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMDisplayModeListEntryPtr = *mut DMDisplayModeListEntryRec;

pub type DMComponentListIteratorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, DMListIndexType, DMComponentListEntryPtr)>;

pub type DMDisplayModeListIteratorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, DMListIndexType, DMDisplayModeListEntryPtr)>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GammaTbl {
    pub gVersion: SInt16,
    pub gType: SInt16,
    pub gFormulaSize: SInt16,
    pub gChanCnt: SInt16,
    pub gDataCnt: SInt16,
    pub gDataWidth: SInt16,
    pub gFormulaData: [SInt16; 1],
}
impl Default for GammaTbl {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type GammaTblPtr = *mut GammaTbl;

pub type GammaTblHandle = *mut GammaTblPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DMMakeAndModelRec {
    pub manufacturer: ResType,
    pub model: UInt32,
    pub serialNumber: UInt32,
    pub manufactureDate: UInt32,
    pub makeReserved: [UInt32; 4],
}
impl Default for DMMakeAndModelRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMMakeAndModelPtr = *mut DMMakeAndModelRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DisplayListEntryRec {
    pub displayListEntryGDevice: GDHandle,
    pub displayListEntryDisplayID: DisplayIDType,
    pub displayListEntryIncludeFlags: UInt32,
    pub displayListEntryReserved1: UInt32,
    pub displayListEntryReserved2: UInt32,
    pub displayListEntryReserved3: UInt32,
    pub displayListEntryReserved4: UInt32,
    pub displayListEntryReserved5: UInt32,
}
impl Default for DisplayListEntryRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DisplayListEntryPtr = *mut DisplayListEntryRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DMProfileListEntryRec {
    pub profileRef: *mut OpaqueCMProfileRef,
    pub profileReserved1: Ptr,
    pub profileReserved2: Ptr,
    pub profileReserved3: Ptr,
}
impl Default for DMProfileListEntryRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DMProfileListEntryPtr = *mut DMProfileListEntryRec;

pub type DMDisplayListIteratorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, DMListIndexType, DisplayListEntryPtr)>;

pub type DMProfileListIteratorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, DMListIndexType, DMProfileListEntryPtr)>;

pub type DragRef = Ptr;

pub type DragItemRef = UInt32;

pub type FlavorType = OSType;

pub type DragAttributes = UInt32;

pub type DragBehaviors = UInt32;

pub type DragImageFlags = UInt32;

pub type FlavorFlags = UInt32;

pub type DragTrackingMessage = INTEGER;

pub type DragRegionMessage = INTEGER;

pub type ZoomAcceleration = INTEGER;

pub type DragReference = DragRef;

pub type ItemReference = DragItemRef;

/// The data behind a flavorTypeHFS flavor: an existing file, given as
/// an FSSpec.  This is what the Finder puts in a drag when what is
/// being dragged is a file.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HFSFlavor {
    pub fileType: OSType,
    pub fileCreator: OSType,
    pub fdFlags: UInt16,
    pub fileSpec: FSSpec,
}
impl Default for HFSFlavor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HFSFlavor>() == 80);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromiseHFSFlavor {
    pub fileType: OSType,
    pub fileCreator: OSType,
    pub fdFlags: UInt16,
    pub promisedFlavor: FlavorType,
}
impl Default for PromiseHFSFlavor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PromiseHFSFlavor>() == 14);

pub type DragTrackingHandlerUPP = UniversalProcPtr;
/// How a `DragTrackingHandlerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDragTrackingHandlerProcInfo: ProcInfoType = 0x00003FA0;
/// What the Toolbox takes for a `DragTrackingHandlerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDragTrackingHandlerUPP(userRoutine: DragTrackingHandlerProcPtr) -> DragTrackingHandlerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DragTrackingHandlerProcPtr, DragTrackingHandlerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DragTrackingHandlerProcPtr, ProcPtr>(userRoutine), uppDragTrackingHandlerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDragTrackingHandlerUPP(userUPP: DragTrackingHandlerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DragReceiveHandlerUPP = UniversalProcPtr;
/// How a `DragReceiveHandlerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDragReceiveHandlerProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `DragReceiveHandlerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDragReceiveHandlerUPP(userRoutine: DragReceiveHandlerProcPtr) -> DragReceiveHandlerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DragReceiveHandlerProcPtr, DragReceiveHandlerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DragReceiveHandlerProcPtr, ProcPtr>(userRoutine), uppDragReceiveHandlerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDragReceiveHandlerUPP(userUPP: DragReceiveHandlerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DragSendDataUPP = UniversalProcPtr;
/// How a `DragSendDataProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDragSendDataProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `DragSendDataProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDragSendDataUPP(userRoutine: DragSendDataProcPtr) -> DragSendDataUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DragSendDataProcPtr, DragSendDataUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DragSendDataProcPtr, ProcPtr>(userRoutine), uppDragSendDataProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDragSendDataUPP(userUPP: DragSendDataUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DragInputUPP = UniversalProcPtr;
/// How a `DragInputProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDragInputProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `DragInputProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDragInputUPP(userRoutine: DragInputProcPtr) -> DragInputUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DragInputProcPtr, DragInputUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DragInputProcPtr, ProcPtr>(userRoutine), uppDragInputProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDragInputUPP(userUPP: DragInputUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DragDrawingUPP = UniversalProcPtr;
/// How a `DragDrawingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDragDrawingProcInfo: ProcInfoType = 0x000FFFA0;
/// What the Toolbox takes for a `DragDrawingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDragDrawingUPP(userRoutine: DragDrawingProcPtr) -> DragDrawingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DragDrawingProcPtr, DragDrawingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DragDrawingProcPtr, ProcPtr>(userRoutine), uppDragDrawingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDragDrawingUPP(userUPP: DragDrawingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DSpDepthMask = u32;

pub type DSpColorNeeds = u32;

pub type DSpContextOption = u32;

pub type DSpBufferKind = u32;

pub type DSpBufferScale = u32;

pub type DSpContextState = u32;

pub type DSpContextReference = *mut DSpContextPrivate;

pub type DSpAltBufferReference = *mut DSpAltBufferPrivate;
