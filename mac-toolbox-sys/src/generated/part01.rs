pub type DSpEventProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut EventRecord) -> Boolean>;

pub type DSpCallbackProcPtr = ::core::option::Option<unsafe extern "C" fn(DSpContextReference, *mut c_void) -> Boolean>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DSpContextAttributes {
    pub frequency: Fixed,
    pub displayWidth: UInt32,
    pub displayHeight: UInt32,
    pub reserved1: UInt32,
    pub reserved2: UInt32,
    pub colorNeeds: UInt32,
    pub colorTable: CTabHandle,
    pub contextOptions: OptionBits,
    pub backBufferDepthMask: OptionBits,
    pub displayDepthMask: OptionBits,
    pub backBufferBestDepth: UInt32,
    pub displayBestDepth: UInt32,
    pub pageCount: UInt32,
    pub gameMustConfirmSwitch: Boolean,
    pub reserved3: [UInt32; 4],
}
impl Default for DSpContextAttributes {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DSpContextAttributesPtr = *mut DSpContextAttributes;

pub type DSpBlitDoneProc = ::core::option::Option<unsafe extern "C" fn(*mut DSpBlitInfo)>;

pub type DSpBlitMode = u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DSpBlitInfo {
    pub completionFlag: Boolean,
    pub filler: [c_char; 3],
    pub completionProc: DSpBlitDoneProc,
    pub srcContext: DSpContextReference,
    pub srcBuffer: CGrafPtr,
    pub srcRect: Rect,
    pub srcKey: UInt32,
    pub dstContext: DSpContextReference,
    pub dstBuffer: CGrafPtr,
    pub dstRect: Rect,
    pub dstKey: UInt32,
    pub mode: DSpBlitMode,
    pub reserved: [UInt32; 4],
}
impl Default for DSpBlitInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DSpBlitInfoPtr = *mut DSpBlitInfo;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverInitInfo {
    pub refNum: DriverRefNum,
    pub deviceEntry: RegEntryID,
}
impl Default for DriverInitInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DriverInitInfoPtr = *mut DriverInitInfo;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverFinalInfo {
    pub refNum: DriverRefNum,
    pub deviceEntry: RegEntryID,
}
impl Default for DriverFinalInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DriverFinalInfoPtr = *mut DriverFinalInfo;

pub type DriverReplaceInfo = DriverInitInfo;

pub type DriverReplaceInfoPtr = *mut DriverInitInfo;

pub type DriverSupersededInfo = DriverFinalInfo;

pub type DriverSupersededInfoPtr = *mut DriverFinalInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub union IOCommandContents {
    pub pb: ParmBlkPtr,
    pub initialInfo: DriverInitInfoPtr,
    pub finalInfo: DriverFinalInfoPtr,
    pub replaceInfo: DriverReplaceInfoPtr,
    pub supersededInfo: DriverSupersededInfoPtr,
}
impl Default for IOCommandContents {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type IOCommandCode = UInt32;

pub type IOCommandKind = UInt32;

pub type UnitNumber = UInt16;

pub type DriverOpenCount = UInt32;

pub type DriverFlags = SInt16;

pub type DriverEntryPointPtr = ::core::option::Option<unsafe extern "C" fn(AddressSpaceID, IOCommandID, IOCommandContents, IOCommandCode, IOCommandKind) -> OSErr>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileBasedDriverRecord {
    pub theSpec: FSSpec,
    pub theType: DriverType,
    pub compatibleProp: Boolean,
    pub pad: [UInt8; 3],
}
impl Default for FileBasedDriverRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FileBasedDriverRecordPtr = *mut FileBasedDriverRecord;

pub type OSStatus = SInt32;

pub type OptionBits = UInt32;

pub type ByteCount = UInt32;

pub type ItemCount = UInt32;

pub type LogicalAddress = *mut c_void;

pub type ConstLogicalAddress = *const c_void;

pub type PhysicalAddress = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpaqueRef { _opaque: [u8; 0] }

pub type KernelID = *mut OpaqueRef;

pub type AddressSpaceID = KernelID;

pub type ExecutionLevel = UInt32;

pub type Duration = SInt32;

/// Time base units.  Their length varies from machine to machine;
/// convert with the routines below rather than assuming one.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbsoluteTime {
    pub hi: UInt32,
    pub lo: UInt32,
}
impl Default for AbsoluteTime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AbsoluteTime>() == 8);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nanoseconds {
    pub hi: UInt32,
    pub lo: UInt32,
}
impl Default for Nanoseconds {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Nanoseconds>() == 8);

pub type TimerID = KernelID;

pub type SecondaryInterruptHandler2 = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> OSStatus>;

pub type InterruptSetID = KernelID;

pub type InterruptMemberNumber = SInt32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptSetMember {
    pub setID: InterruptSetID,
    pub member: InterruptMemberNumber,
}
impl Default for InterruptSetMember {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InterruptSetMember>() == 8);

pub type ISTProperty = [InterruptSetMember; 3];

pub type InterruptReturnValue = SInt32;

pub type InterruptSourceState = Boolean;

pub type InterruptHandler = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void, UInt32) -> InterruptMemberNumber>;

pub type InterruptEnabler = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void)>;

pub type InterruptDisabler = ::core::option::Option<unsafe extern "C" fn(InterruptSetMember, *mut c_void) -> InterruptSourceState>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRange {
    pub base: *mut c_void,
    pub length: ByteCount,
}
impl Default for AddressRange {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<AddressRange>() == 8);

pub type AddressRangeTablePtr = *mut AddressRange;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleAddressRange {
    pub entryCount: ItemCount,
    pub rangeTable: AddressRangeTablePtr,
}
impl Default for MultipleAddressRange {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MultipleAddressRange>() == 8);

pub type LogicalMappingTablePtr = *mut LogicalAddress;

pub type PhysicalMappingTablePtr = *mut PhysicalAddress;

pub type IOPreparationID = KernelID;

pub type IOPreparationOptions = OptionBits;

pub type IOPreparationState = OptionBits;

/// Fields marked <-- are filled in by PrepareMemoryForIO.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IOPreparationTable {
    pub options: IOPreparationOptions,
    /// <-- kIOStateDone once the whole range is prepared
    pub state: IOPreparationState,
    /// <-- pass to CheckpointIO
    pub preparationID: IOPreparationID,
    pub addressSpace: AddressSpaceID,
    pub granularity: ByteCount,
    pub firstPrepared: ByteCount,
    /// <--
    pub lengthPrepared: ByteCount,
    pub mappingEntryCount: ItemCount,
    pub logicalMapping: LogicalMappingTablePtr,
    pub physicalMapping: PhysicalMappingTablePtr,
    pub rangeInfo: IOPreparationTable_rangeInfo,
}
impl Default for IOPreparationTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<IOPreparationTable>() == 48);

pub type IOCheckpointOptions = OptionBits;

pub type DriverDescVersion = UInt32;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverType {
    /// must match the device's "name" in the Name Registry
    pub nameInfoStr: Str31,
    pub version: NumVersion,
}
impl Default for DriverType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DriverType>() == 36);

pub type DriverTypePtr = *mut DriverType;

pub type RuntimeOptions = OptionBits;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverOSRuntime {
    pub driverRuntime: RuntimeOptions,
    pub driverName: Str31,
    pub driverDescReserved: [UInt32; 8],
}
impl Default for DriverOSRuntime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DriverOSRuntime>() == 68);

pub type DriverOSRuntimePtr = *mut DriverOSRuntime;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverServiceInfo {
    pub serviceCategory: OSType,
    pub serviceType: OSType,
    pub serviceVersion: NumVersion,
}
impl Default for DriverServiceInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DriverServiceInfo>() == 12);

pub type DriverServiceInfoPtr = *mut DriverServiceInfo;

pub type ServiceCount = UInt32;

/// Variable length: nServices entries.  A driver declaring more than
/// one category needs its own structure with a longer array.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverOSService {
    pub nServices: ServiceCount,
    pub service: [DriverServiceInfo; 1],
}
impl Default for DriverOSService {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DriverOSService>() == 16);

pub type DriverOSServicePtr = *mut DriverOSService;

/// A native driver exports one of these as TheDriverDescription.  The
/// system reads it to match the driver to a device and decide when to
/// load and open it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverDescription {
    /// kTheDescriptionSignature
    pub driverDescSignature: OSType,
    /// kInitialDriverDescriptor
    pub driverDescVersion: DriverDescVersion,
    pub driverType: DriverType,
    pub driverOSRuntimeInfo: DriverOSRuntime,
    pub driverServices: DriverOSService,
}
impl Default for DriverDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DriverDescription>() == 128);

pub type DriverDescriptionPtr = *mut DriverDescription;

pub type TaskID = KernelID;

pub type SoftwareInterruptID = KernelID;

pub type AreaID = KernelID;

pub type IOCommandID = KernelID;

pub type DriverRefNum = SInt16;

pub type InterruptSetOptions = OptionBits;

pub type PBVersion = UInt32;

pub type SoftwareInterruptHandler = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>;

pub type SecondaryInterruptHandlerProc2 = ::core::option::Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> OSStatus>;

pub type PageStateInformation = u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageInformation {
    pub area: AreaID,
    pub count: ItemCount,
    pub information: [PageStateInformation; 1],
}
impl Default for PageInformation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ProcessorCacheMode = u32;

/// Set ioRefNum to the Ethernet driver's reference number.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct EParamBlock {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ENETCompletionUPP,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub csCode: INTEGER,
    pub u: EParamBlock_u,
}
impl Default for EParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<EParamBlock>() == 38);

pub type EParamBlkPtr = *mut EParamBlock;

pub type TimeStamp = i32;

pub type EditionRefNum = Handle;

pub type UpdateMode = i16;

pub type SectionType = SignedByte;

pub type FormatType = OSType;

pub type ExpDialogHookUPP = ProcPtr;

pub type ExpModalFilterUPP = ProcPtr;

pub type FormatIOUPP = ProcPtr;

pub type EditionOpenerUPP = ProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SectionRecord {
    pub version: SignedByte,
    pub kind: SectionType,
    pub mode: UpdateMode,
    pub mdDate: TimeStamp,
    pub sectionID: i32,
    pub refCon: i32,
    pub alias: AliasHandle,
    pub subPart: i32,
    /// ### Section
    pub nextSection: Handle,
    pub controlBlock: Handle,
    pub refNum: EditionRefNum,
}
impl Default for SectionRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SectionRecord>() == 36);

pub type SectionPtr = *mut SectionRecord;

pub type SectionHandle = *mut SectionPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditionContainerSpec {
    pub theFile: FSSpec,
    pub theFileScript: ScriptCode,
    pub thePart: i32,
    pub thePartName: Str31,
    pub thePartScript: ScriptCode,
}
impl Default for EditionContainerSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type EditionContainerSpecPtr = *mut EditionContainerSpec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditionInfoRecord {
    pub crDate: TimeStamp,
    pub mdDate: TimeStamp,
    pub fdCreator: OSType,
    pub fdType: OSType,
    pub container: EditionContainerSpec,
}
impl Default for EditionInfoRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type EditionInfoPtr = *mut EditionInfoRecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NewPublisherReply {
    pub canceled: Boolean,
    pub replacing: Boolean,
    pub usePart: Boolean,
    pub _filler: u8,
    pub preview: Handle,
    pub previewFormat: FormatType,
    pub container: EditionContainerSpec,
}
impl Default for NewPublisherReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NewPublisherReplyPtr = *mut NewPublisherReply;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewSubscriberReply {
    pub canceled: Boolean,
    pub formatsMask: SignedByte,
    pub container: EditionContainerSpec,
}
impl Default for NewSubscriberReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NewSubscriberReplyPtr = *mut NewSubscriberReply;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SectionOptionsReply {
    pub canceled: Boolean,
    pub changed: Boolean,
    pub sectionH: SectionHandle,
    pub action: ResType,
}
impl Default for SectionOptionsReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type SectionOptionsReplyPtr = *mut SectionOptionsReply;

pub type EditionOpenerVerb = u8;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct EditionOpenerParamBlock {
    pub info: EditionInfoRecord,
    pub sectionH: SectionHandle,
    pub document: FSSpecPtr,
    pub fdCreator: OSType,
    pub ioRefNum: i32,
    pub ioProc: FormatIOUPP,
    pub success: Boolean,
    pub formatsMask: SignedByte,
}
impl Default for EditionOpenerParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type EditionOpenerParamBlockPtr = *mut EditionOpenerParamBlock;

