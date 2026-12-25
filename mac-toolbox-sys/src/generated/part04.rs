#[inline]
pub unsafe fn DisposeTerminalSendProcUPP(userUPP: TerminalSendProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalBreakProcUPP = UniversalProcPtr;
/// How a `TerminalBreakProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalBreakProcProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `TerminalBreakProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalBreakProcUPP(userRoutine: TerminalBreakProcProcPtr) -> TerminalBreakProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalBreakProcProcPtr, TerminalBreakProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalBreakProcProcPtr, ProcPtr>(userRoutine), uppTerminalBreakProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalBreakProcUPP(userUPP: TerminalBreakProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalCacheProcUPP = UniversalProcPtr;
/// How a `TerminalCacheProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalCacheProcProcInfo: ProcInfoType = 0x000003F0;
/// What the Toolbox takes for a `TerminalCacheProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalCacheProcUPP(userRoutine: TerminalCacheProcProcPtr) -> TerminalCacheProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalCacheProcProcPtr, TerminalCacheProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalCacheProcProcPtr, ProcPtr>(userRoutine), uppTerminalCacheProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalCacheProcUPP(userUPP: TerminalCacheProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalSearchCallBackUPP = UniversalProcPtr;
/// How a `TerminalSearchCallBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalSearchCallBackProcInfo: ProcInfoType = 0x00000EC0;
/// What the Toolbox takes for a `TerminalSearchCallBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalSearchCallBackUPP(userRoutine: TerminalSearchCallBackProcPtr) -> TerminalSearchCallBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalSearchCallBackProcPtr, TerminalSearchCallBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalSearchCallBackProcPtr, ProcPtr>(userRoutine), uppTerminalSearchCallBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalSearchCallBackUPP(userUPP: TerminalSearchCallBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalClikLoopUPP = UniversalProcPtr;
/// How a `TerminalClikLoopProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalClikLoopProcInfo: ProcInfoType = 0x000000D0;
/// What the Toolbox takes for a `TerminalClikLoopProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalClikLoopUPP(userRoutine: TerminalClikLoopProcPtr) -> TerminalClikLoopUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalClikLoopProcPtr, TerminalClikLoopUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalClikLoopProcPtr, ProcPtr>(userRoutine), uppTerminalClikLoopProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalClikLoopUPP(userUPP: TerminalClikLoopUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalEnvironsProcUPP = UniversalProcPtr;
/// How a `TerminalEnvironsProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalEnvironsProcProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `TerminalEnvironsProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalEnvironsProcUPP(userRoutine: TerminalEnvironsProcProcPtr) -> TerminalEnvironsProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalEnvironsProcProcPtr, TerminalEnvironsProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalEnvironsProcProcPtr, ProcPtr>(userRoutine), uppTerminalEnvironsProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalEnvironsProcUPP(userUPP: TerminalEnvironsProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalChooseIdleUPP = UniversalProcPtr;
/// How a `TerminalChooseIdleProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalChooseIdleProcInfo: ProcInfoType = 0x00000000;
/// What the Toolbox takes for a `TerminalChooseIdleProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalChooseIdleUPP(userRoutine: TerminalChooseIdleProcPtr) -> TerminalChooseIdleUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalChooseIdleProcPtr, TerminalChooseIdleUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalChooseIdleProcPtr, ProcPtr>(userRoutine), uppTerminalChooseIdleProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalChooseIdleUPP(userUPP: TerminalChooseIdleUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalToolDefUPP = UniversalProcPtr;
/// How a `TerminalToolDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTerminalToolDefProcInfo: ProcInfoType = 0x0000FEF0;
/// What the Toolbox takes for a `TerminalToolDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTerminalToolDefUPP(userRoutine: TerminalToolDefProcPtr) -> TerminalToolDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TerminalToolDefProcPtr, TerminalToolDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TerminalToolDefProcPtr, ProcPtr>(userRoutine), uppTerminalToolDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTerminalToolDefUPP(userUPP: TerminalToolDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type RegionCode = SInt16;

pub type ByteOffset = UInt32;

pub type TextPtr = *mut UInt8;

pub type ConstTextPtr = *const UInt8;

pub type UniCharArrayPtr = *mut UniChar;

pub type ConstUniCharArrayPtr = *const UniChar;

pub type UniCharArrayOffset = UInt32;

pub type TextEncodingBase = UInt32;

pub type TextEncodingVariant = UInt32;

pub type TextEncodingFormat = UInt32;

pub type TextEncodingNameSelector = UInt32;

pub type UCCharPropertyType = UInt32;

pub type UCCharPropertyValue = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextEncodingRun {
    pub offset: ByteOffset,
    pub textEncoding: TextEncoding,
}
impl Default for TextEncodingRun {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TextEncodingRun>() == 8);

pub type TextEncodingRunPtr = *mut TextEncodingRun;

pub type ConstTextEncodingRunPtr = *const TextEncodingRun;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptCodeRun {
    pub offset: ByteOffset,
    pub script: ScriptCode,
}
impl Default for ScriptCodeRun {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ScriptCodeRun>() == 6);

pub type ScriptCodeRunPtr = *mut ScriptCodeRun;

pub type ConstScriptCodeRunPtr = *const ScriptCodeRun;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TERec {
    pub destRect: Rect,
    pub viewRect: Rect,
    pub selRect: Rect,
    pub lineHeight: INTEGER,
    pub fontAscent: INTEGER,
    pub selPoint: Point,
    pub selStart: INTEGER,
    pub selEnd: INTEGER,
    pub active: INTEGER,
    pub wordBreak: ProcPtr,
    pub clikLoop: ProcPtr,
    pub clickTime: LONGINT,
    pub clickLoc: INTEGER,
    pub caretTime: LONGINT,
    pub caretState: INTEGER,
    pub just: INTEGER,
    pub teLength: INTEGER,
    pub hText: Handle,
    pub recalBack: INTEGER,
    pub recalLines: INTEGER,
    pub clikStuff: INTEGER,
    pub crOnly: INTEGER,
    pub txFont: INTEGER,
    pub txFace: Style,
    pub filler: Byte,
    pub txMode: INTEGER,
    pub txSize: INTEGER,
    pub inPort: GrafPtr,
    pub highHook: ProcPtr,
    pub caretHook: ProcPtr,
    pub nLines: INTEGER,
    pub lineStarts: [INTEGER; 1],
}
impl Default for TERec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TERec>() == 98);

pub type TEPtr = *mut TERec;

pub type TEHandle = *mut TEPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleRun {
    pub startChar: INTEGER,
    pub styleIndex: INTEGER,
}
impl Default for StyleRun {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<StyleRun>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct STElement {
    pub stCount: INTEGER,
    pub stHeight: INTEGER,
    pub stAscent: INTEGER,
    pub stFont: INTEGER,
    pub stFace: Style,
    pub filler: Byte,
    pub stSize: INTEGER,
    pub stColor: RGBColor,
}
impl Default for STElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<STElement>() == 18);

pub type TEStyleTable = [STElement; 1];

pub type STPtr = *mut STElement;

pub type STHandle = *mut STPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LHElement {
    pub lhHeight: INTEGER,
    pub lhAscent: INTEGER,
}
impl Default for LHElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LHElement>() == 4);

pub type LHTable = [LHElement; 1];

pub type LHPtr = *mut LHElement;

pub type LHHandle = *mut LHPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStyle {
    pub tsFont: INTEGER,
    pub tsFace: Style,
    pub filler: Byte,
    pub tsSize: INTEGER,
    pub tsColor: RGBColor,
}
impl Default for TextStyle {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TextStyle>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrpSTElement {
    pub scrpStartChar: LONGINT,
    pub scrpHeight: INTEGER,
    pub scrpAscent: INTEGER,
    pub scrpFont: INTEGER,
    pub scrpFace: Style,
    pub filler: Byte,
    pub scrpSize: INTEGER,
    pub scrpColor: RGBColor,
}
impl Default for ScrpSTElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ScrpSTElement>() == 20);

pub type ScrpSTTable = [ScrpSTElement; 1];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StScrpRec {
    pub scrpNStyles: INTEGER,
    pub scrpStyleTab: ScrpSTTable,
}
impl Default for StScrpRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<StScrpRec>() == 22);

pub type StScrpPtr = *mut StScrpRec;

pub type StScrpHandle = *mut StScrpPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NullSTRec {
    pub TEReserved: LONGINT,
    pub nullScrap: StScrpHandle,
}
impl Default for NullSTRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NullSTRec>() == 8);

pub type NullSTPtr = *mut NullSTRec;

pub type NullSTHandle = *mut NullSTPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TEStyleRec {
    pub nRuns: INTEGER,
    pub nStyles: INTEGER,
    pub styleTab: STHandle,
    pub lhTab: LHHandle,
    pub teRefCon: LONGINT,
    pub nullStyle: NullSTHandle,
    pub runs: [StyleRun; 1],
}
impl Default for TEStyleRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TEStyleRec>() == 24);

pub type TEStylePtr = *mut TEStyleRec;

pub type TEStyleHandle = *mut TEStylePtr;

pub type Chars = [Byte; 1];

pub type CharsPtr = *mut Byte;

pub type CharsHandle = *mut *mut Byte;

pub type TECObjectRef = *mut OpaqueTECObjectRef;

pub type TECSnifferObjectRef = *mut OpaqueTECSnifferObjectRef;

pub type TECPluginSignature = OSType;

pub type TECPluginVersion = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TECConversionInfo {
    pub sourceEncoding: TextEncoding,
    pub destinationEncoding: TextEncoding,
    pub reserved1: UInt16,
    pub reserved2: UInt16,
}
impl Default for TECConversionInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TECConversionInfo>() == 12);

pub type TSMDocumentID = *mut c_void;

pub type InterfaceTypeList = [OSType; 1];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptLanguageRecord {
    pub fScript: ScriptCode,
    pub fLanguage: LangCode,
}
impl Default for ScriptLanguageRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ScriptLanguageRecord>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptLanguageSupport {
    pub fScriptLanguageCount: INTEGER,
    pub fScriptLanguageArray: [ScriptLanguageRecord; 1],
}
impl Default for ScriptLanguageSupport {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ScriptLanguageSupport>() == 6);

pub type ScriptLanguageSupportPtr = *mut ScriptLanguageSupport;

pub type ScriptLanguageSupportHandle = *mut ScriptLanguageSupportPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TextServiceInfo {
    pub fComponent: Component,
    pub fItemName: Str255,
}
impl Default for TextServiceInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TextServiceInfo>() == 260);

pub type TextServiceInfoPtr = *mut TextServiceInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TextServiceList {
    pub fTextServiceCount: INTEGER,
    pub fServices: [TextServiceInfo; 1],
}
impl Default for TextServiceList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TextServiceList>() == 262);

pub type TextServiceListPtr = *mut TextServiceList;

