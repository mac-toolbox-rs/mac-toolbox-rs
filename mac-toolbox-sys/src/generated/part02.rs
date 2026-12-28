pub type TCPEventCode = i32;

pub type TCPConnectionState = i32;

pub type TCPValidityFlags = i32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ICMPReport {
    pub streamPtr: StreamPtr,
    pub localHost: ip_addr,
    pub localPort: ip_port,
    pub remoteHost: ip_addr,
    pub remotePort: ip_port,
    pub reportType: INTEGER,
    pub optionalAddlInfo: u16,
    pub optionalAddlInfoPtr: Ptr,
}
impl Default for ICMPReport {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ICMPReport>() == 24);

pub type TCPNotifyUPP = UniversalProcPtr;
/// How a `TCPNotifyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTCPNotifyProcInfo: ProcInfoType = 0x0000EEC0;
/// What the Toolbox takes for a `TCPNotifyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTCPNotifyUPP(userRoutine: TCPNotifyProcPtr) -> TCPNotifyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TCPNotifyProcPtr, TCPNotifyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TCPNotifyProcPtr, ProcPtr>(userRoutine), uppTCPNotifyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTCPNotifyUPP(userUPP: TCPNotifyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

/// TCPSend gather list entry.  The list is terminated by an entry
/// whose length is zero (the terminator's ptr field is absent /
/// ignored).
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct wdsEntry {
    pub length: u16,
    pub ptr: Ptr,
}
impl Default for wdsEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<wdsEntry>() == 6);

/// TCPNoCopyRcv scatter list entry, filled in by the driver;
/// returned via TCPRcvBfrReturn.  Same layout as wdsEntry.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct rdsEntry {
    pub length: u16,
    pub ptr: Ptr,
}
impl Default for rdsEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<rdsEntry>() == 6);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPCreatePB {
    pub rcvBuff: Ptr,
    pub rcvBuffLen: ULONGINT,
    pub notifyProc: TCPNotifyUPP,
    pub userDataPtr: Ptr,
}
impl Default for TCPCreatePB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPCreatePB>() == 16);

/// Used by both TCPActiveOpen and TCPPassiveOpen.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPOpenPB {
    pub ulpTimeoutValue: Byte,
    pub ulpTimeoutAction: Byte,
    pub validityFlags: Byte,
    pub commandTimeoutValue: Byte,
    pub remoteHost: ip_addr,
    pub remotePort: tcp_port,
    pub localHost: ip_addr,
    pub localPort: tcp_port,
    pub tosFlags: Byte,
    pub precedence: Byte,
    pub dontFrag: Byte,
    pub timeToLive: Byte,
    pub security: Byte,
    pub optionCnt: Byte,
    pub options: [Byte; 40],
    pub userDataPtr: Ptr,
}
impl Default for TCPOpenPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPOpenPB>() == 66);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPSendPB {
    pub ulpTimeoutValue: Byte,
    pub ulpTimeoutAction: Byte,
    pub validityFlags: Byte,
    pub pushFlag: Byte,
    pub urgentFlag: Byte,
    pub wdsPtr: Ptr,
    pub sendFree: ULONGINT,
    pub sendLength: u16,
    pub userDataPtr: Ptr,
}
impl Default for TCPSendPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPSendPB>() == 20);

/// Used by TCPRcv (rcvBuff/rcvBuffLen), TCPNoCopyRcv
/// (rdsPtr/rdsLength), and TCPRcvBfrReturn (rdsPtr).
/// 
/// The MacTCP Programmer's Guide describes this block incorrectly,
/// and Apple's own header says as much in a comment: markFlag and
/// urgentFlag sit at the front, immediately after
/// commandTimeoutValue, with the pad byte after them rather than
/// before rcvBuff.  Verified against Universal Interfaces 3.4.2.
/// The total is 22 bytes either way, which is exactly why a
/// size-only assertion does not catch the difference.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPReceivePB {
    pub commandTimeoutValue: Byte,
    pub markFlag: Byte,
    pub urgentFlag: Byte,
    pub rcvBuff: Ptr,
    pub rcvBuffLen: u16,
    pub rdsPtr: Ptr,
    pub rdsLength: u16,
    pub secondTimeStamp: u16,
    pub userDataPtr: Ptr,
}
impl Default for TCPReceivePB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPReceivePB>() == 22);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPClosePB {
    pub ulpTimeoutValue: Byte,
    pub ulpTimeoutAction: Byte,
    pub validityFlags: Byte,
    pub userDataPtr: Ptr,
}
impl Default for TCPClosePB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPClosePB>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPAbortPB {
    pub userDataPtr: Ptr,
}
impl Default for TCPAbortPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPAbortPB>() == 4);

/// Verified against Universal Interfaces 3.4.2.  Note connStatPtr
/// between sendMaxSegSize and userDataPtr: it points at a
/// TCPConnectionStats block, is not mentioned in the parameter
/// table in the Programmer's Guide, and its omission is what makes
/// this block 70 bytes rather than 66 -- and therefore what makes
/// TCPiopb 102 bytes rather than 98.  Apple spells the round-trip
/// field lastRTT, not lastRtt.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPStatusPB {
    pub ulpTimeoutValue: Byte,
    pub ulpTimeoutAction: Byte,
    pub unused: LONGINT,
    pub remoteHost: ip_addr,
    pub remotePort: tcp_port,
    pub localHost: ip_addr,
    pub localPort: tcp_port,
    pub tosFlags: Byte,
    pub precedence: Byte,
    pub connectionState: Byte,
    pub sendWindow: u16,
    pub rcvWindow: u16,
    pub amtUnackedData: u16,
    pub amtUnreadData: u16,
    pub securityLevelPtr: Ptr,
    pub sendUnacked: ULONGINT,
    pub sendNext: ULONGINT,
    pub congestionWindow: ULONGINT,
    pub rcvNext: ULONGINT,
    pub srtt: ULONGINT,
    pub lastRTT: ULONGINT,
    pub sendMaxSegSize: ULONGINT,
    pub connStatPtr: Ptr,
    pub userDataPtr: Ptr,
}
impl Default for TCPStatusPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPStatusPB>() == 70);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union TCPcsParam {
    pub create: TCPCreatePB,
    pub open: TCPOpenPB,
    pub send: TCPSendPB,
    pub receive: TCPReceivePB,
    pub close: TCPClosePB,
    pub abort: TCPAbortPB,
    pub status: TCPStatusPB,
}
impl Default for TCPcsParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPcsParam>() == 70);

/// The TCP I/O parameter block passed to PBControl on the .IPP
/// driver.  Canonical offsets: ioCompletion 12, ioResult 16,
/// ioNamePtr 18, ioVRefNum 22, ioCRefNum 24, csCode 26,
/// tcpStream 28, csParam 32.  csParam is 70 bytes -- the size of
/// its largest member, TCPStatusPB -- so the whole block is 102.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TCPiopb {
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
    pub tcpStream: StreamPtr,
    pub csParam: TCPcsParam,
}
impl Default for TCPiopb {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCPiopb>() == 102);

pub type TCPiopbPtr = *mut TCPiopb;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct GetAddrParamBlock {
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
    pub ourAddress: ip_addr,
    pub ourNetMask: ip_addr,
}
impl Default for GetAddrParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<GetAddrParamBlock>() == 36);

pub type UDPEventCode = i32;

pub type UDPNotifyUPP = UniversalProcPtr;
/// How a `UDPNotifyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppUDPNotifyProcInfo: ProcInfoType = 0x00003EC0;
/// What the Toolbox takes for a `UDPNotifyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewUDPNotifyUPP(userRoutine: UDPNotifyProcPtr) -> UDPNotifyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<UDPNotifyProcPtr, UDPNotifyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<UDPNotifyProcPtr, ProcPtr>(userRoutine), uppUDPNotifyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeUDPNotifyUPP(userUPP: UDPNotifyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

/// udpCreate and udpMultiCreate.  localPort 0 asks MacTCP for a
/// free port; MacTCP puts the port it used here.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct UDPCreatePB {
    pub rcvBuff: Ptr,
    pub rcvBuffLen: u32,
    pub notifyProc: UDPNotifyUPP,
    pub localPort: u16,
    pub userDataPtr: Ptr,
    pub endingPort: u16,
}
impl Default for UDPCreatePB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UDPCreatePB>() == 20);

/// udpWrite.  wdsPtr points to a wdsEntry list that ends with a
/// zero length.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct UDPSendPB {
    pub reserved: u16,
    pub remoteHost: ip_addr,
    pub remotePort: u16,
    pub wdsPtr: Ptr,
    pub checkSum: Boolean,
    pub sendLength: u16,
    pub userDataPtr: Ptr,
    pub localPort: u16,
}
impl Default for UDPSendPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UDPSendPB>() == 22);

/// udpRead and udpBfrReturn.  MacTCP gives rcvBuff and rcvBuffLen;
/// return the buffer with udpBfrReturn.  timeOut is in seconds
/// (0: wait without a limit).
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct UDPReceivePB {
    pub timeOut: u16,
    pub remoteHost: ip_addr,
    pub remotePort: u16,
    pub rcvBuff: Ptr,
    pub rcvBuffLen: u16,
    pub secondTimeStamp: u16,
    pub userDataPtr: Ptr,
    pub destHost: ip_addr,
    pub destPort: u16,
}
impl Default for UDPReceivePB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UDPReceivePB>() == 26);

/// udpMaxMTUSize: the largest datagram to remoteHost.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct UDPMTUPB {
    pub mtuSize: u16,
    pub remoteHost: ip_addr,
    pub userDataPtr: Ptr,
}
impl Default for UDPMTUPB {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UDPMTUPB>() == 10);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union UDPcsParam {
    pub mtu: UDPMTUPB,
    pub create: UDPCreatePB,
    pub send: UDPSendPB,
    pub receive: UDPReceivePB,
}
impl Default for UDPcsParam {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UDPcsParam>() == 26);

/// The UDP I/O parameter block passed to PBControl on the .IPP
/// driver.  The header is the same as in TCPiopb: udpStream 28,
/// csParam 32.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct UDPiopb {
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
    pub udpStream: StreamPtr,
    pub csParam: UDPcsParam,
}
impl Default for UDPiopb {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UDPiopb>() == 58);

pub type UDPiopbPtr = *mut UDPiopb;

pub type TXNFindUPP = UniversalProcPtr;

pub type TXNFrameType = UInt32;

pub type TXNObject = *mut OpaqueTXNObject;

pub type TXNIterator = *mut OpaqueTXNIterator;

pub type TXNFontMenuObject = *mut OpaqueTXNFontMenuObject;

pub type TXNFrameID = UInt32;

pub type TXNVersionValue = UInt32;

pub type TXNFeatureBits = OptionBits;

pub type TXNInitOptions = OptionBits;

pub type TXNFrameOptions = OptionBits;

pub type TXNContinuousFlags = OptionBits;

pub type TXNMatchOptions = OptionBits;

pub type TXNFileType = OSType;

pub type TXNDataType = OSType;

pub type TXNControlTag = FourCharCode;

pub type TXNActionKey = UInt32;

pub type TXNScrollBarState = Boolean;

pub type TXNTabType = SInt8;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TXNTab {
    pub value: SInt16,
    pub tabType: TXNTabType,
    pub filler: UInt8,
}
impl Default for TXNTab {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNTab>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TXNMargins {
    pub topMargin: SInt16,
    pub leftMargin: SInt16,
    pub bottomMargin: SInt16,
    pub rightMargin: SInt16,
}
impl Default for TXNMargins {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNMargins>() == 8);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union TXNControlData {
    pub uValue: UInt32,
    pub sValue: SInt32,
    pub tabValue: TXNTab,
    pub marginsPtr: *mut TXNMargins,
}
impl Default for TXNControlData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNControlData>() == 4);

