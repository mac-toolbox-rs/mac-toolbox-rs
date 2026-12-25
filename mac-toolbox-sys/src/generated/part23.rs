#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_ChangeType`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_ChangeType")] pub fn NSpPlayer_ChangeType(inGame: NSpGameReference, inPlayerID: NSpPlayerID, inNewType: NSpPlayerType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_GetAddress`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_GetAddress")] pub fn NSpPlayer_GetAddress(inGame: NSpGameReference, inPlayerID: NSpPlayerID, outAddress: *mut *mut OTAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_Remove`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_Remove")] pub fn NSpPlayer_Remove(inGame: NSpGameReference, inPlayerID: NSpPlayerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpSetConnectTimeout`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpSetConnectTimeout")] pub fn NSpSetConnectTimeout(inSeconds: UInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgOpenDatabase`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgOpenDatabase")] pub fn OTCfgOpenDatabase(dbRef: *mut CfgDatabaseRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgCloseDatabase`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgCloseDatabase")] pub fn OTCfgCloseDatabase(dbRef: *mut CfgDatabaseRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetCurrentArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetCurrentArea")] pub fn OTCfgGetCurrentArea(dbRef: CfgDatabaseRef, areaID: *mut CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgSetCurrentArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgSetCurrentArea")] pub fn OTCfgSetCurrentArea(dbRef: CfgDatabaseRef, areaID: CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgOpenArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgOpenArea")] pub fn OTCfgOpenArea(dbRef: CfgDatabaseRef, areaID: CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgCloseArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgCloseArea")] pub fn OTCfgCloseArea(dbRef: CfgDatabaseRef, areaID: CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgBeginAreaModifications`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgBeginAreaModifications")] pub fn OTCfgBeginAreaModifications(dbRef: CfgDatabaseRef, readAreaID: CfgAreaID, writeAreaID: *mut CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgCommitAreaModifications`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgCommitAreaModifications")] pub fn OTCfgCommitAreaModifications(dbRef: CfgDatabaseRef, readAreaID: CfgAreaID, writeAreaID: CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgAbortAreaModifications`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgAbortAreaModifications")] pub fn OTCfgAbortAreaModifications(dbRef: CfgDatabaseRef, readAreaID: CfgAreaID) -> OSStatus;
}

/// `OTCfgIsSameAreaID`, from the SDK's `NetworkSetup`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCfgIsSameAreaID(areaID1: CfgAreaID, areaID2: CfgAreaID) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgIsSameAreaID")] fn OTCfgIsSameAreaID(areaID1: CfgAreaID, areaID2: CfgAreaID) -> u32; }
    let __r = OTCfgIsSameAreaID(areaID1, areaID2);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetAreaName`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetAreaName")] pub fn OTCfgGetAreaName(dbRef: CfgDatabaseRef, areaID: CfgAreaID, areaName: *mut Byte) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgSetAreaName`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgSetAreaName")] pub fn OTCfgSetAreaName(dbRef: CfgDatabaseRef, areaID: CfgAreaID, areaName: ConstStr255Param, newAreaID: *mut CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetAreasCount`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetAreasCount")] pub fn OTCfgGetAreasCount(dbRef: CfgDatabaseRef, itemCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetAreasList`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetAreasList")] pub fn OTCfgGetAreasList(dbRef: CfgDatabaseRef, itemCount: *mut ItemCount, areaID: *mut CfgAreaID, areaName: *mut Str255) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgCreateArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgCreateArea")] pub fn OTCfgCreateArea(dbRef: CfgDatabaseRef, areaName: ConstStr255Param, areaID: *mut CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgDuplicateArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgDuplicateArea")] pub fn OTCfgDuplicateArea(dbRef: CfgDatabaseRef, sourceAreaID: CfgAreaID, destAreaID: CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgDeleteArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgDeleteArea")] pub fn OTCfgDeleteArea(dbRef: CfgDatabaseRef, areaID: CfgAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetEntitiesCount`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetEntitiesCount")] pub fn OTCfgGetEntitiesCount(dbRef: CfgDatabaseRef, areaID: CfgAreaID, entityClass: CfgEntityClass, entityType: CfgEntityType, itemCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetEntitiesList`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetEntitiesList")] pub fn OTCfgGetEntitiesList(dbRef: CfgDatabaseRef, areaID: CfgAreaID, entityClass: CfgEntityClass, entityType: CfgEntityType, itemCount: *mut ItemCount, entityRef: *mut CfgEntityRef, entityInfo: *mut CfgEntityInfo) -> OSStatus;
}

/// `OTCfgIsSameEntityRef`, from the SDK's `NetworkSetup`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCfgIsSameEntityRef(entityRef1: *const CfgEntityRef, entityRef2: *const CfgEntityRef, ignoreArea: Boolean) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgIsSameEntityRef")] fn OTCfgIsSameEntityRef(entityRef1: *const CfgEntityRef, entityRef2: *const CfgEntityRef, ignoreArea: Boolean) -> u32; }
    let __r = OTCfgIsSameEntityRef(entityRef1, entityRef2, ignoreArea);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgCreateEntity`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgCreateEntity")] pub fn OTCfgCreateEntity(dbRef: CfgDatabaseRef, areaID: CfgAreaID, entityInfo: *const CfgEntityInfo, entityRef: *mut CfgEntityRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgDeleteEntity`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgDeleteEntity")] pub fn OTCfgDeleteEntity(dbRef: CfgDatabaseRef, entityRef: *const CfgEntityRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgDuplicateEntity`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgDuplicateEntity")] pub fn OTCfgDuplicateEntity(dbRef: CfgDatabaseRef, entityRef: *const CfgEntityRef, newEntityRef: *const CfgEntityRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetEntityLogicalName`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetEntityLogicalName")] pub fn OTCfgGetEntityLogicalName(dbRef: CfgDatabaseRef, entityRef: *const CfgEntityRef, entityName: *mut Byte) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetEntityName`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetEntityName")] pub fn OTCfgGetEntityName(entityRef: *const CfgEntityRef, entityName: *mut Byte);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgSetEntityName`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgSetEntityName")] pub fn OTCfgSetEntityName(dbRef: CfgDatabaseRef, entityRef: *const CfgEntityRef, entityName: ConstStr255Param, newEntityRef: *mut CfgEntityRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetEntityArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetEntityArea")] pub fn OTCfgGetEntityArea(entityRef: *const CfgEntityRef, areaID: *mut CfgAreaID);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgChangeEntityArea`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgChangeEntityArea")] pub fn OTCfgChangeEntityArea(entityRef: *mut CfgEntityRef, newAreaID: CfgAreaID);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgOpenPrefs`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgOpenPrefs")] pub fn OTCfgOpenPrefs(dbRef: CfgDatabaseRef, entityRef: *const CfgEntityRef, writer: Boolean, accessID: *mut CfgEntityAccessID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgClosePrefs`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgClosePrefs")] pub fn OTCfgClosePrefs(accessID: CfgEntityAccessID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetPrefsSize`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetPrefsSize")] pub fn OTCfgGetPrefsSize(accessID: CfgEntityAccessID, prefsType: OSType, length: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetPrefs`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetPrefs")] pub fn OTCfgGetPrefs(accessID: CfgEntityAccessID, prefsType: OSType, data: *mut c_void, length: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgSetPrefs`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgSetPrefs")] pub fn OTCfgSetPrefs(accessID: CfgEntityAccessID, prefsType: OSType, data: *const c_void, length: ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetPrefsTOCCount`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetPrefsTOCCount")] pub fn OTCfgGetPrefsTOCCount(accessID: CfgEntityAccessID, itemCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetPrefsTOC`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetPrefsTOC")] pub fn OTCfgGetPrefsTOC(accessID: CfgEntityAccessID, itemCount: *mut ItemCount, prefsTOC: *mut CfgPrefsHeader) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgDeletePrefs`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgDeletePrefs")] pub fn OTCfgDeletePrefs(accessID: CfgEntityAccessID, prefsType: OSType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetDefault`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetDefault")] pub fn OTCfgGetDefault(entityType: OSType, entityClass: OSType, prefsType: OSType) -> Handle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgGetTemplate`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgGetTemplate")] pub fn OTCfgGetTemplate(entityClass: CfgEntityClass, entityType: CfgEntityType, prefsType: OSType, data: *mut c_void, dataSize: *mut ByteCount) -> OSStatus;
}

/// `OTCfgEncrypt`, from the SDK's `NetworkSetup`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCfgEncrypt(key: *const UInt8, data: *mut UInt8, dataLen: SInt16) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgEncrypt")] fn OTCfgEncrypt(key: *const UInt8, data: *mut UInt8, dataLen: SInt16) -> u32; }
    let __r = OTCfgEncrypt(key, data, dataLen);
    __r as SInt16
}

/// `OTCfgDecrypt`, from the SDK's `NetworkSetup`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCfgDecrypt(key: *const UInt8, data: *mut UInt8, dataLen: SInt16) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgDecrypt")] fn OTCfgDecrypt(key: *const UInt8, data: *mut UInt8, dataLen: SInt16) -> u32; }
    let __r = OTCfgDecrypt(key, data, dataLen);
    __r as SInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgInstallNotifier`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgInstallNotifier")] pub fn OTCfgInstallNotifier(dbRef: CfgDatabaseRef, theClass: CfgEntityClass, theType: CfgEntityType, notifier: OTNotifyProcPtr, contextPtr: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfgRemoveNotifier`, from the SDK's `NetworkSetup`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfgRemoveNotifier")] pub fn OTCfgRemoveNotifier(dbRef: CfgDatabaseRef, theClass: CfgEntityClass, theType: CfgEntityType) -> OSStatus;
}