pub type TextServiceListHandle = *mut TextServiceListPtr;

pub type ThreadState = UInt16;

pub type ThreadTaskRef = *mut c_void;

pub type ThreadStyle = UInt32;

pub type ThreadID = UInt32;

pub type ThreadOptions = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchedulerInfoRec {
    pub InfoRecSize: UInt32,
    pub CurrentThreadID: ThreadID,
    pub SuggestedThreadID: ThreadID,
    pub InterruptedCoopThreadID: ThreadID,
}
impl Default for SchedulerInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SchedulerInfoRec>() == 16);

pub type SchedulerInfoRecPtr = *mut SchedulerInfoRec;

pub type voidPtr = *mut c_void;

pub type ThreadEntryProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> voidPtr>;

pub type ThreadSchedulerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SchedulerInfoRecPtr) -> ThreadID>;

pub type ThreadSwitchProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ThreadID, *mut c_void)>;

pub type ThreadTerminationProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ThreadID, *mut c_void)>;

pub type DebuggerNewThreadProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ThreadID)>;

pub type DebuggerDisposeThreadProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ThreadID)>;

pub type DebuggerThreadSchedulerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SchedulerInfoRecPtr) -> ThreadID>;

pub type ThreadEntryTPP = ThreadEntryUPP;

pub type ThreadSchedulerTPP = ThreadSchedulerUPP;

pub type ThreadSwitchTPP = ThreadSwitchUPP;

pub type ThreadTerminationTPP = ThreadTerminationUPP;

pub type DebuggerNewThreadTPP = DebuggerNewThreadUPP;

pub type DebuggerDisposeThreadTPP = DebuggerDisposeThreadUPP;

pub type DebuggerThreadSchedulerTPP = DebuggerThreadSchedulerUPP;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TMTask {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub tmAddr: ProcPtr,
    pub tmCount: LONGINT,
    pub tmWakeUp: LONGINT,
    /// I don't trust IMIV-301
    pub tmReserved: LONGINT,
}
impl Default for TMTask {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TMTask>() == 22);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Int64Bit {
    pub hiLong: LONGINT,
    pub loLong: LONGINT,
}
impl Default for Int64Bit {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Int64Bit>() == 8);

pub type PatPtr = *mut Pattern;

pub type PatHandle = *mut PatPtr;

pub type FileType = OSType;

pub type ScrapType = ResType;

pub type FileTypePtr = *mut FileType;

pub type TranslationAttributes = u32;

pub type TranslationRefNum = i32;

pub type DocOpenMethod = i16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileTypeSpec {
    pub format: FileType,
    pub hint: i32,
    pub flags: TranslationAttributes,
    pub catInfoType: OSType,
    pub catInfoCreator: OSType,
}
impl Default for FileTypeSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// groupCount groups follow. Each group is a source count, a source
/// entry size, the source FileTypeSpec records, a destination count,
/// a destination entry size and the destination FileTypeSpec records.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileTranslationList {
    pub modDate: u32,
    pub groupCount: u32,
}
impl Default for FileTranslationList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FileTranslationListPtr = *mut FileTranslationList;

pub type FileTranslationListHandle = *mut FileTranslationListPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrapTypeSpec {
    pub format: ScrapType,
    pub hint: i32,
}
impl Default for ScrapTypeSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// The groups have the same layout as in FileTranslationList, with
/// ScrapTypeSpec records.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrapTranslationList {
    pub modDate: u32,
    pub groupCount: u32,
}
impl Default for ScrapTranslationList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ScrapTranslationListPtr = *mut ScrapTranslationList;

pub type ScrapTranslationListHandle = *mut ScrapTranslationListPtr;

pub type URLReference = *mut OpaqueURLReference;

pub type URLOpenFlags = UInt32;

pub type URLState = UInt32;

pub type URLEvent = UInt32;

pub type URLEventMask = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct URLCallbackInfo {
    pub version: UInt32,
    pub urlRef: URLReference,
    pub property: *const c_char,
    pub currentSize: UInt32,
    pub systemEvent: *mut EventRecord,
}
impl Default for URLCallbackInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<URLCallbackInfo>() == 20);

pub type URLNotifyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, URLEvent, *mut URLCallbackInfo) -> OSStatus>;

pub type URLSystemEventProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, *mut EventRecord) -> OSStatus>;

pub type USBReference = SInt32;

pub type USBDeviceRef = USBReference;

pub type USBInterfaceRef = USBReference;

pub type USBPipeRef = USBReference;

pub type USBBusRef = USBReference;

pub type USBPipeState = UInt32;

pub type USBCount = UInt32;

pub type USBFlags = UInt32;

pub type USBRequest = UInt8;

pub type USBDirection = UInt8;

pub type USBRecipient = UInt8;

pub type USBRqType = UInt8;

pub type USBRqIndex = UInt16;

pub type USBRqValue = UInt16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct USBPB {
    pub qlink: *mut c_void,
    pub qType: UInt16,
    pub pbLength: UInt16,
    pub pbVersion: UInt16,
    pub reserved1: UInt16,
    pub reserved2: UInt32,
    pub usbStatus: OSStatus,
    pub usbCompletion: USBCompletion,
    pub usbRefcon: UInt32,
    pub usbReference: USBReference,
    pub usbBuffer: *mut c_void,
    pub usbReqCount: USBCount,
    pub usbActCount: USBCount,
    pub usbFlags: USBFlags,
    pub usbFrame: UInt32,
    pub usb: USBPB_usb,
    pub usbClassType: UInt8,
    pub usbSubclass: UInt8,
    pub usbProtocol: UInt8,
    pub usbOther: UInt8,
    pub reserved6: UInt32,
    pub reserved7: UInt16,
    pub reserved8: UInt16,
}
impl Default for USBPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBPB>() == 72);

pub type USBCompletion = ::core::option::Option<unsafe extern "C" fn(*mut USBPB)>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBIsocFrame {
    pub frStatus: OSStatus,
    pub frReqCount: UInt16,
    pub frActCount: UInt16,
}
impl Default for USBIsocFrame {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBIsocFrame>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct usbControlBits {
    pub BMRequestType: UInt8,
    pub BRequest: UInt8,
    pub WValue: USBRqValue,
    pub WIndex: USBRqIndex,
    pub reserved4: UInt16,
}
impl Default for usbControlBits {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<usbControlBits>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct usbIsocBits {
    pub FrameList: *mut USBIsocFrame,
    pub NumFrames: UInt32,
}
impl Default for usbIsocBits {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<usbIsocBits>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct usbHubBits {
    pub Request: UInt32,
    pub Spare: UInt32,
}
impl Default for usbHubBits {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<usbHubBits>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBDeviceDescriptor {
    pub length: UInt8,
    pub descType: UInt8,
    pub usbRel: UInt16,
    pub deviceClass: UInt8,
    pub deviceSubClass: UInt8,
    pub protocol: UInt8,
    pub maxPacketSize: UInt8,
    pub vendor: UInt16,
    pub product: UInt16,
    pub devRel: UInt16,
    pub manuIdx: UInt8,
    pub prodIdx: UInt8,
    pub serialIdx: UInt8,
    pub numConf: UInt8,
}
impl Default for USBDeviceDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBDeviceDescriptor>() == 18);

pub type USBDeviceDescriptorPtr = *mut USBDeviceDescriptor;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBConfigurationDescriptor {
    pub length: UInt8,
    pub descriptorType: UInt8,
    pub totalLength: UInt16,
    pub numInterfaces: UInt8,
    pub configValue: UInt8,
    pub configStrIndex: UInt8,
    pub attributes: UInt8,
    pub maxPower: UInt8,
}
impl Default for USBConfigurationDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBConfigurationDescriptor>() == 10);

pub type USBConfigurationDescriptorPtr = *mut USBConfigurationDescriptor;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBInterfaceDescriptor {
    pub length: UInt8,
    pub descriptorType: UInt8,
    pub interfaceNumber: UInt8,
    pub alternateSetting: UInt8,
    pub numEndpoints: UInt8,
    pub interfaceClass: UInt8,
    pub interfaceSubClass: UInt8,
    pub interfaceProtocol: UInt8,
    pub interfaceStrIndex: UInt8,
    pub _align: [u16; 0],
}
impl Default for USBInterfaceDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBInterfaceDescriptor>() == 10);

pub type USBInterfaceDescriptorPtr = *mut USBInterfaceDescriptor;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBEndPointDescriptor {
    pub length: UInt8,
    pub descriptorType: UInt8,
    pub endpointAddress: UInt8,
    pub attributes: UInt8,
    pub maxPacketSize: UInt16,
    pub interval: UInt8,
}
impl Default for USBEndPointDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBEndPointDescriptor>() == 8);

pub type USBEndPointDescriptorPtr = *mut USBEndPointDescriptor;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBHIDDescriptor {
    pub descLen: UInt8,
    pub descType: UInt8,
    pub descVersNum: UInt16,
    pub hidCountryCode: UInt8,
    pub hidNumDescriptors: UInt8,
    pub hidDescriptorType: UInt8,
    pub hidDescriptorLengthLo: UInt8,
    pub hidDescriptorLengthHi: UInt8,
}
impl Default for USBHIDDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBHIDDescriptor>() == 10);

pub type USBHIDDescriptorPtr = *mut USBHIDDescriptor;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBHIDReportDesc {
    pub hidDescriptorType: UInt8,
    pub hidDescriptorLengthLo: UInt8,
    pub hidDescriptorLengthHi: UInt8,
    pub _align: [u16; 0],
}
impl Default for USBHIDReportDesc {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBHIDReportDesc>() == 4);

pub type USBHIDReportDescPtr = *mut USBHIDReportDesc;

pub type USBDriverDescVersion = UInt32;

pub type USBDriverLoadingOptions = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBDeviceInfo {
    pub usbVendorID: UInt16,
    pub usbProductID: UInt16,
    pub usbDeviceReleaseNumber: UInt16,
    pub usbDeviceProtocol: UInt16,
}
impl Default for USBDeviceInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBDeviceInfo>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBInterfaceInfo {
    pub usbConfigValue: UInt8,
    pub usbInterfaceNum: UInt8,
    pub usbInterfaceClass: UInt8,
    pub usbInterfaceSubClass: UInt8,
    pub usbInterfaceProtocol: UInt8,
    pub _align: [u16; 0],
}
impl Default for USBInterfaceInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBInterfaceInfo>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBDriverType {
    pub nameInfoStr: Str31,
    pub usbDriverClass: UInt8,
    pub usbDriverSubClass: UInt8,
    pub usbDriverVersion: NumVersion,
}
impl Default for USBDriverType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBDriverType>() == 38);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct USBDriverDescription {
    pub usbDriverDescSignature: OSType,
    pub usbDriverDescVersion: USBDriverDescVersion,
    pub usbDeviceInfo: USBDeviceInfo,
    pub usbInterfaceInfo: USBInterfaceInfo,
    pub usbDriverType: USBDriverType,
    pub usbDriverLoadingOptions: USBDriverLoadingOptions,
}
impl Default for USBDriverDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBDriverDescription>() == 64);

