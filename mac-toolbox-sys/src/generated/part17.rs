/// `PBFlushForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBFlushForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7058, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCloseForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseForkSync")] fn PBCloseForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBCloseForkSync(paramBlock);
    __r as OSErr
}
/// `PBCloseForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7059, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCloseForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseForkAsync")] pub fn PBCloseForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBCloseForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7059, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetForkCBInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetForkCBInfoSync(paramBlock: *mut FSForkCBInfoParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForkCBInfoSync")] fn PBGetForkCBInfoSync(paramBlock: *mut FSForkCBInfoParam) -> u32; }
    let __r = PBGetForkCBInfoSync(paramBlock);
    __r as OSErr
}
/// `PBGetForkCBInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForkCBInfoSync(paramBlock: *mut FSForkCBInfoParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x705A, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBGetForkCBInfoAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForkCBInfoAsync")] pub fn PBGetForkCBInfoAsync(paramBlock: *mut FSForkCBInfoParam);
}
/// `PBGetForkCBInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForkCBInfoAsync(paramBlock: *mut FSForkCBInfoParam) {
    ::core::arch::asm!(
        ".short 0x705A, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetVolumeInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVolumeInfoSync(paramBlock: *mut FSVolumeInfoParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVolumeInfoSync")] fn PBGetVolumeInfoSync(paramBlock: *mut FSVolumeInfoParam) -> u32; }
    let __r = PBGetVolumeInfoSync(paramBlock);
    __r as OSErr
}
/// `PBGetVolumeInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVolumeInfoSync(paramBlock: *mut FSVolumeInfoParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701D, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBGetVolumeInfoAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVolumeInfoAsync")] pub fn PBGetVolumeInfoAsync(paramBlock: *mut FSVolumeInfoParam);
}
/// `PBGetVolumeInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVolumeInfoAsync(paramBlock: *mut FSVolumeInfoParam) {
    ::core::arch::asm!(
        ".short 0x701D, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBSetVolumeInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetVolumeInfoSync(paramBlock: *mut FSVolumeInfoParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetVolumeInfoSync")] fn PBSetVolumeInfoSync(paramBlock: *mut FSVolumeInfoParam) -> u32; }
    let __r = PBSetVolumeInfoSync(paramBlock);
    __r as OSErr
}
/// `PBSetVolumeInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetVolumeInfoSync(paramBlock: *mut FSVolumeInfoParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701E, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBSetVolumeInfoAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetVolumeInfoAsync")] pub fn PBSetVolumeInfoAsync(paramBlock: *mut FSVolumeInfoParam);
}
/// `PBSetVolumeInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetVolumeInfoAsync(paramBlock: *mut FSVolumeInfoParam) {
    ::core::arch::asm!(
        ".short 0x701E, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetAltAccessSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetAltAccessSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7060, 0xA060",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetAltAccessAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetAltAccessAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7060, 0xA460",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetAltAccessSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetAltAccessSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7061, 0xA060",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetAltAccessAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetAltAccessAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7061, 0xA460",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHTrashVolumeCachesSync` (trap `0xA213`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHTrashVolumeCachesSync(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHTrashVolumeCachesSync")] fn PBHTrashVolumeCachesSync(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBHTrashVolumeCachesSync(paramBlock);
    __r as OSErr
}
/// `PBHTrashVolumeCachesSync` (trap `0xA213`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHTrashVolumeCachesSync(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA213",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBUnmountVolImmed` (trap `0xA20E`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBUnmountVolImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBUnmountVolImmed")] fn PBUnmountVolImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBUnmountVolImmed(paramBlock);
    __r as OSErr
}
/// `PBUnmountVolImmed` (trap `0xA20E`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBUnmountVolImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA20E",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBXGetVolInfoAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBXGetVolInfoAsync(paramBlock: XVolumeParamPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBXGetVolInfoAsync")] fn PBXGetVolInfoAsync(paramBlock: XVolumeParamPtr) -> u32; }
    let __r = PBXGetVolInfoAsync(paramBlock);
    __r as OSErr
}
/// `PBXGetVolInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBXGetVolInfoAsync(paramBlock: XVolumeParamPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7012, 0xA460",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBXGetVolInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBXGetVolInfoSync(paramBlock: XVolumeParamPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBXGetVolInfoSync")] fn PBXGetVolInfoSync(paramBlock: XVolumeParamPtr) -> u32; }
    let __r = PBXGetVolInfoSync(paramBlock);
    __r as OSErr
}
/// `PBXGetVolInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBXGetVolInfoSync(paramBlock: XVolumeParamPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7012, 0xA060",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `InitFT`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitFT() -> FTErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitFT")] fn InitFT() -> u32; }
    let __r = InitFT();
    __r as FTErr
}
/// `InitFT`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitFT() -> FTErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0201 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as FTErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTGetRefCon`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetRefCon")] pub fn FTGetRefCon(hFT: FTHandle) -> i32;
}
/// `FTGetRefCon`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetRefCon(hFT: FTHandle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0203, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTSetRefCon`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetRefCon")] pub fn FTSetRefCon(hFT: FTHandle, refCon: i32);
}
/// `FTSetRefCon`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetRefCon(hFT: FTHandle, refCon: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0202, a1: refCon as u32, a0: hFT as usize as u32 };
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
    /// `FTGetUserData`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetUserData")] pub fn FTGetUserData(hFT: FTHandle) -> i32;
}
/// `FTGetUserData`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetUserData(hFT: FTHandle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0205, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTSetUserData`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetUserData")] pub fn FTSetUserData(hFT: FTHandle, userData: i32);
}
/// `FTSetUserData`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetUserData(hFT: FTHandle, userData: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0204, a1: userData as u32, a0: hFT as usize as u32 };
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
    /// `FTGetToolName`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetToolName")] pub fn FTGetToolName(procID: INTEGER, name: *mut Byte);
}
/// `FTGetToolName`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetToolName(procID: INTEGER, name: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0206, a1: name as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `FTGetProcID`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTGetProcID(name: ConstStr255Param) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetProcID")] fn FTGetProcID(name: ConstStr255Param) -> u32; }
    let __r = FTGetProcID(name);
    __r as INTEGER
}
/// `FTGetProcID`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetProcID(name: ConstStr255Param) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0207, a0: name as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTNew`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTNew")] pub fn FTNew(procID: INTEGER, flags: FTFlags, sendProc: FileTransferSendProcUPP, recvProc: FileTransferReceiveProcUPP, readProc: FileTransferReadProcUPP, writeProc: FileTransferWriteProcUPP, environsProc: FileTransferEnvironsProcUPP, owner: WindowPtr, refCon: i32, userData: i32) -> FTHandle;
}
/// `FTNew`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTNew(procID: INTEGER, flags: FTFlags, sendProc: FileTransferSendProcUPP, recvProc: FileTransferReceiveProcUPP, readProc: FileTransferReadProcUPP, writeProc: FileTransferWriteProcUPP, environsProc: FileTransferEnvironsProcUPP, owner: WindowPtr, refCon: i32, userData: i32) -> FTHandle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a9: u32, a8: u32, a7: u32, a6: u32, a5: u32, a4: u32, a3: u32, a2: u32, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0208, a9: userData as u32, a8: refCon as u32, a7: owner as usize as u32, a6: environsProc as usize as u32, a5: writeProc as usize as u32, a4: readProc as usize as u32, a3: recvProc as usize as u32, a2: sendProc as usize as u32, a1: flags as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as FTHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTDispose`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTDispose")] pub fn FTDispose(hFT: FTHandle);
}
/// `FTDispose`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTDispose(hFT: FTHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0209, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `FTStart`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTStart(hFT: FTHandle, direction: FTDirection, fileInfo: *const SFReply) -> FTErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTStart")] fn FTStart(hFT: FTHandle, direction: FTDirection, fileInfo: *const SFReply) -> u32; }
    let __r = FTStart(hFT, direction, fileInfo);
    __r as FTErr
}
/// `FTStart`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTStart(hFT: FTHandle, direction: FTDirection, fileInfo: *const SFReply) -> FTErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x020B, a2: fileInfo as usize as u32, a1: direction as u16, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as FTErr
}

