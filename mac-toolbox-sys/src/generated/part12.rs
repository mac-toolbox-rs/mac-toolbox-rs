/// `DBInstallResultHandler`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBInstallResultHandler(dataType: DBType, theHandler: DBResultHandlerUPP, isSysHandler: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBInstallResultHandler")] fn DBInstallResultHandler(dataType: DBType, theHandler: DBResultHandlerUPP, isSysHandler: Boolean) -> u32; }
    let __r = DBInstallResultHandler(dataType, theHandler, isSysHandler);
    __r as OSErr
}
/// `DBInstallResultHandler`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBInstallResultHandler(dataType: DBType, theHandler: DBResultHandlerUPP, isSysHandler: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0514, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dataType as u32,
        a1 = in(reg) theHandler as usize as u32,
        a2 = in(reg_data) isSysHandler as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBRemoveResultHandler`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBRemoveResultHandler(dataType: DBType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBRemoveResultHandler")] fn DBRemoveResultHandler(dataType: DBType) -> u32; }
    let __r = DBRemoveResultHandler(dataType);
    __r as OSErr
}
/// `DBRemoveResultHandler`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBRemoveResultHandler(dataType: DBType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0215, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dataType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DBGetResultHandler`, from the SDK's `DatabaseAccess`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DBGetResultHandler(dataType: DBType, theHandler: *mut DBResultHandlerUPP, getSysHandler: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DBGetResultHandler")] fn DBGetResultHandler(dataType: DBType, theHandler: *mut DBResultHandlerUPP, getSysHandler: Boolean) -> u32; }
    let __r = DBGetResultHandler(dataType, theHandler, getSysHandler);
    __r as OSErr
}
/// `DBGetResultHandler`, from the SDK's `DatabaseAccess`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DBGetResultHandler(dataType: DBType, theHandler: *mut DBResultHandlerUPP, getSysHandler: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0516, 0xA82F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dataType as u32,
        a1 = in(reg) theHandler as usize as u32,
        a2 = in(reg_data) getSysHandler as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertLocalTimeToUTC`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertLocalTimeToUTC")] pub fn ConvertLocalTimeToUTC(localSeconds: UInt32, utcSeconds: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertUTCToLocalTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertUTCToLocalTime")] pub fn ConvertUTCToLocalTime(utcSeconds: UInt32, localSeconds: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertUTCToLocalDateTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertUTCToLocalDateTime")] pub fn ConvertUTCToLocalDateTime(utcDateTime: *const UTCDateTime, localDateTime: *mut LocalDateTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertLocalToUTCDateTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertLocalToUTCDateTime")] pub fn ConvertLocalToUTCDateTime(localDateTime: *const LocalDateTime, utcDateTime: *mut UTCDateTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetUTCDateTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetUTCDateTime")] pub fn GetUTCDateTime(utcDateTime: *mut UTCDateTime, options: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetUTCDateTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetUTCDateTime")] pub fn SetUTCDateTime(utcDateTime: *const UTCDateTime, options: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetLocalDateTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetLocalDateTime")] pub fn GetLocalDateTime(localDateTime: *mut LocalDateTime, options: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetLocalDateTime`, from the SDK's `DateTimeUtils`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetLocalDateTime")] pub fn SetLocalDateTime(localDateTime: *const LocalDateTime, options: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebugAssert`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebugAssert")] pub fn DebugAssert(componentSignature: OSType, options: UInt32, assertionString: *const c_char, exceptionString: *const c_char, errorString: *const c_char, fileName: *const c_char, lineNumber: SInt32, value: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeDebugComponent`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeDebugComponent")] pub fn DisposeDebugComponent(componentSignature: OSType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDebugComponentInfo`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDebugComponentInfo")] pub fn GetDebugComponentInfo(index: UInt32, componentSignature: *mut OSType, componentName: *mut Byte) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDebugOptionInfo`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDebugOptionInfo")] pub fn GetDebugOptionInfo(index: UInt32, componentSignature: OSType, optionSelectorNum: *mut SInt32, optionName: *mut Byte, optionSetting: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstallDebugAssertOutputHandler`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallDebugAssertOutputHandler")] pub fn InstallDebugAssertOutputHandler(handler: DebugAssertOutputHandlerUPP);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewDebugComponent`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewDebugComponent")] pub fn NewDebugComponent(componentSignature: OSType, componentName: ConstStr255Param, componentCallback: DebugComponentCallbackUPP) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewDebugOption`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewDebugOption")] pub fn NewDebugOption(componentSignature: OSType, optionSelectorNum: SInt32, optionName: ConstStr255Param) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDebugOptionValue`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDebugOptionValue")] pub fn SetDebugOptionValue(componentSignature: OSType, optionSelectorNum: SInt32, newOptionSetting: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TaskLevel`, from the SDK's `Debugging`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TaskLevel")] pub fn TaskLevel() -> UInt32;
}

/// `OpenDeskAcc` (trap `0xA9B6`), from the SDK's `DeskMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenDeskAcc(acc: ConstStringPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenDeskAcc")] fn OpenDeskAcc(acc: ConstStringPtr) -> u32; }
    let __r = OpenDeskAcc(acc);
    __r as INTEGER
}
/// `OpenDeskAcc` (trap `0xA9B6`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenDeskAcc(acc: ConstStringPtr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9B6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) acc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloseDeskAcc` (trap `0xA9B7`), from the SDK's `DeskMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseDeskAcc")] pub fn CloseDeskAcc(rn: INTEGER);
}
/// `CloseDeskAcc` (trap `0xA9B7`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseDeskAcc(rn: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA9B7",
        a0 = in(reg) rn as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SystemClick` (trap `0xA9B3`), from the SDK's `DeskMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SystemClick")] pub fn SystemClick(evp: *mut EventRecord, wp: WindowPtr);
}
/// `SystemClick` (trap `0xA9B3`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SystemClick(evp: *mut EventRecord, wp: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA9B3",
        a0 = in(reg) evp as usize as u32,
        a1 = in(reg) wp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SystemEdit` (trap `0xA9C2`), from the SDK's `DeskMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SystemEdit(editcmd: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SystemEdit")] fn SystemEdit(editcmd: INTEGER) -> u32; }
    let __r = SystemEdit(editcmd);
    __r as Boolean
}
/// `SystemEdit` (trap `0xA9C2`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SystemEdit(editcmd: INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9C2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) editcmd as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SystemTask` (trap `0xA9B4`), from the SDK's `DeskMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SystemTask")] pub fn SystemTask();
}
/// `SystemTask` (trap `0xA9B4`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SystemTask() {
    ::core::arch::asm!(
        ".short 0xA9B4",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SystemEvent` (trap `0xA9B2`), from the SDK's `DeskMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SystemEvent(evp: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SystemEvent")] fn SystemEvent(evp: *mut EventRecord) -> u32; }
    let __r = SystemEvent(evp);
    __r as Boolean
}
/// `SystemEvent` (trap `0xA9B2`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SystemEvent(evp: *mut EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA9B2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SystemMenu` (trap `0xA9B5`), from the SDK's `DeskMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SystemMenu")] pub fn SystemMenu(menu: LONGINT);
}
/// `SystemMenu` (trap `0xA9B5`), from the SDK's `DeskMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SystemMenu(menu: LONGINT) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA9B5",
        a0 = in(reg) menu as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PBControlSync` (trap `0xA004`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBControlSync(pbp: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBControlSync")] fn PBControlSync(pbp: ParmBlkPtr) -> u32; }
    let __r = PBControlSync(pbp);
    __r as OSErr
}
/// `PBControlSync` (trap `0xA004`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBControlSync(pbp: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA004",
        inout("a0") pbp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBControlAsync` (trap `0xA404`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBControlAsync(pbp: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBControlAsync")] fn PBControlAsync(pbp: ParmBlkPtr) -> u32; }
    let __r = PBControlAsync(pbp);
    __r as OSErr
}
/// `PBControlAsync` (trap `0xA404`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBControlAsync(pbp: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA404",
        inout("a0") pbp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBStatusSync` (trap `0xA005`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBStatusSync(pbp: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBStatusSync")] fn PBStatusSync(pbp: ParmBlkPtr) -> u32; }
    let __r = PBStatusSync(pbp);
    __r as OSErr
}
/// `PBStatusSync` (trap `0xA005`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBStatusSync(pbp: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA005",
        inout("a0") pbp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBStatusAsync` (trap `0xA405`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBStatusAsync(pbp: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBStatusAsync")] fn PBStatusAsync(pbp: ParmBlkPtr) -> u32; }
    let __r = PBStatusAsync(pbp);
    __r as OSErr
}
/// `PBStatusAsync` (trap `0xA405`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBStatusAsync(pbp: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA405",
        inout("a0") pbp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBKillIOSync` (trap `0xA006`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBKillIOSync(pbp: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBKillIOSync")] fn PBKillIOSync(pbp: ParmBlkPtr) -> u32; }
    let __r = PBKillIOSync(pbp);
    __r as OSErr
}
/// `PBKillIOSync` (trap `0xA006`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBKillIOSync(pbp: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA006",
        inout("a0") pbp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBKillIOAsync` (trap `0xA406`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBKillIOAsync(pbp: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBKillIOAsync")] fn PBKillIOAsync(pbp: ParmBlkPtr) -> u32; }
    let __r = PBKillIOAsync(pbp);
    __r as OSErr
}
/// `PBKillIOAsync` (trap `0xA406`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBKillIOAsync(pbp: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA406",
        inout("a0") pbp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `OpenDriver`, from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenDriver(name: ConstStringPtr, rnp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenDriver")] fn OpenDriver(name: ConstStringPtr, rnp: *mut INTEGER) -> u32; }
    let __r = OpenDriver(name, rnp);
    __r as OSErr
}
/// `OpenDriver`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OpenDriver(name: ConstStringPtr, rnp: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_OpenDriver(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OpenDriver(name as usize as u32, rnp as usize as u32);
    (__r as u16) as OSErr
}

/// `CloseDriver`, from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseDriver(rn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseDriver")] fn CloseDriver(rn: INTEGER) -> u32; }
    let __r = CloseDriver(rn);
    __r as OSErr
}
/// `CloseDriver`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CloseDriver(rn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_CloseDriver(_a0: u32) -> u32; }
    let __r = __mtb_CloseDriver(rn as i32 as u32);
    (__r as u16) as OSErr
}