pub type USBDriverNotification = UInt32;

pub type USBDriverMessage = UInt8;

pub type USBDValidateHWProcPtr = ::core::option::Option<unsafe extern "C" fn(USBDeviceRef, USBDeviceDescriptorPtr) -> OSStatus>;

pub type USBDInitializeDeviceProcPtr = ::core::option::Option<unsafe extern "C" fn(USBDeviceRef, USBDeviceDescriptorPtr, UInt32) -> OSStatus>;

pub type USBDInitializeInterfaceProcPtr = ::core::option::Option<unsafe extern "C" fn(UInt32, USBInterfaceDescriptorPtr, USBDeviceDescriptorPtr, USBInterfaceRef) -> OSStatus>;

pub type USBDFinalizeProcPtr = ::core::option::Option<unsafe extern "C" fn(USBDeviceRef, USBDeviceDescriptorPtr) -> OSStatus>;

pub type USBDDriverNotifyProcPtr = ::core::option::Option<unsafe extern "C" fn(USBDriverNotification, *mut c_void, UInt32) -> OSStatus>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct USBClassDriverPluginDispatchTable {
    pub pluginVersion: UInt32,
    pub validateHWProc: USBDValidateHWProcPtr,
    pub initializeDeviceProc: USBDInitializeDeviceProcPtr,
    pub initializeInterfaceProc: USBDInitializeInterfaceProcPtr,
    pub finalizeProc: USBDFinalizeProcPtr,
    pub notificationProc: USBDDriverNotifyProcPtr,
}
impl Default for USBClassDriverPluginDispatchTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBClassDriverPluginDispatchTable>() == 24);

pub type USBNotificationType = UInt8;

pub type USBDeviceNotificationParameterBlockPtr = *mut USBDeviceNotificationParameterBlock;

pub type USBDeviceNotificationCallbackProcPtr = ::core::option::Option<unsafe extern "C" fn(USBDeviceNotificationParameterBlockPtr)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct USBDeviceNotificationParameterBlock {
    pub pbLength: UInt16,
    pub pbVersion: UInt16,
    pub usbDeviceNotification: USBNotificationType,
    pub reserved1: UInt8,
    pub usbDeviceRef: USBDeviceRef,
    pub usbClass: UInt16,
    pub usbSubClass: UInt16,
    pub usbProtocol: UInt16,
    pub usbVendor: UInt16,
    pub usbProduct: UInt16,
    pub result: OSStatus,
    pub token: UInt32,
    pub callback: USBDeviceNotificationCallbackProcPtr,
    pub refcon: UInt32,
}
impl Default for USBDeviceNotificationParameterBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<USBDeviceNotificationParameterBlock>() == 36);

pub type USBDriverNotificationCallbackPtr = ProcPtr;

pub type TextToUnicodeInfo = *mut OpaqueTextToUnicodeInfo;

pub type UnicodeToTextInfo = *mut OpaqueUnicodeToTextInfo;

pub type UnicodeToTextRunInfo = *mut OpaqueUnicodeToTextRunInfo;

pub type ConstTextToUnicodeInfo = *mut OpaqueTextToUnicodeInfo;

pub type ConstUnicodeToTextInfo = *mut OpaqueUnicodeToTextInfo;

pub type UnicodeMapVersion = SInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnicodeMapping {
    pub unicodeEncoding: TextEncoding,
    pub otherEncoding: TextEncoding,
    pub mappingVersion: UnicodeMapVersion,
}
impl Default for UnicodeMapping {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UnicodeMapping>() == 12);

pub type UnicodeMappingPtr = *mut UnicodeMapping;

pub type ConstUnicodeMappingPtr = *const UnicodeMapping;

pub type UnicodeToTextFallbackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut UniChar, ByteCount, *mut ByteCount, TextPtr, ByteCount, *mut ByteCount, LogicalAddress, ConstUnicodeMappingPtr) -> OSStatus>;

/// Unicode utilities (Mac OS 9; UnicodeUtilitiesLib on PowerPC): key translation, collation and text breaks.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UCKeyboardTypeHeader {
    pub keyboardTypeFirst: UInt32,
    pub keyboardTypeLast: UInt32,
    pub keyModifiersToTableNumOffset: ByteOffset,
    pub keyToCharTableIndexOffset: ByteOffset,
    pub keyStateRecordsIndexOffset: ByteOffset,
    pub keyStateTerminatorsOffset: ByteOffset,
    pub keySequenceDataIndexOffset: ByteOffset,
}
impl Default for UCKeyboardTypeHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UCKeyboardTypeHeader>() == 28);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UCKeyboardLayout {
    pub keyLayoutHeaderFormat: UInt16,
    pub keyLayoutDataVersion: UInt16,
    pub keyLayoutFeatureInfoOffset: ByteOffset,
    pub keyboardTypeCount: ItemCount,
    pub keyboardTypeList: [UCKeyboardTypeHeader; 1],
}
impl Default for UCKeyboardLayout {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UCKeyboardLayout>() == 40);

pub type UCCollateOptions = UInt32;

pub type UCCollationValue = UInt32;

pub type CollatorRef = *mut OpaqueCollatorRef;

pub type UCTextBreakType = UInt32;

pub type UCTextBreakOptions = UInt32;

pub type TextBreakLocatorRef = *mut OpaqueTextBreakLocatorRef;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VDParamBlock {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub csParam: Ptr,
}
impl Default for VDParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDParamBlockPtr = *mut VDParamBlock;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VDEntryRecord {
    pub csTable: Ptr,
    pub csStart: INTEGER,
    pub csCount: INTEGER,
}
impl Default for VDEntryRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDEntRecPtr = *mut VDEntryRecord;

/// The parameter block of SetEntries, GetEntries and DirectSetEntries
/// in Designing PCI Cards and Drivers. In that book, VDEntryRecord has
/// only csTable. This header keeps the Inside Macintosh V form of
/// VDEntryRecord, which has the same fields as VDSetEntryRecord.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VDSetEntryRecord {
    pub csTable: *mut ColorSpec,
    pub csStart: INTEGER,
    pub csCount: INTEGER,
}
impl Default for VDSetEntryRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDSetEntryPtr = *mut VDSetEntryRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VDGammaRecord {
    pub csGTable: Ptr,
}
impl Default for VDGammaRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDGamRecPtr = *mut VDGammaRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VDPgInfo {
    pub csMode: INTEGER,
    pub csData: LONGINT,
    pub csPage: INTEGER,
    pub csBaseAddr: Ptr,
}
impl Default for VDPgInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDPgInfoPtr = *mut VDPgInfo;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VDFlagRec {
    pub flag: SignedByte,
    pub _align: [u16; 0],
}
impl Default for VDFlagRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDFlagPtr = *mut VDFlagRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VDDefModeRec {
    pub spID: SignedByte,
    pub _align: [u16; 0],
}
impl Default for VDDefModeRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VDDefModePtr = *mut VDDefModeRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VBLTask {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub vblAddr: ProcPtr,
    pub vblCount: INTEGER,
    pub vblPhase: INTEGER,
}
impl Default for VBLTask {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<VBLTask>() == 14);

pub type VBLTaskPtr = *mut VBLTask;

pub type InterruptServiceId = u32;

pub type InterruptServiceType = ResType;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HardwareCursorDescriptorRec {
    pub majorVersion: UInt16,
    pub minorVersion: UInt16,
    pub height: UInt32,
    pub width: UInt32,
    pub bitDepth: UInt32,
    pub maskBitDepth: UInt32,
    pub numColors: UInt32,
    pub colorEncodings: *mut UInt32,
    pub flags: UInt32,
    pub supportedSpecialEncodings: UInt32,
    pub specialEncodings: [UInt32; 16],
}
impl Default for HardwareCursorDescriptorRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type HardwareCursorDescriptorPtr = *mut HardwareCursorDescriptorRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HardwareCursorInfoRec {
    pub majorVersion: UInt16,
    pub minorVersion: UInt16,
    pub cursorHeight: UInt32,
    pub cursorWidth: UInt32,
    pub colorMap: CTabPtr,
    pub hardwareCursor: Ptr,
    pub reserved: [UInt32; 6],
}
impl Default for HardwareCursorInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type HardwareCursorInfoPtr = *mut HardwareCursorInfoRec;

pub type WindowPtr = GrafPtr;

pub type CWindowPtr = CGrafPtr;

pub type ControlPtr = *mut ControlRecord;

pub type ControlHandle = *mut ControlPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct WindowRecord {
    pub port: GrafPort,
    pub windowKind: INTEGER,
    pub visible: Boolean,
    pub hilited: Boolean,
    pub goAwayFlag: Boolean,
    pub spareFlag: Boolean,
    pub strucRgn: RgnHandle,
    pub contRgn: RgnHandle,
    pub updateRgn: RgnHandle,
    pub windowDefProc: Handle,
    pub dataHandle: Handle,
    pub titleHandle: StringHandle,
    pub titleWidth: INTEGER,
    pub controlList: ControlHandle,
    pub nextWindow: *mut WindowRecord,
    pub windowPic: PicHandle,
    pub refCon: LONGINT,
}
impl Default for WindowRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WindowRecord>() == 156);

pub type WindowPeek = *mut WindowRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WStateData {
    pub userState: Rect,
    pub stdState: Rect,
}
impl Default for WStateData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WStateData>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct AuxWinRec {
    pub awNext: AuxWinHandle,
    pub awOwner: WindowPtr,
    pub awCTable: CTabHandle,
    pub dialogCItem: Handle,
    pub awFlags: LONGINT,
    pub awReserved: CTabHandle,
    pub awRefCon: LONGINT,
}
impl Default for AuxWinRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AuxWinRec>() == 28);

pub type AuxWinPtr = *mut AuxWinRec;

pub type AuxWinHandle = *mut AuxWinPtr;

pub type WindowDefUPP = UniversalProcPtr;
/// How a `WindowDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppWindowDefProcInfo: ProcInfoType = 0x00003BB0;
/// What the Toolbox takes for a `WindowDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewWindowDefUPP(userRoutine: WindowDefProcPtr) -> WindowDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<WindowDefProcPtr, WindowDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<WindowDefProcPtr, ProcPtr>(userRoutine), uppWindowDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeWindowDefUPP(userUPP: WindowDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type WindowRef = WindowPtr;

pub type WindowRegionCode = UInt16;

pub type WindowClass = UInt32;

pub type WindowAttributes = UInt32;

pub type WindowPositionMethod = UInt32;

pub type WindowTransitionEffect = UInt32;

pub type WindowTransitionAction = UInt32;

pub type WindowPaintProcOptions = UInt32;

pub type WindowDefPartCode = SInt16;

pub type PropertyCreator = OSType;

pub type PropertyTag = OSType;