pub type FormatIOVerb = u8;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FormatIOParamBlock {
    pub ioRefNum: i32,
    pub format: FormatType,
    pub formatIndex: i32,
    pub offset: i32,
    pub buffPtr: Ptr,
    pub buffLen: i32,
}
impl Default for FormatIOParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FormatIOParamBlockPtr = *mut FormatIOParamBlock;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventRecord {
    pub what: INTEGER,
    pub message: LONGINT,
    pub when: LONGINT,
    pub where_: Point,
    pub modifiers: INTEGER,
}
impl Default for EventRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<EventRecord>() == 16);

pub type EventMask = UInt16;

pub type FSDCommProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, *mut c_void, *mut c_void) -> OSErr>;

pub type HFSCIProcPtr = ::core::option::Option<unsafe extern "pascal" fn(VCBPtr, INTEGER, *mut c_void, *mut c_void, INTEGER) -> OSErr>;

pub type DICIProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, *mut c_void, *mut c_void) -> OSErr>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FCBRec {
    pub fcbFlNm: u32,
    pub fcbFlags: SignedByte,
    pub fcbTypByt: SignedByte,
    pub fcbSBlk: u16,
    pub fcbEOF: u32,
    pub fcbPLen: u32,
    pub fcbCrPs: u32,
    pub fcbVPtr: VCBPtr,
    pub fcbBfAdr: Ptr,
    pub fcbFlPos: u16,
    pub fcbClmpSize: u32,
    pub fcbBTCBPtr: Ptr,
    pub fcbExtRec: [u32; 3],
    pub fcbFType: OSType,
    pub fcbCatPos: u32,
    pub fcbDirID: u32,
    pub fcbCName: Str31,
}
impl Default for FCBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FCBRecPtr = *mut FCBRec;

pub type Lg2PhysProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, VCBPtr, FCBRecPtr, INTEGER, u32, u32, *mut u32, *mut u32) -> OSErr>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HFSCIRec {
    pub compInterfMask: i32,
    pub compInterfProc: HFSCIUPP,
    pub log2PhyProc: Lg2PhysUPP,
    pub stackTop: Ptr,
    pub stackSize: i32,
    pub stackPtr: Ptr,
    pub reserved3: i32,
    pub idSector: i32,
    pub reserved2: i32,
    pub reserved1: i32,
}
impl Default for HFSCIRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type HFSCIRecPtr = *mut HFSCIRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DICIRec {
    pub compInterfMask: i32,
    pub compInterfProc: DICIUPP,
    pub maxVolNameLength: INTEGER,
    pub blockSize: u16,
    pub reserved3: i32,
    pub reserved2: i32,
    pub reserved1: i32,
}
impl Default for DICIRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type DICIRecPtr = *mut DICIRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSDRec {
    pub fsdLink: *mut FSDRec,
    pub fsdLength: INTEGER,
    pub fsdVersion: INTEGER,
    pub fileSystemFSID: INTEGER,
    pub fileSystemName: Str31,
    pub fileSystemSpec: FSSpec,
    pub fileSystemGlobalsPtr: Ptr,
    pub fileSystemCommProc: FSDCommUPP,
    pub reserved3: i32,
    pub reserved2: i32,
    pub reserved1: i32,
    pub fsdHFSCI: HFSCIRec,
    pub fsdDICI: DICIRec,
}
impl Default for FSDRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FSDRecPtr = *mut FSDRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct WDCBRec {
    pub wdVCBPtr: VCBPtr,
    pub wdDirID: i32,
    pub wdCatHint: i32,
    pub wdProcID: i32,
}
impl Default for WDCBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type WDCBRecPtr = *mut WDCBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ParsePathRec {
    pub namePtr: StringPtr,
    pub startOffset: INTEGER,
    pub componentLength: INTEGER,
    pub moreName: Boolean,
    pub foundDelimiter: Boolean,
}
impl Default for ParsePathRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ParsePathRecPtr = *mut ParsePathRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XCInfoPBRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub filler1: i32,
    pub ioShortNamePtr: StringPtr,
    pub filler2: INTEGER,
    pub ioPDType: INTEGER,
    pub ioPDAuxType: i32,
    pub filler: [i32; 2],
    pub ioDirID: i32,
}
impl Default for XCInfoPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type XCInfoPBPtr = *mut XCInfoPBRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FInfo {
    pub fdType: OSType,
    pub fdCreator: OSType,
    pub fdFlags: u16,
    pub fdLocation: Point,
    pub fdFldr: u16,
}
impl Default for FInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FInfo>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FXInfo {
    pub fdIconID: u16,
    pub fdUnused: [u16; 4],
    pub fdComment: u16,
    pub fdPutAway: LONGINT,
}
impl Default for FXInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FXInfo>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DInfo {
    pub frRect: Rect,
    pub frFlags: u16,
    pub frLocation: Point,
    pub frView: u16,
}
impl Default for DInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DInfo>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DXInfo {
    pub frScroll: Point,
    pub frOpenChain: LONGINT,
    pub frUnused: u16,
    pub frComment: u16,
    pub frPutAway: LONGINT,
}
impl Default for DXInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DXInfo>() == 16);

pub type ParamBlkType = i32;

pub type IOMiscType = Ptr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct IOParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub ioVersNum: SignedByte,
    pub ioPermssn: SignedByte,
    /// should be largest of Ptr, LONGINT
    pub ioMisc: IOMiscType,
    pub ioBuffer: Ptr,
    pub ioReqCount: LONGINT,
    pub ioActCount: LONGINT,
    pub ioPosMode: INTEGER,
    pub ioPosOffset: LONGINT,
}
impl Default for IOParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<IOParam>() == 50);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FileParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioFRefNum: INTEGER,
    pub ioFVersNum: SignedByte,
    pub filler1: SignedByte,
    pub ioFDirIndex: INTEGER,
    pub ioFlAttrib: SignedByte,
    pub ioFlVersNum: SignedByte,
    pub ioFlFndrInfo: FInfo,
    pub ioFlNum: LONGINT,
    pub ioFlStBlk: INTEGER,
    pub ioFlLgLen: LONGINT,
    pub ioFlPyLen: LONGINT,
    pub ioFlRStBlk: INTEGER,
    pub ioFlRLgLen: LONGINT,
    pub ioFlRPyLen: LONGINT,
    pub ioFlCrDat: ULONGINT,
    pub ioFlMdDat: ULONGINT,
}
impl Default for FileParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FileParam>() == 80);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VolumeParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub filler2: LONGINT,
    pub ioVolIndex: INTEGER,
    pub ioVCrDate: ULONGINT,
    pub ioVLsBkUp: ULONGINT,
    pub ioVAtrb: u16,
    pub ioVNmFls: u16,
    pub ioVDirSt: u16,
    pub ioVBlLn: u16,
    pub ioVNmAlBlks: u16,
    pub ioVAlBlkSiz: LONGINT,
    pub ioVClpSiz: LONGINT,
    pub ioAlBlSt: u16,
    pub ioVNxtFNum: LONGINT,
    pub ioVFrBlk: u16,
}
impl Default for VolumeParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<VolumeParam>() == 64);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CntrlParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioCRefNum: INTEGER,
    pub csCode: INTEGER,
    pub csParam: [INTEGER; 11],
}
impl Default for CntrlParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CntrlParam>() == 50);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union ParamBlockRec {
    pub ioParam: IOParam,
    pub fileParam: FileParam,
    pub volumeParam: VolumeParam,
    pub cntrlParam: CntrlParam,
}
impl Default for ParamBlockRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ParamBlockRec>() == 80);

pub type ParmBlkPtr = *mut ParamBlockRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HIoParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub ioVersNum: SignedByte,
    pub ioPermssn: SignedByte,
    /// should be largest of Ptr, LONGINT
    pub ioMisc: IOMiscType,
    pub ioBuffer: Ptr,
    pub ioReqCount: LONGINT,
    pub ioActCount: LONGINT,
    pub ioPosMode: INTEGER,
    pub ioPosOffset: LONGINT,
}
impl Default for HIoParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIoParam>() == 50);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HFileParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioFRefNum: INTEGER,
    pub ioFVersNum: SignedByte,
    pub filler1: SignedByte,
    pub ioFDirIndex: INTEGER,
    pub ioFlAttrib: SignedByte,
    pub ioFlVersNum: SignedByte,
    pub ioFlFndrInfo: FInfo,
    /// -->
    pub ioDirID: LONGINT,
    pub ioFlStBlk: INTEGER,
    pub ioFlLgLen: LONGINT,
    pub ioFlPyLen: LONGINT,
    pub ioFlRStBlk: INTEGER,
    pub ioFlRLgLen: LONGINT,
    pub ioFlRPyLen: LONGINT,
    pub ioFlCrDat: ULONGINT,
    pub ioFlMdDat: ULONGINT,
}
impl Default for HFileParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HFileParam>() == 80);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HVolumeParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub pfiller2: LONGINT,
    pub ioVolIndex: INTEGER,
    pub ioVCrDate: ULONGINT,
    /// -->
    pub ioVLsMod: ULONGINT,
    pub ioVAtrb: INTEGER,
    pub ioVNmFls: u16,
    /// -->
    pub ioVBitMap: u16,
    /// -->
    pub ioVAllocPtr: u16,
    pub ioVNmAlBlks: u16,
    pub ioVAlBlkSiz: LONGINT,
    pub ioVClpSiz: LONGINT,
    pub ioAlBlSt: u16,
    /// -->
    pub ioVNxtCNID: LONGINT,
    pub ioVFrBlk: u16,
    /// -->
    pub ioVSigWord: u16,
    /// -->
    pub ioVDrvInfo: INTEGER,
    /// -->
    pub ioVDRefNum: INTEGER,
    /// -->
    pub ioVFSID: INTEGER,
    /// -->
    pub ioVBkUp: LONGINT,
    /// -->
    pub ioVSeqNum: u16,
    /// -->
    pub ioVWrCnt: LONGINT,
    /// -->
    pub ioVFilCnt: LONGINT,
    /// -->
    pub ioVDirCnt: LONGINT,
    /// -->
    pub ioVFndrInfo: [LONGINT; 8],
}
impl Default for HVolumeParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HVolumeParam>() == 122);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union HParamBlockRec {
    pub ioParam: HIoParam,
    pub fileParam: HFileParam,
    pub volumeParam: HVolumeParam,
}
impl Default for HParamBlockRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HParamBlockRec>() == 122);

pub type HParmBlkPtr = *mut HParamBlockRec;

pub type CInfoType = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HFileInfo {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioFRefNum: INTEGER,
    pub ioFVersNum: SignedByte,
    pub filler1: SignedByte,
    pub ioFDirIndex: INTEGER,
    pub ioFlAttrib: SignedByte,
    pub ioACUser: SignedByte,
    pub ioFlFndrInfo: FInfo,
    pub ioDirID: LONGINT,
    pub ioFlStBlk: INTEGER,
    pub ioFlLgLen: LONGINT,
    pub ioFlPyLen: LONGINT,
    pub ioFlRStBlk: INTEGER,
    pub ioFlRLgLen: LONGINT,
    pub ioFlRPyLen: LONGINT,
    pub ioFlCrDat: ULONGINT,
    pub ioFlMdDat: ULONGINT,
    pub ioFlBkDat: ULONGINT,
    pub ioFlXFndrInfo: FXInfo,
    pub ioFlParID: LONGINT,
    pub ioFlClpSiz: LONGINT,
}
impl Default for HFileInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HFileInfo>() == 108);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DirInfo {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioFRefNum: INTEGER,
    pub ioFVersNum: SignedByte,
    pub filler1: SignedByte,
    pub ioFDirIndex: INTEGER,
    pub ioFlAttrib: SignedByte,
    pub ioACUser: SignedByte,
    pub ioDrUsrWds: DInfo,
    pub ioDrDirID: LONGINT,
    pub ioDrNmFls: u16,
    pub filler3: [u16; 9],
    pub ioDrCrDat: ULONGINT,
    pub ioDrMdDat: ULONGINT,
    pub ioDrBkDat: ULONGINT,
    pub ioDrFndrInfo: DXInfo,
    pub ioDrParID: LONGINT,
}
impl Default for DirInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DirInfo>() == 104);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union CInfoPBRec {
    pub hFileInfo: HFileInfo,
    pub dirInfo: DirInfo,
}
impl Default for CInfoPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CInfoPBRec>() == 108);