/// `FTAbort`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTAbort(hFT: FTHandle) -> FTErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTAbort")] fn FTAbort(hFT: FTHandle) -> u32; }
    let __r = FTAbort(hFT);
    __r as FTErr
}
/// `FTAbort`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTAbort(hFT: FTHandle) -> FTErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x020D, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as FTErr
}

/// `FTSend`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTSend(hFT: FTHandle, numFiles: INTEGER, pFSSpec: FSSpecArrayPtr, notifyProc: FileTransferNotificationUPP) -> FTErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSend")] fn FTSend(hFT: FTHandle, numFiles: INTEGER, pFSSpec: FSSpecArrayPtr, notifyProc: FileTransferNotificationUPP) -> u32; }
    let __r = FTSend(hFT, numFiles, pFSSpec, notifyProc);
    __r as FTErr
}
/// `FTSend`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSend(hFT: FTHandle, numFiles: INTEGER, pFSSpec: FSSpecArrayPtr, notifyProc: FileTransferNotificationUPP) -> FTErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u32, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0224, a3: notifyProc as usize as u32, a2: pFSSpec as usize as u32, a1: numFiles as u16, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as FTErr
}

/// `FTReceive`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTReceive(hFT: FTHandle, pFSSpec: FSSpecPtr, notifyProc: FileTransferNotificationUPP) -> FTErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTReceive")] fn FTReceive(hFT: FTHandle, pFSSpec: FSSpecPtr, notifyProc: FileTransferNotificationUPP) -> u32; }
    let __r = FTReceive(hFT, pFSSpec, notifyProc);
    __r as FTErr
}
/// `FTReceive`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTReceive(hFT: FTHandle, pFSSpec: FSSpecPtr, notifyProc: FileTransferNotificationUPP) -> FTErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0225, a2: notifyProc as usize as u32, a1: pFSSpec as usize as u32, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as FTErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTExec`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTExec")] pub fn FTExec(hFT: FTHandle);
}
/// `FTExec`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTExec(hFT: FTHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x020A, a0: hFT as usize as u32 };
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
    /// `FTActivate`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTActivate")] pub fn FTActivate(hFT: FTHandle, activate: Boolean);
}
/// `FTActivate`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTActivate(hFT: FTHandle, activate: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x0220, a1: activate as u8, p1: 0, a0: hFT as usize as u32 };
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
    /// `FTResume`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTResume")] pub fn FTResume(hFT: FTHandle, resume: Boolean);
}
/// `FTResume`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTResume(hFT: FTHandle, resume: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x020E, a1: resume as u8, p1: 0, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `FTMenu`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTMenu(hFT: FTHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTMenu")] fn FTMenu(hFT: FTHandle, menuID: INTEGER, item: INTEGER) -> u32; }
    let __r = FTMenu(hFT, menuID, item);
    __r as Boolean
}
/// `FTMenu`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTMenu(hFT: FTHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x021F, a2: item as u16, a1: menuID as u16, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

/// `FTChoose`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTChoose(hFT: *mut FTHandle, where_: Point, idle: FileTransferChooseIdleUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTChoose")] fn FTChoose(hFT: *mut FTHandle, where_: Point, idle: FileTransferChooseIdleUPP) -> u32; }
    let __r = FTChoose(hFT, where_, idle);
    __r as INTEGER
}
/// `FTChoose`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTChoose(hFT: *mut FTHandle, where_: Point, idle: FileTransferChooseIdleUPP) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x021C, a2: idle as usize as u32, a1: where_ as u32, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTEvent`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTEvent")] pub fn FTEvent(hFT: FTHandle, theEvent: *const EventRecord);
}
/// `FTEvent`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTEvent(hFT: FTHandle, theEvent: *const EventRecord) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x021D, a1: theEvent as usize as u32, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `FTValidate`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTValidate(hFT: FTHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTValidate")] fn FTValidate(hFT: FTHandle) -> u32; }
    let __r = FTValidate(hFT);
    __r as Boolean
}
/// `FTValidate`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTValidate(hFT: FTHandle) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x020F, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTDefault`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTDefault")] pub fn FTDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean);
}
/// `FTDefault`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u8, p2: u8, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0210, a2: allocate as u8, p2: 0, a1: procID as u16, a0: theConfig as usize as u32 };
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
    /// `FTSetupPreflight`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetupPreflight")] pub fn FTSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle;
}
/// `FTSetupPreflight`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0211, a1: magicCookie as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTSetupSetup`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetupSetup")] pub fn FTSetupSetup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32);
}
/// `FTSetupSetup`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetupSetup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0212, a4: magicCookie as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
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
    /// `FTSetupItem`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetupItem")] pub fn FTSetupItem(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32);
}
/// `FTSetupItem`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetupItem(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0214, a5: magicCookie as usize as u32, a4: theItem as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `FTSetupFilter`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetupFilter")] fn FTSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> u32; }
    let __r = FTSetupFilter(procID, theConfig, count, theDialog, theEvent, theItem, magicCookie);
    __r as Boolean
}
/// `FTSetupFilter`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a6: u32, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0213, a6: magicCookie as usize as u32, a5: theItem as usize as u32, a4: theEvent as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTSetupXCleanup`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetupXCleanup")] pub fn FTSetupXCleanup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32);
}
/// `FTSetupXCleanup`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetupXCleanup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a5: u32, a4: u8, p4: u8, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0222, a5: magicCookie as usize as u32, a4: OKed as u8, p4: 0, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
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
    /// `FTSetupPostflight`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetupPostflight")] pub fn FTSetupPostflight(procID: INTEGER);
}
/// `FTSetupPostflight`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetupPostflight(procID: INTEGER) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u16 }
    let mut __pb = __Pb { sel: 0x021E, a0: procID as u16 };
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
    /// `FTGetConfig`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetConfig")] pub fn FTGetConfig(hFT: FTHandle) -> Ptr;
}
/// `FTGetConfig`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetConfig(hFT: FTHandle) -> Ptr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0216, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

/// `FTSetConfig`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTSetConfig(hFT: FTHandle, thePtr: *const c_void) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTSetConfig")] fn FTSetConfig(hFT: FTHandle, thePtr: *const c_void) -> u32; }
    let __r = FTSetConfig(hFT, thePtr);
    __r as INTEGER
}
/// `FTSetConfig`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTSetConfig(hFT: FTHandle, thePtr: *const c_void) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0217, a1: thePtr as usize as u32, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `FTIntlToEnglish`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTIntlToEnglish(hFT: FTHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTIntlToEnglish")] fn FTIntlToEnglish(hFT: FTHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = FTIntlToEnglish(hFT, inputPtr, outputPtr, language);
    __r as OSErr
}
/// `FTIntlToEnglish`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTIntlToEnglish(hFT: FTHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0218, a3: language as u16, a2: outputPtr as usize as u32, a1: inputPtr as usize as u32, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