pub type BLASParamErrorProc = ::core::option::Option<unsafe extern "C" fn(*const c_char, *const c_char, *const i32, *const i32)>;

pub type vDSP_Stride = i32;

pub type vDSP_Length = u32;

pub type FFTSetup = *mut OpaqueFFTSetup;

pub type FFTDirection = SInt32;

pub type FFTRadix = SInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DSPComplex {
    pub real: f32,
    pub imag: f32,
}
impl Default for DSPComplex {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DSPComplex>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DSPSplitComplex {
    pub realp: *mut f32,
    pub imagp: *mut f32,
}
impl Default for DSPSplitComplex {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DSPSplitComplex>() == 8);

pub type ATSUCustomAllocFuncProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, ByteCount) -> *mut c_void>;

pub type ATSUCustomAllocFuncUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, ByteCount) -> *mut c_void>;

pub type ATSUCustomFreeFuncProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>;

pub type ATSUCustomFreeFuncUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>;

pub type ATSUCustomGrowFuncProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void, ByteCount, ByteCount) -> *mut c_void>;

pub type ATSUCustomGrowFuncUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void, ByteCount, ByteCount) -> *mut c_void>;

pub type ATSCubicMoveToUPP = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSCubicMoveToUPP(userRoutine: ATSCubicMoveToProcPtr) -> ATSCubicMoveToUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSCubicMoveToUPP(userUPP: ATSCubicMoveToUPP) { let _ = userUPP; }

pub type ATSCubicLineToUPP = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSCubicLineToUPP(userRoutine: ATSCubicLineToProcPtr) -> ATSCubicLineToUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSCubicLineToUPP(userUPP: ATSCubicLineToUPP) { let _ = userUPP; }

pub type ATSCubicCurveToUPP = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *const Float32Point, *const Float32Point, *mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSCubicCurveToUPP(userRoutine: ATSCubicCurveToProcPtr) -> ATSCubicCurveToUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSCubicCurveToUPP(userUPP: ATSCubicCurveToUPP) { let _ = userUPP; }

pub type ATSCubicClosePathUPP = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSCubicClosePathUPP(userRoutine: ATSCubicClosePathProcPtr) -> ATSCubicClosePathUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSCubicClosePathUPP(userUPP: ATSCubicClosePathUPP) { let _ = userUPP; }

pub type ATSQuadraticNewPathUPP = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSQuadraticNewPathUPP(userRoutine: ATSQuadraticNewPathProcPtr) -> ATSQuadraticNewPathUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSQuadraticNewPathUPP(userUPP: ATSQuadraticNewPathUPP) { let _ = userUPP; }

pub type ATSQuadraticLineUPP = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *const Float32Point, *mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSQuadraticLineUPP(userRoutine: ATSQuadraticLineProcPtr) -> ATSQuadraticLineUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSQuadraticLineUPP(userUPP: ATSQuadraticLineUPP) { let _ = userUPP; }

pub type ATSQuadraticCurveUPP = ::core::option::Option<unsafe extern "pascal" fn(*const Float32Point, *const Float32Point, *const Float32Point, *mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSQuadraticCurveUPP(userRoutine: ATSQuadraticCurveProcPtr) -> ATSQuadraticCurveUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSQuadraticCurveUPP(userUPP: ATSQuadraticCurveUPP) { let _ = userUPP; }

pub type ATSQuadraticClosePathUPP = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> OSStatus>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewATSQuadraticClosePathUPP(userRoutine: ATSQuadraticClosePathProcPtr) -> ATSQuadraticClosePathUPP { userRoutine }
#[inline]
pub unsafe fn DisposeATSQuadraticClosePathUPP(userUPP: ATSQuadraticClosePathUPP) { let _ = userUPP; }

pub type AVLCompareItemsUPP = UniversalProcPtr;
/// How a `AVLCompareItemsProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAVLCompareItemsProcInfo: ProcInfoType = 0x00002FF0;
/// What the Toolbox takes for a `AVLCompareItemsProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAVLCompareItemsUPP(userRoutine: AVLCompareItemsProcPtr) -> AVLCompareItemsUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AVLCompareItemsProcPtr, AVLCompareItemsUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AVLCompareItemsProcPtr, ProcPtr>(userRoutine), uppAVLCompareItemsProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAVLCompareItemsUPP(userUPP: AVLCompareItemsUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AVLItemSizeUPP = UniversalProcPtr;
/// How a `AVLItemSizeProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAVLItemSizeProcInfo: ProcInfoType = 0x000003F0;
/// What the Toolbox takes for a `AVLItemSizeProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAVLItemSizeUPP(userRoutine: AVLItemSizeProcPtr) -> AVLItemSizeUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AVLItemSizeProcPtr, AVLItemSizeUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AVLItemSizeProcPtr, ProcPtr>(userRoutine), uppAVLItemSizeProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAVLItemSizeUPP(userUPP: AVLItemSizeUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AVLDisposeItemUPP = UniversalProcPtr;
/// How a `AVLDisposeItemProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAVLDisposeItemProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `AVLDisposeItemProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAVLDisposeItemUPP(userRoutine: AVLDisposeItemProcPtr) -> AVLDisposeItemUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AVLDisposeItemProcPtr, AVLDisposeItemUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AVLDisposeItemProcPtr, ProcPtr>(userRoutine), uppAVLDisposeItemProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAVLDisposeItemUPP(userUPP: AVLDisposeItemUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AVLWalkUPP = UniversalProcPtr;
/// How a `AVLWalkProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAVLWalkProcInfo: ProcInfoType = 0x000FEBE0;
/// What the Toolbox takes for a `AVLWalkProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAVLWalkUPP(userRoutine: AVLWalkProcPtr) -> AVLWalkUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AVLWalkProcPtr, AVLWalkUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AVLWalkProcPtr, ProcPtr>(userRoutine), uppAVLWalkProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAVLWalkUPP(userUPP: AVLWalkUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ResultProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut hostInfo, *mut c_char)>;

pub type ResultProc2ProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut returnRec, *mut c_char)>;

pub type EnumResultProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut cacheEntryRecord, *mut c_char)>;

pub type FolderManagerNotificationUPP = UniversalProcPtr;
/// How a `FolderManagerNotificationProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFolderManagerNotificationProcInfo: ProcInfoType = 0x00000FF0;
/// What the Toolbox takes for a `FolderManagerNotificationProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFolderManagerNotificationUPP(userRoutine: FolderManagerNotificationProcPtr) -> FolderManagerNotificationUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FolderManagerNotificationProcPtr, FolderManagerNotificationUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FolderManagerNotificationProcPtr, ProcPtr>(userRoutine), uppFolderManagerNotificationProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFolderManagerNotificationUPP(userUPP: FolderManagerNotificationUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MenuTitleDrawingUPP = UniversalProcPtr;
/// How a `MenuTitleDrawingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMenuTitleDrawingProcInfo: ProcInfoType = 0x000036C0;
/// What the Toolbox takes for a `MenuTitleDrawingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMenuTitleDrawingUPP(userRoutine: MenuTitleDrawingProcPtr) -> MenuTitleDrawingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MenuTitleDrawingProcPtr, MenuTitleDrawingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MenuTitleDrawingProcPtr, ProcPtr>(userRoutine), uppMenuTitleDrawingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMenuTitleDrawingUPP(userUPP: MenuTitleDrawingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MenuItemDrawingUPP = UniversalProcPtr;
/// How a `MenuItemDrawingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMenuItemDrawingProcInfo: ProcInfoType = 0x000036C0;
/// What the Toolbox takes for a `MenuItemDrawingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMenuItemDrawingUPP(userRoutine: MenuItemDrawingProcPtr) -> MenuItemDrawingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MenuItemDrawingProcPtr, MenuItemDrawingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MenuItemDrawingProcPtr, ProcPtr>(userRoutine), uppMenuItemDrawingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMenuItemDrawingUPP(userUPP: MenuItemDrawingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ThemeTabTitleDrawUPP = UniversalProcPtr;
/// How a `ThemeTabTitleDrawProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppThemeTabTitleDrawProcInfo: ProcInfoType = 0x00036AC0;
/// What the Toolbox takes for a `ThemeTabTitleDrawProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewThemeTabTitleDrawUPP(userRoutine: ThemeTabTitleDrawProcPtr) -> ThemeTabTitleDrawUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ThemeTabTitleDrawProcPtr, ThemeTabTitleDrawUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ThemeTabTitleDrawProcPtr, ProcPtr>(userRoutine), uppThemeTabTitleDrawProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeThemeTabTitleDrawUPP(userUPP: ThemeTabTitleDrawUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ThemeEraseUPP = UniversalProcPtr;
/// How a `ThemeEraseProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppThemeEraseProcInfo: ProcInfoType = 0x00001BC0;
/// What the Toolbox takes for a `ThemeEraseProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewThemeEraseUPP(userRoutine: ThemeEraseProcPtr) -> ThemeEraseUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ThemeEraseProcPtr, ThemeEraseUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ThemeEraseProcPtr, ProcPtr>(userRoutine), uppThemeEraseProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeThemeEraseUPP(userUPP: ThemeEraseUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ThemeButtonDrawUPP = UniversalProcPtr;
/// How a `ThemeButtonDrawProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppThemeButtonDrawProcInfo: ProcInfoType = 0x0001BEC0;
/// What the Toolbox takes for a `ThemeButtonDrawProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewThemeButtonDrawUPP(userRoutine: ThemeButtonDrawProcPtr) -> ThemeButtonDrawUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ThemeButtonDrawProcPtr, ThemeButtonDrawUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ThemeButtonDrawProcPtr, ProcPtr>(userRoutine), uppThemeButtonDrawProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeThemeButtonDrawUPP(userUPP: ThemeButtonDrawUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type WindowTitleDrawingUPP = UniversalProcPtr;
/// How a `WindowTitleDrawingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppWindowTitleDrawingProcInfo: ProcInfoType = 0x000036C0;
/// What the Toolbox takes for a `WindowTitleDrawingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewWindowTitleDrawingUPP(userRoutine: WindowTitleDrawingProcPtr) -> WindowTitleDrawingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<WindowTitleDrawingProcPtr, WindowTitleDrawingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<WindowTitleDrawingProcPtr, ProcPtr>(userRoutine), uppWindowTitleDrawingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeWindowTitleDrawingUPP(userUPP: WindowTitleDrawingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ThemeIteratorUPP = UniversalProcPtr;
/// How a `ThemeIteratorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppThemeIteratorProcInfo: ProcInfoType = 0x00003ED0;
/// What the Toolbox takes for a `ThemeIteratorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewThemeIteratorUPP(userRoutine: ThemeIteratorProcPtr) -> ThemeIteratorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ThemeIteratorProcPtr, ThemeIteratorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ThemeIteratorProcPtr, ProcPtr>(userRoutine), uppThemeIteratorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeThemeIteratorUPP(userUPP: ThemeIteratorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type WindowPaintUPP = UniversalProcPtr;
/// How a `WindowPaintProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppWindowPaintProcInfo: ProcInfoType = 0x0003FFF0;
/// What the Toolbox takes for a `WindowPaintProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewWindowPaintUPP(userRoutine: WindowPaintProcPtr) -> WindowPaintUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<WindowPaintProcPtr, WindowPaintUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<WindowPaintProcPtr, ProcPtr>(userRoutine), uppWindowPaintProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeWindowPaintUPP(userUPP: WindowPaintUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AEEventHandlerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const AppleEvent, *mut AppleEvent, i32) -> OSErr>;