pub type TXNOffset = UInt32;

pub type TXNObjectRefcon = *mut c_void;

pub type TXNTypeRunAttributes = FourCharCode;

pub type TXNTypeRunAttributeSizes = ByteCount;

pub type TXNPermanentTextEncodingType = UInt32;

pub type TXTNTag = FourCharCode;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TXNATSUIFeatures {
    pub featureCount: ItemCount,
    pub featureTypes: *mut ATSUFontFeatureType,
    pub featureSelectors: *mut ATSUFontFeatureSelector,
}
impl Default for TXNATSUIFeatures {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNATSUIFeatures>() == 12);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TXNATSUIVariations {
    pub variationCount: ItemCount,
    pub variationAxis: *mut ATSUFontVariationAxis,
    pub variationValues: *mut ATSUFontVariationValue,
}
impl Default for TXNATSUIVariations {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNATSUIVariations>() == 12);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union TXNAttributeData {
    pub dataPtr: *mut c_void,
    pub dataValue: UInt32,
    pub atsuFeatures: *mut TXNATSUIFeatures,
    pub atsuVariations: *mut TXNATSUIVariations,
}
impl Default for TXNAttributeData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNAttributeData>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TXNTypeAttributes {
    pub tag: TXTNTag,
    pub size: ByteCount,
    pub data: TXNAttributeData,
}
impl Default for TXNTypeAttributes {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNTypeAttributes>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TXNMacOSPreferredFontDescription {
    pub fontID: UInt32,
    pub pointSize: Fixed,
    pub encoding: TextEncoding,
    pub fontStyle: Style,
}
impl Default for TXNMacOSPreferredFontDescription {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNMacOSPreferredFontDescription>() == 14);

pub type TXNBackgroundType = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union TXNBackgroundData {
    pub color: RGBColor,
}
impl Default for TXNBackgroundData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNBackgroundData>() == 6);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TXNBackground {
    pub bgType: TXNBackgroundType,
    pub bg: TXNBackgroundData,
}
impl Default for TXNBackground {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNBackground>() == 10);

pub type TXNErrors = OSStatus;

pub type TXNTextBoxOptions = OptionBits;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TXNTextBoxOptionsData {
    pub optionTags: TXNTextBoxOptions,
    pub flushness: Fract,
    pub justification: Fract,
    pub rotation: Fixed,
    pub options: *mut c_void,
}
impl Default for TXNTextBoxOptionsData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TXNTextBoxOptionsData>() == 20);

pub type INTEGER = i16;

pub type LONGINT = i32;

pub type ULONGINT = u32;

pub type CharParameter = i16;

pub type SignedByte = i8;

pub type Byte = u8;

pub type Ptr = *mut c_char;

pub type Handle = *mut Ptr;

pub type SInt8 = i8;

pub type UInt8 = u8;

pub type SInt16 = i16;

pub type UInt16 = u16;

pub type SInt32 = i32;

pub type UInt32 = u32;

pub type Str15 = [Byte; 16];

pub type Str31 = [Byte; 32];

pub type Str32 = [Byte; 33];

pub type Str63 = [Byte; 64];

pub type Str255 = [Byte; 256];

pub type StringPtr = *mut Byte;

pub type ConstStringPtr = *const u8;

pub type ConstStr255Param = ConstStringPtr;

pub type ConstStr63Param = ConstStringPtr;

pub type ConstStr31Param = ConstStringPtr;

pub type ConstStr16Param = ConstStringPtr;

pub type StringHandle = *mut StringPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct RoutineDescriptor {
    pub goMixedModeTrap: u16,
    pub version: u8,
    pub routineDescriptorFlags: RDFlagsType,
    pub reserved1: u32,
    pub reserved2: u8,
    pub selectorInfo: u8,
    pub routineCount: u16,
    pub routineRecords: [RoutineRecord; 1],
}
impl Default for RoutineDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RoutineDescriptor>() == 32);

pub type UniversalProcPtr = *mut RoutineDescriptor;

pub type VoidUPP = UniversalProcPtr;
/// How a `VoidProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppVoidProcInfo: ProcInfoType = 0x00000000;
/// What the Toolbox takes for a `VoidProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewVoidUPP(userRoutine: VoidProcPtr) -> VoidUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<VoidProcPtr, VoidUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<VoidProcPtr, ProcPtr>(userRoutine), uppVoidProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeVoidUPP(userUPP: VoidUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type Fixed = LONGINT;

pub type Fract = LONGINT;

pub type SmallFract = u16;

pub type Extended = f64;

pub type Float32 = f32;

pub type Float64 = f64;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct Float32Point {
    pub x: Float32,
    pub y: Float32,
}
impl Default for Float32Point {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type Size = LONGINT;

pub type OSErr = INTEGER;

pub type FourCharCode = u32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union QElem {
    pub vblQElem: VBLTask,
    pub ioQElem: ParamBlockRec,
    pub drvQElem: DrvQEl,
    pub evQElem: EvQEl,
    pub vcbQElem: VCB,
}
impl Default for QElem {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QElem>() == 178);

pub type QElemPtr = *mut QElem;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QHdr {
    pub qFlags: INTEGER,
    pub qHead: QElemPtr,
    pub qTail: QElemPtr,
}
impl Default for QHdr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QHdr>() == 10);

pub type QHdrPtr = *mut QHdr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub top: INTEGER,
    pub left: INTEGER,
    pub bottom: INTEGER,
    pub right: INTEGER,
}
impl Default for Rect {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Rect>() == 8);

pub type RectPtr = *mut Rect;

pub type ScriptCode = INTEGER;

pub type LangCode = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct wide {
    pub hi: SInt32,
    pub lo: UInt32,
}
impl Default for wide {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<wide>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsignedWide {
    pub hi: UInt32,
    pub lo: UInt32,
}
impl Default for UnsignedWide {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<UnsignedWide>() == 8);

pub type SInt64 = i64;

pub type UInt64 = u64;

pub type UniChar = u16;

pub type UniCharPtr = *mut UniChar;

pub type UniCharCount = u32;

pub type UniCharCountPtr = *mut UniCharCount;

pub type TextEncoding = u32;

pub type ConstStr32Param = ConstStringPtr;

pub type ConstStr27Param = ConstStringPtr;

pub type ConstStr15Param = ConstStringPtr;

pub type Str27 = [Byte; 28];

pub type GrowZoneUPP = UniversalProcPtr;
/// How a `GrowZoneProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGrowZoneProcInfo: ProcInfoType = 0x000000F0;
/// What the Toolbox takes for a `GrowZoneProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGrowZoneUPP(userRoutine: GrowZoneProcPtr) -> GrowZoneUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GrowZoneProcPtr, GrowZoneUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GrowZoneProcPtr, ProcPtr>(userRoutine), uppGrowZoneProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGrowZoneUPP(userUPP: GrowZoneUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct block_header_t { _opaque: [u8; 0] }

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct Zone {
    pub bkLim: Ptr,
    pub purgePtr: Ptr,
    pub hFstFree: Ptr,
    pub zcbFree: LONGINT,
    pub gzProc: GrowZoneUPP,
    pub moreMast: INTEGER,
    pub flags: INTEGER,
    pub cntRel: INTEGER,
    pub maxRel: INTEGER,
    pub cntNRel: INTEGER,
    pub maxNRel: INTEGER,
    pub cntEmpty: INTEGER,
    pub cntHandles: INTEGER,
    pub minCBFree: LONGINT,
    pub purgeProc: ProcPtr,
    pub sparePtr: Ptr,
    pub allocPtr: *mut block_header_t,
    pub heapData: INTEGER,
}
impl Default for Zone {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Zone>() == 54);

pub type THz = *mut Zone;

pub type PageState = INTEGER;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MemoryBlock {
    pub address: *mut c_void,
    pub count: u32,
}
impl Default for MemoryBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MemoryBlock>() == 8);

pub type MemoryBlockPtr = *mut MemoryBlock;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LogicalToPhysicalTable {
    pub logical: MemoryBlock,
    pub physical: [MemoryBlock; 8],
}
impl Default for LogicalToPhysicalTable {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LogicalToPhysicalTable>() == 72);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeVirtualMemoryInfo {
    pub version: PBVersion,
    pub volumeRefNum: SInt16,
    pub inUse: Boolean,
    pub _fill: UInt8,
    pub vmOptions: UInt32,
}
impl Default for VolumeVirtualMemoryInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type VolumeVirtualMemoryInfoPtr = *mut VolumeVirtualMemoryInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MenuInfo {
    pub menuID: INTEGER,
    pub menuWidth: INTEGER,
    pub menuHeight: INTEGER,
    pub menuProc: Handle,
    pub enableFlags: LONGINT,
    pub menuData: Str255,
}
impl Default for MenuInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MenuInfo>() == 270);

pub type MenuPtr = *mut MenuInfo;

pub type MenuHandle = *mut MenuPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MCEntry {
    pub mctID: INTEGER,
    pub mctItem: INTEGER,
    pub mctRGB1: RGBColor,
    pub mctRGB2: RGBColor,
    pub mctRGB3: RGBColor,
    pub mctRGB4: RGBColor,
    pub mctReserved: INTEGER,
}
impl Default for MCEntry {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MCEntry>() == 30);

pub type MCEntryPtr = *mut MCEntry;

pub type MCTable = [MCEntry; 1];

pub type MCTablePtr = *mut MCEntry;

pub type MCTableHandle = *mut MCTablePtr;

pub type MenuRef = MenuHandle;

pub type MenuDefUPP = UniversalProcPtr;
/// How a `MenuDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMenuDefProcInfo: ProcInfoType = 0x0000FF80;
/// What the Toolbox takes for a `MenuDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMenuDefUPP(userRoutine: MenuDefProcPtr) -> MenuDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MenuDefProcPtr, MenuDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MenuDefProcPtr, ProcPtr>(userRoutine), uppMenuDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMenuDefUPP(userUPP: MenuDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MenuBarDefUPP = UniversalProcPtr;
/// How a `MenuBarDefProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMenuBarDefProcInfo: ProcInfoType = 0x00003AB0;
/// What the Toolbox takes for a `MenuBarDefProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMenuBarDefUPP(userRoutine: MenuBarDefProcPtr) -> MenuBarDefUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MenuBarDefProcPtr, MenuBarDefUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MenuBarDefProcPtr, ProcPtr>(userRoutine), uppMenuBarDefProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMenuBarDefUPP(userUPP: MenuBarDefUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MenuCommand = UInt32;

pub type ISAType = u8;

pub type CallingConventionType = u16;

pub type ProcInfoType = u32;

pub type RegisterSelectorType = u16;

pub type RoutineFlagsType = u16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PPCProcDescriptor {
    pub code: u32,
    pub rtoc: u32,
}
impl Default for PPCProcDescriptor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type RDFlagsType = u8;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct RoutineRecord {
    pub procInfo: ProcInfoType,
    pub reserved1: u8,
    pub ISA: ISAType,
    pub routineFlags: RoutineFlagsType,
    pub procDescriptor: ProcPtr,
    pub reserved2: u32,
    pub selector: u32,
}
impl Default for RoutineRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RoutineRecord>() == 20);

pub type MPOpaqueID = *mut OpaqueMPOpaqueID;

pub type MPProcessID = *mut OpaqueMPProcessID;

pub type MPTaskID = *mut OpaqueMPTaskID;