/// `FTEnglishToIntl`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTEnglishToIntl(hFT: FTHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTEnglishToIntl")] fn FTEnglishToIntl(hFT: FTHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = FTEnglishToIntl(hFT, inputPtr, outputPtr, language);
    __r as OSErr
}
/// `FTEnglishToIntl`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTEnglishToIntl(hFT: FTHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0219, a3: language as u16, a2: outputPtr as usize as u32, a1: inputPtr as usize as u32, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTGetVersion`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetVersion")] pub fn FTGetVersion(hFT: FTHandle) -> Handle;
}
/// `FTGetVersion`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetVersion(hFT: FTHandle) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x021A, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `FTGetFTVersion`, from the SDK's `FileTransfers`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FTGetFTVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetFTVersion")] fn FTGetFTVersion() -> u32; }
    let __r = FTGetFTVersion();
    __r as INTEGER
}
/// `FTGetFTVersion`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetFTVersion() -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x021B };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FTGetErrorString`, from the SDK's `FileTransfers`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FTGetErrorString")] pub fn FTGetErrorString(hFT: FTHandle, id: INTEGER, errMsg: *mut Byte);
}
/// `FTGetErrorString`, from the SDK's `FileTransfers`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FTGetErrorString(hFT: FTHandle, id: INTEGER, errMsg: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0223, a2: errMsg as usize as u32, a1: id as u16, a0: hFT as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `FBCCreateSearchSession`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCCreateSearchSession(searchSession: *mut FBCSearchSession) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCCreateSearchSession")] fn FBCCreateSearchSession(searchSession: *mut FBCSearchSession) -> u32; }
    let __r = FBCCreateSearchSession(searchSession);
    __r as OSErr
}

/// `FBCDestroySearchSession`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCDestroySearchSession(theSession: FBCSearchSession) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCDestroySearchSession")] fn FBCDestroySearchSession(theSession: FBCSearchSession) -> u32; }
    let __r = FBCDestroySearchSession(theSession);
    __r as OSErr
}

/// `FBCCloneSearchSession`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCCloneSearchSession(original: FBCSearchSession, clone: *mut FBCSearchSession) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCCloneSearchSession")] fn FBCCloneSearchSession(original: FBCSearchSession, clone: *mut FBCSearchSession) -> u32; }
    let __r = FBCCloneSearchSession(original, clone);
    __r as OSErr
}

/// `FBCAddAllVolumesToSession`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCAddAllVolumesToSession(theSession: FBCSearchSession, includeRemote: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCAddAllVolumesToSession")] fn FBCAddAllVolumesToSession(theSession: FBCSearchSession, includeRemote: Boolean) -> u32; }
    let __r = FBCAddAllVolumesToSession(theSession, includeRemote);
    __r as OSErr
}

/// `FBCSetSessionVolumes`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCSetSessionVolumes(theSession: FBCSearchSession, vRefNums: *const SInt16, numVolumes: UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCSetSessionVolumes")] fn FBCSetSessionVolumes(theSession: FBCSearchSession, vRefNums: *const SInt16, numVolumes: UInt16) -> u32; }
    let __r = FBCSetSessionVolumes(theSession, vRefNums, numVolumes);
    __r as OSErr
}

/// `FBCAddVolumeToSession`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCAddVolumeToSession(theSession: FBCSearchSession, vRefNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCAddVolumeToSession")] fn FBCAddVolumeToSession(theSession: FBCSearchSession, vRefNum: SInt16) -> u32; }
    let __r = FBCAddVolumeToSession(theSession, vRefNum);
    __r as OSErr
}

/// `FBCRemoveVolumeFromSession`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCRemoveVolumeFromSession(theSession: FBCSearchSession, vRefNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCRemoveVolumeFromSession")] fn FBCRemoveVolumeFromSession(theSession: FBCSearchSession, vRefNum: SInt16) -> u32; }
    let __r = FBCRemoveVolumeFromSession(theSession, vRefNum);
    __r as OSErr
}

/// `FBCGetSessionVolumeCount`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetSessionVolumeCount(theSession: FBCSearchSession, count: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetSessionVolumeCount")] fn FBCGetSessionVolumeCount(theSession: FBCSearchSession, count: *mut UInt16) -> u32; }
    let __r = FBCGetSessionVolumeCount(theSession, count);
    __r as OSErr
}

/// `FBCGetSessionVolumes`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetSessionVolumes(theSession: FBCSearchSession, vRefNums: *mut SInt16, numVolumes: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetSessionVolumes")] fn FBCGetSessionVolumes(theSession: FBCSearchSession, vRefNums: *mut SInt16, numVolumes: *mut UInt16) -> u32; }
    let __r = FBCGetSessionVolumes(theSession, vRefNums, numVolumes);
    __r as OSErr
}

/// `FBCDoQuerySearch`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCDoQuerySearch(theSession: FBCSearchSession, queryText: *mut c_char, targetDirs: *const FSSpec, numTargets: UInt32, maxHits: UInt32, maxHitWords: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCDoQuerySearch")] fn FBCDoQuerySearch(theSession: FBCSearchSession, queryText: *mut c_char, targetDirs: *const FSSpec, numTargets: UInt32, maxHits: UInt32, maxHitWords: UInt32) -> u32; }
    let __r = FBCDoQuerySearch(theSession, queryText, targetDirs, numTargets, maxHits, maxHitWords);
    __r as OSErr
}

/// `FBCDoExampleSearch`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCDoExampleSearch(theSession: FBCSearchSession, exampleHitNums: *const UInt32, numExamples: UInt32, targetDirs: *const FSSpec, numTargets: UInt32, maxHits: UInt32, maxHitWords: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCDoExampleSearch")] fn FBCDoExampleSearch(theSession: FBCSearchSession, exampleHitNums: *const UInt32, numExamples: UInt32, targetDirs: *const FSSpec, numTargets: UInt32, maxHits: UInt32, maxHitWords: UInt32) -> u32; }
    let __r = FBCDoExampleSearch(theSession, exampleHitNums, numExamples, targetDirs, numTargets, maxHits, maxHitWords);
    __r as OSErr
}

/// `FBCBlindExampleSearch`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCBlindExampleSearch(examples: *mut FSSpec, numExamples: UInt32, targetDirs: *const FSSpec, numTargets: UInt32, maxHits: UInt32, maxHitWords: UInt32, allIndexes: Boolean, includeRemote: Boolean, theSession: *mut FBCSearchSession) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCBlindExampleSearch")] fn FBCBlindExampleSearch(examples: *mut FSSpec, numExamples: UInt32, targetDirs: *const FSSpec, numTargets: UInt32, maxHits: UInt32, maxHitWords: UInt32, allIndexes: Boolean, includeRemote: Boolean, theSession: *mut FBCSearchSession) -> u32; }
    let __r = FBCBlindExampleSearch(examples, numExamples, targetDirs, numTargets, maxHits, maxHitWords, allIndexes, includeRemote, theSession);
    __r as OSErr
}

/// `FBCGetHitCount`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetHitCount(theSession: FBCSearchSession, count: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetHitCount")] fn FBCGetHitCount(theSession: FBCSearchSession, count: *mut UInt32) -> u32; }
    let __r = FBCGetHitCount(theSession, count);
    __r as OSErr
}

/// `FBCGetHitDocument`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetHitDocument(theSession: FBCSearchSession, hitNumber: UInt32, theDocument: *mut FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetHitDocument")] fn FBCGetHitDocument(theSession: FBCSearchSession, hitNumber: UInt32, theDocument: *mut FSSpec) -> u32; }
    let __r = FBCGetHitDocument(theSession, hitNumber, theDocument);
    __r as OSErr
}

/// `FBCGetHitScore`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetHitScore(theSession: FBCSearchSession, hitNumber: UInt32, score: *mut f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetHitScore")] fn FBCGetHitScore(theSession: FBCSearchSession, hitNumber: UInt32, score: *mut f32) -> u32; }
    let __r = FBCGetHitScore(theSession, hitNumber, score);
    __r as OSErr
}

/// `FBCGetMatchedWords`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetMatchedWords(theSession: FBCSearchSession, hitNumber: UInt32, wordCount: *mut UInt32, list: *mut FBCWordList) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetMatchedWords")] fn FBCGetMatchedWords(theSession: FBCSearchSession, hitNumber: UInt32, wordCount: *mut UInt32, list: *mut FBCWordList) -> u32; }
    let __r = FBCGetMatchedWords(theSession, hitNumber, wordCount, list);
    __r as OSErr
}

