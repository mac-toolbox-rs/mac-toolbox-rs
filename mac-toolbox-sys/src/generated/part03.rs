#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture {
    pub picSize: INTEGER,
    pub picFrame: Rect,
}
impl Default for Picture {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Picture>() == 10);

pub type PicPtr = *mut Picture;

pub type PicHandle = *mut PicPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenState {
    pub pnLoc: Point,
    pub pnSize: Point,
    pub pnMode: INTEGER,
    pub pnPat: Pattern,
}
impl Default for PenState {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PenState>() == 18);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RGBColor {
    pub red: u16,
    pub green: u16,
    pub blue: u16,
}
impl Default for RGBColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RGBColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HSVColor {
    pub hue: SmallFract,
    pub saturation: SmallFract,
    pub value: SmallFract,
}
impl Default for HSVColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HSVColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HSLColor {
    pub hue: SmallFract,
    pub saturation: SmallFract,
    pub lightness: SmallFract,
}
impl Default for HSLColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HSLColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CMYColor {
    pub cyan: SmallFract,
    pub magenta: SmallFract,
    pub yellow: SmallFract,
}
impl Default for CMYColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMYColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorSpec {
    pub value: INTEGER,
    pub rgb: RGBColor,
}
impl Default for ColorSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ColorSpec>() == 8);

pub type cSpecArray = [ColorSpec; 1];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorTable {
    pub ctSeed: LONGINT,
    pub ctFlags: u16,
    pub ctSize: INTEGER,
    pub ctTable: cSpecArray,
}
impl Default for ColorTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ColorTable>() == 16);

pub type CTabPtr = *mut ColorTable;

pub type CTabHandle = *mut CTabPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CQDProcs {
    pub textProc: QDTextUPP,
    pub lineProc: QDLineUPP,
    pub rectProc: QDRectUPP,
    pub rRectProc: QDRRectUPP,
    pub ovalProc: QDOvalUPP,
    pub arcProc: QDArcUPP,
    pub polyProc: QDPolyUPP,
    pub rgnProc: QDRgnUPP,
    pub bitsProc: QDBitsUPP,
    pub commentProc: QDCommentUPP,
    pub txMeasProc: QDTexMeasUPP,
    pub getPicProc: QDGetPicUPP,
    pub putPicProc: QDPutPicUPP,
    pub opcodeProc: Ptr,
    pub newProc1Proc: Ptr,
    pub newProc2Proc: Ptr,
    pub newProc3Proc: Ptr,
    pub newProc4Proc: Ptr,
    pub newProc5Proc: Ptr,
    pub newProc6Proc: Ptr,
}
impl Default for CQDProcs {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CQDProcs>() == 80);

pub type CQDProcsPtr = *mut CQDProcs;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PixMap {
    pub baseAddr: Ptr,
    pub rowBytes: INTEGER,
    pub bounds: Rect,
    pub pmVersion: INTEGER,
    pub packType: INTEGER,
    pub packSize: LONGINT,
    pub hRes: Fixed,
    pub vRes: Fixed,
    pub pixelType: INTEGER,
    pub pixelSize: INTEGER,
    pub cmpCount: INTEGER,
    pub cmpSize: INTEGER,
    pub planeBytes: LONGINT,
    pub pmTable: CTabHandle,
    pub pmReserved: LONGINT,
}
impl Default for PixMap {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PixMap>() == 50);

pub type PixMapPtr = *mut PixMap;

pub type PixMapHandle = *mut PixMapPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PixPat {
    pub patType: INTEGER,
    pub patMap: PixMapHandle,
    pub patData: Handle,
    pub patXData: Handle,
    pub patXValid: INTEGER,
    pub patXMap: Handle,
    pub pat1Data: Pattern,
}
impl Default for PixPat {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PixPat>() == 28);

pub type PixPatPtr = *mut PixPat;

pub type PixPatHandle = *mut PixPatPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CGrafPort {
    pub device: INTEGER,
    pub portPixMap: PixMapHandle,
    pub portVersion: INTEGER,
    pub grafVars: Handle,
    pub chExtra: INTEGER,
    pub pnLocHFrac: INTEGER,
    pub portRect: Rect,
    pub visRgn: RgnHandle,
    pub clipRgn: RgnHandle,
    pub bkPixPat: PixPatHandle,
    pub rgbFgColor: RGBColor,
    pub rgbBkColor: RGBColor,
    pub pnLoc: Point,
    pub pnSize: Point,
    pub pnMode: INTEGER,
    pub pnPixPat: PixPatHandle,
    pub fillPixPat: PixPatHandle,
    pub pnVis: INTEGER,
    pub txFont: INTEGER,
    pub txFace: Style,
    pub filler: Byte,
    pub txMode: INTEGER,
    pub txSize: INTEGER,
    pub spExtra: Fixed,
    pub fgColor: LONGINT,
    pub bkColor: LONGINT,
    pub colrBit: INTEGER,
    pub patStretch: INTEGER,
    pub picSave: Handle,
    pub rgnSave: Handle,
    pub polySave: Handle,
    pub grafProcs: CQDProcsPtr,
}
impl Default for CGrafPort {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CGrafPort>() == 108);

pub type CGrafPtr = *mut CGrafPort;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CCrsr {
    pub crsrType: INTEGER,
    pub crsrMap: PixMapHandle,
    pub crsrData: Handle,
    pub crsrXData: Handle,
    pub crsrXValid: INTEGER,
    pub crsrXHandle: Handle,
    pub crsr1Data: Bits16,
    pub crsrMask: Bits16,
    pub crsrHotSpot: Point,
    pub crsrXTable: LONGINT,
    pub crsrID: LONGINT,
}
impl Default for CCrsr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CCrsr>() == 96);

pub type CCrsrPtr = *mut CCrsr;

pub type CCrsrHandle = *mut CCrsrPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchRec {
    pub red: u16,
    pub green: u16,
    pub blue: u16,
    pub matchData: i32,
}
impl Default for MatchRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MatchRec>() == 10);

pub type BytePtr = *mut Byte;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QDGlobals {
    pub privates: [c_char; 76],
    pub randSeed: i32,
    pub screenBits: BitMap,
    pub arrow: Cursor,
    pub dkGray: Pattern,
    pub ltGray: Pattern,
    pub gray: Pattern,
    pub black: Pattern,
    pub white: Pattern,
    pub thePort: GrafPtr,
}
impl Default for QDGlobals {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type QDGlobalsPtr = *mut QDGlobals;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovieRecord {
    pub data: [LONGINT; 1],
}
impl Default for MovieRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MovieRecord>() == 4);

pub type Movie = *mut MovieRecord;

pub type TimeValue = LONGINT;

pub type QTAtom = LONGINT;

pub type QTAtomType = LONGINT;

pub type QTAtomID = LONGINT;

pub type QTAtomContainer = Handle;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixRecord {
    pub matrix: [[Fixed; 3]; 3],
}
impl Default for MatrixRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type MatrixRecordPtr = *mut MatrixRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedPoint {
    pub x: Fixed,
    pub y: Fixed,
}
impl Default for FixedPoint {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedRect {
    pub left: Fixed,
    pub top: Fixed,
    pub right: Fixed,
    pub bottom: Fixed,
}
impl Default for FixedRect {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CompressorComponent = Component;

pub type DecompressorComponent = Component;

pub type CodecComponent = Component;

pub type CodecType = i32;

pub type CodecFlags = u16;

pub type CodecQ = u32;

pub type DataProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut Ptr, i32, i32) -> OSErr>;

pub type FlushProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Ptr, i32, i32) -> OSErr>;

pub type CompletionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(OSErr, INTEGER, i32)>;

pub type ProgressProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, Fixed, i32) -> OSErr>;

pub type StdPixProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut PixMap, *mut Rect, *mut MatrixRecord, INTEGER, RgnHandle, *mut PixMap, *mut Rect, INTEGER)>;

pub type ImageSequence = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ProgressProcRecord {
    pub progressProc: ProgressProcPtr,
    pub progressRefCon: i32,
}
impl Default for ProgressProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ProgressProcRecordPtr = *mut ProgressProcRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CompletionProcRecord {
    pub completionProc: CompletionProcPtr,
    pub completionRefCon: i32,
}
impl Default for CompletionProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CompletionProcRecordPtr = *mut CompletionProcRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DataProcRecord {
    pub dataProc: DataProcPtr,
    pub dataRefCon: i32,
}
impl Default for DataProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DataProcRecordPtr = *mut DataProcRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FlushProcRecord {
    pub flushProc: FlushProcPtr,
    pub flushRefCon: i32,
}
impl Default for FlushProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FlushProcRecordPtr = *mut FlushProcRecord;

pub type AlignmentProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut Rect, i32)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AlignmentProcRecord {
    pub alignmentProc: AlignmentProcPtr,
    pub alignmentRefCon: i32,
}
impl Default for AlignmentProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AlignmentProcRecordPtr = *mut AlignmentProcRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataRateParams {
    pub dataRate: i32,
    pub dataOverrun: i32,
    pub frameDuration: i32,
    pub keyFrameRate: i32,
    pub minSpatialQuality: CodecQ,
    pub minTemporalQuality: CodecQ,
}
impl Default for DataRateParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DataRateParamsPtr = *mut DataRateParams;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageDescription {
    pub idSize: i32,
    pub cType: CodecType,
    pub resvd1: i32,
    pub resvd2: INTEGER,
    pub dataRefIndex: INTEGER,
    pub version: INTEGER,
    pub revisionLevel: INTEGER,
    pub vendor: i32,
    pub temporalQuality: CodecQ,
    pub spatialQuality: CodecQ,
    pub width: INTEGER,
    pub height: INTEGER,
    pub hRes: Fixed,
    pub vRes: Fixed,
    pub dataSize: i32,
    pub frameCount: INTEGER,
    pub name: [c_char; 32],
    pub depth: INTEGER,
    pub clutID: INTEGER,
}
impl Default for ImageDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ImageDescriptionPtr = *mut ImageDescription;

pub type ImageDescriptionHandle = *mut *mut ImageDescription;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodecInfo {
    pub typeName: [c_char; 32],
    pub version: INTEGER,
    pub revisionLevel: INTEGER,
    pub vendor: i32,
    pub decompressFlags: i32,
    pub compressFlags: i32,
    pub formatFlags: i32,
    pub compressionAccuracy: u8,
    pub decompressionAccuracy: u8,
    pub compressionSpeed: u16,
    pub decompressionSpeed: u16,
    pub compressionLevel: u8,
    pub resvd: c_char,
    pub minimumHeight: INTEGER,
    pub minimumWidth: INTEGER,
    pub decompressPipelineLatency: INTEGER,
    pub compressPipelineLatency: INTEGER,
    pub privateData: i32,
}
impl Default for CodecInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CodecNameSpec {
    pub codec: CodecComponent,
    pub cType: CodecType,
    pub typeName: [c_char; 32],
    pub name: Handle,
}
impl Default for CodecNameSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CodecNameSpecList {
    pub count: INTEGER,
    pub list: [CodecNameSpec; 1],
}
impl Default for CodecNameSpecList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CodecNameSpecListPtr = *mut CodecNameSpecList;

pub type MatrixFlags = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackRecord {
    pub data: [i32; 1],
}
impl Default for TrackRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type Track = *mut TrackRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaRecord {
    pub data: [i32; 1],
}
impl Default for MediaRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type Media = *mut MediaRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserDataRecord {
    pub data: [i32; 1],
}
impl Default for UserDataRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type UserData = *mut UserDataRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackEditStateRecord {
    pub data: [i32; 1],
}
impl Default for TrackEditStateRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type TrackEditState = *mut TrackEditStateRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovieEditStateRecord {
    pub data: [i32; 1],
}
impl Default for MovieEditStateRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type MovieEditState = *mut MovieEditStateRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleDescription {
    pub descSize: i32,
    pub dataFormat: i32,
    pub resvd1: i32,
    pub resvd2: INTEGER,
    pub dataRefIndex: INTEGER,
}
impl Default for SampleDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SampleDescriptionPtr = *mut SampleDescription;

