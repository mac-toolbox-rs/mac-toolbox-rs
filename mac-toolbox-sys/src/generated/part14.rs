/// `OpenInstalledDriver`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenInstalledDriver(refNum: DriverRefNum, ioPermission: SInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenInstalledDriver")] fn OpenInstalledDriver(refNum: DriverRefNum, ioPermission: SInt8) -> u32; }
    let __r = OpenInstalledDriver(refNum, ioPermission);
    __r as OSErr
}

/// `RemoveDriver`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveDriver(refNum: DriverRefNum, Immediate: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveDriver")] fn RemoveDriver(refNum: DriverRefNum, Immediate: Boolean) -> u32; }
    let __r = RemoveDriver(refNum, Immediate);
    __r as OSErr
}

/// `RenameDriver`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RenameDriver(refNum: DriverRefNum, newDriverName: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RenameDriver")] fn RenameDriver(refNum: DriverRefNum, newDriverName: StringPtr) -> u32; }
    let __r = RenameDriver(refNum, newDriverName);
    __r as OSErr
}

/// `ScanDriverCandidates`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ScanDriverCandidates(deviceID: RegEntryIDPtr, fileBasedDrivers: FileBasedDriverRecordPtr, nFileBasedDrivers: ItemCount, matchingDrivers: FileBasedDriverRecordPtr, nMatchingDrivers: *mut ItemCount) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScanDriverCandidates")] fn ScanDriverCandidates(deviceID: RegEntryIDPtr, fileBasedDrivers: FileBasedDriverRecordPtr, nFileBasedDrivers: ItemCount, matchingDrivers: FileBasedDriverRecordPtr, nMatchingDrivers: *mut ItemCount) -> u32; }
    let __r = ScanDriverCandidates(deviceID, fileBasedDrivers, nFileBasedDrivers, matchingDrivers, nMatchingDrivers);
    __r as OSErr
}

/// `GetIOCommandInfo`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIOCommandInfo(ID: IOCommandID, contents: *mut IOCommandContents, command: *mut IOCommandCode, kind: *mut IOCommandKind) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIOCommandInfo")] fn GetIOCommandInfo(ID: IOCommandID, contents: *mut IOCommandContents, command: *mut IOCommandCode, kind: *mut IOCommandKind) -> u32; }
    let __r = GetIOCommandInfo(ID, contents, command, kind);
    __r as OSErr
}

/// `IOCommandIsComplete`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IOCommandIsComplete(ID: IOCommandID, result: OSErr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IOCommandIsComplete")] fn IOCommandIsComplete(ID: IOCommandID, result: OSErr) -> u32; }
    let __r = IOCommandIsComplete(ID, result);
    __r as OSErr
}

/// `CompareFileCandToPropCand`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompareFileCandToPropCand(device: *mut RegEntryID, deviceName: StringPtr, propBasedCandidate: DriverTypePtr, fileBasedCandidate: FileBasedDriverRecordPtr) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompareFileCandToPropCand")] fn CompareFileCandToPropCand(device: *mut RegEntryID, deviceName: StringPtr, propBasedCandidate: DriverTypePtr, fileBasedCandidate: FileBasedDriverRecordPtr) -> u32; }
    let __r = CompareFileCandToPropCand(device, deviceName, propBasedCandidate, fileBasedCandidate);
    __r as SInt16
}

/// `CompatibleDriverNames`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompatibleDriverNames(nameInfoStr: StringPtr, compatibleNames: StringPtr, nCompatibleNames: ItemCount, nameCount: *mut SInt32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompatibleDriverNames")] fn CompatibleDriverNames(nameInfoStr: StringPtr, compatibleNames: StringPtr, nCompatibleNames: ItemCount, nameCount: *mut SInt32) -> u32; }
    let __r = CompatibleDriverNames(nameInfoStr, compatibleNames, nCompatibleNames, nameCount);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCompatibleProperty`, from the SDK's `DriverLoader`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCompatibleProperty")] pub fn GetCompatibleProperty(device: *mut RegEntryID, compatibleNames: *mut StringPtr, nCompatibleNames: *mut ItemCount);
}

/// `GetDriverDescription`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDriverDescription(fragmentPtr: LogicalAddress, theDriverDesc: *mut DriverDescriptionPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDriverDescription")] fn GetDriverDescription(fragmentPtr: LogicalAddress, theDriverDesc: *mut DriverDescriptionPtr) -> u32; }
    let __r = GetDriverDescription(fragmentPtr, theDriverDesc);
    __r as OSErr
}

/// `InstallDriverFromResource`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallDriverFromResource(theRsrcID: SInt16, theRsrcName: ConstStr255Param, theDevice: RegEntryIDPtr, theBeginningUnit: UnitNumber, theEndingUnit: UnitNumber, theRefNum: *mut DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallDriverFromResource")] fn InstallDriverFromResource(theRsrcID: SInt16, theRsrcName: ConstStr255Param, theDevice: RegEntryIDPtr, theBeginningUnit: UnitNumber, theEndingUnit: UnitNumber, theRefNum: *mut DriverRefNum) -> u32; }
    let __r = InstallDriverFromResource(theRsrcID, theRsrcName, theDevice, theBeginningUnit, theEndingUnit, theRefNum);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurrentExecutionLevel`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurrentExecutionLevel")] pub fn CurrentExecutionLevel() -> ExecutionLevel;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpTime`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpTime")] pub fn UpTime() -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AbsoluteDeltaToDuration`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AbsoluteDeltaToDuration")] pub fn AbsoluteDeltaToDuration(leftAbsoluteTime: AbsoluteTime, rightAbsoluteTime: AbsoluteTime) -> Duration;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DurationToAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DurationToAbsolute")] pub fn DurationToAbsolute(duration: Duration) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddDurationToAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddDurationToAbsolute")] pub fn AddDurationToAbsolute(duration: Duration, absoluteTime: AbsoluteTime) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DelayFor`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DelayFor")] pub fn DelayFor(expirationTime: Duration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DelayForHardware`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DelayForHardware")] pub fn DelayForHardware(absoluteTime: AbsoluteTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetInterruptTimer`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetInterruptTimer")] pub fn SetInterruptTimer(expirationTime: *const AbsoluteTime, handler: SecondaryInterruptHandler2, p1: *mut c_void, timer: *mut TimerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CancelTimer`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CancelTimer")] pub fn CancelTimer(timer: TimerID, timeRemaining: *mut AbsoluteTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SynchronizeIO`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SynchronizeIO")] pub fn SynchronizeIO();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstallInterruptFunctions`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallInterruptFunctions")] pub fn InstallInterruptFunctions(setID: InterruptSetID, member: InterruptMemberNumber, refCon: *mut c_void, handlerFunction: InterruptHandler, enableFunction: InterruptEnabler, disableFunction: InterruptDisabler) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetInterruptFunctions`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetInterruptFunctions")] pub fn GetInterruptFunctions(setID: InterruptSetID, member: InterruptMemberNumber, refCon: *mut *mut c_void, handlerFunction: *mut InterruptHandler, enableFunction: *mut InterruptEnabler, disableFunction: *mut InterruptDisabler) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PoolAllocateResident`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PoolAllocateResident")] pub fn PoolAllocateResident(byteSize: ByteCount, clear: Boolean) -> LogicalAddress;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PoolDeallocate`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PoolDeallocate")] pub fn PoolDeallocate(address: LogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MemAllocatePhysicallyContiguous`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MemAllocatePhysicallyContiguous")] pub fn MemAllocatePhysicallyContiguous(byteSize: ByteCount, clear: Boolean) -> LogicalAddress;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MemDeallocatePhysicallyContiguous`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MemDeallocatePhysicallyContiguous")] pub fn MemDeallocatePhysicallyContiguous(address: LogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetLogicalPageSize`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetLogicalPageSize")] pub fn GetLogicalPageSize() -> ByteCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrepareMemoryForIO`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrepareMemoryForIO")] pub fn PrepareMemoryForIO(theIOPreparationTable: *mut IOPreparationTable) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CheckpointIO`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CheckpointIO")] pub fn CheckpointIO(theIOPreparation: IOPreparationID, theOptions: IOCheckpointOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AbsoluteDeltaToNanoseconds`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AbsoluteDeltaToNanoseconds")] pub fn AbsoluteDeltaToNanoseconds(leftAbsoluteTime: AbsoluteTime, rightAbsoluteTime: AbsoluteTime) -> Nanoseconds;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AbsoluteToNanoseconds`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AbsoluteToNanoseconds")] pub fn AbsoluteToNanoseconds(absoluteTime: AbsoluteTime) -> Nanoseconds;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddAbsoluteToAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddAbsoluteToAbsolute")] pub fn AddAbsoluteToAbsolute(absoluteTime1: AbsoluteTime, absoluteTime2: AbsoluteTime) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddAtomic`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddAtomic")] pub fn AddAtomic(amount: SInt32, value: *mut SInt32) -> SInt32;
}

/// `AddAtomic16`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddAtomic16(amount: SInt32, value: *mut SInt16) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddAtomic16")] fn AddAtomic16(amount: SInt32, value: *mut SInt16) -> u32; }
    let __r = AddAtomic16(amount, value);
    __r as SInt16
}

/// `AddAtomic8`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddAtomic8(amount: SInt32, value: *mut SInt8) -> SInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddAtomic8")] fn AddAtomic8(amount: SInt32, value: *mut SInt8) -> u32; }
    let __r = AddAtomic8(amount, value);
    __r as SInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddNanosecondsToAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddNanosecondsToAbsolute")] pub fn AddNanosecondsToAbsolute(nanoseconds: Nanoseconds, absoluteTime: AbsoluteTime) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitAndAtomic`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitAndAtomic")] pub fn BitAndAtomic(mask: UInt32, value: *mut UInt32) -> UInt32;
}