/// `FBCGetTopicWords`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCGetTopicWords(theSession: FBCSearchSession, hitNumber: UInt32, wordCount: *mut UInt32, list: *mut FBCWordList) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCGetTopicWords")] fn FBCGetTopicWords(theSession: FBCSearchSession, hitNumber: UInt32, wordCount: *mut UInt32, list: *mut FBCWordList) -> u32; }
    let __r = FBCGetTopicWords(theSession, hitNumber, wordCount, list);
    __r as OSErr
}

/// `FBCDestroyWordList`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCDestroyWordList(theList: FBCWordList, wordCount: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCDestroyWordList")] fn FBCDestroyWordList(theList: FBCWordList, wordCount: UInt32) -> u32; }
    let __r = FBCDestroyWordList(theList, wordCount);
    __r as OSErr
}

/// `FBCReleaseSessionHits`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCReleaseSessionHits(theSession: FBCSearchSession) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCReleaseSessionHits")] fn FBCReleaseSessionHits(theSession: FBCSearchSession) -> u32; }
    let __r = FBCReleaseSessionHits(theSession);
    __r as OSErr
}

/// `FBCSummarize`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCSummarize(inBuf: *mut c_void, inLength: UInt32, outBuf: *mut c_void, outLength: *mut UInt32, numSentences: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCSummarize")] fn FBCSummarize(inBuf: *mut c_void, inLength: UInt32, outBuf: *mut c_void, outLength: *mut UInt32, numSentences: *mut UInt32) -> u32; }
    let __r = FBCSummarize(inBuf, inLength, outBuf, outLength, numSentences);
    __r as OSErr
}

/// `FBCVolumeIsIndexed`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCVolumeIsIndexed(theVRefNum: SInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCVolumeIsIndexed")] fn FBCVolumeIsIndexed(theVRefNum: SInt16) -> u32; }
    let __r = FBCVolumeIsIndexed(theVRefNum);
    __r as Boolean
}

/// `FBCVolumeIsRemote`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCVolumeIsRemote(theVRefNum: SInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCVolumeIsRemote")] fn FBCVolumeIsRemote(theVRefNum: SInt16) -> u32; }
    let __r = FBCVolumeIsRemote(theVRefNum);
    __r as Boolean
}

/// `FBCVolumeIndexTimeStamp`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCVolumeIndexTimeStamp(theVRefNum: SInt16, timeStamp: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCVolumeIndexTimeStamp")] fn FBCVolumeIndexTimeStamp(theVRefNum: SInt16, timeStamp: *mut UInt32) -> u32; }
    let __r = FBCVolumeIndexTimeStamp(theVRefNum, timeStamp);
    __r as OSErr
}

/// `FBCVolumeIndexPhysicalSize`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCVolumeIndexPhysicalSize(theVRefNum: SInt16, size: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCVolumeIndexPhysicalSize")] fn FBCVolumeIndexPhysicalSize(theVRefNum: SInt16, size: *mut UInt32) -> u32; }
    let __r = FBCVolumeIndexPhysicalSize(theVRefNum, size);
    __r as OSErr
}

/// `FBCIndexItems`, from the SDK's `FindByContent`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FBCIndexItems(theItems: FSSpecArrayPtr, itemCount: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCIndexItems")] fn FBCIndexItems(theItems: FSSpecArrayPtr, itemCount: UInt32) -> u32; }
    let __r = FBCIndexItems(theItems, itemCount);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FBCSetHeapReservation`, from the SDK's `FindByContent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCSetHeapReservation")] pub fn FBCSetHeapReservation(bytes: UInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FBCSetCallback`, from the SDK's `FindByContent`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FBCSetCallback")] pub fn FBCSetCallback(fn_: FBCCallbackProcPtr, data: *mut c_void);
}