pub type SampleDescriptionHandle = *mut *mut SampleDescription;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundDescription {
    pub descSize: i32,
    pub dataFormat: i32,
    pub resvd1: i32,
    pub resvd2: INTEGER,
    pub dataRefIndex: INTEGER,
    pub version: INTEGER,
    pub revlevel: INTEGER,
    pub vendor: i32,
    pub numChannels: INTEGER,
    pub sampleSize: INTEGER,
    pub compressionID: INTEGER,
    pub packetSize: INTEGER,
    pub sampleRate: Fixed,
}
impl Default for SoundDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SoundDescriptionPtr = *mut SoundDescription;

pub type SoundDescriptionHandle = *mut *mut SoundDescription;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextDescription {
    pub size: i32,
    pub type_: i32,
    pub resvd1: i32,
    pub resvd2: INTEGER,
    pub dataRefIndex: INTEGER,
    pub displayFlags: i32,
    pub textJustification: i32,
    pub bgColor: RGBColor,
    pub defaultTextBox: Rect,
    pub defaultStyle: ScrpSTElement,
}
impl Default for TextDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type TextDescriptionPtr = *mut TextDescription;

pub type TextDescriptionHandle = *mut *mut TextDescription;

pub type MovieRgnCoverProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Movie, RgnHandle, i32) -> OSErr>;

pub type MovieRgnCoverProc = MovieRgnCoverProcPtr;

pub type MovieProgressProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Movie, INTEGER, INTEGER, Fixed, i32) -> OSErr>;

pub type MediaHandler = ComponentInstance;

pub type DataHandler = ComponentInstance;

pub type MediaHandlerComponent = Component;

pub type DataHandlerComponent = Component;

pub type HandlerError = ComponentResult;

pub type TimeScale = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Int64 {
    pub hi: i32,
    pub lo: i32,
}
impl Default for Int64 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CompTimeValue = Int64;

pub type TimeBaseFlags = u32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeBaseRecord {
    pub data: [i32; 1],
}
impl Default for TimeBaseRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type TimeBase = *mut TimeBaseRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallBackRecord {
    pub data: [i32; 1],
}
impl Default for CallBackRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type QTCallBack = *mut CallBackRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TimeRecord {
    pub value: CompTimeValue,
    pub scale: TimeScale,
    pub base: TimeBase,
}
impl Default for TimeRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type QTCallBackFlags = u16;

pub type TimeBaseStatus = u32;

pub type QTCallBackType = u16;

pub type QTCallBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTCallBack, i32)>;

pub type QTCallBackProc = QTCallBackProcPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTCallBackHeader {
    pub callBackFlags: i32,
    pub reserved1: i32,
    pub qtPrivate: [c_char; 40],
}
impl Default for QTCallBackHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type MoviePreviewCallOutProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32) -> Boolean>;

pub type MoviePreviewCallOutProc = MoviePreviewCallOutProcPtr;

pub type nextTimeFlagsEnum = u16;

pub type createMovieFileFlagsEnum = u32;

pub type movieFlattenFlagsEnum = u32;

pub type dataRefAttributesFlags = u32;

pub type playHintsEnum = u32;

pub type mediaHandlerFlagsEnum = u32;

pub type ErrorProcPtr = ::core::option::Option<unsafe extern "pascal" fn(OSErr, i32)>;

pub type TextMediaProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Handle, Movie, *mut INTEGER, i32) -> OSErr>;

pub type MovieController = ComponentInstance;

pub type mcAction = INTEGER;

pub type mcFlags = u32;

pub type MCActionFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(MovieController, *mut INTEGER, *mut c_void) -> Boolean>;

pub type MCActionFilter = MCActionFilterProcPtr;

pub type MCActionFilterWithRefConProcPtr = ::core::option::Option<unsafe extern "pascal" fn(MovieController, INTEGER, *mut c_void, i32) -> Boolean>;

pub type MCActionFilterWithRefCon = MCActionFilterWithRefConProcPtr;

pub type SeqGrabComponent = ComponentInstance;

pub type SGChannel = ComponentInstance;

pub type SeqGrabDataOutputEnum = u32;

pub type SeqGrabUsageEnum = u32;

pub type SeqGrabChannelInfoEnum = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct seqGrabFrameInfo {
    pub frameOffset: i32,
    pub frameTime: i32,
    pub frameSize: i32,
    pub frameChannel: SGChannel,
    pub frameRefCon: i32,
}
impl Default for seqGrabFrameInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SGDataProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, Ptr, i32, *mut i32, i32, TimeValue, INTEGER, i32) -> OSErr>;

pub type SGDataProc = SGDataProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SGDeviceName {
    pub name: Str63,
    pub icon: Handle,
    pub flags: i32,
    pub refCon: i32,
    pub reserved: i32,
}
impl Default for SGDeviceName {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SGDeviceListRecord {
    pub count: INTEGER,
    pub selectedIndex: INTEGER,
    pub reserved: i32,
    pub entry: [SGDeviceName; 1],
}
impl Default for SGDeviceListRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SGDeviceListPtr = *mut SGDeviceListRecord;

pub type SGDeviceList = *mut *mut SGDeviceListRecord;

pub type SGModalFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, *mut EventRecord, *mut INTEGER, i32) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SGCompressInfo {
    pub buffer: Ptr,
    pub bufferSize: u32,
    pub similarity: u8,
    pub reserved: u8,
}
impl Default for SGCompressInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type GrabProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, i32) -> ComponentResult>;

pub type GrabProc = GrabProcPtr;

pub type GrabCompleteProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, *mut Boolean, i32) -> ComponentResult>;

pub type GrabCompleteProc = GrabCompleteProcPtr;

pub type DisplayProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, *mut MatrixRecord, RgnHandle, i32) -> ComponentResult>;

pub type DisplayProc = DisplayProcPtr;

pub type CompressProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, i32) -> ComponentResult>;

pub type CompressProc = CompressProcPtr;

pub type CompressCompleteProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, *mut Boolean, *mut SGCompressInfo, i32) -> ComponentResult>;

pub type CompressCompleteProc = CompressCompleteProcPtr;

pub type AddFrameProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, TimeValue, TimeScale, *const SGCompressInfo, i32) -> ComponentResult>;

pub type AddFrameProc = AddFrameProcPtr;

pub type TransferFrameProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, INTEGER, *mut MatrixRecord, RgnHandle, i32) -> ComponentResult>;

pub type TransferFrameProc = TransferFrameProcPtr;

pub type GrabCompressCompleteProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, *mut Boolean, *mut SGCompressInfo, *mut TimeRecord, i32) -> ComponentResult>;

pub type GrabCompressCompleteProc = GrabCompressCompleteProcPtr;

pub type DisplayCompressProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SGChannel, Ptr, ImageDescriptionHandle, *mut MatrixRecord, RgnHandle, i32) -> ComponentResult>;

pub type DisplayCompressProc = DisplayCompressProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VideoBottles {
    pub procCount: INTEGER,
    pub grabProc: GrabProc,
    pub grabCompleteProc: GrabCompleteProc,
    pub displayProc: DisplayProc,
    pub compressProc: CompressProc,
    pub compressCompleteProc: CompressCompleteProc,
    pub addFrameProc: AddFrameProc,
    pub transferFrameProc: TransferFrameProc,
    pub grabCompressCompleteProc: GrabCompressCompleteProc,
    pub displayCompressProc: DisplayCompressProc,
}
impl Default for VideoBottles {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VideoDigitizerComponent = ComponentInstance;

pub type VideoDigitizerError = ComponentResult;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DigitizerInfo {
    pub vdigType: INTEGER,
    pub inputCapabilityFlags: i32,
    pub outputCapabilityFlags: i32,
    pub inputCurrentFlags: i32,
    pub outputCurrentFlags: i32,
    pub slot: INTEGER,
    pub gdh: GDHandle,
    pub maskgdh: GDHandle,
    pub minDestHeight: INTEGER,
    pub minDestWidth: INTEGER,
    pub maxDestHeight: INTEGER,
    pub maxDestWidth: INTEGER,
    pub blendLevels: INTEGER,
    pub reserved: i32,
}
impl Default for DigitizerInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VdigBufferRec {
    pub dest: PixMapHandle,
    pub location: Point,
    pub reserved: i32,
}
impl Default for VdigBufferRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VdigBufferRecList {
    pub count: INTEGER,
    pub matrix: MatrixRecordPtr,
    pub mask: RgnHandle,
    pub list: [VdigBufferRec; 1],
}
impl Default for VdigBufferRecList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VdigBufferRecListPtr = *mut VdigBufferRecList;

pub type VdigBufferRecListHandle = *mut *mut VdigBufferRecList;

pub type VdigIntProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, i32)>;

pub type VdigIntProc = VdigIntProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VDCompressionList {
    pub codec: CodecComponent,
    pub cType: CodecType,
    pub typeName: Str63,
    pub name: Str63,
    pub formatFlags: i32,
    pub compressFlags: i32,
    pub reserved: i32,
}
impl Default for VDCompressionList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDCompressionListPtr = *mut VDCompressionList;

pub type VDCompressionListHandle = *mut *mut VDCompressionList;

pub type SCModalFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, *mut EventRecord, *mut INTEGER, i32) -> Boolean>;