/// `BitAndAtomic16`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitAndAtomic16(mask: UInt32, value: *mut UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitAndAtomic16")] fn BitAndAtomic16(mask: UInt32, value: *mut UInt16) -> u32; }
    let __r = BitAndAtomic16(mask, value);
    __r as UInt16
}

/// `BitAndAtomic8`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitAndAtomic8(mask: UInt32, value: *mut UInt8) -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitAndAtomic8")] fn BitAndAtomic8(mask: UInt32, value: *mut UInt8) -> u32; }
    let __r = BitAndAtomic8(mask, value);
    __r as UInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitOrAtomic`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitOrAtomic")] pub fn BitOrAtomic(mask: UInt32, value: *mut UInt32) -> UInt32;
}

/// `BitOrAtomic16`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitOrAtomic16(mask: UInt32, value: *mut UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitOrAtomic16")] fn BitOrAtomic16(mask: UInt32, value: *mut UInt16) -> u32; }
    let __r = BitOrAtomic16(mask, value);
    __r as UInt16
}

/// `BitOrAtomic8`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitOrAtomic8(mask: UInt32, value: *mut UInt8) -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitOrAtomic8")] fn BitOrAtomic8(mask: UInt32, value: *mut UInt8) -> u32; }
    let __r = BitOrAtomic8(mask, value);
    __r as UInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BitXorAtomic`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitXorAtomic")] pub fn BitXorAtomic(mask: UInt32, value: *mut UInt32) -> UInt32;
}

/// `BitXorAtomic16`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitXorAtomic16(mask: UInt32, value: *mut UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitXorAtomic16")] fn BitXorAtomic16(mask: UInt32, value: *mut UInt16) -> u32; }
    let __r = BitXorAtomic16(mask, value);
    __r as UInt16
}

/// `BitXorAtomic8`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BitXorAtomic8(mask: UInt32, value: *mut UInt8) -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BitXorAtomic8")] fn BitXorAtomic8(mask: UInt32, value: *mut UInt8) -> u32; }
    let __r = BitXorAtomic8(mask, value);
    __r as UInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockCopy`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockCopy")] pub fn BlockCopy(srcPtr: *const c_void, destPtr: *mut c_void, byteCount: Size);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CStrCat`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrCat")] pub fn CStrCat(dst: *mut c_char, src: *const c_char) -> *mut c_char;
}

/// `CStrCmp`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CStrCmp(str1: *const c_char, str2: *const c_char) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrCmp")] fn CStrCmp(str1: *const c_char, str2: *const c_char) -> u32; }
    let __r = CStrCmp(str1, str2);
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CStrCopy`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrCopy")] pub fn CStrCopy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CStrLen`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrLen")] pub fn CStrLen(src: *const c_char) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CStrNCat`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrNCat")] pub fn CStrNCat(dst: *mut c_char, src: *const c_char, max: UInt32) -> *mut c_char;
}

/// `CStrNCmp`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CStrNCmp(str1: *const c_char, str2: *const c_char, max: UInt32) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrNCmp")] fn CStrNCmp(str1: *const c_char, str2: *const c_char, max: UInt32) -> u32; }
    let __r = CStrNCmp(str1, str2, max);
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CStrNCopy`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrNCopy")] pub fn CStrNCopy(dst: *mut c_char, src: *const c_char, max: UInt32) -> *mut c_char;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CStrToPStr`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CStrToPStr")] pub fn CStrToPStr(dst: *mut Byte, src: *const c_char);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ChangeInterruptSetOptions`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ChangeInterruptSetOptions")] pub fn ChangeInterruptSetOptions(setID: InterruptSetID, options: InterruptSetOptions) -> OSStatus;
}

/// `CompareAndSwap`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompareAndSwap(oldValue: i32, newValue: i32, Value: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompareAndSwap")] fn CompareAndSwap(oldValue: i32, newValue: i32, Value: *mut i32) -> u32; }
    let __r = CompareAndSwap(oldValue, newValue, Value);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateInterruptSet`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateInterruptSet")] pub fn CreateInterruptSet(parentSet: InterruptSetID, parentMember: InterruptMemberNumber, setSize: InterruptMemberNumber, setID: *mut InterruptSetID, options: InterruptSetOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CreateSoftwareInterrupt`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateSoftwareInterrupt")] pub fn CreateSoftwareInterrupt(handler: SoftwareInterruptHandler, task: TaskID, p1: *const c_void, persistent: Boolean, softwareInterrupt: *mut SoftwareInterruptID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurrentTaskID`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurrentTaskID")] pub fn CurrentTaskID() -> TaskID;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DecrementAtomic`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecrementAtomic")] pub fn DecrementAtomic(value: *mut SInt32) -> SInt32;
}

/// `DecrementAtomic16`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecrementAtomic16(value: *mut SInt16) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecrementAtomic16")] fn DecrementAtomic16(value: *mut SInt16) -> u32; }
    let __r = DecrementAtomic16(value);
    __r as SInt16
}

/// `DecrementAtomic8`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecrementAtomic8(value: *mut SInt8) -> SInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecrementAtomic8")] fn DecrementAtomic8(value: *mut SInt8) -> u32; }
    let __r = DecrementAtomic8(value);
    __r as SInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeleteSoftwareInterrupt`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteSoftwareInterrupt")] pub fn DeleteSoftwareInterrupt(softwareInterrupt: SoftwareInterruptID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeviceProbe`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeviceProbe")] pub fn DeviceProbe(theSrc: *mut c_void, theDest: *mut c_void, AccessType: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DurationToNanoseconds`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DurationToNanoseconds")] pub fn DurationToNanoseconds(duration: Duration) -> Nanoseconds;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlushProcessorCache`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushProcessorCache")] pub fn FlushProcessorCache(spaceID: AddressSpaceID, base: LogicalAddress, length: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDataCacheLineSize`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDataCacheLineSize")] pub fn GetDataCacheLineSize() -> ByteCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetInterruptSetOptions`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetInterruptSetOptions")] pub fn GetInterruptSetOptions(setID: InterruptSetID, options: *mut InterruptSetOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPageInformation`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPageInformation")] pub fn GetPageInformation(theAddressSpace: AddressSpaceID, theBase: LogicalAddress, theLength: ByteCount, theVersion: PBVersion, thePageInfo: *mut PageInformation) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseInfo`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseInfo")] pub fn GetTimeBaseInfo(minAbsoluteTimeDelta: *mut UInt32, theAbsoluteTimeToNanosecondNumerator: *mut UInt32, theAbsoluteTimeToNanosecondDenominator: *mut UInt32, theProcessorToAbsoluteTimeNumerator: *mut UInt32, theProcessorToAbsoluteTimeDenominator: *mut UInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IncrementAtomic`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IncrementAtomic")] pub fn IncrementAtomic(value: *mut SInt32) -> SInt32;
}

/// `IncrementAtomic16`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IncrementAtomic16(value: *mut SInt16) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IncrementAtomic16")] fn IncrementAtomic16(value: *mut SInt16) -> u32; }
    let __r = IncrementAtomic16(value);
    __r as SInt16
}

/// `IncrementAtomic8`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IncrementAtomic8(value: *mut SInt8) -> SInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IncrementAtomic8")] fn IncrementAtomic8(value: *mut SInt8) -> u32; }
    let __r = IncrementAtomic8(value);
    __r as SInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NanosecondsToAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NanosecondsToAbsolute")] pub fn NanosecondsToAbsolute(nanoseconds: Nanoseconds) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NanosecondsToDuration`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NanosecondsToDuration")] pub fn NanosecondsToDuration(nanoseconds: Nanoseconds) -> Duration;
}

/// `PBDequeue`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDequeue(qElement: QElemPtr, qHeader: QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDequeue")] fn PBDequeue(qElement: QElemPtr, qHeader: QHdrPtr) -> u32; }
    let __r = PBDequeue(qElement, qHeader);
    __r as OSErr
}