/// `PBDTGetPath`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetPath(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetPath")] fn PBDTGetPath(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetPath(dtp);
    __r as OSErr
}
/// `PBDTGetPath`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetPath(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7020, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTCloseDown`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTCloseDown(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTCloseDown")] fn PBDTCloseDown(dtp: DTPBPtr) -> u32; }
    let __r = PBDTCloseDown(dtp);
    __r as OSErr
}
/// `PBDTCloseDown`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTCloseDown(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7021, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTAddIconSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTAddIconSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTAddIconSync")] fn PBDTAddIconSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTAddIconSync(dtp);
    __r as OSErr
}
/// `PBDTAddIconSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTAddIconSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7022, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTAddIconAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTAddIconAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTAddIconAsync")] fn PBDTAddIconAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTAddIconAsync(dtp);
    __r as OSErr
}
/// `PBDTAddIconAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTAddIconAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7022, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetIconSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetIconSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetIconSync")] fn PBDTGetIconSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetIconSync(dtp);
    __r as OSErr
}
/// `PBDTGetIconSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetIconSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7023, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetIconAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetIconAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetIconAsync")] fn PBDTGetIconAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetIconAsync(dtp);
    __r as OSErr
}
/// `PBDTGetIconAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetIconAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7023, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetIconInfoSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetIconInfoSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetIconInfoSync")] fn PBDTGetIconInfoSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetIconInfoSync(dtp);
    __r as OSErr
}
/// `PBDTGetIconInfoSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetIconInfoSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7024, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetIconInfoAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetIconInfoAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetIconInfoAsync")] fn PBDTGetIconInfoAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetIconInfoAsync(dtp);
    __r as OSErr
}
/// `PBDTGetIconInfoAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetIconInfoAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7024, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTAddAPPLSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTAddAPPLSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTAddAPPLSync")] fn PBDTAddAPPLSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTAddAPPLSync(dtp);
    __r as OSErr
}
/// `PBDTAddAPPLSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTAddAPPLSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7025, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTAddAPPLAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTAddAPPLAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTAddAPPLAsync")] fn PBDTAddAPPLAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTAddAPPLAsync(dtp);
    __r as OSErr
}
/// `PBDTAddAPPLAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTAddAPPLAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7025, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTRemoveAPPLSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTRemoveAPPLSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTRemoveAPPLSync")] fn PBDTRemoveAPPLSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTRemoveAPPLSync(dtp);
    __r as OSErr
}
/// `PBDTRemoveAPPLSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTRemoveAPPLSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7026, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTRemoveAPPLAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTRemoveAPPLAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTRemoveAPPLAsync")] fn PBDTRemoveAPPLAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTRemoveAPPLAsync(dtp);
    __r as OSErr
}
/// `PBDTRemoveAPPLAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTRemoveAPPLAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7026, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetAPPLSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetAPPLSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetAPPLSync")] fn PBDTGetAPPLSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetAPPLSync(dtp);
    __r as OSErr
}
/// `PBDTGetAPPLSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetAPPLSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7027, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetAPPLAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetAPPLAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetAPPLAsync")] fn PBDTGetAPPLAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetAPPLAsync(dtp);
    __r as OSErr
}
/// `PBDTGetAPPLAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetAPPLAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7027, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTSetCommentSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTSetCommentSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTSetCommentSync")] fn PBDTSetCommentSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTSetCommentSync(dtp);
    __r as OSErr
}
/// `PBDTSetCommentSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTSetCommentSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7028, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTSetCommentAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTSetCommentAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTSetCommentAsync")] fn PBDTSetCommentAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTSetCommentAsync(dtp);
    __r as OSErr
}
/// `PBDTSetCommentAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTSetCommentAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7028, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTRemoveCommentSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTRemoveCommentSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTRemoveCommentSync")] fn PBDTRemoveCommentSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTRemoveCommentSync(dtp);
    __r as OSErr
}
/// `PBDTRemoveCommentSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTRemoveCommentSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7029, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTRemoveCommentAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTRemoveCommentAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTRemoveCommentAsync")] fn PBDTRemoveCommentAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTRemoveCommentAsync(dtp);
    __r as OSErr
}
/// `PBDTRemoveCommentAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTRemoveCommentAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7029, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetCommentSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetCommentSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetCommentSync")] fn PBDTGetCommentSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetCommentSync(dtp);
    __r as OSErr
}
/// `PBDTGetCommentSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetCommentSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702A, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetCommentAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetCommentAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetCommentAsync")] fn PBDTGetCommentAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetCommentAsync(dtp);
    __r as OSErr
}
/// `PBDTGetCommentAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetCommentAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702A, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTFlushSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTFlushSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTFlushSync")] fn PBDTFlushSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTFlushSync(dtp);
    __r as OSErr
}
/// `PBDTFlushSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTFlushSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702B, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTFlushAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTFlushAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTFlushAsync")] fn PBDTFlushAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTFlushAsync(dtp);
    __r as OSErr
}
/// `PBDTFlushAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTFlushAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702B, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTResetSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTResetSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTResetSync")] fn PBDTResetSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTResetSync(dtp);
    __r as OSErr
}
/// `PBDTResetSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTResetSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702C, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTResetAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTResetAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTResetAsync")] fn PBDTResetAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTResetAsync(dtp);
    __r as OSErr
}
/// `PBDTResetAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTResetAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702C, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetInfoSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetInfoSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetInfoSync")] fn PBDTGetInfoSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetInfoSync(dtp);
    __r as OSErr
}
/// `PBDTGetInfoSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetInfoSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702D, 0xA260",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTGetInfoAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTGetInfoAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTGetInfoAsync")] fn PBDTGetInfoAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTGetInfoAsync(dtp);
    __r as OSErr
}
/// `PBDTGetInfoAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTGetInfoAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702D, 0xA660",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTOpenInform`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTOpenInform(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTOpenInform")] fn PBDTOpenInform(dtp: DTPBPtr) -> u32; }
    let __r = PBDTOpenInform(dtp);
    __r as OSErr
}
/// `PBDTOpenInform`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTOpenInform(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702E, 0xA060",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTDeleteSync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTDeleteSync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTDeleteSync")] fn PBDTDeleteSync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTDeleteSync(dtp);
    __r as OSErr
}
/// `PBDTDeleteSync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTDeleteSync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702F, 0xA060",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBDTDeleteAsync`, from the SDK's `Finder`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDTDeleteAsync(dtp: DTPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDTDeleteAsync")] fn PBDTDeleteAsync(dtp: DTPBPtr) -> u32; }
    let __r = PBDTDeleteAsync(dtp);
    __r as OSErr
}
/// `PBDTDeleteAsync`, from the SDK's `Finder`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDTDeleteAsync(dtp: DTPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702F, 0xA460",
        inout("a0") dtp as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitFonts` (trap `0xA8FE`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitFonts")] pub fn InitFonts();
}
/// `InitFonts` (trap `0xA8FE`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitFonts() {
    ::core::arch::asm!(
        ".short 0xA8FE",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetFontName` (trap `0xA8FF`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFontName")] pub fn GetFontName(fnum: INTEGER, fnam: StringPtr);
}
/// `GetFontName` (trap `0xA8FF`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFontName(fnum: INTEGER, fnam: StringPtr) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA8FF",
        a0 = in(reg) fnum as u16,
        a1 = in(reg) fnam as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetFNum` (trap `0xA900`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFNum")] pub fn GetFNum(fnam: ConstStringPtr, fnum: *mut INTEGER);
}
/// `GetFNum` (trap `0xA900`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFNum(fnam: ConstStringPtr, fnum: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA900",
        a0 = in(reg) fnam as usize as u32,
        a1 = in(reg) fnum as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `RealFont` (trap `0xA902`), from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RealFont(fnum: INTEGER, sz: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RealFont")] fn RealFont(fnum: INTEGER, sz: INTEGER) -> u32; }
    let __r = RealFont(fnum, sz);
    __r as Boolean
}
/// `RealFont` (trap `0xA902`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RealFont(fnum: INTEGER, sz: INTEGER) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA902",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fnum as u16,
        a1 = in(reg) sz as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetFontLock` (trap `0xA903`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFontLock")] pub fn SetFontLock(lflag: Boolean);
}
/// `SetFontLock` (trap `0xA903`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetFontLock(lflag: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0xA903",
        a0 = in(reg_data) lflag as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMSwapFont` (trap `0xA901`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMSwapFont")] pub fn FMSwapFont(fmip: *mut FMInput) -> FMOutPtr;
}
/// `FMSwapFont` (trap `0xA901`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FMSwapFont(fmip: *mut FMInput) -> FMOutPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA901",
        "move.l (%sp)+, %d0",
        a0 = in(reg) fmip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as FMOutPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FontMetrics` (trap `0xA835`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FontMetrics")] pub fn FontMetrics(metrp: *mut FMetricRec);
}
/// `FontMetrics` (trap `0xA835`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FontMetrics(metrp: *mut FMetricRec) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA835",
        a0 = in(reg) metrp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetFScaleDisable` (trap `0xA834`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFScaleDisable")] pub fn SetFScaleDisable(disable: Boolean);
}
/// `SetFScaleDisable` (trap `0xA834`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetFScaleDisable(disable: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0xA834",
        a0 = in(reg_data) disable as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetFractEnable` (trap `0xA814`), from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFractEnable")] pub fn SetFractEnable(enable: Boolean);
}
/// `SetFractEnable` (trap `0xA814`), from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetFractEnable(enable: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0xA814",
        a0 = in(reg_data) enable as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetOutlinePreferred`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetOutlinePreferred")] pub fn SetOutlinePreferred(_outline_perferred_p: Boolean);
}
/// `SetOutlinePreferred`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetOutlinePreferred(_outline_perferred_p: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0x7001, 0xA854",
        a0 = in(reg_data) _outline_perferred_p as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetOutlinePreferred`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetOutlinePreferred() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetOutlinePreferred")] fn GetOutlinePreferred() -> u32; }
    let __r = GetOutlinePreferred();
    __r as Boolean
}
/// `GetOutlinePreferred`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetOutlinePreferred() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7009, 0xA854",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `IsOutline`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsOutline(numer: Point, denom: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsOutline")] fn IsOutline(numer: Point, denom: Point) -> u32; }
    let __r = IsOutline(numer, denom);
    __r as Boolean
}
/// `IsOutline`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsOutline(numer: Point, denom: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7000, 0xA854",
        "move.w (%sp)+, %d0",
        a0 = in(reg) numer as u32,
        a1 = in(reg) denom as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `OutlineMetrics`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OutlineMetrics(byte_count: i16, text: Ptr, numer: Point, denom: Point, y_max: *mut i16, y_min: *mut i16, aw_array: *mut Fixed, lsb_array: *mut Fixed, bounds_array: *mut Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OutlineMetrics")] fn OutlineMetrics(byte_count: i16, text: Ptr, numer: Point, denom: Point, y_max: *mut i16, y_min: *mut i16, aw_array: *mut Fixed, lsb_array: *mut Fixed, bounds_array: *mut Rect) -> u32; }
    let __r = OutlineMetrics(byte_count, text, numer, denom, y_max, y_min, aw_array, lsb_array, bounds_array);
    __r as OSErr
}
/// `OutlineMetrics`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OutlineMetrics(byte_count: i16, text: Ptr, numer: Point, denom: Point, y_max: *mut i16, y_min: *mut i16, aw_array: *mut Fixed, lsb_array: *mut Fixed, bounds_array: *mut Rect) -> OSErr {
    let __a: [u32; 9] = [byte_count as i32 as u32, text as usize as u32, numer as u32, denom as u32, y_max as usize as u32, y_min as usize as u32, aw_array as usize as u32, lsb_array as usize as u32, bounds_array as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w (2,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x7008, 0xA854",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPreserveGlyph`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPreserveGlyph")] pub fn SetPreserveGlyph(preserve_glyph: Boolean);
}
/// `SetPreserveGlyph`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPreserveGlyph(preserve_glyph: Boolean) {
    ::core::arch::asm!(
        "move.b {a0}, -(%sp)",
        ".short 0x700A, 0xA854",
        a0 = in(reg_data) preserve_glyph as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetPreserveGlyph`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPreserveGlyph() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPreserveGlyph")] fn GetPreserveGlyph() -> u32; }
    let __r = GetPreserveGlyph();
    __r as Boolean
}
/// `GetPreserveGlyph`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPreserveGlyph() -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x700B, 0xA854",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `FlushFonts`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlushFonts() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushFonts")] fn FlushFonts() -> u32; }
    let __r = FlushFonts();
    __r as OSErr
}
/// `FlushFonts`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushFonts() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x700C, 0xA854",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSysFont`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSysFont() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSysFont")] fn GetSysFont() -> u32; }
    let __r = GetSysFont();
    __r as INTEGER
}
/// `GetSysFont`, from the SDK's `FontMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetSysFont() -> INTEGER {
    extern "C" { fn __mtb_GetSysFont() -> u32; }
    let __r = __mtb_GetSysFont();
    (__r as u16) as INTEGER
}