pub type MPQueueID = *mut OpaqueMPQueueID;

pub type MPSemaphoreID = *mut OpaqueMPSemaphoreID;

pub type MPCriticalRegionID = *mut OpaqueMPCriticalRegionID;

pub type MPTimerID = *mut OpaqueMPTimerID;

pub type MPEventID = *mut OpaqueMPEventID;

pub type MPAddressSpaceID = *mut OpaqueMPAddressSpaceID;

pub type MPNotificationID = *mut OpaqueMPNotificationID;

pub type MPCoherenceID = *mut OpaqueMPCoherenceID;

pub type MPCpuID = *mut OpaqueMPCpuID;

pub type MPAreaID = *mut OpaqueMPAreaID;

pub type MPConsoleID = *mut OpaqueMPConsoleID;

pub type MPOpaqueIDClass = UInt32;

pub type MPSemaphoreCount = ItemCount;

pub type MPTaskWeight = UInt32;

pub type MPTaskOptions = OptionBits;

pub type MPEventFlags = UInt32;

pub type MPExceptionKind = UInt32;

pub type MPDebuggerLevel = UInt32;

pub type MPRemoteContext = UInt8;

pub type TaskStorageIndex = ItemCount;

pub type TaskStorageValue = LogicalAddress;

pub type TaskProc = ::core::option::Option<unsafe extern "C" fn(*mut c_void) -> OSStatus>;

pub type MPRemoteProcedure = ::core::option::Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>;

pub type MPTaskStateKind = UInt32;

/// The book shows the fields up to cpuID (64 bytes). Later versions of
/// Multiprocessing Services write 84 bytes, so the reserved field
/// keeps MPExtractTaskState from writing past the record.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPTaskInfo {
    pub version: PBVersion,
    pub name: OSType,
    pub queueName: OSType,
    pub runState: UInt16,
    pub lastCPU: UInt16,
    pub weight: UInt32,
    pub processID: MPProcessID,
    pub cpuTime: AbsoluteTime,
    pub schedTime: AbsoluteTime,
    pub creationTime: AbsoluteTime,
    pub codePageFaults: ItemCount,
    pub dataPageFaults: ItemCount,
    pub preemptions: ItemCount,
    pub cpuID: MPCpuID,
    pub reserved: [UInt32; 5],
}
impl Default for MPTaskInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type MPPageSizeClass = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPAddressSpaceInfo {
    pub version: PBVersion,
    pub processID: MPProcessID,
    pub groupID: MPCoherenceID,
    pub nTasks: ItemCount,
    pub vsid: [UInt32; 16],
}
impl Default for MPAddressSpaceInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPCriticalRegionInfo {
    pub version: PBVersion,
    pub processID: MPProcessID,
    pub regionName: OSType,
    pub nWaiting: ItemCount,
    pub waitingTaskID: MPTaskID,
    pub owningTask: MPTaskID,
    pub count: ItemCount,
}
impl Default for MPCriticalRegionInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPEventInfo {
    pub version: PBVersion,
    pub processID: MPProcessID,
    pub eventName: OSType,
    pub nWaiting: ItemCount,
    pub waitingTaskID: MPTaskID,
    pub events: MPEventFlags,
}
impl Default for MPEventInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPNotificationInfo {
    pub version: PBVersion,
    pub processID: MPProcessID,
    pub notificationName: OSType,
    pub queueID: MPQueueID,
    pub p1: *mut c_void,
    pub p2: *mut c_void,
    pub p3: *mut c_void,
    pub eventID: MPEventID,
    pub events: MPEventFlags,
    pub semaphoreID: MPSemaphoreID,
}
impl Default for MPNotificationInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPQueueInfo {
    pub version: PBVersion,
    pub processID: MPProcessID,
    pub queueName: OSType,
    pub nWaiting: ItemCount,
    pub waitingTaskID: MPTaskID,
    pub nMessages: ItemCount,
    pub nReserved: ItemCount,
    pub p1: *mut c_void,
    pub p2: *mut c_void,
    pub p3: *mut c_void,
}
impl Default for MPQueueInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MPSemaphoreInfo {
    pub version: PBVersion,
    pub processID: MPProcessID,
    pub semaphoreName: OSType,
    pub nWaiting: ItemCount,
    pub waitingTaskID: MPTaskID,
    pub maximum: ItemCount,
    pub count: ItemCount,
}
impl Default for MPSemaphoreInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSLError {
    pub theErr: OSStatus,
    pub theContext: UInt32,
}
impl Default for NSLError {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NSLErrorPtr = *mut NSLError;

pub type NSLSearchState = UInt16;

pub type NSLEventCode = UInt32;

pub type NSLClientRef = UInt32;

pub type NSLRequestRef = UInt32;

pub type NSLPath = *mut c_char;

pub type NSLServiceType = *mut c_char;

pub type NSLServicesList = Handle;

pub type NSLNeighborhood = *mut u8;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NSLClientAsyncInfo {
    pub clientContextPtr: *mut c_void,
    pub mgrContextPtr: *mut c_void,
    pub resultBuffer: *mut c_char,
    pub bufferLen: i32,
    pub maxBufferSize: i32,
    pub startTime: UInt32,
    pub intStartTime: UInt32,
    pub maxSearchTime: UInt32,
    pub alertInterval: UInt32,
    pub totalItems: UInt32,
    pub alertThreshold: UInt32,
    pub searchState: NSLSearchState,
    pub searchResult: NSLError,
    pub searchDataType: NSLEventCode,
}
impl Default for NSLClientAsyncInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NSLClientAsyncInfoPtr = *mut NSLClientAsyncInfo;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NSLPluginAsyncInfo {
    pub mgrContextPtr: *mut c_void,
    pub pluginContextPtr: *mut c_void,
    pub pluginPtr: *mut c_void,
    pub resultBuffer: *mut c_char,
    pub bufferLen: i32,
    pub maxBufferSize: i32,
    pub maxSearchTime: UInt32,
    pub reserved1: UInt32,
    pub reserved2: UInt32,
    pub reserved3: UInt32,
    pub clientRef: NSLClientRef,
    pub requestRef: NSLRequestRef,
    pub searchState: NSLSearchState,
    pub searchResult: OSStatus,
}
impl Default for NSLPluginAsyncInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NSLPluginAsyncInfoPtr = *mut NSLPluginAsyncInfo;

pub type NSLClientNotifyProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut NSLClientAsyncInfo)>;

pub type NSLDialogOptionFlags = UInt32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSLDialogOptions {
    pub version: UInt16,
    pub dialogOptionFlags: NSLDialogOptionFlags,
    pub windowTitle: Str255,
    pub actionButtonLabel: Str255,
    pub cancelButtonLabel: Str255,
    pub message: Str255,
}
impl Default for NSLDialogOptions {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NSLURLFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut c_char, *mut Byte) -> Boolean>;

pub type NSLEventProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut EventRecord, *mut c_void)>;

/// Identifies one entry in the Name Registry.  Opaque: copy the whole
/// structure, and dispose of IDs the Registry hands out with
/// RegistryEntryIDDispose.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegEntryID {
    pub contents: [UInt32; 4],
}
impl Default for RegEntryID {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RegEntryID>() == 16);

pub type RegEntryIDPtr = *mut RegEntryID;

pub type RegPropertyName = c_char;

pub type RegPropertyNamePtr = *mut RegPropertyName;

pub type RegPropertyValueSize = UInt32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegEntryIter {
    pub opaque: *mut c_void,
}
impl Default for RegEntryIter {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<RegEntryIter>() == 4);

pub type RegEntryIterPtr = *mut RegEntryIter;

pub type RegIterationOp = UInt32;

pub type RegEntryIterationOp = RegIterationOp;

pub type RegModifiers = u32;

pub type RegEntryModifiers = RegModifiers;

pub type RegPropertyModifiers = RegModifiers;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegPropertyIter {
    pub opaque: *mut c_void,
}
impl Default for RegPropertyIter {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type RegPropertyIterPtr = *mut RegPropertyIter;

pub type RegPathNameSize = u32;

pub type RegCStrPathName = c_char;

pub type RegCStrEntryName = c_char;

pub type NavActionState = u32;

pub type NavCustomControlMessage = i32;

pub type NavDialogOptionFlags = u32;

pub type NavAskDiscardChangesResult = u32;

pub type NavEventCallbackMessage = u32;

pub type NavSortKeyField = u16;

pub type NavPopupMenuItem = u16;

pub type NavFilterModes = u32;

pub type NavAskSaveChangesResult = u32;

pub type NavAskSaveChangesAction = u32;

pub type NavSortOrder = u16;

pub type NavTranslationOptions = u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __navcontext { _opaque: [u8; 0] }

pub type NavContext = *mut __navcontext;

/// The book does not show the reserved bytes. Navigation Services uses
/// a 256-byte record, so the reserved field makes the size 256.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NavReplyRecord {
    pub version: u16,
    pub validRecord: Boolean,
    pub replacing: Boolean,
    pub isStationery: Boolean,
    pub translationNeeded: Boolean,
    pub selection: AEDescList,
    pub keyScript: ScriptCode,
    pub fileTranslation: Handle,
    pub reserved: [c_char; 236],
}
impl Default for NavReplyRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// The book does not show the reserved bytes. Navigation Services uses
/// a 2048-byte record. NavGetDefaultDialogOptions writes the full
/// record, so a smaller record overwrites the memory after it.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NavDialogOptions {
    pub version: u16,
    pub dialogOptionFlags: NavDialogOptionFlags,
    pub location: Point,
    pub clientName: Str255,
    pub windowTitle: Str255,
    pub actionButtonLabel: Str255,
    pub cancelButtonLabel: Str255,
    pub savedFileName: Str255,
    pub message: Str255,
    pub preferenceKey: u32,
    pub popupExtension: Handle,
    pub reserved: [c_char; 494],
}
impl Default for NavDialogOptions {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// The book does not show the reserved bytes. Navigation Services uses
/// a 512-byte record, so the reserved field makes the size 512. The
/// size is important, because the menu items are an array in a handle.
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavMenuItemSpec {
    pub version: u16,
    pub menuCreator: OSType,
    pub menuType: OSType,
    pub menuItemName: Str255,
    pub reserved: [c_char; 246],
}
impl Default for NavMenuItemSpec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NavFileOrFolderInfo {
    pub version: u16,
    pub isFolder: Boolean,
    pub visible: Boolean,
    pub creationDate: u32,
    pub modificationDate: u32,
    pub fileAndFolder: NavFileOrFolderInfo_fileAndFolder,
}
impl Default for NavFileOrFolderInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union NavEventDataInfo {
    pub event: *mut EventRecord,
    pub param: *mut c_void,
}
impl Default for NavEventDataInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NavEventData {
    pub eventDataParms: NavEventDataInfo,
    pub itemHit: i16,
}
impl Default for NavEventData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

/// The book does not show the reserved bytes. Navigation Services uses
/// a 254-byte record.
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NavCBRec {
    pub version: u16,
    pub context: NavContext,
    pub window: WindowPtr,
    pub customRect: Rect,
    pub previewRect: Rect,
    pub eventData: NavEventData,
    pub reserved: [c_char; 222],
}
impl Default for NavCBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NavCBRecPtr = *mut NavCBRec;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavTypeList {
    pub componentSignature: OSType,
    pub reserved: i16,
    pub osTypeCount: i16,
    pub osType: [OSType; 1],
}
impl Default for NavTypeList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type NavTypeListHandle = *mut *mut NavTypeList;

pub type NavEventUPP = UniversalProcPtr;
/// How a `NavEventProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNavEventProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `NavEventProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNavEventUPP(userRoutine: NavEventProcPtr) -> NavEventUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NavEventProcPtr, NavEventUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NavEventProcPtr, ProcPtr>(userRoutine), uppNavEventProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNavEventUPP(userUPP: NavEventUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NavPreviewUPP = UniversalProcPtr;
/// How a `NavPreviewProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNavPreviewProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `NavPreviewProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNavPreviewUPP(userRoutine: NavPreviewProcPtr) -> NavPreviewUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NavPreviewProcPtr, NavPreviewUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NavPreviewProcPtr, ProcPtr>(userRoutine), uppNavPreviewProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNavPreviewUPP(userUPP: NavPreviewUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NavObjectFilterUPP = UniversalProcPtr;
/// How a `NavObjectFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppNavObjectFilterProcInfo: ProcInfoType = 0x00003FC0;
/// What the Toolbox takes for a `NavObjectFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewNavObjectFilterUPP(userRoutine: NavObjectFilterProcPtr) -> NavObjectFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<NavObjectFilterProcPtr, NavObjectFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<NavObjectFilterProcPtr, ProcPtr>(userRoutine), uppNavObjectFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeNavObjectFilterUPP(userUPP: NavObjectFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type NSpTopology = u32;

pub type NSpEventCode = SInt32;

pub type NSpGameID = SInt32;

pub type NSpPlayerID = SInt32;

pub type NSpGroupID = NSpPlayerID;

pub type NSpPlayerType = UInt32;

pub type NSpFlags = SInt32;

pub type NSpGameReference = *mut NSpGamePrivate;

pub type NSpProtocolReference = *mut NSpProtocolPrivate;

pub type NSpProtocolListReference = *mut NSpListPrivate;

pub type NSpAddressReference = *mut NSPAddressPrivate;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpPlayerInfo {
    pub id: NSpPlayerID,
    pub type_: NSpPlayerType,
    pub name: Str31,
    pub groupCount: UInt32,
    pub groups: [NSpGroupID; 1],
}
impl Default for NSpPlayerInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpPlayerInfo>() == 48);