/// `PBDequeueFirst`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDequeueFirst(qHeader: QHdrPtr, theFirstqElem: *mut QElemPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDequeueFirst")] fn PBDequeueFirst(qHeader: QHdrPtr, theFirstqElem: *mut QElemPtr) -> u32; }
    let __r = PBDequeueFirst(qHeader, theFirstqElem);
    __r as OSErr
}

/// `PBDequeueLast`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDequeueLast(qHeader: QHdrPtr, theLastqElem: *mut QElemPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDequeueLast")] fn PBDequeueLast(qHeader: QHdrPtr, theLastqElem: *mut QElemPtr) -> u32; }
    let __r = PBDequeueLast(qHeader, theLastqElem);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBEnqueue`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBEnqueue")] pub fn PBEnqueue(qElement: QElemPtr, qHeader: QHdrPtr);
}

/// `PBEnqueueLast`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBEnqueueLast(qElement: QElemPtr, qHeader: QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBEnqueueLast")] fn PBEnqueueLast(qElement: QElemPtr, qHeader: QHdrPtr) -> u32; }
    let __r = PBEnqueueLast(qElement, qHeader);
    __r as OSErr
}

/// `PBQueueCreate`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBQueueCreate(qHeader: *mut QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBQueueCreate")] fn PBQueueCreate(qHeader: *mut QHdrPtr) -> u32; }
    let __r = PBQueueCreate(qHeader);
    __r as OSErr
}

/// `PBQueueDelete`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBQueueDelete(qHeader: QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBQueueDelete")] fn PBQueueDelete(qHeader: QHdrPtr) -> u32; }
    let __r = PBQueueDelete(qHeader);
    __r as OSErr
}

/// `PBQueueInit`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBQueueInit(qHeader: QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBQueueInit")] fn PBQueueInit(qHeader: QHdrPtr) -> u32; }
    let __r = PBQueueInit(qHeader);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PStrCat`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrCat")] pub fn PStrCat(dst: StringPtr, src: ConstStr255Param) -> StringPtr;
}

/// `PStrCmp`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PStrCmp(str1: ConstStr255Param, str2: ConstStr255Param) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrCmp")] fn PStrCmp(str1: ConstStr255Param, str2: ConstStr255Param) -> u32; }
    let __r = PStrCmp(str1, str2);
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PStrCopy`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrCopy")] pub fn PStrCopy(dst: StringPtr, src: ConstStr255Param) -> StringPtr;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PStrLen`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrLen")] pub fn PStrLen(src: ConstStr255Param) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PStrNCat`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrNCat")] pub fn PStrNCat(dst: StringPtr, src: ConstStr255Param, max: UInt32) -> StringPtr;
}