/// `GetAppFont`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetAppFont() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetAppFont")] fn GetAppFont() -> u32; }
    let __r = GetAppFont();
    __r as INTEGER
}
/// `GetAppFont`, from the SDK's `FontMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetAppFont() -> INTEGER {
    extern "C" { fn __mtb_GetAppFont() -> u32; }
    let __r = __mtb_GetAppFont();
    (__r as u16) as INTEGER
}

/// `GetDefFontSize`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDefFontSize() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDefFontSize")] fn GetDefFontSize() -> u32; }
    let __r = GetDefFontSize();
    __r as INTEGER
}
/// `GetDefFontSize`, from the SDK's `FontMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetDefFontSize() -> INTEGER {
    extern "C" { fn __mtb_GetDefFontSize() -> u32; }
    let __r = __mtb_GetDefFontSize();
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetAntiAliasedTextEnabled`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetAntiAliasedTextEnabled")] pub fn SetAntiAliasedTextEnabled(iEnable: Boolean, iMinFontSize: SInt16) -> OSStatus;
}
/// `SetAntiAliasedTextEnabled`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetAntiAliasedTextEnabled(iEnable: Boolean, iMinFontSize: SInt16) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.b {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7011, 0xA854",
        "move.l (%sp)+, %d0",
        a0 = in(reg_data) iEnable as u8,
        a1 = in(reg) iMinFontSize as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

/// `IsAntiAliasedTextEnabled`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsAntiAliasedTextEnabled(oMinFontSize: *mut SInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsAntiAliasedTextEnabled")] fn IsAntiAliasedTextEnabled(oMinFontSize: *mut SInt16) -> u32; }
    let __r = IsAntiAliasedTextEnabled(oMinFontSize);
    __r as Boolean
}
/// `IsAntiAliasedTextEnabled`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsAntiAliasedTextEnabled(oMinFontSize: *mut SInt16) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7012, 0xA854",
        "move.w (%sp)+, %d0",
        a0 = in(reg) oMinFontSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QDTextBounds`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QDTextBounds")] pub fn QDTextBounds(byteCount: INTEGER, textAddr: *const c_void, bounds: *mut Rect);
}
/// `QDTextBounds`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn QDTextBounds(byteCount: INTEGER, textAddr: *const c_void, bounds: *mut Rect) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7013, 0xA854",
        a0 = in(reg) byteCount as u16,
        a1 = in(reg) textAddr as usize as u32,
        a2 = in(reg) bounds as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FetchFontInfo`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FetchFontInfo(fontID: SInt16, fontSize: SInt16, fontStyle: SInt16, info: *mut FontInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FetchFontInfo")] fn FetchFontInfo(fontID: SInt16, fontSize: SInt16, fontStyle: SInt16, info: *mut FontInfo) -> u32; }
    let __r = FetchFontInfo(fontID, fontSize, fontStyle, info);
    __r as OSErr
}
/// `FetchFontInfo`, from the SDK's `FontMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FetchFontInfo(fontID: SInt16, fontSize: SInt16, fontStyle: SInt16, info: *mut FontInfo) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7014, 0xA854",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fontID as u16,
        a1 = in(reg) fontSize as u16,
        a2 = in(reg) fontStyle as u16,
        a3 = in(reg) info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMCreateFontFamilyIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMCreateFontFamilyIterator")] pub fn FMCreateFontFamilyIterator(iFilter: *const FMFilter, iRefCon: *mut c_void, iOptions: OptionBits, ioIterator: *mut FMFontFamilyIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMDisposeFontFamilyIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMDisposeFontFamilyIterator")] pub fn FMDisposeFontFamilyIterator(ioIterator: *mut FMFontFamilyIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMResetFontFamilyIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMResetFontFamilyIterator")] pub fn FMResetFontFamilyIterator(iFilter: *const FMFilter, iRefCon: *mut c_void, iOptions: OptionBits, ioIterator: *mut FMFontFamilyIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetNextFontFamily`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetNextFontFamily")] pub fn FMGetNextFontFamily(ioIterator: *mut FMFontFamilyIterator, oFontFamily: *mut FMFontFamily) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMCreateFontIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMCreateFontIterator")] pub fn FMCreateFontIterator(iFilter: *const FMFilter, iRefCon: *mut c_void, iOptions: OptionBits, ioIterator: *mut FMFontIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMDisposeFontIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMDisposeFontIterator")] pub fn FMDisposeFontIterator(ioIterator: *mut FMFontIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMResetFontIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMResetFontIterator")] pub fn FMResetFontIterator(iFilter: *const FMFilter, iRefCon: *mut c_void, iOptions: OptionBits, ioIterator: *mut FMFontIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetNextFont`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetNextFont")] pub fn FMGetNextFont(ioIterator: *mut FMFontIterator, oFont: *mut FMFont) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMCreateFontFamilyInstanceIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMCreateFontFamilyInstanceIterator")] pub fn FMCreateFontFamilyInstanceIterator(iFontFamily: FMFontFamily, ioIterator: *mut FMFontFamilyInstanceIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMDisposeFontFamilyInstanceIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMDisposeFontFamilyInstanceIterator")] pub fn FMDisposeFontFamilyInstanceIterator(ioIterator: *mut FMFontFamilyInstanceIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMResetFontFamilyInstanceIterator`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMResetFontFamilyInstanceIterator")] pub fn FMResetFontFamilyInstanceIterator(iFontFamily: FMFontFamily, ioIterator: *mut FMFontFamilyInstanceIterator) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetNextFontFamilyInstance`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetNextFontFamilyInstance")] pub fn FMGetNextFontFamilyInstance(ioIterator: *mut FMFontFamilyInstanceIterator, oFont: *mut FMFont, oStyle: *mut FMFontStyle, oSize: *mut FMFontSize) -> OSStatus;
}