pub type NSpPlayerInfoPtr = *mut NSpPlayerInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NSpPlayerEnumeration {
    pub count: UInt32,
    pub playerInfo: [NSpPlayerInfoPtr; 1],
}
impl Default for NSpPlayerEnumeration {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpPlayerEnumeration>() == 8);

pub type NSpPlayerEnumerationPtr = *mut NSpPlayerEnumeration;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpGroupInfo {
    pub id: NSpGroupID,
    pub playerCount: UInt32,
    pub players: [NSpPlayerID; 1],
}
impl Default for NSpGroupInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpGroupInfo>() == 12);

pub type NSpGroupInfoPtr = *mut NSpGroupInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NSpGroupEnumeration {
    pub count: UInt32,
    pub groups: [NSpGroupInfoPtr; 1],
}
impl Default for NSpGroupEnumeration {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpGroupEnumeration>() == 8);

pub type NSpGroupEnumerationPtr = *mut NSpGroupEnumeration;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpGameInfo {
    pub maxPlayers: UInt32,
    pub currentPlayers: UInt32,
    pub currentGroups: UInt32,
    pub topology: NSpTopology,
    pub reserved: UInt32,
    pub name: Str31,
    pub password: Str31,
}
impl Default for NSpGameInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpGameInfo>() == 84);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpMessageHeader {
    pub version: UInt32,
    pub what: SInt32,
    pub from: NSpPlayerID,
    pub to: NSpPlayerID,
    pub id: UInt32,
    pub when: UInt32,
    pub messageLen: UInt32,
}
impl Default for NSpMessageHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpMessageHeader>() == 28);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpErrorMessage {
    pub header: NSpMessageHeader,
    pub error: OSStatus,
}
impl Default for NSpErrorMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpErrorMessage>() == 32);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpJoinRequestMessage {
    pub header: NSpMessageHeader,
    pub name: Str31,
    pub password: Str31,
    pub type_: UInt32,
    pub customDataLen: UInt32,
    pub customData: [UInt8; 1],
}
impl Default for NSpJoinRequestMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpJoinApprovedMessage {
    pub header: NSpMessageHeader,
}
impl Default for NSpJoinApprovedMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpJoinApprovedMessage>() == 28);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpJoinDeniedMessage {
    pub header: NSpMessageHeader,
    pub reason: Str255,
}
impl Default for NSpJoinDeniedMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpJoinDeniedMessage>() == 284);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpPlayerJoinedMessage {
    pub header: NSpMessageHeader,
    pub playerCount: UInt32,
    pub playerInfo: NSpPlayerInfo,
}
impl Default for NSpPlayerJoinedMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpPlayerJoinedMessage>() == 80);

pub type NSpPlayerName = Str31;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpPlayerLeftMessage {
    pub header: NSpMessageHeader,
    pub playerCount: UInt32,
    pub playerID: NSpPlayerID,
    pub playerName: NSpPlayerName,
}
impl Default for NSpPlayerLeftMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpHostChangedMessage {
    pub header: NSpMessageHeader,
    pub newHost: NSpPlayerID,
}
impl Default for NSpHostChangedMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpHostChangedMessage>() == 32);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NSpGameTerminatedMessage {
    pub header: NSpMessageHeader,
}
impl Default for NSpGameTerminatedMessage {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NSpGameTerminatedMessage>() == 28);

pub type NSpCallbackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(NSpGameReference, *mut c_void, NSpEventCode, OSStatus, *mut c_void)>;

pub type NSpJoinRequestHandlerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(NSpGameReference, *mut NSpJoinRequestMessage, *mut c_void, *mut Byte) -> Boolean>;

pub type NSpMessageHandlerProcPtr = ::core::option::Option<unsafe extern "pascal" fn(NSpGameReference, *mut NSpMessageHeader, *mut c_void) -> Boolean>;

pub type CfgDatabaseRef = *mut OpaqueCfgDatabaseRef;

pub type CfgAreaID = UInt32;

pub type CfgEntityClass = OSType;

pub type CfgEntityType = OSType;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgEntityRef {
    pub fLoc: CfgAreaID,
    pub fReserved: UInt32,
    pub fID: Str255,
}
impl Default for CfgEntityRef {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgEntityRef>() == 264);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgResourceLocator {
    pub fFile: FSSpec,
    pub fResID: SInt16,
}
impl Default for CfgResourceLocator {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgResourceLocator>() == 72);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgEntityInfo {
    pub fClass: CfgEntityClass,
    pub fType: CfgEntityType,
    pub fName: Str255,
    pub fIcon: CfgResourceLocator,
}
impl Default for CfgEntityInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgEntityInfo>() == 336);

pub type CfgEntityAccessID = *mut c_void;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgPrefsHeader {
    pub fSize: UInt16,
    pub fVersion: UInt16,
    pub fType: OSType,
}
impl Default for CfgPrefsHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgPrefsHeader>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgSetsStruct {
    pub fFlags: UInt32,
    pub fTimes: [UInt32; 2],
}
impl Default for CfgSetsStruct {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgSetsStruct>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgSetsElement {
    pub fEntityRef: CfgEntityRef,
    pub fEntityInfo: CfgEntityInfo,
}
impl Default for CfgSetsElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgSetsElement>() == 600);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfgSetsVector {
    pub fCount: UInt32,
    pub fElements: [CfgSetsElement; 1],
}
impl Default for CfgSetsVector {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<CfgSetsVector>() == 604);

pub type OTCfgUserMode = UInt16;

pub type OTCfgUserMode32 = UInt32;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NMRec {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub nmFlags: INTEGER,
    pub nmPrivate: LONGINT,
    pub nmReserved: INTEGER,
    pub nmMark: INTEGER,
    pub nmIcon: Handle,
    pub nmSound: Handle,
    pub nmStr: StringPtr,
    /// void myresponse(NMRecPtr foo)
    pub nmResp: ProcPtr,
    pub nmRefCon: LONGINT,
}
impl Default for NMRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<NMRec>() == 36);

pub type NMRecPtr = *mut NMRec;

pub type OSAID = u32;

pub type OSAError = ComponentResult;

pub type OSAActiveUPP = UniversalProcPtr;
/// How a `OSAActiveProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppOSAActiveProcInfo: ProcInfoType = 0x000000E0;
/// What the Toolbox takes for a `OSAActiveProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewOSAActiveUPP(userRoutine: OSAActiveProcPtr) -> OSAActiveUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<OSAActiveProcPtr, OSAActiveUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<OSAActiveProcPtr, ProcPtr>(userRoutine), uppOSAActiveProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeOSAActiveUPP(userUPP: OSAActiveUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type OSACreateAppleEventUPP = UniversalProcPtr;
/// How a `OSACreateAppleEventProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppOSACreateAppleEventProcInfo: ProcInfoType = 0x000FEFE0;
/// What the Toolbox takes for a `OSACreateAppleEventProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewOSACreateAppleEventUPP(userRoutine: OSACreateAppleEventProcPtr) -> OSACreateAppleEventUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<OSACreateAppleEventProcPtr, OSACreateAppleEventUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<OSACreateAppleEventProcPtr, ProcPtr>(userRoutine), uppOSACreateAppleEventProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeOSACreateAppleEventUPP(userUPP: OSACreateAppleEventUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type OSASendUPP = UniversalProcPtr;
/// How a `OSASendProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppOSASendProcInfo: ProcInfoType = 0x003FEFE0;
/// What the Toolbox takes for a `OSASendProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewOSASendUPP(userRoutine: OSASendProcPtr) -> OSASendUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<OSASendProcPtr, OSASendUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<OSASendProcPtr, ProcPtr>(userRoutine), uppOSASendProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeOSASendUPP(userUPP: OSASendUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AESendProcPtr = OSASendProcPtr;

pub type AECreateAppleEventProcPtr = OSACreateAppleEventProcPtr;

pub type AEHandlerProcPtr = AEEventHandlerProcPtr;

pub type ScriptingComponentSelector = OSType;

pub type GenericID = OSAID;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct EvQEl {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub evtQWhat: INTEGER,
    pub evtQMessage: LONGINT,
    pub evtQWhen: LONGINT,
    pub evtQWhere: Point,
    pub evtQModifiers: INTEGER,
}
impl Default for EvQEl {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<EvQEl>() == 22);

pub type EvQElPtr = *mut EvQEl;

pub type SZ_t = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SIZEResource {
    pub size_flags: i16,
    pub preferred_size: i32,
    pub minimum_size: i32,
}
impl Default for SIZEResource {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TargetID {
    pub sessionID: i32,
    pub name: PPCPortRec,
    pub location: LocationNameRec,
    pub recvrName: PPCPortRec,
}
impl Default for TargetID {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TargetID>() == 252);

pub type TargetIDPtr = TargetID;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighLevelEventMsg {
    pub HighLevelEventMsgHeaderlength: i16,
    pub version: i16,
    pub reserved1: i32,
    pub theMsgEvent: EventRecord,
    pub userRefCon: i32,
    pub postingOptions: i32,
    pub msgLength: i32,
}
impl Default for HighLevelEventMsg {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HighLevelEventMsg>() == 36);

pub type HighLevelEventMsgPtr = *mut HighLevelEventMsg;

pub type GetSpecificFilterUPP = UniversalProcPtr;
/// How a `GetSpecificFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGetSpecificFilterProcInfo: ProcInfoType = 0x00000FD0;
/// What the Toolbox takes for a `GetSpecificFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGetSpecificFilterUPP(userRoutine: GetSpecificFilterProcPtr) -> GetSpecificFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GetSpecificFilterProcPtr, GetSpecificFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GetSpecificFilterProcPtr, ProcPtr>(userRoutine), uppGetSpecificFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGetSpecificFilterUPP(userUPP: GetSpecificFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SysParmType {
    pub valid: Byte,
    pub aTalkA: Byte,
    pub aTalkB: Byte,
    pub config: Byte,
    pub portA: INTEGER,
    pub portB: INTEGER,
    pub alarm: LONGINT,
    pub font: INTEGER,
    pub kbdPrint: INTEGER,
    pub volClik: INTEGER,
    pub misc: INTEGER,
}
impl Default for SysParmType {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SysParmType>() == 20);