pub type SCModalHookProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, INTEGER, *mut c_void, i32) -> INTEGER>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SCSpatialSettings {
    pub codecType: CodecType,
    pub codec: CodecComponent,
    pub depth: INTEGER,
    pub spatialQuality: CodecQ,
}
impl Default for SCSpatialSettings {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SCTemporalSettings {
    pub temporalQuality: CodecQ,
    pub frameRate: Fixed,
    pub keyFrameRate: i32,
}
impl Default for SCTemporalSettings {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SCDataRateSettings {
    pub dataRate: i32,
    pub frameDuration: i32,
    pub minSpatialQuality: CodecQ,
    pub minTemporalQuality: CodecQ,
}
impl Default for SCDataRateSettings {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SCExtendedProcs {
    pub filterProc: SCModalFilterProcPtr,
    pub hookProc: SCModalHookProcPtr,
    pub refcon: i32,
    pub customName: Str31,
}
impl Default for SCExtendedProcs {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SCParams {
    pub flags: i32,
    pub theCodecType: CodecType,
    pub theCodec: CodecComponent,
    pub spatialQuality: CodecQ,
    pub temporalQuality: CodecQ,
    pub depth: INTEGER,
    pub frameRate: Fixed,
    pub keyFrameRate: i32,
    pub reserved1: i32,
    pub reserved2: i32,
}
impl Default for SCParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type MovieImportComponent = ComponentInstance;

pub type MovieExportComponent = ComponentInstance;

pub type pnotComponent = ComponentInstance;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct GetMovieCompleteParams {
    pub version: INTEGER,
    pub theMovie: Movie,
    pub theTrack: Track,
    pub theMedia: Media,
    pub movieScale: TimeScale,
    pub mediaScale: TimeScale,
    pub movieDuration: TimeValue,
    pub trackDuration: TimeValue,
    pub mediaDuration: TimeValue,
    pub effectiveRate: Fixed,
    pub timeBase: TimeBase,
    pub volume: INTEGER,
    pub width: Fixed,
    pub height: Fixed,
    pub trackMovieMatrix: MatrixRecord,
    pub moviePort: CGrafPtr,
    pub movieGD: GDHandle,
    pub trackMatte: PixMapHandle,
}
impl Default for GetMovieCompleteParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodecCapabilities {
    pub flags: i32,
    pub wantedPixelSize: INTEGER,
    pub extendWidth: INTEGER,
    pub extendHeight: INTEGER,
    pub bandMin: INTEGER,
    pub bandInc: INTEGER,
    pub pad: INTEGER,
    pub time: u32,
}
impl Default for CodecCapabilities {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// The fields after reserved are from the QuickTime reference
/// (QuickTime 2.1 to 3).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodecCompressParams { _opaque: [u8; 0] }

/// The fields after transferMode are from the QuickTime reference
/// (QuickTime 2.0 to 2.5). The reference does not show all the fields
/// that QuickTime 3 adds before enableBlackLining, so the QuickTime 3
/// fields are not declared.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodecDecompressParams { _opaque: [u8; 0] }

pub type MusicComponent = ComponentInstance;

pub type NoteAllocator = ComponentInstance;

pub type TunePlayer = ComponentInstance;

pub type QTMIDIComponent = ComponentInstance;

pub type DataCodecComponent = ComponentInstance;

pub type ImageTranscoderComponent = ComponentInstance;

pub type TextExportComponent = ComponentInstance;

pub type RTPReassembler = ComponentInstance;

pub type RTPMediaPacketizer = ComponentInstance;

pub type RTPPacketBuilder = ComponentInstance;

pub type NoteChannel = i32;

pub type SGOutput = *mut OpaqueSGOutput;

pub type Sprite = *mut SpriteRecord;

pub type SpriteWorld = *mut SpriteWorldRecord;

pub type QTParameterDialog = *mut OpaqueQTParameterDialog;

pub type QTTweener = *mut OpaqueQTTweener;

pub type QTBandwidthReference = *mut OpaqueQTBandwidthReference;

pub type ImageSequenceDataSource = *mut OpaqueImageSequenceDataSource;

pub type ImageFieldSequence = *mut OpaqueImageFieldSequence;

pub type RTPPacketGroupRef = *mut OpaqueRTPPacketGroupRef;

pub type RTPPacketRef = *mut OpaqueRTPPacketRef;

pub type RTPPacketRepeatedDataRef = *mut OpaqueRTPPacketRepeatedDataRef;

pub type RTPMPSampleRef = *mut OpaqueRTPMPSampleRef;

pub type AtomicInstrument = *mut *mut AtomicInstrumentRecord;

pub type AtomicInstrumentPtr = *mut AtomicInstrumentRecord;

pub type QTAtomContainerPtr = *mut QTAtomContainer;

pub type MusicController = i32;

pub type QTParameterDialogOptions = i32;

pub type QTEffectListOptions = i32;

pub type TimeValue64 = wide;

pub type ConstStrFileNameParam = ConstStr255Param;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BigEndianLong {
    pub bigEndianValue: i32,
}
impl Default for BigEndianLong {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BigEndianLong>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BigEndianOSType {
    pub bigEndianValue: OSType,
}
impl Default for BigEndianOSType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BigEndianOSType>() == 4);

pub type ICMConvertDataFormatUPP = UniversalProcPtr;

pub type DataHCompletionUPP = UniversalProcPtr;

pub type TrackTransferUPP = UniversalProcPtr;

pub type ICMMemoryDisposedUPP = UniversalProcPtr;

pub type MusicMIDISendUPP = UniversalProcPtr;

pub type MusicMIDISendProcPtr = UniversalProcPtr;

pub type MusicMIDIReadHookUPP = UniversalProcPtr;

pub type MusicOfflineDataUPP = UniversalProcPtr;

pub type TuneCallBackUPP = UniversalProcPtr;

pub type RTPMPDataReleaseUPP = UniversalProcPtr;

pub type QTBandwidthNotificationUPP = UniversalProcPtr;

pub type ActionsUPP = UniversalProcPtr;

pub type DoMCActionUPP = UniversalProcPtr;

pub type ImageCodecMPDrawBandUPP = UniversalProcPtr;

pub type ImageCodecTimeTriggerUPP = UniversalProcPtr;

pub type PrePrerollCompleteUPP = UniversalProcPtr;

pub type MovieExecuteWiredActionsUPP = UniversalProcPtr;

pub type GenericKnobDescriptionListHandle = *mut *mut GenericKnobDescriptionList;

pub type LevelMeterInfoPtr = *mut LevelMeterInfo;

pub type MediaEQSpectrumBandsRecordPtr = *mut MediaEQSpectrumBandsRecord;

pub type QTRuntimeSpriteDescPtr = *mut QTRuntimeSpriteDescStruct;

pub type MCInterfaceElement = i32;

pub type QTFloatSingle = f32;

pub type SMPTEFlags = i32;

pub type SMPTEFrameReference = i32;

pub type SMPTEWipeType = i32;

pub type QTMIDIPortListHandle = *mut *mut QTMIDIPortList;

pub type QTVRInstance = *mut OpaqueQTVRInstance;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MovieExportGetDataParams {
    pub recordSize: i32,
    pub trackID: i32,
    pub sourceTimeScale: TimeScale,
    pub requestedTime: TimeValue,
    pub actualTime: TimeValue,
    pub dataPtr: Ptr,
    pub dataSize: i32,
    pub desc: SampleDescriptionHandle,
    pub descType: OSType,
    pub descSeed: i32,
    pub requestedSampleCount: i32,
    pub actualSampleCount: i32,
    pub durationPerSample: TimeValue,
    pub sampleFlags: i32,
}
impl Default for MovieExportGetDataParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MovieExportGetDataParams>() == 56);

pub type ICMProgressProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, Fixed, i32) -> OSErr>;

pub type ICMCompletionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(OSErr, INTEGER, i32)>;

pub type GetMovieProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, i32, *mut c_void, *mut c_void) -> OSErr>;

pub type MovieDrawingCompleteProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Movie, i32) -> OSErr>;

pub type MovieExportGetDataProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, *mut MovieExportGetDataParams) -> OSErr>;

pub type MovieExportGetPropertyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, i32, OSType, *mut c_void) -> OSErr>;

pub type TunePlayCallBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut u32, i32, i32)>;

pub type BackBufferImagingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTVRInstance, *mut Rect, UInt16, UInt32, *mut UInt32, SInt32) -> OSErr>;

pub type QTVRMouseOverHotSpotProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTVRInstance, UInt32, UInt32, SInt32) -> OSErr>;

pub type ICMDataUPP = UniversalProcPtr;

pub type TweenerDataUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ICMProgressProcRecord {
    pub progressProc: ICMProgressUPP,
    pub progressRefCon: i32,
}
impl Default for ICMProgressProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICMProgressProcRecord>() == 8);

pub type ICMProgressProcRecordPtr = *mut ICMProgressProcRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ICMDataProcRecord {
    pub dataProc: ICMDataUPP,
    pub dataRefCon: i32,
}
impl Default for ICMDataProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICMDataProcRecord>() == 8);

pub type ICMDataProcRecordPtr = *mut ICMDataProcRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ICMCompletionProcRecord {
    pub completionProc: ICMCompletionUPP,
    pub completionRefCon: i32,
}
impl Default for ICMCompletionProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICMCompletionProcRecord>() == 8);

pub type ICMCompletionProcRecordPtr = *mut ICMCompletionProcRecord;

pub type ImageTranscodeSequence = i32;

pub type EffectSourcePtr = *mut EffectSource;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceData { _opaque: [u8; 4] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectSource { _opaque: [u8; 16] }

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleReferenceRecord {
    pub dataOffset: i32,
    pub dataSize: i32,
    pub durationPerSample: TimeValue,
    pub numberOfSamples: i32,
    pub sampleFlags: INTEGER,
}
impl Default for SampleReferenceRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SampleReferenceRecord>() == 18);

pub type SampleReferencePtr = *mut SampleReferenceRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTEventRecord {
    pub version: i32,
    pub eventType: OSType,
    pub where_: Point,
    pub flags: i32,
}
impl Default for QTEventRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTEventRecord>() == 16);

pub type QTEventRecordPtr = *mut QTEventRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeCodeTime {
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    pub frames: u8,
    pub _align: [u16; 0],
}
impl Default for TimeCodeTime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TimeCodeTime>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeCodeCounter {
    pub counter: i32,
}
impl Default for TimeCodeCounter {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TimeCodeCounter>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union TimeCodeRecord {
    pub t: TimeCodeTime,
    pub c: TimeCodeCounter,
}
impl Default for TimeCodeRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TimeCodeRecord>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeCodeDef {
    pub flags: i32,
    pub fTimeScale: TimeScale,
    pub frameDuration: TimeValue,
    pub numFrames: u8,
}
impl Default for TimeCodeDef {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TimeCodeDef>() == 14);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeCodeDescription {
    pub descSize: i32,
    pub dataFormat: i32,
    pub resvd1: i32,
    pub resvd2: INTEGER,
    pub dataRefIndex: INTEGER,
    pub flags: i32,
    pub timeCodeDef: TimeCodeDef,
    pub srcRef: [i32; 1],
}
impl Default for TimeCodeDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TimeCodeDescription>() == 38);

pub type TimeCodeDescriptionPtr = *mut TimeCodeDescription;

pub type TimeCodeDescriptionHandle = *mut TimeCodeDescriptionPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextDisplayData {
    pub displayFlags: i32,
    pub textJustification: i32,
    pub bgColor: RGBColor,
    pub textBox: Rect,
    pub beginHilite: INTEGER,
    pub endHilite: INTEGER,
    pub hiliteColor: RGBColor,
    pub doHiliteColor: Boolean,
    pub filler: SInt8,
    pub scrollDelayDur: TimeValue,
    pub dropShadowOffset: Point,
    pub dropShadowTransparency: INTEGER,
}
impl Default for TextDisplayData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TextDisplayData>() == 44);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SeqGrabExtendedFrameInfo {
    pub frameOffset: wide,
    pub frameTime: i32,
    pub frameSize: i32,
    pub frameChannel: SGChannel,
    pub frameRefCon: i32,
    pub frameOutput: SGOutput,
}
impl Default for SeqGrabExtendedFrameInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SeqGrabExtendedFrameInfo>() == 28);

pub type SeqGrabExtendedFrameInfoPtr = *mut SeqGrabExtendedFrameInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TweenRecord {
    pub version: i32,
    pub container: QTAtomContainer,
    pub tweenAtom: QTAtom,
    pub dataAtom: QTAtom,
    pub percent: Fixed,
    pub dataProc: TweenerDataUPP,
    pub private1: *mut c_void,
    pub private2: *mut c_void,
}
impl Default for TweenRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TweenRecord>() == 32);

pub type TweenerComponent = ComponentInstance;

pub type GraphicsImportComponent = ComponentInstance;

pub type GraphicsExportComponent = ComponentInstance;

pub type QTVideoOutputComponent = ComponentInstance;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DataHScheduleRecord {
    pub timeNeededBy: TimeRecord,
    pub extendedID: i32,
    pub extendedVers: i32,
    pub priority: Fixed,
}
impl Default for DataHScheduleRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DataHScheduleRecord>() == 28);

pub type DataHSchedulePtr = *mut DataHScheduleRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataHVolumeListRecord {
    pub vRefNum: INTEGER,
    pub flags: i32,
}
impl Default for DataHVolumeListRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DataHVolumeListRecord>() == 6);

pub type DataHVolumeListPtr = *mut DataHVolumeListRecord;

pub type DataHVolumeList = *mut DataHVolumeListPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToneDescription {
    pub synthesizerType: BigEndianOSType,
    pub synthesizerName: Str31,
    pub instrumentName: Str31,
    pub instrumentNumber: BigEndianLong,
    pub gmNumber: BigEndianLong,
}
impl Default for ToneDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ToneDescription>() == 76);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteRequestInfo {
    pub flags: UInt8,
    pub reserved: UInt8,
    pub polyphony: INTEGER,
    pub typicalPolyphony: Fixed,
}
impl Default for NoteRequestInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NoteRequestInfo>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteRequest {
    pub info: NoteRequestInfo,
    pub tone: ToneDescription,
}
impl Default for NoteRequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NoteRequest>() == 84);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SynthesizerConnections {
    pub clientID: OSType,
    pub inputPortID: OSType,
    pub outputPortID: OSType,
    pub midiChannel: i32,
    pub flags: i32,
    pub unique: i32,
    pub reserved1: i32,
    pub reserved2: i32,
}
impl Default for SynthesizerConnections {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SynthesizerConnections>() == 32);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTMIDIPort {
    pub portConnections: SynthesizerConnections,
    pub portName: Str63,
}
impl Default for QTMIDIPort {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTMIDIPort>() == 96);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTMIDIPortList {
    pub portCount: INTEGER,
    pub port: [QTMIDIPort; 1],
}
impl Default for QTMIDIPortList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTMIDIPortList>() == 98);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SynthesizerDescription {
    pub synthesizerType: OSType,
    pub name: Str31,
    pub flags: u32,
    pub voiceCount: u32,
    pub partCount: u32,
    pub instrumentCount: u32,
    pub modifiableInstrumentCount: u32,
    pub channelMask: u32,
    pub drumPartCount: u32,
    pub drumCount: u32,
    pub modifiableDrumCount: u32,
    pub drumChannelMask: u32,
    pub outputCount: u32,
    pub latency: u32,
    pub controllers: [u32; 4],
    pub gmInstruments: [u32; 4],
    pub gmDrums: [u32; 4],
}
impl Default for SynthesizerDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SynthesizerDescription>() == 132);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnobDescription {
    pub name: Str63,
    pub lowValue: i32,
    pub highValue: i32,
    pub defaultValue: i32,
    pub flags: i32,
    pub knobID: i32,
}
impl Default for KnobDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<KnobDescription>() == 84);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct InstrumentAboutInfo {
    pub p: PicHandle,
    pub author: Str255,
    pub copyright: Str255,
    pub other: Str255,
}
impl Default for InstrumentAboutInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InstrumentAboutInfo>() == 772);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstrumentInfoRecord {
    pub instrumentNumber: i32,
    pub flags: i32,
    pub toneNameIndex: i32,
    pub itxtNameAtomID: i32,
}
impl Default for InstrumentInfoRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InstrumentInfoRecord>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct InstrumentInfoList {
    pub recordCount: i32,
    pub toneNames: Handle,
    pub itxtNames: QTAtomContainer,
    pub info: [InstrumentInfoRecord; 1],
}
impl Default for InstrumentInfoList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InstrumentInfoList>() == 28);