/// `FMGetFontFamilyFromName`, from the SDK's `FontMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FMGetFontFamilyFromName(iName: ConstStr255Param) -> FMFontFamily {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFamilyFromName")] fn FMGetFontFamilyFromName(iName: ConstStr255Param) -> u32; }
    let __r = FMGetFontFamilyFromName(iName);
    __r as FMFontFamily
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontFamilyName`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFamilyName")] pub fn FMGetFontFamilyName(iFontFamily: FMFontFamily, oName: *mut Byte) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontFamilyTextEncoding`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFamilyTextEncoding")] pub fn FMGetFontFamilyTextEncoding(iFontFamily: FMFontFamily, oTextEncoding: *mut TextEncoding) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontFamilyGeneration`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFamilyGeneration")] pub fn FMGetFontFamilyGeneration(iFontFamily: FMFontFamily, oGeneration: *mut FMGeneration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontFormat`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFormat")] pub fn FMGetFontFormat(iFont: FMFont, oFormat: *mut FourCharCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontTableDirectory`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontTableDirectory")] pub fn FMGetFontTableDirectory(iFont: FMFont, iLength: ByteCount, iBuffer: *mut c_void, oActualLength: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontTable`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontTable")] pub fn FMGetFontTable(iFont: FMFont, iTag: FourCharCode, iOffset: ByteOffset, iLength: ByteCount, iBuffer: *mut c_void, oActualLength: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontGeneration`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontGeneration")] pub fn FMGetFontGeneration(iFont: FMFont, oGeneration: *mut FMGeneration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontContainer`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontContainer")] pub fn FMGetFontContainer(iFont: FMFont, oFontContainer: *mut FSSpec) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontFamilyInstanceFromFont`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFamilyInstanceFromFont")] pub fn FMGetFontFamilyInstanceFromFont(iFont: FMFont, oFontFamily: *mut FMFontFamily, oStyle: *mut FMFontStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetFontFromFontFamilyInstance`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetFontFromFontFamilyInstance")] pub fn FMGetFontFromFontFamilyInstance(iFontFamily: FMFontFamily, iStyle: FMFontStyle, oFont: *mut FMFont, oIntrinsicStyle: *mut FMFontStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMGetGeneration`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMGetGeneration")] pub fn FMGetGeneration() -> FMGeneration;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMActivateFonts`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMActivateFonts")] pub fn FMActivateFonts(iFontContainer: *const FSSpec, iFilter: *const FMFilter, iRefCon: *mut c_void, iOptions: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FMDeactivateFonts`, from the SDK's `FontMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FMDeactivateFonts")] pub fn FMDeactivateFonts(iFontContainer: *const FSSpec, iFilter: *const FMFilter, iRefCon: *mut c_void, iOptions: OptionBits) -> OSStatus;
}