/// `PStrNCmp`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PStrNCmp(str1: ConstStr255Param, str2: ConstStr255Param, max: UInt32) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrNCmp")] fn PStrNCmp(str1: ConstStr255Param, str2: ConstStr255Param, max: UInt32) -> u32; }
    let __r = PStrNCmp(str1, str2, max);
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PStrNCopy`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrNCopy")] pub fn PStrNCopy(dst: StringPtr, src: ConstStr255Param, max: UInt32) -> StringPtr;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PStrToCStr`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PStrToCStr")] pub fn PStrToCStr(dst: *mut c_char, src: *const Byte);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SendSoftwareInterrupt`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SendSoftwareInterrupt")] pub fn SendSoftwareInterrupt(softwareInterrupt: SoftwareInterruptID, p2: *const c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetProcessorCacheMode`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetProcessorCacheMode")] pub fn SetProcessorCacheMode(theAddressSpace: AddressSpaceID, theBase: *mut c_void, theLength: ByteCount, theMode: ProcessorCacheMode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SubAbsoluteFromAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SubAbsoluteFromAbsolute")] pub fn SubAbsoluteFromAbsolute(leftAbsoluteTime: AbsoluteTime, rightAbsoluteTime: AbsoluteTime) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SubDurationFromAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SubDurationFromAbsolute")] pub fn SubDurationFromAbsolute(duration: Duration, absoluteTime: AbsoluteTime) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SubNanosecondsFromAbsolute`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SubNanosecondsFromAbsolute")] pub fn SubNanosecondsFromAbsolute(nanoseconds: Nanoseconds, absoluteTime: AbsoluteTime) -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysDebug`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysDebug")] pub fn SysDebug();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysDebugStr`, from the SDK's `DriverServices`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysDebugStr")] pub fn SysDebugStr(str: StringPtr);
}

/// `TestAndClear`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TestAndClear(bit: UInt32, startAddress: *mut UInt8) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TestAndClear")] fn TestAndClear(bit: UInt32, startAddress: *mut UInt8) -> u32; }
    let __r = TestAndClear(bit, startAddress);
    __r as Boolean
}

/// `TestAndSet`, from the SDK's `DriverServices`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TestAndSet(bit: UInt32, startAddress: *mut UInt8) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TestAndSet")] fn TestAndSet(bit: UInt32, startAddress: *mut UInt8) -> u32; }
    let __r = TestAndSet(bit, startAddress);
    __r as Boolean
}

/// `EWrite`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EWrite(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EWrite")] fn EWrite(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = EWrite(thePBptr, async_);
    __r as OSErr
}
/// `EWrite`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EWrite(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_EWrite(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_EWrite(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `EAttachPH`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EAttachPH(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EAttachPH")] fn EAttachPH(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = EAttachPH(thePBptr, async_);
    __r as OSErr
}
/// `EAttachPH`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EAttachPH(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_EAttachPH(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_EAttachPH(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `EDetachPH`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EDetachPH(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EDetachPH")] fn EDetachPH(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = EDetachPH(thePBptr, async_);
    __r as OSErr
}
/// `EDetachPH`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EDetachPH(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_EDetachPH(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_EDetachPH(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ERead`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ERead(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ERead")] fn ERead(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = ERead(thePBptr, async_);
    __r as OSErr
}
/// `ERead`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ERead(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ERead(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ERead(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ERdCancel`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ERdCancel(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ERdCancel")] fn ERdCancel(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = ERdCancel(thePBptr, async_);
    __r as OSErr
}
/// `ERdCancel`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ERdCancel(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ERdCancel(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ERdCancel(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `EGetInfo`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EGetInfo(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EGetInfo")] fn EGetInfo(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = EGetInfo(thePBptr, async_);
    __r as OSErr
}
/// `EGetInfo`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EGetInfo(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_EGetInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_EGetInfo(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ESetGeneral`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ESetGeneral(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ESetGeneral")] fn ESetGeneral(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = ESetGeneral(thePBptr, async_);
    __r as OSErr
}
/// `ESetGeneral`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ESetGeneral(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ESetGeneral(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ESetGeneral(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `EAddMulti`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EAddMulti(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EAddMulti")] fn EAddMulti(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = EAddMulti(thePBptr, async_);
    __r as OSErr
}
/// `EAddMulti`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EAddMulti(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_EAddMulti(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_EAddMulti(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `EDelMulti`, from the SDK's `ENET`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EDelMulti(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EDelMulti")] fn EDelMulti(thePBptr: EParamBlkPtr, async_: Boolean) -> u32; }
    let __r = EDelMulti(thePBptr, async_);
    __r as OSErr
}
/// `EDelMulti`, from the SDK's `ENET`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EDelMulti(thePBptr: EParamBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_EDelMulti(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_EDelMulti(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `InitEditionPackVersion`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitEditionPackVersion(unused: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitEditionPackVersion")] fn InitEditionPackVersion(unused: INTEGER) -> u32; }
    let __r = InitEditionPackVersion(unused);
    __r as OSErr
}
/// `InitEditionPackVersion`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitEditionPackVersion(unused: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x303C, 0x0100, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) unused as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewSection`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewSection(container: EditionContainerSpecPtr, section_doc: FSSpecPtr, kind: SectionType, section_id: i32, initial_mode: UpdateMode, section_out: *mut SectionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewSection")] fn NewSection(container: EditionContainerSpecPtr, section_doc: FSSpecPtr, kind: SectionType, section_id: i32, initial_mode: UpdateMode, section_out: *mut SectionHandle) -> u32; }
    let __r = NewSection(container, section_doc, kind, section_id, initial_mode, section_out);
    __r as OSErr
}
/// `NewSection`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewSection(container: EditionContainerSpecPtr, section_doc: FSSpecPtr, kind: SectionType, section_id: i32, initial_mode: UpdateMode, section_out: *mut SectionHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0A02, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) container as usize as u32,
        a1 = in(reg) section_doc as usize as u32,
        a2 = in(reg_data) kind as u8,
        a3 = in(reg) section_id as u32,
        a4 = in(reg) initial_mode as u16,
        a5 = in(reg) section_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RegisterSection`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RegisterSection(section_doc: FSSpecPtr, section: SectionHandle, alias_was_updated_p_out: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterSection")] fn RegisterSection(section_doc: FSSpecPtr, section: SectionHandle, alias_was_updated_p_out: *mut Boolean) -> u32; }
    let __r = RegisterSection(section_doc, section, alias_was_updated_p_out);
    __r as OSErr
}
/// `RegisterSection`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterSection(section_doc: FSSpecPtr, section: SectionHandle, alias_was_updated_p_out: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0604, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) section_doc as usize as u32,
        a1 = in(reg) section as usize as u32,
        a2 = in(reg) alias_was_updated_p_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UnRegisterSection`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnRegisterSection(section: SectionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnRegisterSection")] fn UnRegisterSection(section: SectionHandle) -> u32; }
    let __r = UnRegisterSection(section);
    __r as OSErr
}
/// `UnRegisterSection`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnRegisterSection(section: SectionHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0206, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) section as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsRegisteredSection`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsRegisteredSection(section: SectionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsRegisteredSection")] fn IsRegisteredSection(section: SectionHandle) -> u32; }
    let __r = IsRegisteredSection(section);
    __r as OSErr
}
/// `IsRegisteredSection`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsRegisteredSection(section: SectionHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0208, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) section as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AssociateSection`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AssociateSection(section: SectionHandle, new_section_doc: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AssociateSection")] fn AssociateSection(section: SectionHandle, new_section_doc: FSSpecPtr) -> u32; }
    let __r = AssociateSection(section, new_section_doc);
    __r as OSErr
}
/// `AssociateSection`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AssociateSection(section: SectionHandle, new_section_doc: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040C, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) section as usize as u32,
        a1 = in(reg) new_section_doc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CreateEditionContainerFile`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateEditionContainerFile(edition_file: FSSpecPtr, creator: OSType, edition_file_name_script: ScriptCode) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateEditionContainerFile")] fn CreateEditionContainerFile(edition_file: FSSpecPtr, creator: OSType, edition_file_name_script: ScriptCode) -> u32; }
    let __r = CreateEditionContainerFile(edition_file, creator, edition_file_name_script);
    __r as OSErr
}
/// `CreateEditionContainerFile`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CreateEditionContainerFile(edition_file: FSSpecPtr, creator: OSType, edition_file_name_script: ScriptCode) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x303C, 0x050E, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition_file as usize as u32,
        a1 = in(reg) creator as u32,
        a2 = in(reg) edition_file_name_script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteEditionContainerFile`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteEditionContainerFile(edition_file: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteEditionContainerFile")] fn DeleteEditionContainerFile(edition_file: FSSpecPtr) -> u32; }
    let __r = DeleteEditionContainerFile(edition_file);
    __r as OSErr
}
/// `DeleteEditionContainerFile`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteEditionContainerFile(edition_file: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0210, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition_file as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetEditionFormatMark`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetEditionFormatMark(edition: EditionRefNum, format: FormatType, mark: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEditionFormatMark")] fn SetEditionFormatMark(edition: EditionRefNum, format: FormatType, mark: i32) -> u32; }
    let __r = SetEditionFormatMark(edition, format, mark);
    __r as OSErr
}
/// `SetEditionFormatMark`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetEditionFormatMark(edition: EditionRefNum, format: FormatType, mark: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0620, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition as usize as u32,
        a1 = in(reg) format as u32,
        a2 = in(reg) mark as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetEditionFormatMark`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetEditionFormatMark(edition: EditionRefNum, format: FormatType, currentMark: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEditionFormatMark")] fn GetEditionFormatMark(edition: EditionRefNum, format: FormatType, currentMark: *mut i32) -> u32; }
    let __r = GetEditionFormatMark(edition, format, currentMark);
    __r as OSErr
}
/// `GetEditionFormatMark`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetEditionFormatMark(edition: EditionRefNum, format: FormatType, currentMark: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x061E, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition as usize as u32,
        a1 = in(reg) format as u32,
        a2 = in(reg) currentMark as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OpenEdition`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenEdition(subscriber_section: SectionHandle, ref_num: *mut EditionRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenEdition")] fn OpenEdition(subscriber_section: SectionHandle, ref_num: *mut EditionRefNum) -> u32; }
    let __r = OpenEdition(subscriber_section, ref_num);
    __r as OSErr
}
/// `OpenEdition`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenEdition(subscriber_section: SectionHandle, ref_num: *mut EditionRefNum) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0412, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) subscriber_section as usize as u32,
        a1 = in(reg) ref_num as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `EditionHasFormat`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EditionHasFormat(edition: EditionRefNum, format: FormatType, format_size: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EditionHasFormat")] fn EditionHasFormat(edition: EditionRefNum, format: FormatType, format_size: *mut Size) -> u32; }
    let __r = EditionHasFormat(edition, format, format_size);
    __r as OSErr
}
/// `EditionHasFormat`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EditionHasFormat(edition: EditionRefNum, format: FormatType, format_size: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0618, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition as usize as u32,
        a1 = in(reg) format as u32,
        a2 = in(reg) format_size as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReadEdition`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReadEdition(edition: EditionRefNum, format: FormatType, buffer: Ptr, buffer_size: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReadEdition")] fn ReadEdition(edition: EditionRefNum, format: FormatType, buffer: Ptr, buffer_size: *mut Size) -> u32; }
    let __r = ReadEdition(edition, format, buffer, buffer_size);
    __r as OSErr
}
/// `ReadEdition`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReadEdition(edition: EditionRefNum, format: FormatType, buffer: Ptr, buffer_size: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x081A, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition as usize as u32,
        a1 = in(reg) format as u32,
        a2 = in(reg) buffer as usize as u32,
        a3 = in(reg) buffer_size as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OpenNewEdition`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenNewEdition(publisher_section: SectionHandle, creator: OSType, publisher_section_doc: FSSpecPtr, ref_num: *mut EditionRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenNewEdition")] fn OpenNewEdition(publisher_section: SectionHandle, creator: OSType, publisher_section_doc: FSSpecPtr, ref_num: *mut EditionRefNum) -> u32; }
    let __r = OpenNewEdition(publisher_section, creator, publisher_section_doc, ref_num);
    __r as OSErr
}
/// `OpenNewEdition`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenNewEdition(publisher_section: SectionHandle, creator: OSType, publisher_section_doc: FSSpecPtr, ref_num: *mut EditionRefNum) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0814, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) publisher_section as usize as u32,
        a1 = in(reg) creator as u32,
        a2 = in(reg) publisher_section_doc as usize as u32,
        a3 = in(reg) ref_num as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `WriteEdition`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WriteEdition(edition: EditionRefNum, format: FormatType, buffer: Ptr, buffer_size: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WriteEdition")] fn WriteEdition(edition: EditionRefNum, format: FormatType, buffer: Ptr, buffer_size: Size) -> u32; }
    let __r = WriteEdition(edition, format, buffer, buffer_size);
    __r as OSErr
}
/// `WriteEdition`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WriteEdition(edition: EditionRefNum, format: FormatType, buffer: Ptr, buffer_size: Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x081C, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition as usize as u32,
        a1 = in(reg) format as u32,
        a2 = in(reg) buffer as usize as u32,
        a3 = in(reg) buffer_size as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseEdition`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseEdition(edition: EditionRefNum, success_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseEdition")] fn CloseEdition(edition: EditionRefNum, success_p: Boolean) -> u32; }
    let __r = CloseEdition(edition, success_p);
    __r as OSErr
}
/// `CloseEdition`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseEdition(edition: EditionRefNum, success_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x303C, 0x0316, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) edition as usize as u32,
        a1 = in(reg_data) success_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetLastEditionContainerUsed`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetLastEditionContainerUsed(container: EditionContainerSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetLastEditionContainerUsed")] fn GetLastEditionContainerUsed(container: EditionContainerSpecPtr) -> u32; }
    let __r = GetLastEditionContainerUsed(container);
    __r as OSErr
}
/// `GetLastEditionContainerUsed`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetLastEditionContainerUsed(container: EditionContainerSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0226, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) container as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewSubscriberDialog`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewSubscriberDialog(reply: NewSubscriberReplyPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewSubscriberDialog")] fn NewSubscriberDialog(reply: NewSubscriberReplyPtr) -> u32; }
    let __r = NewSubscriberDialog(reply);
    __r as OSErr
}
/// `NewSubscriberDialog`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewSubscriberDialog(reply: NewSubscriberReplyPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0232, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reply as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewPublisherDialog`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewPublisherDialog(reply: NewSubscriberReplyPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPublisherDialog")] fn NewPublisherDialog(reply: NewSubscriberReplyPtr) -> u32; }
    let __r = NewPublisherDialog(reply);
    __r as OSErr
}
/// `NewPublisherDialog`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPublisherDialog(reply: NewSubscriberReplyPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0236, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reply as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SectionOptionsDialog`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SectionOptionsDialog(reply: *mut SectionOptionsReply) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SectionOptionsDialog")] fn SectionOptionsDialog(reply: *mut SectionOptionsReply) -> u32; }
    let __r = SectionOptionsDialog(reply);
    __r as OSErr
}
/// `SectionOptionsDialog`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SectionOptionsDialog(reply: *mut SectionOptionsReply) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x023A, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reply as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewSubscriberExpDialog`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewSubscriberExpDialog(reply: NewSubscriberReplyPtr, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewSubscriberExpDialog")] fn NewSubscriberExpDialog(reply: NewSubscriberReplyPtr, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> u32; }
    let __r = NewSubscriberExpDialog(reply, where_, expnasion_ditl_res_id, dialog_hook, filter_hook, data);
    __r as OSErr
}
/// `NewSubscriberExpDialog`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewSubscriberExpDialog(reply: NewSubscriberReplyPtr, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0B34, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reply as usize as u32,
        a1 = in(reg) where_ as u32,
        a2 = in(reg) expnasion_ditl_res_id as u16,
        a3 = in(reg) ::core::mem::transmute::<ExpDialogHookUPP, u32>(dialog_hook),
        a4 = in(reg) ::core::mem::transmute::<ExpModalFilterUPP, u32>(filter_hook),
        a5 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewPublisherExpDialog`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewPublisherExpDialog(reply: NewPublisherReplyPtr, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPublisherExpDialog")] fn NewPublisherExpDialog(reply: NewPublisherReplyPtr, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> u32; }
    let __r = NewPublisherExpDialog(reply, where_, expnasion_ditl_res_id, dialog_hook, filter_hook, data);
    __r as OSErr
}
/// `NewPublisherExpDialog`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPublisherExpDialog(reply: NewPublisherReplyPtr, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0B38, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reply as usize as u32,
        a1 = in(reg) where_ as u32,
        a2 = in(reg) expnasion_ditl_res_id as u16,
        a3 = in(reg) ::core::mem::transmute::<ExpDialogHookUPP, u32>(dialog_hook),
        a4 = in(reg) ::core::mem::transmute::<ExpModalFilterUPP, u32>(filter_hook),
        a5 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SectionOptionsExpDialog`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SectionOptionsExpDialog(reply: *mut SectionOptionsReply, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SectionOptionsExpDialog")] fn SectionOptionsExpDialog(reply: *mut SectionOptionsReply, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> u32; }
    let __r = SectionOptionsExpDialog(reply, where_, expnasion_ditl_res_id, dialog_hook, filter_hook, data);
    __r as OSErr
}
/// `SectionOptionsExpDialog`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SectionOptionsExpDialog(reply: *mut SectionOptionsReply, where_: Point, expnasion_ditl_res_id: i16, dialog_hook: ExpDialogHookUPP, filter_hook: ExpModalFilterUPP, data: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0B3C, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reply as usize as u32,
        a1 = in(reg) where_ as u32,
        a2 = in(reg) expnasion_ditl_res_id as u16,
        a3 = in(reg) ::core::mem::transmute::<ExpDialogHookUPP, u32>(dialog_hook),
        a4 = in(reg) ::core::mem::transmute::<ExpModalFilterUPP, u32>(filter_hook),
        a5 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetEditionInfo`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetEditionInfo(section: SectionHandle, edition_info: EditionInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEditionInfo")] fn GetEditionInfo(section: SectionHandle, edition_info: EditionInfoPtr) -> u32; }
    let __r = GetEditionInfo(section, edition_info);
    __r as OSErr
}
/// `GetEditionInfo`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetEditionInfo(section: SectionHandle, edition_info: EditionInfoPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0422, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) section as usize as u32,
        a1 = in(reg) edition_info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GoToPublisherSection`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GoToPublisherSection(container: EditionContainerSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GoToPublisherSection")] fn GoToPublisherSection(container: EditionContainerSpecPtr) -> u32; }
    let __r = GoToPublisherSection(container);
    __r as OSErr
}
/// `GoToPublisherSection`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GoToPublisherSection(container: EditionContainerSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0224, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) container as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetStandardFormats`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetStandardFormats(container: EditionContainerSpecPtr, preview_format: *mut FormatType, preview: Handle, publisher_alias: Handle, formats: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetStandardFormats")] fn GetStandardFormats(container: EditionContainerSpecPtr, preview_format: *mut FormatType, preview: Handle, publisher_alias: Handle, formats: Handle) -> u32; }
    let __r = GetStandardFormats(container, preview_format, preview, publisher_alias, formats);
    __r as OSErr
}
/// `GetStandardFormats`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetStandardFormats(container: EditionContainerSpecPtr, preview_format: *mut FormatType, preview: Handle, publisher_alias: Handle, formats: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A28, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) container as usize as u32,
        a1 = in(reg) preview_format as usize as u32,
        a2 = in(reg) preview as usize as u32,
        a3 = in(reg) publisher_alias as usize as u32,
        a4 = in(reg) formats as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetEditionOpenerProc`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetEditionOpenerProc(opener: *mut EditionOpenerUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEditionOpenerProc")] fn GetEditionOpenerProc(opener: *mut EditionOpenerUPP) -> u32; }
    let __r = GetEditionOpenerProc(opener);
    __r as OSErr
}
/// `GetEditionOpenerProc`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetEditionOpenerProc(opener: *mut EditionOpenerUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x022A, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) opener as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetEditionOpenerProc`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetEditionOpenerProc(opener: EditionOpenerUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEditionOpenerProc")] fn SetEditionOpenerProc(opener: EditionOpenerUPP) -> u32; }
    let __r = SetEditionOpenerProc(opener);
    __r as OSErr
}
/// `SetEditionOpenerProc`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetEditionOpenerProc(opener: EditionOpenerUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x022C, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<EditionOpenerUPP, u32>(opener),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CallEditionOpenerProc`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CallEditionOpenerProc(selector: EditionOpenerVerb, param_block: *mut EditionOpenerParamBlock, opener: EditionOpenerUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallEditionOpenerProc")] fn CallEditionOpenerProc(selector: EditionOpenerVerb, param_block: *mut EditionOpenerParamBlock, opener: EditionOpenerUPP) -> u32; }
    let __r = CallEditionOpenerProc(selector, param_block, opener);
    __r as OSErr
}
/// `CallEditionOpenerProc`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallEditionOpenerProc(selector: EditionOpenerVerb, param_block: *mut EditionOpenerParamBlock, opener: EditionOpenerUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x052E, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) selector as u8,
        a1 = in(reg) param_block as usize as u32,
        a2 = in(reg) ::core::mem::transmute::<EditionOpenerUPP, u32>(opener),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CallFormatIOProc`, from the SDK's `EditionMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CallFormatIOProc(selector: FormatIOVerb, param_block: *mut FormatIOParamBlock, proc: FormatIOUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallFormatIOProc")] fn CallFormatIOProc(selector: FormatIOVerb, param_block: *mut FormatIOParamBlock, proc: FormatIOUPP) -> u32; }
    let __r = CallFormatIOProc(selector, param_block, proc);
    __r as OSErr
}
/// `CallFormatIOProc`, from the SDK's `EditionMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallFormatIOProc(selector: FormatIOVerb, param_block: *mut FormatIOParamBlock, proc: FormatIOUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0530, 0xA82D",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) selector as u8,
        a1 = in(reg) param_block as usize as u32,
        a2 = in(reg) ::core::mem::transmute::<FormatIOUPP, u32>(proc),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ExecutorUnixMount`, from the SDK's `Executor`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ExecutorUnixMount(cpbp: *mut CInfoPBRec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2078, 0x0058, 0x2068, 0x0020, 0x4E90",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cpbp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InstallFS`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallFS(fsdPtr: FSDRecPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallFS")] fn InstallFS(fsdPtr: FSDRecPtr) -> u32; }
    let __r = InstallFS(fsdPtr);
    __r as INTEGER
}
/// `InstallFS`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InstallFS(fsdPtr: FSDRecPtr) -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7000, 0xA0AC",
        inout("a0") fsdPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