pub type SysPPtr = *mut SysParmType;

pub type QTypes = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTimeRec {
    pub year: INTEGER,
    pub month: INTEGER,
    pub day: INTEGER,
    pub hour: INTEGER,
    pub minute: INTEGER,
    pub second: INTEGER,
    pub dayOfWeek: INTEGER,
}
impl Default for DateTimeRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DateTimeRec>() == 14);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SysEnvRec {
    pub environsVersion: INTEGER,
    pub machineType: INTEGER,
    pub systemVersion: INTEGER,
    pub processor: INTEGER,
    pub hasFPU: Boolean,
    pub hasColorQD: Boolean,
    pub keyBoardType: INTEGER,
    pub atDrvrVersNum: INTEGER,
    pub sysVRefNum: INTEGER,
}
impl Default for SysEnvRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SysEnvRec>() == 16);

pub type SysEnvRecPtr = *mut SysEnvRec;

pub type TrapType = SignedByte;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union MachineLocationDelta {
    pub dlsDelta: i8,
    pub gmtDelta: i32,
}
impl Default for MachineLocationDelta {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MachineLocationDelta>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct MachineLocation {
    pub latitude: Fixed,
    pub longitude: Fixed,
    pub u: MachineLocationDelta,
}
impl Default for MachineLocation {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<MachineLocation>() == 12);

pub type DeferredTaskUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct DeferredTask {
    pub qLink: QElemPtr,
    pub qType: INTEGER,
    pub dtFlags: INTEGER,
    pub dtAddr: DeferredTaskUPP,
    pub dtParam: i32,
    pub dtReserved: i32,
}
impl Default for DeferredTask {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DeferredTask>() == 20);

pub type DeferredTaskPtr = *mut DeferredTask;

pub type UserFnUPP = UniversalProcPtr;

pub type StatusRegisterContents = INTEGER;

/// PowerPC exceptions (MachineExceptions.h). The handler gets the
/// machine state; its layout is in Apple's MachineExceptions.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInformation { _opaque: [u8; 0] }

pub type OTTimeout = UInt32;

pub type OTSequence = SInt32;

pub type OTNameID = SInt32;

pub type OTReason = SInt32;

pub type OTQLen = UInt32;

pub type OTClientName = *mut UInt8;

pub type OTCommand = SInt32;

pub type OTOpenFlags = UInt32;

pub type OTUnitDataFlags = UInt16;

pub type OTFlags = UInt32;

pub type OTBand = UInt32;

pub type OTResult = SInt32;

pub type OTEventCode = UInt32;

pub type OTByteCount = UInt32;

pub type OTItemCount = UInt32;

pub type OTInt32 = SInt32;

pub type OTUInt32 = UInt32;

pub type OTUInt8Param = UInt8;

pub type OTUInt16Param = UInt16;

pub type OTDataSize = SInt32;

pub type OTServiceType = UInt32;

pub type OTStructType = UInt32;

pub type OTFieldsType = UInt32;

pub type OTXTILevel = UInt32;

pub type OTXTIName = UInt32;

pub type OTXTIStates = UInt32;

pub type OTAddressType = UInt16;

pub type OTPortRef = UInt32;

pub type OTTimeStamp = UnsignedWide;

pub type OTInitializationFlags = UInt32;

pub type OTDeferredTaskRef = i32;

pub type OTSystemTaskRef = i32;

pub type ProviderRef = *mut OpaqueProviderRef;

pub type EndpointRef = ProviderRef;

pub type MapperRef = ProviderRef;

pub type OTConfigurationRef = *mut OpaqueOTConfigurationRef;

pub type OTClientContextPtr = *mut OpaqueOTClientContextPtr;

pub type OTNotifyUPP = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void, OTEventCode, OTResult, *mut c_void)>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewOTNotifyUPP(userRoutine: OTNotifyProcPtr) -> OTNotifyUPP { userRoutine }
#[inline]
pub unsafe fn DisposeOTNotifyUPP(userUPP: OTNotifyUPP) { let _ = userUPP; }

pub type OTProcessUPP = ::core::option::Option<unsafe extern "C" fn(*mut c_void)>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewOTProcessUPP(userRoutine: OTProcessProcPtr) -> OTProcessUPP { userRoutine }
#[inline]
pub unsafe fn DisposeOTProcessUPP(userUPP: OTProcessUPP) { let _ = userUPP; }

/// A buffer: maxlen bytes at buf, of which len are used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TNetbuf {
    pub maxlen: OTByteCount,
    pub len: OTByteCount,
    pub buf: *mut UInt8,
}
impl Default for TNetbuf {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TNetbuf>() == 12);

/// One part of a gather list (a TNetbuf whose len is kNetbufDataIsOTData).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OTData {
    pub fNext: *mut c_void,
    pub fData: *mut c_void,
    pub fLen: OTByteCount,
}
impl Default for OTData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OTData>() == 12);

/// The start of every address record.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OTAddress {
    pub fAddressType: OTAddressType,
    pub fAddress: [UInt8; 1],
}
impl Default for OTAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OTAddress>() == 4);

/// An address to bind, and the most connections that wait (qlen).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TBind {
    pub addr: TNetbuf,
    pub qlen: OTQLen,
}
impl Default for TBind {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TBind>() == 16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TDiscon {
    pub udata: TNetbuf,
    pub reason: OTReason,
    pub sequence: OTSequence,
}
impl Default for TDiscon {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TDiscon>() == 20);

/// A connection request or a connection: address, options, data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TCall {
    pub addr: TNetbuf,
    pub opt: TNetbuf,
    pub udata: TNetbuf,
    pub sequence: OTSequence,
}
impl Default for TCall {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TCall>() == 40);

/// A datagram: address, options, data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TUnitData {
    pub addr: TNetbuf,
    pub opt: TNetbuf,
    pub udata: TNetbuf,
}
impl Default for TUnitData {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TUnitData>() == 36);

/// The error of a datagram that was not sent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TUDErr {
    pub addr: TNetbuf,
    pub opt: TNetbuf,
    pub error: SInt32,
}
impl Default for TUDErr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TUDErr>() == 28);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TOptMgmt {
    pub opt: TNetbuf,
    pub flags: OTFlags,
}
impl Default for TOptMgmt {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TOptMgmt>() == 16);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TOptionHeader {
    pub len: OTByteCount,
    pub level: OTXTILevel,
    pub name: OTXTIName,
    pub status: UInt32,
}
impl Default for TOptionHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TOptionHeader>() == 16);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TOption {
    pub len: OTByteCount,
    pub level: OTXTILevel,
    pub name: OTXTIName,
    pub status: UInt32,
    pub value: [UInt32; 1],
}
impl Default for TOption {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TOption>() == 20);

/// The limits of an endpoint, in bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TEndpointInfo {
    pub addr: OTDataSize,
    pub options: OTDataSize,
    pub tsdu: OTDataSize,
    pub etsdu: OTDataSize,
    pub connect: OTDataSize,
    pub discon: OTDataSize,
    pub servtype: OTServiceType,
    pub flags: UInt32,
}
impl Default for TEndpointInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TEndpointInfo>() == 32);

/// A link of a list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OTLink {
    pub fNext: *mut OTLink,
}
impl Default for OTLink {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OTLink>() == 4);

/// A last-in, first-out list for interrupt-safe use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OTLIFO {
    pub fHead: *mut OTLink,
}
impl Default for OTLIFO {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OTLIFO>() == 4);