pub type AECoercePtrProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DescType, Ptr, Size, DescType, i32, *mut AEDesc) -> OSErr>;

pub type AECoerceDescProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut AEDesc, DescType, i32, *mut AEDesc) -> OSErr>;

pub type CoachReplyUPP = UniversalProcPtr;
/// How a `CoachReplyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCoachReplyProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `CoachReplyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCoachReplyUPP(userRoutine: CoachReplyProcPtr) -> CoachReplyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CoachReplyProcPtr, CoachReplyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CoachReplyProcPtr, ProcPtr>(userRoutine), uppCoachReplyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCoachReplyUPP(userUPP: CoachReplyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ContextReplyUPP = UniversalProcPtr;
/// How a `ContextReplyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppContextReplyProcInfo: ProcInfoType = 0x0000FFE0;
/// What the Toolbox takes for a `ContextReplyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewContextReplyUPP(userRoutine: ContextReplyProcPtr) -> ContextReplyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ContextReplyProcPtr, ContextReplyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ContextReplyProcPtr, ProcPtr>(userRoutine), uppContextReplyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeContextReplyUPP(userUPP: ContextReplyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMProfileAccessUPP = UniversalProcPtr;
/// How a `CMProfileAccessProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMProfileAccessProcInfo: ProcInfoType = 0x0000FFE0;
/// What the Toolbox takes for a `CMProfileAccessProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMProfileAccessUPP(userRoutine: CMProfileAccessProcPtr) -> CMProfileAccessUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMProfileAccessProcPtr, CMProfileAccessUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMProfileAccessProcPtr, ProcPtr>(userRoutine), uppCMProfileAccessProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMProfileAccessUPP(userUPP: CMProfileAccessUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMProfileIterateUPP = UniversalProcPtr;
/// How a `CMProfileIterateProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMProfileIterateProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `CMProfileIterateProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMProfileIterateUPP(userRoutine: CMProfileIterateProcPtr) -> CMProfileIterateUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMProfileIterateProcPtr, CMProfileIterateUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMProfileIterateProcPtr, ProcPtr>(userRoutine), uppCMProfileIterateProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMProfileIterateUPP(userUPP: CMProfileIterateUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMFlattenUPP = UniversalProcPtr;
/// How a `CMFlattenProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMFlattenProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `CMFlattenProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMFlattenUPP(userRoutine: CMFlattenProcPtr) -> CMFlattenUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMFlattenProcPtr, CMFlattenUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMFlattenProcPtr, ProcPtr>(userRoutine), uppCMFlattenProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMFlattenUPP(userUPP: CMFlattenUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMBitmapCallBackUPP = UniversalProcPtr;
/// How a `CMBitmapCallBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMBitmapCallBackProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `CMBitmapCallBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMBitmapCallBackUPP(userRoutine: CMBitmapCallBackProcPtr) -> CMBitmapCallBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMBitmapCallBackProcPtr, CMBitmapCallBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMBitmapCallBackProcPtr, ProcPtr>(userRoutine), uppCMBitmapCallBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMBitmapCallBackUPP(userUPP: CMBitmapCallBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMProfileFilterUPP = UniversalProcPtr;
/// How a `CMProfileFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMProfileFilterProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `CMProfileFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMProfileFilterUPP(userRoutine: CMProfileFilterProcPtr) -> CMProfileFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMProfileFilterProcPtr, CMProfileFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMProfileFilterProcPtr, ProcPtr>(userRoutine), uppCMProfileFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMProfileFilterUPP(userUPP: CMProfileFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMConcatCallBackUPP = UniversalProcPtr;
/// How a `CMConcatCallBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMConcatCallBackProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `CMConcatCallBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMConcatCallBackUPP(userRoutine: CMConcatCallBackProcPtr) -> CMConcatCallBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMConcatCallBackProcPtr, CMConcatCallBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMConcatCallBackProcPtr, ProcPtr>(userRoutine), uppCMConcatCallBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMConcatCallBackUPP(userUPP: CMConcatCallBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CMMIterateUPP = UniversalProcPtr;
/// How a `CMMIterateProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCMMIterateProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `CMMIterateProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCMMIterateUPP(userRoutine: CMMIterateProcPtr) -> CMMIterateUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CMMIterateProcPtr, CMMIterateUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CMMIterateProcPtr, ProcPtr>(userRoutine), uppCMMIterateProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCMMIterateUPP(userUPP: CMMIterateUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DeviceLoopDrawingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, INTEGER, GDHandle, LONGINT)>;

pub type CustomXFerUPP = UniversalProcPtr;
/// How a `CustomXFerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCustomXFerProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `CustomXFerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCustomXFerUPP(userRoutine: CustomXFerProcPtr) -> CustomXFerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CustomXFerProcPtr, CustomXFerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CustomXFerProcPtr, ProcPtr>(userRoutine), uppCustomXFerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCustomXFerUPP(userUPP: CustomXFerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NameFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut EntityName) -> INTEGER>;

pub type ZoneFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ConstStr32Param) -> INTEGER>;

pub type CollectionFlattenUPP = UniversalProcPtr;
/// How a `CollectionFlattenProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCollectionFlattenProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `CollectionFlattenProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCollectionFlattenUPP(userRoutine: CollectionFlattenProcPtr) -> CollectionFlattenUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CollectionFlattenProcPtr, CollectionFlattenUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CollectionFlattenProcPtr, ProcPtr>(userRoutine), uppCollectionFlattenProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCollectionFlattenUPP(userUPP: CollectionFlattenUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CollectionExceptionUPP = UniversalProcPtr;
/// How a `CollectionExceptionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCollectionExceptionProcInfo: ProcInfoType = 0x000002E0;
/// What the Toolbox takes for a `CollectionExceptionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCollectionExceptionUPP(userRoutine: CollectionExceptionProcPtr) -> CollectionExceptionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CollectionExceptionProcPtr, CollectionExceptionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CollectionExceptionProcPtr, ProcPtr>(userRoutine), uppCollectionExceptionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCollectionExceptionUPP(userUPP: CollectionExceptionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ColorChangedUPP = UniversalProcPtr;
/// How a `ColorChangedProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppColorChangedProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `ColorChangedProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewColorChangedUPP(userRoutine: ColorChangedProcPtr) -> ColorChangedUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ColorChangedProcPtr, ColorChangedUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ColorChangedProcPtr, ProcPtr>(userRoutine), uppColorChangedProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeColorChangedUPP(userUPP: ColorChangedUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NColorChangedUPP = UniversalProcPtr;
/// How a `NColorChangedProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNColorChangedProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `NColorChangedProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNColorChangedUPP(userRoutine: NColorChangedProcPtr) -> NColorChangedUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NColorChangedProcPtr, NColorChangedUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NColorChangedProcPtr, ProcPtr>(userRoutine), uppNColorChangedProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNColorChangedUPP(userUPP: NColorChangedUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type UserEventUPP = UniversalProcPtr;
/// How a `UserEventProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppUserEventProcInfo: ProcInfoType = 0x000000D0;
/// What the Toolbox takes for a `UserEventProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewUserEventUPP(userRoutine: UserEventProcPtr) -> UserEventUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<UserEventProcPtr, UserEventUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<UserEventProcPtr, ProcPtr>(userRoutine), uppUserEventProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeUserEventUPP(userUPP: UserEventUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ComponentRoutineUPP = UniversalProcPtr;
/// How a `ComponentRoutineProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppComponentRoutineProcInfo: ProcInfoType = 0x000003F0;
/// What the Toolbox takes for a `ComponentRoutineProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewComponentRoutineUPP(userRoutine: ComponentRoutineProcPtr) -> ComponentRoutineUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ComponentRoutineProcPtr, ComponentRoutineUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ComponentRoutineProcPtr, ProcPtr>(userRoutine), uppComponentRoutineProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeComponentRoutineUPP(userUPP: ComponentRoutineUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type GetMissingComponentResourceUPP = UniversalProcPtr;
/// How a `GetMissingComponentResourceProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGetMissingComponentResourceProcInfo: ProcInfoType = 0x0000FBE0;
/// What the Toolbox takes for a `GetMissingComponentResourceProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGetMissingComponentResourceUPP(userRoutine: GetMissingComponentResourceProcPtr) -> GetMissingComponentResourceUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GetMissingComponentResourceProcPtr, GetMissingComponentResourceUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GetMissingComponentResourceProcPtr, ProcPtr>(userRoutine), uppGetMissingComponentResourceProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGetMissingComponentResourceUPP(userUPP: GetMissingComponentResourceUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ComponentMPWorkFunctionUPP = UniversalProcPtr;
/// How a `ComponentMPWorkFunctionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppComponentMPWorkFunctionProcInfo: ProcInfoType = 0x000003F0;
/// What the Toolbox takes for a `ComponentMPWorkFunctionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewComponentMPWorkFunctionUPP(userRoutine: ComponentMPWorkFunctionProcPtr) -> ComponentMPWorkFunctionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ComponentMPWorkFunctionProcPtr, ComponentMPWorkFunctionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ComponentMPWorkFunctionProcPtr, ProcPtr>(userRoutine), uppComponentMPWorkFunctionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeComponentMPWorkFunctionUPP(userUPP: ComponentMPWorkFunctionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ConnectionToolDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ConnHandle, INTEGER, i32, i32, i32) -> i32>;

pub type ConnectionSearchCallBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ConnHandle, Ptr, i32)>;

pub type ConnectionCompletionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ConnHandle)>;

pub type ConnectionChooseIdleProcPtr = ::core::option::Option<unsafe extern "pascal" fn()>;

pub type ControlActionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(ControlHandle, i16)>;

pub type ControlDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, ControlHandle, INTEGER, LONGINT) -> LONGINT>;