/// `Control`, from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Control(rn: INTEGER, code: INTEGER, param: *const c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Control")] fn Control(rn: INTEGER, code: INTEGER, param: *const c_void) -> u32; }
    let __r = Control(rn, code, param);
    __r as OSErr
}
/// `Control`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Control(rn: INTEGER, code: INTEGER, param: *const c_void) -> OSErr {
    extern "C" { fn __mtb_Control(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_Control(rn as i32 as u32, code as i32 as u32, param as usize as u32);
    (__r as u16) as OSErr
}

/// `Status`, from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Status(rn: INTEGER, code: INTEGER, param: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Status")] fn Status(rn: INTEGER, code: INTEGER, param: Ptr) -> u32; }
    let __r = Status(rn, code, param);
    __r as OSErr
}
/// `Status`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn Status(rn: INTEGER, code: INTEGER, param: Ptr) -> OSErr {
    extern "C" { fn __mtb_Status(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_Status(rn as i32 as u32, code as i32 as u32, param as usize as u32);
    (__r as u16) as OSErr
}

/// `KillIO`, from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn KillIO(rn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_KillIO")] fn KillIO(rn: INTEGER) -> u32; }
    let __r = KillIO(rn);
    __r as OSErr
}
/// `KillIO`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn KillIO(rn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_KillIO(_a0: u32) -> u32; }
    let __r = __mtb_KillIO(rn as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDCtlEntry`, from the SDK's `DeviceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDCtlEntry")] pub fn GetDCtlEntry(rn: INTEGER) -> DCtlHandle;
}
/// `GetDCtlEntry`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetDCtlEntry(rn: INTEGER) -> DCtlHandle {
    extern "C" { fn __mtb_GetDCtlEntry(_a0: u32) -> u32; }
    let __r = __mtb_GetDCtlEntry(rn as i32 as u32);
    __r as usize as DCtlHandle
}

/// `DrvrRemove` (trap `0xA03E`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DrvrRemove(refNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrvrRemove")] fn DrvrRemove(refNum: INTEGER) -> u32; }
    let __r = DrvrRemove(refNum);
    __r as OSErr
}
/// `DrvrRemove` (trap `0xA03E`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrvrRemove(refNum: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA03E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") refNum as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DrvrInstall`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DrvrInstall(drvrHandle: DRVRHeaderHandle, refNum: INTEGER) -> OSErr {
    extern "C" { fn __mtb_DrvrInstall(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_DrvrInstall(drvrHandle as usize as u32, refNum as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddDrive`, from the SDK's `DeviceMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddDrive")] pub fn AddDrive(drvrRefNum: INTEGER, drvNum: INTEGER, qEl: DrvQElPtr);
}
/// `AddDrive`, from the SDK's `DeviceMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn AddDrive(drvrRefNum: INTEGER, drvNum: INTEGER, qEl: DrvQElPtr) {
    extern "C" { fn __mtb_AddDrive(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_AddDrive(drvrRefNum as i32 as u32, drvNum as i32 as u32, qEl as usize as u32);
}

/// `DriverInstall` (trap `0xA03D`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DriverInstall(drvrPtr: DRVRHeaderPtr, refNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DriverInstall")] fn DriverInstall(drvrPtr: DRVRHeaderPtr, refNum: SInt16) -> u32; }
    let __r = DriverInstall(drvrPtr, refNum);
    __r as OSErr
}
/// `DriverInstall` (trap `0xA03D`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DriverInstall(drvrPtr: DRVRHeaderPtr, refNum: SInt16) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA03D",
        inout("a0") drvrPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") refNum as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DriverInstallReserveMem` (trap `0xA43D`), from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DriverInstallReserveMem(drvrPtr: DRVRHeaderPtr, refNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DriverInstallReserveMem")] fn DriverInstallReserveMem(drvrPtr: DRVRHeaderPtr, refNum: SInt16) -> u32; }
    let __r = DriverInstallReserveMem(drvrPtr, refNum);
    __r as OSErr
}
/// `DriverInstallReserveMem` (trap `0xA43D`), from the SDK's `DeviceMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DriverInstallReserveMem(drvrPtr: DRVRHeaderPtr, refNum: SInt16) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA43D",
        inout("a0") drvrPtr as usize as u32 => _,
        lateout("a1") _,
        inout("d0") refNum as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBWaitIOComplete`, from the SDK's `DeviceMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBWaitIOComplete(paramBlock: ParmBlkPtr, timeout: Duration) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBWaitIOComplete")] fn PBWaitIOComplete(paramBlock: ParmBlkPtr, timeout: Duration) -> u32; }
    let __r = PBWaitIOComplete(paramBlock, timeout);
    __r as OSErr
}