/// `FNSEnabled`, from the SDK's `FontSync`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FNSEnabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSEnabled")] fn FNSEnabled() -> u32; }
    let __r = FNSEnabled();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSMatchDefaultsGet`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSMatchDefaultsGet")] pub fn FNSMatchDefaultsGet() -> FNSMatchOptions;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileAddReference`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileAddReference")] pub fn FNSProfileAddReference(iProfile: FNSFontProfile, iReference: FNSFontReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileClear`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileClear")] pub fn FNSProfileClear(oProfile: FNSFontProfile) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileClose`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileClose")] pub fn FNSProfileClose(oProfile: FNSFontProfile) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileCompact`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileCompact")] pub fn FNSProfileCompact(oProfile: FNSFontProfile) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileCountReferences`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileCountReferences")] pub fn FNSProfileCountReferences(iProfile: FNSFontProfile, oFontCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileCreate`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileCreate")] pub fn FNSProfileCreate(iFile: *const FSSpec, iCreator: FourCharCode, iEstNumRefs: ItemCount, iDesiredVersion: FNSObjectVersion, oProfile: *mut FNSFontProfile) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileGetIndReference`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileGetIndReference")] pub fn FNSProfileGetIndReference(iProfile: FNSFontProfile, iWhichReference: UInt32, oReference: *mut FNSFontReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileGetVersion`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileGetVersion")] pub fn FNSProfileGetVersion(iProfile: FNSFontProfile, oVersion: *mut FNSObjectVersion) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileMatchReference`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileMatchReference")] pub fn FNSProfileMatchReference(iProfile: FNSFontProfile, iReference: FNSFontReference, iMatchOptions: FNSMatchOptions, iOutputSize: ItemCount, oIndices: *mut UInt32, oNumMatches: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileOpen`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileOpen")] pub fn FNSProfileOpen(iFile: *const FSSpec, iOpenForWrite: Boolean, oProfile: *mut FNSFontProfile) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileRemoveIndReference`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileRemoveIndReference")] pub fn FNSProfileRemoveIndReference(iProfile: FNSFontProfile, iIndex: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSProfileRemoveReference`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSProfileRemoveReference")] pub fn FNSProfileRemoveReference(iProfile: FNSFontProfile, iReference: FNSFontReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceCountNames`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceCountNames")] pub fn FNSReferenceCountNames(iReference: FNSFontReference, oNameCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceCreate`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceCreate")] pub fn FNSReferenceCreate(iFont: FMFont, iDesiredVersion: FNSObjectVersion, oReference: *mut FNSFontReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceCreateFromFamily`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceCreateFromFamily")] pub fn FNSReferenceCreateFromFamily(iFamily: FMFontFamily, iStyle: FMFontStyle, iDesiredVersion: FNSObjectVersion, oReference: *mut FNSFontReference, oActualStyle: *mut FMFontStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceDispose`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceDispose")] pub fn FNSReferenceDispose(iReference: FNSFontReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceFindName`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceFindName")] pub fn FNSReferenceFindName(iReference: FNSFontReference, iFontNameCode: FontNameCode, iFontNamePlatform: FontPlatformCode, iFontNameScript: FontScriptCode, iFontNameLanguage: FontLanguageCode, iMaximumNameLength: ByteCount, oName: Ptr, oActualNameLength: *mut ByteCount, oFontNameIndex: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceFlatten`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceFlatten")] pub fn FNSReferenceFlatten(iReference: FNSFontReference, iFlatReference: *mut c_void, oFlattenedSize: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceFlattenedSize`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceFlattenedSize")] pub fn FNSReferenceFlattenedSize(iReference: FNSFontReference, oFlattenedSize: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceGetFamilyInfo`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceGetFamilyInfo")] pub fn FNSReferenceGetFamilyInfo(iReference: FNSFontReference, oFamilyName: *mut Byte, oFamilyNameScript: *mut ScriptCode, oActualStyle: *mut FMFontStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceGetIndName`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceGetIndName")] pub fn FNSReferenceGetIndName(iReference: FNSFontReference, iFontNameIndex: ItemCount, iMaximumNameLength: ByteCount, oName: Ptr, oActualNameLength: *mut ByteCount, oFontNameCode: *mut FontNameCode, oFontNamePlatform: *mut FontPlatformCode, oFontNameScript: *mut FontScriptCode, oFontNameLanguage: *mut FontLanguageCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceGetVersion`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceGetVersion")] pub fn FNSReferenceGetVersion(iReference: FNSFontReference, oVersion: *mut FNSObjectVersion) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceMatch`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceMatch")] pub fn FNSReferenceMatch(iReference1: FNSFontReference, iReference2: FNSFontReference, iOptions: FNSMatchOptions, oFailedMatchOptions: *mut FNSMatchOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceMatchFamilies`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceMatchFamilies")] pub fn FNSReferenceMatchFamilies(iReference: FNSFontReference, iMatchOptions: FNSMatchOptions, iOutputSize: ItemCount, oFonts: *mut FMFontFamilyInstance, oNumMatches: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceMatchFonts`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceMatchFonts")] pub fn FNSReferenceMatchFonts(iReference: FNSFontReference, iMatchOptions: FNSMatchOptions, iOutputSize: ItemCount, oFonts: *mut FMFont, oNumMatches: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSReferenceUnflatten`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSReferenceUnflatten")] pub fn FNSReferenceUnflatten(iFlatReference: *mut c_void, iFlattenedSize: ByteCount, oReference: *mut FNSFontReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FNSSysInfoGet`, from the SDK's `FontSync`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FNSSysInfoGet")] pub fn FNSSysInfoGet(ioInfo: *mut FNSSysInfo);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewWindowViewPort`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewWindowViewPort")] pub fn GXNewWindowViewPort(qdWindow: WindowPtr) -> gxViewPort;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortWindow`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortWindow")] pub fn GXGetViewPortWindow(portOrder: gxViewPort) -> gxWindowPtr;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetWindowViewPort`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetWindowViewPort")] pub fn GXGetWindowViewPort(qdWindow: WindowPtr) -> gxViewPort;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewDeviceGDevice`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewDeviceGDevice")] pub fn GXGetViewDeviceGDevice(theDevice: gxViewDevice) -> GDHandle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGDeviceViewDevice`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGDeviceViewDevice")] pub fn GXGetGDeviceViewDevice(qdGDevice: GDHandle) -> gxViewDevice;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXConvertQDPoint`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXConvertQDPoint")] pub fn GXConvertQDPoint(shortPt: *const Point, portOrder: gxViewPort, fixedPt: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGlobalMouse`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGlobalMouse")] pub fn GXGetGlobalMouse(globalPt: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortMouse`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortMouse")] pub fn GXGetViewPortMouse(portOrder: gxViewPort, localPt: *mut gxPoint);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetViewPortFilter`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetViewPortFilter")] pub fn GXSetViewPortFilter(portOrder: gxViewPort, filter: gxUserViewPortFilter, refCon: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetViewPortFilter`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetViewPortFilter")] pub fn GXGetViewPortFilter(portOrder: gxViewPort, refCon: *mut i32) -> gxUserViewPortFilter;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXRemoveQDTranslator`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXRemoveQDTranslator")] pub fn GXRemoveQDTranslator(port: GrafPtr, statistic: *mut gxTranslationStatistic) -> gxTranslationStatistic;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXNewGraphicsClient`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXNewGraphicsClient")] pub fn GXNewGraphicsClient(memoryStart: *mut c_void, memoryLength: i32, attribute: gxClientAttribute) -> gxGraphicsClient;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXDisposeGraphicsClient`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXDisposeGraphicsClient")] pub fn GXDisposeGraphicsClient(client: gxGraphicsClient);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXEnterGraphics`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXEnterGraphics")] pub fn GXEnterGraphics();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXExitGraphics`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXExitGraphics")] pub fn GXExitGraphics();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGraphicsClient`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGraphicsClient")] pub fn GXGetGraphicsClient() -> gxGraphicsClient;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetGraphicsClient`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetGraphicsClient")] pub fn GXSetGraphicsClient(client: gxGraphicsClient);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadShape`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadShape")] pub fn GXLoadShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadShape`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadShape")] pub fn GXUnloadShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadStyle`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadStyle")] pub fn GXLoadStyle(target: gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadStyle`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadStyle")] pub fn GXUnloadStyle(target: gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadInk`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadInk")] pub fn GXLoadInk(target: gxInk);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadInk`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadInk")] pub fn GXUnloadInk(target: gxInk);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadTransform`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadTransform")] pub fn GXLoadTransform(target: gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadTransform`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadTransform")] pub fn GXUnloadTransform(target: gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadColorSet`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadColorSet")] pub fn GXLoadColorSet(target: gxColorSet);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadColorSet`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadColorSet")] pub fn GXUnloadColorSet(target: gxColorSet);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadColorProfile`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadColorProfile")] pub fn GXLoadColorProfile(target: gxColorProfile);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadColorProfile`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadColorProfile")] pub fn GXUnloadColorProfile(target: gxColorProfile);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXLoadTag`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXLoadTag")] pub fn GXLoadTag(target: gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXUnloadTag`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXUnloadTag")] pub fn GXUnloadTag(target: gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXConvertQDFont`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXConvertQDFont")] pub fn GXConvertQDFont(theStyle: gxStyle, txFont: i32, txFace: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXConvertPICTToShape`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXConvertPICTToShape")] pub fn GXConvertPICTToShape(pict: PicHandle, options: gxTranslationOption, srcRect: *const Rect, dstRect: *const Rect, styleStretch: Point, destination: gxShape, stats: *mut gxTranslationStatistic) -> gxShape;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXInstallQDTranslator`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXInstallQDTranslator")] pub fn GXInstallQDTranslator(port: GrafPtr, options: gxTranslationOption, srcRect: *const Rect, dstRect: *const Rect, styleStretch: Point, userFunction: gxShapeSpoolFunction, refCon: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGraphicsClients`, from the SDK's `GXEnvironment`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGraphicsClients")] pub fn GXGetGraphicsClients(index: i32, count: i32, clients: *mut gxGraphicsClient) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetValidationError`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetValidationError")] pub fn GXGetValidationError(procedureName: *mut c_char, argument: *mut *mut c_void, argumentNumber: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGraphicsError`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGraphicsError")] pub fn GXGetGraphicsError(stickyError: *mut gxGraphicsError) -> gxGraphicsError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXPostGraphicsError`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXPostGraphicsError")] pub fn GXPostGraphicsError(error: gxGraphicsError);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetUserGraphicsError`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetUserGraphicsError")] pub fn GXSetUserGraphicsError(userFunction: gxUserErrorFunction, reference: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetUserGraphicsError`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetUserGraphicsError")] pub fn GXGetUserGraphicsError(reference: *mut i32) -> gxUserErrorFunction;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGraphicsWarning`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGraphicsWarning")] pub fn GXGetGraphicsWarning(stickyWarning: *mut gxGraphicsWarning) -> gxGraphicsWarning;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXPostGraphicsWarning`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXPostGraphicsWarning")] pub fn GXPostGraphicsWarning(warning: gxGraphicsWarning);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetUserGraphicsWarning`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetUserGraphicsWarning")] pub fn GXSetUserGraphicsWarning(userFunction: gxUserWarningFunction, reference: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetUserGraphicsWarning`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetUserGraphicsWarning")] pub fn GXGetUserGraphicsWarning(reference: *mut i32) -> gxUserWarningFunction;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXIgnoreGraphicsWarning`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXIgnoreGraphicsWarning")] pub fn GXIgnoreGraphicsWarning(warning: gxGraphicsWarning);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXPopGraphicsWarning`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXPopGraphicsWarning")] pub fn GXPopGraphicsWarning();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetGraphicsNotice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetGraphicsNotice")] pub fn GXGetGraphicsNotice(stickyNotice: *mut gxGraphicsNotice) -> gxGraphicsNotice;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXPostGraphicsNotice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXPostGraphicsNotice")] pub fn GXPostGraphicsNotice(notice: gxGraphicsNotice);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXSetUserGraphicsNotice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXSetUserGraphicsNotice")] pub fn GXSetUserGraphicsNotice(userFunction: gxUserNoticeFunction, reference: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetUserGraphicsNotice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetUserGraphicsNotice")] pub fn GXGetUserGraphicsNotice(reference: *mut i32) -> gxUserNoticeFunction;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXIgnoreGraphicsNotice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXIgnoreGraphicsNotice")] pub fn GXIgnoreGraphicsNotice(notice: gxGraphicsNotice);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXPopGraphicsNotice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXPopGraphicsNotice")] pub fn GXPopGraphicsNotice();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetShapeDrawError`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetShapeDrawError")] pub fn GXGetShapeDrawError(source: gxShape) -> gxDrawError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXGetValidation`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXGetValidation")] pub fn GXGetValidation() -> gxValidationLevel;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateShape`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateShape")] pub fn GXValidateShape(target: gxShape);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateStyle`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateStyle")] pub fn GXValidateStyle(target: gxStyle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateInk`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateInk")] pub fn GXValidateInk(target: gxInk);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateTransform`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateTransform")] pub fn GXValidateTransform(target: gxTransform);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateColorSet`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateColorSet")] pub fn GXValidateColorSet(target: gxColorSet);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateColorProfile`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateColorProfile")] pub fn GXValidateColorProfile(target: gxColorProfile);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateTag`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateTag")] pub fn GXValidateTag(target: gxTag);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateViewDevice`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateViewDevice")] pub fn GXValidateViewDevice(target: gxViewDevice);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateViewPort`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateViewPort")] pub fn GXValidateViewPort(target: gxViewPort);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateViewGroup`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateViewGroup")] pub fn GXValidateViewGroup(target: gxViewGroup);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateGraphicsClient`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateGraphicsClient")] pub fn GXValidateGraphicsClient(target: gxGraphicsClient);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GXValidateAll`, from the SDK's `GXErrors`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GXValidateAll")] pub fn GXValidateAll();
}