/// `NMInstall` (trap `0xA05E`), from the SDK's `NotifyMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NMInstall(nmptr: NMRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NMInstall")] fn NMInstall(nmptr: NMRecPtr) -> u32; }
    let __r = NMInstall(nmptr);
    __r as OSErr
}
/// `NMInstall` (trap `0xA05E`), from the SDK's `NotifyMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NMInstall(nmptr: NMRecPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA05E",
        inout("a0") nmptr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `NMRemove` (trap `0xA05F`), from the SDK's `NotifyMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NMRemove(nmptr: NMRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NMRemove")] fn NMRemove(nmptr: NMRecPtr) -> u32; }
    let __r = NMRemove(nmptr);
    __r as OSErr
}
/// `NMRemove` (trap `0xA05F`), from the SDK's `NotifyMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NMRemove(nmptr: NMRecPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA05F",
        inout("a0") nmptr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSALoad`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSALoad")] pub fn OSALoad(scriptingComponent: ComponentInstance, scriptData: *const AEDesc, modeFlags: i32, resultingScriptID: *mut OSAID) -> OSAError;
}
/// `OSALoad`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSALoad(scriptingComponent: ComponentInstance, scriptData: *const AEDesc, modeFlags: i32, resultingScriptID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptData as usize as u32,
        a2 = in(reg) modeFlags as u32,
        a3 = in(reg) resultingScriptID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAStore`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAStore")] pub fn OSAStore(scriptingComponent: ComponentInstance, scriptID: OSAID, desiredType: DescType, modeFlags: i32, resultingScriptData: *mut AEDesc) -> OSAError;
}
/// `OSAStore`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAStore(scriptingComponent: ComponentInstance, scriptID: OSAID, desiredType: DescType, modeFlags: i32, resultingScriptData: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptID as u32,
        a2 = in(reg) desiredType as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) resultingScriptData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAExecute`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAExecute")] pub fn OSAExecute(scriptingComponent: ComponentInstance, compiledScriptID: OSAID, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError;
}
/// `OSAExecute`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAExecute(scriptingComponent: ComponentInstance, compiledScriptID: OSAID, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) compiledScriptID as u32,
        a2 = in(reg) contextID as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) resultingScriptValueID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSADisplay`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSADisplay")] pub fn OSADisplay(scriptingComponent: ComponentInstance, scriptValueID: OSAID, desiredType: DescType, modeFlags: i32, resultingText: *mut AEDesc) -> OSAError;
}
/// `OSADisplay`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSADisplay(scriptingComponent: ComponentInstance, scriptValueID: OSAID, desiredType: DescType, modeFlags: i32, resultingText: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptValueID as u32,
        a2 = in(reg) desiredType as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) resultingText as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAScriptError`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAScriptError")] pub fn OSAScriptError(scriptingComponent: ComponentInstance, selector: OSType, desiredType: DescType, resultingErrorDescription: *mut AEDesc) -> OSAError;
}
/// `OSAScriptError`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAScriptError(scriptingComponent: ComponentInstance, selector: OSType, desiredType: DescType, resultingErrorDescription: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) desiredType as u32,
        a3 = in(reg) resultingErrorDescription as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSADispose`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSADispose")] pub fn OSADispose(scriptingComponent: ComponentInstance, scriptID: OSAID) -> OSAError;
}
/// `OSADispose`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSADispose(scriptingComponent: ComponentInstance, scriptID: OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetScriptInfo`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetScriptInfo")] pub fn OSASetScriptInfo(scriptingComponent: ComponentInstance, scriptID: OSAID, selector: OSType, value: i32) -> OSAError;
}
/// `OSASetScriptInfo`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetScriptInfo(scriptingComponent: ComponentInstance, scriptID: OSAID, selector: OSType, value: i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptID as u32,
        a2 = in(reg) selector as u32,
        a3 = in(reg) value as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetScriptInfo`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetScriptInfo")] pub fn OSAGetScriptInfo(scriptingComponent: ComponentInstance, scriptID: OSAID, selector: OSType, result: *mut i32) -> OSAError;
}
/// `OSAGetScriptInfo`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetScriptInfo(scriptingComponent: ComponentInstance, scriptID: OSAID, selector: OSType, result: *mut i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0008, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptID as u32,
        a2 = in(reg) selector as u32,
        a3 = in(reg) result as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetActiveProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetActiveProc")] pub fn OSASetActiveProc(scriptingComponent: ComponentInstance, activeProc: OSAActiveUPP, refCon: i32) -> OSAError;
}
/// `OSASetActiveProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetActiveProc(scriptingComponent: ComponentInstance, activeProc: OSAActiveUPP, refCon: i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0009, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) activeProc as usize as u32,
        a2 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetActiveProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetActiveProc")] pub fn OSAGetActiveProc(scriptingComponent: ComponentInstance, activeProc: *mut OSAActiveUPP, refCon: *mut i32) -> OSAError;
}
/// `OSAGetActiveProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetActiveProc(scriptingComponent: ComponentInstance, activeProc: *mut OSAActiveUPP, refCon: *mut i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x000A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) activeProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAScriptingComponentName`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAScriptingComponentName")] pub fn OSAScriptingComponentName(scriptingComponent: ComponentInstance, resultingScriptingComponentName: *mut AEDesc) -> OSAError;
}
/// `OSAScriptingComponentName`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAScriptingComponentName(scriptingComponent: ComponentInstance, resultingScriptingComponentName: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resultingScriptingComponentName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSACompile`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSACompile")] pub fn OSACompile(scriptingComponent: ComponentInstance, sourceData: *const AEDesc, modeFlags: i32, previousAndResultingScriptID: *mut OSAID) -> OSAError;
}
/// `OSACompile`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSACompile(scriptingComponent: ComponentInstance, sourceData: *const AEDesc, modeFlags: i32, previousAndResultingScriptID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0103, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) sourceData as usize as u32,
        a2 = in(reg) modeFlags as u32,
        a3 = in(reg) previousAndResultingScriptID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSACopyID`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSACopyID")] pub fn OSACopyID(scriptingComponent: ComponentInstance, fromID: OSAID, toID: *mut OSAID) -> OSAError;
}
/// `OSACopyID`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSACopyID(scriptingComponent: ComponentInstance, fromID: OSAID, toID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0104, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) fromID as u32,
        a2 = in(reg) toID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetSource`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetSource")] pub fn OSAGetSource(scriptingComponent: ComponentInstance, scriptID: OSAID, desiredType: DescType, resultingSourceData: *mut AEDesc) -> OSAError;
}
/// `OSAGetSource`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetSource(scriptingComponent: ComponentInstance, scriptID: OSAID, desiredType: DescType, resultingSourceData: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0201, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptID as u32,
        a2 = in(reg) desiredType as u32,
        a3 = in(reg) resultingSourceData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSACoerceFromDesc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSACoerceFromDesc")] pub fn OSACoerceFromDesc(scriptingComponent: ComponentInstance, scriptData: *const AEDesc, modeFlags: i32, resultingScriptID: *mut OSAID) -> OSAError;
}
/// `OSACoerceFromDesc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSACoerceFromDesc(scriptingComponent: ComponentInstance, scriptData: *const AEDesc, modeFlags: i32, resultingScriptID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0301, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptData as usize as u32,
        a2 = in(reg) modeFlags as u32,
        a3 = in(reg) resultingScriptID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSACoerceToDesc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSACoerceToDesc")] pub fn OSACoerceToDesc(scriptingComponent: ComponentInstance, scriptID: OSAID, desiredType: DescType, modeFlags: i32, result: *mut AEDesc) -> OSAError;
}
/// `OSACoerceToDesc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSACoerceToDesc(scriptingComponent: ComponentInstance, scriptID: OSAID, desiredType: DescType, modeFlags: i32, result: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0302, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptID as u32,
        a2 = in(reg) desiredType as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) result as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetSendProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetSendProc")] pub fn OSASetSendProc(scriptingComponent: ComponentInstance, sendProc: OSASendUPP, refCon: i32) -> OSAError;
}
/// `OSASetSendProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetSendProc(scriptingComponent: ComponentInstance, sendProc: OSASendUPP, refCon: i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0401, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) sendProc as usize as u32,
        a2 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetSendProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetSendProc")] pub fn OSAGetSendProc(scriptingComponent: ComponentInstance, sendProc: *mut OSASendUPP, refCon: *mut i32) -> OSAError;
}
/// `OSAGetSendProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetSendProc(scriptingComponent: ComponentInstance, sendProc: *mut OSASendUPP, refCon: *mut i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0402, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) sendProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetCreateProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetCreateProc")] pub fn OSASetCreateProc(scriptingComponent: ComponentInstance, createProc: OSACreateAppleEventUPP, refCon: i32) -> OSAError;
}
/// `OSASetCreateProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetCreateProc(scriptingComponent: ComponentInstance, createProc: OSACreateAppleEventUPP, refCon: i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0403, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) createProc as usize as u32,
        a2 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetCreateProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetCreateProc")] pub fn OSAGetCreateProc(scriptingComponent: ComponentInstance, createProc: *mut OSACreateAppleEventUPP, refCon: *mut i32) -> OSAError;
}
/// `OSAGetCreateProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetCreateProc(scriptingComponent: ComponentInstance, createProc: *mut OSACreateAppleEventUPP, refCon: *mut i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0404, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) createProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetDefaultTarget`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetDefaultTarget")] pub fn OSASetDefaultTarget(scriptingComponent: ComponentInstance, target: *const AEAddressDesc) -> OSAError;
}
/// `OSASetDefaultTarget`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetDefaultTarget(scriptingComponent: ComponentInstance, target: *const AEAddressDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0405, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) target as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAStartRecording`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAStartRecording")] pub fn OSAStartRecording(scriptingComponent: ComponentInstance, compiledScriptToModifyID: *mut OSAID) -> OSAError;
}
/// `OSAStartRecording`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAStartRecording(scriptingComponent: ComponentInstance, compiledScriptToModifyID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0501, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) compiledScriptToModifyID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAStopRecording`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAStopRecording")] pub fn OSAStopRecording(scriptingComponent: ComponentInstance, compiledScriptID: OSAID) -> OSAError;
}
/// `OSAStopRecording`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAStopRecording(scriptingComponent: ComponentInstance, compiledScriptID: OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0502, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) compiledScriptID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSALoadExecute`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSALoadExecute")] pub fn OSALoadExecute(scriptingComponent: ComponentInstance, scriptData: *const AEDesc, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError;
}
/// `OSALoadExecute`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSALoadExecute(scriptingComponent: ComponentInstance, scriptData: *const AEDesc, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0601, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) scriptData as usize as u32,
        a2 = in(reg) contextID as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) resultingScriptValueID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSACompileExecute`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSACompileExecute")] pub fn OSACompileExecute(scriptingComponent: ComponentInstance, sourceData: *const AEDesc, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError;
}
/// `OSACompileExecute`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSACompileExecute(scriptingComponent: ComponentInstance, sourceData: *const AEDesc, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0602, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) sourceData as usize as u32,
        a2 = in(reg) contextID as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) resultingScriptValueID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSADoScript`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSADoScript")] pub fn OSADoScript(scriptingComponent: ComponentInstance, sourceData: *const AEDesc, contextID: OSAID, desiredType: DescType, modeFlags: i32, resultingText: *mut AEDesc) -> OSAError;
}
/// `OSADoScript`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSADoScript(scriptingComponent: ComponentInstance, sourceData: *const AEDesc, contextID: OSAID, desiredType: DescType, modeFlags: i32, resultingText: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0603, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) sourceData as usize as u32,
        a2 = in(reg) contextID as u32,
        a3 = in(reg) desiredType as u32,
        a4 = in(reg) modeFlags as u32,
        a5 = in(reg) resultingText as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetCurrentDialect`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetCurrentDialect")] pub fn OSASetCurrentDialect(scriptingComponent: ComponentInstance, dialectCode: i16) -> OSAError;
}
/// `OSASetCurrentDialect`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetCurrentDialect(scriptingComponent: ComponentInstance, dialectCode: i16) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0701, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) dialectCode as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetCurrentDialect`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetCurrentDialect")] pub fn OSAGetCurrentDialect(scriptingComponent: ComponentInstance, resultingDialectCode: *mut i16) -> OSAError;
}
/// `OSAGetCurrentDialect`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetCurrentDialect(scriptingComponent: ComponentInstance, resultingDialectCode: *mut i16) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0702, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resultingDialectCode as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAAvailableDialects`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAAvailableDialects")] pub fn OSAAvailableDialects(scriptingComponent: ComponentInstance, resultingDialectInfoList: *mut AEDesc) -> OSAError;
}
/// `OSAAvailableDialects`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAAvailableDialects(scriptingComponent: ComponentInstance, resultingDialectInfoList: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0703, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resultingDialectInfoList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetDialectInfo`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetDialectInfo")] pub fn OSAGetDialectInfo(scriptingComponent: ComponentInstance, dialectCode: i16, selector: OSType, resultingDialectInfo: *mut AEDesc) -> OSAError;
}
/// `OSAGetDialectInfo`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetDialectInfo(scriptingComponent: ComponentInstance, dialectCode: i16, selector: OSType, resultingDialectInfo: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0704, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) dialectCode as u16,
        a2 = in(reg) selector as u32,
        a3 = in(reg) resultingDialectInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAAvailableDialectCodeList`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAAvailableDialectCodeList")] pub fn OSAAvailableDialectCodeList(scriptingComponent: ComponentInstance, resultingDialectCodeList: *mut AEDesc) -> OSAError;
}
/// `OSAAvailableDialectCodeList`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAAvailableDialectCodeList(scriptingComponent: ComponentInstance, resultingDialectCodeList: *mut AEDesc) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0705, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resultingDialectCodeList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetResumeDispatchProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetResumeDispatchProc")] pub fn OSASetResumeDispatchProc(scriptingComponent: ComponentInstance, resumeDispatchProc: AEEventHandlerUPP, refCon: i32) -> OSAError;
}
/// `OSASetResumeDispatchProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetResumeDispatchProc(scriptingComponent: ComponentInstance, resumeDispatchProc: AEEventHandlerUPP, refCon: i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0801, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resumeDispatchProc as usize as u32,
        a2 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetResumeDispatchProc`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetResumeDispatchProc")] pub fn OSAGetResumeDispatchProc(scriptingComponent: ComponentInstance, resumeDispatchProc: *mut AEEventHandlerUPP, refCon: *mut i32) -> OSAError;
}
/// `OSAGetResumeDispatchProc`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetResumeDispatchProc(scriptingComponent: ComponentInstance, resumeDispatchProc: *mut AEEventHandlerUPP, refCon: *mut i32) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0802, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resumeDispatchProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAExecuteEvent`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAExecuteEvent")] pub fn OSAExecuteEvent(scriptingComponent: ComponentInstance, theAppleEvent: *const AppleEvent, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError;
}
/// `OSAExecuteEvent`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAExecuteEvent(scriptingComponent: ComponentInstance, theAppleEvent: *const AppleEvent, contextID: OSAID, modeFlags: i32, resultingScriptValueID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0803, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) theAppleEvent as usize as u32,
        a2 = in(reg) contextID as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) resultingScriptValueID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSADoEvent`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSADoEvent")] pub fn OSADoEvent(scriptingComponent: ComponentInstance, theAppleEvent: *const AppleEvent, contextID: OSAID, modeFlags: i32, reply: *mut AppleEvent) -> OSAError;
}
/// `OSADoEvent`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSADoEvent(scriptingComponent: ComponentInstance, theAppleEvent: *const AppleEvent, contextID: OSAID, modeFlags: i32, reply: *mut AppleEvent) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0804, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) theAppleEvent as usize as u32,
        a2 = in(reg) contextID as u32,
        a3 = in(reg) modeFlags as u32,
        a4 = in(reg) reply as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAMakeContext`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAMakeContext")] pub fn OSAMakeContext(scriptingComponent: ComponentInstance, contextName: *const AEDesc, parentContext: OSAID, resultingContextID: *mut OSAID) -> OSAError;
}
/// `OSAMakeContext`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAMakeContext(scriptingComponent: ComponentInstance, contextName: *const AEDesc, parentContext: OSAID, resultingContextID: *mut OSAID) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0805, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) contextName as usize as u32,
        a2 = in(reg) parentContext as u32,
        a3 = in(reg) resultingContextID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