/// A list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OTList {
    pub fHead: *mut OTLink,
}
impl Default for OTList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<OTList>() == 4);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRequest {
    pub data: TNetbuf,
    pub opt: TNetbuf,
    pub sequence: OTSequence,
}
impl Default for TRequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TReply {
    pub data: TNetbuf,
    pub opt: TNetbuf,
    pub sequence: OTSequence,
}
impl Default for TReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TUnitRequest {
    pub addr: TNetbuf,
    pub opt: TNetbuf,
    pub udata: TNetbuf,
    pub sequence: OTSequence,
}
impl Default for TUnitRequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TUnitReply {
    pub opt: TNetbuf,
    pub udata: TNetbuf,
    pub sequence: OTSequence,
}
impl Default for TUnitReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRegisterRequest {
    pub name: TNetbuf,
    pub addr: TNetbuf,
    pub flags: OTFlags,
}
impl Default for TRegisterRequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TRegisterReply {
    pub addr: TNetbuf,
    pub nameid: OTNameID,
}
impl Default for TRegisterReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TLookupRequest {
    pub name: TNetbuf,
    pub addr: TNetbuf,
    pub maxcnt: UInt32,
    pub timeout: OTTimeout,
    pub flags: OTFlags,
}
impl Default for TLookupRequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TLookupReply {
    pub names: TNetbuf,
    pub rspcount: UInt32,
}
impl Default for TLookupReply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTPortRecord {
    pub fRef: OTPortRef,
    pub fPortFlags: UInt32,
    pub fInfoFlags: UInt32,
    pub fCapabilities: UInt32,
    pub fNumChildPorts: u32,
    pub fChildPorts: *mut OTPortRef,
    pub fPortName: [c_char; 36],
    pub fModuleName: [c_char; 32],
    pub fSlotID: [c_char; 8],
    pub fResourceInfo: [c_char; 32],
    pub fReserved: [c_char; 164],
}
impl Default for OTPortRecord {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTPortCloseStruct {
    pub fPortRef: OTPortRef,
    pub fTheProvider: ProviderRef,
    pub fDenyReason: OSStatus,
}
impl Default for OTPortCloseStruct {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OTClientList {
    pub fNumClients: u32,
    pub fBuffer: [UInt8; 4],
}
impl Default for OTClientList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTProcessProcPtr = OTProcessUPP;

pub type OTListSearchProcPtr = ::core::option::Option<unsafe extern "C" fn(*const c_void, *mut OTLink) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTBuffer {
    pub fLink: *mut c_void,
    pub fLink2: *mut c_void,
    pub fNext: *mut OTBuffer,
    pub fData: *mut UInt8,
    pub fLen: u32,
    pub fSave: *mut c_void,
    pub fBand: UInt8,
    pub fType: UInt8,
    pub fPad1: UInt8,
    pub fFlags: UInt8,
}
impl Default for OTBuffer {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTBufferInfo {
    pub fBuffer: *mut OTBuffer,
    pub fOffset: u32,
    pub fPad: UInt8,
}
impl Default for OTBufferInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTLock = UInt8;

pub type OTGateProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut OTLink) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTGate {
    pub fLIFO: OTLIFO,
    pub fList: OTList,
    pub fProc: OTGateProcPtr,
    pub fNumQueued: SInt32,
    pub fInside: OTLock,
    pub fFiller: [UInt8; 3],
}
impl Default for OTGate {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTBusType = UInt8;

pub type OTDeviceType = UInt16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OTResourceLocator {
    pub fFile: FSSpec,
    pub fResID: UInt16,
}
impl Default for OTResourceLocator {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct strbuf {
    pub maxlen: SInt32,
    pub len: SInt32,
    pub buf: *mut c_char,
}
impl Default for strbuf {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTBooleanParam = Boolean;

pub type StreamRef = *mut OpaqueStreamRef;

pub type TOTConfiguratorRef = *mut OpaqueTOTConfiguratorRef;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PollRef {
    pub filler: SInt32,
    pub events: SInt16,
    pub revents: SInt16,
    pub ref_: StreamRef,
}
impl Default for PollRef {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OTReadInfo {
    pub fType: UInt32,
    pub fCommand: OTCommand,
    pub fFiller: UInt32,
    pub fBytes: ByteCount,
    pub fError: OSStatus,
}
impl Default for OTReadInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTStateMachineDataPad = [UInt8; 12];

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTStateMachine {
    pub fData: OTStateMachineDataPad,
    pub fCookie: *mut c_void,
    pub fCode: OTEventCode,
    pub fResult: OTResult,
}
impl Default for OTStateMachine {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTStateProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut OTStateMachine)>;

pub type OTSMCompleteProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut c_void)>;

pub type OTHashProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut OTLink) -> UInt32>;

pub type OTHashSearchProcPtr = ::core::option::Option<unsafe extern "C" fn(*const c_void, *mut OTLink) -> Boolean>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct OTHashList {
    pub fHashProc: OTHashProcPtr,
    pub fHashTableSize: ByteCount,
    pub fHashBuckets: *mut *mut OTLink,
}
impl Default for OTHashList {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type OTCFConfigureProcPtr = ::core::option::Option<unsafe extern "C" fn(TOTConfiguratorRef, OTConfigurationRef) -> OSStatus>;

pub type OTCFCreateStreamProcPtr = ::core::option::Option<unsafe extern "C" fn(TOTConfiguratorRef, OTConfigurationRef, OTOpenFlags, OTNotifyUPP, *mut c_void) -> OSStatus>;

pub type OTCFHandleSystemEventProcPtr = ::core::option::Option<unsafe extern "C" fn(TOTConfiguratorRef, OTEventCode, OTResult, *mut c_void)>;

pub type InetPort = UInt16;

pub type InetHost = UInt32;

pub type InetSvcRef = ProviderRef;

pub type InetDomainName = [c_char; 256];

/// An IPv4 address and port (fAddressType AF_INET).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InetAddress {
    pub fAddressType: OTAddressType,
    pub fPort: InetPort,
    pub fHost: InetHost,
    pub fUnused: [UInt8; 8],
}
impl Default for InetAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InetAddress>() == 16);

/// A host name and port as text, "name:port" (fAddressType AF_DNS).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DNSAddress {
    pub fAddressType: OTAddressType,
    pub fName: InetDomainName,
}
impl Default for DNSAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DNSAddress>() == 258);

/// The result of OTInetStringToAddress: the full name and up to
/// kMaxHostAddrs addresses (the unused ones are 0).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InetHostInfo {
    pub name: InetDomainName,
    pub addrs: [InetHost; 10],
}
impl Default for InetHostInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InetHostInfo>() == 296);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InetSysInfo {
    pub cpuType: [c_char; 32],
    pub osType: [c_char; 32],
}
impl Default for InetSysInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InetSysInfo>() == 64);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InetMailExchange {
    pub preference: UInt16,
    pub exchange: InetDomainName,
}
impl Default for InetMailExchange {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InetMailExchange>() == 258);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DNSQueryInfo {
    pub qType: UInt16,
    pub qClass: UInt16,
    pub ttl: UInt32,
    pub name: InetDomainName,
    pub responseType: UInt16,
    pub resourceLen: UInt16,
    pub resourceData: [c_char; 4],
}
impl Default for DNSQueryInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<DNSQueryInfo>() == 272);

/// The settings of an IP interface (OTInetGetInterfaceInfo).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InetInterfaceInfo {
    pub fAddress: InetHost,
    pub fNetmask: InetHost,
    pub fBroadcastAddr: InetHost,
    pub fDefaultGatewayAddr: InetHost,
    pub fDNSAddr: InetHost,
    pub fVersion: UInt16,
    pub fHWAddrLen: UInt16,
    pub fHWAddr: *mut UInt8,
    pub fIfMTU: UInt32,
    pub fReservedPtrs: [*mut UInt8; 2],
    pub fDomainName: InetDomainName,
    pub fIPSecondaryCount: UInt32,
    pub fReserved: [UInt8; 252],
}
impl Default for InetInterfaceInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<InetInterfaceInfo>() == 552);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DDPAddress {
    pub fAddressType: OTAddressType,
    pub fNetwork: UInt16,
    pub fNodeID: UInt8,
    pub fSocket: UInt8,
    pub fDDPType: UInt8,
    pub fPad: UInt8,
}
impl Default for DDPAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NBPAddress {
    pub fAddressType: OTAddressType,
    pub fNBPNameBuffer: [UInt8; 105],
}
impl Default for NBPAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DDPNBPAddress {
    pub fAddressType: OTAddressType,
    pub fNetwork: UInt16,
    pub fNodeID: UInt8,
    pub fSocket: UInt8,
    pub fDDPType: UInt8,
    pub fPad: UInt8,
    pub fNBPNameBuffer: [UInt8; 105],
}
impl Default for DDPNBPAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NBPEntity {
    pub fEntity: [UInt8; 99],
    pub _align: [u16; 0],
}
impl Default for NBPEntity {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type ATSvcRef = ProviderRef;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppleTalkInfo {
    pub fOurAddress: DDPAddress,
    pub fRouterAddress: DDPAddress,
    pub fCableRange: [UInt16; 2],
    pub fFlags: UInt16,
}
impl Default for AppleTalkInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InetDHCPOption {
    pub fOptionTag: UInt8,
    pub fOptionLen: UInt8,
    pub fOptionValue: UInt8,
    pub _align: [u16; 0],
}
impl Default for InetDHCPOption {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct netbuf {
    pub maxlen: UInt32,
    pub len: UInt32,
    pub buf: *mut c_char,
}
impl Default for netbuf {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_bind {
    pub addr: netbuf,
    pub qlen: UInt32,
}
impl Default for t_bind {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_optmgmt {
    pub opt: netbuf,
    pub flags: SInt32,
}
impl Default for t_optmgmt {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct t_info {
    pub addr: SInt32,
    pub options: SInt32,
    pub tsdu: SInt32,
    pub etsdu: SInt32,
    pub connect: SInt32,
    pub discon: SInt32,
    pub servtype: SInt32,
    pub flags: SInt32,
}
impl Default for t_info {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_call {
    pub addr: netbuf,
    pub opt: netbuf,
    pub udata: netbuf,
    pub sequence: SInt32,
}
impl Default for t_call {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_discon {
    pub udata: netbuf,
    pub reason: SInt32,
    pub sequence: SInt32,
}
impl Default for t_discon {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_unitdata {
    pub addr: netbuf,
    pub opt: netbuf,
    pub udata: netbuf,
}
impl Default for t_unitdata {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_uderr {
    pub addr: netbuf,
    pub opt: netbuf,
    pub error: SInt32,
}
impl Default for t_uderr {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_request {
    pub data: netbuf,
    pub opt: netbuf,
    pub sequence: OTSequence,
}
impl Default for t_request {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_reply {
    pub data: netbuf,
    pub opt: netbuf,
    pub sequence: OTSequence,
}
impl Default for t_reply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_unitrequest {
    pub addr: netbuf,
    pub opt: netbuf,
    pub udata: netbuf,
    pub sequence: OTSequence,
}
impl Default for t_unitrequest {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct t_unitreply {
    pub opt: netbuf,
    pub udata: netbuf,
    pub sequence: OTSequence,
}
impl Default for t_unitreply {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type PCCardEvent = UInt32;

pub type PCCardEventMask = UInt32;

pub type PCCardClientID = UInt32;

pub type PCCardTimerID = UInt32;

pub type PCCardSocket = UInt32;

pub type PCCardWindowID = UInt32;

pub type PCCardWindowOffset = UInt32;

pub type PCCardAccessSpeed = UInt32;

pub type PCCardVoltage = UInt32;

pub type PCCardWindowAttributes = OptionBits;

pub type PCCardInterfaceType = UInt32;

pub type PCCardCustomInterfaceID = UInt32;

pub type PCCardConfigOptions = OptionBits;

pub type PCCardConfigPresentMask = UInt32;

pub type PCCardConfigRegisterIndex = UInt32;

pub type PCCardConfigRegisterOffset = UInt32;

pub type PCCardPowerOptions = OptionBits;

pub type PCCardDevType = UInt32;

pub type PCCardSubType = UInt32;

pub type PCCardTupleKind = UInt8;

pub type PCCardTupleIterator = *mut OpaquePCCardTupleIterator;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PCCardFunctionConfigReg {
    pub configOptionReg: Byte,
    pub configStatusReg: Byte,
    pub pinReplaceReg: Byte,
    pub socketCopyReg: Byte,
    pub extendedStatusReg: Byte,
    pub ioBase0: Byte,
    pub ioBase1: Byte,
    pub ioBase2: Byte,
    pub ioBase3: Byte,
    pub ioLimit: Byte,
    pub _align: [u16; 0],
}
impl Default for PCCardFunctionConfigReg {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type PCCardEventHandler = ::core::option::Option<unsafe extern "C" fn(PCCardEvent, PCCardSocket, UInt32, UInt32, UInt32, *mut UInt32, UInt32, UInt32, *mut c_void) -> OSStatus>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFContainerHeader {
    pub tag1: OSType,
    pub tag2: OSType,
    pub architecture: OSType,
    pub formatVersion: u32,
    pub dateTimeStamp: u32,
    pub oldDefVersion: u32,
    pub oldImpVersion: u32,
    pub currentVersion: u32,
    pub sectionCount: u16,
    pub instSectionCount: u16,
    pub reservedA: u32,
}
impl Default for PEFContainerHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PEFContainerHeader>() == 40);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFSectionHeader {
    pub nameOffset: i32,
    pub defaultAddress: u32,
    pub totalLength: u32,
    pub unpackedLength: u32,
    pub containerLength: u32,
    pub containerOffset: u32,
    pub sectionKind: u8,
    pub shareKind: u8,
    pub alignment: u8,
    pub reservedA: u8,
}
impl Default for PEFSectionHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PEFSectionHeader>() == 28);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFLoaderInfoHeader {
    pub mainSection: i32,
    pub mainOffset: u32,
    pub initSection: i32,
    pub initOffset: u32,
    pub termSection: i32,
    pub termOffset: u32,
    pub importedLibraryCount: u32,
    pub totalImportedSymbolCount: u32,
    pub relocSectionCount: u32,
    pub relocInstrOffset: u32,
    pub loaderStringsOffset: u32,
    pub exportHashOffset: u32,
    pub exportHashTablePower: u32,
    pub exportedSymbolCount: u32,
}
impl Default for PEFLoaderInfoHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PEFLoaderInfoHeader>() == 56);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFImportedLibrary {
    pub nameOffset: u32,
    pub oldImpVersion: u32,
    pub currentVersion: u32,
    pub importedSymbolCount: u32,
    pub firstImportedSymbol: u32,
    pub options: u8,
    pub reservedA: u8,
    pub reservedB: u16,
}
impl Default for PEFImportedLibrary {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PEFImportedLibrary>() == 24);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFLoaderRelocationHeader {
    pub sectionIndex: u16,
    pub reservedA: u16,
    pub relocCount: u32,
    pub firstRelocOffset: u32,
}
impl Default for PEFLoaderRelocationHeader {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PEFLoaderRelocationHeader>() == 12);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFExportedSymbol {
    pub classAndName: u32,
    pub symbolValue: u32,
    pub sectionIndex: i16,
}
impl Default for PEFExportedSymbol {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PEFExportedSymbol>() == 10);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PEFImportedSymbol {
    pub classAndName: u32,
}
impl Default for PEFImportedSymbol {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type PEFExportedSymbolKey = u32;

pub type PEFExportedSymbolHashSlot = u32;

pub type PPCPortKinds = i16;

pub type PPCLocationKind = i16;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PPCXTIAddress {
    pub fAddressType: i16,
    pub fAddress: [u8; 96],
}
impl Default for PPCXTIAddress {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PPCAddrRec {
    pub Reserved: [u8; 3],
    pub xtiAddrLen: u8,
    pub xtiAddr: PPCXTIAddress,
}
impl Default for PPCAddrRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LocationNameRec {
    pub locationKindSelector: PPCLocationKind,
    pub u: LocationNameRec_u,
}
impl Default for LocationNameRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LocationNameRec>() == 104);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCPortRec {
    pub nameScript: ScriptCode,
    pub name: Str32,
    pub portKindsSelector: PPCPortKinds,
    pub u: PPCPortRec_u,
}
impl Default for PPCPortRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCPortRec>() == 72);

pub type PPCPortPtr = *mut PPCPortRec;

pub type PPCServiceType = u8;

pub type PPCSessionOrigin = i8;

pub type PPCPortRefNum = INTEGER;

pub type PPCSessRefNum = i32;

pub type LocationNamePtr = *mut LocationNameRec;

pub type PPCCompUPP = UniversalProcPtr;

pub type PPCFilterUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PortInfoRec {
    pub filler1: u8,
    pub authRequired: Boolean,
    pub name: PPCPortRec,
}
impl Default for PortInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PortInfoRec>() == 74);

pub type PortInfoPtr = *mut PortInfoRec;

pub type PortInfoArrayPtr = *mut PortInfoRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCOpenPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub portRefNum: PPCPortRefNum,
    pub filler1: i32,
    pub serviceType: PPCServiceType,
    pub resFlag: u8,
    pub portName: PPCPortPtr,
    pub locationName: LocationNamePtr,
    pub networkVisible: Boolean,
    pub nbpRegistered: Boolean,
}
impl Default for PPCOpenPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCOpenPBRec>() == 56);

pub type PPCOpenPBPtr = *mut PPCOpenPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCInformPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub portRefNum: PPCPortRefNum,
    pub sessRefNum: PPCSessRefNum,
    pub serviceType: PPCServiceType,
    pub autoAccept: Boolean,
    pub portName: PPCPortPtr,
    pub locationName: LocationNamePtr,
    pub userName: StringPtr,
    pub userData: u32,
    pub requestType: PPCSessionOrigin,
    pub filler: i8,
}
impl Default for PPCInformPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCInformPBRec>() == 64);

pub type PPCInformPBPtr = *mut PPCInformPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCStartPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub portRefNum: PPCPortRefNum,
    pub sessRefNum: PPCSessRefNum,
    pub serviceType: PPCServiceType,
    pub resFlag: u8,
    pub portName: PPCPortPtr,
    pub locationName: LocationNamePtr,
    pub rejectInfo: u32,
    pub userData: u32,
    pub userRefNum: u32,
}
impl Default for PPCStartPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCStartPBRec>() == 66);

pub type PPCStartPBPtr = *mut PPCStartPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCAcceptPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub filler1: INTEGER,
    pub sessRefNum: PPCSessRefNum,
}
impl Default for PPCAcceptPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCAcceptPBRec>() == 44);

pub type PPCAcceptPBPtr = *mut PPCAcceptPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCRejectPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub filler1: INTEGER,
    pub sessRefNum: PPCSessRefNum,
    pub filler2: INTEGER,
    pub filler3: i32,
    pub filler4: i32,
    pub rejectInfo: i32,
}
impl Default for PPCRejectPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCRejectPBRec>() == 58);