pub type ControlColorUPP = UniversalProcPtr;
/// How a `ControlColorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlColorProcInfo: ProcInfoType = 0x00001AF0;
/// What the Toolbox takes for a `ControlColorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlColorUPP(userRoutine: ControlColorProcPtr) -> ControlColorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlColorProcPtr, ControlColorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlColorProcPtr, ProcPtr>(userRoutine), uppControlColorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlColorUPP(userUPP: ControlColorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlKeyFilterUPP = UniversalProcPtr;
/// How a `ControlKeyFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlKeyFilterProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `ControlKeyFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlKeyFilterUPP(userRoutine: ControlKeyFilterProcPtr) -> ControlKeyFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlKeyFilterProcPtr, ControlKeyFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlKeyFilterProcPtr, ProcPtr>(userRoutine), uppControlKeyFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlKeyFilterUPP(userUPP: ControlKeyFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneDrawUPP = UniversalProcPtr;
/// How a `ControlUserPaneDrawProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneDrawProcInfo: ProcInfoType = 0x000002C0;
/// What the Toolbox takes for a `ControlUserPaneDrawProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneDrawUPP(userRoutine: ControlUserPaneDrawProcPtr) -> ControlUserPaneDrawUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneDrawProcPtr, ControlUserPaneDrawUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneDrawProcPtr, ProcPtr>(userRoutine), uppControlUserPaneDrawProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneDrawUPP(userUPP: ControlUserPaneDrawUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneHitTestUPP = UniversalProcPtr;
/// How a `ControlUserPaneHitTestProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneHitTestProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `ControlUserPaneHitTestProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneHitTestUPP(userRoutine: ControlUserPaneHitTestProcPtr) -> ControlUserPaneHitTestUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneHitTestProcPtr, ControlUserPaneHitTestUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneHitTestProcPtr, ProcPtr>(userRoutine), uppControlUserPaneHitTestProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneHitTestUPP(userUPP: ControlUserPaneHitTestUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneTrackingUPP = UniversalProcPtr;
/// How a `ControlUserPaneTrackingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneTrackingProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `ControlUserPaneTrackingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneTrackingUPP(userRoutine: ControlUserPaneTrackingProcPtr) -> ControlUserPaneTrackingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneTrackingProcPtr, ControlUserPaneTrackingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneTrackingProcPtr, ProcPtr>(userRoutine), uppControlUserPaneTrackingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneTrackingUPP(userUPP: ControlUserPaneTrackingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneIdleUPP = UniversalProcPtr;
/// How a `ControlUserPaneIdleProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneIdleProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `ControlUserPaneIdleProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneIdleUPP(userRoutine: ControlUserPaneIdleProcPtr) -> ControlUserPaneIdleUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneIdleProcPtr, ControlUserPaneIdleUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneIdleProcPtr, ProcPtr>(userRoutine), uppControlUserPaneIdleProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneIdleUPP(userUPP: ControlUserPaneIdleUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneKeyDownUPP = UniversalProcPtr;
/// How a `ControlUserPaneKeyDownProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneKeyDownProcInfo: ProcInfoType = 0x00002AE0;
/// What the Toolbox takes for a `ControlUserPaneKeyDownProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneKeyDownUPP(userRoutine: ControlUserPaneKeyDownProcPtr) -> ControlUserPaneKeyDownUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneKeyDownProcPtr, ControlUserPaneKeyDownUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneKeyDownProcPtr, ProcPtr>(userRoutine), uppControlUserPaneKeyDownProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneKeyDownUPP(userUPP: ControlUserPaneKeyDownUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneActivateUPP = UniversalProcPtr;
/// How a `ControlUserPaneActivateProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneActivateProcInfo: ProcInfoType = 0x000001C0;
/// What the Toolbox takes for a `ControlUserPaneActivateProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneActivateUPP(userRoutine: ControlUserPaneActivateProcPtr) -> ControlUserPaneActivateUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneActivateProcPtr, ControlUserPaneActivateUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneActivateProcPtr, ProcPtr>(userRoutine), uppControlUserPaneActivateProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneActivateUPP(userUPP: ControlUserPaneActivateUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlUserPaneFocusUPP = UniversalProcPtr;
/// How a `ControlUserPaneFocusProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlUserPaneFocusProcInfo: ProcInfoType = 0x000002E0;
/// What the Toolbox takes for a `ControlUserPaneFocusProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlUserPaneFocusUPP(userRoutine: ControlUserPaneFocusProcPtr) -> ControlUserPaneFocusUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlUserPaneFocusProcPtr, ControlUserPaneFocusUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlUserPaneFocusProcPtr, ProcPtr>(userRoutine), uppControlUserPaneFocusProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlUserPaneFocusUPP(userUPP: ControlUserPaneFocusUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ControlStripModuleUPP = UniversalProcPtr;
/// How a `ControlStripModuleProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppControlStripModuleProcInfo: ProcInfoType = 0x00003FF0;
/// What the Toolbox takes for a `ControlStripModuleProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewControlStripModuleUPP(userRoutine: ControlStripModuleProcPtr) -> ControlStripModuleUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ControlStripModuleProcPtr, ControlStripModuleUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ControlStripModuleProcPtr, ProcPtr>(userRoutine), uppControlStripModuleProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeControlStripModuleUPP(userUPP: ControlStripModuleUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DebugComponentCallbackUPP = UniversalProcPtr;
/// How a `DebugComponentCallbackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDebugComponentCallbackProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `DebugComponentCallbackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDebugComponentCallbackUPP(userRoutine: DebugComponentCallbackProcPtr) -> DebugComponentCallbackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DebugComponentCallbackProcPtr, DebugComponentCallbackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DebugComponentCallbackProcPtr, ProcPtr>(userRoutine), uppDebugComponentCallbackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDebugComponentCallbackUPP(userUPP: DebugComponentCallbackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DebugAssertOutputHandlerUPP = UniversalProcPtr;
/// How a `DebugAssertOutputHandlerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDebugAssertOutputHandlerProcInfo: ProcInfoType = 0x00FFFFC0;
/// What the Toolbox takes for a `DebugAssertOutputHandlerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDebugAssertOutputHandlerUPP(userRoutine: DebugAssertOutputHandlerProcPtr) -> DebugAssertOutputHandlerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DebugAssertOutputHandlerProcPtr, DebugAssertOutputHandlerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DebugAssertOutputHandlerProcPtr, ProcPtr>(userRoutine), uppDebugAssertOutputHandlerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDebugAssertOutputHandlerUPP(userUPP: DebugAssertOutputHandlerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DriverProcPtr = ProcPtr;

pub type SoundProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER)>;

pub type ModalFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, *mut EventRecord, *mut INTEGER) -> Boolean>;

pub type ModalFilterYDProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, *mut EventRecord, *mut INTEGER, *mut c_void) -> Boolean>;

pub type UserItemProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, INTEGER)>;

pub type DCMProgressFilterUPP = UniversalProcPtr;
/// How a `DCMProgressFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDCMProgressFilterProcInfo: ProcInfoType = 0x00000E50;
/// What the Toolbox takes for a `DCMProgressFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDCMProgressFilterUPP(userRoutine: DCMProgressFilterProcPtr) -> DCMProgressFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DCMProgressFilterProcPtr, DCMProgressFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DCMProgressFilterProcPtr, ProcPtr>(userRoutine), uppDCMProgressFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDCMProgressFilterUPP(userUPP: DCMProgressFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DMNotificationProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut AppleEvent)>;

pub type DMExtendedNotificationUPP = UniversalProcPtr;
/// How a `DMExtendedNotificationProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDMExtendedNotificationProcInfo: ProcInfoType = 0x00000EC0;
/// What the Toolbox takes for a `DMExtendedNotificationProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDMExtendedNotificationUPP(userRoutine: DMExtendedNotificationProcPtr) -> DMExtendedNotificationUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DMExtendedNotificationProcPtr, DMExtendedNotificationUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DMExtendedNotificationProcPtr, ProcPtr>(userRoutine), uppDMExtendedNotificationProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDMExtendedNotificationUPP(userUPP: DMExtendedNotificationUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DMComponentListIteratorUPP = UniversalProcPtr;
/// How a `DMComponentListIteratorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDMComponentListIteratorProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `DMComponentListIteratorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDMComponentListIteratorUPP(userRoutine: DMComponentListIteratorProcPtr) -> DMComponentListIteratorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DMComponentListIteratorProcPtr, DMComponentListIteratorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DMComponentListIteratorProcPtr, ProcPtr>(userRoutine), uppDMComponentListIteratorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDMComponentListIteratorUPP(userUPP: DMComponentListIteratorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DMDisplayModeListIteratorUPP = UniversalProcPtr;
/// How a `DMDisplayModeListIteratorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDMDisplayModeListIteratorProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `DMDisplayModeListIteratorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDMDisplayModeListIteratorUPP(userRoutine: DMDisplayModeListIteratorProcPtr) -> DMDisplayModeListIteratorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DMDisplayModeListIteratorProcPtr, DMDisplayModeListIteratorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DMDisplayModeListIteratorProcPtr, ProcPtr>(userRoutine), uppDMDisplayModeListIteratorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDMDisplayModeListIteratorUPP(userUPP: DMDisplayModeListIteratorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DMDisplayListIteratorUPP = UniversalProcPtr;
/// How a `DMDisplayListIteratorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDMDisplayListIteratorProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `DMDisplayListIteratorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDMDisplayListIteratorUPP(userRoutine: DMDisplayListIteratorProcPtr) -> DMDisplayListIteratorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DMDisplayListIteratorProcPtr, DMDisplayListIteratorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DMDisplayListIteratorProcPtr, ProcPtr>(userRoutine), uppDMDisplayListIteratorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDMDisplayListIteratorUPP(userUPP: DMDisplayListIteratorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DMProfileListIteratorUPP = UniversalProcPtr;
/// How a `DMProfileListIteratorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDMProfileListIteratorProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `DMProfileListIteratorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDMProfileListIteratorUPP(userRoutine: DMProfileListIteratorProcPtr) -> DMProfileListIteratorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DMProfileListIteratorProcPtr, DMProfileListIteratorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DMProfileListIteratorProcPtr, ProcPtr>(userRoutine), uppDMProfileListIteratorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDMProfileListIteratorUPP(userUPP: DMProfileListIteratorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DragTrackingHandlerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DragTrackingMessage, WindowRef, *mut c_void, DragRef) -> OSErr>;

pub type DragReceiveHandlerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(WindowRef, *mut c_void, DragRef) -> OSErr>;

pub type DragSendDataProcPtr = ::core::option::Option<unsafe extern "pascal" fn(FlavorType, *mut c_void, DragItemRef, DragRef) -> OSErr>;

pub type DragInputProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut Point, *mut INTEGER, *mut c_void, DragRef) -> OSErr>;

pub type DragDrawingProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DragRegionMessage, RgnHandle, Point, RgnHandle, Point, *mut c_void, DragRef) -> OSErr>;

pub type DSpEventUPP = ::core::option::Option<unsafe extern "C" fn(*mut EventRecord) -> Boolean>;

pub type DSpCallbackUPP = ::core::option::Option<unsafe extern "C" fn(DSpContextReference, *mut c_void) -> Boolean>;

pub type DSpBlitDoneProcProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut DSpBlitInfo)>;

pub type DSpBlitDoneProcUPP = ::core::option::Option<unsafe extern "C" fn(*mut DSpBlitInfo)>;