/// `OSAGetStorageType`, from the SDK's `OSA`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OSAGetStorageType(scriptData: Handle, dscType: *mut DescType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetStorageType")] fn OSAGetStorageType(scriptData: Handle, dscType: *mut DescType) -> u32; }
    let __r = OSAGetStorageType(scriptData, dscType);
    __r as OSErr
}

/// `OSAAddStorageType`, from the SDK's `OSA`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OSAAddStorageType(scriptData: Handle, dscType: DescType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAAddStorageType")] fn OSAAddStorageType(scriptData: Handle, dscType: DescType) -> u32; }
    let __r = OSAAddStorageType(scriptData, dscType);
    __r as OSErr
}

/// `OSARemoveStorageType`, from the SDK's `OSA`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OSARemoveStorageType(scriptData: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSARemoveStorageType")] fn OSARemoveStorageType(scriptData: Handle) -> u32; }
    let __r = OSARemoveStorageType(scriptData);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASInit`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASInit")] pub fn ASInit(scriptingComponent: ComponentInstance, modeFlags: i32, minStackSize: i32, preferredStackSize: i32, maxStackSize: i32, minHeapSize: i32, preferredHeapSize: i32, maxHeapSize: i32) -> OSAError;
}
/// `ASInit`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ASInit(scriptingComponent: ComponentInstance, modeFlags: i32, minStackSize: i32, preferredStackSize: i32, maxStackSize: i32, minHeapSize: i32, preferredHeapSize: i32, maxHeapSize: i32) -> OSAError {
    let __a: [u32; 8] = [scriptingComponent as usize as u32, modeFlags as u32, minStackSize as u32, preferredStackSize as u32, maxStackSize as u32, minHeapSize as u32, preferredHeapSize as u32, maxHeapSize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x2F3C, 0x001C, 0x1001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASSetSourceStyles`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASSetSourceStyles")] pub fn ASSetSourceStyles(scriptingComponent: ComponentInstance, sourceStyles: STHandle) -> OSAError;
}
/// `ASSetSourceStyles`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ASSetSourceStyles(scriptingComponent: ComponentInstance, sourceStyles: STHandle) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x1002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) sourceStyles as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASGetSourceStyles`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASGetSourceStyles")] pub fn ASGetSourceStyles(scriptingComponent: ComponentInstance, resultingSourceStyles: *mut STHandle) -> OSAError;
}
/// `ASGetSourceStyles`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ASGetSourceStyles(scriptingComponent: ComponentInstance, resultingSourceStyles: *mut STHandle) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x1003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) resultingSourceStyles as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASGetSourceStyleNames`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASGetSourceStyleNames")] pub fn ASGetSourceStyleNames(scriptingComponent: ComponentInstance, modeFlags: i32, resultingSourceStyleNamesList: *mut AEDescList) -> OSAError;
}
/// `ASGetSourceStyleNames`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ASGetSourceStyleNames(scriptingComponent: ComponentInstance, modeFlags: i32, resultingSourceStyleNamesList: *mut AEDescList) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x1004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) scriptingComponent as usize as u32,
        a1 = in(reg) modeFlags as u32,
        a2 = in(reg) resultingSourceStyleNamesList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetDefaultScriptingComponent`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetDefaultScriptingComponent")] pub fn OSAGetDefaultScriptingComponent(genericScriptingComponent: ComponentInstance, scriptingSubType: *mut ScriptingComponentSelector) -> OSAError;
}
/// `OSAGetDefaultScriptingComponent`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetDefaultScriptingComponent(genericScriptingComponent: ComponentInstance, scriptingSubType: *mut ScriptingComponentSelector) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x1001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) genericScriptingComponent as usize as u32,
        a1 = in(reg) scriptingSubType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetDefaultScriptingComponent`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetDefaultScriptingComponent")] pub fn OSASetDefaultScriptingComponent(genericScriptingComponent: ComponentInstance, scriptingSubType: ScriptingComponentSelector) -> OSAError;
}
/// `OSASetDefaultScriptingComponent`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSASetDefaultScriptingComponent(genericScriptingComponent: ComponentInstance, scriptingSubType: ScriptingComponentSelector) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x1002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) genericScriptingComponent as usize as u32,
        a1 = in(reg) scriptingSubType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetScriptingComponent`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetScriptingComponent")] pub fn OSAGetScriptingComponent(genericScriptingComponent: ComponentInstance, scriptingSubType: ScriptingComponentSelector, scriptingInstance: *mut ComponentInstance) -> OSAError;
}
/// `OSAGetScriptingComponent`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetScriptingComponent(genericScriptingComponent: ComponentInstance, scriptingSubType: ScriptingComponentSelector, scriptingInstance: *mut ComponentInstance) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x1003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) genericScriptingComponent as usize as u32,
        a1 = in(reg) scriptingSubType as u32,
        a2 = in(reg) scriptingInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetScriptingComponentFromStored`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetScriptingComponentFromStored")] pub fn OSAGetScriptingComponentFromStored(genericScriptingComponent: ComponentInstance, scriptData: *const AEDesc, scriptingSubType: *mut ScriptingComponentSelector) -> OSAError;
}
/// `OSAGetScriptingComponentFromStored`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGetScriptingComponentFromStored(genericScriptingComponent: ComponentInstance, scriptData: *const AEDesc, scriptingSubType: *mut ScriptingComponentSelector) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x1004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) genericScriptingComponent as usize as u32,
        a1 = in(reg) scriptData as usize as u32,
        a2 = in(reg) scriptingSubType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGenericToRealID`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGenericToRealID")] pub fn OSAGenericToRealID(genericScriptingComponent: ComponentInstance, theScriptID: *mut OSAID, theExactComponent: *mut ComponentInstance) -> OSAError;
}
/// `OSAGenericToRealID`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSAGenericToRealID(genericScriptingComponent: ComponentInstance, theScriptID: *mut OSAID, theExactComponent: *mut ComponentInstance) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x1005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) genericScriptingComponent as usize as u32,
        a1 = in(reg) theScriptID as usize as u32,
        a2 = in(reg) theExactComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSARealToGenericID`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSARealToGenericID")] pub fn OSARealToGenericID(genericScriptingComponent: ComponentInstance, theScriptID: *mut OSAID, theExactComponent: ComponentInstance) -> OSAError;
}
/// `OSARealToGenericID`, from the SDK's `OSA`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSARealToGenericID(genericScriptingComponent: ComponentInstance, theScriptID: *mut OSAID, theExactComponent: ComponentInstance) -> OSAError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x1006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) genericScriptingComponent as usize as u32,
        a1 = in(reg) theScriptID as usize as u32,
        a2 = in(reg) theExactComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSAError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASGetAppTerminology`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASGetAppTerminology")] pub fn ASGetAppTerminology(scriptingComponent: ComponentInstance, fileSpec: *mut FSSpec, terminologID: SInt16, didLaunch: *mut Boolean, terminologyList: *mut AEDesc) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASGetHandler`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASGetHandler")] pub fn ASGetHandler(scriptingComponent: ComponentInstance, contextID: OSAID, handlerName: *const AEDesc, resultingCompiledScriptID: *mut OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASGetProperty`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASGetProperty")] pub fn ASGetProperty(scriptingComponent: ComponentInstance, contextID: OSAID, variableName: *const AEDesc, resultingScriptValueID: *mut OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASSetHandler`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASSetHandler")] pub fn ASSetHandler(scriptingComponent: ComponentInstance, contextID: OSAID, handlerName: *const AEDesc, compiledScriptID: OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ASSetProperty`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASSetProperty")] pub fn ASSetProperty(scriptingComponent: ComponentInstance, contextID: OSAID, variableName: *const AEDesc, scriptValueID: OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSACopyScript`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSACopyScript")] pub fn OSACopyScript(scriptingComponent: ComponentInstance, fromID: OSAID, toID: *mut OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetAppTerminology`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetAppTerminology")] pub fn OSAGetAppTerminology(scriptingComponent: ComponentInstance, modeFlags: SInt32, fileSpec: *mut FSSpec, terminologyID: SInt16, didLaunch: *mut Boolean, terminologyList: *mut AEDesc) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetHandler`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetHandler")] pub fn OSAGetHandler(scriptingComponent: ComponentInstance, modeFlags: SInt32, contextID: OSAID, handlerName: *const AEDesc, resultingCompiledScriptID: *mut OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetHandlerNames`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetHandlerNames")] pub fn OSAGetHandlerNames(scriptingComponent: ComponentInstance, modeFlags: SInt32, contextID: OSAID, resultingHandlerNames: *mut AEDescList) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetProperty`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetProperty")] pub fn OSAGetProperty(scriptingComponent: ComponentInstance, modeFlags: SInt32, contextID: OSAID, variableName: *const AEDesc, resultingScriptValueID: *mut OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetPropertyNames`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetPropertyNames")] pub fn OSAGetPropertyNames(scriptingComponent: ComponentInstance, modeFlags: SInt32, contextID: OSAID, resultingPropertyNames: *mut AEDescList) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSAGetSysTerminology`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSAGetSysTerminology")] pub fn OSAGetSysTerminology(scriptingComponent: ComponentInstance, modeFlags: SInt32, terminologyID: SInt16, terminologyList: *mut AEDesc) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetHandler`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetHandler")] pub fn OSASetHandler(scriptingComponent: ComponentInstance, modeFlags: SInt32, contextID: OSAID, handlerName: *const AEDesc, compiledScriptID: OSAID) -> OSAError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OSASetProperty`, from the SDK's `OSA`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSASetProperty")] pub fn OSASetProperty(scriptingComponent: ComponentInstance, modeFlags: SInt32, contextID: OSAID, variableName: *const AEDesc, scriptValueID: OSAID) -> OSAError;
}