/// `Alert` (trap `0xA985`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn Alert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Alert")] fn Alert(id: INTEGER, fp: ModalFilterUPP) -> u32; }
    let __r = Alert(id, fp);
    __r as INTEGER
}
/// `Alert` (trap `0xA985`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Alert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA985",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as u16,
        a1 = in(reg) fp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `StopAlert` (trap `0xA986`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StopAlert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StopAlert")] fn StopAlert(id: INTEGER, fp: ModalFilterUPP) -> u32; }
    let __r = StopAlert(id, fp);
    __r as INTEGER
}
/// `StopAlert` (trap `0xA986`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StopAlert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA986",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as u16,
        a1 = in(reg) fp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `NoteAlert` (trap `0xA987`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NoteAlert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NoteAlert")] fn NoteAlert(id: INTEGER, fp: ModalFilterUPP) -> u32; }
    let __r = NoteAlert(id, fp);
    __r as INTEGER
}
/// `NoteAlert` (trap `0xA987`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NoteAlert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA987",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as u16,
        a1 = in(reg) fp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `CautionAlert` (trap `0xA988`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CautionAlert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CautionAlert")] fn CautionAlert(id: INTEGER, fp: ModalFilterUPP) -> u32; }
    let __r = CautionAlert(id, fp);
    __r as INTEGER
}
/// `CautionAlert` (trap `0xA988`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CautionAlert(id: INTEGER, fp: ModalFilterUPP) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA988",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as u16,
        a1 = in(reg) fp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `CouldAlert` (trap `0xA989`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CouldAlert(id: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA989",
        a0 = in(reg) id as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FreeAlert` (trap `0xA98A`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FreeAlert(id: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA98A",
        a0 = in(reg) id as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CouldDialog` (trap `0xA979`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CouldDialog(id: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA979",
        a0 = in(reg) id as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FreeDialog` (trap `0xA97A`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FreeDialog(id: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA97A",
        a0 = in(reg) id as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewDialog` (trap `0xA97D`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewDialog")] pub fn NewDialog(dst: *mut c_void, r: *const Rect, tit: ConstStringPtr, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT, items: Handle) -> DialogPtr;
}
/// `NewDialog` (trap `0xA97D`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewDialog(dst: *mut c_void, r: *const Rect, tit: ConstStringPtr, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT, items: Handle) -> DialogPtr {
    let __a: [u32; 9] = [dst as usize as u32, r as usize as u32, tit as usize as u32, vis as u32, procid as i32 as u32, behind as usize as u32, gaflag as u32, rc as u32, items as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0xA97D",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as DialogPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewDialog` (trap `0xA97C`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewDialog")] pub fn GetNewDialog(id: INTEGER, dst: *mut c_void, behind: WindowPtr) -> DialogPtr;
}
/// `GetNewDialog` (trap `0xA97C`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewDialog(id: INTEGER, dst: *mut c_void, behind: WindowPtr) -> DialogPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA97C",
        "move.l (%sp)+, %d0",
        a0 = in(reg) id as u16,
        a1 = in(reg) dst as usize as u32,
        a2 = in(reg) behind as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as DialogPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloseDialog` (trap `0xA982`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseDialog")] pub fn CloseDialog(dp: DialogPtr);
}
/// `CloseDialog` (trap `0xA982`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseDialog(dp: DialogPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA982",
        a0 = in(reg) dp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeDialog` (trap `0xA983`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeDialog")] pub fn DisposeDialog(dp: DialogPtr);
}
/// `DisposeDialog` (trap `0xA983`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeDialog(dp: DialogPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA983",
        a0 = in(reg) dp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ModalDialog` (trap `0xA991`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ModalDialog")] pub fn ModalDialog(fp: ModalFilterUPP, item: *mut INTEGER);
}
/// `ModalDialog` (trap `0xA991`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ModalDialog(fp: ModalFilterUPP, item: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA991",
        a0 = in(reg) fp as usize as u32,
        a1 = in(reg) item as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `IsDialogEvent` (trap `0xA97F`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsDialogEvent(evt: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsDialogEvent")] fn IsDialogEvent(evt: *mut EventRecord) -> u32; }
    let __r = IsDialogEvent(evt);
    __r as Boolean
}
/// `IsDialogEvent` (trap `0xA97F`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsDialogEvent(evt: *mut EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA97F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawDialog` (trap `0xA981`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawDialog")] pub fn DrawDialog(dp: DialogPtr);
}
/// `DrawDialog` (trap `0xA981`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawDialog(dp: DialogPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA981",
        a0 = in(reg) dp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FindDialogItem` (trap `0xA984`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindDialogItem(dp: DialogPtr, pt: Point) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindDialogItem")] fn FindDialogItem(dp: DialogPtr, pt: Point) -> u32; }
    let __r = FindDialogItem(dp, pt);
    __r as INTEGER
}
/// `FindDialogItem` (trap `0xA984`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindDialogItem(dp: DialogPtr, pt: Point) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA984",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) pt as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpdateDialog` (trap `0xA978`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateDialog")] pub fn UpdateDialog(dp: DialogPtr, rgn: RgnHandle);
}
/// `UpdateDialog` (trap `0xA978`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateDialog(dp: DialogPtr, rgn: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA978",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) rgn as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `DialogSelect` (trap `0xA980`), from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DialogSelect(evt: *mut EventRecord, dpp: *mut DialogPtr, item: *mut INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DialogSelect")] fn DialogSelect(evt: *mut EventRecord, dpp: *mut DialogPtr, item: *mut INTEGER) -> u32; }
    let __r = DialogSelect(evt, dpp, item);
    __r as Boolean
}
/// `DialogSelect` (trap `0xA980`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DialogSelect(evt: *mut EventRecord, dpp: *mut DialogPtr, item: *mut INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA980",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) dpp as usize as u32,
        a2 = in(reg) item as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DialogCut`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DialogCut")] pub fn DialogCut(dp: DialogPtr);
}
/// `DialogCut`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DialogCut(dp: DialogPtr) {
    extern "C" { fn __mtb_DialogCut(_a0: u32); }
    __mtb_DialogCut(dp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DialogCopy`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DialogCopy")] pub fn DialogCopy(dp: DialogPtr);
}
/// `DialogCopy`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DialogCopy(dp: DialogPtr) {
    extern "C" { fn __mtb_DialogCopy(_a0: u32); }
    __mtb_DialogCopy(dp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DialogPaste`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DialogPaste")] pub fn DialogPaste(dp: DialogPtr);
}
/// `DialogPaste`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DialogPaste(dp: DialogPtr) {
    extern "C" { fn __mtb_DialogPaste(_a0: u32); }
    __mtb_DialogPaste(dp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DialogDelete`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DialogDelete")] pub fn DialogDelete(dp: DialogPtr);
}
/// `DialogDelete`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DialogDelete(dp: DialogPtr) {
    extern "C" { fn __mtb_DialogDelete(_a0: u32); }
    __mtb_DialogDelete(dp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ErrorSound` (trap `0xA98C`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ErrorSound")] pub fn ErrorSound(sp: SoundUPP);
}
/// `ErrorSound` (trap `0xA98C`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ErrorSound(sp: SoundUPP) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA98C",
        a0 = in(reg) sp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitDialogs` (trap `0xA97B`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitDialogs")] pub fn InitDialogs(rp: ProcPtr);
}
/// `InitDialogs` (trap `0xA97B`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitDialogs(rp: ProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA97B",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(rp),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDialogFont`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogFont")] pub fn SetDialogFont(i: INTEGER);
}
/// `SetDialogFont`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetDialogFont(i: INTEGER) {
    extern "C" { fn __mtb_SetDialogFont(_a0: u32); }
    __mtb_SetDialogFont(i as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ParamText` (trap `0xA98B`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ParamText")] pub fn ParamText(p0: ConstStringPtr, p1: ConstStringPtr, p2: ConstStringPtr, p3: ConstStringPtr);
}
/// `ParamText` (trap `0xA98B`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ParamText(p0: ConstStringPtr, p1: ConstStringPtr, p2: ConstStringPtr, p3: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA98B",
        a0 = in(reg) p0 as usize as u32,
        a1 = in(reg) p1 as usize as u32,
        a2 = in(reg) p2 as usize as u32,
        a3 = in(reg) p3 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDialogItem` (trap `0xA98D`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDialogItem")] pub fn GetDialogItem(dp: DialogPtr, itemno: INTEGER, itype: *mut INTEGER, item: *mut Handle, r: *mut Rect);
}
/// `GetDialogItem` (trap `0xA98D`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDialogItem(dp: DialogPtr, itemno: INTEGER, itype: *mut INTEGER, item: *mut Handle, r: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0xA98D",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) itemno as u16,
        a2 = in(reg) itype as usize as u32,
        a3 = in(reg) item as usize as u32,
        a4 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDialogItem` (trap `0xA98E`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogItem")] pub fn SetDialogItem(dp: DialogPtr, itemno: INTEGER, itype: INTEGER, item: Handle, r: *const Rect);
}
/// `SetDialogItem` (trap `0xA98E`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDialogItem(dp: DialogPtr, itemno: INTEGER, itype: INTEGER, item: Handle, r: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0xA98E",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) itemno as u16,
        a2 = in(reg) itype as u16,
        a3 = in(reg) item as usize as u32,
        a4 = in(reg) r as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDialogItemText` (trap `0xA990`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDialogItemText")] pub fn GetDialogItemText(item: Handle, text: StringPtr);
}
/// `GetDialogItemText` (trap `0xA990`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDialogItemText(item: Handle, text: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA990",
        a0 = in(reg) item as usize as u32,
        a1 = in(reg) text as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDialogItemText` (trap `0xA98F`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogItemText")] pub fn SetDialogItemText(item: Handle, text: ConstStringPtr);
}
/// `SetDialogItemText` (trap `0xA98F`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDialogItemText(item: Handle, text: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA98F",
        a0 = in(reg) item as usize as u32,
        a1 = in(reg) text as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SelectDialogItemText` (trap `0xA97E`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SelectDialogItemText")] pub fn SelectDialogItemText(dp: DialogPtr, itemno: INTEGER, start: INTEGER, stop: INTEGER);
}
/// `SelectDialogItemText` (trap `0xA97E`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SelectDialogItemText(dp: DialogPtr, itemno: INTEGER, start: INTEGER, stop: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xA97E",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) itemno as u16,
        a2 = in(reg) start as u16,
        a3 = in(reg) stop as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetAlertStage`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetAlertStage() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetAlertStage")] fn GetAlertStage() -> u32; }
    let __r = GetAlertStage();
    __r as INTEGER
}
/// `GetAlertStage`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetAlertStage() -> INTEGER {
    extern "C" { fn __mtb_GetAlertStage() -> u32; }
    let __r = __mtb_GetAlertStage();
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResetAlertStage`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResetAlertStage")] pub fn ResetAlertStage();
}
/// `ResetAlertStage`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ResetAlertStage() {
    extern "C" { fn __mtb_ResetAlertStage(); }
    __mtb_ResetAlertStage();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HideDialogItem` (trap `0xA827`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideDialogItem")] pub fn HideDialogItem(dp: DialogPtr, item: INTEGER);
}
/// `HideDialogItem` (trap `0xA827`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HideDialogItem(dp: DialogPtr, item: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA827",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) item as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowDialogItem` (trap `0xA828`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowDialogItem")] pub fn ShowDialogItem(dp: DialogPtr, item: INTEGER);
}
/// `ShowDialogItem` (trap `0xA828`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowDialogItem(dp: DialogPtr, item: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA828",
        a0 = in(reg) dp as usize as u32,
        a1 = in(reg) item as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewColorDialog` (trap `0xAA4B`), from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewColorDialog")] pub fn NewColorDialog(arg0: *mut c_void, arg1: *const Rect, arg2: ConstStringPtr, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT, arg8: Handle) -> DialogPtr;
}
/// `NewColorDialog` (trap `0xAA4B`), from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewColorDialog(arg0: *mut c_void, arg1: *const Rect, arg2: ConstStringPtr, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT, arg8: Handle) -> DialogPtr {
    let __a: [u32; 9] = [arg0 as usize as u32, arg1 as usize as u32, arg2 as usize as u32, arg3 as u32, arg4 as i32 as u32, arg5 as usize as u32, arg6 as u32, arg7 as u32, arg8 as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.b (15,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.b (27,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0xAA4B",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as DialogPtr
}

/// `GetStdFilterProc`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetStdFilterProc(proc: *mut ProcPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetStdFilterProc")] fn GetStdFilterProc(proc: *mut ProcPtr) -> u32; }
    let __r = GetStdFilterProc(proc);
    __r as OSErr
}
/// `GetStdFilterProc`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetStdFilterProc(proc: *mut ProcPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0203, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) proc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDialogDefaultItem`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDialogDefaultItem(dialog: DialogPtr, new_item: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogDefaultItem")] fn SetDialogDefaultItem(dialog: DialogPtr, new_item: i16) -> u32; }
    let __r = SetDialogDefaultItem(dialog, new_item);
    __r as OSErr
}
/// `SetDialogDefaultItem`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDialogDefaultItem(dialog: DialogPtr, new_item: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0304, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dialog as usize as u32,
        a1 = in(reg) new_item as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDialogCancelItem`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDialogCancelItem(dialog: DialogPtr, new_item: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogCancelItem")] fn SetDialogCancelItem(dialog: DialogPtr, new_item: i16) -> u32; }
    let __r = SetDialogCancelItem(dialog, new_item);
    __r as OSErr
}
/// `SetDialogCancelItem`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDialogCancelItem(dialog: DialogPtr, new_item: i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0305, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dialog as usize as u32,
        a1 = in(reg) new_item as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDialogTracksCursor`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDialogTracksCursor(dialog: DialogPtr, tracks: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogTracksCursor")] fn SetDialogTracksCursor(dialog: DialogPtr, tracks: Boolean) -> u32; }
    let __r = SetDialogTracksCursor(dialog, tracks);
    __r as OSErr
}
/// `SetDialogTracksCursor`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDialogTracksCursor(dialog: DialogPtr, tracks: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x303C, 0x0306, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dialog as usize as u32,
        a1 = in(reg_data) tracks as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AppendDITL`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AppendDITL")] pub fn AppendDITL(arg0: DialogPtr, arg1: Handle, arg2: DITLMethod);
}
/// `AppendDITL`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AppendDITL(arg0: DialogPtr, arg1: Handle, arg2: DITLMethod) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0402, a2: arg2 as u16, a1: arg1 as usize as u32, a0: arg0 as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShortenDITL`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShortenDITL")] pub fn ShortenDITL(arg0: DialogPtr, arg1: i16);
}
/// `ShortenDITL`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShortenDITL(arg0: DialogPtr, arg1: i16) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0404, a1: arg1 as u16, a0: arg0 as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CountDITL`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountDITL(arg0: DialogPtr) -> i16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountDITL")] fn CountDITL(arg0: DialogPtr) -> u32; }
    let __r = CountDITL(arg0);
    __r as i16
}
/// `CountDITL`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountDITL(arg0: DialogPtr) -> i16 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0403, a0: arg0 as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as i16
}