/// `RemoveFS`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveFS(fsid: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveFS")] fn RemoveFS(fsid: INTEGER) -> u32; }
    let __r = RemoveFS(fsid);
    __r as INTEGER
}
/// `RemoveFS`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveFS(fsid: INTEGER) -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA0AC",
        inout("a0") fsid as i32 as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

/// `GetFSInfo`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFSInfo(selector: INTEGER, key: INTEGER, bufSize: *mut INTEGER, fsdptr: FSDRecPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFSInfo")] fn GetFSInfo(selector: INTEGER, key: INTEGER, bufSize: *mut INTEGER, fsdptr: FSDRecPtr) -> u32; }
    let __r = GetFSInfo(selector, key, bufSize, fsdptr);
    __r as INTEGER
}

/// `SetFSInfo`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetFSInfo(fsid: INTEGER, bufSize: INTEGER, fsdptr: FSDRecPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFSInfo")] fn SetFSInfo(fsid: INTEGER, bufSize: INTEGER, fsdptr: FSDRecPtr) -> u32; }
    let __r = SetFSInfo(fsid, bufSize, fsdptr);
    __r as INTEGER
}

/// `InformFSM`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InformFSM(theMessage: INTEGER, paramBlock: *mut c_void) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InformFSM")] fn InformFSM(theMessage: INTEGER, paramBlock: *mut c_void) -> u32; }
    let __r = InformFSM(theMessage, paramBlock);
    __r as INTEGER
}