/// `PPostEvent`, from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPostEvent(evcode: INTEGER, evmsg: LONGINT, qelp: *mut EvQElPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPostEvent")] fn PPostEvent(evcode: INTEGER, evmsg: LONGINT, qelp: *mut EvQElPtr) -> u32; }
    let __r = PPostEvent(evcode, evmsg, qelp);
    __r as OSErr
}
/// `PPostEvent`, from the SDK's `OSEvent`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PPostEvent(evcode: INTEGER, evmsg: LONGINT, qelp: *mut EvQElPtr) -> OSErr {
    extern "C" { fn __mtb_PPostEvent(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_PPostEvent(evcode as i32 as u32, evmsg as u32, qelp as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlushEvents`, from the SDK's `OSEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushEvents")] pub fn FlushEvents(evmask: INTEGER, stopmask: INTEGER);
}
/// `FlushEvents`, from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushEvents(evmask: INTEGER, stopmask: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x201F, 0xA032",
        a0 = in(reg) evmask as u16,
        a1 = in(reg) stopmask as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetOSEvent`, from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetOSEvent(evmask: INTEGER, eventp: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetOSEvent")] fn GetOSEvent(evmask: INTEGER, eventp: *mut EventRecord) -> u32; }
    let __r = GetOSEvent(evmask, eventp);
    __r as Boolean
}
/// `GetOSEvent`, from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetOSEvent(evmask: INTEGER, eventp: *mut EventRecord) -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA031, 0x5240",
        inout("a0") eventp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") evmask as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `OSEventAvail`, from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OSEventAvail(evmask: INTEGER, eventp: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OSEventAvail")] fn OSEventAvail(evmask: INTEGER, eventp: *mut EventRecord) -> u32; }
    let __r = OSEventAvail(evmask, eventp);
    __r as Boolean
}
/// `OSEventAvail`, from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OSEventAvail(evmask: INTEGER, eventp: *mut EventRecord) -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA030, 0x5240",
        inout("a0") eventp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") evmask as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetEventMask`, from the SDK's `OSEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetEventMask")] pub fn SetEventMask(evmask: INTEGER);
}
/// `SetEventMask`, from the SDK's `OSEvent`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetEventMask(evmask: INTEGER) {
    extern "C" { fn __mtb_SetEventMask(_a0: u32); }
    __mtb_SetEventMask(evmask as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetEvQHdr`, from the SDK's `OSEvent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetEvQHdr")] pub fn GetEvQHdr() -> QHdrPtr;
}
/// `GetEvQHdr`, from the SDK's `OSEvent`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetEvQHdr() -> QHdrPtr {
    extern "C" { fn __mtb_GetEvQHdr() -> u32; }
    let __r = __mtb_GetEvQHdr();
    __r as usize as QHdrPtr
}