pub type CInfoPBPtr = *mut CInfoPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CMovePBRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub filler1: LONGINT,
    pub ioNewName: StringPtr,
    pub filler2: LONGINT,
    pub ioNewDirID: LONGINT,
    pub filler3: [LONGINT; 2],
    pub ioDirID: LONGINT,
}
impl Default for CMovePBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CMovePBRec>() == 52);

pub type CMovePBPtr = *mut CMovePBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct WDPBRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub filler1: u16,
    pub ioWDIndex: INTEGER,
    pub ioWDProcID: LONGINT,
    pub ioWDVRefNum: INTEGER,
    pub filler2: [INTEGER; 7],
    pub ioWDDirID: LONGINT,
}
impl Default for WDPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WDPBRec>() == 52);

pub type WDPBPtr = *mut WDPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FCBPBRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioRefNum: INTEGER,
    pub filler: u16,
    pub ioFCBIndx: INTEGER,
    /// ACK! not in IMIV, but ThinkC+MPW
    pub ioFCBobnoxiousfiller: INTEGER,
    pub ioFCBFlNm: LONGINT,
    pub ioFCBFlags: u16,
    pub ioFCBStBlk: INTEGER,
    pub ioFCBEOF: LONGINT,
    pub ioFCBPLen: LONGINT,
    pub ioFCBCrPs: LONGINT,
    pub ioFCBVRefNum: INTEGER,
    pub ioFCBClpSiz: LONGINT,
    pub ioFCBParID: LONGINT,
}
impl Default for FCBPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FCBPBRec>() == 62);

pub type FCBPBPtr = *mut FCBPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct VCB {
    /// 0
    pub qLink: QElemPtr,
    /// 4
    pub qType: INTEGER,
    /// 6
    pub vcbFlags: u16,
    /// 8
    pub vcbSigWord: u16,
    /// 10
    pub vcbCrDate: ULONGINT,
    /// 14
    pub vcbLsMod: ULONGINT,
    /// 18
    pub vcbAtrb: u16,
    /// 20
    pub vcbNmFls: u16,
    /// 22
    pub vcbVBMSt: u16,
    /// 24
    pub vcbAllocPtr: u16,
    /// 26
    pub vcbNmAlBlks: u16,
    /// 28
    pub vcbAlBlkSiz: LONGINT,
    /// 32
    pub vcbClpSiz: LONGINT,
    /// 36
    pub vcbAlBlSt: u16,
    /// 38
    pub vcbNxtCNID: LONGINT,
    /// 42
    pub vcbFreeBks: u16,
    /// 44
    pub vcbVN: [Byte; 28],
    /// 72
    pub vcbDrvNum: INTEGER,
    /// 74
    pub vcbDRefNum: INTEGER,
    /// 76
    pub vcbFSID: INTEGER,
    /// 78
    pub vcbVRefNum: INTEGER,
    pub vcbMAdr: Ptr,
    pub vcbBufAdr: Ptr,
    pub vcbMLen: u16,
    pub vcbDirIndex: INTEGER,
    pub vcbDirBlk: u16,
    pub vcbVolBkUp: LONGINT,
    pub vcbVSeqNum: u16,
    pub vcbWrCnt: LONGINT,
    pub vcbXTClpSiz: LONGINT,
    pub vcbCTClpSiz: LONGINT,
    pub vcbNmRtDirs: u16,
    pub vcbFilCnt: LONGINT,
    pub vcbDirCnt: LONGINT,
    pub vcbFndrInfo: [LONGINT; 8],
    pub vcbVCSize: u16,
    pub vcbVBMCSiz: u16,
    pub vcbCtlCSiz: u16,
    pub vcbXTAlBlks: u16,
    pub vcbCTAlBlks: u16,
    pub vcbXTRef: INTEGER,
    pub vcbCTRef: INTEGER,
    pub vcbCtlBuf: Ptr,
    pub vcbDirIDM: LONGINT,
    pub vcbOffsM: u16,
}
impl Default for VCB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<VCB>() == 178);

pub type VCBPtr = *mut VCB;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DrvQEl {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub dQDrive: INTEGER,
    pub dQRefNum: INTEGER,
    pub dQFSID: INTEGER,
    pub dQDrvSz: u16,
    pub dQDrvSz2: u16,
}
impl Default for DrvQEl {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DrvQEl>() == 16);

/// data types introduced by the new high level file system dispatch
/// traps
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FSSpec {
    pub vRefNum: INTEGER,
    pub parID: LONGINT,
    pub name: Str63,
}
impl Default for FSSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FSSpecPtr = *mut FSSpec;

pub type FSSpecArrayPtr = FSSpecPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct GetVolParmsInfoBuffer {
    pub vMVersion: INTEGER,
    pub vMAttrib: LONGINT,
    pub vMLocalHand: Handle,
    pub vMServerAdr: LONGINT,
    pub vMVolumeGrade: LONGINT,
    pub vMForeignPrivID: INTEGER,
}
impl Default for GetVolParmsInfoBuffer {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<GetVolParmsInfoBuffer>() == 20);

pub type IOCompletionUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatPositionRec {
    pub initialize: i32,
    pub priv_: [INTEGER; 6],
}
impl Default for CatPositionRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CatPositionRec>() == 16);

pub type FSVolumeRefNum = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HFSUniStr255 {
    pub length: u16,
    pub unicode: [UniChar; 255],
}
impl Default for HFSUniStr255 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HFSUniStr255>() == 512);

pub type ConstHFSUniStr255Param = *const HFSUniStr255;

/// An opaque reference to a file or folder (Mac OS 9 and later).
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FSRef {
    pub hidden: [u8; 80],
    pub _align: [u16; 0],
}
impl Default for FSRef {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSRef>() == 80);

pub type FSRefPtr = *mut FSRef;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UTCDateTime {
    pub highSeconds: u16,
    pub lowSeconds: u32,
    pub fraction: u16,
}
impl Default for UTCDateTime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UTCDateTime>() == 8);

pub type UTCDateTimePtr = *mut UTCDateTime;

pub type UTCDateTimeHandle = *mut UTCDateTimePtr;

pub type LocalDateTime = UTCDateTime;

pub type FSCatalogInfoBitmap = u32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FSCatalogInfo {
    pub nodeFlags: u16,
    pub volume: FSVolumeRefNum,
    pub parentDirID: u32,
    pub nodeID: u32,
    pub sharingFlags: u8,
    pub userPrivileges: u8,
    pub reserved1: u8,
    pub reserved2: u8,
    pub createDate: UTCDateTime,
    pub contentModDate: UTCDateTime,
    pub attributeModDate: UTCDateTime,
    pub accessDate: UTCDateTime,
    pub backupDate: UTCDateTime,
    pub permissions: [u32; 4],
    pub finderInfo: [u8; 16],
    pub extFinderInfo: [u8; 16],
    pub dataLogicalSize: UInt64,
    pub dataPhysicalSize: UInt64,
    pub rsrcLogicalSize: UInt64,
    pub rsrcPhysicalSize: UInt64,
    pub valence: u32,
    pub textEncodingHint: TextEncoding,
}
impl Default for FSCatalogInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSCatalogInfo>() == 144);

pub type FSCatalogInfoPtr = *mut FSCatalogInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSRefParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: IOCompletionUPP,
    pub ioResult: OSErr,
    pub ioNamePtr: ConstStringPtr,
    pub ioVRefNum: INTEGER,
    pub reserved1: INTEGER,
    pub reserved2: u8,
    pub reserved3: u8,
    pub ref_: *const FSRef,
    pub whichInfo: FSCatalogInfoBitmap,
    pub catInfo: *mut FSCatalogInfo,
    pub nameLength: UniCharCount,
    pub name: *const UniChar,
    pub ioDirID: i32,
    pub spec: *mut FSSpec,
    pub parentRef: *mut FSRef,
    pub newRef: *mut FSRef,
    pub textEncodingHint: TextEncoding,
    pub outName: *mut HFSUniStr255,
}
impl Default for FSRefParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSRefParam>() == 72);

pub type FSRefParamPtr = *mut FSRefParam;

pub type FSIterator = *mut OpaqueFSIterator;

pub type FSIteratorFlags = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSSearchParams {
    pub searchTime: Duration,
    pub searchBits: OptionBits,
    pub searchNameLength: UniCharCount,
    pub searchName: *const UniChar,
    pub searchInfo1: *mut FSCatalogInfo,
    pub searchInfo2: *mut FSCatalogInfo,
}
impl Default for FSSearchParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSSearchParams>() == 24);

pub type FSSearchParamsPtr = *mut FSSearchParams;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSCatalogBulkParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: IOCompletionUPP,
    pub ioResult: OSErr,
    pub containerChanged: Boolean,
    pub reserved: u8,
    pub iteratorFlags: FSIteratorFlags,
    pub iterator: FSIterator,
    pub container: *const FSRef,
    pub maximumItems: ItemCount,
    pub actualItems: ItemCount,
    pub whichInfo: FSCatalogInfoBitmap,
    pub catalogInfo: *mut FSCatalogInfo,
    pub refs: *mut FSRef,
    pub specs: *mut FSSpec,
    pub names: *mut HFSUniStr255,
    pub searchParams: *const FSSearchParams,
}
impl Default for FSCatalogBulkParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSCatalogBulkParam>() == 64);

pub type FSCatalogBulkParamPtr = *mut FSCatalogBulkParam;

pub type FSAllocationFlags = u16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSForkIOParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: IOCompletionUPP,
    pub ioResult: OSErr,
    pub reserved1: *mut c_void,
    pub reserved2: INTEGER,
    pub forkRefNum: INTEGER,
    pub reserved3: u8,
    pub permissions: i8,
    pub ref_: *const FSRef,
    pub buffer: Ptr,
    pub requestCount: u32,
    pub actualCount: u32,
    pub positionMode: u16,
    pub positionOffset: SInt64,
    pub allocationFlags: FSAllocationFlags,
    pub allocationAmount: UInt64,
    pub forkNameLength: UniCharCount,
    pub forkName: *const UniChar,
    pub forkIterator: CatPositionRec,
    pub outForkName: *mut HFSUniStr255,
}
impl Default for FSForkIOParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSForkIOParam>() == 92);

pub type FSForkIOParamPtr = *mut FSForkIOParam;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FSForkInfo {
    pub flags: i8,
    pub permissions: i8,
    pub volume: FSVolumeRefNum,
    pub reserved2: u32,
    pub nodeID: u32,
    pub forkID: u32,
    pub currentPosition: UInt64,
    pub logicalEOF: UInt64,
    pub physicalEOF: UInt64,
    pub process: UInt64,
}
impl Default for FSForkInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSForkInfo>() == 48);

pub type FSForkInfoPtr = *mut FSForkInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSForkCBInfoParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: IOCompletionUPP,
    pub ioResult: OSErr,
    pub desiredRefNum: INTEGER,
    pub volumeRefNum: INTEGER,
    pub iterator: INTEGER,
    pub actualRefNum: INTEGER,
    pub ref_: *mut FSRef,
    pub forkInfo: *mut FSForkInfo,
    pub forkName: *mut HFSUniStr255,
}
impl Default for FSForkCBInfoParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSForkCBInfoParam>() == 38);

pub type FSForkCBInfoParamPtr = *mut FSForkCBInfoParam;

pub type FSVolumeInfoBitmap = u32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FSVolumeInfo {
    pub createDate: UTCDateTime,
    pub modifyDate: UTCDateTime,
    pub backupDate: UTCDateTime,
    pub checkedDate: UTCDateTime,
    pub fileCount: u32,
    pub folderCount: u32,
    pub totalBytes: UInt64,
    pub freeBytes: UInt64,
    pub blockSize: u32,
    pub totalBlocks: u32,
    pub freeBlocks: u32,
    pub nextAllocation: u32,
    pub rsrcClumpSize: u32,
    pub dataClumpSize: u32,
    pub nextCatalogID: u32,
    pub finderInfo: [u8; 32],
    pub flags: u16,
    pub filesystemID: u16,
    pub signature: u16,
    pub driveNumber: u16,
    pub driverRefNum: INTEGER,
}
impl Default for FSVolumeInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSVolumeInfo>() == 126);