/// `StdFilterProc`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StdFilterProc(theDialog: DialogPtr, event: *mut EventRecord, itemHit: *mut DialogItemIndex) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdFilterProc")] fn StdFilterProc(theDialog: DialogPtr, event: *mut EventRecord, itemHit: *mut DialogItemIndex) -> u32; }
    let __r = StdFilterProc(theDialog, event, itemHit);
    __r as Boolean
}
/// `StdFilterProc`, from the SDK's `DialogMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn StdFilterProc(theDialog: DialogPtr, event: *mut EventRecord, itemHit: *mut DialogItemIndex) -> Boolean {
    extern "C" { fn __mtb_StdFilterProc(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_StdFilterProc(theDialog as usize as u32, event as usize as u32, itemHit as usize as u32);
    (__r as u8) as Boolean
}

/// `AutoSizeDialog`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AutoSizeDialog(inDialog: DialogRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AutoSizeDialog")] fn AutoSizeDialog(inDialog: DialogRef) -> u32; }
    let __r = AutoSizeDialog(inDialog);
    __r as OSErr
}
/// `AutoSizeDialog`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AutoSizeDialog(inDialog: DialogRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020D, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inDialog as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDialogItemAsControl`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDialogItemAsControl(inDialog: DialogRef, inItemNo: SInt16, outControl: *mut ControlRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDialogItemAsControl")] fn GetDialogItemAsControl(inDialog: DialogRef, inItemNo: SInt16, outControl: *mut ControlRef) -> u32; }
    let __r = GetDialogItemAsControl(inDialog, inItemNo, outControl);
    __r as OSErr
}
/// `GetDialogItemAsControl`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDialogItemAsControl(inDialog: DialogRef, inItemNo: SInt16, outControl: *mut ControlRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x050F, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inDialog as usize as u32,
        a1 = in(reg) inItemNo as u16,
        a2 = in(reg) outControl as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MoveDialogItem`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MoveDialogItem(inDialog: DialogRef, inItemNo: SInt16, inHoriz: SInt16, inVert: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveDialogItem")] fn MoveDialogItem(inDialog: DialogRef, inItemNo: SInt16, inHoriz: SInt16, inVert: SInt16) -> u32; }
    let __r = MoveDialogItem(inDialog, inItemNo, inHoriz, inVert);
    __r as OSErr
}
/// `MoveDialogItem`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoveDialogItem(inDialog: DialogRef, inItemNo: SInt16, inHoriz: SInt16, inVert: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0510, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inDialog as usize as u32,
        a1 = in(reg) inItemNo as u16,
        a2 = in(reg) inHoriz as u16,
        a3 = in(reg) inVert as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SizeDialogItem`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SizeDialogItem(inDialog: DialogRef, inItemNo: SInt16, inWidth: SInt16, inHeight: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SizeDialogItem")] fn SizeDialogItem(inDialog: DialogRef, inItemNo: SInt16, inWidth: SInt16, inHeight: SInt16) -> u32; }
    let __r = SizeDialogItem(inDialog, inItemNo, inWidth, inHeight);
    __r as OSErr
}
/// `SizeDialogItem`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SizeDialogItem(inDialog: DialogRef, inItemNo: SInt16, inWidth: SInt16, inHeight: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0511, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inDialog as usize as u32,
        a1 = in(reg) inItemNo as u16,
        a2 = in(reg) inWidth as u16,
        a3 = in(reg) inHeight as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `StandardAlert`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StandardAlert(inAlertType: AlertType, inError: StringPtr, inExplanation: StringPtr, inAlertParam: AlertStdAlertParamPtr, outItemHit: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StandardAlert")] fn StandardAlert(inAlertType: AlertType, inError: StringPtr, inExplanation: StringPtr, inAlertParam: AlertStdAlertParamPtr, outItemHit: *mut SInt16) -> u32; }
    let __r = StandardAlert(inAlertType, inError, inExplanation, inAlertParam, outItemHit);
    __r as OSErr
}
/// `StandardAlert`, from the SDK's `DialogMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StandardAlert(inAlertType: AlertType, inError: StringPtr, inExplanation: StringPtr, inAlertParam: AlertStdAlertParamPtr, outItemHit: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x090E, 0xAA68",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inAlertType as u16,
        a1 = in(reg) inError as usize as u32,
        a2 = in(reg) inExplanation as usize as u32,
        a3 = in(reg) inAlertParam as usize as u32,
        a4 = in(reg) outItemHit as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AppendDialogItemList`, from the SDK's `DialogMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AppendDialogItemList(dialog: DialogRef, ditlID: SInt16, method: DITLMethod) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AppendDialogItemList")] fn AppendDialogItemList(dialog: DialogRef, ditlID: SInt16, method: DITLMethod) -> u32; }
    let __r = AppendDialogItemList(dialog, ditlID, method);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDialogTimeout`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDialogTimeout")] pub fn SetDialogTimeout(inDialog: DialogRef, inButtonToPress: SInt16, inSecondsToWait: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDialogTimeout`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDialogTimeout")] pub fn GetDialogTimeout(inDialog: DialogRef, outButtonToPress: *mut SInt16, outSecondsToWait: *mut UInt32, outSecondsRemaining: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetModalDialogEventMask`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetModalDialogEventMask")] pub fn SetModalDialogEventMask(inDialog: DialogRef, inMask: EventMask) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetModalDialogEventMask`, from the SDK's `DialogMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetModalDialogEventMask")] pub fn GetModalDialogEventMask(inDialog: DialogRef, outMask: *mut EventMask) -> OSStatus;
}