pub type InstrumentInfoListPtr = *mut InstrumentInfoList;

pub type InstrumentInfoListHandle = *mut InstrumentInfoListPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GMInstrumentInfo {
    pub cmpInstID: i32,
    pub gmInstNum: i32,
    pub instMatch: i32,
}
impl Default for GMInstrumentInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<GMInstrumentInfo>() == 12);

pub type GMInstrumentInfoPtr = *mut GMInstrumentInfo;

pub type GMInstrumentInfoHandle = *mut GMInstrumentInfoPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct nonGMInstrumentInfoRecord {
    pub cmpInstID: i32,
    pub flags: i32,
    pub toneNameIndex: i32,
    pub itxtNameAtomID: i32,
}
impl Default for nonGMInstrumentInfoRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<nonGMInstrumentInfoRecord>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct nonGMInstrumentInfo {
    pub recordCount: i32,
    pub toneNames: Handle,
    pub itxtNames: QTAtomContainer,
    pub instInfo: [nonGMInstrumentInfoRecord; 1],
}
impl Default for nonGMInstrumentInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<nonGMInstrumentInfo>() == 28);

pub type nonGMInstrumentInfoPtr = *mut nonGMInstrumentInfo;

pub type nonGMInstrumentInfoHandle = *mut nonGMInstrumentInfoPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuneStatus {
    pub tune: u32,
    pub tunePtr: u32,
    pub time: TimeValue,
    pub queueCount: INTEGER,
    pub queueSpots: INTEGER,
    pub queueTime: TimeValue,
    pub reserved: [i32; 3],
}
impl Default for TuneStatus {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TuneStatus>() == 32);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicMIDIPacket {
    pub length: u16,
    pub reserved: u32,
    pub data: [UInt8; 249],
}
impl Default for MusicMIDIPacket {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MusicMIDIPacket>() == 256);

pub type QTVRNudgeControl = UInt32;

pub type QTVRViewStateType = UInt32;

pub type QTVRControlSetting = UInt32;

pub type QTVRObjectAnimationSetting = UInt32;

pub type QTVRAngularUnits = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTVRFloatPoint {
    pub x: f32,
    pub y: f32,
}
impl Default for QTVRFloatPoint {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTVRFloatPoint>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct RTPRssmInitParams {
    pub reserved: UInt32,
    pub payloadType: UInt8,
    pub pad: [UInt8; 3],
    pub timeBase: TimeBase,
    pub controlTimeScale: TimeScale,
}
impl Default for RTPRssmInitParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RTPRssmInitParams>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct RTPMPSampleDataParams {
    pub version: UInt32,
    pub timeStamp: UInt32,
    pub duration: UInt32,
    pub playOffset: UInt32,
    pub playRate: Fixed,
    pub flags: SInt32,
    pub sampleDescSeed: UInt32,
    pub sampleDescription: Handle,
    pub sampleRef: RTPMPSampleRef,
    pub dataLength: UInt32,
    pub data: *const UInt8,
    pub releaseProc: RTPMPDataReleaseUPP,
    pub refCon: *mut c_void,
}
impl Default for RTPMPSampleDataParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RTPMPSampleDataParams>() == 52);

pub type QTVRImagingMode = UInt32;

pub type QTVRProcSelector = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTVRInterceptRecord {
    pub reserved1: SInt32,
    pub selector: SInt32,
    pub reserved2: SInt32,
    pub reserved3: SInt32,
    pub paramCount: SInt32,
    pub parameter: [*mut c_void; 6],
}
impl Default for QTVRInterceptRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTVRInterceptRecord>() == 44);

pub type QTVRInterceptPtr = *mut QTVRInterceptRecord;

pub type QTVREnteringNodeProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTVRInstance, UInt32, SInt32) -> OSErr>;

pub type QTVRLeavingNodeProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTVRInstance, UInt32, UInt32, *mut Boolean, SInt32) -> OSErr>;

pub type ImagingCompleteProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTVRInstance, SInt32) -> OSErr>;

pub type QTVRInterceptProcPtr = ::core::option::Option<unsafe extern "pascal" fn(QTVRInstance, QTVRInterceptPtr, SInt32, *mut Boolean)>;

pub type ICMPixelFormatInfoPtr = *mut ICMPixelFormatInfo;

pub type QTSSourcer = ComponentInstance;

pub type GraphicImageMovieImportComponent = ComponentInstance;

pub type CodecComponentHandle = Handle;

pub type QTParameterValidationOptions = i32;

pub type ConstFSSpecPtr = *const FSSpec;

pub type ICMFlushUPP = UniversalProcPtr;

pub type MoviePrePrerollCompleteUPP = UniversalProcPtr;

pub type QTSModalFilterUPP = UniversalProcPtr;

pub type QTSPanelFilterUPP = UniversalProcPtr;

pub type QTSNotificationUPP = UniversalProcPtr;

pub type RTPPBCallbackUPP = UniversalProcPtr;

pub type StartDocumentHandlerUPP = UniversalProcPtr;

pub type EndDocumentHandlerUPP = UniversalProcPtr;

pub type StartElementHandlerUPP = UniversalProcPtr;

pub type EndElementHandlerUPP = UniversalProcPtr;

pub type CharDataHandlerUPP = UniversalProcPtr;

pub type PreprocessInstructionHandlerUPP = UniversalProcPtr;

pub type CommentHandlerUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTAtomSpec {
    pub container: QTAtomContainer,
    pub atom: QTAtom,
}
impl Default for QTAtomSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTAtomSpec>() == 8);

pub type QTAtomSpecPtr = *mut QTAtomSpec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleReference64Record {
    pub dataOffset: wide,
    pub dataSize: u32,
    pub durationPerSample: TimeValue,
    pub numberOfSamples: u32,
    pub sampleFlags: INTEGER,
}
impl Default for SampleReference64Record {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SampleReference64Record>() == 22);

pub type SampleReference64Ptr = *mut SampleReference64Record;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTCustomActionTargetRecord {
    pub movie: Movie,
    pub doMCActionCallbackProc: DoMCActionUPP,
    pub callBackRefcon: i32,
    pub track: Track,
    pub trackObjectRefCon: i32,
    pub defaultTrack: Track,
    pub defaultObjectRefCon: i32,
    pub reserved1: i32,
    pub reserved2: i32,
}
impl Default for QTCustomActionTargetRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTCustomActionTargetRecord>() == 36);

pub type QTCustomActionTargetPtr = *mut QTCustomActionTargetRecord;

pub type DataHFileTypeOrderingPtr = *mut OSType;

pub type DataHFileTypeOrderingHandle = *mut DataHFileTypeOrderingPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ICMFlushProcRecord {
    pub flushProc: ICMFlushUPP,
    pub flushRefCon: i32,
}
impl Default for ICMFlushProcRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICMFlushProcRecord>() == 8);

pub type ICMFlushProcRecordPtr = *mut ICMFlushProcRecord;

pub type QTScheduledBandwidthReference = *mut OpaqueQTScheduledBandwidthReference;

pub type XMLContentPtr = *mut XMLContent;

pub type XMLAttributePtr = *mut XMLAttribute;

pub type XMLElementPtr = *mut XMLElement;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XMLElement {
    pub identifier: UInt32,
    pub name: *mut c_char,
    pub attributes: XMLAttributePtr,
    pub contents: XMLContentPtr,
}
impl Default for XMLElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XMLElement>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union XMLElementContent {
    pub element: XMLElement,
    pub charData: *mut c_char,
}
impl Default for XMLElementContent {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XMLElementContent>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XMLContent {
    pub kind: UInt32,
    pub actualContent: XMLElementContent,
}
impl Default for XMLContent {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XMLContent>() == 20);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union XMLAttributeValue {
    pub number: SInt32,
    pub boolean: Boolean,
    pub color: RGBColor,
    pub enumType: UInt32,
}
impl Default for XMLAttributeValue {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XMLAttributeValue>() == 6);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XMLAttribute {
    pub identifier: UInt32,
    pub name: *mut c_char,
    pub valueKind: i32,
    pub value: XMLAttributeValue,
    pub valueStr: *mut c_char,
}
impl Default for XMLAttribute {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XMLAttribute>() == 22);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XMLDocRecord {
    pub xmlDataStorage: *mut c_void,
    pub rootElement: XMLElement,
}
impl Default for XMLDocRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<XMLDocRecord>() == 20);

pub type XMLDoc = *mut XMLDocRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSPresentationRecord {
    pub data: [i32; 1],
}
impl Default for QTSPresentationRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSPresentationRecord>() == 4);

pub type QTSPresentation = *mut QTSPresentationRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSStreamRecord {
    pub data: [i32; 1],
}
impl Default for QTSStreamRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSStreamRecord>() == 4);

pub type QTSStream = *mut QTSStreamRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSStatHelperRecord {
    pub data: [i32; 1],
}
impl Default for QTSStatHelperRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSStatHelperRecord>() == 4);

pub type QTSStatHelper = *mut QTSStatHelperRecord;

pub type QTSMemPtr = *mut OpaqueQTSMemPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSEditEntry {
    pub presentationDuration: TimeValue64,
    pub streamStartTime: TimeValue64,
    pub streamRate: Fixed,
}
impl Default for QTSEditEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSEditEntry>() == 20);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSEditList {
    pub numEdits: SInt32,
    pub edits: [QTSEditEntry; 1],
}
impl Default for QTSEditList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSEditList>() == 24);

pub type QTSEditListPtr = *mut QTSEditList;