pub type FSVolumeInfoPtr = *mut FSVolumeInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FSVolumeInfoParam {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: IOCompletionUPP,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: FSVolumeRefNum,
    pub volumeIndex: u32,
    pub whichInfo: FSVolumeInfoBitmap,
    pub volumeInfo: *mut FSVolumeInfo,
    pub volumeName: *mut HFSUniStr255,
    pub ref_: *mut FSRef,
}
impl Default for FSVolumeInfoParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FSVolumeInfoParam>() == 44);

pub type FSVolumeInfoParamPtr = *mut FSVolumeInfoParam;

pub type DrvQElPtr = *mut DrvQEl;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct XVolumeParam {
    pub qLink: QElemPtr,
    pub qType: SInt16,
    pub ioTrap: SInt16,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: IOCompletionUPP,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: SInt16,
    pub ioXVersion: UInt32,
    pub ioVolIndex: SInt16,
    pub ioVCrDate: UInt32,
    pub ioVLsMod: UInt32,
    pub ioVAtrb: SInt16,
    pub ioVNmFls: UInt16,
    pub ioVBitMap: UInt16,
    pub ioAllocPtr: UInt16,
    pub ioVNmAlBlks: UInt16,
    pub ioVAlBlkSiz: UInt32,
    pub ioVClpSiz: UInt32,
    pub ioAlBlSt: UInt16,
    pub ioVNxtCNID: UInt32,
    pub ioVFrBlk: UInt16,
    pub ioVSigWord: UInt16,
    pub ioVDrvInfo: SInt16,
    pub ioVDRefNum: SInt16,
    pub ioVFSID: SInt16,
    pub ioVBkUp: UInt32,
    pub ioVSeqNum: SInt16,
    pub ioVWrCnt: UInt32,
    pub ioVFilCnt: UInt32,
    pub ioVDirCnt: UInt32,
    pub ioVFndrInfo: [SInt32; 8],
    pub ioVTotalBytes: UInt64,
    pub ioVFreeBytes: UInt64,
}
impl Default for XVolumeParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type XVolumeParamPtr = *mut XVolumeParam;

pub type FTErr = OSErr;

pub type FTDirection = u16;

pub type FTFlags = u32;

pub type FTAttributes = u16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FTRecord {
    pub procID: INTEGER,
    pub flags: FTFlags,
    pub errCode: FTErr,
    pub refCon: i32,
    pub userData: i32,
    pub defProc: ProcPtr,
    pub config: Ptr,
    pub oldConfig: Ptr,
    pub environsProc: ProcPtr,
    pub reserved1: i32,
    pub reserved2: i32,
    pub ftPrivate: Ptr,
    pub sendProc: ProcPtr,
    pub recvProc: ProcPtr,
    pub writeProc: ProcPtr,
    pub readProc: ProcPtr,
    pub owner: WindowPtr,
    pub direction: FTDirection,
    pub theReply: SFReply,
    pub writePtr: i32,
    pub readPtr: i32,
    pub theBuf: Ptr,
    pub bufSize: i32,
    pub autoRec: Str255,
    pub attributes: FTAttributes,
}
impl Default for FTRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type FTPtr = *mut FTRecord;

pub type FTHandle = *mut FTPtr;

pub type FileTransferDefUPP = UniversalProcPtr;
/// How a `FileTransferDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferDefProcInfo: ProcInfoType = 0x0000FEF0;
/// What the Toolbox takes for a `FileTransferDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferDefUPP(userRoutine: FileTransferDefProcPtr) -> FileTransferDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferDefProcPtr, FileTransferDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferDefProcPtr, ProcPtr>(userRoutine), uppFileTransferDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferDefUPP(userUPP: FileTransferDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferReadProcUPP = UniversalProcPtr;
/// How a `FileTransferReadProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferReadProcProcInfo: ProcInfoType = 0x00002FE0;
/// What the Toolbox takes for a `FileTransferReadProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferReadProcUPP(userRoutine: FileTransferReadProcProcPtr) -> FileTransferReadProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferReadProcProcPtr, FileTransferReadProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferReadProcProcPtr, ProcPtr>(userRoutine), uppFileTransferReadProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferReadProcUPP(userUPP: FileTransferReadProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferWriteProcUPP = UniversalProcPtr;
/// How a `FileTransferWriteProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferWriteProcProcInfo: ProcInfoType = 0x00002FE0;
/// What the Toolbox takes for a `FileTransferWriteProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferWriteProcUPP(userRoutine: FileTransferWriteProcProcPtr) -> FileTransferWriteProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferWriteProcProcPtr, FileTransferWriteProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferWriteProcProcPtr, ProcPtr>(userRoutine), uppFileTransferWriteProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferWriteProcUPP(userUPP: FileTransferWriteProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferSendProcUPP = UniversalProcPtr;
/// How a `FileTransferSendProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferSendProcProcInfo: ProcInfoType = 0x0000AFF0;
/// What the Toolbox takes for a `FileTransferSendProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferSendProcUPP(userRoutine: FileTransferSendProcProcPtr) -> FileTransferSendProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferSendProcProcPtr, FileTransferSendProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferSendProcProcPtr, ProcPtr>(userRoutine), uppFileTransferSendProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferSendProcUPP(userUPP: FileTransferSendProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferReceiveProcUPP = UniversalProcPtr;
/// How a `FileTransferReceiveProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferReceiveProcProcInfo: ProcInfoType = 0x0000EFF0;
/// What the Toolbox takes for a `FileTransferReceiveProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferReceiveProcUPP(userRoutine: FileTransferReceiveProcProcPtr) -> FileTransferReceiveProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferReceiveProcProcPtr, FileTransferReceiveProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferReceiveProcProcPtr, ProcPtr>(userRoutine), uppFileTransferReceiveProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferReceiveProcUPP(userUPP: FileTransferReceiveProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferEnvironsProcUPP = UniversalProcPtr;
/// How a `FileTransferEnvironsProcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferEnvironsProcProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `FileTransferEnvironsProcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferEnvironsProcUPP(userRoutine: FileTransferEnvironsProcProcPtr) -> FileTransferEnvironsProcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferEnvironsProcProcPtr, FileTransferEnvironsProcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferEnvironsProcProcPtr, ProcPtr>(userRoutine), uppFileTransferEnvironsProcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferEnvironsProcUPP(userUPP: FileTransferEnvironsProcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferNotificationUPP = UniversalProcPtr;
/// How a `FileTransferNotificationProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferNotificationProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `FileTransferNotificationProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferNotificationUPP(userRoutine: FileTransferNotificationProcPtr) -> FileTransferNotificationUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferNotificationProcPtr, FileTransferNotificationUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferNotificationProcPtr, ProcPtr>(userRoutine), uppFileTransferNotificationProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferNotificationUPP(userUPP: FileTransferNotificationUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FileTransferChooseIdleUPP = UniversalProcPtr;
/// How a `FileTransferChooseIdleProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFileTransferChooseIdleProcInfo: ProcInfoType = 0x00000000;
/// What the Toolbox takes for a `FileTransferChooseIdleProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFileTransferChooseIdleUPP(userRoutine: FileTransferChooseIdleProcPtr) -> FileTransferChooseIdleUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FileTransferChooseIdleProcPtr, FileTransferChooseIdleUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FileTransferChooseIdleProcPtr, ProcPtr>(userRoutine), uppFileTransferChooseIdleProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFileTransferChooseIdleUPP(userUPP: FileTransferChooseIdleUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FBCSearchSession = *mut OpaqueFBCSearchSession;

pub type FBCWordItem = *mut c_char;

pub type FBCWordList = *mut FBCWordItem;

pub type FBCCallbackProcPtr = ::core::option::Option<unsafe extern "C" fn(UInt16, f32, *mut c_void) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DTPBRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub ioTrap: INTEGER,
    pub ioCmdAddr: Ptr,
    pub ioCompletion: ProcPtr,
    pub ioResult: OSErr,
    pub ioNamePtr: StringPtr,
    pub ioVRefNum: INTEGER,
    pub ioDTRefNum: INTEGER,
    pub ioIndex: INTEGER,
    pub ioTagInfo: LONGINT,
    pub ioDTBuffer: Ptr,
    pub ioDTReqCount: LONGINT,
    pub ioDTActCount: LONGINT,
    pub filler1: SignedByte,
    pub ioIconType: SignedByte,
    pub filler2: INTEGER,
    pub ioDirID: LONGINT,
    pub ioFileCreator: OSType,
    pub ioFileType: OSType,
    pub ioFiller3: LONGINT,
    pub ioDTLgLen: LONGINT,
    pub ioDTPyLen: LONGINT,
    pub ioFiller4: [INTEGER; 14],
    pub ioAPPLParID: LONGINT,
}
impl Default for DTPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DTPBRec>() == 104);

pub type DTPBRecPtr = *mut DTPBRec;

pub type DTPBPtr = *mut DTPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FMetricRec {
    pub ascent: Fixed,
    pub descent: Fixed,
    pub leading: Fixed,
    pub widMax: Fixed,
    pub wTabHandle: Handle,
}
impl Default for FMetricRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMetricRec>() == 20);

/// FontAssoc ffAssoc;
/// WidTable ffWidthTab;
/// StyleTable ffStyTab;
/// KernTable ffKernTab;
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamRec {
    pub ffFlags: INTEGER,
    pub ffFamID: INTEGER,
    pub ffFirstChar: INTEGER,
    pub ffLastChar: INTEGER,
    pub ffAscent: INTEGER,
    pub ffDescent: INTEGER,
    pub ffLeading: INTEGER,
    pub ffWidMax: INTEGER,
    pub ffWTabOff: LONGINT,
    pub ffKernOff: LONGINT,
    pub ffStylOff: LONGINT,
    pub ffProperty: [INTEGER; 9],
    pub ffIntl: [INTEGER; 2],
    pub ffVersion: INTEGER,
}
impl Default for FamRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FamRec>() == 52);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct WidthTable {
    pub tabData: [Fixed; 256],
    pub tabFont: Handle,
    pub sExtra: LONGINT,
    pub style: LONGINT,
    pub fID: INTEGER,
    pub fSize: INTEGER,
    pub face: INTEGER,
    pub device: INTEGER,
    pub inNumer: Point,
    pub inDenom: Point,
    pub aFID: INTEGER,
    pub fHand: Handle,
    pub usedFam: Boolean,
    pub aFace: Byte,
    pub vOutput: INTEGER,
    pub hOutput: INTEGER,
    pub vFactor: INTEGER,
    pub hFactor: INTEGER,
    pub aSize: INTEGER,
    pub tabSize: INTEGER,
}
impl Default for WidthTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WidthTable>() == 1072);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FMInput {
    pub family: INTEGER,
    pub size: INTEGER,
    pub face: Style,
    pub needBits: Boolean,
    pub device: INTEGER,
    pub numer: Point,
    pub denom: Point,
}
impl Default for FMInput {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMInput>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FMOutput {
    /// 0x00
    pub errNum: INTEGER,
    /// 0x02
    pub fontHandle: Handle,
    /// 0x06
    pub bold: Byte,
    /// 0x07
    pub italic: Byte,
    /// 0x08
    pub ulOffset: Byte,
    /// 0x09
    pub ulShadow: Byte,
    /// 0x0A
    pub ulThick: Byte,
    /// 0x0B
    pub shadow: Byte,
    /// 0x0C
    pub extra: SignedByte,
    /// 0x0D
    pub ascent: Byte,
    /// 0x0E
    pub descent: Byte,
    /// 0x0F
    pub widMax: Byte,
    /// 0x10
    pub leading: SignedByte,
    /// 0x11
    pub unused: Byte,
    /// 0x12
    pub numer: Point,
    /// 0x16
    pub denom: Point,
}
impl Default for FMOutput {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMOutput>() == 26);

pub type FMOutPtr = *mut FMOutput;

/// more stuff is usually appended here ... bitImage, locTable, owTable
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontRec {
    pub fontType: INTEGER,
    pub firstChar: INTEGER,
    pub lastChar: INTEGER,
    pub widMax: INTEGER,
    pub kernMax: INTEGER,
    pub nDescent: INTEGER,
    pub fRectWidth: INTEGER,
    pub fRectHeight: INTEGER,
    pub owTLoc: INTEGER,
    pub ascent: INTEGER,
    pub descent: INTEGER,
    pub leading: INTEGER,
    pub rowWords: INTEGER,
}
impl Default for FontRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FontRec>() == 26);