/// `AcceptHighLevelEvent`, from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AcceptHighLevelEvent(sender_id_return: *mut TargetID, refcon_return: *mut i32, msg_buf: Ptr, msg_length_return: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AcceptHighLevelEvent")] fn AcceptHighLevelEvent(sender_id_return: *mut TargetID, refcon_return: *mut i32, msg_buf: Ptr, msg_length_return: *mut i32) -> u32; }
    let __r = AcceptHighLevelEvent(sender_id_return, refcon_return, msg_buf, msg_length_return);
    __r as OSErr
}
/// `AcceptHighLevelEvent`, from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AcceptHighLevelEvent(sender_id_return: *mut TargetID, refcon_return: *mut i32, msg_buf: Ptr, msg_length_return: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0033, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sender_id_return as usize as u32,
        a1 = in(reg) refcon_return as usize as u32,
        a2 = in(reg) msg_buf as usize as u32,
        a3 = in(reg) msg_length_return as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSpecificHighLevelEvent`, from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSpecificHighLevelEvent(fn_: GetSpecificFilterUPP, data: Ptr, err_return: *mut OSErr) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSpecificHighLevelEvent")] fn GetSpecificHighLevelEvent(fn_: GetSpecificFilterUPP, data: Ptr, err_return: *mut OSErr) -> u32; }
    let __r = GetSpecificHighLevelEvent(fn_, data, err_return);
    __r as Boolean
}
/// `GetSpecificHighLevelEvent`, from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSpecificHighLevelEvent(fn_: GetSpecificFilterUPP, data: Ptr, err_return: *mut OSErr) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0045, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fn_ as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) err_return as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PostHighLevelEvent`, from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PostHighLevelEvent(evt: *mut EventRecord, receiver_id: Ptr, refcon: i32, msg_buf: Ptr, msg_length: i32, post_options: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PostHighLevelEvent")] fn PostHighLevelEvent(evt: *mut EventRecord, receiver_id: Ptr, refcon: i32, msg_buf: Ptr, msg_length: i32, post_options: i32) -> u32; }
    let __r = PostHighLevelEvent(evt, receiver_id, refcon, msg_buf, msg_length, post_options);
    __r as OSErr
}
/// `PostHighLevelEvent`, from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PostHighLevelEvent(evt: *mut EventRecord, receiver_id: Ptr, refcon: i32, msg_buf: Ptr, msg_length: i32, post_options: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x3F3C, 0x0034, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) receiver_id as usize as u32,
        a2 = in(reg) refcon as u32,
        a3 = in(reg) msg_buf as usize as u32,
        a4 = in(reg) msg_length as u32,
        a5 = in(reg) post_options as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PostEvent` (trap `0xA02F`), from the SDK's `OSEvent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PostEvent(eventNum: INTEGER, eventMsg: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PostEvent")] fn PostEvent(eventNum: INTEGER, eventMsg: u32) -> u32; }
    let __r = PostEvent(eventNum, eventMsg);
    __r as OSErr
}
/// `PostEvent` (trap `0xA02F`), from the SDK's `OSEvent`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PostEvent(eventNum: INTEGER, eventMsg: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA02F",
        inout("a0") eventNum as i32 as u32 => _,
        lateout("a1") _,
        inout("d0") eventMsg as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `HandToHand` (trap `0xA9E1`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HandToHand(h: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandToHand")] fn HandToHand(h: *mut Handle) -> u32; }
    let __r = HandToHand(h);
    __r as OSErr
}
/// `HandToHand` (trap `0xA9E1`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HandToHand(h: *mut Handle) -> OSErr {
    let __i_h: u32 = *(h as *const u32) as u32;
    let __r: u32;
    let __o_h: u32;
    ::core::arch::asm!(
        ".short 0xA9E1",
        inout("a0") __i_h => __o_h,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !h.is_null() { *(h as *mut u32) = __o_h as u32; }
    (__r as u16) as OSErr
}

/// `PtrToHand` (trap `0xA9E3`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtrToHand(p: *const c_void, h: *mut Handle, s: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtrToHand")] fn PtrToHand(p: *const c_void, h: *mut Handle, s: LONGINT) -> u32; }
    let __r = PtrToHand(p, h, s);
    __r as OSErr
}
/// `PtrToHand` (trap `0xA9E3`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtrToHand(p: *const c_void, h: *mut Handle, s: LONGINT) -> OSErr {
    let __r: u32;
    let __o_h: u32;
    ::core::arch::asm!(
        ".short 0xA9E3",
        inout("a0") p as usize as u32 => __o_h,
        lateout("a1") _,
        inout("d0") s as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !h.is_null() { *(h as *mut u32) = __o_h as u32; }
    (__r as u16) as OSErr
}