pub type QTSEditListHandle = *mut QTSEditListPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTSAudioParams {
    pub leftVolume: SInt16,
    pub rightVolume: SInt16,
    pub bassLevel: SInt16,
    pub trebleLevel: SInt16,
    pub frequencyBandsCount: INTEGER,
    pub frequencyBands: *mut c_void,
    pub levelMeteringEnabled: Boolean,
}
impl Default for QTSAudioParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSAudioParams>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTSVideoParams {
    pub width: Fixed,
    pub height: Fixed,
    pub matrix: MatrixRecord,
    pub gWorld: CGrafPtr,
    pub gdHandle: GDHandle,
    pub clip: RgnHandle,
    pub graphicsMode: INTEGER,
    pub opColor: RGBColor,
}
impl Default for QTSVideoParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSVideoParams>() == 64);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTSMediaParams {
    pub v: QTSVideoParams,
    pub a: QTSAudioParams,
}
impl Default for QTSMediaParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSMediaParams>() == 80);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTSNewPresentationParams {
    pub dataType: OSType,
    pub data: *const c_void,
    pub dataLength: UInt32,
    pub editList: QTSEditListHandle,
    pub flags: SInt32,
    pub timeScale: TimeScale,
    pub mediaParams: *mut QTSMediaParams,
    pub notificationProc: QTSNotificationUPP,
    pub notificationRefCon: *mut c_void,
}
impl Default for QTSNewPresentationParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSNewPresentationParams>() == 36);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTSPresIdleParams {
    pub stream: QTSStream,
    pub movieTimeToDisplay: TimeValue64,
    pub flagsIn: SInt32,
    pub flagsOut: SInt32,
}
impl Default for QTSPresIdleParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSPresIdleParams>() == 20);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QTSStatHelperNextParams {
    pub flags: SInt32,
    pub returnedStatisticsType: OSType,
    pub returnedStream: QTSStream,
    pub maxStatNameLength: UInt32,
    pub returnedStatName: *mut c_char,
    pub maxStatStringLength: UInt32,
    pub returnedStatString: *mut c_char,
    pub maxStatUnitLength: UInt32,
    pub returnedStatUnit: *mut c_char,
}
impl Default for QTSStatHelperNextParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSStatHelperNextParams>() == 36);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSNoProxyPref {
    pub flags: UInt32,
    pub seed: UInt32,
    pub urlList: [c_char; 1],
}
impl Default for QTSNoProxyPref {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSNoProxyPref>() == 10);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSProxyPref {
    pub flags: UInt32,
    pub portID: SInt32,
    pub seed: UInt32,
    pub serverNameStr: Str255,
}
impl Default for QTSProxyPref {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSProxyPref>() == 268);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QTSTransportPref {
    pub protocol: OSType,
    pub portID: SInt32,
    pub flags: UInt32,
    pub seed: UInt32,
}
impl Default for QTSTransportPref {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QTSTransportPref>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaPacketizerRequirements {
    pub mediaType: OSType,
    pub dataFormat: OSType,
    pub capabilityFlags: UInt32,
    pub canPackMatrixType: UInt8,
    pub pad: [UInt8; 3],
}
impl Default for MediaPacketizerRequirements {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MediaPacketizerRequirements>() == 16);

pub type MediaPacketizerRequirementsPtr = *mut MediaPacketizerRequirements;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RTPPayloadCharacteristic {
    pub tag: OSType,
    pub value: i32,
}
impl Default for RTPPayloadCharacteristic {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RTPPayloadCharacteristic>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RTPPayloadSortRequest {
    pub characteristicCount: i32,
    pub characteristic: [RTPPayloadCharacteristic; 1],
}
impl Default for RTPPayloadSortRequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RTPPayloadSortRequest>() == 12);

pub type RTPPayloadSortRequestPtr = *mut RTPPayloadSortRequest;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RTPSendStreamBufferRangeParams { _opaque: [u8; 32] }

pub type TQAVersion = u32;

pub type TQAImagePixelType = u32;

pub type TQAColorTableType = u32;

pub type TQADeviceType = u32;

pub type TQAClipType = u32;

pub type TQATagInt = u32;

pub type TQATagFloat = u32;

pub type TQATagPtr = u32;

pub type TQAVertexMode = u32;

pub type TQAGestaltSelector = u32;

pub type TQAEngineMethodTag = u32;

pub type TQADrawMethodTag = u32;

pub type TQAMethodSelector = u32;

pub type TQAError = u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQADrawContext { _opaque: [u8; 104] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQADeviceMemory {
    pub rowBytes: i32,
    pub pixelType: TQAImagePixelType,
    pub width: i32,
    pub height: i32,
    pub baseAddr: *mut c_void,
}
impl Default for TQADeviceMemory {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQADeviceMemory>() == 20);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TQARect {
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
}
impl Default for TQARect {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQARect>() == 16);

#[repr(C)]
#[derive(Clone, Copy)]
pub union TQAPlatformDevice {
    pub memoryDevice: TQADeviceMemory,
    pub gDevice: GDHandle,
}
impl Default for TQAPlatformDevice {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAPlatformDevice>() == 20);

#[repr(C)]
#[derive(Clone, Copy)]
pub union TQAPlatformClip {
    pub clipRgn: RgnHandle,
}
impl Default for TQAPlatformClip {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAPlatformClip>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQADevice {
    pub deviceType: TQADeviceType,
    pub device: TQAPlatformDevice,
}
impl Default for TQADevice {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQADevice>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQAClip {
    pub clipType: TQAClipType,
    pub clip: TQAPlatformClip,
}
impl Default for TQAClip {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAClip>() == 8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQAImage {
    pub width: i32,
    pub height: i32,
    pub rowBytes: i32,
    pub pixmap: *mut c_void,
}
impl Default for TQAImage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAImage>() == 16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQAVGouraud {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub invW: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}
impl Default for TQAVGouraud {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAVGouraud>() == 32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TQAVTexture {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub invW: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub uOverW: f32,
    pub vOverW: f32,
    pub kd_r: f32,
    pub kd_g: f32,
    pub kd_b: f32,
    pub ks_r: f32,
    pub ks_g: f32,
    pub ks_b: f32,
}
impl Default for TQAVTexture {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAVTexture>() == 64);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TQAIndexedTriangle {
    pub triangleFlags: u32,
    pub vertices: [u32; 3],
}
impl Default for TQAIndexedTriangle {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAIndexedTriangle>() == 16);

pub type TQAStandardNoticeMethod = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *mut c_void)>;

pub type TQABufferNoticeMethod = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQADevice, *const TQARect, *mut c_void)>;

#[repr(C)]
#[derive(Clone, Copy)]
pub union TQANoticeMethod {
    pub standardNoticeMethod: TQAStandardNoticeMethod,
    pub bufferNoticeMethod: TQABufferNoticeMethod,
}
impl Default for TQANoticeMethod {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQANoticeMethod>() == 4);

pub type TQAGetFloat = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagFloat) -> f32>;

pub type TQASetFloat = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagFloat, f32)>;

pub type TQAGetInt = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagInt) -> u32>;

pub type TQASetInt = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagInt, u32)>;

pub type TQAGetPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagPtr) -> *mut c_void>;

pub type TQASetPtr = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagPtr, *const c_void)>;

pub type TQADrawPoint = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud)>;

pub type TQADrawLine = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud, *const TQAVGouraud)>;

pub type TQADrawTriGouraud = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud, *const TQAVGouraud, *const TQAVGouraud, u32)>;

pub type TQADrawTriTexture = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVTexture, *const TQAVTexture, *const TQAVTexture, u32)>;

pub type TQASubmitVerticesGouraud = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAVGouraud)>;

pub type TQASubmitVerticesTexture = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAVTexture)>;

pub type TQADrawTriMeshGouraud = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAIndexedTriangle)>;

pub type TQADrawTriMeshTexture = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAIndexedTriangle)>;

pub type TQADrawVGouraud = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, TQAVertexMode, *const TQAVGouraud, *const u32)>;

pub type TQADrawVTexture = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, TQAVertexMode, *const TQAVTexture, *const u32)>;

pub type TQADrawBitmap = ProcPtr;

pub type TQARenderStart = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQARect, *const TQADrawContext)>;

pub type TQARenderEnd = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQARect) -> TQAError>;

pub type TQARenderAbort = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQAFlush = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQASync = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQAGetNoticeMethod = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQAMethodSelector, *mut TQANoticeMethod, *mut *mut c_void) -> TQAError>;

pub type TQASetNoticeMethod = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQAMethodSelector, TQANoticeMethod, *mut c_void) -> TQAError>;

pub type TQADrawPrivateNew = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, *const TQADevice, *const TQARect, *const TQAClip, u32) -> TQAError>;

pub type TQADrawPrivateDelete = ProcPtr;

pub type TQAEngineCheckDevice = ::core::option::Option<unsafe extern "C" fn(*const TQADevice) -> TQAError>;

pub type TQAEngineGestalt = ::core::option::Option<unsafe extern "C" fn(TQAGestaltSelector, *mut c_void) -> TQAError>;

pub type TQAColorTableNew = ProcPtr;

pub type TQAColorTableDelete = ProcPtr;

pub type TQATextureNew = ProcPtr;

pub type TQATextureDetach = ProcPtr;

pub type TQATextureBindColorTable = ProcPtr;

pub type TQATextureDelete = ProcPtr;

pub type TQABitmapNew = ProcPtr;

pub type TQABitmapDetach = ProcPtr;

pub type TQABitmapBindColorTable = ProcPtr;

pub type TQABitmapDelete = ProcPtr;

#[repr(C)]
#[derive(Clone, Copy)]
pub union TQAEngineMethod {
    pub drawPrivateNew: TQADrawPrivateNew,
    pub drawPrivateDelete: TQADrawPrivateDelete,
    pub engineCheckDevice: TQAEngineCheckDevice,
    pub engineGestalt: TQAEngineGestalt,
    pub textureNew: TQATextureNew,
    pub textureDetach: TQATextureDetach,
    pub textureDelete: TQATextureDelete,
    pub bitmapNew: TQABitmapNew,
    pub bitmapDetach: TQABitmapDetach,
    pub bitmapDelete: TQABitmapDelete,
    pub colorTableNew: TQAColorTableNew,
    pub colorTableDelete: TQAColorTableDelete,
    pub textureBindColorTable: TQATextureBindColorTable,
    pub bitmapBindColorTable: TQABitmapBindColorTable,
}
impl Default for TQAEngineMethod {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQAEngineMethod>() == 4);

#[repr(C)]
#[derive(Clone, Copy)]
pub union TQADrawMethod {
    pub setFloat: TQASetFloat,
    pub setInt: TQASetInt,
    pub setPtr: TQASetPtr,
    pub getFloat: TQAGetFloat,
    pub getInt: TQAGetInt,
    pub getPtr: TQAGetPtr,
    pub drawPoint: TQADrawPoint,
    pub drawLine: TQADrawLine,
    pub drawTriGouraud: TQADrawTriGouraud,
    pub drawTriTexture: TQADrawTriTexture,
    pub drawVGouraud: TQADrawVGouraud,
    pub drawVTexture: TQADrawVTexture,
    pub drawBitmap: TQADrawBitmap,
    pub renderStart: TQARenderStart,
    pub renderEnd: TQARenderEnd,
    pub renderAbort: TQARenderAbort,
    pub flush: TQAFlush,
    pub sync: TQASync,
    pub submitVerticesGouraud: TQASubmitVerticesGouraud,
    pub submitVerticesTexture: TQASubmitVerticesTexture,
    pub drawTriMeshGouraud: TQADrawTriMeshGouraud,
    pub drawTriMeshTexture: TQADrawTriMeshTexture,
    pub setNoticeMethod: TQASetNoticeMethod,
    pub getNoticeMethod: TQAGetNoticeMethod,
}
impl Default for TQADrawMethod {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TQADrawMethod>() == 4);

pub type TQAEngineGetMethod = ::core::option::Option<unsafe extern "C" fn(TQAEngineMethodTag, *mut TQAEngineMethod) -> TQAError>;

/// Big-endian 64 bit "comp" data type.  Note that this has a NaN value!
/// typedef union {
/// struct
/// {
/// ULONGINT hi;
/// ULONGINT lo;
/// } hilo;
/// signed long long val;
/// } comp_t;
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct comp_t {
    pub val: i64,
}
impl Default for comp_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<comp_t>() == 8);

/// "Packed" IEEE 80 bit FP representation (zero field omitted).
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct x80_t {
    pub sgn_and_exp: u16,
    pub mantissa: u64,
}
impl Default for x80_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<x80_t>() == 10);

pub type extended80 = x80_t;

pub type comp = comp_t;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct extended96 {
    pub exp: INTEGER,
    pub zero: INTEGER,
    pub man: [INTEGER; 4],
}
impl Default for extended96 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    pub sgn: u8,
    pub unused_filler: u8,
    pub exp: INTEGER,
    pub sig: [u8; 20],
}
impl Default for Decimal {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Decimal>() == 24);

pub type toobigdecformstyle_t = i32;

pub type DecFormStyle = INTEGER;

pub type NumClass = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecForm {
    pub style: DecFormStyle,
    pub digits: INTEGER,
}
impl Default for DecForm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DecForm>() == 4);

pub type Decstr = *mut c_char;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SCSIInstr {
    pub scOpcode: INTEGER,
    pub scParam1: i32,
    pub scParam2: i32,
}
impl Default for SCSIInstr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SCSIInstr>() == 10);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceIdent {
    pub diReserved: u8,
    pub bus: u8,
    pub targetID: u8,
    pub LUN: u8,
    pub _align: [u16; 0],
}
impl Default for DeviceIdent {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DeviceIdent>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union CDB {
    pub cdbPtr: *mut u8,
    pub cdbBytes: [u8; 16],
}
impl Default for CDB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CDB>() == 16);