pub type FamRecPtr = *mut FamRec;

pub type FamRecHandle = *mut FamRecPtr;

pub type WidthTablePtr = *mut WidthTable;

pub type WidthTableHandle = *mut WidthTablePtr;

pub type FMFontFamily = SInt16;

pub type FMFontStyle = SInt16;

pub type FMFontSize = SInt16;

pub type FMFont = UInt32;

pub type FMGeneration = UInt32;

pub type FMFilterSelector = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FMFontFamilyInstance {
    pub fontFamily: FMFontFamily,
    pub fontStyle: FMFontStyle,
}
impl Default for FMFontFamilyInstance {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMFontFamilyInstance>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FMFontFamilyIterator {
    pub reserved: [UInt32; 16],
}
impl Default for FMFontFamilyIterator {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMFontFamilyIterator>() == 64);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FMFontIterator {
    pub reserved: [UInt32; 16],
}
impl Default for FMFontIterator {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMFontIterator>() == 64);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FMFontFamilyInstanceIterator {
    pub reserved: [UInt32; 16],
}
impl Default for FMFontFamilyInstanceIterator {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMFontFamilyInstanceIterator>() == 64);

pub type FMFontFamilyCallbackFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(FMFontFamily, *mut c_void) -> OSStatus>;

pub type FMFontCallbackFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(FMFont, *mut c_void) -> OSStatus>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct FMFilter {
    pub format: UInt32,
    pub selector: FMFilterSelector,
    pub filter: FMFilter_filter,
}
impl Default for FMFilter {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FMFilter>() == 78);

pub type FNSFontReference = *mut OpaqueFNSFontReference;

pub type FNSFontProfile = *mut OpaqueFNSFontProfile;

pub type FNSMatchOptions = UInt32;

pub type FNSObjectVersion = UInt32;

pub type FNSFeatureFlags = UInt32;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FNSSysInfo {
    pub iSysInfoVersion: FNSObjectVersion,
    pub oFeatures: FNSFeatureFlags,
    pub oCurRefVersion: FNSObjectVersion,
    pub oMinRefVersion: FNSObjectVersion,
    pub oCurProfileVersion: FNSObjectVersion,
    pub oMinProfileVersion: FNSObjectVersion,
    pub oFontSyncVersion: UInt16,
}
impl Default for FNSSysInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type fract = i32;

pub type gxColorValue = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPoint {
    pub x: Fixed,
    pub y: Fixed,
}
impl Default for gxPoint {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPoint>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPolar {
    pub radius: Fixed,
    pub angle: Fixed,
}
impl Default for gxPolar {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPolar>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxMapping {
    pub map: [[Fixed; 3]; 3],
}
impl Default for gxMapping {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxMapping>() == 36);

pub type gxGraphicsOpcode = u8;

pub type gxGlyphcode = u16;

pub type gxWindowPtr = WindowPtr;

pub type gxEditShapeFlag = i32;

pub type gxTranslationOption = i32;

pub type gxTranslationStatistic = i32;

pub type gxGraphicsClient = *mut OpaquegxGraphicsClient;

pub type gxClientAttribute = i32;

pub type gxGraphicsError = i32;

pub type gxGraphicsWarning = i32;

pub type gxGraphicsNotice = i32;

pub type gxUserErrorProcPtr = ::core::option::Option<unsafe extern "C" fn(gxGraphicsError, i32)>;

pub type gxUserErrorFunction = gxUserErrorProcPtr;

pub type gxUserWarningProcPtr = ::core::option::Option<unsafe extern "C" fn(gxGraphicsWarning, i32)>;

pub type gxUserWarningFunction = gxUserWarningProcPtr;

pub type gxUserNoticeProcPtr = ::core::option::Option<unsafe extern "C" fn(gxGraphicsNotice, i32)>;

pub type gxUserNoticeFunction = gxUserNoticeProcPtr;

pub type gxDrawError = i32;

pub type gxValidationLevel = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxFlattenHeader {
    pub version: Fixed,
    pub flatFlags: u8,
}
impl Default for gxFlattenHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxFlattenHeader>() == 6);

pub type gxShape = *mut OpaquegxShape;

pub type gxShapeType = i32;

pub type gxShapeFill = i32;

pub type gxShapeAttribute = i32;

pub type gxFlattenFlag = i32;

pub type gxSpoolCommand = i32;

pub type gxSpoolProcPtr = ::core::option::Option<unsafe extern "C" fn(gxSpoolCommand, *mut gxSpoolBlock) -> i32>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxSpoolBlock {
    pub spoolProcedure: gxSpoolProcPtr,
    pub buffer: *mut c_void,
    pub bufferSize: i32,
    pub count: i32,
    pub operationSize: i32,
    pub operationOffset: i32,
    pub lastTypeOpcode: gxGraphicsOpcode,
    pub currentOperation: gxGraphicsOpcode,
    pub currentOperand: gxGraphicsOpcode,
    pub compressed: u8,
}
impl Default for gxSpoolBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxSpoolBlock>() == 28);

pub type gxShapePart = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxHitTestInfo {
    pub what: gxShapePart,
    pub index: i32,
    pub distance: Fixed,
    pub which: gxShape,
    pub containerPicture: gxShape,
    pub containerIndex: i32,
    pub totalIndex: i32,
}
impl Default for gxHitTestInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxHitTestInfo>() == 28);

pub type gxStyle = *mut OpaquegxStyle;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxCMYKColor {
    pub cyan: gxColorValue,
    pub magenta: gxColorValue,
    pub yellow: gxColorValue,
    pub black: gxColorValue,
}
impl Default for gxCMYKColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxCMYKColor>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxRGBColor {
    pub red: gxColorValue,
    pub green: gxColorValue,
    pub blue: gxColorValue,
}
impl Default for gxRGBColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxRGBColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxRGBAColor {
    pub red: gxColorValue,
    pub green: gxColorValue,
    pub blue: gxColorValue,
    pub alpha: gxColorValue,
}
impl Default for gxRGBAColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxRGBAColor>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxHSVColor {
    pub hue: gxColorValue,
    pub saturation: gxColorValue,
    pub value: gxColorValue,
}
impl Default for gxHSVColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxHSVColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxHLSColor {
    pub hue: gxColorValue,
    pub lightness: gxColorValue,
    pub saturation: gxColorValue,
}
impl Default for gxHLSColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxHLSColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxXYZColor {
    pub x: gxColorValue,
    pub y: gxColorValue,
    pub z: gxColorValue,
}
impl Default for gxXYZColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxXYZColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxYXYColor {
    pub capY: gxColorValue,
    pub x: gxColorValue,
    pub y: gxColorValue,
}
impl Default for gxYXYColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxYXYColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxLUVColor {
    pub l: gxColorValue,
    pub u: gxColorValue,
    pub v: gxColorValue,
}
impl Default for gxLUVColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLUVColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxLABColor {
    pub l: gxColorValue,
    pub a: gxColorValue,
    pub b: gxColorValue,
}
impl Default for gxLABColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLABColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxYIQColor {
    pub y: gxColorValue,
    pub i: gxColorValue,
    pub q: gxColorValue,
}
impl Default for gxYIQColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxYIQColor>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxGrayAColor {
    pub gray: gxColorValue,
    pub alpha: gxColorValue,
}
impl Default for gxGrayAColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxGrayAColor>() == 4);

pub type gxColorIndex = i32;

pub type gxColorSet = *mut OpaquegxColorSet;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxIndexedColor {
    pub index: gxColorIndex,
    pub set: gxColorSet,
}
impl Default for gxIndexedColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxIndexedColor>() == 8);

pub type gxColorProfile = *mut OpaquegxColorProfile;

pub type gxColorSpace = i32;

pub type gxColorPackingTypes = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union gxSetColor {
    pub cmyk: gxCMYKColor,
    pub rgb: gxRGBColor,
    pub rgba: gxRGBAColor,
    pub hsv: gxHSVColor,
    pub hls: gxHLSColor,
    pub xyz: gxXYZColor,
    pub yxy: gxYXYColor,
    pub luv: gxLUVColor,
    pub lab: gxLABColor,
    pub yiq: gxYIQColor,
    pub gray: gxColorValue,
    pub graya: gxGrayAColor,
    pub pixel16: u16,
    pub pixel32: u32,
    pub component: [gxColorValue; 4],
}
impl Default for gxSetColor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxSetColor>() == 8);

pub type gxInk = *mut OpaquegxInk;

pub type gxInkAttribute = i32;

pub type gxComponentMode = u8;

pub type gxComponentFlag = u8;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxTransferComponent {
    pub mode: gxComponentMode,
    pub flags: gxComponentFlag,
    pub sourceMinimum: gxColorValue,
    pub sourceMaximum: gxColorValue,
    pub deviceMinimum: gxColorValue,
    pub deviceMaximum: gxColorValue,
    pub clampMinimum: gxColorValue,
    pub clampMaximum: gxColorValue,
    pub operand: gxColorValue,
}
impl Default for gxTransferComponent {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxTransferComponent>() == 16);

pub type gxTransferFlag = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxTransferMode {
    pub space: gxColorSpace,
    pub set: gxColorSet,
    pub profile: gxColorProfile,
    pub sourceMatrix: [[Fixed; 4]; 5],
    pub deviceMatrix: [[Fixed; 4]; 5],
    pub resultMatrix: [[Fixed; 4]; 5],
    pub flags: gxTransferFlag,
    pub component: [gxTransferComponent; 4],
}
impl Default for gxTransferMode {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxTransferMode>() == 320);

pub type gxTransform = *mut OpaquegxTransform;

pub type gxViewPort = *mut OpaquegxViewPort;

pub type gxDotType = i32;

pub type gxTintType = i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct gxHalftone { _opaque: [u8; 52] }

pub type gxPortAttribute = i32;

pub type gxViewDevice = *mut OpaquegxViewDevice;

pub type gxDeviceAttribute = i32;