pub type PPCRejectPBPtr = *mut PPCRejectPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCWritePBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub filler1: INTEGER,
    pub sessRefNum: PPCSessRefNum,
    pub bufferLength: Size,
    pub actualLength: Size,
    pub bufferPtr: Ptr,
    pub more: Boolean,
    pub filler2: u8,
    pub userData: u32,
    pub blockCreator: OSType,
    pub blockType: OSType,
}
impl Default for PPCWritePBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCWritePBRec>() == 70);

pub type PPCWritePBPtr = *mut PPCWritePBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCReadPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub filler1: INTEGER,
    pub sessRefNum: PPCSessRefNum,
    pub bufferLength: Size,
    pub actualLength: Size,
    pub bufferPtr: Ptr,
    pub more: Boolean,
    pub filler2: u8,
    pub userData: u32,
    pub blockCreator: OSType,
    pub blockType: OSType,
}
impl Default for PPCReadPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCReadPBRec>() == 70);

pub type PPCReadPBPtr = *mut PPCReadPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCEndPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub filler1: INTEGER,
    pub sessRefNum: PPCSessRefNum,
}
impl Default for PPCEndPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCEndPBRec>() == 44);

pub type PPCEndPBPtr = *mut PPCEndPBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PPCClosePBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub portRefNum: PPCPortRefNum,
}
impl Default for PPCClosePBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PPCClosePBRec>() == 40);

pub type PPCClosePBPtr = *mut PPCClosePBRec;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct IPCListPortsPBRec {
    pub qLink: Ptr,
    pub csCode: u16,
    pub intUse: u16,
    pub intUsePtr: Ptr,
    pub ioCompletion: PPCCompUPP,
    pub ioResult: OSErr,
    pub Reserved: [u32; 5],
    pub filler1: INTEGER,
    pub startIndex: u16,
    pub requestCount: u16,
    pub actualCount: u16,
    pub portName: PPCPortPtr,
    pub locationName: LocationNamePtr,
    pub bufferPtr: PortInfoArrayPtr,
}
impl Default for IPCListPortsPBRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<IPCListPortsPBRec>() == 58);

pub type IPCListPortsPBPtr = *mut IPCListPortsPBRec;

pub type SleepQUPP = UniversalProcPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct SleepQRec {
    pub sleepQLink: *mut SleepQRec,
    pub sleepQType: INTEGER,
    pub sleepQProc: SleepQUPP,
    pub sleepQFlags: INTEGER,
}
impl Default for SleepQRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<SleepQRec>() == 12);

pub type SleepQRecPtr = *mut SleepQRec;

/// Power Manager 2 (PowerBooks, System 7.5 and later).
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryInfo {
    pub flags: UInt8,
    pub warningLevel: UInt8,
    pub reserved: UInt8,
    pub batteryLevel: UInt8,
    pub _align: [u16; 0],
}
impl Default for BatteryInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BatteryInfo>() == 4);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryTimeRec {
    pub expectedBatteryTime: UInt32,
    pub minimumBatteryTime: UInt32,
    pub maximumBatteryTime: UInt32,
    pub timeUntilCharged: UInt32,
}
impl Default for BatteryTimeRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BatteryTimeRec>() == 16);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WakeupTime {
    pub wakeTime: UInt32,
    pub wakeEnabled: Boolean,
    pub filler: SInt8,
}
impl Default for WakeupTime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<WakeupTime>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartupTime {
    pub startTime: UInt32,
    pub startEnabled: Boolean,
    pub filler: SInt8,
}
impl Default for StartupTime {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<StartupTime>() == 6);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityInfo {
    pub ActivityType: SInt16,
    pub ActivityTime: UInt32,
}
impl Default for ActivityInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ActivityInfo>() == 6);

pub type SoundMixerByte = SInt8;

pub type HDSpindownProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut HDQueueElement)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct HDQueueElement {
    pub hdQLink: *mut HDQueueElement,
    pub hdQType: SInt16,
    pub hdFlags: SInt16,
    pub hdProc: HDSpindownUPP,
    pub hdUser: SInt32,
}
impl Default for HDQueueElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<HDQueueElement>() == 16);

pub type PMgrStateChangeProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut PMgrQueueElement, SInt32)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct PMgrQueueElement {
    pub pmQLink: *mut PMgrQueueElement,
    pub pmQType: SInt16,
    pub pmFlags: SInt16,
    pub pmNotifyBits: SInt32,
    pub pmProc: PMgrStateChangeUPP,
    pub pmUser: SInt32,
}
impl Default for PMgrQueueElement {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<PMgrQueueElement>() == 20);

pub type PowerLevel = UInt32;

pub type PowerSourceID = SInt16;

pub type PowerHandlerProcPtr = ::core::option::Option<unsafe extern "C" fn(UInt32, *mut c_void, UInt32, *mut RegEntryID) -> OSStatus>;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerSourceParamBlock {
    pub sourceID: PowerSourceID,
    pub sourceCapacityUsage: UInt16,
    pub sourceVersion: UInt32,
    pub sourceAttr: OptionBits,
    pub sourceState: OptionBits,
    pub currentCapacity: UInt32,
    pub maxCapacity: UInt32,
    pub timeRemaining: UInt32,
    pub timeToFullCharge: UInt32,
    pub voltage: UInt32,
    pub current: SInt32,
    pub lowWarnLevel: UInt32,
    pub deadWarnLevel: UInt32,
    pub reserved: [UInt32; 16],
}
impl Default for PowerSourceParamBlock {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type PowerSourceParamBlockPtr = *mut PowerSourceParamBlock;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TPrPort {
    pub gPort: GrafPort,
    pub saveprocs: QDProcs,
    pub spare: [LONGINT; 4],
    pub fOurPtr: Boolean,
    pub fOurBits: Boolean,
}
impl Default for TPrPort {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrPort>() == 178);

pub type TPPrPort = *mut TPrPort;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TPrInfo {
    pub iDev: INTEGER,
    pub iVRes: INTEGER,
    pub iHRes: INTEGER,
    pub rPage: Rect,
}
impl Default for TPrInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrInfo>() == 14);

pub type TFeed = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TPrStl {
    pub wDev: INTEGER,
    pub iPageV: INTEGER,
    pub iPageH: INTEGER,
    pub bPort: SignedByte,
    pub feed: c_char,
}
impl Default for TPrStl {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrStl>() == 8);

pub type TScan = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TPrXInfo {
    pub iRowBytes: INTEGER,
    pub iBandV: INTEGER,
    pub iBandH: INTEGER,
    pub iDevBytes: INTEGER,
    pub iBands: INTEGER,
    pub bPatScale: SignedByte,
    pub bULThick: SignedByte,
    pub bULOffset: SignedByte,
    pub bULShadow: SignedByte,
    pub scan: c_char,
    pub bXInfoX: SignedByte,
}
impl Default for TPrXInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrXInfo>() == 16);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TPrJob {
    pub iFstPage: INTEGER,
    pub iLstPage: INTEGER,
    pub iCopies: INTEGER,
    pub bJDocLoop: SignedByte,
    pub fFromUsr: Boolean,
    pub pIdleProc: ProcPtr,
    pub pFileName: StringPtr,
    pub iFileVol: INTEGER,
    pub bFileVers: SignedByte,
    pub bJobX: SignedByte,
}
impl Default for TPrJob {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrJob>() == 20);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TPrint {
    pub iPrVersion: INTEGER,
    pub prInfo: TPrInfo,
    pub rPaper: Rect,
    pub prStl: TPrStl,
    pub prInfoPT: TPrInfo,
    pub prXInfo: TPrXInfo,
    pub prJob: TPrJob,
    pub printX: [INTEGER; 19],
}
impl Default for TPrint {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrint>() == 120);