pub type CDBPtr = *mut CDB;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SGRecord {
    pub SGAddr: Ptr,
    pub SGCount: u32,
}
impl Default for SGRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SGRecord>() == 8);

pub type SCSICallbackUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SCSIHdr {
    pub qLink: *mut SCSIHdr,
    pub scsiReserved1: INTEGER,
    pub scsiPBLength: u16,
    pub scsiFunctionCode: u8,
    pub scsiReserved2: u8,
    pub scsiResult: OSErr,
    pub scsiDevice: DeviceIdent,
    pub scsiCompletion: SCSICallbackUPP,
    pub scsiFlags: u32,
    pub scsiDriverStorage: *mut u8,
    pub scsiXPTprivate: Ptr,
    pub scsiReserved3: i32,
}
impl Default for SCSIHdr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SCSIHdr>() == 36);

pub type SCSI_PB = SCSIHdr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SCSIExecIOPB {
    pub qLink: *mut SCSIHdr,
    pub scsiReserved1: INTEGER,
    pub scsiPBLength: u16,
    pub scsiFunctionCode: u8,
    pub scsiReserved2: u8,
    pub scsiResult: OSErr,
    pub scsiDevice: DeviceIdent,
    pub scsiCompletion: SCSICallbackUPP,
    pub scsiFlags: u32,
    pub scsiDriverStorage: *mut u8,
    pub scsiXPTprivate: Ptr,
    pub scsiReserved3: i32,
    pub scsiResultFlags: u16,
    pub scsiReserved12: u16,
    pub scsiDataPtr: *mut u8,
    pub scsiDataLength: u32,
    pub scsiSensePtr: *mut u8,
    pub scsiSenseLength: u8,
    pub scsiCDBLength: u8,
    pub scsiSGListCount: u16,
    pub scsiReserved4: u32,
    pub scsiSCSIstatus: u8,
    pub scsiSenseResidual: i8,
    pub scsiReserved5: u16,
    pub scsiDataResidual: i32,
    pub scsiCDB: CDB,
    pub scsiTimeout: i32,
    pub scsiReserved13: *mut u8,
    pub scsiReserved14: u16,
    pub scsiIOFlags: u16,
    pub scsiTagAction: u8,
    pub scsiReserved6: u8,
    pub scsiReserved7: u16,
    pub scsiSelectTimeout: u16,
    pub scsiDataType: u8,
    pub scsiTransferType: u8,
    pub scsiReserved8: u32,
    pub scsiReserved9: u32,
    pub scsiHandshake: [u16; 8],
    pub scsiReserved10: u32,
    pub scsiReserved11: u32,
    pub scsiCommandLink: *mut SCSIExecIOPB,
    pub scsiSIMpublics: [u8; 8],
    pub scsiAppleReserved6: [u8; 8],
    pub scsiCurrentPhase: u16,
    pub scsiSelector: INTEGER,
    pub scsiOldCallResult: OSErr,
    pub scsiSCSImessage: u8,
    pub XPTprivateFlags: u8,
    pub XPTextras: [u8; 12],
}
impl Default for SCSIExecIOPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SCSIExecIOPB>() == 176);

pub type SCSI_IO = SCSIExecIOPB;

/// Passed to SCSIRegisterBus by a SIM; see the SCSI Manager 4.3 documentation
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SIMInitInfo { _opaque: [u8; 0] }

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ScrapStuff {
    pub scrapSize: LONGINT,
    pub scrapHandle: Handle,
    pub scrapCount: INTEGER,
    pub scrapState: INTEGER,
    pub scrapName: StringPtr,
}
impl Default for ScrapStuff {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ScrapStuff>() == 16);

pub type PScrapStuff = *mut ScrapStuff;

pub type String2DateStatus = INTEGER;

pub type StyledLineBreakCode = u8;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateCacheRec {
    pub hidden: [i16; 256],
}
impl Default for DateCacheRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DateCacheRec>() == 512);

pub type DateCachePtr = *mut DateCacheRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongDateRec {
    pub era: i16,
    pub year: i16,
    pub month: i16,
    pub day: i16,
    pub hour: i16,
    pub minute: i16,
    pub second: i16,
    pub dayOfWeek: i16,
    pub dayOfYear: i16,
    pub weekOfYear: i16,
    pub pm: i16,
    pub res1: i16,
    pub res2: i16,
    pub res3: i16,
}
impl Default for LongDateRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LongDateRec>() == 28);

pub type LongDatePtr = *mut LongDateRec;

pub type TruncCode = INTEGER;

pub type JustStyleCode = i16;

pub type CharByteTable = [i8; 256];

/// Inside Macintosh: Text gives a record of two signed bytes. On
/// PowerPC, FindScriptRun returns it through a hidden pointer.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptRunStatus {
    pub script: SignedByte,
    pub runVariant: SignedByte,
    pub _align: [u16; 0],
}
impl Default for ScriptRunStatus {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FormatStatus = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumFormatStringRec {
    pub fLength: Byte,
    pub fVersion: Byte,
    pub data: [SignedByte; 254],
    pub _align: [u16; 0],
}
impl Default for NumFormatStringRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NumFormatStringRec>() == 256);

pub type WideChar = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WideCharArr {
    pub size: INTEGER,
    pub data: [WideChar; 10],
}
impl Default for WideCharArr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WideCharArr>() == 22);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberParts {
    pub version: INTEGER,
    pub data: [WideChar; 31],
    pub pePlus: WideCharArr,
    pub peMinus: WideCharArr,
    pub peMinusPlus: WideCharArr,
    pub altNumTable: WideCharArr,
    pub reserved: [c_char; 20],
}
impl Default for NumberParts {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NumberParts>() == 172);

pub type Extended80 = extended80;

pub type ToggleResults = i16;

pub type LongDateField = u8;

pub type DateDelta = c_char;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TogglePB {
    pub togFlags: i32,
    pub amChars: ResType,
    pub pmChars: ResType,
    pub reserved: [i32; 4],
}
impl Default for TogglePB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TogglePB>() == 28);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreakTable {
    pub charTypes: [c_char; 256],
    pub tripleLength: i16,
    pub triples: [i16; 1],
}
impl Default for BreakTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BreakTable>() == 260);

pub type BreakTablePtr = *mut BreakTable;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetPair {
    pub offFirst: i16,
    pub offSecond: i16,
}
impl Default for OffsetPair {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OffsetPair>() == 4);

pub type OffsetTable = [OffsetPair; 3];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FVector {
    pub start: i16,
    pub length: i16,
}
impl Default for FVector {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FVector>() == 4);

pub type TripleInt = [FVector; 3];

pub type FormatOrder = [i16; 1];

pub type FormatOrderPtr = *mut FormatOrder;

pub type StyleRunDirectionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i16, *mut c_void) -> Boolean>;

pub type ScriptTokenType = i16;

pub type DelimType = [ScriptTokenType; 2];

pub type CommentType = [ScriptTokenType; 4];

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TokenRec {
    pub theToken: ScriptTokenType,
    pub position: Ptr,
    pub length: i32,
    pub stringPosition: StringPtr,
}
impl Default for TokenRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TokenRec>() == 14);

pub type TokenRecPtr = *mut TokenRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TokenBlock {
    pub source: Ptr,
    pub sourceLength: i32,
    pub tokenList: Ptr,
    pub tokenLength: i32,
    pub tokenCount: i32,
    pub stringList: Ptr,
    pub stringLength: i32,
    pub stringCount: i32,
    pub doString: Boolean,
    pub doAppend: Boolean,
    pub doAlphanumeric: Boolean,
    pub doNest: Boolean,
    pub leftDelims: [ScriptTokenType; 2],
    pub rightDelims: [ScriptTokenType; 2],
    pub leftComment: [ScriptTokenType; 4],
    pub rightComment: [ScriptTokenType; 4],
    pub escapeCode: ScriptTokenType,
    pub decimalCode: ScriptTokenType,
    pub itlResource: Handle,
    pub reserved: [i32; 8],
}
impl Default for TokenBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TokenBlock>() == 100);

pub type TokenBlockPtr = *mut TokenBlock;

pub type TokenResults = i8;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppFile {
    pub vRefNum: INTEGER,
    pub fType: OSType,
    pub versNum: INTEGER,
    pub fName: Str255,
}
impl Default for AppFile {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AppFile>() == 264);

pub type SPortSel = SignedByte;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SerShk {
    pub fXOn: Byte,
    pub fCTS: Byte,
    pub xOn: Byte,
    pub xOff: Byte,
    pub errs: Byte,
    pub evts: Byte,
    pub fInX: Byte,
    pub null: Byte,
    pub _align: [u16; 0],
}
impl Default for SerShk {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SerShk>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SerStaRec {
    pub cumErrs: Byte,
    pub xOffSent: Byte,
    pub rdPend: Byte,
    pub wrPend: Byte,
    pub ctsHold: Byte,
    pub xOffHold: Byte,
    /// unimplemented
    pub dsrHold: Byte,
    /// unimplemented
    pub modemStatus: Byte,
    pub _align: [u16; 0],
}
impl Default for SerStaRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SerStaRec>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SpBlock {
    pub spResult: i32,
    pub spsPointer: Ptr,
    pub spSize: i32,
    pub spOffsetData: i32,
    pub spIOFileName: Ptr,
    pub spsExecPBlk: Ptr,
    pub spParamData: Ptr,
    pub spMisc: Ptr,
    pub spReserved: i32,
    pub spIOReserved: INTEGER,
    pub spRefNum: INTEGER,
    pub spCategory: INTEGER,
    pub spCType: INTEGER,
    pub spDrvrSW: INTEGER,
    pub spDrvrHW: INTEGER,
    pub spTBMask: i8,
    pub spSlot: i8,
    pub spID: i8,
    pub spExtDev: i8,
    pub spHwDev: i8,
    pub spByteLanes: i8,
    pub spFlags: i8,
    pub spKey: i8,
}
impl Default for SpBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SpBlock>() == 56);

pub type SpBlockPtr = *mut SpBlock;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SQElem {
    pub sqLink: QElemPtr,
    pub sqType: INTEGER,
    pub sqPrio: INTEGER,
    pub sqAddr: Ptr,
    pub sqParm: i32,
}
impl Default for SQElem {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SQElem>() == 16);

pub type SQElemPtr = *mut SQElem;

pub type FreeWave = [Byte; 30001];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FFSynthRec {
    pub mode: INTEGER,
    pub fcount: Fixed,
    pub waveBytes: FreeWave,
}
impl Default for FFSynthRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FFSynthRec>() == 30008);

pub type FFSynthPtr = *mut FFSynthRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tone {
    pub tcount: INTEGER,
    pub amplitude: INTEGER,
    pub tduration: INTEGER,
}
impl Default for Tone {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Tone>() == 6);

pub type Tones = [Tone; 5001];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SWSynthRec {
    pub mode: INTEGER,
    pub triplets: Tones,
}
impl Default for SWSynthRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SWSynthRec>() == 30008);

pub type SWSynthPtr = *mut SWSynthRec;

pub type Wave = [Byte; 256];

pub type WavePtr = *mut Wave;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FTSoundRec {
    pub fduration: INTEGER,
    pub sound1Rate: Fixed,
    pub sound1Phase: LONGINT,
    pub sound2Rate: Fixed,
    pub sound2Phase: LONGINT,
    pub sound3Rate: Fixed,
    pub sound3Phase: LONGINT,
    pub sound4Rate: Fixed,
    pub sound4Phase: LONGINT,
    pub sound1Wave: WavePtr,
    pub sound2Wave: WavePtr,
    pub sound3Wave: WavePtr,
    pub sound4Wave: WavePtr,
}
impl Default for FTSoundRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FTSoundRec>() == 50);

pub type FTSndRecPtr = *mut FTSoundRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FTSynthRec {
    pub mode: INTEGER,
    pub sndRec: FTSndRecPtr,
}
impl Default for FTSynthRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FTSynthRec>() == 6);