pub type DriverEntryPointPtrProcPtr = ::core::option::Option<unsafe extern "C" fn(AddressSpaceID, IOCommandID, IOCommandContents, IOCommandCode, IOCommandKind) -> OSErr>;

pub type DriverEntryPointPtrUPP = ::core::option::Option<unsafe extern "C" fn(AddressSpaceID, IOCommandID, IOCommandContents, IOCommandCode, IOCommandKind) -> OSErr>;

pub type SecondaryInterruptHandler2ProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> OSStatus>;

pub type SecondaryInterruptHandler2UPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> OSStatus>;

pub type InterruptHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void, UInt32) -> InterruptMemberNumber>;

pub type InterruptHandlerUPP = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void, UInt32) -> InterruptMemberNumber>;

pub type InterruptEnablerProcPtr = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void)>;

pub type InterruptEnablerUPP = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void)>;

pub type InterruptDisablerProcPtr = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void) -> InterruptSourceState>;

pub type InterruptDisablerUPP = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void) -> InterruptSourceState>;

pub type SoftwareInterruptHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>;

pub type SoftwareInterruptHandlerUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>;

pub type SecondaryInterruptHandlerProc2ProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> OSStatus>;

pub type SecondaryInterruptHandlerProc2UPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> OSStatus>;

pub type FSDCommUPP = UniversalProcPtr;
/// How a `FSDCommProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFSDCommProcInfo: ProcInfoType = 0x00000FA0;
/// What the Toolbox takes for a `FSDCommProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFSDCommUPP(userRoutine: FSDCommProcPtr) -> FSDCommUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FSDCommProcPtr, FSDCommUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FSDCommProcPtr, ProcPtr>(userRoutine), uppFSDCommProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFSDCommUPP(userUPP: FSDCommUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type HFSCIUPP = UniversalProcPtr;
/// How a `HFSCIProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppHFSCIProcInfo: ProcInfoType = 0x0000BEE0;
/// What the Toolbox takes for a `HFSCIProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewHFSCIUPP(userRoutine: HFSCIProcPtr) -> HFSCIUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<HFSCIProcPtr, HFSCIUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<HFSCIProcPtr, ProcPtr>(userRoutine), uppHFSCIProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeHFSCIUPP(userUPP: HFSCIUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DICIUPP = UniversalProcPtr;
/// How a `DICIProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDICIProcInfo: ProcInfoType = 0x00000FA0;
/// What the Toolbox takes for a `DICIProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDICIUPP(userRoutine: DICIProcPtr) -> DICIUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DICIProcPtr, DICIUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DICIProcPtr, ProcPtr>(userRoutine), uppDICIProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDICIUPP(userUPP: DICIUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type Lg2PhysUPP = UniversalProcPtr;
/// How a `Lg2PhysProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppLg2PhysProcInfo: ProcInfoType = 0x003FEFE0;
/// What the Toolbox takes for a `Lg2PhysProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewLg2PhysUPP(userRoutine: Lg2PhysProcPtr) -> Lg2PhysUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<Lg2PhysProcPtr, Lg2PhysUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<Lg2PhysProcPtr, ProcPtr>(userRoutine), uppLg2PhysProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeLg2PhysUPP(userUPP: Lg2PhysUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(FTHandle, INTEGER, i32, i32, i32) -> i32>;

pub type FileTransferReadProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut u32, Ptr, i32, INTEGER) -> OSErr>;

pub type FileTransferWriteProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut u32, Ptr, i32, INTEGER) -> OSErr>;

pub type FileTransferSendProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Ptr, i32, i32, CMChannel, CMFlags) -> i32>;

pub type FileTransferReceiveProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Ptr, i32, i32, CMChannel, *mut CMFlags) -> i32>;

pub type FileTransferEnvironsProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut ConnEnvironRec) -> OSErr>;

pub type FileTransferNotificationProcPtr = ::core::option::Option<unsafe extern "pascal" fn(FTHandle, *const FSSpec)>;

pub type FileTransferChooseIdleProcPtr = ::core::option::Option<unsafe extern "pascal" fn()>;

pub type FBCCallbackUPP = ::core::option::Option<unsafe extern "C" fn(UInt16, f32, *mut c_void) -> Boolean>;

pub type FMFontFamilyCallbackFilterUPP = UniversalProcPtr;
/// How a `FMFontFamilyCallbackFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFMFontFamilyCallbackFilterProcInfo: ProcInfoType = 0x000003B0;
/// What the Toolbox takes for a `FMFontFamilyCallbackFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFMFontFamilyCallbackFilterUPP(userRoutine: FMFontFamilyCallbackFilterProcPtr) -> FMFontFamilyCallbackFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FMFontFamilyCallbackFilterProcPtr, FMFontFamilyCallbackFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FMFontFamilyCallbackFilterProcPtr, ProcPtr>(userRoutine), uppFMFontFamilyCallbackFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFMFontFamilyCallbackFilterUPP(userUPP: FMFontFamilyCallbackFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FMFontCallbackFilterUPP = UniversalProcPtr;
/// How a `FMFontCallbackFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFMFontCallbackFilterProcInfo: ProcInfoType = 0x000003F0;
/// What the Toolbox takes for a `FMFontCallbackFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFMFontCallbackFilterUPP(userRoutine: FMFontCallbackFilterProcPtr) -> FMFontCallbackFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FMFontCallbackFilterProcPtr, FMFontCallbackFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FMFontCallbackFilterProcPtr, ProcPtr>(userRoutine), uppFMFontCallbackFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFMFontCallbackFilterUPP(userUPP: FMFontCallbackFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type gxUserErrorUPP = ::core::option::Option<unsafe extern "C" fn(gxGraphicsError, i32)>;

pub type gxUserWarningUPP = ::core::option::Option<unsafe extern "C" fn(gxGraphicsWarning, i32)>;

pub type gxUserNoticeUPP = ::core::option::Option<unsafe extern "C" fn(gxGraphicsNotice, i32)>;

pub type gxSpoolUPP = ::core::option::Option<unsafe extern "C" fn(gxSpoolCommand, *mut gxSpoolBlock) -> i32>;

pub type gxUserViewPortFilterUPP = ::core::option::Option<unsafe extern "C" fn(gxShape, gxViewPort, i32)>;

pub type gxShapeSpoolUPP = ::core::option::Option<unsafe extern "C" fn(gxShape, *mut c_void) -> OSErr>;

pub type SelectorFunctionProcPtr = ::core::option::Option<unsafe extern "pascal" fn(OSType, *mut LONGINT) -> OSErr>;

pub type HIDGetDeviceInfoUPP = ::core::option::Option<unsafe extern "C" fn(UInt32, *mut c_void, *mut UInt32) -> OSStatus>;

pub type HIDGetHIDDescriptorUPP = ::core::option::Option<unsafe extern "C" fn(UInt32, UInt32, *mut c_void, *mut UInt32) -> OSStatus>;

pub type HIDOpenDeviceUPP = ::core::option::Option<unsafe extern "C" fn(*mut HIDDeviceConnectionRef, UInt32, UInt32) -> OSStatus>;

pub type HIDCloseDeviceUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef) -> OSStatus>;

pub type HIDReportHandlerUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void, UInt32, UInt32)>;

pub type HIDInstallReportHandlerUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, HIDReportHandlerProcPtr, UInt32) -> OSStatus>;

pub type HIDRemoveReportHandlerUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef) -> OSStatus>;

pub type HIDCallPreviousReportHandlerUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, *mut c_void, UInt32) -> OSStatus>;

pub type HIDGetReportUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, UInt32, HIDReportHandlerProcPtr, UInt32) -> OSStatus>;

pub type HIDSetReportUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, UInt32, *mut c_void, ByteCount) -> OSStatus>;

pub type HIDControlDeviceUPP = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, *mut c_void) -> OSStatus>;

pub type HRWasURLVisitedUPP = UniversalProcPtr;
/// How a `HRWasURLVisitedProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppHRWasURLVisitedProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `HRWasURLVisitedProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewHRWasURLVisitedUPP(userRoutine: HRWasURLVisitedProcPtr) -> HRWasURLVisitedUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<HRWasURLVisitedProcPtr, HRWasURLVisitedUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<HRWasURLVisitedProcPtr, ProcPtr>(userRoutine), uppHRWasURLVisitedProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeHRWasURLVisitedUPP(userUPP: HRWasURLVisitedUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type HRNewURLUPP = UniversalProcPtr;
/// How a `HRNewURLProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppHRNewURLProcInfo: ProcInfoType = 0x000037F0;
/// What the Toolbox takes for a `HRNewURLProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewHRNewURLUPP(userRoutine: HRNewURLProcPtr) -> HRNewURLUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<HRNewURLProcPtr, HRNewURLUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<HRNewURLProcPtr, ProcPtr>(userRoutine), uppHRNewURLProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeHRNewURLUPP(userUPP: HRNewURLUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type HRURLToFSSpecUPP = UniversalProcPtr;
/// How a `HRURLToFSSpecProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppHRURLToFSSpecProcInfo: ProcInfoType = 0x0000EFF0;
/// What the Toolbox takes for a `HRURLToFSSpecProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewHRURLToFSSpecUPP(userRoutine: HRURLToFSSpecProcPtr) -> HRURLToFSSpecUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<HRURLToFSSpecProcPtr, HRURLToFSSpecUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<HRURLToFSSpecProcPtr, ProcPtr>(userRoutine), uppHRURLToFSSpecProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeHRURLToFSSpecUPP(userUPP: HRURLToFSSpecUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ISpEventUPP = ::core::option::Option<unsafe extern "C" fn(*mut EventRecord) -> Boolean>;

pub type JMConsoleUPP = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, *const c_char, UInt32)>;

pub type JMConsoleReadUPP = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, *mut c_char, SInt32) -> SInt32>;

pub type JMExitUPP = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, i32) -> Boolean>;

pub type JMAuthenticateURLUPP = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, *const c_char, *const c_char, *mut c_char, *mut c_char) -> Boolean>;

pub type JMLowMemoryUPP = ::core::option::Option<unsafe extern "C" fn(JMSessionRef) -> Boolean>;

pub type JMSetFrameSizeUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, *const Rect)>;

pub type JMFrameInvalRectUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, *const Rect)>;

pub type JMFrameShowHideUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, Boolean)>;

pub type JMSetTitleUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, JMTextRef)>;

pub type JMCheckUpdateUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef)>;

pub type JMReorderFrameProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, ReorderRequest)>;

pub type JMReorderFrameUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, ReorderRequest)>;

pub type JMSetResizeableProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, Boolean)>;

pub type JMSetResizeableUPP = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, Boolean)>;

pub type JMRequestFrameUPP = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, JMFrameRef, JMFrameKind, *const Rect, Boolean, *mut JMFrameCallbacks) -> OSStatus>;