pub type gxViewGroup = *mut OpaquegxViewGroup;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxLine {
    pub first: gxPoint,
    pub last: gxPoint,
}
impl Default for gxLine {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLine>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxCurve {
    pub first: gxPoint,
    pub control: gxPoint,
    pub last: gxPoint,
}
impl Default for gxCurve {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxCurve>() == 24);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxRectangle {
    pub left: Fixed,
    pub top: Fixed,
    pub right: Fixed,
    pub bottom: Fixed,
}
impl Default for gxRectangle {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxRectangle>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPolygon {
    pub vectors: i32,
    pub vector: [gxPoint; 1],
}
impl Default for gxPolygon {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPolygon>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPolygons {
    pub contours: i32,
    pub contour: [gxPolygon; 1],
}
impl Default for gxPolygons {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPolygons>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPath {
    pub vectors: i32,
    pub controlBits: [i32; 1],
    pub vector: [gxPoint; 1],
}
impl Default for gxPath {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPath>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPaths {
    pub contours: i32,
    pub contour: [gxPath; 1],
}
impl Default for gxPaths {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPaths>() == 20);

pub type gxStyleAttribute = i32;

pub type gxCapAttribute = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxCapRecord {
    pub attributes: gxCapAttribute,
    pub startCap: gxShape,
    pub endCap: gxShape,
}
impl Default for gxCapRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxCapRecord>() == 12);

pub type gxJoinAttribute = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxJoinRecord {
    pub attributes: gxJoinAttribute,
    pub join: gxShape,
    pub miter: Fixed,
}
impl Default for gxJoinRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxJoinRecord>() == 12);

pub type gxDashAttribute = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxDashRecord {
    pub attributes: gxDashAttribute,
    pub dash: gxShape,
    pub advance: Fixed,
    pub phase: fract,
    pub scale: Fixed,
}
impl Default for gxDashRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxDashRecord>() == 20);

pub type gxPatternAttribute = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxPatternRecord {
    pub attributes: gxPatternAttribute,
    pub pattern: gxShape,
    pub u: gxPoint,
    pub v: gxPoint,
}
impl Default for gxPatternRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPatternRecord>() == 24);

pub type gxContourDirection = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxBitmap {
    pub image: *mut c_char,
    pub width: i32,
    pub height: i32,
    pub rowBytes: i32,
    pub pixelSize: i32,
    pub space: gxColorSpace,
    pub set: gxColorSet,
    pub profile: gxColorProfile,
}
impl Default for gxBitmap {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxBitmap>() == 32);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxLongRectangle {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
impl Default for gxLongRectangle {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLongRectangle>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxBitmapDataSourceAlias {
    pub fileOffset: u32,
    pub aliasRecordSize: u32,
    pub aliasRecord: [u8; 1],
}
impl Default for gxBitmapDataSourceAlias {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxBitmapDataSourceAlias>() == 10);

pub type gxByteOffset = i32;

pub type gxLayoutOptionsFlags = u32;

pub type gxBaselineDeltas = [Fixed; 32];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxLineBaselineRecord {
    pub deltas: gxBaselineDeltas,
}
impl Default for gxLineBaselineRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLineBaselineRecord>() == 128);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxLayoutOptions {
    pub width: Fixed,
    pub flush: fract,
    pub just: fract,
    pub flags: gxLayoutOptionsFlags,
    pub baselineRec: *mut gxLineBaselineRecord,
}
impl Default for gxLayoutOptions {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLayoutOptions>() == 20);

pub type gxTextAttribute = i32;

pub type gxLayerFlag = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxFaceLayer {
    pub outlineFill: gxShapeFill,
    pub flags: gxLayerFlag,
    pub outlineStyle: gxStyle,
    pub outlineTransform: gxTransform,
    pub boldOutset: gxPoint,
}
impl Default for gxFaceLayer {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxFaceLayer>() == 24);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct gxTextFace {
    pub faceLayers: i32,
    pub advanceMapping: gxMapping,
    pub gxFaceLayer: [gxFaceLayer; 1],
}
impl Default for gxTextFace {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxTextFace>() == 64);

pub type gxFont = *mut OpaquegxFont;

pub type gxFontVariationTag = i32;

pub type gxFontDescriptorTag = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxFontVariation {
    pub name: gxFontVariationTag,
    pub value: Fixed,
}
impl Default for gxFontVariation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxFontVariation>() == 8);

pub type gxFontDescriptor = gxFontVariation;

pub type gxFontName = i32;

pub type gxFontFeature = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxFontFeatureSetting {
    pub setting: u16,
    pub nameID: u16,
}
impl Default for gxFontFeatureSetting {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxFontFeatureSetting>() == 4);

pub type gxFontFeatureFlag = i32;

pub type gxFontPlatform = i32;

pub type gxFontScript = i32;

pub type gxFontLanguage = i32;

pub type gxFontFormatTag = i32;

pub type gxFontStorageTag = i32;

pub type gxFontStorageReference = *mut c_void;

pub type gxFontTableTag = i32;

pub type gxFontAttribute = i32;

pub type gxBaselineType = u32;

pub type gxRunControlFlags = u32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxRunControls {
    pub flags: gxRunControlFlags,
    pub beforeWithStreamShift: Fixed,
    pub afterWithStreamShift: Fixed,
    pub crossStreamShift: Fixed,
    pub imposedWidth: Fixed,
    pub track: Fixed,
    pub hangingInhibitFactor: fract,
    pub kerningInhibitFactor: fract,
    pub decompositionAdjustmentFactor: Fixed,
    pub baselineType: gxBaselineType,
}
impl Default for gxRunControls {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxRunControls>() == 40);

pub type gxDirectionOverride = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxKerningAdjustmentFactors {
    pub scaleFactor: fract,
    pub adjustmentPointSizeFactor: Fixed,
}
impl Default for gxKerningAdjustmentFactors {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxKerningAdjustmentFactors>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxKerningAdjustment {
    pub firstGlyph: gxGlyphcode,
    pub secondGlyph: gxGlyphcode,
    pub withStreamFactors: gxKerningAdjustmentFactors,
    pub crossStreamFactors: gxKerningAdjustmentFactors,
}
impl Default for gxKerningAdjustment {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxKerningAdjustment>() == 20);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxGlyphSubstitution {
    pub originalGlyph: gxGlyphcode,
    pub substituteGlyph: gxGlyphcode,
}
impl Default for gxGlyphSubstitution {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxGlyphSubstitution>() == 4);

pub type gxRunFeatureSelector = u16;

pub type gxRunFeatureType = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxRunFeature {
    pub featureType: gxRunFeatureType,
    pub featureSelector: gxRunFeatureSelector,
}
impl Default for gxRunFeature {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxRunFeature>() == 4);

pub type gxJustificationPriority = u8;

pub type gxJustificationFlags = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxWidthDeltaRecord {
    pub beforeGrowLimit: Fixed,
    pub beforeShrinkLimit: Fixed,
    pub afterGrowLimit: Fixed,
    pub afterShrinkLimit: Fixed,
    pub growFlags: gxJustificationFlags,
    pub shrinkFlags: gxJustificationFlags,
}
impl Default for gxWidthDeltaRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxWidthDeltaRecord>() == 20);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxPriorityJustificationOverride {
    pub deltas: [gxWidthDeltaRecord; 4],
}
impl Default for gxPriorityJustificationOverride {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxPriorityJustificationOverride>() == 80);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxGlyphJustificationOverride {
    pub glyph: gxGlyphcode,
    pub override_: gxWidthDeltaRecord,
}
impl Default for gxGlyphJustificationOverride {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxGlyphJustificationOverride>() == 22);

pub type gxHighlightType = u32;

pub type gxCaretType = u32;

pub type gxLayoutOffsetState = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct gxLayoutHitInfo {
    pub firstPartialDist: Fixed,
    pub lastPartialDist: Fixed,
    pub hitSideOffset: gxByteOffset,
    pub nonHitSideOffset: gxByteOffset,
    pub leadingEdge: Boolean,
    pub inLoose: Boolean,
}
impl Default for gxLayoutHitInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<gxLayoutHitInfo>() == 18);

pub type gxTag = *mut OpaquegxTag;

pub type gxUserViewPortFilterProcPtr = ::core::option::Option<unsafe extern "C" fn(gxShape, gxViewPort, i32)>;

pub type gxUserViewPortFilter = gxUserViewPortFilterProcPtr;

pub type gxShapeSpoolProcPtr = ::core::option::Option<unsafe extern "C" fn(gxShape, *mut c_void) -> OSErr>;

pub type gxShapeSpoolFunction = gxShapeSpoolProcPtr;

pub type SelectorFunctionUPP = UniversalProcPtr;
/// How a `SelectorFunctionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSelectorFunctionProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `SelectorFunctionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSelectorFunctionUPP(userRoutine: SelectorFunctionProcPtr) -> SelectorFunctionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SelectorFunctionProcPtr, SelectorFunctionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SelectorFunctionProcPtr, ProcPtr>(userRoutine), uppSelectorFunctionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSelectorFunctionUPP(userUPP: SelectorFunctionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type HIDUsage = UInt32;

pub type HIDReportType = UInt32;

pub type HIDPreparsedDataRef = *mut OpaqueHIDPreparsedDataRef;

pub type HIDDeviceConnectionRef = *mut OpaqueHIDDeviceConnectionRef;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDUsageAndPage {
    pub usage: HIDUsage,
    pub usagePage: HIDUsage,
}
impl Default for HIDUsageAndPage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIDUsageAndPage>() == 8);

pub type HIDUsageAndPagePtr = *mut HIDUsageAndPage;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDCaps {
    pub usage: HIDUsage,
    pub usagePage: HIDUsage,
    pub inputReportByteLength: UInt32,
    pub outputReportByteLength: UInt32,
    pub featureReportByteLength: UInt32,
    pub numberCollectionNodes: UInt32,
    pub numberInputButtonCaps: UInt32,
    pub numberInputValueCaps: UInt32,
    pub numberOutputButtonCaps: UInt32,
    pub numberOutputValueCaps: UInt32,
    pub numberFeatureButtonCaps: UInt32,
    pub numberFeatureValueCaps: UInt32,
}
impl Default for HIDCaps {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIDCaps>() == 48);

pub type HIDCapsPtr = *mut HIDCaps;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDCollectionNode {
    pub collectionUsage: HIDUsage,
    pub collectionUsagePage: HIDUsage,
    pub parent: UInt32,
    pub numberOfChildren: UInt32,
    pub nextSibling: UInt32,
    pub firstChild: UInt32,
}
impl Default for HIDCollectionNode {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIDCollectionNode>() == 24);

pub type HIDCollectionNodePtr = *mut HIDCollectionNode;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HIDButtonCaps {
    pub usagePage: HIDUsage,
    pub reportID: UInt32,
    pub bitField: UInt32,
    pub collection: UInt32,
    pub collectionUsage: HIDUsage,
    pub collectionUsagePage: HIDUsage,
    pub isRange: Boolean,
    pub isStringRange: Boolean,
    pub isDesignatorRange: Boolean,
    pub isAbsolute: Boolean,
    pub u: HIDButtonCaps_u,
}
impl Default for HIDButtonCaps {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIDButtonCaps>() == 52);

pub type HIDButtonCapsPtr = *mut HIDButtonCaps;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HIDValueCaps {
    pub usagePage: HIDUsage,
    pub reportID: UInt32,
    pub bitField: UInt32,
    pub collection: UInt32,
    pub collectionUsage: HIDUsage,
    pub collectionUsagePage: HIDUsage,
    pub isRange: Boolean,
    pub isStringRange: Boolean,
    pub isDesignatorRange: Boolean,
    pub isAbsolute: Boolean,
    pub bitSize: UInt32,
    pub reportCount: UInt32,
    pub logicalMin: SInt32,
    pub logicalMax: SInt32,
    pub physicalMin: SInt32,
    pub physicalMax: SInt32,
    pub u: HIDValueCaps_u,
}
impl Default for HIDValueCaps {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIDValueCaps>() == 76);

pub type HIDValueCapsPtr = *mut HIDValueCaps;

pub type HIDGetDeviceInfoProcPtr = ::core::option::Option<unsafe extern "C" fn(UInt32, *mut c_void, *mut UInt32) -> OSStatus>;

pub type HIDGetHIDDescriptorProcPtr = ::core::option::Option<unsafe extern "C" fn(UInt32, UInt32, *mut c_void, *mut UInt32) -> OSStatus>;

pub type HIDOpenDeviceProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut HIDDeviceConnectionRef, UInt32, UInt32) -> OSStatus>;

pub type HIDCloseDeviceProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef) -> OSStatus>;

pub type HIDReportHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void, UInt32, UInt32)>;

pub type HIDInstallReportHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, HIDReportHandlerProcPtr, UInt32) -> OSStatus>;

pub type HIDRemoveReportHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef) -> OSStatus>;

pub type HIDCallPreviousReportHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, *mut c_void, UInt32) -> OSStatus>;

pub type HIDGetReportProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, UInt32, HIDReportHandlerProcPtr, UInt32) -> OSStatus>;

pub type HIDSetReportProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, UInt32, *mut c_void, ByteCount) -> OSStatus>;

pub type HIDControlDeviceProcPtr = ::core::option::Option<unsafe extern "C" fn(HIDDeviceConnectionRef, UInt32, *mut c_void) -> OSStatus>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HIDDeviceDispatchTable {
    pub dispatchTableCurrentVersion: UInt32,
    pub dispatchTableOldestVersion: UInt32,
    pub vendorID: UInt32,
    pub vendorSpecific: UInt32,
    pub reserved: UInt32,
    pub pHIDGetDeviceInfo: HIDGetDeviceInfoProcPtr,
    pub pHIDGetHIDDescriptor: HIDGetHIDDescriptorProcPtr,
    pub pHIDOpenDevice: HIDOpenDeviceProcPtr,
    pub pHIDCloseDevice: HIDCloseDeviceProcPtr,
    pub pHIDInstallReportHandler: HIDInstallReportHandlerProcPtr,
    pub pHIDRemoveReportHandler: HIDRemoveReportHandlerProcPtr,
    pub pHIDCallPreviousReportHandler: HIDCallPreviousReportHandlerProcPtr,
    pub pHIDGetReport: HIDGetReportProcPtr,
    pub pHIDSetReport: HIDSetReportProcPtr,
    pub pHIDControlDevice: HIDControlDeviceProcPtr,
}
impl Default for HIDDeviceDispatchTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HIDDeviceDispatchTable>() == 60);

pub type HRReference = *mut OpaqueHRReference;

pub type HRScrollbarState = SInt16;

pub type URLSourceType = UInt16;

pub type HRWasURLVisitedProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const c_char, *mut c_void) -> Boolean>;

pub type HRNewURLProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const c_char, *const c_char, Boolean, *mut c_void) -> OSStatus>;