pub type FTsynthPtr = *mut FTSynthRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SndCommand {
    pub cmd: INTEGER,
    pub param1: INTEGER,
    pub param2: LONGINT,
}
impl Default for SndCommand {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SndCommand>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SndChannel {
    pub nextChan: *mut SndChannel,
    pub firstMod: Ptr,
    pub callBack: SndCallbackUPP,
    pub userInfo: LONGINT,
    pub wait: LONGINT,
    pub cmdInProg: SndCommand,
    pub flags: INTEGER,
    pub qLength: INTEGER,
    pub qHead: INTEGER,
    pub qTail: INTEGER,
    pub queue: [SndCommand; 128],
}
impl Default for SndChannel {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SndChannel>() == 1060);

pub type SndCallbackUPP = UniversalProcPtr;
/// How a `SndCallbackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSndCallbackProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `SndCallbackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSndCallbackUPP(userRoutine: SndCallbackProcPtr) -> SndCallbackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SndCallbackProcPtr, SndCallbackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SndCallbackProcPtr, ProcPtr>(userRoutine), uppSndCallbackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSndCallbackUPP(userUPP: SndCallbackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SndChannelPtr = *mut SndChannel;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct soundbuffer_t {
    pub offset: LONGINT,
    pub nsamples: LONGINT,
    pub rate: LONGINT,
    pub altbegin: LONGINT,
    pub altend: LONGINT,
    pub basenote: INTEGER,
    pub buf: [u8; 1],
}
impl Default for soundbuffer_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<soundbuffer_t>() == 24);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct _SoundHeader {
    pub samplePtr: Ptr,
    pub length: LONGINT,
    pub sampleRate: Fixed,
    pub loopStart: LONGINT,
    pub loopEnd: LONGINT,
    pub encode: Byte,
    pub baseFrequency: Byte,
    pub sampleArea: [Byte; 1],
}
impl Default for _SoundHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SoundHeader = _SoundHeader;

pub type SoundHeaderPtr = *mut _SoundHeader;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct _ExtSoundHeader {
    pub samplePtr: Ptr,
    pub numChannels: LONGINT,
    pub sampleRate: Fixed,
    pub loopStart: LONGINT,
    pub loopEnd: LONGINT,
    pub encode: Byte,
    pub baseFrequency: Byte,
    pub numFrames: LONGINT,
    /// ??? should be Extended80
    pub AIFFSampleRate: extended80,
    pub MarkerChunk: Ptr,
    pub instrumentChunks: Ptr,
    pub AESRecording: Ptr,
    pub sampleSize: INTEGER,
    pub futureUse1: INTEGER,
    pub futureUse2: LONGINT,
    pub futureUse3: LONGINT,
    pub futureUse4: LONGINT,
    pub sampleArea: [Byte; 1],
}
impl Default for _ExtSoundHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ExtSoundHeader = _ExtSoundHeader;

pub type ExtSoundHeaderPtr = *mut _ExtSoundHeader;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SndDoubleBuffer {
    pub dbNumFrames: LONGINT,
    pub dbFlags: LONGINT,
    pub dbUserInfo: [LONGINT; 2],
    pub dbSoundData: [Byte; 1],
}
impl Default for SndDoubleBuffer {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SndDoubleBuffer>() == 18);

pub type SndDoubleBufferPtr = *mut SndDoubleBuffer;

pub type SndDoubleBackUPP = UniversalProcPtr;
/// How a `SndDoubleBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSndDoubleBackProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `SndDoubleBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSndDoubleBackUPP(userRoutine: SndDoubleBackProcPtr) -> SndDoubleBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SndDoubleBackProcPtr, SndDoubleBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SndDoubleBackProcPtr, ProcPtr>(userRoutine), uppSndDoubleBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSndDoubleBackUPP(userUPP: SndDoubleBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SndDoubleBufferHeader {
    pub dbhNumChannels: INTEGER,
    pub dbhSampleSize: INTEGER,
    pub dbhCompressionID: INTEGER,
    pub dbhPacketSize: INTEGER,
    pub dbhSampleRate: Fixed,
    pub dbhBufferPtr: [SndDoubleBufferPtr; 2],
    pub dbhDoubleBack: SndDoubleBackUPP,
}
impl Default for SndDoubleBufferHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SndDoubleBufferHeader>() == 24);

pub type SndDoubleBufferHeaderPtr = *mut SndDoubleBufferHeader;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct _SCSTATUS {
    pub scStartTime: Fixed,
    pub scEndTime: Fixed,
    pub scCurrentTime: Fixed,
    pub scChannelBusy: Boolean,
    pub scChannelDisposed: Boolean,
    pub scChannelPaused: Boolean,
    pub scUnused: Boolean,
    pub scChannelAttributes: LONGINT,
    pub scCPULoad: LONGINT,
}
impl Default for _SCSTATUS {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SCStatus = _SCSTATUS;

pub type SCStatusPtr = *mut _SCSTATUS;

pub type SMStatusPtr = *mut c_void;

/// A version number, as in a 'vers' resource. It is a structure, not a
/// long integer. On PowerPC a function returns a structure through a
/// hidden pointer, so a long integer return type gives the wrong ABI.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumVersion {
    pub majorRev: UInt8,
    pub minorAndBugRev: UInt8,
    pub stage: UInt8,
    pub nonRelRev: UInt8,
    pub _align: [u16; 0],
}
impl Default for NumVersion {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NumVersion>() == 4);

pub type AudioSelectionPtr = *mut c_void;

pub type SPBPtr = *mut c_void;

pub type UnsignedFixed = u32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompressionInfo {
    pub recordSize: i32,
    pub format: OSType,
    pub compressionID: INTEGER,
    pub samplesPerPacket: INTEGER,
    pub bytesPerPacket: INTEGER,
    pub bytesPerFrame: INTEGER,
    pub bytesPerSample: INTEGER,
    pub futureUse1: INTEGER,
}
impl Default for CompressionInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type CompressionInfoPtr = *mut CompressionInfo;

pub type CompressionInfoHandle = *mut *mut CompressionInfo;

/// Sound Manager 3.x: the format of a buffer of sound, for sound components and converters.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SoundComponentData {
    pub flags: SInt32,
    pub format: OSType,
    pub numChannels: SInt16,
    pub sampleSize: SInt16,
    pub sampleRate: UnsignedFixed,
    pub sampleCount: SInt32,
    pub buffer: *mut Byte,
    pub reserved: SInt32,
}
impl Default for SoundComponentData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SoundComponentData>() == 28);

pub type SoundComponentDataPtr = *mut SoundComponentData;

pub type SoundConverter = *mut OpaqueSoundConverter;

pub type SoundConverterFillBufferDataProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut SoundComponentDataPtr, *mut c_void) -> Boolean>;

pub type SoundSource = *mut privateSoundSource;

pub type SoundParamBlockPtr = *mut SoundParamBlock;

pub type SoundParamProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut SoundParamBlockPtr) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SoundParamBlock {
    pub recordSize: i32,
    pub desc: SoundComponentData,
    pub rateMultiplier: UnsignedFixed,
    pub leftVolume: INTEGER,
    pub rightVolume: INTEGER,
    pub quality: i32,
    pub filter: ComponentInstance,
    pub moreRtn: SoundParamProcPtr,
    pub completionRtn: SoundParamProcPtr,
    pub refCon: i32,
    pub result: INTEGER,
}
impl Default for SoundParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SoundInfoList {
    pub count: INTEGER,
    pub infoHandle: Handle,
}
impl Default for SoundInfoList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SoundInfoListPtr = *mut SoundInfoList;

pub type ShortFixed = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioInfo {
    pub capabilitiesFlags: i32,
    pub reserved: i32,
    pub numVolumeSteps: u16,
}
impl Default for AudioInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AudioInfoPtr = *mut AudioInfo;

pub type SSpSourceReference = *mut SSpSourcePrivate;

pub type SSpListenerReference = *mut SSpListenerPrivate;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SSpFilterVersionData {
    pub manufacturer: OSType,
    pub version: NumVersion,
    pub reserved: UInt32,
}
impl Default for SSpFilterVersionData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SSpFilterVersionData>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SoundComponentLink {
    pub description: ComponentDescription,
    pub mixerID: SoundSource,
    pub linkID: *mut SoundSource,
}
impl Default for SoundComponentLink {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SoundComponentLink>() == 28);

pub type SoundComponentLinkPtr = *mut SoundComponentLink;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SSpSetupData {
    pub speakerKind: UInt32,
    pub speakerAngle: f32,
    pub reserved0: UInt32,
    pub reserved1: UInt32,
}
impl Default for SSpSetupData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SSpSetupData>() == 16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SSpLocationData {
    pub elevation: f32,
    pub azimuth: f32,
    pub distance: f32,
    pub projectionAngle: f32,
    pub sourceVelocity: f32,
    pub listenerVelocity: f32,
}
impl Default for SSpLocationData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SSpLocationData>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SSpVirtualSourceData {
    pub attenuation: f32,
    pub location: SSpLocationData,
}
impl Default for SSpVirtualSourceData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SSpVirtualSourceData>() == 28);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SSpLocalizationData {
    pub cpuLoad: UInt32,
    pub medium: UInt32,
    pub humidity: f32,
    pub roomSize: f32,
    pub roomReflectivity: f32,
    pub reverbAttenuation: f32,
    pub sourceMode: UInt32,
    pub referenceDistance: f32,
    pub coneAngleCos: f32,
    pub coneAttenuation: f32,
    pub currentLocation: SSpLocationData,
    pub reserved0: UInt32,
    pub reserved1: UInt32,
    pub reserved2: UInt32,
    pub reserved3: UInt32,
    pub virtualSourceCount: UInt32,
    pub virtualSource: [SSpVirtualSourceData; 4],
}
impl Default for SSpLocalizationData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SSpLocalizationData>() == 196);

pub type SSpEventProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut EventRecord) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceSpec {
    pub creator: OSType,
    pub id: OSType,
}
impl Default for VoiceSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VoiceSpecPtr = *mut VoiceSpec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceFileInfo {
    pub fileSpec: FSSpec,
    pub resID: u16,
}
impl Default for VoiceFileInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechStatusInfo {
    pub outputBusy: Boolean,
    pub outputPaused: Boolean,
    pub inputBytesLeft: i32,
    pub phonemeCode: i16,
}
impl Default for SpeechStatusInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceDescription {
    pub length: i32,
    pub voice: VoiceSpec,
    pub version: i32,
    pub name: Str63,
    pub comment: Str255,
    pub gender: i16,
    pub age: i16,
    pub script: i16,
    pub language: i16,
    pub region: i16,
    pub reserved: [i32; 4],
}
impl Default for VoiceDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechChannelRecord {
    pub data: [LONGINT; 1],
}
impl Default for SpeechChannelRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SpeechChannel = *mut SpeechChannelRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhonemeInfo {
    pub opcode: i16,
    pub phStr: Str15,
    pub exampleStr: Str31,
    pub hiliteStart: i16,
    pub hiliteEnd: i16,
}
impl Default for PhonemeInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhonemeDescriptor {
    pub phonemeCount: i16,
    pub thePhonemes: [PhonemeInfo; 1],
}
impl Default for PhonemeDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechXtndData {
    pub synthCreator: OSType,
    pub synthData: [Byte; 2],
}
impl Default for SpeechXtndData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DelimiterInfo {
    pub startDelimiter: [Byte; 2],
    pub endDelimiter: [Byte; 2],
    pub _align: [u16; 0],
}
impl Default for DelimiterInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SRSpeechObject = *mut OpaqueSRSpeechObject;

pub type SRObject = SRSpeechObject;

pub type SRRecognitionSystem = SRSpeechObject;

pub type SRRecognizer = SRSpeechObject;

pub type SRSpeechSource = SRSpeechObject;

pub type SRRecognitionResult = SRSpeechObject;

pub type SRLanguageObject = SRSpeechObject;

pub type SRLanguageModel = SRSpeechObject;

pub type SRPath = SRSpeechObject;

pub type SRPhrase = SRSpeechObject;

pub type SRWord = SRSpeechObject;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union DefStartRec {
    pub slotDev: DefStartRec_slotDev,
    pub scsiDev: DefStartRec_scsiDev,
}
impl Default for DefStartRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DefStartRec>() == 4);

pub type DefStartPtr = *mut DefStartRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefVideoRec {
    pub sdSlot: SignedByte,
    pub sdSResource: SignedByte,
    pub _align: [u16; 0],
}
impl Default for DefVideoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DefVideoRec>() == 2);