/// `OpenDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenDictionary(theFsspecPtr: *const FSSpec, accessPermission: SInt8, dictionaryReference: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenDictionary")] fn OpenDictionary(theFsspecPtr: *const FSSpec, accessPermission: SInt8, dictionaryReference: *mut SInt32) -> u32; }
    let __r = OpenDictionary(theFsspecPtr, accessPermission, dictionaryReference);
    __r as OSErr
}
/// `OpenDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenDictionary(theFsspecPtr: *const FSSpec, accessPermission: SInt8, dictionaryReference: *mut SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0501, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theFsspecPtr as usize as u32,
        a1 = in(reg_data) accessPermission as u8,
        a2 = in(reg) dictionaryReference as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseDictionary(dictionaryReference: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseDictionary")] fn CloseDictionary(dictionaryReference: SInt32) -> u32; }
    let __r = CloseDictionary(dictionaryReference);
    __r as OSErr
}
/// `CloseDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseDictionary(dictionaryReference: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0202, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InsertRecordToDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertRecordToDictionary(dictionaryReference: SInt32, key: ConstStr255Param, recordDataHandle: Handle, whichMode: DictionaryDataInsertMode) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertRecordToDictionary")] fn InsertRecordToDictionary(dictionaryReference: SInt32, key: ConstStr255Param, recordDataHandle: Handle, whichMode: DictionaryDataInsertMode) -> u32; }
    let __r = InsertRecordToDictionary(dictionaryReference, key, recordDataHandle, whichMode);
    __r as OSErr
}
/// `InsertRecordToDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertRecordToDictionary(dictionaryReference: SInt32, key: ConstStr255Param, recordDataHandle: Handle, whichMode: DictionaryDataInsertMode) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0703, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) recordDataHandle as usize as u32,
        a3 = in(reg) whichMode as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteRecordFromDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteRecordFromDictionary(dictionaryReference: SInt32, key: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteRecordFromDictionary")] fn DeleteRecordFromDictionary(dictionaryReference: SInt32, key: ConstStr255Param) -> u32; }
    let __r = DeleteRecordFromDictionary(dictionaryReference, key);
    __r as OSErr
}
/// `DeleteRecordFromDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteRecordFromDictionary(dictionaryReference: SInt32, key: ConstStr255Param) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0404, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        a1 = in(reg) key as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindRecordInDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindRecordInDictionary(dictionaryReference: SInt32, key: ConstStr255Param, requestedAttributeTablePointer: *mut SInt32, recordDataHandle: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindRecordInDictionary")] fn FindRecordInDictionary(dictionaryReference: SInt32, key: ConstStr255Param, requestedAttributeTablePointer: *mut SInt32, recordDataHandle: Handle) -> u32; }
    let __r = FindRecordInDictionary(dictionaryReference, key, requestedAttributeTablePointer, recordDataHandle);
    __r as OSErr
}
/// `FindRecordInDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindRecordInDictionary(dictionaryReference: SInt32, key: ConstStr255Param, requestedAttributeTablePointer: *mut SInt32, recordDataHandle: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0805, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) requestedAttributeTablePointer as usize as u32,
        a3 = in(reg) recordDataHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindRecordByIndexInDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindRecordByIndexInDictionary(dictionaryReference: SInt32, recordIndex: SInt32, requestedAttributeTablePointer: *mut SInt32, recordKey: *mut Byte, recordDataHandle: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindRecordByIndexInDictionary")] fn FindRecordByIndexInDictionary(dictionaryReference: SInt32, recordIndex: SInt32, requestedAttributeTablePointer: *mut SInt32, recordKey: *mut Byte, recordDataHandle: Handle) -> u32; }
    let __r = FindRecordByIndexInDictionary(dictionaryReference, recordIndex, requestedAttributeTablePointer, recordKey, recordDataHandle);
    __r as OSErr
}
/// `FindRecordByIndexInDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindRecordByIndexInDictionary(dictionaryReference: SInt32, recordIndex: SInt32, requestedAttributeTablePointer: *mut SInt32, recordKey: *mut Byte, recordDataHandle: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A06, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        a1 = in(reg) recordIndex as u32,
        a2 = in(reg) requestedAttributeTablePointer as usize as u32,
        a3 = in(reg) recordKey as usize as u32,
        a4 = in(reg) recordDataHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompactDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompactDictionary(dictionaryReference: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompactDictionary")] fn CompactDictionary(dictionaryReference: SInt32) -> u32; }
    let __r = CompactDictionary(dictionaryReference);
    __r as OSErr
}
/// `CompactDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompactDictionary(dictionaryReference: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0208, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InitializeDictionary`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitializeDictionary(theFsspecPtr: *const FSSpec, maximumKeyLength: SInt16, keyAttributes: SInt8, script: ScriptCode) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitializeDictionary")] fn InitializeDictionary(theFsspecPtr: *const FSSpec, maximumKeyLength: SInt16, keyAttributes: SInt8, script: ScriptCode) -> u32; }
    let __r = InitializeDictionary(theFsspecPtr, maximumKeyLength, keyAttributes, script);
    __r as OSErr
}
/// `InitializeDictionary`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitializeDictionary(theFsspecPtr: *const FSSpec, maximumKeyLength: SInt16, keyAttributes: SInt8, script: ScriptCode) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0500, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theFsspecPtr as usize as u32,
        a1 = in(reg) maximumKeyLength as u16,
        a2 = in(reg_data) keyAttributes as u8,
        a3 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDictionaryInformation`, from the SDK's `Dictionary`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDictionaryInformation(dictionaryReference: SInt32, theDictionaryInformation: *mut DictionaryInformation) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDictionaryInformation")] fn GetDictionaryInformation(dictionaryReference: SInt32, theDictionaryInformation: *mut DictionaryInformation) -> u32; }
    let __r = GetDictionaryInformation(dictionaryReference, theDictionaryInformation);
    __r as OSErr
}
/// `GetDictionaryInformation`, from the SDK's `Dictionary`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDictionaryInformation(dictionaryReference: SInt32, theDictionaryInformation: *mut DictionaryInformation) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0407, 0xAA53",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dictionaryReference as u32,
        a1 = in(reg) theDictionaryInformation as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMLibraryVersion`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMLibraryVersion")] pub fn DCMLibraryVersion() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMRegisterDictionaryFile`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMRegisterDictionaryFile")] pub fn DCMRegisterDictionaryFile(dictionaryFile: *const FSSpec, dictionaryID: *mut DCMDictionaryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMUnregisterDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMUnregisterDictionary")] pub fn DCMUnregisterDictionary(dictionaryID: DCMDictionaryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMOpenDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMOpenDictionary")] pub fn DCMOpenDictionary(dictionaryID: DCMDictionaryID, protectKeySize: ByteCount, protectKey: LogicalAddress, dictionaryRef: *mut DCMDictionaryRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCloseDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCloseDictionary")] pub fn DCMCloseDictionary(dictionaryRef: DCMDictionaryRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMFindRecords`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMFindRecords")] pub fn DCMFindRecords(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, findMethod: DCMFindMethod, preFetchedDataNum: ItemCount, preFetchedData: *mut DCMFieldTag, skipCount: ItemCount, maxRecordCount: ItemCount, recordIterator: *mut DCMFoundRecordIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCountRecordIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCountRecordIterator")] pub fn DCMCountRecordIterator(recordIterator: DCMFoundRecordIterator) -> ItemCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMIterateFoundRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMIterateFoundRecord")] pub fn DCMIterateFoundRecord(recordIterator: DCMFoundRecordIterator, maxKeySize: ByteCount, actualKeySize: *mut ByteCount, keyData: LogicalAddress, uniqueID: *mut DCMUniqueID, dataList: *mut AEDesc) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMDisposeRecordIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMDisposeRecordIterator")] pub fn DCMDisposeRecordIterator(recordIterator: DCMFoundRecordIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetNextRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetNextRecord")] pub fn DCMGetNextRecord(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, uniqueID: DCMUniqueID, maxKeySize: ByteCount, nextKeySize: *mut ByteCount, nextKeyData: LogicalAddress, nextUniqueID: *mut DCMUniqueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetPrevRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetPrevRecord")] pub fn DCMGetPrevRecord(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, uniqueID: DCMUniqueID, maxKeySize: ByteCount, prevKeySize: *mut ByteCount, prevKeyData: LogicalAddress, prevUniqueID: *mut DCMUniqueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetRecordSequenceNumber`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetRecordSequenceNumber")] pub fn DCMGetRecordSequenceNumber(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, uniqueID: DCMUniqueID, sequenceNum: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetNthRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetNthRecord")] pub fn DCMGetNthRecord(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, serialNum: ItemCount, maxKeySize: ByteCount, keySize: *mut ByteCount, keyData: LogicalAddress, uniqueID: *mut DCMUniqueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFieldData`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFieldData")] pub fn DCMGetFieldData(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, uniqueID: DCMUniqueID, numOfData: ItemCount, dataTag: *const DCMFieldTag, dataList: *mut AEDesc) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMSetFieldData`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMSetFieldData")] pub fn DCMSetFieldData(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, uniqueID: DCMUniqueID, dataList: *const AEDesc) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetDictionaryWriteAccess`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetDictionaryWriteAccess")] pub fn DCMGetDictionaryWriteAccess(dictionaryRef: DCMDictionaryRef, timeOutDuration: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMReleaseDictionaryWriteAccess`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMReleaseDictionaryWriteAccess")] pub fn DCMReleaseDictionaryWriteAccess(dictionaryRef: DCMDictionaryRef, commitTransaction: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMAddRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMAddRecord")] pub fn DCMAddRecord(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, checkOnly: Boolean, dataList: *const AEDesc, newUniqueID: *mut DCMUniqueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMDeleteRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMDeleteRecord")] pub fn DCMDeleteRecord(dictionaryRef: DCMDictionaryRef, keyFieldTag: DCMFieldTag, keySize: ByteCount, keyData: ConstLogicalAddress, uniqueID: DCMUniqueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCountRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCountRecord")] pub fn DCMCountRecord(dictionaryID: DCMDictionaryID, count: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFileFromDictionaryID`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFileFromDictionaryID")] pub fn DCMGetFileFromDictionaryID(dictionaryID: DCMDictionaryID, fileRef: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetDictionaryIDFromFile`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetDictionaryIDFromFile")] pub fn DCMGetDictionaryIDFromFile(fileRef: *const FSSpec, dictionaryID: *mut DCMDictionaryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetDictionaryIDFromRef`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetDictionaryIDFromRef")] pub fn DCMGetDictionaryIDFromRef(dictionaryRef: DCMDictionaryRef) -> DCMDictionaryID;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetDictionaryPropertyList`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetDictionaryPropertyList")] pub fn DCMGetDictionaryPropertyList(dictionaryID: DCMDictionaryID, maxPropertyNum: ItemCount, numProperties: *mut ItemCount, propertyTag: *mut DCMFieldTag) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetDictionaryProperty`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetDictionaryProperty")] pub fn DCMGetDictionaryProperty(dictionaryID: DCMDictionaryID, propertyTag: DCMFieldTag, maxPropertySize: ByteCount, actualSize: *mut ByteCount, propertyValue: LogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMSetDictionaryProperty`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMSetDictionaryProperty")] pub fn DCMSetDictionaryProperty(dictionaryID: DCMDictionaryID, propertyTag: DCMFieldTag, propertySize: ByteCount, propertyValue: ConstLogicalAddress) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCreateDictionaryIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCreateDictionaryIterator")] pub fn DCMCreateDictionaryIterator(dictionaryIterator: *mut DCMDictionaryIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCreateAccessMethodIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCreateAccessMethodIterator")] pub fn DCMCreateAccessMethodIterator(accessMethodIterator: *mut DCMAccessMethodIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCountObjectIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCountObjectIterator")] pub fn DCMCountObjectIterator(iterator: DCMObjectIterator) -> ItemCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMIterateObject`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMIterateObject")] pub fn DCMIterateObject(iterator: DCMObjectIterator, objectID: *mut DCMObjectID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMResetObjectIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMResetObjectIterator")] pub fn DCMResetObjectIterator(iterator: DCMObjectIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMDisposeObjectIterator`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMDisposeObjectIterator")] pub fn DCMDisposeObjectIterator(iterator: DCMObjectIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetDictionaryFieldInfo`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetDictionaryFieldInfo")] pub fn DCMGetDictionaryFieldInfo(dictionaryID: DCMDictionaryID, fieldTag: DCMFieldTag, fieldInfoRecord: *mut AEDesc) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFieldTagAndType`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFieldTagAndType")] pub fn DCMGetFieldTagAndType(fieldInfoRecord: *const AEDesc, fieldTag: *mut DescType, fieldType: *mut DescType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFieldMaxRecordSize`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFieldMaxRecordSize")] pub fn DCMGetFieldMaxRecordSize(fieldInfoRecord: *const AEDesc, maxRecordSize: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFieldAttributes`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFieldAttributes")] pub fn DCMGetFieldAttributes(fieldInfoRecord: *const AEDesc, attributes: *mut DCMFieldAttributes) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFieldDefaultData`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFieldDefaultData")] pub fn DCMGetFieldDefaultData(fieldInfoRecord: *const AEDesc, desiredType: DescType, fieldDefaultData: *mut AEDesc) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetFieldFindMethods`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetFieldFindMethods")] pub fn DCMGetFieldFindMethods(fieldInfoRecord: *const AEDesc, findMethodsArrayMaxSize: ItemCount, findMethods: *mut DCMFindMethod, actualNumberOfFindMethods: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCreateFieldInfoRecord`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCreateFieldInfoRecord")] pub fn DCMCreateFieldInfoRecord(fieldTag: DescType, fieldType: DescType, maxRecordSize: ByteCount, fieldAttributes: DCMFieldAttributes, fieldDefaultData: *mut AEDesc, numberOfFindMethods: ItemCount, findMethods: *mut DCMFindMethod, fieldInfoRecord: *mut AEDesc) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMNewDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMNewDictionary")] pub fn DCMNewDictionary(accessMethodID: DCMAccessMethodID, newDictionaryFile: *const FSSpec, scriptTag: ScriptCode, listOfFieldInfoRecords: *const AEDesc, invisible: Boolean, recordCapacity: ItemCount, newDictionary: *mut DCMDictionaryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMDeriveNewDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMDeriveNewDictionary")] pub fn DCMDeriveNewDictionary(srcDictionary: DCMDictionaryID, newDictionaryFile: *const FSSpec, scriptTag: ScriptCode, invisible: Boolean, recordCapacity: ItemCount, newDictionary: *mut DCMDictionaryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMDeleteDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMDeleteDictionary")] pub fn DCMDeleteDictionary(dictionaryID: DCMDictionaryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMReorganizeDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMReorganizeDictionary")] pub fn DCMReorganizeDictionary(dictionaryID: DCMDictionaryID, extraCapacity: ItemCount, progressProcPtr: DCMProgressFilterUPP, userData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMCompactDictionary`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMCompactDictionary")] pub fn DCMCompactDictionary(dictionaryID: DCMDictionaryID, progressProcPtr: DCMProgressFilterUPP, userData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DCMGetAccessMethodIDFromName`, from the SDK's `Dictionary`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DCMGetAccessMethodIDFromName")] pub fn DCMGetAccessMethodIDFromName(accessMethodName: ConstStr63Param, accessMethodID: *mut DCMAccessMethodID) -> OSStatus;
}

