/// `ReadIconFile`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReadIconFile(iconFile: *const FSSpec, iconFamily: *mut IconFamilyHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7036, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconFile as usize as u32,
        a1 = in(reg) iconFamily as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `WriteIconFile`, from the SDK's `Iconutil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WriteIconFile(iconFamily: IconFamilyHandle, iconFile: *const FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WriteIconFile")] fn WriteIconFile(iconFamily: IconFamilyHandle, iconFile: *const FSSpec) -> u32; }
    let __r = WriteIconFile(iconFamily, iconFile);
    __r as OSErr
}
/// `WriteIconFile`, from the SDK's `Iconutil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WriteIconFile(iconFamily: IconFamilyHandle, iconFile: *const FSSpec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7037, 0xAA75",
        "move.w (%sp)+, %d0",
        a0 = in(reg) iconFamily as usize as u32,
        a1 = in(reg) iconFile as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpInit`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpInit")] pub fn ISpInit(count: UInt32, needs: *mut ISpNeed, inReferences: *mut ISpElementReference, appCreatorCode: OSType, subCreatorCode: OSType, flags: UInt32, setListResourceID: INTEGER, version: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpConfigure`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpConfigure")] pub fn ISpConfigure(inEventProcPtr: ISpEventProcPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpStop`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpStop")] pub fn ISpStop() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpSuspend`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpSuspend")] pub fn ISpSuspend() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpResume`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpResume")] pub fn ISpResume() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpGetVersion`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpGetVersion")] pub fn ISpGetVersion() -> NumVersion;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_NewVirtual`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_NewVirtual")] pub fn ISpElement_NewVirtual(dataSize: UInt32, outElement: *mut ISpElementReference, flags: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_NewVirtualFromNeeds`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_NewVirtualFromNeeds")] pub fn ISpElement_NewVirtualFromNeeds(count: UInt32, needs: *mut ISpNeed, outElements: *mut ISpElementReference, flags: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_DisposeVirtual`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_DisposeVirtual")] pub fn ISpElement_DisposeVirtual(count: UInt32, inElements: *mut ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_Extract`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_Extract")] pub fn ISpDevices_Extract(inBufferCount: UInt32, outCount: *mut UInt32, buffer: *mut ISpDeviceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_ExtractByClass`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_ExtractByClass")] pub fn ISpDevices_ExtractByClass(theClass: ISpDeviceClass, inBufferCount: UInt32, outCount: *mut UInt32, buffer: *mut ISpDeviceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_ExtractByIdentifier`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_ExtractByIdentifier")] pub fn ISpDevices_ExtractByIdentifier(theIdentifier: ISpDeviceIdentifier, inBufferCount: UInt32, outCount: *mut UInt32, buffer: *mut ISpDeviceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_Activate`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_Activate")] pub fn ISpDevices_Activate(inDeviceCount: UInt32, inDevicesToActivate: *mut ISpDeviceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_Deactivate`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_Deactivate")] pub fn ISpDevices_Deactivate(inDeviceCount: UInt32, inDevicesToDeactivate: *mut ISpDeviceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevice_IsActive`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevice_IsActive")] pub fn ISpDevice_IsActive(inDevice: ISpDeviceReference, outIsActive: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevice_GetDefinition`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevice_GetDefinition")] pub fn ISpDevice_GetDefinition(inDevice: ISpDeviceReference, buflen: UInt32, outStruct: *mut ISpDeviceDefinition) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevice_GetElementList`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevice_GetElementList")] pub fn ISpDevice_GetElementList(inDevice: ISpDeviceReference, outElementList: *mut ISpElementListReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetDevice`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetDevice")] pub fn ISpElement_GetDevice(inElement: ISpElementReference, outDevice: *mut ISpDeviceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetGroup`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetGroup")] pub fn ISpElement_GetGroup(inElement: ISpElementReference, outGroup: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetInfo`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetInfo")] pub fn ISpElement_GetInfo(inElement: ISpElementReference, outInfo: ISpElementInfoPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetConfigurationInfo`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetConfigurationInfo")] pub fn ISpElement_GetConfigurationInfo(inElement: ISpElementReference, buflen: UInt32, configInfo: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetSimpleState`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetSimpleState")] pub fn ISpElement_GetSimpleState(inElement: ISpElementReference, state: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetComplexState`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetComplexState")] pub fn ISpElement_GetComplexState(inElement: ISpElementReference, buflen: UInt32, state: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_GetNextEvent`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_GetNextEvent")] pub fn ISpElement_GetNextEvent(inElement: ISpElementReference, bufSize: UInt32, event: ISpElementEventPtr, wasEvent: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_GetNextEvent`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_GetNextEvent")] pub fn ISpElementList_GetNextEvent(inElementList: ISpElementListReference, bufSize: UInt32, event: ISpElementEventPtr, wasEvent: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElement_Flush`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElement_Flush")] pub fn ISpElement_Flush(inElement: ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_Flush`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_Flush")] pub fn ISpElementList_Flush(inElementList: ISpElementListReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_New`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_New")] pub fn ISpElementList_New(inCount: UInt32, inElements: *mut ISpElementReference, outElementList: *mut ISpElementListReference, flags: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_Dispose`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_Dispose")] pub fn ISpElementList_Dispose(inElementList: ISpElementListReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpGetGlobalElementList`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpGetGlobalElementList")] pub fn ISpGetGlobalElementList(outElementList: *mut ISpElementListReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_AddElements`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_AddElements")] pub fn ISpElementList_AddElements(inElementList: ISpElementListReference, refCon: UInt32, count: UInt32, newElements: *mut ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_RemoveElements`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_RemoveElements")] pub fn ISpElementList_RemoveElements(inElementList: ISpElementListReference, count: UInt32, oldElement: *mut ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_Extract`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_Extract")] pub fn ISpElementList_Extract(inElementList: ISpElementListReference, inBufferCount: UInt32, outCount: *mut UInt32, buffer: *mut ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_ExtractByKind`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_ExtractByKind")] pub fn ISpElementList_ExtractByKind(inElementList: ISpElementListReference, theKind: ISpElementKind, inBufferCount: UInt32, outCount: *mut UInt32, buffer: *mut ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpElementList_ExtractByLabel`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpElementList_ExtractByLabel")] pub fn ISpElementList_ExtractByLabel(inElementList: ISpElementListReference, theLabel: ISpElementLabel, inBufferCount: UInt32, outCount: *mut UInt32, buffer: *mut ISpElementReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_ActivateClass`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_ActivateClass")] pub fn ISpDevices_ActivateClass(inClass: ISpDeviceClass) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpDevices_DeactivateClass`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpDevices_DeactivateClass")] pub fn ISpDevices_DeactivateClass(inClass: ISpDeviceClass) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpShutdown`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpShutdown")] pub fn ISpShutdown() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpStartup`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpStartup")] pub fn ISpStartup() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpTickle`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpTickle")] pub fn ISpTickle() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpTimeToMicroseconds`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpTimeToMicroseconds")] pub fn ISpTimeToMicroseconds(inTime: *const AbsoluteTime, outMicroseconds: *mut UnsignedWide) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ISpUptime`, from the SDK's `InputSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ISpUptime")] pub fn ISpUptime() -> AbsoluteTime;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICStart`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICStart")] pub fn ICStart(inst: *mut ICInstance, creator: OSType) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICStop`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICStop")] pub fn ICStop(inst: ICInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICFindConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICFindConfigFile")] pub fn ICFindConfigFile(inst: ICInstance, count: INTEGER, folders: ICDirSpecArrayPtr) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICFindUserConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICFindUserConfigFile")] pub fn ICFindUserConfigFile(inst: ICInstance, where_: *mut ICDirSpec) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGeneralFindConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGeneralFindConfigFile")] pub fn ICGeneralFindConfigFile(inst: ICInstance, searchPrefs: Boolean, canCreate: Boolean, count: INTEGER, folders: ICDirSpecArrayPtr) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICChooseConfig`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICChooseConfig")] pub fn ICChooseConfig(inst: ICInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICChooseNewConfig`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICChooseNewConfig")] pub fn ICChooseNewConfig(inst: ICInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetConfigName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetConfigName")] pub fn ICGetConfigName(inst: ICInstance, longname: Boolean, name: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetConfigReference`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetConfigReference")] pub fn ICGetConfigReference(inst: ICInstance, ref_: ICConfigRefHandle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSetConfigReference`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSetConfigReference")] pub fn ICSetConfigReference(inst: ICInstance, ref_: ICConfigRefHandle, flags: i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSpecifyConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSpecifyConfigFile")] pub fn ICSpecifyConfigFile(inst: ICInstance, config: *mut FSSpec) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICRefreshCaches`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICRefreshCaches")] pub fn ICRefreshCaches(inst: ICInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetSeed`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetSeed")] pub fn ICGetSeed(inst: ICInstance, seed: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetPerm`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetPerm")] pub fn ICGetPerm(inst: ICInstance, perm: *mut ICPerm) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICDefaultFileName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICDefaultFileName")] pub fn ICDefaultFileName(inst: ICInstance, name: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetComponentInstance`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetComponentInstance")] pub fn ICGetComponentInstance(inst: ICInstance, componentInst: *mut ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICBegin`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICBegin")] pub fn ICBegin(inst: ICInstance, perm: ICPerm) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetPref")] pub fn ICGetPref(inst: ICInstance, key: ConstStr255Param, attr: *mut ICAttr, buf: Ptr, size: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSetPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSetPref")] pub fn ICSetPref(inst: ICInstance, key: ConstStr255Param, attr: ICAttr, buf: Ptr, size: i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICFindPrefHandle`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICFindPrefHandle")] pub fn ICFindPrefHandle(inst: ICInstance, key: ConstStr255Param, attr: *mut ICAttr, prefh: Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetPrefHandle`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetPrefHandle")] pub fn ICGetPrefHandle(inst: ICInstance, key: ConstStr255Param, attr: *mut ICAttr, prefh: *mut Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSetPrefHandle`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSetPrefHandle")] pub fn ICSetPrefHandle(inst: ICInstance, key: ConstStr255Param, attr: ICAttr, prefh: Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCountPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCountPref")] pub fn ICCountPref(inst: ICInstance, count: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetIndPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetIndPref")] pub fn ICGetIndPref(inst: ICInstance, index: i32, key: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICDeletePref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICDeletePref")] pub fn ICDeletePref(inst: ICInstance, key: ConstStr255Param) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICEnd`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICEnd")] pub fn ICEnd(inst: ICInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICEditPreferences`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICEditPreferences")] pub fn ICEditPreferences(inst: ICInstance, key: ConstStr255Param) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICParseURL`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICParseURL")] pub fn ICParseURL(inst: ICInstance, hint: ConstStr255Param, data: Ptr, len: i32, selStart: *mut i32, selEnd: *mut i32, url: Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICLaunchURL`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICLaunchURL")] pub fn ICLaunchURL(inst: ICInstance, hint: ConstStr255Param, data: Ptr, len: i32, selStart: *mut i32, selEnd: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICMapFilename`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMapFilename")] pub fn ICMapFilename(inst: ICInstance, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICMapTypeCreator`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMapTypeCreator")] pub fn ICMapTypeCreator(inst: ICInstance, fType: OSType, fCreator: OSType, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICMapEntriesFilename`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMapEntriesFilename")] pub fn ICMapEntriesFilename(inst: ICInstance, entries: Handle, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICMapEntriesTypeCreator`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMapEntriesTypeCreator")] pub fn ICMapEntriesTypeCreator(inst: ICInstance, entries: Handle, fType: OSType, fCreator: OSType, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCountMapEntries`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCountMapEntries")] pub fn ICCountMapEntries(inst: ICInstance, entries: Handle, count: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetIndMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetIndMapEntry")] pub fn ICGetIndMapEntry(inst: ICInstance, entries: Handle, index: i32, pos: *mut i32, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetMapEntry")] pub fn ICGetMapEntry(inst: ICInstance, entries: Handle, pos: i32, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSetMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSetMapEntry")] pub fn ICSetMapEntry(inst: ICInstance, entries: Handle, pos: i32, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICDeleteMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICDeleteMapEntry")] pub fn ICDeleteMapEntry(inst: ICInstance, entries: Handle, pos: i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICAddMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICAddMapEntry")] pub fn ICAddMapEntry(inst: ICInstance, entries: Handle, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetCurrentProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetCurrentProfile")] pub fn ICGetCurrentProfile(inst: ICInstance, currentID: *mut ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSetCurrentProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSetCurrentProfile")] pub fn ICSetCurrentProfile(inst: ICInstance, newID: ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCountProfiles`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCountProfiles")] pub fn ICCountProfiles(inst: ICInstance, count: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetIndProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetIndProfile")] pub fn ICGetIndProfile(inst: ICInstance, index: i32, thisID: *mut ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetProfileName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetProfileName")] pub fn ICGetProfileName(inst: ICInstance, thisID: ICProfileID, name: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSetProfileName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSetProfileName")] pub fn ICSetProfileName(inst: ICInstance, thisID: ICProfileID, name: ConstStr255Param) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICAddProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICAddProfile")] pub fn ICAddProfile(inst: ICInstance, prototypeID: ICProfileID, newID: *mut ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICDeleteProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICDeleteProfile")] pub fn ICDeleteProfile(inst: ICInstance, thisID: ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICRequiresInterruptSafe`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICRequiresInterruptSafe")] pub fn ICRequiresInterruptSafe(inst: ICInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetMappingInterruptSafe`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetMappingInterruptSafe")] pub fn ICGetMappingInterruptSafe(inst: ICInstance, mappingPref: *mut Ptr, mappingPrefSize: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetSeedInterruptSafe`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetSeedInterruptSafe")] pub fn ICGetSeedInterruptSafe(inst: ICInstance, seed: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCStart`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCStart")] pub fn ICCStart(inst: *mut ComponentInstance, creator: OSType) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCStop`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCStop")] pub fn ICCStop(inst: ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCFindConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCFindConfigFile")] pub fn ICCFindConfigFile(inst: ComponentInstance, count: INTEGER, folders: ICDirSpecArrayPtr) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCFindUserConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCFindUserConfigFile")] pub fn ICCFindUserConfigFile(inst: ComponentInstance, where_: *mut ICDirSpec) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGeneralFindConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGeneralFindConfigFile")] pub fn ICCGeneralFindConfigFile(inst: ComponentInstance, searchPrefs: Boolean, canCreate: Boolean, count: INTEGER, folders: ICDirSpecArrayPtr) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCChooseConfig`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCChooseConfig")] pub fn ICCChooseConfig(inst: ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCChooseNewConfig`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCChooseNewConfig")] pub fn ICCChooseNewConfig(inst: ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetConfigName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetConfigName")] pub fn ICCGetConfigName(inst: ComponentInstance, longname: Boolean, name: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetConfigReference`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetConfigReference")] pub fn ICCGetConfigReference(inst: ComponentInstance, ref_: ICConfigRefHandle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSetConfigReference`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSetConfigReference")] pub fn ICCSetConfigReference(inst: ComponentInstance, ref_: ICConfigRefHandle, flags: i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSpecifyConfigFile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSpecifyConfigFile")] pub fn ICCSpecifyConfigFile(inst: ComponentInstance, config: *mut FSSpec) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCRefreshCaches`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCRefreshCaches")] pub fn ICCRefreshCaches(inst: ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetSeed`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetSeed")] pub fn ICCGetSeed(inst: ComponentInstance, seed: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetPerm`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetPerm")] pub fn ICCGetPerm(inst: ComponentInstance, perm: *mut ICPerm) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCDefaultFileName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCDefaultFileName")] pub fn ICCDefaultFileName(inst: ComponentInstance, name: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetComponentInstance`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetComponentInstance")] pub fn ICCGetComponentInstance(inst: ComponentInstance, componentInst: *mut ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCBegin`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCBegin")] pub fn ICCBegin(inst: ComponentInstance, perm: ICPerm) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetPref")] pub fn ICCGetPref(inst: ComponentInstance, key: ConstStr255Param, attr: *mut ICAttr, buf: Ptr, size: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSetPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSetPref")] pub fn ICCSetPref(inst: ComponentInstance, key: ConstStr255Param, attr: ICAttr, buf: Ptr, size: i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCFindPrefHandle`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCFindPrefHandle")] pub fn ICCFindPrefHandle(inst: ComponentInstance, key: ConstStr255Param, attr: *mut ICAttr, prefh: Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetPrefHandle`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetPrefHandle")] pub fn ICCGetPrefHandle(inst: ComponentInstance, key: ConstStr255Param, attr: *mut ICAttr, prefh: *mut Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSetPrefHandle`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSetPrefHandle")] pub fn ICCSetPrefHandle(inst: ComponentInstance, key: ConstStr255Param, attr: ICAttr, prefh: Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCCountPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCCountPref")] pub fn ICCCountPref(inst: ComponentInstance, count: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetIndPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetIndPref")] pub fn ICCGetIndPref(inst: ComponentInstance, index: i32, key: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCDeletePref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCDeletePref")] pub fn ICCDeletePref(inst: ComponentInstance, key: ConstStr255Param) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCEnd`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCEnd")] pub fn ICCEnd(inst: ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCEditPreferences`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCEditPreferences")] pub fn ICCEditPreferences(inst: ComponentInstance, key: ConstStr255Param) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCParseURL`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCParseURL")] pub fn ICCParseURL(inst: ComponentInstance, hint: ConstStr255Param, data: Ptr, len: i32, selStart: *mut i32, selEnd: *mut i32, url: Handle) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCLaunchURL`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCLaunchURL")] pub fn ICCLaunchURL(inst: ComponentInstance, hint: ConstStr255Param, data: Ptr, len: i32, selStart: *mut i32, selEnd: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCMapFilename`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCMapFilename")] pub fn ICCMapFilename(inst: ComponentInstance, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCMapTypeCreator`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCMapTypeCreator")] pub fn ICCMapTypeCreator(inst: ComponentInstance, fType: OSType, fCreator: OSType, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCMapEntriesFilename`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCMapEntriesFilename")] pub fn ICCMapEntriesFilename(inst: ComponentInstance, entries: Handle, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCMapEntriesTypeCreator`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCMapEntriesTypeCreator")] pub fn ICCMapEntriesTypeCreator(inst: ComponentInstance, entries: Handle, fType: OSType, fCreator: OSType, filename: ConstStr255Param, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCCountMapEntries`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCCountMapEntries")] pub fn ICCCountMapEntries(inst: ComponentInstance, entries: Handle, count: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetIndMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetIndMapEntry")] pub fn ICCGetIndMapEntry(inst: ComponentInstance, entries: Handle, index: i32, pos: *mut i32, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetMapEntry")] pub fn ICCGetMapEntry(inst: ComponentInstance, entries: Handle, pos: i32, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSetMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSetMapEntry")] pub fn ICCSetMapEntry(inst: ComponentInstance, entries: Handle, pos: i32, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCDeleteMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCDeleteMapEntry")] pub fn ICCDeleteMapEntry(inst: ComponentInstance, entries: Handle, pos: i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCAddMapEntry`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCAddMapEntry")] pub fn ICCAddMapEntry(inst: ComponentInstance, entries: Handle, entry: *mut ICMapEntry) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetCurrentProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetCurrentProfile")] pub fn ICCGetCurrentProfile(inst: ComponentInstance, currentID: *mut ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSetCurrentProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSetCurrentProfile")] pub fn ICCSetCurrentProfile(inst: ComponentInstance, newID: ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCCountProfiles`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCCountProfiles")] pub fn ICCCountProfiles(inst: ComponentInstance, count: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetIndProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetIndProfile")] pub fn ICCGetIndProfile(inst: ComponentInstance, index: i32, thisID: *mut ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetProfileName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetProfileName")] pub fn ICCGetProfileName(inst: ComponentInstance, thisID: ICProfileID, name: *mut Byte) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSetProfileName`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSetProfileName")] pub fn ICCSetProfileName(inst: ComponentInstance, thisID: ICProfileID, name: ConstStr255Param) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCAddProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCAddProfile")] pub fn ICCAddProfile(inst: ComponentInstance, prototypeID: ICProfileID, newID: *mut ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCDeleteProfile`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCDeleteProfile")] pub fn ICCDeleteProfile(inst: ComponentInstance, thisID: ICProfileID) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCRequiresInterruptSafe`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCRequiresInterruptSafe")] pub fn ICCRequiresInterruptSafe(inst: ComponentInstance) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetMappingInterruptSafe`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetMappingInterruptSafe")] pub fn ICCGetMappingInterruptSafe(inst: ComponentInstance, mappingPref: *mut Ptr, mappingPrefSize: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetSeedInterruptSafe`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetSeedInterruptSafe")] pub fn ICCGetSeedInterruptSafe(inst: ComponentInstance, seed: *mut i32) -> ICError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCCreateGURLEvent`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCCreateGURLEvent")] pub fn ICCCreateGURLEvent(inst: ComponentInstance, helperCreator: OSType, urlH: Handle, theEvent: *mut AppleEvent) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetDefaultPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetDefaultPref")] pub fn ICCGetDefaultPref(inst: ComponentInstance, key: ConstStr255Param, prefH: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCGetVersion`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCGetVersion")] pub fn ICCGetVersion(inst: ComponentInstance, whichVersion: SInt32, version: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCSendGURLEvent`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCSendGURLEvent")] pub fn ICCSendGURLEvent(inst: ComponentInstance, theEvent: *mut AppleEvent) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICCreateGURLEvent`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICCreateGURLEvent")] pub fn ICCreateGURLEvent(inst: ICInstance, helperCreator: OSType, urlH: Handle, theEvent: *mut AppleEvent) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetDefaultPref`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetDefaultPref")] pub fn ICGetDefaultPref(inst: ICInstance, key: ConstStr255Param, prefH: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICGetVersion`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICGetVersion")] pub fn ICGetVersion(inst: ICInstance, whichVersion: SInt32, version: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICSendGURLEvent`, from the SDK's `InternetConfig`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICSendGURLEvent")] pub fn ICSendGURLEvent(inst: ICInstance, theEvent: *mut AppleEvent) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IUDatePString`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUDatePString")] pub fn IUDatePString(date: LONGINT, form: DateForm, p: StringPtr, h: Handle);
}
/// `IUDatePString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUDatePString(date: LONGINT, form: DateForm, p: StringPtr, h: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x000E, 0xA9ED",
        a0 = in(reg) date as u32,
        a1 = in(reg_data) form as u8,
        a2 = in(reg) p as usize as u32,
        a3 = in(reg) h as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIntlResource`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIntlResource")] pub fn GetIntlResource(id: INTEGER) -> Handle;
}
/// `GetIntlResource`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIntlResource(id: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xA9ED",
        "move.l (%sp)+, %d0",
        a0 = in(reg) id as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IUDateString`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUDateString")] pub fn IUDateString(date: LONGINT, form: DateForm, p: StringPtr);
}
/// `IUDateString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUDateString(date: LONGINT, form: DateForm, p: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0000, 0xA9ED",
        a0 = in(reg) date as u32,
        a1 = in(reg_data) form as u8,
        a2 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IUTimePString`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUTimePString")] pub fn IUTimePString(date: LONGINT, secs: Boolean, p: StringPtr, h: Handle);
}
/// `IUTimePString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUTimePString(date: LONGINT, secs: Boolean, p: StringPtr, h: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0010, 0xA9ED",
        a0 = in(reg) date as u32,
        a1 = in(reg_data) secs as u8,
        a2 = in(reg) p as usize as u32,
        a3 = in(reg) h as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IUTimeString`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUTimeString")] pub fn IUTimeString(date: LONGINT, secs: Boolean, p: StringPtr);
}
/// `IUTimeString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUTimeString(date: LONGINT, secs: Boolean, p: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0002, 0xA9ED",
        a0 = in(reg) date as u32,
        a1 = in(reg_data) secs as u8,
        a2 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `IsMetric`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsMetric() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsMetric")] fn IsMetric() -> u32; }
    let __r = IsMetric();
    __r as Boolean
}
/// `IsMetric`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsMetric() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x3F3C, 0x0004, 0xA9ED",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetIntlResource`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIntlResource")] pub fn SetIntlResource(rn: INTEGER, id: INTEGER, newh: Handle);
}
/// `SetIntlResource`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIntlResource(rn: INTEGER, id: INTEGER, newh: Handle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0008, 0xA9ED",
        a0 = in(reg) rn as u16,
        a1 = in(reg) id as u16,
        a2 = in(reg) newh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `IUMagString`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUMagString(ptr1: Ptr, ptr2: Ptr, len1: INTEGER, len2: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUMagString")] fn IUMagString(ptr1: Ptr, ptr2: Ptr, len1: INTEGER, len2: INTEGER) -> u32; }
    let __r = IUMagString(ptr1, ptr2, len1, len2);
    __r as INTEGER
}
/// `IUMagString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUMagString(ptr1: Ptr, ptr2: Ptr, len1: INTEGER, len2: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x3F3C, 0x000A, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ptr1 as usize as u32,
        a1 = in(reg) ptr2 as usize as u32,
        a2 = in(reg) len1 as u16,
        a3 = in(reg) len2 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IUCompString`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUCompString(str1: ConstStringPtr, str2: ConstStringPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUCompString")] fn IUCompString(str1: ConstStringPtr, str2: ConstStringPtr) -> u32; }
    let __r = IUCompString(str1, str2);
    __r as INTEGER
}
/// `IUCompString`, from the SDK's `IntlUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IUCompString(str1: ConstStringPtr, str2: ConstStringPtr) -> INTEGER {
    extern "C" { fn __mtb_IUCompString(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_IUCompString(str1 as usize as u32, str2 as usize as u32);
    (__r as u16) as INTEGER
}

/// `IUMagIDString`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUMagIDString(ptr1: Ptr, ptr2: Ptr, len1: INTEGER, len2: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUMagIDString")] fn IUMagIDString(ptr1: Ptr, ptr2: Ptr, len1: INTEGER, len2: INTEGER) -> u32; }
    let __r = IUMagIDString(ptr1, ptr2, len1, len2);
    __r as INTEGER
}
/// `IUMagIDString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUMagIDString(ptr1: Ptr, ptr2: Ptr, len1: INTEGER, len2: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x3F3C, 0x000C, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ptr1 as usize as u32,
        a1 = in(reg) ptr2 as usize as u32,
        a2 = in(reg) len1 as u16,
        a3 = in(reg) len2 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IUEqualString`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUEqualString(str1: ConstStringPtr, str2: ConstStringPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUEqualString")] fn IUEqualString(str1: ConstStringPtr, str2: ConstStringPtr) -> u32; }
    let __r = IUEqualString(str1, str2);
    __r as INTEGER
}
/// `IUEqualString`, from the SDK's `IntlUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IUEqualString(str1: ConstStringPtr, str2: ConstStringPtr) -> INTEGER {
    extern "C" { fn __mtb_IUEqualString(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_IUEqualString(str1 as usize as u32, str2 as usize as u32);
    (__r as u16) as INTEGER
}

/// `IUMystery`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUMystery(arg1: Ptr, arg2: Ptr, arg3: INTEGER, arg4: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x3F3C, 0x0012, 0xA9ED",
        a0 = in(reg) arg1 as usize as u32,
        a1 = in(reg) arg2 as usize as u32,
        a2 = in(reg) arg3 as u16,
        a3 = in(reg) arg4 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IULDateString`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IULDateString")] pub fn IULDateString(datetimep: *mut LongDateTime, longflag: DateForm, result: *mut Byte, intlhand: Handle);
}
/// `IULDateString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IULDateString(datetimep: *mut LongDateTime, longflag: DateForm, result: *mut Byte, intlhand: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0014, 0xA9ED",
        a0 = in(reg) datetimep as usize as u32,
        a1 = in(reg_data) longflag as u8,
        a2 = in(reg) result as usize as u32,
        a3 = in(reg) intlhand as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IULTimeString`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IULTimeString")] pub fn IULTimeString(datetimep: *mut LongDateTime, wantseconds: Boolean, result: *mut Byte, intlhand: Handle);
}
/// `IULTimeString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IULTimeString(datetimep: *mut LongDateTime, wantseconds: Boolean, result: *mut Byte, intlhand: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0016, 0xA9ED",
        a0 = in(reg) datetimep as usize as u32,
        a1 = in(reg_data) wantseconds as u8,
        a2 = in(reg) result as usize as u32,
        a3 = in(reg) intlhand as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClearIntlResourceCache`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClearIntlResourceCache")] pub fn ClearIntlResourceCache();
}
/// `ClearIntlResourceCache`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClearIntlResourceCache() {
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0018, 0xA9ED",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `IUMagPString`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUMagPString(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, itl2hand: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUMagPString")] fn IUMagPString(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, itl2hand: Handle) -> u32; }
    let __r = IUMagPString(ptra, ptrb, lena, lenb, itl2hand);
    __r as INTEGER
}
/// `IUMagPString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUMagPString(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, itl2hand: Handle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x001A, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ptra as usize as u32,
        a1 = in(reg) ptrb as usize as u32,
        a2 = in(reg) lena as u16,
        a3 = in(reg) lenb as u16,
        a4 = in(reg) itl2hand as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IUMagIDPString`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUMagIDPString(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, itl2hand: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUMagIDPString")] fn IUMagIDPString(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, itl2hand: Handle) -> u32; }
    let __r = IUMagIDPString(ptra, ptrb, lena, lenb, itl2hand);
    __r as INTEGER
}
/// `IUMagIDPString`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUMagIDPString(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, itl2hand: Handle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x001C, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ptra as usize as u32,
        a1 = in(reg) ptrb as usize as u32,
        a2 = in(reg) lena as u16,
        a3 = in(reg) lenb as u16,
        a4 = in(reg) itl2hand as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IUScriptOrder`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUScriptOrder(script1: ScriptCode, script2: ScriptCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUScriptOrder")] fn IUScriptOrder(script1: ScriptCode, script2: ScriptCode) -> u32; }
    let __r = IUScriptOrder(script1, script2);
    __r as INTEGER
}
/// `IUScriptOrder`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUScriptOrder(script1: ScriptCode, script2: ScriptCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x3F3C, 0x001E, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) script1 as u16,
        a1 = in(reg) script2 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IULangOrder`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IULangOrder(l1: LangCode, l2: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IULangOrder")] fn IULangOrder(l1: LangCode, l2: LangCode) -> u32; }
    let __r = IULangOrder(l1, l2);
    __r as INTEGER
}
/// `IULangOrder`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IULangOrder(l1: LangCode, l2: LangCode) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x3F3C, 0x0020, 0xA9ED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) l1 as u16,
        a1 = in(reg) l2 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `IUTextOrder`, from the SDK's `IntlUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IUTextOrder(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, scripta: ScriptCode, bscript: ScriptCode, langa: LangCode, langb: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IUTextOrder")] fn IUTextOrder(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, scripta: ScriptCode, bscript: ScriptCode, langa: LangCode, langb: LangCode) -> u32; }
    let __r = IUTextOrder(ptra, ptrb, lena, lenb, scripta, bscript, langa, langb);
    __r as INTEGER
}
/// `IUTextOrder`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IUTextOrder(ptra: Ptr, ptrb: Ptr, lena: INTEGER, lenb: INTEGER, scripta: ScriptCode, bscript: ScriptCode, langa: LangCode, langb: LangCode) -> INTEGER {
    let __a: [u32; 8] = [ptra as usize as u32, ptrb as usize as u32, lena as i32 as u32, lenb as i32 as u32, scripta as i32 as u32, bscript as i32 as u32, langa as i32 as u32, langb as i32 as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        ".short 0x3F3C, 0x0022, 0xA9ED",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIntlResourceTable`, from the SDK's `IntlUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIntlResourceTable")] pub fn GetIntlResourceTable(script: ScriptCode, tablecode: INTEGER, itlhandlep: *mut Handle, offsetp: *mut LONGINT, lengthp: *mut LONGINT);
}
/// `GetIntlResourceTable`, from the SDK's `IntlUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIntlResourceTable(script: ScriptCode, tablecode: INTEGER, itlhandlep: *mut Handle, offsetp: *mut LONGINT, lengthp: *mut LONGINT) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x0024, 0xA9ED",
        a0 = in(reg) script as u16,
        a1 = in(reg) tablecode as u16,
        a2 = in(reg) itlhandlep as usize as u32,
        a3 = in(reg) offsetp as usize as u32,
        a4 = in(reg) lengthp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMAddToClassPath`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMAddToClassPath")] pub fn JMAddToClassPath(session: JMSessionRef, spec: *const FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMCloseSession`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMCloseSession")] pub fn JMCloseSession(session: JMSessionRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMCountAWTContextFrames`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMCountAWTContextFrames")] pub fn JMCountAWTContextFrames(context: JMAWTContextRef, frameCount: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMCountApplets`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMCountApplets")] pub fn JMCountApplets(locatorRef: JMAppletLocatorRef, appletCount: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMDisposeAWTContext`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMDisposeAWTContext")] pub fn JMDisposeAWTContext(context: JMAWTContextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMDisposeAppletLocator`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMDisposeAppletLocator")] pub fn JMDisposeAppletLocator(locatorRef: JMAppletLocatorRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMDisposeAppletViewer`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMDisposeAppletViewer")] pub fn JMDisposeAppletViewer(viewer: JMAppletViewerRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMDisposeTextRef`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMDisposeTextRef")] pub fn JMDisposeTextRef(textRef: JMTextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFSSToURL`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFSSToURL")] pub fn JMFSSToURL(session: JMSessionRef, spec: *const FSSpec) -> Handle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameActivate`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameActivate")] pub fn JMFrameActivate(frame: JMFrameRef, activate: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameClick`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameClick")] pub fn JMFrameClick(frame: JMFrameRef, localPos: Point, modifiers: INTEGER) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameGoAway`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameGoAway")] pub fn JMFrameGoAway(frame: JMFrameRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameKey`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameKey")] pub fn JMFrameKey(frame: JMFrameRef, asciiChar: c_char, keyCode: c_char, modifiers: INTEGER) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameKeyRelease`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameKeyRelease")] pub fn JMFrameKeyRelease(frame: JMFrameRef, asciiChar: c_char, keyCode: c_char, modifiers: INTEGER) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameMouseOver`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameMouseOver")] pub fn JMFrameMouseOver(frame: JMFrameRef, localPos: Point, modifiers: INTEGER) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameResume`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameResume")] pub fn JMFrameResume(frame: JMFrameRef, resume: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameShowHide`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameShowHide")] pub fn JMFrameShowHide(frame: JMFrameRef, showFrame: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameUpdate`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameUpdate")] pub fn JMFrameUpdate(frame: JMFrameRef, updateRgn: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAWTContextData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAWTContextData")] pub fn JMGetAWTContextData(context: JMAWTContextRef, data: *mut JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAWTContextFrame`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAWTContextFrame")] pub fn JMGetAWTContextFrame(context: JMAWTContextRef, frameIndex: UInt32, frame: *mut JMFrameRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAppletDimensions`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAppletDimensions")] pub fn JMGetAppletDimensions(locatorRef: JMAppletLocatorRef, appletIndex: UInt32, width: *mut UInt32, height: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAppletLocatorData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAppletLocatorData")] pub fn JMGetAppletLocatorData(locatorRef: JMAppletLocatorRef, data: *mut JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAppletName`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAppletName")] pub fn JMGetAppletName(locatorRef: JMAppletLocatorRef, appletIndex: UInt32, nameRef: *mut JMTextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAppletTag`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAppletTag")] pub fn JMGetAppletTag(locatorRef: JMAppletLocatorRef, appletIndex: UInt32, tagRef: *mut JMTextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAppletViewerData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAppletViewerData")] pub fn JMGetAppletViewerData(viewer: JMAppletViewerRef, data: *mut JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetAppletViewerSecurity`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetAppletViewerSecurity")] pub fn JMGetAppletViewerSecurity(viewer: JMAppletViewerRef, data: *mut JMAppletSecurity) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetCurrentJRIEnv`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetCurrentJRIEnv")] pub fn JMGetCurrentJRIEnv(session: JMSessionRef) -> *mut JRIEnv;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetFrameContext`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetFrameContext")] pub fn JMGetFrameContext(frame: JMFrameRef) -> JMAWTContextRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetFrameData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetFrameData")] pub fn JMGetFrameData(frame: JMFrameRef, data: *mut JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetFrameSize`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetFrameSize")] pub fn JMGetFrameSize(frame: JMFrameRef, result: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetFrameViewer`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetFrameViewer")] pub fn JMGetFrameViewer(frame: JMFrameRef, viewer: *mut JMAppletViewerRef, parentFrame: *mut JMFrameRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetJRIRuntimeInstance`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetJRIRuntimeInstance")] pub fn JMGetJRIRuntimeInstance(session: JMSessionRef) -> *mut JRIRuntimeInstance;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetProxyInfo`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetProxyInfo")] pub fn JMGetProxyInfo(session: JMSessionRef, type_: JMProxyType, proxyInfo: *mut JMProxyInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetSessionData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetSessionData")] pub fn JMGetSessionData(session: JMSessionRef, data: *mut JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetVerifyMode`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetVerifyMode")] pub fn JMGetVerifyMode(session: JMSessionRef, verifierOptions: *mut JMVerifierOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetVersion`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetVersion")] pub fn JMGetVersion() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetViewerFrame`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetViewerFrame")] pub fn JMGetViewerFrame(viewer: JMAppletViewerRef, frame: *mut JMFrameRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMIdle`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMIdle")] pub fn JMIdle(session: JMSessionRef, JMTimeMillis: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMMenuSelected`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMMenuSelected")] pub fn JMMenuSelected(context: JMAWTContextRef, hMenu: MenuHandle, menuItem: INTEGER) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewAWTContext`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewAWTContext")] pub fn JMNewAWTContext(context: *mut JMAWTContextRef, session: JMSessionRef, callbacks: *const JMAWTContextCallbacks, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewAppletLocator`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewAppletLocator")] pub fn JMNewAppletLocator(locatorRef: *mut JMAppletLocatorRef, session: JMSessionRef, callbacks: *const JMAppletLocatorCallbacks, url: JMTextRef, htmlText: JMTextRef, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewAppletLocatorFromInfo`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewAppletLocatorFromInfo")] pub fn JMNewAppletLocatorFromInfo(locatorRef: *mut JMAppletLocatorRef, session: JMSessionRef, info: *const JMLocatorInfoBlock, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewAppletViewer`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewAppletViewer")] pub fn JMNewAppletViewer(viewer: *mut JMAppletViewerRef, context: JMAWTContextRef, locatorRef: JMAppletLocatorRef, appletIndex: UInt32, security: *const JMAppletSecurity, callbacks: *const JMAppletViewerCallbacks, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMOpenSession`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMOpenSession")] pub fn JMOpenSession(session: *mut JMSessionRef, runtimeOptions: JMRuntimeOptions, verifyMode: JMVerifierOptions, callbacks: *const JMSessionCallbacks, desiredEncoding: JMTextEncoding, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMPutSessionProperty`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMPutSessionProperty")] pub fn JMPutSessionProperty(session: JMSessionRef, propertyName: JMTextRef, propertyValue: JMTextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMReloadApplet`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMReloadApplet")] pub fn JMReloadApplet(viewer: JMAppletViewerRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMRestartApplet`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMRestartApplet")] pub fn JMRestartApplet(viewer: JMAppletViewerRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMResumeApplet`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMResumeApplet")] pub fn JMResumeApplet(viewer: JMAppletViewerRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetAWTContextData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetAWTContextData")] pub fn JMSetAWTContextData(context: JMAWTContextRef, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetAppletLocatorData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetAppletLocatorData")] pub fn JMSetAppletLocatorData(locatorRef: JMAppletLocatorRef, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetAppletViewerData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetAppletViewerData")] pub fn JMSetAppletViewerData(viewer: JMAppletViewerRef, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetAppletViewerSecurity`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetAppletViewerSecurity")] pub fn JMSetAppletViewerSecurity(viewer: JMAppletViewerRef, data: *const JMAppletSecurity) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetFrameData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetFrameData")] pub fn JMSetFrameData(frame: JMFrameRef, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetFrameSize`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetFrameSize")] pub fn JMSetFrameSize(frame: JMFrameRef, newSize: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetFrameVisibility`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetFrameVisibility")] pub fn JMSetFrameVisibility(frame: JMFrameRef, framePort: GrafPtr, frameOrigin: Point, frameClip: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetProxyInfo`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetProxyInfo")] pub fn JMSetProxyInfo(session: JMSessionRef, type_: JMProxyType, proxyInfo: *const JMProxyInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetSessionData`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetSessionData")] pub fn JMSetSessionData(session: JMSessionRef, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSetVerifyMode`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSetVerifyMode")] pub fn JMSetVerifyMode(session: JMSessionRef, verifierOptions: JMVerifierOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMSuspendApplet`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMSuspendApplet")] pub fn JMSuspendApplet(viewer: JMAppletViewerRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMURLToFSS`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMURLToFSS")] pub fn JMURLToFSS(session: JMSessionRef, urlString: JMTextRef, spec: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewTextRef`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewTextRef")] pub fn JMNewTextRef(session: JMSessionRef, textRef: *mut JMTextRef, encoding: JMTextEncoding, charBuffer: *const c_void, bufferLengthInBytes: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewAppletPage`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewAppletPage")] pub fn JMNewAppletPage(page: *mut JMAppletPageRef, session: JMSessionRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMDisposeAppletPage`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMDisposeAppletPage")] pub fn JMDisposeAppletPage(page: JMAppletPageRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMNewAWTContextInPage`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMNewAWTContextInPage")] pub fn JMNewAWTContextInPage(context: *mut JMAWTContextRef, session: JMSessionRef, page: JMAppletPageRef, callbacks: *const JMAWTContextCallbacks, data: JMClientData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMCopyTextRef`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMCopyTextRef")] pub fn JMCopyTextRef(textRefSrc: JMTextRef, textRefDst: *mut JMTextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetTextLength`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetTextLength")] pub fn JMGetTextLength(textRef: JMTextRef, textLengthInCharacters: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetTextBytes`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetTextBytes")] pub fn JMGetTextBytes(textRef: JMTextRef, dstEncoding: JMTextEncoding, textBuffer: *mut c_void, textBufferLength: UInt32, numCharsCopied: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMTextToMacOSCStringHandle`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMTextToMacOSCStringHandle")] pub fn JMTextToMacOSCStringHandle(textRef: JMTextRef) -> Handle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetSessionProperty`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetSessionProperty")] pub fn JMGetSessionProperty(session: JMSessionRef, propertyName: JMTextRef, propertyValue: *mut JMTextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMGetMRJRuntimeVersion`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMGetMRJRuntimeVersion")] pub fn JMGetMRJRuntimeVersion() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameClickWithEventRecord`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameClickWithEventRecord")] pub fn JMFrameClickWithEventRecord(frame: JMFrameRef, localPos: Point, event: *const EventRecord) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameDragTracking`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameDragTracking")] pub fn JMFrameDragTracking(frame: JMFrameRef, message: DragTrackingMessage, theDragRef: DragReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMFrameDragReceive`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMFrameDragReceive")] pub fn JMFrameDragReceive(frame: JMFrameRef, theDragRef: DragReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `JMMenuSelectedWithModifiers`, from the SDK's `JManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_JMMenuSelectedWithModifiers")] pub fn JMMenuSelectedWithModifiers(context: JMAWTContextRef, hMenu: MenuHandle, menuItem: INTEGER, modifiers: INTEGER) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetKeychainManagerVersion`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetKeychainManagerVersion")] pub fn KCGetKeychainManagerVersion(returnVers: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCSetInteractionAllowed`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCSetInteractionAllowed")] pub fn KCSetInteractionAllowed(state: Boolean) -> OSStatus;
}

/// `KCIsInteractionAllowed`, from the SDK's `Keychain`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn KCIsInteractionAllowed() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCIsInteractionAllowed")] fn KCIsInteractionAllowed() -> u32; }
    let __r = KCIsInteractionAllowed();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCMakeKCRefFromFSSpec`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCMakeKCRefFromFSSpec")] pub fn KCMakeKCRefFromFSSpec(keychainFSSpec: *mut FSSpec, keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCMakeKCRefFromAlias`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCMakeKCRefFromAlias")] pub fn KCMakeKCRefFromAlias(keychainAlias: AliasHandle, keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCMakeAliasFromKCRef`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCMakeAliasFromKCRef")] pub fn KCMakeAliasFromKCRef(keychain: KCRef, keychainAlias: *mut AliasHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCReleaseKeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCReleaseKeychain")] pub fn KCReleaseKeychain(keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetDefaultKeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetDefaultKeychain")] pub fn KCGetDefaultKeychain(keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCSetDefaultKeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCSetDefaultKeychain")] pub fn KCSetDefaultKeychain(keychain: KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetStatus`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetStatus")] pub fn KCGetStatus(keychain: KCRef, keychainStatus: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetKeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetKeychain")] pub fn KCGetKeychain(item: KCItemRef, keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetKeychainName`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetKeychainName")] pub fn KCGetKeychainName(keychain: KCRef, keychainName: StringPtr) -> OSStatus;
}

/// `KCCountKeychains`, from the SDK's `Keychain`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn KCCountKeychains() -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCCountKeychains")] fn KCCountKeychains() -> u32; }
    let __r = KCCountKeychains();
    __r as UInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetIndKeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetIndKeychain")] pub fn KCGetIndKeychain(index: UInt16, keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCUnlock`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCUnlock")] pub fn KCUnlock(keychain: KCRef, password: StringPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCCreateKeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCCreateKeychain")] pub fn KCCreateKeychain(password: StringPtr, keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCChangeSettings`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCChangeSettings")] pub fn KCChangeSettings(keychain: KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCLock`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCLock")] pub fn KCLock(keychain: KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCAddGenericPassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCAddGenericPassword")] pub fn KCAddGenericPassword(serviceName: StringPtr, accountName: StringPtr, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCFindGenericPassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCFindGenericPassword")] pub fn KCFindGenericPassword(serviceName: StringPtr, accountName: StringPtr, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCAddInternetPassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCAddInternetPassword")] pub fn KCAddInternetPassword(serverName: StringPtr, securityDomain: StringPtr, accountName: StringPtr, port: UInt16, protocol: OSType, authType: OSType, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCFindInternetPassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCFindInternetPassword")] pub fn KCFindInternetPassword(serverName: StringPtr, securityDomain: StringPtr, accountName: StringPtr, port: UInt16, protocol: OSType, authType: OSType, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCNewItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCNewItem")] pub fn KCNewItem(itemClass: KCItemClass, itemCreator: OSType, length: UInt32, data: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCSetAttribute`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCSetAttribute")] pub fn KCSetAttribute(item: KCItemRef, attr: *mut KCAttribute) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetAttribute`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetAttribute")] pub fn KCGetAttribute(item: KCItemRef, attr: *mut KCAttribute, actualLength: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCSetData`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCSetData")] pub fn KCSetData(item: KCItemRef, length: UInt32, data: *const c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCGetData`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCGetData")] pub fn KCGetData(item: KCItemRef, maxLength: UInt32, data: *mut c_void, actualLength: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCAddItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCAddItem")] pub fn KCAddItem(item: KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCDeleteItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCDeleteItem")] pub fn KCDeleteItem(item: KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCUpdateItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCUpdateItem")] pub fn KCUpdateItem(item: KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCReleaseItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCReleaseItem")] pub fn KCReleaseItem(item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCCopyItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCCopyItem")] pub fn KCCopyItem(item: KCItemRef, destKeychain: KCRef, copy: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCFindFirstItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCFindFirstItem")] pub fn KCFindFirstItem(keychain: KCRef, attrList: *const KCAttributeList, search: *mut KCSearchRef, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCFindNextItem`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCFindNextItem")] pub fn KCFindNextItem(search: KCSearchRef, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCReleaseSearch`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCReleaseSearch")] pub fn KCReleaseSearch(search: *mut KCSearchRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCAddAppleSharePassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCAddAppleSharePassword")] pub fn KCAddAppleSharePassword(serverSignature: *mut AFPServerSignature, serverAddress: StringPtr, serverName: StringPtr, volumeName: StringPtr, accountName: StringPtr, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCAddCallback`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCAddCallback")] pub fn KCAddCallback(callbackProc: KCCallbackUPP, eventMask: KCEventMask, userContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCAddInternetPasswordWithPath`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCAddInternetPasswordWithPath")] pub fn KCAddInternetPasswordWithPath(serverName: StringPtr, securityDomain: StringPtr, accountName: StringPtr, path: StringPtr, port: UInt16, protocol: OSType, authType: OSType, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCFindAppleSharePassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCFindAppleSharePassword")] pub fn KCFindAppleSharePassword(serverSignature: *mut AFPServerSignature, serverAddress: StringPtr, serverName: StringPtr, volumeName: StringPtr, accountName: StringPtr, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCFindInternetPasswordWithPath`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCFindInternetPasswordWithPath")] pub fn KCFindInternetPasswordWithPath(serverName: StringPtr, securityDomain: StringPtr, accountName: StringPtr, path: StringPtr, port: UInt16, protocol: OSType, authType: OSType, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `KCRemoveCallback`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KCRemoveCallback")] pub fn KCRemoveCallback(callbackProc: KCCallbackUPP) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcaddapplesharepassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcaddapplesharepassword")] pub fn kcaddapplesharepassword(serverSignature: *mut AFPServerSignature, serverAddress: *const c_char, serverName: *const c_char, volumeName: *const c_char, accountName: *const c_char, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcaddgenericpassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcaddgenericpassword")] pub fn kcaddgenericpassword(serviceName: *const c_char, accountName: *const c_char, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcaddinternetpassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcaddinternetpassword")] pub fn kcaddinternetpassword(serverName: *const c_char, securityDomain: *const c_char, accountName: *const c_char, port: UInt16, protocol: OSType, authType: OSType, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcaddinternetpasswordwithpath`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcaddinternetpasswordwithpath")] pub fn kcaddinternetpasswordwithpath(serverName: *const c_char, securityDomain: *const c_char, accountName: *const c_char, path: *const c_char, port: UInt16, protocol: OSType, authType: OSType, passwordLength: UInt32, passwordData: *const c_void, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kccreatekeychain`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kccreatekeychain")] pub fn kccreatekeychain(password: *const c_char, keychain: *mut KCRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcfindapplesharepassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcfindapplesharepassword")] pub fn kcfindapplesharepassword(serverSignature: *mut AFPServerSignature, serverAddress: *const c_char, serverName: *const c_char, volumeName: *const c_char, accountName: *const c_char, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcfindgenericpassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcfindgenericpassword")] pub fn kcfindgenericpassword(serviceName: *const c_char, accountName: *const c_char, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcfindinternetpassword`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcfindinternetpassword")] pub fn kcfindinternetpassword(serverName: *const c_char, securityDomain: *const c_char, accountName: *const c_char, port: UInt16, protocol: OSType, authType: OSType, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcfindinternetpasswordwithpath`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcfindinternetpasswordwithpath")] pub fn kcfindinternetpasswordwithpath(serverName: *const c_char, securityDomain: *const c_char, accountName: *const c_char, path: *const c_char, port: UInt16, protocol: OSType, authType: OSType, maxLength: UInt32, passwordData: *mut c_void, actualLength: *mut UInt32, item: *mut KCItemRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcgetkeychainname`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcgetkeychainname")] pub fn kcgetkeychainname(keychain: KCRef, keychainName: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `kcunlock`, from the SDK's `Keychain`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_kcunlock")] pub fn kcunlock(keychain: KCRef, password: *const c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LALibraryVersion`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LALibraryVersion")] pub fn LALibraryVersion() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAGetEnvironmentList`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAGetEnvironmentList")] pub fn LAGetEnvironmentList(maxCount: UInt32, actualCount: *mut UInt32, environmentList: *mut LAEnvironmentRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAGetEnvironmentRef`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAGetEnvironmentRef")] pub fn LAGetEnvironmentRef(environmentName: ConstStr63Param, environment: *mut LAEnvironmentRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAGetEnvironmentName`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAGetEnvironmentName")] pub fn LAGetEnvironmentName(environment: LAEnvironmentRef, environmentName: *mut Byte) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAOpenAnalysisContext`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAOpenAnalysisContext")] pub fn LAOpenAnalysisContext(environment: LAEnvironmentRef, context: *mut LAContextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LACloseAnalysisContext`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LACloseAnalysisContext")] pub fn LACloseAnalysisContext(context: LAContextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LATextToMorphemes`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LATextToMorphemes")] pub fn LATextToMorphemes(context: LAContextRef, preferedEncoding: TextEncoding, textLength: ByteCount, sourceText: ConstLogicalAddress, bufferSize: ByteCount, convertFlags: OptionBits, structureVersion: UInt32, acceptedLength: *mut ByteCount, resultBuffer: LAMorphemesArrayPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LACreateCustomEnvironment`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LACreateCustomEnvironment")] pub fn LACreateCustomEnvironment(baseEnvironment: LAEnvironmentRef, newEnvironmentName: ConstStr63Param, persistent: Boolean, newEnvironment: *mut LAEnvironmentRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LADeleteCustomEnvironment`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LADeleteCustomEnvironment")] pub fn LADeleteCustomEnvironment(environment: LAEnvironmentRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAOpenDictionary`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAOpenDictionary")] pub fn LAOpenDictionary(environment: LAEnvironmentRef, dictionary: *const FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LACloseDictionary`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LACloseDictionary")] pub fn LACloseDictionary(environment: LAEnvironmentRef, dictionary: *const FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAListAvailableDictionaries`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAListAvailableDictionaries")] pub fn LAListAvailableDictionaries(environment: LAEnvironmentRef, maxCount: ItemCount, actualCount: *mut ItemCount, dictionaryList: *mut FSSpec, opened: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAMorphemeAnalysis`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAMorphemeAnalysis")] pub fn LAMorphemeAnalysis(context: LAContextRef, text: ConstUniCharArrayPtr, textLength: UniCharCount, leadingPath: *mut LAMorphemePath, trailingPath: *mut LAMorphemePath, pathCount: ItemCount, result: *mut LAMorphemeBundle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAContinuousMorphemeAnalysis`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAContinuousMorphemeAnalysis")] pub fn LAContinuousMorphemeAnalysis(context: LAContextRef, text: ConstUniCharArrayPtr, textLength: UniCharCount, incrementalText: Boolean, leadingPath: *mut LAMorphemePath, trailingPath: *mut LAMorphemePath, modified: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAGetMorphemes`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAGetMorphemes")] pub fn LAGetMorphemes(context: LAContextRef, result: *mut LAMorphemePath) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAShiftMorphemes`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAShiftMorphemes")] pub fn LAShiftMorphemes(context: LAContextRef, morphemeCount: ItemCount, path: *mut LAMorphemePath, shiftedLength: *mut UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAResetAnalysis`, from the SDK's `LanguageAnalysis`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAResetAnalysis")] pub fn LAResetAnalysis(context: LAContextRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LGetCellDataLocation`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LGetCellDataLocation")] pub fn LGetCellDataLocation(offsetp: *mut INTEGER, lenp: *mut INTEGER, cell: Cell, list: ListHandle);
}
/// `LGetCellDataLocation`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LGetCellDataLocation(offsetp: *mut INTEGER, lenp: *mut INTEGER, cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0034, 0xA9E7",
        a0 = in(reg) offsetp as usize as u32,
        a1 = in(reg) lenp as usize as u32,
        a2 = in(reg) cell as u32,
        a3 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `LNextCell`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LNextCell(hnext: Boolean, vnext: Boolean, cellp: *mut Cell, list: ListHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LNextCell")] fn LNextCell(hnext: Boolean, vnext: Boolean, cellp: *mut Cell, list: ListHandle) -> u32; }
    let __r = LNextCell(hnext, vnext, cellp, list);
    __r as Boolean
}
/// `LNextCell`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LNextCell(hnext: Boolean, vnext: Boolean, cellp: *mut Cell, list: ListHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0048, 0xA9E7",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) hnext as u8,
        a1 = in(reg_data) vnext as u8,
        a2 = in(reg) cellp as usize as u32,
        a3 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LRect`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LRect")] pub fn LRect(cellrect: *mut Rect, cell: Cell, list: ListHandle);
}
/// `LRect`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LRect(cellrect: *mut Rect, cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x004C, 0xA9E7",
        a0 = in(reg) cellrect as usize as u32,
        a1 = in(reg) cell as u32,
        a2 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `LSearch`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LSearch(dp: Ptr, dl: INTEGER, proc: Ptr, cellp: *mut Cell, list: ListHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LSearch")] fn LSearch(dp: Ptr, dl: INTEGER, proc: Ptr, cellp: *mut Cell, list: ListHandle) -> u32; }
    let __r = LSearch(dp, dl, proc, cellp, list);
    __r as Boolean
}
/// `LSearch`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LSearch(dp: Ptr, dl: INTEGER, proc: Ptr, cellp: *mut Cell, list: ListHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x0054, 0xA9E7",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) dl as u16,
        a2 = in(reg) proc as usize as u32,
        a3 = in(reg) cellp as usize as u32,
        a4 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LSize`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LSize")] pub fn LSize(width: INTEGER, height: INTEGER, list: ListHandle);
}
/// `LSize`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LSize(width: INTEGER, height: INTEGER, list: ListHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0060, 0xA9E7",
        a0 = in(reg) width as u16,
        a1 = in(reg) height as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `LAddColumn`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LAddColumn(count: INTEGER, coln: INTEGER, list: ListHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAddColumn")] fn LAddColumn(count: INTEGER, coln: INTEGER, list: ListHandle) -> u32; }
    let __r = LAddColumn(count, coln, list);
    __r as INTEGER
}
/// `LAddColumn`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LAddColumn(count: INTEGER, coln: INTEGER, list: ListHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0004, 0xA9E7",
        "move.w (%sp)+, %d0",
        a0 = in(reg) count as u16,
        a1 = in(reg) coln as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `LAddRow`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LAddRow(count: INTEGER, rown: INTEGER, list: ListHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAddRow")] fn LAddRow(count: INTEGER, rown: INTEGER, list: ListHandle) -> u32; }
    let __r = LAddRow(count, rown, list);
    __r as INTEGER
}
/// `LAddRow`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LAddRow(count: INTEGER, rown: INTEGER, list: ListHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0008, 0xA9E7",
        "move.w (%sp)+, %d0",
        a0 = in(reg) count as u16,
        a1 = in(reg) rown as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LDelColumn`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LDelColumn")] pub fn LDelColumn(count: INTEGER, coln: INTEGER, list: ListHandle);
}
/// `LDelColumn`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LDelColumn(count: INTEGER, coln: INTEGER, list: ListHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0020, 0xA9E7",
        a0 = in(reg) count as u16,
        a1 = in(reg) coln as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LDelRow`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LDelRow")] pub fn LDelRow(count: INTEGER, rown: INTEGER, list: ListHandle);
}
/// `LDelRow`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LDelRow(count: INTEGER, rown: INTEGER, list: ListHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0024, 0xA9E7",
        a0 = in(reg) count as u16,
        a1 = in(reg) rown as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LNew`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LNew")] pub fn LNew(rview: *const Rect, bounds: *const Rect, csize: Point, proc: INTEGER, wind: WindowPtr, draw: Boolean, grow: Boolean, scrollh: Boolean, scrollv: Boolean) -> ListHandle;
}
/// `LNew`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LNew(rview: *const Rect, bounds: *const Rect, csize: Point, proc: INTEGER, wind: WindowPtr, draw: Boolean, grow: Boolean, scrollh: Boolean, scrollv: Boolean) -> ListHandle {
    let __a: [u32; 9] = [rview as usize as u32, bounds as usize as u32, csize as u32, proc as i32 as u32, wind as usize as u32, draw as u32, grow as u32, scrollh as u32, scrollv as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.b (23,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.b (31,%a0), -(%sp)",
        "move.b (35,%a0), -(%sp)",
        ".short 0x3F3C, 0x0044, 0xA9E7",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ListHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LDispose`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LDispose")] pub fn LDispose(list: ListHandle);
}
/// `LDispose`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LDispose(list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0028, 0xA9E7",
        a0 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LDraw`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LDraw")] pub fn LDraw(cell: Cell, list: ListHandle);
}
/// `LDraw`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LDraw(cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0030, 0xA9E7",
        a0 = in(reg) cell as u32,
        a1 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LSetDrawingMode`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LSetDrawingMode")] pub fn LSetDrawingMode(draw: Boolean, list: ListHandle);
}
/// `LSetDrawingMode`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LSetDrawingMode(draw: Boolean, list: ListHandle) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x002C, 0xA9E7",
        a0 = in(reg_data) draw as u8,
        a1 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LScroll`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LScroll")] pub fn LScroll(ncol: INTEGER, nrow: INTEGER, list: ListHandle);
}
/// `LScroll`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LScroll(ncol: INTEGER, nrow: INTEGER, list: ListHandle) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0050, 0xA9E7",
        a0 = in(reg) ncol as u16,
        a1 = in(reg) nrow as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAutoScroll`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAutoScroll")] pub fn LAutoScroll(list: ListHandle);
}
/// `LAutoScroll`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LAutoScroll(list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0010, 0xA9E7",
        a0 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LUpdate`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LUpdate")] pub fn LUpdate(rgn: RgnHandle, list: ListHandle);
}
/// `LUpdate`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LUpdate(rgn: RgnHandle, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0064, 0xA9E7",
        a0 = in(reg) rgn as usize as u32,
        a1 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LActivate`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LActivate")] pub fn LActivate(act: Boolean, list: ListHandle);
}
/// `LActivate`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LActivate(act: Boolean, list: ListHandle) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0000, 0xA9E7",
        a0 = in(reg_data) act as u8,
        a1 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `LClick`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LClick(pt: Point, mods: INTEGER, list: ListHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LClick")] fn LClick(pt: Point, mods: INTEGER, list: ListHandle) -> u32; }
    let __r = LClick(pt, mods, list);
    __r as Boolean
}
/// `LClick`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LClick(pt: Point, mods: INTEGER, list: ListHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0018, 0xA9E7",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pt as u32,
        a1 = in(reg) mods as u16,
        a2 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `LLastClick`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LLastClick(list: ListHandle) -> Cell {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LLastClick")] fn LLastClick(__r: *mut Cell, list: ListHandle); }
    let mut __r = ::core::mem::MaybeUninit::<Cell>::uninit();
    LLastClick(__r.as_mut_ptr(), list);
    __r.assume_init()
}
/// `LLastClick`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LLastClick(list: ListHandle) -> Cell {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0040, 0xA9E7",
        "move.l (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Cell
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LSetSelect`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LSetSelect")] pub fn LSetSelect(setit: Boolean, cell: Cell, list: ListHandle);
}
/// `LSetSelect`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LSetSelect(setit: Boolean, cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x005C, 0xA9E7",
        a0 = in(reg_data) setit as u8,
        a1 = in(reg) cell as u32,
        a2 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LAddToCell`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAddToCell")] pub fn LAddToCell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle);
}
/// `LAddToCell`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LAddToCell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x000C, 0xA9E7",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) dl as u16,
        a2 = in(reg) cell as u32,
        a3 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LClrCell`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LClrCell")] pub fn LClrCell(cell: Cell, list: ListHandle);
}
/// `LClrCell`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LClrCell(cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x001C, 0xA9E7",
        a0 = in(reg) cell as u32,
        a1 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LGetCell`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LGetCell")] pub fn LGetCell(dp: Ptr, dlp: *mut INTEGER, cell: Cell, list: ListHandle);
}
/// `LGetCell`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LGetCell(dp: Ptr, dlp: *mut INTEGER, cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0038, 0xA9E7",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) dlp as usize as u32,
        a2 = in(reg) cell as u32,
        a3 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LSetCell`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LSetCell")] pub fn LSetCell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle);
}
/// `LSetCell`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LSetCell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0058, 0xA9E7",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) dl as u16,
        a2 = in(reg) cell as u32,
        a3 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LCellSize`, from the SDK's `ListMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LCellSize")] pub fn LCellSize(csize: Point, list: ListHandle);
}
/// `LCellSize`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LCellSize(csize: Point, list: ListHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0014, 0xA9E7",
        a0 = in(reg) csize as u32,
        a1 = in(reg) list as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `LGetSelect`, from the SDK's `ListMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LGetSelect(next: Boolean, cellp: *mut Cell, list: ListHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LGetSelect")] fn LGetSelect(next: Boolean, cellp: *mut Cell, list: ListHandle) -> u32; }
    let __r = LGetSelect(next, cellp, list);
    __r as Boolean
}
/// `LGetSelect`, from the SDK's `ListMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LGetSelect(next: Boolean, cellp: *mut Cell, list: ListHandle) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x003C, 0xA9E7",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) next as u8,
        a1 = in(reg) cellp as usize as u32,
        a2 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}