/// `PtrToXHand` (trap `0xA9E2`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtrToXHand(p: *const c_void, h: Handle, s: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtrToXHand")] fn PtrToXHand(p: *const c_void, h: Handle, s: LONGINT) -> u32; }
    let __r = PtrToXHand(p, h, s);
    __r as OSErr
}
/// `PtrToXHand` (trap `0xA9E2`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtrToXHand(p: *const c_void, h: Handle, s: LONGINT) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA9E2",
        inout("a0") p as usize as u32 => _,
        inout("a1") h as usize as u32 => _,
        inout("d0") s as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `HandAndHand` (trap `0xA9E4`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HandAndHand(h1: Handle, h2: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandAndHand")] fn HandAndHand(h1: Handle, h2: Handle) -> u32; }
    let __r = HandAndHand(h1, h2);
    __r as OSErr
}
/// `HandAndHand` (trap `0xA9E4`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HandAndHand(h1: Handle, h2: Handle) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA9E4",
        inout("a0") h1 as usize as u32 => _,
        inout("a1") h2 as usize as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PtrAndHand` (trap `0xA9EF`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtrAndHand(p: *const c_void, h: Handle, s1: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtrAndHand")] fn PtrAndHand(p: *const c_void, h: Handle, s1: LONGINT) -> u32; }
    let __r = PtrAndHand(p, h, s1);
    __r as OSErr
}
/// `PtrAndHand` (trap `0xA9EF`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtrAndHand(p: *const c_void, h: Handle, s1: LONGINT) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA9EF",
        inout("a0") p as usize as u32 => _,
        inout("a1") h as usize as u32 => _,
        inout("d0") s1 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `RelString`, from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RelString(s1: ConstStringPtr, s2: ConstStringPtr, casesig: Boolean, diacsig: Boolean) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RelString")] fn RelString(s1: ConstStringPtr, s2: ConstStringPtr, casesig: Boolean, diacsig: Boolean) -> u32; }
    let __r = RelString(s1, s2, casesig, diacsig);
    __r as INTEGER
}
/// `RelString`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn RelString(s1: ConstStringPtr, s2: ConstStringPtr, casesig: Boolean, diacsig: Boolean) -> INTEGER {
    extern "C" { fn __mtb_RelString(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_RelString(s1 as usize as u32, s2 as usize as u32, casesig as u32, diacsig as u32);
    (__r as u16) as INTEGER
}

/// `EqualString`, from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EqualString(s1: ConstStringPtr, s2: ConstStringPtr, casesig: Boolean, diacsig: Boolean) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EqualString")] fn EqualString(s1: ConstStringPtr, s2: ConstStringPtr, casesig: Boolean, diacsig: Boolean) -> u32; }
    let __r = EqualString(s1, s2, casesig, diacsig);
    __r as Boolean
}
/// `EqualString`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn EqualString(s1: ConstStringPtr, s2: ConstStringPtr, casesig: Boolean, diacsig: Boolean) -> Boolean {
    extern "C" { fn __mtb_EqualString(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_EqualString(s1 as usize as u32, s2 as usize as u32, casesig as u32, diacsig as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpperString`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpperString")] pub fn UpperString(s: StringPtr, diac: Boolean);
}
/// `UpperString`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn UpperString(s: StringPtr, diac: Boolean) {
    extern "C" { fn __mtb_UpperString(_a0: u32, _a1: u32); }
    __mtb_UpperString(s as usize as u32, diac as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDateTime`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDateTime")] pub fn GetDateTime(mactimepointer: *mut ULONGINT);
}
/// `GetDateTime`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDateTime(mactimepointer: *mut ULONGINT) {
    *mactimepointer = *(0x20C as *const ULONGINT);
}

/// `ReadDateTime` (trap `0xA039`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReadDateTime(secs: *mut ULONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReadDateTime")] fn ReadDateTime(secs: *mut ULONGINT) -> u32; }
    let __r = ReadDateTime(secs);
    __r as OSErr
}
/// `ReadDateTime` (trap `0xA039`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReadDateTime(secs: *mut ULONGINT) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA039",
        inout("a0") secs as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SetDateTime` (trap `0xA03A`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDateTime(mactime: ULONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDateTime")] fn SetDateTime(mactime: ULONGINT) -> u32; }
    let __r = SetDateTime(mactime);
    __r as OSErr
}
/// `SetDateTime` (trap `0xA03A`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDateTime(mactime: ULONGINT) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA03A",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") mactime as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DateToSeconds` (trap `0xA9C7`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DateToSeconds")] pub fn DateToSeconds(d: *mut DateTimeRec, s: *mut ULONGINT);
}
/// `DateToSeconds` (trap `0xA9C7`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DateToSeconds(d: *mut DateTimeRec, s: *mut ULONGINT) {
    let __o_s: u32;
    ::core::arch::asm!(
        ".short 0xA9C7",
        inout("a0") d as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __o_s,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !s.is_null() { *(s as *mut u32) = __o_s as u32; }
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SecondsToDate` (trap `0xA9C6`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SecondsToDate")] pub fn SecondsToDate(mactime: ULONGINT, d: *mut DateTimeRec);
}
/// `SecondsToDate` (trap `0xA9C6`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SecondsToDate(mactime: ULONGINT, d: *mut DateTimeRec) {
    ::core::arch::asm!(
        ".short 0xA9C6",
        inout("a0") d as usize as u32 => _,
        lateout("a1") _,
        inout("d0") mactime as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTime`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTime")] pub fn GetTime(d: *mut DateTimeRec);
}
/// `GetTime`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetTime(d: *mut DateTimeRec) {
    extern "C" { fn __mtb_GetTime(_a0: u32); }
    __mtb_GetTime(d as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTime`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTime")] pub fn SetTime(d: *mut DateTimeRec);
}
/// `SetTime`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetTime(d: *mut DateTimeRec) {
    extern "C" { fn __mtb_SetTime(_a0: u32); }
    __mtb_SetTime(d as usize as u32);
}

/// `InitUtil` (trap `0xA03F`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitUtil() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitUtil")] fn InitUtil() -> u32; }
    let __r = InitUtil();
    __r as OSErr
}
/// `InitUtil` (trap `0xA03F`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitUtil() -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA03F",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetSysPPtr`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSysPPtr")] pub fn GetSysPPtr() -> SysPPtr;
}
/// `GetSysPPtr`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetSysPPtr() -> SysPPtr {
    extern "C" { fn __mtb_GetSysPPtr() -> u32; }
    let __r = __mtb_GetSysPPtr();
    __r as usize as SysPPtr
}

/// `WriteParam`, from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WriteParam() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WriteParam")] fn WriteParam() -> u32; }
    let __r = WriteParam();
    __r as OSErr
}
/// `WriteParam`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WriteParam() -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x41F8, 0x01F8, 0x70FF, 0xA038",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Enqueue` (trap `0xA96F`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Enqueue")] pub fn Enqueue(e: QElemPtr, h: QHdrPtr);
}
/// `Enqueue` (trap `0xA96F`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Enqueue(e: QElemPtr, h: QHdrPtr) {
    ::core::arch::asm!(
        ".short 0xA96F",
        inout("a0") e as usize as u32 => _,
        inout("a1") h as usize as u32 => _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `Dequeue` (trap `0xA96E`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Dequeue(e: QElemPtr, h: QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Dequeue")] fn Dequeue(e: QElemPtr, h: QHdrPtr) -> u32; }
    let __r = Dequeue(e, h);
    __r as OSErr
}
/// `Dequeue` (trap `0xA96E`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Dequeue(e: QElemPtr, h: QHdrPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA96E",
        inout("a0") e as usize as u32 => _,
        inout("a1") h as usize as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NGetTrapAddress`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NGetTrapAddress")] pub fn NGetTrapAddress(n: u16, ttype: TrapType) -> ProcPtr;
}
/// `NGetTrapAddress`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn NGetTrapAddress(n: u16, ttype: TrapType) -> ProcPtr {
    extern "C" { fn __mtb_NGetTrapAddress(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_NGetTrapAddress(n as u32, ttype as i32 as u32);
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSetTrapAddress`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSetTrapAddress")] pub fn NSetTrapAddress(addr: ProcPtr, n: u16, ttype: TrapType);
}
/// `NSetTrapAddress`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn NSetTrapAddress(addr: ProcPtr, n: u16, ttype: TrapType) {
    extern "C" { fn __mtb_NSetTrapAddress(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_NSetTrapAddress(::core::mem::transmute::<ProcPtr, u32>(addr), n as u32, ttype as i32 as u32);
}

/// `GetTrapAddress` (trap `0xA146`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrapAddress(n: u16) -> ProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA146",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

/// `INVALID_GetTrapAddress` (trap `0xA546`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn INVALID_GetTrapAddress(n: u16) -> ProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA546",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetOSTrapAddress` (trap `0xA346`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetOSTrapAddress")] pub fn GetOSTrapAddress(n: u16) -> ProcPtr;
}
/// `GetOSTrapAddress` (trap `0xA346`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetOSTrapAddress(n: u16) -> ProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA346",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetToolTrapAddress` (trap `0xA746`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetToolTrapAddress")] pub fn GetToolTrapAddress(n: u16) -> ProcPtr;
}
/// `GetToolTrapAddress` (trap `0xA746`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetToolTrapAddress(n: u16) -> ProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA746",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