pub type HRURLToFSSpecProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*const c_char, *const c_char, *mut FSSpec, URLSourceType, *mut c_void) -> OSStatus>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HMStringResType {
    pub hmmResID: INTEGER,
    pub hmmIndex: INTEGER,
}
impl Default for HMStringResType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HMStringResType>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HMMessageRecord {
    pub hmmHelpType: INTEGER,
    pub u: HMMessageRecord_u,
}
impl Default for HMMessageRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HMMessageRecord>() == 258);

pub type HMMessageRecPtr = *mut HMMessageRecord;

pub type IconActionUPP = ProcPtr;

pub type IconGetterUPP = ProcPtr;

pub type IconSelectorValue = u32;

pub type IconAlignmentType = i16;

pub type IconTransformType = i16;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct CIcon {
    pub iconPMap: PixMap,
    pub iconMask: BitMap,
    pub iconBMap: BitMap,
    pub iconData: Handle,
    pub iconMaskData: [i16; 1],
}
impl Default for CIcon {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CIcon>() == 84);

pub type CIconPtr = *mut CIcon;

pub type CIconHandle = *mut CIconPtr;

pub type IconRef = *mut OpaqueIconRef;

pub type IconSuiteRef = Handle;

pub type IconServicesUsageFlags = UInt32;

/// One icon in an 'icns' icon family.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconFamilyElement {
    pub elementType: OSType,
    pub elementSize: Size,
    pub elementData: [UInt8; 1],
}
impl Default for IconFamilyElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<IconFamilyElement>() == 10);

/// An 'icns' resource: the icons of one family, of every size and depth.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconFamilyResource {
    pub resourceType: OSType,
    pub resourceSize: Size,
    pub elements: [IconFamilyElement; 1],
}
impl Default for IconFamilyResource {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<IconFamilyResource>() == 18);

pub type IconFamilyPtr = *mut IconFamilyResource;

pub type IconFamilyHandle = *mut IconFamilyPtr;

pub type ISpEventProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut EventRecord) -> Boolean>;

pub type ISpButtonData = u32;

pub type ISpDPadData = u32;

pub type ISpDeviceReference = *mut ISpDevicePrivate;

pub type ISpElementReference = *mut ISpElementPrivate;

pub type ISpElementListReference = *mut ISpElementListPrivate;

pub type ISpDeviceClass = OSType;

pub type ISpDeviceIdentifier = OSType;

pub type ISpElementLabel = OSType;

pub type ISpElementKind = OSType;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpDeviceDefinition {
    pub deviceName: Str63,
    pub theDeviceClass: ISpDeviceClass,
    pub theDeviceIdentifier: ISpDeviceIdentifier,
    pub permanentId: UInt32,
    pub flags: UInt32,
    pub reserved1: UInt32,
    pub reserved2: UInt32,
    pub reserved3: UInt32,
}
impl Default for ISpDeviceDefinition {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ISpDeviceDefinition>() == 92);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpElementInfo {
    pub theLabel: ISpElementLabel,
    pub theKind: ISpElementKind,
    pub theString: Str63,
    pub reserved1: UInt32,
    pub reserved2: UInt32,
}
impl Default for ISpElementInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ISpElementInfo>() == 80);

pub type ISpElementInfoPtr = *mut ISpElementInfo;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpButtonConfigurationInfo {
    pub id: UInt32,
}
impl Default for ISpButtonConfigurationInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ISpButtonConfigurationInfo>() == 4);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpDPadConfigurationInfo {
    pub id: UInt32,
    pub fourWayPad: Boolean,
}
impl Default for ISpDPadConfigurationInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpAxisConfigurationInfo {
    pub SymetricAxis: Boolean,
}
impl Default for ISpAxisConfigurationInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ISpAxisConfigurationInfo>() == 1);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpMovementData {
    pub xAxis: UInt32,
    pub yAxis: UInt32,
    pub direction: UInt32,
}
impl Default for ISpMovementData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ISpMovementData>() == 12);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ISpElementEvent {
    pub when: AbsoluteTime,
    pub element: ISpElementReference,
    pub refCon: UInt32,
    pub data: UInt32,
}
impl Default for ISpElementEvent {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ISpElementEvent>() == 20);

pub type ISpElementEventPtr = *mut ISpElementEvent;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ISpNeed {
    pub name: Str63,
    pub iconSuiteResourceId: INTEGER,
    pub theKind: ISpElementKind,
    pub theLabel: ISpElementLabel,
    pub flags: UInt32,
    pub emulateHow: UInt32,
    pub emulationData1: UInt32,
    pub emulationData2: UInt32,
}
impl Default for ISpNeed {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICDirSpec {
    pub vRefNum: INTEGER,
    pub dirID: i32,
}
impl Default for ICDirSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICDirSpec>() == 6);

pub type ICDirSpecArray = [ICDirSpec; 4];

pub type ICDirSpecArrayPtr = *mut ICDirSpec;

pub type ICAttr = i32;

pub type ICError = i32;

pub type ICInstance = Ptr;

pub type ICPerm = u8;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICConfigRef {
    pub manufacturer: OSType,
}
impl Default for ICConfigRef {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICConfigRef>() == 4);

pub type ICConfigRefPtr = *mut ICConfigRef;

pub type ICConfigRefHandle = *mut *mut ICConfigRef;

pub type ICProfileID = i32;

pub type ICProfileIDPtr = *mut i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICFontRecord {
    pub size: INTEGER,
    pub face: Style,
    pub pad: c_char,
    pub font: Str255,
}
impl Default for ICFontRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICFontRecord>() == 260);

pub type ICFontRecordPtr = *mut ICFontRecord;

pub type ICFontRecordHandle = *mut *mut ICFontRecord;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICCharTable {
    pub net_to_mac: [u8; 256],
    pub mac_to_net: [u8; 256],
    pub _align: [u16; 0],
}
impl Default for ICCharTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICCharTable>() == 512);

pub type ICCharTablePtr = *mut ICCharTable;

pub type ICCharTableHandle = *mut *mut ICCharTable;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICAppSpec {
    pub fCreator: OSType,
    pub name: Str63,
}
impl Default for ICAppSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICAppSpec>() == 68);

pub type ICAppSpecPtr = *mut ICAppSpec;

pub type ICAppSpecHandle = *mut *mut ICAppSpec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICAppSpecList {
    pub numberOfItems: INTEGER,
    pub appSpecs: [ICAppSpec; 1],
}
impl Default for ICAppSpecList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICAppSpecList>() == 70);

pub type ICAppSpecListPtr = *mut ICAppSpecList;

pub type ICAppSpecListHandle = *mut *mut ICAppSpecList;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICFileSpec {
    pub vol_name: Str31,
    pub vol_creation_date: i32,
    pub fss: FSSpec,
    pub alias: AliasRecord,
}
impl Default for ICFileSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICFileSpec>() == 112);

pub type ICFileSpecPtr = *mut ICFileSpec;

pub type ICFileSpecHandle = *mut *mut ICFileSpec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICMapEntry {
    pub total_length: INTEGER,
    pub fixed_length: INTEGER,
    pub version: INTEGER,
    pub file_type: OSType,
    pub file_creator: OSType,
    pub post_creator: OSType,
    pub flags: i32,
    pub extension: Str255,
    pub creator_app_name: Str255,
    pub post_app_name: Str255,
    pub MIME_type: Str255,
    pub entry_name: Str255,
}
impl Default for ICMapEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICMapEntry>() == 1302);

pub type ICMapEntryPtr = *mut ICMapEntry;

pub type ICMapEntryHandle = *mut *mut ICMapEntry;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICServiceEntry {
    pub name: Str255,
    pub port: INTEGER,
    pub flags: INTEGER,
}
impl Default for ICServiceEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICServiceEntry>() == 260);

pub type ICServiceEntryPtr = *mut ICServiceEntry;

pub type ICServiceEntryHandle = *mut *mut ICServiceEntry;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ICServices {
    pub count: INTEGER,
    pub services: [ICServiceEntry; 1],
}
impl Default for ICServices {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICServices>() == 262);

pub type ICServicesPtr = *mut ICServices;

pub type ICServicesHandle = *mut *mut ICServices;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intl0Rec {
    pub decimalPt: Byte,
    pub thousSep: Byte,
    pub listSep: Byte,
    pub currSym1: Byte,
    pub currSym2: Byte,
    pub currSym3: Byte,
    pub currFmt: Byte,
    pub dateOrder: Byte,
    pub shrtDateFmt: Byte,
    pub dateSep: Byte,
    pub timeCycle: Byte,
    pub timeFmt: Byte,
    pub mornStr: LONGINT,
    pub eveStr: LONGINT,
    pub timeSep: Byte,
    pub time1Suff: Byte,
    pub time2Suff: Byte,
    pub time3Suff: Byte,
    pub time4Suff: Byte,
    pub time5Suff: Byte,
    pub time6Suff: Byte,
    pub time7Suff: Byte,
    pub time8Suff: Byte,
    pub metricSys: Byte,
    pub intl0Vers: INTEGER,
}
impl Default for Intl0Rec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Intl0Rec>() == 32);

pub type Intl0Ptr = *mut Intl0Rec;

pub type Intl0Hndl = *mut Intl0Ptr;

pub type STRING15 = [Byte; 16];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intl1Rec {
    pub days: [STRING15; 7],
    pub months: [STRING15; 12],
    pub suppressDay: Byte,
    pub lngDateFmt: Byte,
    pub dayLeading0: Byte,
    pub abbrLen: Byte,
    pub st0: LONGINT,
    pub st1: LONGINT,
    pub st2: LONGINT,
    pub st3: LONGINT,
    pub st4: LONGINT,
    pub intl1Vers: INTEGER,
    pub localRtn: INTEGER,
}
impl Default for Intl1Rec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Intl1Rec>() == 332);

pub type Intl1Ptr = *mut Intl1Rec;

pub type Intl1Hndl = *mut Intl1Ptr;

pub type LongDateTime = comp;

pub type DateForm = SignedByte;

pub type JMClientData = *mut c_void;

pub type JMTextEncoding = TextEncoding;

pub type JMFrameRef = *mut JMFrame;

pub type JMTextRef = *mut JMText;

pub type JMAppletViewerRef = *mut JMAppletViewer;

pub type JMAppletLocatorRef = *mut JMAppletLocator;

pub type JMAWTContextRef = *mut JMAWTContext;

pub type JMSessionRef = *mut JMSession;

pub type JMVerifierOptions = u32;

pub type JMProxyType = u32;

pub type JMNetworkSecurityOptions = u32;

pub type JMFileSystemOptions = u32;

pub type JMRuntimeOptions = u32;

pub type JMFrameKind = u32;

pub type ReorderRequest = u32;

pub type JMLocatorErrors = u32;

pub type JMConsoleProcPtr = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, *const c_char, UInt32)>;

pub type JMConsoleReadProcPtr = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, *mut c_char, SInt32) -> SInt32>;

pub type JMExitProcPtr = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, i32) -> Boolean>;

pub type JMAuthenticateURLProcPtr = ::core::option::Option<unsafe extern "C" fn(JMSessionRef, *const c_char, *const c_char, *mut c_char, *mut c_char) -> Boolean>;

pub type JMLowMemoryProcPtr = ::core::option::Option<unsafe extern "C" fn(JMSessionRef) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMSessionCallbacks {
    pub fVersion: UInt32,
    pub fStandardOutput: JMConsoleProcPtr,
    pub fStandardError: JMConsoleProcPtr,
    pub fStandardIn: JMConsoleReadProcPtr,
    pub fExitProc: JMExitProcPtr,
    pub fAuthenticateProc: JMAuthenticateURLProcPtr,
    pub fLowMemProc: JMLowMemoryProcPtr,
}
impl Default for JMSessionCallbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMSessionCallbacks>() == 28);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JMProxyInfo {
    pub useProxy: Boolean,
    pub proxyHost: [c_char; 255],
    pub proxyPort: UInt16,
}
impl Default for JMProxyInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMProxyInfo>() == 258);

pub type JMSetFrameSizeProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, *const Rect)>;

pub type JMFrameInvalRectProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, *const Rect)>;

pub type JMFrameShowHideProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, Boolean)>;

pub type JMSetTitleProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, JMTextRef)>;

pub type JMCheckUpdateProcPtr = ::core::option::Option<unsafe extern "C" fn(JMFrameRef)>;

pub type JMReorderFrame = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, ReorderRequest)>;