/// `DiskEject`, from the SDK's `Disk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DiskEject(rn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DiskEject")] fn DiskEject(rn: INTEGER) -> u32; }
    let __r = DiskEject(rn);
    __r as OSErr
}
/// `DiskEject`, from the SDK's `Disk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DiskEject(rn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_DiskEject(_a0: u32) -> u32; }
    let __r = __mtb_DiskEject(rn as i32 as u32);
    (__r as u16) as OSErr
}

/// `SetTagBuffer`, from the SDK's `Disk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTagBuffer(bp: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTagBuffer")] fn SetTagBuffer(bp: Ptr) -> u32; }
    let __r = SetTagBuffer(bp);
    __r as OSErr
}
/// `SetTagBuffer`, from the SDK's `Disk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetTagBuffer(bp: Ptr) -> OSErr {
    extern "C" { fn __mtb_SetTagBuffer(_a0: u32) -> u32; }
    let __r = __mtb_SetTagBuffer(bp as usize as u32);
    (__r as u16) as OSErr
}

/// `DriveStatus`, from the SDK's `Disk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DriveStatus(dn: INTEGER, statp: *mut DrvSts) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DriveStatus")] fn DriveStatus(dn: INTEGER, statp: *mut DrvSts) -> u32; }
    let __r = DriveStatus(dn, statp);
    __r as OSErr
}
/// `DriveStatus`, from the SDK's `Disk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DriveStatus(dn: INTEGER, statp: *mut DrvSts) -> OSErr {
    extern "C" { fn __mtb_DriveStatus(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_DriveStatus(dn as i32 as u32, statp as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DILoad`, from the SDK's `DiskInit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DILoad")] pub fn DILoad();
}
/// `DILoad`, from the SDK's `DiskInit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DILoad() {
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0002, 0xA9E9",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DIUnload`, from the SDK's `DiskInit`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIUnload")] pub fn DIUnload();
}
/// `DIUnload`, from the SDK's `DiskInit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIUnload() {
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0004, 0xA9E9",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `DIBadMount`, from the SDK's `DiskInit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIBadMount(pt: Point, evtmess: LONGINT) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIBadMount")] fn DIBadMount(pt: Point, evtmess: LONGINT) -> u32; }
    let __r = DIBadMount(pt, evtmess);
    __r as INTEGER
}
/// `DIBadMount`, from the SDK's `DiskInit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIBadMount(pt: Point, evtmess: LONGINT) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0000, 0xA9E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pt as u32,
        a1 = in(reg) evtmess as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `DIFormat`, from the SDK's `DiskInit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIFormat(dn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIFormat")] fn DIFormat(dn: INTEGER) -> u32; }
    let __r = DIFormat(dn);
    __r as OSErr
}
/// `DIFormat`, from the SDK's `DiskInit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIFormat(dn: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xA9E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dn as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DIVerify`, from the SDK's `DiskInit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIVerify(dn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIVerify")] fn DIVerify(dn: INTEGER) -> u32; }
    let __r = DIVerify(dn);
    __r as OSErr
}
/// `DIVerify`, from the SDK's `DiskInit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIVerify(dn: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x3F3C, 0x0008, 0xA9E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dn as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DIZero`, from the SDK's `DiskInit`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DIZero(dn: INTEGER, vname: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DIZero")] fn DIZero(dn: INTEGER, vname: StringPtr) -> u32; }
    let __r = DIZero(dn, vname);
    __r as OSErr
}
/// `DIZero`, from the SDK's `DiskInit`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DIZero(dn: INTEGER, vname: StringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x000A, 0xA9E9",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dn as u16,
        a1 = in(reg) vname as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMRegisterNotifyProc`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMRegisterNotifyProc(proc: DMNotificationUPP, psn: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMRegisterNotifyProc")] fn DMRegisterNotifyProc(proc: DMNotificationUPP, psn: *mut ProcessSerialNumber) -> u32; }
    let __r = DMRegisterNotifyProc(proc, psn);
    __r as OSErr
}
/// `DMRegisterNotifyProc`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMRegisterNotifyProc(proc: DMNotificationUPP, psn: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0414, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) proc as usize as u32,
        a1 = in(reg) psn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DMGetFirstScreenDevice`, from the SDK's `Displays`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetFirstScreenDevice")] pub fn DMGetFirstScreenDevice(activeOnly: Boolean) -> GDHandle;
}
/// `DMGetFirstScreenDevice`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetFirstScreenDevice(activeOnly: Boolean) -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.b {a0}, -(%sp)",
        ".short 0x7000, 0xABEB",
        "move.l (%sp)+, %d0",
        a0 = in(reg_data) activeOnly as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DMGetNextScreenDevice`, from the SDK's `Displays`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetNextScreenDevice")] pub fn DMGetNextScreenDevice(theDevice: GDHandle, activeOnly: Boolean) -> GDHandle;
}
/// `DMGetNextScreenDevice`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetNextScreenDevice(theDevice: GDHandle, activeOnly: Boolean) -> GDHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7001, 0xABEB",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theDevice as usize as u32,
        a1 = in(reg_data) activeOnly as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as GDHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DMDrawDesktopRect`, from the SDK's `Displays`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMDrawDesktopRect")] pub fn DMDrawDesktopRect(globalRect: *mut Rect);
}
/// `DMDrawDesktopRect`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMDrawDesktopRect(globalRect: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xABEB",
        a0 = in(reg) globalRect as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DMDrawDesktopRegion`, from the SDK's `Displays`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMDrawDesktopRegion")] pub fn DMDrawDesktopRegion(globalRgn: RgnHandle);
}
/// `DMDrawDesktopRegion`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMDrawDesktopRegion(globalRgn: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7003, 0xABEB",
        a0 = in(reg) globalRgn as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `DMBeginConfigureDisplays`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMBeginConfigureDisplays(displayState: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMBeginConfigureDisplays")] fn DMBeginConfigureDisplays(displayState: *mut Handle) -> u32; }
    let __r = DMBeginConfigureDisplays(displayState);
    __r as OSErr
}
/// `DMBeginConfigureDisplays`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMBeginConfigureDisplays(displayState: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0206, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMEndConfigureDisplays`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMEndConfigureDisplays(displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMEndConfigureDisplays")] fn DMEndConfigureDisplays(displayState: Handle) -> u32; }
    let __r = DMEndConfigureDisplays(displayState);
    __r as OSErr
}
/// `DMEndConfigureDisplays`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMEndConfigureDisplays(displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0207, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMAddDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMAddDisplay(newDevice: GDHandle, driver: INTEGER, mode: u32, reserved: u32, displayID: u32, displayComponent: Component, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMAddDisplay")] fn DMAddDisplay(newDevice: GDHandle, driver: INTEGER, mode: u32, reserved: u32, displayID: u32, displayComponent: Component, displayState: Handle) -> u32; }
    let __r = DMAddDisplay(newDevice, driver, mode, reserved, displayID, displayComponent, displayState);
    __r as OSErr
}
/// `DMAddDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMAddDisplay(newDevice: GDHandle, driver: INTEGER, mode: u32, reserved: u32, displayID: u32, displayComponent: Component, displayState: Handle) -> OSErr {
    let __a: [u32; 7] = [newDevice as usize as u32, driver as i32 as u32, mode as u32, reserved as u32, displayID as u32, displayComponent as usize as u32, displayState as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0D08, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMMoveDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMMoveDisplay(moveDevice: GDHandle, x: INTEGER, y: INTEGER, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMMoveDisplay")] fn DMMoveDisplay(moveDevice: GDHandle, x: INTEGER, y: INTEGER, displayState: Handle) -> u32; }
    let __r = DMMoveDisplay(moveDevice, x, y, displayState);
    __r as OSErr
}
/// `DMMoveDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMMoveDisplay(moveDevice: GDHandle, x: INTEGER, y: INTEGER, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0609, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) moveDevice as usize as u32,
        a1 = in(reg) x as u16,
        a2 = in(reg) y as u16,
        a3 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMDisableDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMDisableDisplay(disableDevice: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMDisableDisplay")] fn DMDisableDisplay(disableDevice: GDHandle, displayState: Handle) -> u32; }
    let __r = DMDisableDisplay(disableDevice, displayState);
    __r as OSErr
}
/// `DMDisableDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMDisableDisplay(disableDevice: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040A, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) disableDevice as usize as u32,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMEnableDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMEnableDisplay(enableDevice: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMEnableDisplay")] fn DMEnableDisplay(enableDevice: GDHandle, displayState: Handle) -> u32; }
    let __r = DMEnableDisplay(enableDevice, displayState);
    __r as OSErr
}
/// `DMEnableDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMEnableDisplay(enableDevice: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040B, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) enableDevice as usize as u32,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMRemoveDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMRemoveDisplay(removeDevice: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMRemoveDisplay")] fn DMRemoveDisplay(removeDevice: GDHandle, displayState: Handle) -> u32; }
    let __r = DMRemoveDisplay(removeDevice, displayState);
    __r as OSErr
}
/// `DMRemoveDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMRemoveDisplay(removeDevice: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040C, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) removeDevice as usize as u32,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetMainDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSetMainDisplay(newMainDevice: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSetMainDisplay")] fn DMSetMainDisplay(newMainDevice: GDHandle, displayState: Handle) -> u32; }
    let __r = DMSetMainDisplay(newMainDevice, displayState);
    __r as OSErr
}
/// `DMSetMainDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetMainDisplay(newMainDevice: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0410, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) newMainDevice as usize as u32,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetDisplayMode`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSetDisplayMode(theDevice: GDHandle, mode: u32, depthMode: *mut u32, reserved: u32, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSetDisplayMode")] fn DMSetDisplayMode(theDevice: GDHandle, mode: u32, depthMode: *mut u32, reserved: u32, displayState: Handle) -> u32; }
    let __r = DMSetDisplayMode(theDevice, mode, depthMode, reserved, displayState);
    __r as OSErr
}
/// `DMSetDisplayMode`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetDisplayMode(theDevice: GDHandle, mode: u32, depthMode: *mut u32, reserved: u32, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A11, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDevice as usize as u32,
        a1 = in(reg) mode as u32,
        a2 = in(reg) depthMode as usize as u32,
        a3 = in(reg) reserved as u32,
        a4 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMCheckDisplayMode`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMCheckDisplayMode(theDevice: GDHandle, mode: u32, depthMode: u32, switchFlags: *mut u32, reserved: u32, modeOk: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMCheckDisplayMode")] fn DMCheckDisplayMode(theDevice: GDHandle, mode: u32, depthMode: u32, switchFlags: *mut u32, reserved: u32, modeOk: *mut Boolean) -> u32; }
    let __r = DMCheckDisplayMode(theDevice, mode, depthMode, switchFlags, reserved, modeOk);
    __r as OSErr
}
/// `DMCheckDisplayMode`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMCheckDisplayMode(theDevice: GDHandle, mode: u32, depthMode: u32, switchFlags: *mut u32, reserved: u32, modeOk: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0C12, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDevice as usize as u32,
        a1 = in(reg) mode as u32,
        a2 = in(reg) depthMode as u32,
        a3 = in(reg) switchFlags as usize as u32,
        a4 = in(reg) reserved as u32,
        a5 = in(reg) modeOk as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDeskRegion`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDeskRegion(desktopRegion: *mut RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDeskRegion")] fn DMGetDeskRegion(desktopRegion: *mut RgnHandle) -> u32; }
    let __r = DMGetDeskRegion(desktopRegion);
    __r as OSErr
}
/// `DMGetDeskRegion`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDeskRegion(desktopRegion: *mut RgnHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0213, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desktopRegion as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMRemoveNotifyProc`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMRemoveNotifyProc(notificationProc: DMNotificationUPP, whichPSN: DMProcessInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMRemoveNotifyProc")] fn DMRemoveNotifyProc(notificationProc: DMNotificationUPP, whichPSN: DMProcessInfoPtr) -> u32; }
    let __r = DMRemoveNotifyProc(notificationProc, whichPSN);
    __r as OSErr
}
/// `DMRemoveNotifyProc`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMRemoveNotifyProc(notificationProc: DMNotificationUPP, whichPSN: DMProcessInfoPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0415, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) notificationProc as usize as u32,
        a1 = in(reg) whichPSN as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMQDIsMirroringCapable`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMQDIsMirroringCapable(qdIsMirroringCapable: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMQDIsMirroringCapable")] fn DMQDIsMirroringCapable(qdIsMirroringCapable: *mut Boolean) -> u32; }
    let __r = DMQDIsMirroringCapable(qdIsMirroringCapable);
    __r as OSErr
}
/// `DMQDIsMirroringCapable`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMQDIsMirroringCapable(qdIsMirroringCapable: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0216, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) qdIsMirroringCapable as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMCanMirrorNow`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMCanMirrorNow(canMirrorNow: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMCanMirrorNow")] fn DMCanMirrorNow(canMirrorNow: *mut Boolean) -> u32; }
    let __r = DMCanMirrorNow(canMirrorNow);
    __r as OSErr
}
/// `DMCanMirrorNow`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMCanMirrorNow(canMirrorNow: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0217, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) canMirrorNow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMIsMirroringOn`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMIsMirroringOn(isMirroringOn: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMIsMirroringOn")] fn DMIsMirroringOn(isMirroringOn: *mut Boolean) -> u32; }
    let __r = DMIsMirroringOn(isMirroringOn);
    __r as OSErr
}
/// `DMIsMirroringOn`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMIsMirroringOn(isMirroringOn: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0218, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) isMirroringOn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMMirrorDevices`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMMirrorDevices(gD1: GDHandle, gD2: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMMirrorDevices")] fn DMMirrorDevices(gD1: GDHandle, gD2: GDHandle, displayState: Handle) -> u32; }
    let __r = DMMirrorDevices(gD1, gD2, displayState);
    __r as OSErr
}
/// `DMMirrorDevices`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMMirrorDevices(gD1: GDHandle, gD2: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0619, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gD1 as usize as u32,
        a1 = in(reg) gD2 as usize as u32,
        a2 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMUnmirrorDevice`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMUnmirrorDevice(gDevice: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMUnmirrorDevice")] fn DMUnmirrorDevice(gDevice: GDHandle, displayState: Handle) -> u32; }
    let __r = DMUnmirrorDevice(gDevice, displayState);
    __r as OSErr
}
/// `DMUnmirrorDevice`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMUnmirrorDevice(gDevice: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x041A, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gDevice as usize as u32,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetNextMirroredDevice`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetNextMirroredDevice(gDevice: GDHandle, mirroredDevice: *mut GDHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetNextMirroredDevice")] fn DMGetNextMirroredDevice(gDevice: GDHandle, mirroredDevice: *mut GDHandle) -> u32; }
    let __r = DMGetNextMirroredDevice(gDevice, mirroredDevice);
    __r as OSErr
}
/// `DMGetNextMirroredDevice`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetNextMirroredDevice(gDevice: GDHandle, mirroredDevice: *mut GDHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x041B, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gDevice as usize as u32,
        a1 = in(reg) mirroredDevice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMBlockMirroring`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMBlockMirroring() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMBlockMirroring")] fn DMBlockMirroring() -> u32; }
    let __r = DMBlockMirroring();
    __r as OSErr
}
/// `DMBlockMirroring`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMBlockMirroring() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x701C, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMUnblockMirroring`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMUnblockMirroring() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMUnblockMirroring")] fn DMUnblockMirroring() -> u32; }
    let __r = DMUnblockMirroring();
    __r as OSErr
}
/// `DMUnblockMirroring`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMUnblockMirroring() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x701D, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDisplayMgrA5World`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDisplayMgrA5World(dmA5: *mut Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDisplayMgrA5World")] fn DMGetDisplayMgrA5World(dmA5: *mut Ptr) -> u32; }
    let __r = DMGetDisplayMgrA5World(dmA5);
    __r as OSErr
}
/// `DMGetDisplayMgrA5World`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDisplayMgrA5World(dmA5: *mut Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x021E, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dmA5 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDisplayIDByGDevice`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDisplayIDByGDevice(displayDevice: GDHandle, displayID: *mut DisplayIDType, failToMain: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDisplayIDByGDevice")] fn DMGetDisplayIDByGDevice(displayDevice: GDHandle, displayID: *mut DisplayIDType, failToMain: Boolean) -> u32; }
    let __r = DMGetDisplayIDByGDevice(displayDevice, displayID, failToMain);
    __r as OSErr
}
/// `DMGetDisplayIDByGDevice`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDisplayIDByGDevice(displayDevice: GDHandle, displayID: *mut DisplayIDType, failToMain: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x051F, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayDevice as usize as u32,
        a1 = in(reg) displayID as usize as u32,
        a2 = in(reg_data) failToMain as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetGDeviceByDisplayID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetGDeviceByDisplayID(displayID: DisplayIDType, displayDevice: *mut GDHandle, failToMain: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetGDeviceByDisplayID")] fn DMGetGDeviceByDisplayID(displayID: DisplayIDType, displayDevice: *mut GDHandle, failToMain: Boolean) -> u32; }
    let __r = DMGetGDeviceByDisplayID(displayID, displayDevice, failToMain);
    __r as OSErr
}