/// `InformFFS`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InformFFS(fsid: INTEGER, paramBlock: *mut c_void) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InformFFS")] fn InformFFS(fsid: INTEGER, paramBlock: *mut c_void) -> u32; }
    let __r = InformFFS(fsid, paramBlock);
    __r as INTEGER
}

/// `UTAllocateFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTAllocateFCB(fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTAllocateFCB")] fn UTAllocateFCB(fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> u32; }
    let __r = UTAllocateFCB(fileRefNum, fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTAllocateFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTAllocateFCB(fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7000, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRefNum as usize as u32,
        a1 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTReleaseFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTReleaseFCB(fileRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTReleaseFCB")] fn UTReleaseFCB(fileRefNum: INTEGER) -> u32; }
    let __r = UTReleaseFCB(fileRefNum);
    __r as OSErr
}
/// `UTReleaseFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTReleaseFCB(fileRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7001, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTLocateFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTLocateFCB(volCtrlBlockPtr: VCBPtr, fileNum: u32, namePtr: StringPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTLocateFCB")] fn UTLocateFCB(volCtrlBlockPtr: VCBPtr, fileNum: u32, namePtr: StringPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> u32; }
    let __r = UTLocateFCB(volCtrlBlockPtr, fileNum, namePtr, fileRefNum, fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTLocateFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTLocateFCB(volCtrlBlockPtr: VCBPtr, fileNum: u32, namePtr: StringPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7002, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) fileNum as u32,
        a2 = in(reg) namePtr as usize as u32,
        a3 = in(reg) fileRefNum as usize as u32,
        a4 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTLocateNextFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTLocateNextFCB(volCtrlBlockPtr: VCBPtr, fileNum: u32, namePtr: StringPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTLocateNextFCB")] fn UTLocateNextFCB(volCtrlBlockPtr: VCBPtr, fileNum: u32, namePtr: StringPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> u32; }
    let __r = UTLocateNextFCB(volCtrlBlockPtr, fileNum, namePtr, fileRefNum, fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTLocateNextFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTLocateNextFCB(volCtrlBlockPtr: VCBPtr, fileNum: u32, namePtr: StringPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7003, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) fileNum as u32,
        a2 = in(reg) namePtr as usize as u32,
        a3 = in(reg) fileRefNum as usize as u32,
        a4 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTIndexFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTIndexFCB(volCtrlBlockPtr: VCBPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTIndexFCB")] fn UTIndexFCB(volCtrlBlockPtr: VCBPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> u32; }
    let __r = UTIndexFCB(volCtrlBlockPtr, fileRefNum, fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTIndexFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTIndexFCB(volCtrlBlockPtr: VCBPtr, fileRefNum: *mut INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7004, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) fileRefNum as usize as u32,
        a2 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTResolveFCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTResolveFCB(fileRefNum: INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTResolveFCB")] fn UTResolveFCB(fileRefNum: INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> u32; }
    let __r = UTResolveFCB(fileRefNum, fileCtrlBlockPtr);
    __r as OSErr
}
/// `UTResolveFCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTResolveFCB(fileRefNum: INTEGER, fileCtrlBlockPtr: *mut FCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7005, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRefNum as u16,
        a1 = in(reg) fileCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTAllocateVCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTAllocateVCB(sysVCBLength: *mut u16, volCtrlBlockPtr: *mut VCBPtr, addSize: u16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTAllocateVCB")] fn UTAllocateVCB(sysVCBLength: *mut u16, volCtrlBlockPtr: *mut VCBPtr, addSize: u16) -> u32; }
    let __r = UTAllocateVCB(sysVCBLength, volCtrlBlockPtr, addSize);
    __r as OSErr
}
/// `UTAllocateVCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTAllocateVCB(sysVCBLength: *mut u16, volCtrlBlockPtr: *mut VCBPtr, addSize: u16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x7006, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sysVCBLength as usize as u32,
        a1 = in(reg) volCtrlBlockPtr as usize as u32,
        a2 = in(reg) addSize as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTAddNewVCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTAddNewVCB(driveNum: INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTAddNewVCB")] fn UTAddNewVCB(driveNum: INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: VCBPtr) -> u32; }
    let __r = UTAddNewVCB(driveNum, vRefNum, volCtrlBlockPtr);
    __r as OSErr
}
/// `UTAddNewVCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTAddNewVCB(driveNum: INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7007, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) driveNum as u16,
        a1 = in(reg) vRefNum as usize as u32,
        a2 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTDisposeVCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTDisposeVCB(volCtrlBlockPtr: VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTDisposeVCB")] fn UTDisposeVCB(volCtrlBlockPtr: VCBPtr) -> u32; }
    let __r = UTDisposeVCB(volCtrlBlockPtr);
    __r as OSErr
}
/// `UTDisposeVCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTDisposeVCB(volCtrlBlockPtr: VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7008, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTLocateVCBByRefNum`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTLocateVCBByRefNum(refNum: INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTLocateVCBByRefNum")] fn UTLocateVCBByRefNum(refNum: INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> u32; }
    let __r = UTLocateVCBByRefNum(refNum, vRefNum, volCtrlBlockPtr);
    __r as OSErr
}
/// `UTLocateVCBByRefNum`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTLocateVCBByRefNum(refNum: INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7009, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) vRefNum as usize as u32,
        a2 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTLocateVCBByName`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTLocateVCBByName(namePtr: StringPtr, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTLocateVCBByName")] fn UTLocateVCBByName(namePtr: StringPtr, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> u32; }
    let __r = UTLocateVCBByName(namePtr, moreMatches, vRefNum, volCtrlBlockPtr);
    __r as OSErr
}
/// `UTLocateVCBByName`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTLocateVCBByName(namePtr: StringPtr, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700A, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) namePtr as usize as u32,
        a1 = in(reg) moreMatches as usize as u32,
        a2 = in(reg) vRefNum as usize as u32,
        a3 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTLocateNextVCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTLocateNextVCB(namePtr: StringPtr, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTLocateNextVCB")] fn UTLocateNextVCB(namePtr: StringPtr, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> u32; }
    let __r = UTLocateNextVCB(namePtr, moreMatches, vRefNum, volCtrlBlockPtr);
    __r as OSErr
}
/// `UTLocateNextVCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTLocateNextVCB(namePtr: StringPtr, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700B, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) namePtr as usize as u32,
        a1 = in(reg) moreMatches as usize as u32,
        a2 = in(reg) vRefNum as usize as u32,
        a3 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTAllocateWDCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTAllocateWDCB(paramBlock: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTAllocateWDCB")] fn UTAllocateWDCB(paramBlock: WDPBPtr) -> u32; }
    let __r = UTAllocateWDCB(paramBlock);
    __r as OSErr
}
/// `UTAllocateWDCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTAllocateWDCB(paramBlock: WDPBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700C, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) paramBlock as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTReleaseWDCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTReleaseWDCB(wdRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTReleaseWDCB")] fn UTReleaseWDCB(wdRefNum: INTEGER) -> u32; }
    let __r = UTReleaseWDCB(wdRefNum);
    __r as OSErr
}
/// `UTReleaseWDCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTReleaseWDCB(wdRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x700D, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) wdRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTResolveWDCB`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTResolveWDCB(procID: i32, wdIndex: INTEGER, wdRefNum: INTEGER, wdCtrlBlockPtr: *mut WDCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTResolveWDCB")] fn UTResolveWDCB(procID: i32, wdIndex: INTEGER, wdRefNum: INTEGER, wdCtrlBlockPtr: *mut WDCBRecPtr) -> u32; }
    let __r = UTResolveWDCB(procID, wdIndex, wdRefNum, wdCtrlBlockPtr);
    __r as OSErr
}
/// `UTResolveWDCB`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTResolveWDCB(procID: i32, wdIndex: INTEGER, wdRefNum: INTEGER, wdCtrlBlockPtr: *mut WDCBRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700E, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) procID as u32,
        a1 = in(reg) wdIndex as u16,
        a2 = in(reg) wdRefNum as u16,
        a3 = in(reg) wdCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTFindDrive`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTFindDrive(driveNum: INTEGER, driveQElementPtr: *mut DrvQElPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTFindDrive")] fn UTFindDrive(driveNum: INTEGER, driveQElementPtr: *mut DrvQElPtr) -> u32; }
    let __r = UTFindDrive(driveNum, driveQElementPtr);
    __r as OSErr
}
/// `UTFindDrive`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTFindDrive(driveNum: INTEGER, driveQElementPtr: *mut DrvQElPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700F, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) driveNum as u16,
        a1 = in(reg) driveQElementPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTAdjustEOF`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTAdjustEOF(fileRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTAdjustEOF")] fn UTAdjustEOF(fileRefNum: INTEGER) -> u32; }
    let __r = UTAdjustEOF(fileRefNum);
    __r as OSErr
}
/// `UTAdjustEOF`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTAdjustEOF(fileRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7010, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTSetDefaultVol`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTSetDefaultVol(nodeHint: i32, dirID: u32, refNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTSetDefaultVol")] fn UTSetDefaultVol(nodeHint: i32, dirID: u32, refNum: INTEGER) -> u32; }
    let __r = UTSetDefaultVol(nodeHint, dirID, refNum);
    __r as OSErr
}
/// `UTSetDefaultVol`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTSetDefaultVol(nodeHint: i32, dirID: u32, refNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x7011, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) nodeHint as u32,
        a1 = in(reg) dirID as u32,
        a2 = in(reg) refNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTGetDefaultVol`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTGetDefaultVol(paramBlock: WDPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTGetDefaultVol")] fn UTGetDefaultVol(paramBlock: WDPBPtr) -> u32; }
    let __r = UTGetDefaultVol(paramBlock);
    __r as OSErr
}
/// `UTGetDefaultVol`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTGetDefaultVol(paramBlock: WDPBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7012, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) paramBlock as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTEjectVol`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTEjectVol(volCtrlBlockPtr: VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTEjectVol")] fn UTEjectVol(volCtrlBlockPtr: VCBPtr) -> u32; }
    let __r = UTEjectVol(volCtrlBlockPtr);
    __r as OSErr
}
/// `UTEjectVol`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTEjectVol(volCtrlBlockPtr: VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x702B, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckWDRefNum`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckWDRefNum(wdRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckWDRefNum")] fn UTCheckWDRefNum(wdRefNum: INTEGER) -> u32; }
    let __r = UTCheckWDRefNum(wdRefNum);
    __r as OSErr
}
/// `UTCheckWDRefNum`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckWDRefNum(wdRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7013, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) wdRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckFileRefNum`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckFileRefNum(fileRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckFileRefNum")] fn UTCheckFileRefNum(fileRefNum: INTEGER) -> u32; }
    let __r = UTCheckFileRefNum(fileRefNum);
    __r as OSErr
}
/// `UTCheckFileRefNum`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckFileRefNum(fileRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7014, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckVolRefNum`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckVolRefNum(vRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckVolRefNum")] fn UTCheckVolRefNum(vRefNum: INTEGER) -> u32; }
    let __r = UTCheckVolRefNum(vRefNum);
    __r as OSErr
}
/// `UTCheckVolRefNum`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckVolRefNum(vRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7015, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckPermission`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckPermission(volCtrlBlockPtr: VCBPtr, modByte: *mut INTEGER, fileNum: u32, paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckPermission")] fn UTCheckPermission(volCtrlBlockPtr: VCBPtr, modByte: *mut INTEGER, fileNum: u32, paramBlock: ParmBlkPtr) -> u32; }
    let __r = UTCheckPermission(volCtrlBlockPtr, modByte, fileNum, paramBlock);
    __r as OSErr
}
/// `UTCheckPermission`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckPermission(volCtrlBlockPtr: VCBPtr, modByte: *mut INTEGER, fileNum: u32, paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7016, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) modByte as usize as u32,
        a2 = in(reg) fileNum as u32,
        a3 = in(reg) paramBlock as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckVolOffline`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckVolOffline(vRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckVolOffline")] fn UTCheckVolOffline(vRefNum: INTEGER) -> u32; }
    let __r = UTCheckVolOffline(vRefNum);
    __r as OSErr
}
/// `UTCheckVolOffline`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckVolOffline(vRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7017, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckVolModifiable`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckVolModifiable(vRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckVolModifiable")] fn UTCheckVolModifiable(vRefNum: INTEGER) -> u32; }
    let __r = UTCheckVolModifiable(vRefNum);
    __r as OSErr
}
/// `UTCheckVolModifiable`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckVolModifiable(vRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7018, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckFileModifiable`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckFileModifiable(fileRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckFileModifiable")] fn UTCheckFileModifiable(fileRefNum: INTEGER) -> u32; }
    let __r = UTCheckFileModifiable(fileRefNum);
    __r as OSErr
}
/// `UTCheckFileModifiable`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckFileModifiable(fileRefNum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7019, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRefNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCheckDirBusy`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCheckDirBusy(volCtrlBlockPtr: VCBPtr, dirID: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCheckDirBusy")] fn UTCheckDirBusy(volCtrlBlockPtr: VCBPtr, dirID: u32) -> u32; }
    let __r = UTCheckDirBusy(volCtrlBlockPtr, dirID);
    __r as OSErr
}
/// `UTCheckDirBusy`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCheckDirBusy(volCtrlBlockPtr: VCBPtr, dirID: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701A, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) dirID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTDetermineVol`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTDetermineVol(paramBlock: ParmBlkPtr, status: *mut INTEGER, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTDetermineVol")] fn UTDetermineVol(paramBlock: ParmBlkPtr, status: *mut INTEGER, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> u32; }
    let __r = UTDetermineVol(paramBlock, status, moreMatches, vRefNum, volCtrlBlockPtr);
    __r as OSErr
}
/// `UTDetermineVol`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTDetermineVol(paramBlock: ParmBlkPtr, status: *mut INTEGER, moreMatches: *mut INTEGER, vRefNum: *mut INTEGER, volCtrlBlockPtr: *mut VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x701D, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) paramBlock as usize as u32,
        a1 = in(reg) status as usize as u32,
        a2 = in(reg) moreMatches as usize as u32,
        a3 = in(reg) vRefNum as usize as u32,
        a4 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTParsePathname`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTParsePathname(volNamelength: *mut INTEGER, namePtr: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTParsePathname")] fn UTParsePathname(volNamelength: *mut INTEGER, namePtr: StringPtr) -> u32; }
    let __r = UTParsePathname(volNamelength, namePtr);
    __r as OSErr
}
/// `UTParsePathname`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTParsePathname(volNamelength: *mut INTEGER, namePtr: StringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701B, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volNamelength as usize as u32,
        a1 = in(reg) namePtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTGetPathComponentName`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTGetPathComponentName(parseRec: ParsePathRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTGetPathComponentName")] fn UTGetPathComponentName(parseRec: ParsePathRecPtr) -> u32; }
    let __r = UTGetPathComponentName(parseRec);
    __r as OSErr
}
/// `UTGetPathComponentName`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTGetPathComponentName(parseRec: ParsePathRecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701C, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) parseRec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTGetBlock`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTGetBlock(refNum: INTEGER, log2PhyProc: *mut c_void, blockNum: u32, gbOption: INTEGER, buffer: *mut Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTGetBlock")] fn UTGetBlock(refNum: INTEGER, log2PhyProc: *mut c_void, blockNum: u32, gbOption: INTEGER, buffer: *mut Ptr) -> u32; }
    let __r = UTGetBlock(refNum, log2PhyProc, blockNum, gbOption, buffer);
    __r as OSErr
}
/// `UTGetBlock`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTGetBlock(refNum: INTEGER, log2PhyProc: *mut c_void, blockNum: u32, gbOption: INTEGER, buffer: *mut Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x701F, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) log2PhyProc as usize as u32,
        a2 = in(reg) blockNum as u32,
        a3 = in(reg) gbOption as u16,
        a4 = in(reg) buffer as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTReleaseBlock`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTReleaseBlock(buffer: Ptr, rbOption: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTReleaseBlock")] fn UTReleaseBlock(buffer: Ptr, rbOption: INTEGER) -> u32; }
    let __r = UTReleaseBlock(buffer, rbOption);
    __r as OSErr
}
/// `UTReleaseBlock`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTReleaseBlock(buffer: Ptr, rbOption: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7020, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) buffer as usize as u32,
        a1 = in(reg) rbOption as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTFlushCache`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTFlushCache(refNum: INTEGER, fcOption: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTFlushCache")] fn UTFlushCache(refNum: INTEGER, fcOption: INTEGER) -> u32; }
    let __r = UTFlushCache(refNum, fcOption);
    __r as OSErr
}
/// `UTFlushCache`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTFlushCache(refNum: INTEGER, fcOption: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7021, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) fcOption as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTMarkDirty`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTMarkDirty(buffer: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTMarkDirty")] fn UTMarkDirty(buffer: Ptr) -> u32; }
    let __r = UTMarkDirty(buffer);
    __r as OSErr
}
/// `UTMarkDirty`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTMarkDirty(buffer: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7023, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) buffer as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTTrashVolBlocks`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTTrashVolBlocks(volCtrlBlockPtr: VCBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTTrashVolBlocks")] fn UTTrashVolBlocks(volCtrlBlockPtr: VCBPtr) -> u32; }
    let __r = UTTrashVolBlocks(volCtrlBlockPtr);
    __r as OSErr
}
/// `UTTrashVolBlocks`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTTrashVolBlocks(volCtrlBlockPtr: VCBPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7024, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTTrashFileBlocks`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTTrashFileBlocks(volCtrlBlockPtr: VCBPtr, fileNum: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTTrashFileBlocks")] fn UTTrashFileBlocks(volCtrlBlockPtr: VCBPtr, fileNum: u32) -> u32; }
    let __r = UTTrashFileBlocks(volCtrlBlockPtr, fileNum);
    __r as OSErr
}
/// `UTTrashFileBlocks`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTTrashFileBlocks(volCtrlBlockPtr: VCBPtr, fileNum: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7025, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) volCtrlBlockPtr as usize as u32,
        a1 = in(reg) fileNum as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTTrashBlocks`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTTrashBlocks(beginPosition: u32, byteCount: u32, volCtrlBlockPtr: VCBPtr, fileRefNum: INTEGER, tbOption: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTTrashBlocks")] fn UTTrashBlocks(beginPosition: u32, byteCount: u32, volCtrlBlockPtr: VCBPtr, fileRefNum: INTEGER, tbOption: INTEGER) -> u32; }
    let __r = UTTrashBlocks(beginPosition, byteCount, volCtrlBlockPtr, fileRefNum, tbOption);
    __r as OSErr
}
/// `UTTrashBlocks`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTTrashBlocks(beginPosition: u32, byteCount: u32, volCtrlBlockPtr: VCBPtr, fileRefNum: INTEGER, tbOption: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x7026, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) beginPosition as u32,
        a1 = in(reg) byteCount as u32,
        a2 = in(reg) volCtrlBlockPtr as usize as u32,
        a3 = in(reg) fileRefNum as u16,
        a4 = in(reg) tbOption as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCacheReadIP`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCacheReadIP(log2PhyProc: *mut c_void, filePosition: u32, ioBuffer: Ptr, fileRefNum: INTEGER, reqCount: u32, actCount: *mut u32, cacheOption: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCacheReadIP")] fn UTCacheReadIP(log2PhyProc: *mut c_void, filePosition: u32, ioBuffer: Ptr, fileRefNum: INTEGER, reqCount: u32, actCount: *mut u32, cacheOption: INTEGER) -> u32; }
    let __r = UTCacheReadIP(log2PhyProc, filePosition, ioBuffer, fileRefNum, reqCount, actCount, cacheOption);
    __r as OSErr
}
/// `UTCacheReadIP`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCacheReadIP(log2PhyProc: *mut c_void, filePosition: u32, ioBuffer: Ptr, fileRefNum: INTEGER, reqCount: u32, actCount: *mut u32, cacheOption: INTEGER) -> OSErr {
    let __a: [u32; 7] = [log2PhyProc as usize as u32, filePosition as u32, ioBuffer as usize as u32, fileRefNum as i32 as u32, reqCount as u32, actCount as usize as u32, cacheOption as i32 as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        ".short 0x7027, 0xA824",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTCacheWriteIP`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTCacheWriteIP(log2PhyProc: *mut c_void, filePosition: u32, ioBuffer: Ptr, fileRefNum: INTEGER, reqCount: u32, actCount: *mut u32, cacheOption: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTCacheWriteIP")] fn UTCacheWriteIP(log2PhyProc: *mut c_void, filePosition: u32, ioBuffer: Ptr, fileRefNum: INTEGER, reqCount: u32, actCount: *mut u32, cacheOption: INTEGER) -> u32; }
    let __r = UTCacheWriteIP(log2PhyProc, filePosition, ioBuffer, fileRefNum, reqCount, actCount, cacheOption);
    __r as OSErr
}
/// `UTCacheWriteIP`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTCacheWriteIP(log2PhyProc: *mut c_void, filePosition: u32, ioBuffer: Ptr, fileRefNum: INTEGER, reqCount: u32, actCount: *mut u32, cacheOption: INTEGER) -> OSErr {
    let __a: [u32; 7] = [log2PhyProc as usize as u32, filePosition as u32, ioBuffer as usize as u32, fileRefNum as i32 as u32, reqCount as u32, actCount as usize as u32, cacheOption as i32 as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        ".short 0x7028, 0xA824",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UTBlockInFQHashP`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTBlockInFQHashP(vRefNum: INTEGER, diskBlock: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTBlockInFQHashP")] fn UTBlockInFQHashP(vRefNum: INTEGER, diskBlock: u32) -> u32; }
    let __r = UTBlockInFQHashP(vRefNum, diskBlock);
    __r as OSErr
}
/// `UTBlockInFQHashP`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UTBlockInFQHashP(vRefNum: INTEGER, diskBlock: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x702C, 0xA824",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) diskBlock as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DIXFormat`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIXFormat(drvNum: INTEGER, fmtFlag: Boolean, fmtArg: u32, actSize: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIXFormat")] fn DIXFormat(drvNum: INTEGER, fmtFlag: Boolean, fmtArg: u32, actSize: *mut u32) -> u32; }
    let __r = DIXFormat(drvNum, fmtFlag, fmtArg, actSize);
    __r as OSErr
}
/// `DIXFormat`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIXFormat(drvNum: INTEGER, fmtFlag: Boolean, fmtArg: u32, actSize: *mut u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x000C, 0xA9E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) drvNum as u16,
        a1 = in(reg_data) fmtFlag as u8,
        a2 = in(reg) fmtArg as u32,
        a3 = in(reg) actSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DIXZero`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIXZero(drvNum: INTEGER, volName: ConstStr255Param, fsid: INTEGER, mediaStatus: INTEGER, volTypeSelector: INTEGER, volSize: u32, extendedInfoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIXZero")] fn DIXZero(drvNum: INTEGER, volName: ConstStr255Param, fsid: INTEGER, mediaStatus: INTEGER, volTypeSelector: INTEGER, volSize: u32, extendedInfoPtr: *mut c_void) -> u32; }
    let __r = DIXZero(drvNum, volName, fsid, mediaStatus, volTypeSelector, volSize, extendedInfoPtr);
    __r as OSErr
}
/// `DIXZero`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIXZero(drvNum: INTEGER, volName: ConstStr255Param, fsid: INTEGER, mediaStatus: INTEGER, volTypeSelector: INTEGER, volSize: u32, extendedInfoPtr: *mut c_void) -> OSErr {
    let __a: [u32; 7] = [drvNum as i32 as u32, volName as usize as u32, fsid as i32 as u32, mediaStatus as i32 as u32, volTypeSelector as i32 as u32, volSize as u32, extendedInfoPtr as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w (2,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x3F3C, 0x000E, 0xA9E9",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DIReformat`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIReformat(drvNum: INTEGER, fsid: INTEGER, volName: ConstStr255Param, msgText: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIReformat")] fn DIReformat(drvNum: INTEGER, fsid: INTEGER, volName: ConstStr255Param, msgText: ConstStr255Param) -> u32; }
    let __r = DIReformat(drvNum, fsid, volName, msgText);
    __r as OSErr
}
/// `DIReformat`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIReformat(drvNum: INTEGER, fsid: INTEGER, volName: ConstStr255Param, msgText: ConstStr255Param) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0010, 0xA9E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) drvNum as u16,
        a1 = in(reg) fsid as u16,
        a2 = in(reg) volName as usize as u32,
        a3 = in(reg) msgText as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PBGetXCatInfoSync`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetXCatInfoSync(pb: XCInfoPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetXCatInfoSync")] fn PBGetXCatInfoSync(pb: XCInfoPBPtr) -> u32; }
    let __r = PBGetXCatInfoSync(pb);
    __r as OSErr
}
/// `PBGetXCatInfoSync`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetXCatInfoSync(pb: XCInfoPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x703A, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetXCatInfoAsync`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetXCatInfoAsync(pb: XCInfoPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetXCatInfoAsync")] fn PBGetXCatInfoAsync(pb: XCInfoPBPtr) -> u32; }
    let __r = PBGetXCatInfoAsync(pb);
    __r as OSErr
}
/// `PBGetXCatInfoAsync`, from the SDK's `FSM`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetXCatInfoAsync(pb: XCInfoPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x703A, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `UTAddFCBToSearchList`, from the SDK's `FSM`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UTAddFCBToSearchList(fileCtrlBlockPtr: FCBRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UTAddFCBToSearchList")] fn UTAddFCBToSearchList(fileCtrlBlockPtr: FCBRecPtr) -> u32; }
    let __r = UTAddFCBToSearchList(fileCtrlBlockPtr);
    __r as OSErr
}