pub type JMReleaseFrameUPP = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, JMFrameRef) -> OSStatus>;

pub type JMUniqueMenuIDUPP = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, Boolean) -> SInt16>;

pub type JMExceptionOccurredUPP = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, JMTextRef, JMTextRef, JMTextRef)>;

pub type JMFetchCompletedProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAppletLocatorRef, JMLocatorErrors)>;

pub type JMFetchCompletedUPP = ::core::option::Option<unsafe extern "C" fn(JMAppletLocatorRef, JMLocatorErrors)>;

pub type JMShowDocumentUPP = ::core::option::Option<unsafe extern "C" fn(JMAppletViewerRef, JMTextRef, JMTextRef)>;

pub type JMSetStatusMsgUPP = ::core::option::Option<unsafe extern "C" fn(JMAppletViewerRef, JMTextRef)>;

pub type KCCallbackUPP = UniversalProcPtr;
/// How a `KCCallbackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppKCCallbackProcInfo: ProcInfoType = 0x00000FB0;
/// What the Toolbox takes for a `KCCallbackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewKCCallbackUPP(userRoutine: KCCallbackProcPtr) -> KCCallbackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<KCCallbackProcPtr, KCCallbackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<KCCallbackProcPtr, ProcPtr>(userRoutine), uppKCCallbackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeKCCallbackUPP(userUPP: KCCallbackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ListClickLoopProcPtr = ::core::option::Option<unsafe extern "pascal" fn() -> Boolean>;

pub type ListDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, Boolean, *mut Rect, Cell, INTEGER, INTEGER, ListHandle)>;

pub type MPWFileUPP = ::core::option::Option<unsafe extern "C" fn(*mut MPWFile) -> i32>;

pub type MPWQuitUPP = ::core::option::Option<unsafe extern "C" fn()>;

pub type MPWAccessUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_char, i32, *mut MPWFile) -> i32>;

pub type MPWIOCtlUPP = ::core::option::Option<unsafe extern "C" fn(*mut MPWFile, i32, *mut c_void) -> i32>;

pub type TCPNotifyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(StreamPtr, u16, Ptr, u16, *mut ICMPReport)>;

pub type UDPNotifyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(StreamPtr, u16, Ptr, *mut ICMPReport)>;

pub type VoidProcPtr = ::core::option::Option<unsafe extern "pascal" fn()>;

pub type GrowZoneProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Size) -> LONGINT>;

pub type MenuDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, MenuRef, *mut Rect, Point, *mut INTEGER)>;

pub type MenuBarDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, INTEGER, INTEGER, LONGINT) -> LONGINT>;

pub type TaskProcProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void) -> OSStatus>;

pub type TaskProcUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void) -> OSStatus>;

pub type MPRemoteProcedureProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>;

pub type MPRemoteProcedureUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>;

pub type NSLClientNotifyUPP = UniversalProcPtr;
/// How a `NSLClientNotifyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNSLClientNotifyProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `NSLClientNotifyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNSLClientNotifyUPP(userRoutine: NSLClientNotifyProcPtr) -> NSLClientNotifyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NSLClientNotifyProcPtr, NSLClientNotifyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NSLClientNotifyProcPtr, ProcPtr>(userRoutine), uppNSLClientNotifyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNSLClientNotifyUPP(userUPP: NSLClientNotifyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NSLURLFilterUPP = UniversalProcPtr;
/// How a `NSLURLFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNSLURLFilterProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `NSLURLFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNSLURLFilterUPP(userRoutine: NSLURLFilterProcPtr) -> NSLURLFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NSLURLFilterProcPtr, NSLURLFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NSLURLFilterProcPtr, ProcPtr>(userRoutine), uppNSLURLFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNSLURLFilterUPP(userUPP: NSLURLFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NSLEventUPP = UniversalProcPtr;
/// How a `NSLEventProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNSLEventProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `NSLEventProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNSLEventUPP(userRoutine: NSLEventProcPtr) -> NSLEventUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NSLEventProcPtr, NSLEventUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NSLEventProcPtr, ProcPtr>(userRoutine), uppNSLEventProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNSLEventUPP(userUPP: NSLEventUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NavEventProcPtr = ::core::option::Option<unsafe extern "pascal" fn(NavEventCallbackMessage, NavCBRecPtr, *mut c_void)>;

pub type NavPreviewProcPtr = ::core::option::Option<unsafe extern "pascal" fn(NavCBRecPtr, *mut c_void)>;

pub type NavObjectFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut AEDesc, *mut c_void, *mut c_void, NavFilterModes)>;

pub type NSpCallbackUPP = UniversalProcPtr;
/// How a `NSpCallbackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNSpCallbackProcInfo: ProcInfoType = 0x0000FFC0;
/// What the Toolbox takes for a `NSpCallbackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNSpCallbackUPP(userRoutine: NSpCallbackProcPtr) -> NSpCallbackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NSpCallbackProcPtr, NSpCallbackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NSpCallbackProcPtr, ProcPtr>(userRoutine), uppNSpCallbackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNSpCallbackUPP(userUPP: NSpCallbackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NSpJoinRequestHandlerUPP = UniversalProcPtr;
/// How a `NSpJoinRequestHandlerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNSpJoinRequestHandlerProcInfo: ProcInfoType = 0x00003FD0;
/// What the Toolbox takes for a `NSpJoinRequestHandlerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNSpJoinRequestHandlerUPP(userRoutine: NSpJoinRequestHandlerProcPtr) -> NSpJoinRequestHandlerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NSpJoinRequestHandlerProcPtr, NSpJoinRequestHandlerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NSpJoinRequestHandlerProcPtr, ProcPtr>(userRoutine), uppNSpJoinRequestHandlerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNSpJoinRequestHandlerUPP(userUPP: NSpJoinRequestHandlerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NSpMessageHandlerUPP = UniversalProcPtr;
/// How a `NSpMessageHandlerProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNSpMessageHandlerProcInfo: ProcInfoType = 0x00000FD0;
/// What the Toolbox takes for a `NSpMessageHandlerProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNSpMessageHandlerUPP(userRoutine: NSpMessageHandlerProcPtr) -> NSpMessageHandlerUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NSpMessageHandlerProcPtr, NSpMessageHandlerUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NSpMessageHandlerProcPtr, ProcPtr>(userRoutine), uppNSpMessageHandlerProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNSpMessageHandlerUPP(userUPP: NSpMessageHandlerUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type OSAActiveProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32) -> OSErr>;

pub type OSACreateAppleEventProcPtr = ::core::option::Option<unsafe extern "pascal" fn(AEEventClass, AEEventID, *const AEAddressDesc, i16, i32, *mut AppleEvent, i32) -> OSErr>;

pub type OSASendProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const AppleEvent, *mut AppleEvent, AESendMode, AESendPriority, i32, AEIdleUPP, AEFilterUPP, i32) -> OSErr>;

pub type GetSpecificFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Ptr, HighLevelEventMsgPtr, *mut TargetID) -> Boolean>;

pub type OTNotifyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, OTEventCode, OTResult, *mut c_void)>;

pub type OTListSearchUPP = ::core::option::Option<unsafe extern "C" fn(*const c_void, *mut OTLink) -> Boolean>;

pub type OTGateUPP = ::core::option::Option<unsafe extern "C" fn(*mut OTLink) -> Boolean>;

pub type OTStateUPP = ::core::option::Option<unsafe extern "C" fn(*mut OTStateMachine)>;

pub type OTSMCompleteUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void)>;

pub type OTHashUPP = ::core::option::Option<unsafe extern "C" fn(*mut OTLink) -> UInt32>;

pub type OTHashSearchUPP = ::core::option::Option<unsafe extern "C" fn(*const c_void, *mut OTLink) -> Boolean>;

pub type OTCFConfigureUPP = ::core::option::Option<unsafe extern "C" fn(TOTConfiguratorRef, OTConfigurationRef) -> OSStatus>;

pub type OTCFCreateStreamUPP = ::core::option::Option<unsafe extern "C" fn(TOTConfiguratorRef, OTConfigurationRef, OTOpenFlags, OTNotifyUPP, *mut c_void) -> OSStatus>;

pub type OTCFHandleSystemEventUPP = ::core::option::Option<unsafe extern "C" fn(TOTConfiguratorRef, OTEventCode, OTResult, *mut c_void)>;

pub type PCCardEventHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(PCCardEvent, PCCardSocket, UInt32, UInt32, UInt32, *mut UInt32, UInt32, UInt32, *mut c_void) -> OSStatus>;

pub type PCCardEventHandlerUPP = ::core::option::Option<unsafe extern "C" fn(PCCardEvent, PCCardSocket, UInt32, UInt32, UInt32, *mut UInt32, UInt32, UInt32, *mut c_void) -> OSStatus>;

pub type HDSpindownUPP = UniversalProcPtr;
/// How a `HDSpindownProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppHDSpindownProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `HDSpindownProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewHDSpindownUPP(userRoutine: HDSpindownProcPtr) -> HDSpindownUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<HDSpindownProcPtr, HDSpindownUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<HDSpindownProcPtr, ProcPtr>(userRoutine), uppHDSpindownProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeHDSpindownUPP(userUPP: HDSpindownUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type PMgrStateChangeUPP = UniversalProcPtr;
/// How a `PMgrStateChangeProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppPMgrStateChangeProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `PMgrStateChangeProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewPMgrStateChangeUPP(userRoutine: PMgrStateChangeProcPtr) -> PMgrStateChangeUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<PMgrStateChangeProcPtr, PMgrStateChangeUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<PMgrStateChangeProcPtr, ProcPtr>(userRoutine), uppPMgrStateChangeProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposePMgrStateChangeUPP(userUPP: PMgrStateChangeUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type PowerHandlerUPP = ::core::option::Option<unsafe extern "C" fn(UInt32, *mut c_void, UInt32, *mut RegEntryID) -> OSStatus>;

pub type QDTextProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, Ptr, Point, Point)>;

pub type QDLineProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Point)>;

pub type QDRectProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GrafVerb, *const Rect)>;

pub type QDRRectProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GrafVerb, *const Rect, INTEGER, INTEGER)>;

pub type QDOvalProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GrafVerb, *const Rect)>;

pub type QDArcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GrafVerb, *const Rect, INTEGER, INTEGER)>;

pub type QDPolyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GrafVerb, PolyHandle)>;

pub type QDRgnProcPtr = ::core::option::Option<unsafe extern "pascal" fn(GrafVerb, RgnHandle)>;

pub type QDBitsProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const BitMap, *const Rect, *const Rect, INTEGER, RgnHandle)>;

pub type QDCommentProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, INTEGER, Handle)>;

pub type QDTexMeasProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, Ptr, *mut Point, *mut Point, *mut FontInfo) -> INTEGER>;

pub type QDGetPicProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, INTEGER)>;

pub type QDPutPicProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const c_void, INTEGER)>;

pub type DataUPP = UniversalProcPtr;