/// `SetTrapAddress` (trap `0xA047`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrapAddress(addr: ProcPtr, n: u16) {
    ::core::arch::asm!(
        ".short 0xA047",
        inout("a0") ::core::mem::transmute::<ProcPtr, u32>(addr) => _,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `INVALID_SetTrapAddress` (trap `0xA447`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn INVALID_SetTrapAddress(addr: ProcPtr, n: u16) {
    ::core::arch::asm!(
        ".short 0xA447",
        inout("a0") ::core::mem::transmute::<ProcPtr, u32>(addr) => _,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetOSTrapAddress` (trap `0xA247`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetOSTrapAddress")] pub fn SetOSTrapAddress(addr: ProcPtr, n: u16);
}
/// `SetOSTrapAddress` (trap `0xA247`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetOSTrapAddress(addr: ProcPtr, n: u16) {
    ::core::arch::asm!(
        ".short 0xA247",
        inout("a0") ::core::mem::transmute::<ProcPtr, u32>(addr) => _,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetToolTrapAddress` (trap `0xA647`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetToolTrapAddress")] pub fn SetToolTrapAddress(addr: ProcPtr, n: u16);
}
/// `SetToolTrapAddress` (trap `0xA647`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetToolTrapAddress(addr: ProcPtr, n: u16) {
    ::core::arch::asm!(
        ".short 0xA647",
        inout("a0") ::core::mem::transmute::<ProcPtr, u32>(addr) => _,
        lateout("a1") _,
        inout("d0") n as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetToolboxTrapAddress`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetToolboxTrapAddress")] pub fn GetToolboxTrapAddress(n: u16) -> ProcPtr;
}
/// `GetToolboxTrapAddress`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetToolboxTrapAddress(n: u16) -> ProcPtr {
    extern "C" { fn __mtb_GetToolboxTrapAddress(_a0: u32) -> u32; }
    let __r = __mtb_GetToolboxTrapAddress(n as u32);
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetToolboxTrapAddress`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetToolboxTrapAddress")] pub fn SetToolboxTrapAddress(addr: ProcPtr, n: u16);
}
/// `SetToolboxTrapAddress`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetToolboxTrapAddress(addr: ProcPtr, n: u16) {
    extern "C" { fn __mtb_SetToolboxTrapAddress(_a0: u32, _a1: u32); }
    __mtb_SetToolboxTrapAddress(::core::mem::transmute::<ProcPtr, u32>(addr), n as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Delay` (trap `0xA03B`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Delay")] pub fn Delay(n: LONGINT, ftp: *mut LONGINT);
}
/// `Delay` (trap `0xA03B`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Delay(n: LONGINT, ftp: *mut LONGINT) {
    let __o_ftp: u32;
    ::core::arch::asm!(
        ".short 0xA03B",
        inout("a0") n as u32 => _,
        lateout("a1") _,
        lateout("d0") __o_ftp,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !ftp.is_null() { *(ftp as *mut u32) = __o_ftp as u32; }
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysBeep` (trap `0xA9C8`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysBeep")] pub fn SysBeep(i: INTEGER);
}
/// `SysBeep` (trap `0xA9C8`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SysBeep(i: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA9C8",
        a0 = in(reg) i as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `Environs`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Environs(rom: *mut INTEGER, machine: *mut INTEGER) {
    extern "C" { fn __mtb_Environs(_a0: u32, _a1: u32); }
    __mtb_Environs(rom as usize as u32, machine as usize as u32);
}

/// `SysEnvirons` (trap `0xA090`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SysEnvirons(vers: INTEGER, p: SysEnvRecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysEnvirons")] fn SysEnvirons(vers: INTEGER, p: SysEnvRecPtr) -> u32; }
    let __r = SysEnvirons(vers, p);
    __r as OSErr
}
/// `SysEnvirons` (trap `0xA090`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SysEnvirons(vers: INTEGER, p: SysEnvRecPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA090",
        inout("a0") p as usize as u32 => _,
        lateout("a1") _,
        inout("d0") vers as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `Restart`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Restart() {
    extern "C" { fn __mtb_Restart(); }
    __mtb_Restart();
}

/// `SetUpA5`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetUpA5() {
    extern "C" { fn __mtb_SetUpA5(); }
    __mtb_SetUpA5();
}

/// `RestoreA5`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn RestoreA5() {
    extern "C" { fn __mtb_RestoreA5(); }
    __mtb_RestoreA5();
}

/// `GetMMUMode`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetMMUMode() -> Byte {
    extern "C" { fn __mtb_GetMMUMode() -> u32; }
    let __r = __mtb_GetMMUMode();
    (__r as u8) as Byte
}

/// `SwapMMUMode` (trap `0xA05D`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SwapMMUMode(bp: *mut Byte) {
    let __i_bp: u32 = *(bp as *const u8) as u32;
    let __o_bp: u32;
    ::core::arch::asm!(
        ".short 0xA05D",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") __i_bp => __o_bp,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !bp.is_null() { *(bp as *mut u8) = __o_bp as u8; }
}

/// `StripAddress` (trap `0xA055`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StripAddress(p: Ptr) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA055",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") p as usize as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebugStr` (trap `0xABFF`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebugStr")] pub fn DebugStr(p: ConstStringPtr);
}
/// `DebugStr` (trap `0xABFF`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebugStr(p: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xABFF",
        a0 = in(reg) p as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Debugger` (trap `0xA9FF`), from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Debugger")] pub fn Debugger();
}
/// `Debugger` (trap `0xA9FF`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Debugger() {
    ::core::arch::asm!(
        ".short 0xA9FF",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MakeDataExecutable`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeDataExecutable")] pub fn MakeDataExecutable(ptr: *mut c_void, sz: u32);
}