pub type JMSetResizeable = ::core::option::Option<unsafe extern "C" fn(JMFrameRef, Boolean)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMFrameCallbacks {
    pub fVersion: UInt32,
    pub fSetFrameSize: JMSetFrameSizeProcPtr,
    pub fInvalRect: JMFrameInvalRectProcPtr,
    pub fShowHide: JMFrameShowHideProcPtr,
    pub fSetTitle: JMSetTitleProcPtr,
    pub fCheckUpdate: JMCheckUpdateProcPtr,
    pub fReorderFrame: JMReorderFrame,
    pub fSetResizeable: JMSetResizeable,
}
impl Default for JMFrameCallbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMFrameCallbacks>() == 32);

pub type JMRequestFrameProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, JMFrameRef, JMFrameKind, *const Rect, Boolean, *mut JMFrameCallbacks) -> OSStatus>;

pub type JMReleaseFrameProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, JMFrameRef) -> OSStatus>;

pub type JMUniqueMenuIDProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, Boolean) -> SInt16>;

pub type JMExceptionOccurredProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAWTContextRef, JMTextRef, JMTextRef, JMTextRef)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMAWTContextCallbacks {
    pub fVersion: UInt32,
    pub fRequestFrame: JMRequestFrameProcPtr,
    pub fReleaseFrame: JMReleaseFrameProcPtr,
    pub fUniqueMenuID: JMUniqueMenuIDProcPtr,
    pub fExceptionOccurred: JMExceptionOccurredProcPtr,
}
impl Default for JMAWTContextCallbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMAWTContextCallbacks>() == 20);

pub type JMFetchCompleted = ::core::option::Option<unsafe extern "C" fn(JMAppletLocatorRef, JMLocatorErrors)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMAppletLocatorCallbacks {
    pub fVersion: UInt32,
    pub fCompleted: JMFetchCompleted,
}
impl Default for JMAppletLocatorCallbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMAppletLocatorCallbacks>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMLIBOptionalParams {
    pub fParamName: *mut c_char,
    pub fParamValue: *mut c_char,
}
impl Default for JMLIBOptionalParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMLIBOptionalParams>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMLocatorInfoBlock {
    pub fVersion: UInt32,
    pub fBaseURL: JMTextRef,
    pub fAppletCode: JMTextRef,
    pub fWidth: INTEGER,
    pub fHeight: INTEGER,
    pub fOptionalParameterCount: i32,
    pub fParams: *mut JMLIBOptionalParams,
}
impl Default for JMLocatorInfoBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMLocatorInfoBlock>() == 24);

pub type JMShowDocumentProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAppletViewerRef, JMTextRef, JMTextRef)>;

pub type JMSetStatusMsgProcPtr = ::core::option::Option<unsafe extern "C" fn(JMAppletViewerRef, JMTextRef)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct JMAppletViewerCallbacks {
    pub fVersion: UInt32,
    pub fShowDocument: JMShowDocumentProcPtr,
    pub fSetStatusMsg: JMSetStatusMsgProcPtr,
}
impl Default for JMAppletViewerCallbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMAppletViewerCallbacks>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JMAppletSecurity {
    pub fVersion: UInt32,
    pub fNetworkSecurity: JMNetworkSecurityOptions,
    pub fFileSystemSecurity: JMFileSystemOptions,
    pub fRestrictSystemAccess: Boolean,
    pub fRestrictSystemDefine: Boolean,
    pub fRestrictApplicationAccess: Boolean,
    pub fRestrictApplicationDefine: Boolean,
}
impl Default for JMAppletSecurity {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<JMAppletSecurity>() == 16);

pub type JMAppletPageRef = *mut JMAppletPage;

pub type KCRef = *mut OpaqueKCRef;

pub type KCItemRef = *mut OpaqueKCItemRef;

pub type KCSearchRef = *mut OpaqueKCSearchRef;

pub type KCStatus = UInt32;

pub type KCItemClass = FourCharCode;

pub type KCAttrType = FourCharCode;

pub type KCProtocolType = FourCharCode;

pub type KCAuthType = FourCharCode;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct KCAttribute {
    pub tag: KCAttrType,
    pub length: UInt32,
    pub data: *mut c_void,
}
impl Default for KCAttribute {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<KCAttribute>() == 12);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct KCAttributeList {
    pub count: UInt32,
    pub attr: *mut KCAttribute,
}
impl Default for KCAttributeList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<KCAttributeList>() == 8);

pub type KCEvent = UInt16;

pub type KCEventMask = UInt16;

pub type AFPServerSignature = [UInt8; 16];

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct KCCallbackInfo {
    pub version: UInt32,
    pub item: KCItemRef,
    pub processID: ProcessSerialNumber,
    pub event: EventRecord,
    pub keychain: KCRef,
}
impl Default for KCCallbackInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type KCCallbackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(KCEvent, *mut KCCallbackInfo, *mut c_void) -> OSStatus>;

pub type LAEnvironmentRef = *mut OpaqueLAEnvironmentRef;

pub type LAContextRef = *mut OpaqueLAContextRef;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LAMorphemeRec {
    pub sourceTextLength: ByteCount,
    pub sourceTextPtr: LogicalAddress,
    pub morphemeTextLength: ByteCount,
    pub morphemeTextPtr: LogicalAddress,
    pub partOfSpeech: UInt32,
}
impl Default for LAMorphemeRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LAMorphemesArray {
    pub morphemesCount: ItemCount,
    pub processedTextLength: ByteCount,
    pub morphemesTextLength: ByteCount,
    pub morphemes: [LAMorphemeRec; 1],
}
impl Default for LAMorphemesArray {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type LAMorphemesArrayPtr = *mut LAMorphemesArray;

pub type LAMorphemeBundle = AERecord;

pub type LAMorphemePath = AERecord;

pub type LAMorpheme = AERecord;

pub type LAHomograph = AERecord;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HomographDicInfoRec {
    pub dictionaryID: DCMDictionaryID,
    pub uniqueID: DCMUniqueID,
}
impl Default for HomographDicInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type Cell = Point;

pub type DataArray = [Byte; 32001];

pub type DataPtr = *mut DataArray;

pub type DataHandle = *mut DataPtr;

pub type ListClickLoopUPP = UniversalProcPtr;
/// How a `ListClickLoopProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppListClickLoopProcInfo: ProcInfoType = 0x00000010;
/// What the Toolbox takes for a `ListClickLoopProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewListClickLoopUPP(userRoutine: ListClickLoopProcPtr) -> ListClickLoopUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ListClickLoopProcPtr, ListClickLoopUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ListClickLoopProcPtr, ProcPtr>(userRoutine), uppListClickLoopProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeListClickLoopUPP(userUPP: ListClickLoopUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ListRec {
    pub rView: Rect,
    pub port: GrafPtr,
    pub indent: Point,
    pub cellSize: Point,
    pub visible: Rect,
    pub vScroll: ControlHandle,
    pub hScroll: ControlHandle,
    pub selFlags: SignedByte,
    pub lActive: Boolean,
    pub lReserved: SignedByte,
    pub listFlags: SignedByte,
    pub clikTime: LONGINT,
    pub clikLoc: Point,
    pub mouseLoc: Point,
    pub lClikLoop: ListClickLoopUPP,
    pub lastClick: Cell,
    pub refCon: LONGINT,
    pub listDefProc: Handle,
    pub userHandle: Handle,
    pub dataBounds: Rect,
    pub cells: DataHandle,
    pub maxIndex: INTEGER,
    pub cellArray: [INTEGER; 1],
}
impl Default for ListRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ListRec>() == 88);

pub type ListPtr = *mut ListRec;

pub type ListHandle = *mut ListPtr;

pub type ListDefUPP = UniversalProcPtr;
/// How a `ListDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppListDefProcInfo: ProcInfoType = 0x000EBD80;
/// What the Toolbox takes for a `ListDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewListDefUPP(userRoutine: ListDefProcPtr) -> ListDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ListDefProcPtr, ListDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ListDefProcPtr, ProcPtr>(userRoutine), uppListDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeListDefUPP(userUPP: ListDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MIDIPacket {
    pub flags: u8,
    pub len: u8,
    pub tcStamp: i32,
    pub data: [u8; 249],
}
impl Default for MIDIPacket {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MIDIPacket>() == 256);

pub type MIDIPacketPtr = *mut MIDIPacket;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MIDIClkInfo {
    pub syncType: INTEGER,
    pub curTime: i32,
    pub format: INTEGER,
}
impl Default for MIDIClkInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MIDIClkInfo>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MIDIIDRec {
    pub clientID: OSType,
    pub portID: OSType,
}
impl Default for MIDIIDRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MIDIIDRec>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MIDIPortInfo {
    pub portType: INTEGER,
    pub timeBase: MIDIIDRec,
    pub numConnects: INTEGER,
    pub cList: [MIDIIDRec; 1],
}
impl Default for MIDIPortInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MIDIPortInfo>() == 20);

pub type MIDIPortInfoPtr = *mut MIDIPortInfo;

pub type MIDIPortInfoHdl = *mut MIDIPortInfoPtr;

pub type MIDIPortInfoHandle = *mut MIDIPortInfoPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MIDIPortParams {
    pub portID: OSType,
    pub portType: INTEGER,
    pub timeBase: INTEGER,
    pub offsetTime: i32,
    pub readHook: Ptr,
    pub refCon: i32,
    pub initClock: MIDIClkInfo,
    pub name: Str255,
}
impl Default for MIDIPortParams {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MIDIPortParams>() == 284);

pub type MIDIPortParamsPtr = *mut MIDIPortParams;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MIDIIDList {
    pub numIDs: INTEGER,
    pub list: [OSType; 1],
}
impl Default for MIDIIDList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MIDIIDList>() == 6);

pub type MIDIIDListPtr = *mut MIDIIDList;

pub type MIDIIDListHdl = *mut MIDIIDListPtr;

pub type MIDIIDListHandle = *mut MIDIIDListPtr;

pub type MIDITimeProcPtr = ProcPtr;

pub type MIDIReadHookProcPtr = ProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPWFile {
    pub flags: INTEGER,
    pub err: INTEGER,
    pub functions: *mut fsysTable,
    pub cookie: LONGINT,
    pub count: LONGINT,
    pub buffer: *mut c_void,
}
impl Default for MPWFile {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type MPWFileProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut MPWFile) -> i32>;

pub type MPWQuitProcPtr = ::core::option::Option<unsafe extern "C" fn()>;

pub type MPWAccessProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_char, i32, *mut MPWFile) -> i32>;

pub type MPWIOCtlProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut MPWFile, i32, *mut c_void) -> i32>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct fsysTable {
    pub magic: OSType,
    pub access: MPWAccessProcPtr,
    pub close: MPWFileProcPtr,
    pub read: MPWFileProcPtr,
    pub write: MPWFileProcPtr,
    pub ioctl: MPWIOCtlProcPtr,
}
impl Default for fsysTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MPWSeekParamBlock {
    pub whence: LONGINT,
    pub offset: LONGINT,
}
impl Default for MPWSeekParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct devtable {
    pub fsys: fsysTable,
    pub econ: fsysTable,
    pub syst: fsysTable,
}
impl Default for devtable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PgmInfo2 {
    pub magic2: INTEGER,
    pub argc: LONGINT,
    pub argv: *mut *mut c_char,
    pub envp: *mut *mut c_char,
    pub exitCode: LONGINT,
    pub x: LONGINT,
    pub y: LONGINT,
    pub tableSize: INTEGER,
    pub ioptr: *mut MPWFile,
    pub devptr: *mut devtable,
}
impl Default for PgmInfo2 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PgmInfo1 {
    pub magic: OSType,
    pub pgmInfo2: *mut PgmInfo2,
}
impl Default for PgmInfo1 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PgmInfo1>() == 8);

pub type LocaleRef = *mut OpaqueLocaleRef;

pub type LocalePartMask = UInt32;

pub type LocaleOperationClass = FourCharCode;

pub type LocaleOperationVariant = FourCharCode;

pub type LocaleNameMask = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LocaleAndVariant {
    pub locale: LocaleRef,
    pub opVariant: LocaleOperationVariant,
}
impl Default for LocaleAndVariant {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LocaleAndVariant>() == 8);

pub type ip_addr = ULONGINT;

pub type ip_port = u16;

pub type tcp_port = u16;

pub type StreamPtr = Ptr;

pub type MacTCPCsCode = i32;

pub type MacTCPErr = i32;