pub type TPPrint = *mut TPrint;

pub type THPrint = *mut TPPrint;

pub type TPRect = *mut Rect;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TPrStatus {
    pub iTotPages: INTEGER,
    pub iCurPage: INTEGER,
    pub iTotCopies: INTEGER,
    pub iCurCopy: INTEGER,
    pub iTotBands: INTEGER,
    pub iCurBand: INTEGER,
    pub fPgDirty: Boolean,
    pub fImaging: Boolean,
    pub hPrint: THPrint,
    pub pPRPort: TPPrPort,
    pub hPic: PicHandle,
}
impl Default for TPrStatus {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrStatus>() == 26);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct TPrDlg {
    pub dlg: DialogRecord,
    pub pFltrProc: ModalFilterUPP,
    pub pItemProc: UserItemUPP,
    pub hPrintUsr: THPrint,
    pub fDoIt: Boolean,
    pub fDone: Boolean,
    pub lUser1: LONGINT,
    pub lUser2: LONGINT,
    pub lUser3: LONGINT,
    pub lUser4: LONGINT,
    pub iNumFst: INTEGER,
    pub iNumLst: INTEGER,
}
impl Default for TPrDlg {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<TPrDlg>() == 204);

pub type TPPrDlg = *mut TPrDlg;

pub type LaunchFlags = INTEGER;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessSerialNumber {
    pub highLongOfPSN: u32,
    pub lowLongOfPSN: u32,
}
impl Default for ProcessSerialNumber {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ProcessSerialNumber>() == 8);

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ROMlib_AppParameters_t {
    pub magic: u32,
    pub n_fsspec: INTEGER,
    pub fsspec: [FSSpec; 0],
}
impl Default for ROMlib_AppParameters_t {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type AppParametersPtr = *mut ROMlib_AppParameters_t;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct LaunchParamBlockRec {
    pub reserved1: LONGINT,
    pub reserved2: INTEGER,
    pub launchBlockID: INTEGER,
    pub launchEPBLength: LONGINT,
    pub launchFileFlags: INTEGER,
    pub launchControlFlags: LaunchFlags,
    pub launchAppSpec: FSSpecPtr,
    pub launchProcessSN: ProcessSerialNumber,
    pub launchPreferredSize: LONGINT,
    pub launchMinimumSize: LONGINT,
    pub launchAvailableSize: LONGINT,
    pub launchAppParameters: AppParametersPtr,
}
impl Default for LaunchParamBlockRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<LaunchParamBlockRec>() == 44);

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ProcessInfoRec {
    pub processInfoLength: u32,
    pub processName: StringPtr,
    pub processNumber: ProcessSerialNumber,
    pub processType: u32,
    pub processSignature: OSType,
    pub processMode: u32,
    pub processLocation: Ptr,
    pub processSize: u32,
    pub processFreeMem: u32,
    pub processLauncher: ProcessSerialNumber,
    pub processLaunchDate: u32,
    pub processActiveTime: u32,
    pub processAppSpec: FSSpecPtr,
}
impl Default for ProcessInfoRec {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<ProcessInfoRec>() == 60);

pub type ProcessInfoPtr = *mut ProcessInfoRec;

pub type StyleItem = i32;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub rgnSize: INTEGER,
    pub rgnBBox: Rect,
}
impl Default for Region {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Region>() == 10);

pub type RgnPtr = *mut Region;

pub type RgnHandle = *mut RgnPtr;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct BitMap {
    pub baseAddr: Ptr,
    pub rowBytes: INTEGER,
    pub bounds: Rect,
}
impl Default for BitMap {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<BitMap>() == 14);

pub type BitMapPtr = *mut BitMap;

pub type BitMapHandle = *mut *mut BitMap;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pattern {
    pub pat: [Byte; 8],
    pub _align: [u16; 0],
}
impl Default for Pattern {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

pub type Bits16 = [INTEGER; 16];

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub data: Bits16,
    pub mask: Bits16,
    pub hotSpot: Point,
}
impl Default for Cursor {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Cursor>() == 68);

pub type CursPtr = *mut Cursor;

pub type CursHandle = *mut CursPtr;

pub type GrafVerb = SignedByte;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Polygon {
    pub polySize: INTEGER,
    pub polyBBox: Rect,
    pub polyPoints: [Point; 1],
}
impl Default for Polygon {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<Polygon>() == 14);

pub type PolyPtr = *mut Polygon;

pub type PolyHandle = *mut PolyPtr;

#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontInfo {
    pub ascent: INTEGER,
    pub descent: INTEGER,
    pub widMax: INTEGER,
    pub leading: INTEGER,
}
impl Default for FontInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<FontInfo>() == 8);

pub type QDTextUPP = UniversalProcPtr;
/// How a `QDTextProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDTextProcInfo: ProcInfoType = 0x00003F80;
/// What the Toolbox takes for a `QDTextProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDTextUPP(userRoutine: QDTextProcPtr) -> QDTextUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDTextProcPtr, QDTextUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDTextProcPtr, ProcPtr>(userRoutine), uppQDTextProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDTextUPP(userUPP: QDTextUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDLineUPP = UniversalProcPtr;
/// How a `QDLineProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDLineProcInfo: ProcInfoType = 0x000000C0;
/// What the Toolbox takes for a `QDLineProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDLineUPP(userRoutine: QDLineProcPtr) -> QDLineUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDLineProcPtr, QDLineUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDLineProcPtr, ProcPtr>(userRoutine), uppQDLineProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDLineUPP(userUPP: QDLineUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDRectUPP = UniversalProcPtr;
/// How a `QDRectProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDRectProcInfo: ProcInfoType = 0x00000340;
/// What the Toolbox takes for a `QDRectProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDRectUPP(userRoutine: QDRectProcPtr) -> QDRectUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDRectProcPtr, QDRectUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDRectProcPtr, ProcPtr>(userRoutine), uppQDRectProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDRectUPP(userUPP: QDRectUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDRRectUPP = UniversalProcPtr;
/// How a `QDRRectProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDRRectProcInfo: ProcInfoType = 0x00002B40;
/// What the Toolbox takes for a `QDRRectProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDRRectUPP(userRoutine: QDRRectProcPtr) -> QDRRectUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDRRectProcPtr, QDRRectUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDRRectProcPtr, ProcPtr>(userRoutine), uppQDRRectProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDRRectUPP(userUPP: QDRRectUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDOvalUPP = UniversalProcPtr;
/// How a `QDOvalProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDOvalProcInfo: ProcInfoType = 0x00000340;
/// What the Toolbox takes for a `QDOvalProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDOvalUPP(userRoutine: QDOvalProcPtr) -> QDOvalUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDOvalProcPtr, QDOvalUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDOvalProcPtr, ProcPtr>(userRoutine), uppQDOvalProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDOvalUPP(userUPP: QDOvalUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDArcUPP = UniversalProcPtr;
/// How a `QDArcProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDArcProcInfo: ProcInfoType = 0x00002B40;
/// What the Toolbox takes for a `QDArcProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDArcUPP(userRoutine: QDArcProcPtr) -> QDArcUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDArcProcPtr, QDArcUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDArcProcPtr, ProcPtr>(userRoutine), uppQDArcProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDArcUPP(userUPP: QDArcUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDPolyUPP = UniversalProcPtr;
/// How a `QDPolyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDPolyProcInfo: ProcInfoType = 0x00000340;
/// What the Toolbox takes for a `QDPolyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDPolyUPP(userRoutine: QDPolyProcPtr) -> QDPolyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDPolyProcPtr, QDPolyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDPolyProcPtr, ProcPtr>(userRoutine), uppQDPolyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDPolyUPP(userUPP: QDPolyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDRgnUPP = UniversalProcPtr;
/// How a `QDRgnProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDRgnProcInfo: ProcInfoType = 0x00000340;
/// What the Toolbox takes for a `QDRgnProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDRgnUPP(userRoutine: QDRgnProcPtr) -> QDRgnUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDRgnProcPtr, QDRgnUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDRgnProcPtr, ProcPtr>(userRoutine), uppQDRgnProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDRgnUPP(userUPP: QDRgnUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDBitsUPP = UniversalProcPtr;
/// How a `QDBitsProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDBitsProcInfo: ProcInfoType = 0x0000EFC0;
/// What the Toolbox takes for a `QDBitsProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDBitsUPP(userRoutine: QDBitsProcPtr) -> QDBitsUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDBitsProcPtr, QDBitsUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDBitsProcPtr, ProcPtr>(userRoutine), uppQDBitsProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDBitsUPP(userUPP: QDBitsUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDCommentUPP = UniversalProcPtr;
/// How a `QDCommentProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDCommentProcInfo: ProcInfoType = 0x00000E80;
/// What the Toolbox takes for a `QDCommentProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDCommentUPP(userRoutine: QDCommentProcPtr) -> QDCommentUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDCommentProcPtr, QDCommentUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDCommentProcPtr, ProcPtr>(userRoutine), uppQDCommentProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDCommentUPP(userUPP: QDCommentUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDTexMeasUPP = UniversalProcPtr;
/// How a `QDTexMeasProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDTexMeasProcInfo: ProcInfoType = 0x0000FFA0;
/// What the Toolbox takes for a `QDTexMeasProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDTexMeasUPP(userRoutine: QDTexMeasProcPtr) -> QDTexMeasUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDTexMeasProcPtr, QDTexMeasUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDTexMeasProcPtr, ProcPtr>(userRoutine), uppQDTexMeasProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDTexMeasUPP(userUPP: QDTexMeasUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDGetPicUPP = UniversalProcPtr;
/// How a `QDGetPicProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDGetPicProcInfo: ProcInfoType = 0x000002C0;
/// What the Toolbox takes for a `QDGetPicProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDGetPicUPP(userRoutine: QDGetPicProcPtr) -> QDGetPicUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDGetPicProcPtr, QDGetPicUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDGetPicProcPtr, ProcPtr>(userRoutine), uppQDGetPicProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDGetPicUPP(userUPP: QDGetPicUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QDPutPicUPP = UniversalProcPtr;
/// How a `QDPutPicProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQDPutPicProcInfo: ProcInfoType = 0x000002C0;
/// What the Toolbox takes for a `QDPutPicProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQDPutPicUPP(userRoutine: QDPutPicProcPtr) -> QDPutPicUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QDPutPicProcPtr, QDPutPicUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QDPutPicProcPtr, ProcPtr>(userRoutine), uppQDPutPicProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQDPutPicUPP(userUPP: QDPutPicUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct QDProcs {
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
}
impl Default for QDProcs {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<QDProcs>() == 52);

pub type QDProcsPtr = *mut QDProcs;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct GrafPort {
    pub device: INTEGER,
    pub portBits: BitMap,
    pub portRect: Rect,
    pub visRgn: RgnHandle,
    pub clipRgn: RgnHandle,
    pub bkPat: Pattern,
    pub fillPat: Pattern,
    pub pnLoc: Point,
    pub pnSize: Point,
    pub pnMode: INTEGER,
    pub pnPat: Pattern,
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
    pub grafProcs: QDProcsPtr,
}
impl Default for GrafPort {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[cfg(target_pointer_width = "32")]
const _: () = assert!(::core::mem::size_of::<GrafPort>() == 108);

pub type GrafPtr = *mut GrafPort;