/// `FlushCodeCache` (trap `0xA0BD`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushCodeCache() {
    ::core::arch::asm!(
        ".short 0xA0BD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `HWPriv` (trap `0xA198`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HWPriv(d0: LONGINT, a0: LONGINT) {
    ::core::arch::asm!(
        ".short 0xA198",
        inout("a0") a0 as u32 => _,
        lateout("a1") _,
        inout("d0") d0 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetCurrentA5`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCurrentA5")] pub fn SetCurrentA5() -> LONGINT;
}
/// `SetCurrentA5`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCurrentA5() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x200D, 0x2A78, 0x0904",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetA5`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetA5")] pub fn SetA5(a5: LONGINT) -> LONGINT;
}
/// `SetA5`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetA5(a5: LONGINT) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xC18D",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") a5 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `c2pstrcpy`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_c2pstrcpy")] pub fn c2pstrcpy(dst: *mut Byte, src: *const c_char);
}
/// `c2pstrcpy`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn c2pstrcpy(dst: *mut Byte, src: *const c_char) {
    extern "C" { fn __mtb_c2pstrcpy(_a0: u32, _a1: u32); }
    __mtb_c2pstrcpy(dst as usize as u32, src as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `p2cstrcpy`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_p2cstrcpy")] pub fn p2cstrcpy(dst: *mut c_char, src: ConstStr255Param);
}
/// `p2cstrcpy`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn p2cstrcpy(dst: *mut c_char, src: ConstStr255Param) {
    extern "C" { fn __mtb_p2cstrcpy(_a0: u32, _a1: u32); }
    __mtb_p2cstrcpy(dst as usize as u32, src as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyCStringToPascal`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyCStringToPascal")] pub fn CopyCStringToPascal(src: *const c_char, dst: *mut Byte);
}
/// `CopyCStringToPascal`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CopyCStringToPascal(src: *const c_char, dst: *mut Byte) {
    extern "C" { fn __mtb_CopyCStringToPascal(_a0: u32, _a1: u32); }
    __mtb_CopyCStringToPascal(src as usize as u32, dst as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyPascalStringToC`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyPascalStringToC")] pub fn CopyPascalStringToC(src: ConstStr255Param, dst: *mut c_char);
}
/// `CopyPascalStringToC`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CopyPascalStringToC(src: ConstStr255Param, dst: *mut c_char) {
    extern "C" { fn __mtb_CopyPascalStringToC(_a0: u32, _a1: u32); }
    __mtb_CopyPascalStringToC(src as usize as u32, dst as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReadLocation`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReadLocation")] pub fn ReadLocation(loc: *mut MachineLocation);
}
/// `ReadLocation`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReadLocation(loc: *mut MachineLocation) {
    ::core::arch::asm!(
        ".short 0x203C, 0x000C, 0x00E4, 0xA051",
        inout("a0") loc as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `WriteLocation`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WriteLocation")] pub fn WriteLocation(loc: *const MachineLocation);
}
/// `WriteLocation`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WriteLocation(loc: *const MachineLocation) {
    ::core::arch::asm!(
        ".short 0x203C, 0x000C, 0x00E4, 0xA052",
        inout("a0") loc as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `DTInstall` (trap `0xA082`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DTInstall(dtTaskPtr: DeferredTaskPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DTInstall")] fn DTInstall(dtTaskPtr: DeferredTaskPtr) -> u32; }
    let __r = DTInstall(dtTaskPtr);
    __r as OSErr
}
/// `DTInstall` (trap `0xA082`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DTInstall(dtTaskPtr: DeferredTaskPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA082",
        inout("a0") dtTaskPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DeferUserFn` (trap `0xA08F`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeferUserFn(userFunction: UserFnUPP, argument: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeferUserFn")] fn DeferUserFn(userFunction: UserFnUPP, argument: *mut c_void) -> u32; }
    let __r = DeferUserFn(userFunction, argument);
    __r as OSErr
}
/// `DeferUserFn` (trap `0xA08F`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeferUserFn(userFunction: UserFnUPP, argument: *mut c_void) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08F",
        inout("a0") userFunction as usize as u32 => _,
        lateout("a1") _,
        inout("d0") argument as usize as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysBreak`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysBreak")] pub fn SysBreak();
}
/// `SysBreak`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SysBreak() {
    ::core::arch::asm!(
        ".short 0x303C, 0xFE16, 0xA9C9",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysBreakStr`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysBreakStr")] pub fn SysBreakStr(debuggerMsg: ConstStr255Param);
}
/// `SysBreakStr`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SysBreakStr(debuggerMsg: ConstStr255Param) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0xFE15, 0xA9C9",
        a0 = in(reg) debuggerMsg as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysBreakFunc`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysBreakFunc")] pub fn SysBreakFunc(debuggerMsg: ConstStr255Param);
}
/// `SysBreakFunc`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SysBreakFunc(debuggerMsg: ConstStr255Param) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0xFE14, 0xA9C9",
        a0 = in(reg) debuggerMsg as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `AttachVBL` (trap `0xA071`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AttachVBL(netValue: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AttachVBL")] fn AttachVBL(netValue: INTEGER) -> u32; }
    let __r = AttachVBL(netValue);
    __r as OSErr
}
/// `AttachVBL` (trap `0xA071`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AttachVBL(netValue: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA071",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") netValue as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DoVBLTask` (trap `0xA072`), from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DoVBLTask(netValue: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DoVBLTask")] fn DoVBLTask(netValue: INTEGER) -> u32; }
    let __r = DoVBLTask(netValue);
    __r as OSErr
}
/// `DoVBLTask` (trap `0xA072`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DoVBLTask(netValue: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA072",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") netValue as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `EnterSupervisorMode`, from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EnterSupervisorMode() -> StatusRegisterContents {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnterSupervisorMode")] fn EnterSupervisorMode() -> u32; }
    let __r = EnterSupervisorMode();
    __r as StatusRegisterContents
}
/// `EnterSupervisorMode`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EnterSupervisorMode() -> StatusRegisterContents {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA08D",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as StatusRegisterContents
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Debugger68k`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Debugger68k")] pub fn Debugger68k();
}
/// `Debugger68k`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Debugger68k() {
    extern "C" { fn __mtb_Debugger68k(); }
    __mtb_Debugger68k();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebugStr68k`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebugStr68k")] pub fn DebugStr68k(debuggerMsg: ConstStr255Param);
}
/// `DebugStr68k`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DebugStr68k(debuggerMsg: ConstStr255Param) {
    extern "C" { fn __mtb_DebugStr68k(_a0: u32); }
    __mtb_DebugStr68k(debuggerMsg as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrapVector`, from the SDK's `OSUtil`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrapVector")] pub fn GetTrapVector(trapNumber: u16) -> *mut UniversalProcPtr;
}
/// `GetTrapVector`, from the SDK's `OSUtil`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetTrapVector(trapNumber: u16) -> *mut UniversalProcPtr {
    extern "C" { fn __mtb_GetTrapVector(_a0: u32) -> u32; }
    let __r = __mtb_GetTrapVector(trapNumber as u32);
    __r as usize as *mut UniversalProcPtr
}

/// `Translate24To32` (trap `0xA091`), from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Translate24To32(addr24: *mut c_void) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA091",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") addr24 as usize as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Ptr
}

/// `FlushCodeCacheRange`, from the SDK's `OSUtil`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlushCodeCacheRange(address: *mut c_void, count: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushCodeCacheRange")] fn FlushCodeCacheRange(address: *mut c_void, count: UInt32) -> u32; }
    let __r = FlushCodeCacheRange(address, count);
    __r as OSErr
}
/// `FlushCodeCacheRange`, from the SDK's `OSUtil`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushCodeCacheRange(address: *mut c_void, count: UInt32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7009, 0xA098",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `InitOpenTransport`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn InitOpenTransport() -> OSStatus {
    extern "C" { fn __mtb_InitOpenTransport() -> u32; }
    let __r = __mtb_InitOpenTransport();
    __r as OSStatus
}

/// `InitOpenTransportUtilities`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn InitOpenTransportUtilities() -> OSStatus {
    extern "C" { fn __mtb_InitOpenTransportUtilities() -> u32; }
    let __r = __mtb_InitOpenTransportUtilities();
    __r as OSStatus
}

/// `CloseOpenTransport`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CloseOpenTransport() {
    extern "C" { fn __mtb_CloseOpenTransport(); }
    __mtb_CloseOpenTransport();
}

/// `OTRegisterAsClient`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRegisterAsClient(name: OTClientName, proc: OTNotifyUPP) -> OSStatus {
    extern "C" { fn __mtb_OTRegisterAsClient(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTRegisterAsClient(name as usize as u32, ::core::mem::transmute::<OTNotifyUPP, u32>(proc));
    __r as OSStatus
}

/// `OTUnregisterAsClient`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTUnregisterAsClient() -> OSStatus {
    extern "C" { fn __mtb_OTUnregisterAsClient() -> u32; }
    let __r = __mtb_OTUnregisterAsClient();
    __r as OSStatus
}

/// `OTAllocMem`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAllocMem(size: OTByteCount) -> *mut c_void {
    extern "C" { fn __mtb_OTAllocMem(_a0: u32) -> u32; }
    let __r = __mtb_OTAllocMem(size as u32);
    __r as usize as *mut c_void
}

/// `OTAlloc`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAlloc(ref_: EndpointRef, structType: OTStructType, fields: OTFieldsType, err: *mut OSStatus) -> *mut c_void {
    extern "C" { fn __mtb_OTAlloc(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTAlloc(ref_ as usize as u32, structType as u32, fields as u32, err as usize as u32);
    __r as usize as *mut c_void
}

/// `OTOpenEndpoint`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTOpenEndpoint(config: OTConfigurationRef, oflag: OTOpenFlags, info: *mut TEndpointInfo, err: *mut OSStatus) -> EndpointRef {
    extern "C" { fn __mtb_OTOpenEndpoint(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTOpenEndpoint(config as usize as u32, oflag as u32, info as usize as u32, err as usize as u32);
    __r as usize as EndpointRef
}

/// `OTAsyncOpenEndpoint`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAsyncOpenEndpoint(config: OTConfigurationRef, oflag: OTOpenFlags, info: *mut TEndpointInfo, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus {
    extern "C" { fn __mtb_OTAsyncOpenEndpoint(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_OTAsyncOpenEndpoint(config as usize as u32, oflag as u32, info as usize as u32, ::core::mem::transmute::<OTNotifyUPP, u32>(proc), contextPtr as usize as u32);
    __r as OSStatus
}

/// `OTCloseProvider`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCloseProvider(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTCloseProvider(_a0: u32) -> u32; }
    let __r = __mtb_OTCloseProvider(ref_ as usize as u32);
    __r as OSStatus
}

/// `OTCreateDeferredTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCreateDeferredTask(proc: OTProcessUPP, contextInfo: *mut c_void) -> i32 {
    let _ = (proc, contextInfo, );
    -3201i32 as i32
}

/// `OTCreateSystemTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCreateSystemTask(proc: OTProcessUPP, contextInfo: *mut c_void) -> i32 {
    let _ = (proc, contextInfo, );
    -3201i32 as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetSynchronous`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetSynchronous")] pub fn OTSetSynchronous(ref_: ProviderRef) -> OSStatus;
}
/// `OTSetSynchronous`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSetSynchronous(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTSetSynchronous(_a0: u32) -> u32; }
    let __r = __mtb_OTSetSynchronous(ref_ as usize as u32);
    __r as OSStatus
}