pub type DefVideoPtr = *mut DefVideoRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefOSRec {
    pub sdReserved: SignedByte,
    pub sdOSType: SignedByte,
    pub _align: [u16; 0],
}
impl Default for DefOSRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DefOSRec>() == 2);

pub type DefOSPtr = *mut DefOSRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SFReply {
    pub good: Boolean,
    pub copy: Boolean,
    pub fType: OSType,
    pub vRefNum: INTEGER,
    pub version: INTEGER,
    pub fName: Str63,
}
impl Default for SFReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SFReply>() == 74);

pub type SFTypeList = [OSType; 4];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardFileReply {
    pub sfGood: Boolean,
    pub sfReplacing: Boolean,
    pub sfType: OSType,
    pub sfFile: FSSpec,
    pub sfScript: ScriptCode,
    pub sfFlags: INTEGER,
    pub sfIsFolder: Boolean,
    pub sfIsVolume: Boolean,
    pub sfReserved1: LONGINT,
    pub sfReserved2: INTEGER,
}
impl Default for StandardFileReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<StandardFileReply>() == 88);

pub type DlgHookUPP = UniversalProcPtr;
/// How a `DlgHookProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDlgHookProcInfo: ProcInfoType = 0x000003A0;
/// What the Toolbox takes for a `DlgHookProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDlgHookUPP(userRoutine: DlgHookProcPtr) -> DlgHookUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DlgHookProcPtr, DlgHookUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DlgHookProcPtr, ProcPtr>(userRoutine), uppDlgHookProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDlgHookUPP(userUPP: DlgHookUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileFilterUPP = UniversalProcPtr;
/// How a `FileFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileFilterProcInfo: ProcInfoType = 0x000000D0;
/// What the Toolbox takes for a `FileFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileFilterUPP(userRoutine: FileFilterProcPtr) -> FileFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileFilterProcPtr, FileFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileFilterProcPtr, ProcPtr>(userRoutine), uppFileFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileFilterUPP(userUPP: FileFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DlgHookYDUPP = UniversalProcPtr;
/// How a `DlgHookYDProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDlgHookYDProcInfo: ProcInfoType = 0x00000FA0;
/// What the Toolbox takes for a `DlgHookYDProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDlgHookYDUPP(userRoutine: DlgHookYDProcPtr) -> DlgHookYDUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DlgHookYDProcPtr, DlgHookYDUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DlgHookYDProcPtr, ProcPtr>(userRoutine), uppDlgHookYDProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDlgHookYDUPP(userUPP: DlgHookYDUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileFilterYDUPP = UniversalProcPtr;
/// How a `FileFilterYDProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileFilterYDProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `FileFilterYDProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileFilterYDUPP(userRoutine: FileFilterYDProcPtr) -> FileFilterYDUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileFilterYDProcPtr, FileFilterYDUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileFilterYDProcPtr, ProcPtr>(userRoutine), uppFileFilterYDProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileFilterYDUPP(userUPP: FileFilterYDUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ActivateYDUPP = UniversalProcPtr;
/// How a `ActivateYDProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppActivateYDProcInfo: ProcInfoType = 0x000036C0;
/// What the Toolbox takes for a `ActivateYDProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewActivateYDUPP(userRoutine: ActivateYDProcPtr) -> ActivateYDUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ActivateYDProcPtr, ActivateYDUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ActivateYDProcPtr, ProcPtr>(userRoutine), uppActivateYDProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeActivateYDUPP(userUPP: ActivateYDUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type exist_enum_t = i32;

pub type TELTermPtr = *mut TELTermRecord;

pub type TELCAHandle = *mut *mut TELCARecord;

pub type TELErr = OSErr;

pub type TELFlags = u32;

pub type TELFeatureFlags = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TELRecord {
    pub procID: INTEGER,
    pub flags: TELFlags,
    pub reserved: INTEGER,
    pub refCon: i32,
    pub userData: i32,
    pub defproc: UniversalProcPtr,
    pub config: Ptr,
    pub oldConfig: Ptr,
    pub pTELTerm: TELTermPtr,
    pub telPrivate: i32,
    pub reserved1: i32,
    pub reserved2: i32,
    pub pTELTermSize: i32,
    pub version: INTEGER,
}
impl Default for TELRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TELRecord>() == 50);

pub type TELPtr = *mut TELRecord;

pub type TELHandle = *mut *mut TELRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FeatureList {
    pub featureID: INTEGER,
    pub featureName: StringPtr,
    pub handleType: INTEGER,
    pub nextFeature: *mut FeatureList,
}
impl Default for FeatureList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FeatureList>() == 12);

pub type FeatureListPtr = *mut FeatureList;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TELTermRecord {
    pub tRef: INTEGER,
    pub featureFlags: TELFeatureFlags,
    pub handsetSpeakerVol: INTEGER,
    pub handsetMicVol: INTEGER,
    pub speakerphoneVol: INTEGER,
    pub speakerphoneMicVol: INTEGER,
    pub ringerVol: INTEGER,
    pub otherVol: INTEGER,
    pub ringerTypes: INTEGER,
    pub hasDisplay: INTEGER,
    pub displayRows: INTEGER,
    pub numDNs: INTEGER,
    pub maxAllocCA: INTEGER,
    pub curAllocCA: INTEGER,
    pub builtinSpeakerVol: INTEGER,
    pub builtinSpeakerMicVol: INTEGER,
    pub reserved: i32,
}
impl Default for TELTermRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TELTermRecord>() == 38);

pub type TELDNFeatureFlags = u32;

pub type TELDNForwardFlags = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TELDNRecord {
    pub dnRef: INTEGER,
    pub dn: StringPtr,
    pub dnPartyName: StringPtr,
    pub dnSubaddress: StringPtr,
    pub hTEL: TELHandle,
    pub maxAllocCA: INTEGER,
    pub curAllocCA: INTEGER,
    pub dnType: INTEGER,
    pub featureFlags: TELDNFeatureFlags,
    pub numPageIDs: INTEGER,
    pub numIntercomIDs: INTEGER,
    pub numPickupIDs: INTEGER,
    pub forwardFlags: TELDNForwardFlags,
    pub iForwardDN: StringPtr,
    pub iForwardSubaddress: StringPtr,
    pub iForwardPartyName: StringPtr,
    pub bForwardDN: StringPtr,
    pub bForwardSubaddress: StringPtr,
    pub bForwardPartyName: StringPtr,
    pub naForwardDN: StringPtr,
    pub naForwardSubaddress: StringPtr,
    pub naForwardPartyName: StringPtr,
    pub naForwardRings: INTEGER,
    pub telDNPrivate: i32,
    pub refCon: i32,
    pub userData: i32,
    pub reserved: i32,
}
impl Default for TELDNRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TELDNRecord>() == 92);

pub type TELDNPtr = *mut TELDNRecord;

pub type TELDNHandle = *mut *mut TELDNRecord;

pub type TELCAFeatureFlags = u32;

pub type TELCAOtherFeatures = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TELCARecord {
    pub caRef: INTEGER,
    pub hTELDN: TELDNHandle,
    pub hTEL: TELHandle,
    pub caState: INTEGER,
    pub relatedCA: TELCAHandle,
    pub connectTime: i32,
    pub intExt: INTEGER,
    pub callType: INTEGER,
    pub dialType: INTEGER,
    pub bearerType: INTEGER,
    pub rate: INTEGER,
    pub rmtDN: StringPtr,
    pub rmtPartyName: StringPtr,
    pub rmtSubaddress: StringPtr,
    pub routeDN: StringPtr,
    pub routePartyName: StringPtr,
    pub routeSubaddress: StringPtr,
    pub priority: INTEGER,
    pub conferenceLimit: INTEGER,
    pub featureFlags: TELCAFeatureFlags,
    pub otherFeatures: TELCAOtherFeatures,
    pub telCAPrivate: i32,
    pub refCon: i32,
    pub userData: i32,
    pub reserved: i32,
}
impl Default for TELCARecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TELCARecord>() == 82);

pub type TELCAPtr = *mut TELCARecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CAConfMsgRec {
    pub relatedCA: TELCAHandle,
}
impl Default for CAConfMsgRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CAConfMsgRec>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CAGenericMsgRec {
    pub rmtDN: StringPtr,
    pub rmtName: StringPtr,
    pub rmtSubaddress: StringPtr,
    pub dialType: INTEGER,
}
impl Default for CAGenericMsgRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CAGenericMsgRec>() == 14);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CATransfMsgRec {
    pub rmtDN: StringPtr,
    pub rmtName: StringPtr,
    pub rmtSubaddress: StringPtr,
    pub dialType: INTEGER,
    pub prepCA: TELCAHandle,
}
impl Default for CATransfMsgRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CATransfMsgRec>() == 18);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CAUserUserInfoMsgRec {
    pub userUserInfo: StringPtr,
}
impl Default for CAUserUserInfoMsgRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CAUserUserInfoMsgRec>() == 4);

pub type TelephoneTermMsgProcPtr = ::core::option::Option<unsafe extern "pascal" fn(TELHandle, i32, INTEGER, INTEGER, i32)>;

pub type TelephoneDNMsgProcPtr = ::core::option::Option<unsafe extern "pascal" fn(TELDNHandle, i32, INTEGER, INTEGER, ConstStr255Param, ConstStr255Param, ConstStr255Param, i32)>;

pub type TelephoneCAMsgProcPtr = ::core::option::Option<unsafe extern "pascal" fn(TELCAHandle, i32, INTEGER, INTEGER, Ptr, i32)>;

pub type TelephoneChooseIdleProcPtr = ::core::option::Option<unsafe extern "pascal" fn()>;

pub type TMErr = OSErr;

pub type TMFlags = u32;

pub type TMSelTypes = u16;

pub type TMSearchTypes = u16;

pub type TMCursorTypes = INTEGER;

pub type TMTermTypes = u16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TermDataBlock {
    pub flags: TMTermTypes,
    pub theData: Handle,
    pub auxData: Handle,
    pub reserved: i32,
}
impl Default for TermDataBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TermDataBlock>() == 14);

pub type TermDataBlockPtr = *mut TermDataBlock;

pub type TermDataBlockH = *mut TermDataBlockPtr;

pub type TermDataBlockHandle = *mut TermDataBlockPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermEnvironRec {
    pub version: INTEGER,
    pub termType: TMTermTypes,
    pub textRows: INTEGER,
    pub textCols: INTEGER,
    pub cellSize: Point,
    pub graphicSize: Rect,
    pub slop: Point,
    pub auxSpace: Rect,
}
impl Default for TermEnvironRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TermEnvironRec>() == 32);

pub type TermEnvironPtr = *mut TermEnvironRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union TMSelection {
    pub selRect: Rect,
    pub selRgnHandle: RgnHandle,
}
impl Default for TMSelection {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TMSelection>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TermRecord {
    pub procID: INTEGER,
    pub flags: TMFlags,
    pub errCode: TMErr,
    pub refCon: i32,
    pub userData: i32,
    pub defProc: ProcPtr,
    pub config: Ptr,
    pub oldConfig: Ptr,
    pub environsProc: ProcPtr,
    pub reserved1: i32,
    pub reserved2: i32,
    pub tmPrivate: Ptr,
    pub sendProc: ProcPtr,
    pub breakProc: ProcPtr,
    pub cacheProc: ProcPtr,
    pub clikLoop: ProcPtr,
    pub owner: WindowPtr,
    pub termRect: Rect,
    pub viewRect: Rect,
    pub visRect: Rect,
    pub lastIdle: i32,
    pub selection: TMSelection,
    pub selType: TMSelTypes,
    pub mluField: i32,
}
impl Default for TermRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TermRecord>() == 106);

pub type TermPtr = *mut TermRecord;

pub type TermHandle = *mut TermPtr;

pub type TerminalSendProcUPP = UniversalProcPtr;
/// How a `TerminalSendProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalSendProcProcInfo: ProcInfoType = 0x00002FF0;
/// What the Toolbox takes for a `TerminalSendProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalSendProcUPP(userRoutine: TerminalSendProcProcPtr) -> TerminalSendProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalSendProcProcPtr, TerminalSendProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalSendProcProcPtr, ProcPtr>(userRoutine), uppTerminalSendProcProcInfo, 1) }
}
