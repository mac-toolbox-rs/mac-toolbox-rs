/// `InitCRM`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitCRM() -> CRMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0501 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CRMErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CRMGetHeader`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetHeader")] pub fn CRMGetHeader() -> QHdrPtr;
}
/// `CRMGetHeader`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetHeader() -> QHdrPtr {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0502 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as QHdrPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CRMInstall`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMInstall")] pub fn CRMInstall(crmReqPtr: QElemPtr);
}
/// `CRMInstall`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMInstall(crmReqPtr: QElemPtr) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0503, a0: crmReqPtr as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CRMRemove`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMRemove(crmReqPtr: QElemPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMRemove")] fn CRMRemove(crmReqPtr: QElemPtr) -> u32; }
    let __r = CRMRemove(crmReqPtr);
    __r as OSErr
}
/// `CRMRemove`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMRemove(crmReqPtr: QElemPtr) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0504, a0: crmReqPtr as usize as u32 };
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
    /// `CRMSearch`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMSearch")] pub fn CRMSearch(crmReqPtr: QElemPtr) -> QElemPtr;
}
/// `CRMSearch`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMSearch(crmReqPtr: QElemPtr) -> QElemPtr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0505, a0: crmReqPtr as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as QElemPtr
}

/// `CRMGetCRMVersion`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMGetCRMVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetCRMVersion")] fn CRMGetCRMVersion() -> u32; }
    let __r = CRMGetCRMVersion();
    __r as INTEGER
}
/// `CRMGetCRMVersion`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetCRMVersion() -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0506 };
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
    /// `CRMGetResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetResource")] pub fn CRMGetResource(theType: ResType, theID: INTEGER) -> Handle;
}
/// `CRMGetResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetResource(theType: ResType, theID: INTEGER) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0507, a1: theID as u16, a0: theType as u32 };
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
    /// `CRMGet1Resource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGet1Resource")] pub fn CRMGet1Resource(theType: ResType, theID: INTEGER) -> Handle;
}
/// `CRMGet1Resource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGet1Resource(theType: ResType, theID: INTEGER) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0508, a1: theID as u16, a0: theType as u32 };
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
    /// `CRMGetIndResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetIndResource")] pub fn CRMGetIndResource(theType: ResType, index: INTEGER) -> Handle;
}
/// `CRMGetIndResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetIndResource(theType: ResType, index: INTEGER) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0509, a1: index as u16, a0: theType as u32 };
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
    /// `CRMGet1IndResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGet1IndResource")] pub fn CRMGet1IndResource(theType: ResType, index: INTEGER) -> Handle;
}
/// `CRMGet1IndResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGet1IndResource(theType: ResType, index: INTEGER) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x050A, a1: index as u16, a0: theType as u32 };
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
    /// `CRMGetNamedResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetNamedResource")] pub fn CRMGetNamedResource(theType: ResType, name: ConstStr255Param) -> Handle;
}
/// `CRMGetNamedResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetNamedResource(theType: ResType, name: ConstStr255Param) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x050B, a1: name as usize as u32, a0: theType as u32 };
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
    /// `CRMGet1NamedResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGet1NamedResource")] pub fn CRMGet1NamedResource(theType: ResType, name: ConstStr255Param) -> Handle;
}
/// `CRMGet1NamedResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGet1NamedResource(theType: ResType, name: ConstStr255Param) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x050C, a1: name as usize as u32, a0: theType as u32 };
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
    /// `CRMReleaseResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMReleaseResource")] pub fn CRMReleaseResource(theHandle: Handle);
}
/// `CRMReleaseResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMReleaseResource(theHandle: Handle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x050D, a0: theHandle as usize as u32 };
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
    /// `CRMGetToolResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetToolResource")] pub fn CRMGetToolResource(procID: INTEGER, theType: ResType, theID: INTEGER) -> Handle;
}
/// `CRMGetToolResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetToolResource(procID: INTEGER, theType: ResType, theID: INTEGER) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0523, a2: theID as u16, a1: theType as u32, a0: procID as u16 };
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
    /// `CRMGetToolNamedResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetToolNamedResource")] pub fn CRMGetToolNamedResource(procID: INTEGER, theType: ResType, name: ConstStr255Param) -> Handle;
}
/// `CRMGetToolNamedResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetToolNamedResource(procID: INTEGER, theType: ResType, name: ConstStr255Param) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0526, a2: name as usize as u32, a1: theType as u32, a0: procID as u16 };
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
    /// `CRMReleaseToolResource`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMReleaseToolResource")] pub fn CRMReleaseToolResource(procID: INTEGER, theHandle: Handle);
}
/// `CRMReleaseToolResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMReleaseToolResource(procID: INTEGER, theHandle: Handle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0524, a1: theHandle as usize as u32, a0: procID as u16 };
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
    /// `CRMGetIndex`, from the SDK's `CommTool`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetIndex")] pub fn CRMGetIndex(theHandle: Handle) -> i32;
}
/// `CRMGetIndex`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetIndex(theHandle: Handle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x050E, a0: theHandle as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `CRMLocalToRealID`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMLocalToRealID(bundleType: ResType, toolID: INTEGER, theType: ResType, localID: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMLocalToRealID")] fn CRMLocalToRealID(bundleType: ResType, toolID: INTEGER, theType: ResType, localID: INTEGER) -> u32; }
    let __r = CRMLocalToRealID(bundleType, toolID, theType, localID);
    __r as INTEGER
}
/// `CRMLocalToRealID`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMLocalToRealID(bundleType: ResType, toolID: INTEGER, theType: ResType, localID: INTEGER) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x050F, a3: localID as u16, a2: theType as u32, a1: toolID as u16, a0: bundleType as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `CRMRealToLocalID`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMRealToLocalID(bundleType: ResType, toolID: INTEGER, theType: ResType, realID: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMRealToLocalID")] fn CRMRealToLocalID(bundleType: ResType, toolID: INTEGER, theType: ResType, realID: INTEGER) -> u32; }
    let __r = CRMRealToLocalID(bundleType, toolID, theType, realID);
    __r as INTEGER
}
/// `CRMRealToLocalID`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMRealToLocalID(bundleType: ResType, toolID: INTEGER, theType: ResType, realID: INTEGER) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0510, a3: realID as u16, a2: theType as u32, a1: toolID as u16, a0: bundleType as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `CRMGetIndToolName`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMGetIndToolName(bundleType: OSType, index: INTEGER, toolName: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMGetIndToolName")] fn CRMGetIndToolName(bundleType: OSType, index: INTEGER, toolName: *mut Byte) -> u32; }
    let __r = CRMGetIndToolName(bundleType, index, toolName);
    __r as OSErr
}
/// `CRMGetIndToolName`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMGetIndToolName(bundleType: OSType, index: INTEGER, toolName: *mut Byte) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0511, a2: toolName as usize as u32, a1: index as u16, a0: bundleType as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

/// `CRMFindCommunications`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMFindCommunications(vRefNum: *mut INTEGER, dirID: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMFindCommunications")] fn CRMFindCommunications(vRefNum: *mut INTEGER, dirID: *mut i32) -> u32; }
    let __r = CRMFindCommunications(vRefNum, dirID);
    __r as OSErr
}
/// `CRMFindCommunications`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMFindCommunications(vRefNum: *mut INTEGER, dirID: *mut i32) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x051A, a1: dirID as usize as u32, a0: vRefNum as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

/// `CRMIsDriverOpen`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMIsDriverOpen(driverName: ConstStr255Param) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMIsDriverOpen")] fn CRMIsDriverOpen(driverName: ConstStr255Param) -> u32; }
    let __r = CRMIsDriverOpen(driverName);
    __r as Boolean
}
/// `CRMIsDriverOpen`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMIsDriverOpen(driverName: ConstStr255Param) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0521, a0: driverName as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

/// `CRMParseCAPSResource`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMParseCAPSResource(theHandle: Handle, selector: ResType, value: *mut u32) -> CRMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMParseCAPSResource")] fn CRMParseCAPSResource(theHandle: Handle, selector: ResType, value: *mut u32) -> u32; }
    let __r = CRMParseCAPSResource(theHandle, selector, value);
    __r as CRMErr
}
/// `CRMParseCAPSResource`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMParseCAPSResource(theHandle: Handle, selector: ResType, value: *mut u32) -> CRMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0525, a2: value as usize as u32, a1: selector as u32, a0: theHandle as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CRMErr
}

/// `CRMReserveRF`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMReserveRF(refNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMReserveRF")] fn CRMReserveRF(refNum: INTEGER) -> u32; }
    let __r = CRMReserveRF(refNum);
    __r as OSErr
}
/// `CRMReserveRF`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMReserveRF(refNum: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u16 }
    let mut __pb = __Pb { sel: 0x0513, a0: refNum as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

/// `CRMReleaseRF`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CRMReleaseRF(refNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CRMReleaseRF")] fn CRMReleaseRF(refNum: INTEGER) -> u32; }
    let __r = CRMReleaseRF(refNum);
    __r as OSErr
}
/// `CRMReleaseRF`, from the SDK's `CommTool`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CRMReleaseRF(refNum: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u16 }
    let mut __pb = __Pb { sel: 0x0514, a0: refNum as u16 };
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
    /// `RegisterComponentResource`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterComponentResource")] pub fn RegisterComponentResource(cr: ComponentResourceHandle, global: INTEGER) -> Component;
}
/// `RegisterComponentResource`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterComponentResource(cr: ComponentResourceHandle, global: INTEGER) -> Component {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7012, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) cr as usize as u32,
        a1 = in(reg) global as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Component
}

/// `UnregisterComponent`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnregisterComponent(aComponent: Component) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnregisterComponent")] fn UnregisterComponent(aComponent: Component) -> u32; }
    let __r = UnregisterComponent(aComponent);
    __r as OSErr
}
/// `UnregisterComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnregisterComponent(aComponent: Component) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FindNextComponent`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindNextComponent")] pub fn FindNextComponent(aComponent: Component, looking: *mut ComponentDescription) -> Component;
}
/// `FindNextComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindNextComponent(aComponent: Component, looking: *mut ComponentDescription) -> Component {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7004, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) looking as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Component
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountComponents`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountComponents")] pub fn CountComponents(looking: *mut ComponentDescription) -> i32;
}
/// `CountComponents`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountComponents(looking: *mut ComponentDescription) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7003, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) looking as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `GetComponentInfo`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentInfo(aComponent: Component, cd: *mut ComponentDescription, componentName: Handle, componentInfo: Handle, componentIcon: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentInfo")] fn GetComponentInfo(aComponent: Component, cd: *mut ComponentDescription, componentName: Handle, componentInfo: Handle, componentIcon: Handle) -> u32; }
    let __r = GetComponentInfo(aComponent, cd, componentName, componentInfo, componentIcon);
    __r as OSErr
}
/// `GetComponentInfo`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentInfo(aComponent: Component, cd: *mut ComponentDescription, componentName: Handle, componentInfo: Handle, componentIcon: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7005, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) cd as usize as u32,
        a2 = in(reg) componentName as usize as u32,
        a3 = in(reg) componentInfo as usize as u32,
        a4 = in(reg) componentIcon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetComponentListModSeed`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentListModSeed")] pub fn GetComponentListModSeed() -> i32;
}
/// `GetComponentListModSeed`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentListModSeed() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7006, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetComponentTypeModSeed`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentTypeModSeed")] pub fn GetComponentTypeModSeed(componentType: OSType) -> i32;
}
/// `GetComponentTypeModSeed`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentTypeModSeed(componentType: OSType) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x702C, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) componentType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `OpenAComponent`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenAComponent(aComponent: Component, ci: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenAComponent")] fn OpenAComponent(aComponent: Component, ci: *mut ComponentInstance) -> u32; }
    let __r = OpenAComponent(aComponent, ci);
    __r as OSErr
}
/// `OpenAComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenAComponent(aComponent: Component, ci: *mut ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x702D, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenComponent`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenComponent")] pub fn OpenComponent(aComponent: Component) -> ComponentInstance;
}
/// `OpenComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenComponent(aComponent: Component) -> ComponentInstance {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7007, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ComponentInstance
}

/// `CloseComponent`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseComponent(aComponentInstance: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseComponent")] fn CloseComponent(aComponentInstance: ComponentInstance) -> u32; }
    let __r = CloseComponent(aComponentInstance);
    __r as OSErr
}
/// `CloseComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseComponent(aComponentInstance: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7008, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponentInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetComponentInstanceError`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentInstanceError(aComponentInstance: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentInstanceError")] fn GetComponentInstanceError(aComponentInstance: ComponentInstance) -> u32; }
    let __r = GetComponentInstanceError(aComponentInstance);
    __r as OSErr
}
/// `GetComponentInstanceError`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentInstanceError(aComponentInstance: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700A, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponentInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ResolveComponentAlias`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResolveComponentAlias")] pub fn ResolveComponentAlias(aComponent: Component) -> Component;
}
/// `ResolveComponentAlias`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResolveComponentAlias(aComponent: Component) -> Component {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7020, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Component
}

/// `GetComponentPublicResource`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentPublicResource(aComponent: Component, resourceType: OSType, resourceID: INTEGER, theResource: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentPublicResource")] fn GetComponentPublicResource(aComponent: Component, resourceType: OSType, resourceID: INTEGER, theResource: *mut Handle) -> u32; }
    let __r = GetComponentPublicResource(aComponent, resourceType, resourceID, theResource);
    __r as OSErr
}
/// `GetComponentPublicResource`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentPublicResource(aComponent: Component, resourceType: OSType, resourceID: INTEGER, theResource: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7038, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) resourceType as u32,
        a2 = in(reg) resourceID as u16,
        a3 = in(reg) theResource as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetComponentPublicResourceList`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentPublicResourceList(resourceType: OSType, resourceID: INTEGER, flags: i32, cd: *mut ComponentDescription, missingProc: GetMissingComponentResourceUPP, refCon: *mut c_void, atomContainerPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentPublicResourceList")] fn GetComponentPublicResourceList(resourceType: OSType, resourceID: INTEGER, flags: i32, cd: *mut ComponentDescription, missingProc: GetMissingComponentResourceUPP, refCon: *mut c_void, atomContainerPtr: *mut c_void) -> u32; }
    let __r = GetComponentPublicResourceList(resourceType, resourceID, flags, cd, missingProc, refCon, atomContainerPtr);
    __r as OSErr
}
/// `GetComponentPublicResourceList`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentPublicResourceList(resourceType: OSType, resourceID: INTEGER, flags: i32, cd: *mut ComponentDescription, missingProc: GetMissingComponentResourceUPP, refCon: *mut c_void, atomContainerPtr: *mut c_void) -> OSErr {
    let __a: [u32; 7] = [resourceType as u32, resourceID as i32 as u32, flags as u32, cd as usize as u32, missingProc as usize as u32, refCon as usize as u32, atomContainerPtr as usize as u32];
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
        ".short 0x7039, 0xA82A",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetComponentPublicIndString`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentPublicIndString(aComponent: Component, theString: *mut Byte, strListID: INTEGER, index: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentPublicIndString")] fn GetComponentPublicIndString(aComponent: Component, theString: *mut Byte, strListID: INTEGER, index: INTEGER) -> u32; }
    let __r = GetComponentPublicIndString(aComponent, theString, strListID, index);
    __r as OSErr
}
/// `GetComponentPublicIndString`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentPublicIndString(aComponent: Component, theString: *mut Byte, strListID: INTEGER, index: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x703A, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) theString as usize as u32,
        a2 = in(reg) strListID as u16,
        a3 = in(reg) index as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetComponentInstanceError`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetComponentInstanceError")] pub fn SetComponentInstanceError(aComponentInstance: ComponentInstance, theError: OSErr);
}
/// `SetComponentInstanceError`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetComponentInstanceError(aComponentInstance: ComponentInstance, theError: OSErr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x700B, 0xA82A",
        a0 = in(reg) aComponentInstance as usize as u32,
        a1 = in(reg) theError as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetComponentRefcon`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentRefcon")] pub fn GetComponentRefcon(aComponent: Component) -> i32;
}
/// `GetComponentRefcon`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentRefcon(aComponent: Component) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7010, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetComponentRefcon`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetComponentRefcon")] pub fn SetComponentRefcon(aComponent: Component, theRefcon: i32);
}
/// `SetComponentRefcon`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetComponentRefcon(aComponent: Component, theRefcon: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7011, 0xA82A",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) theRefcon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `OpenComponentResFile`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenComponentResFile(aComponent: Component) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenComponentResFile")] fn OpenComponentResFile(aComponent: Component) -> u32; }
    let __r = OpenComponentResFile(aComponent);
    __r as INTEGER
}
/// `OpenComponentResFile`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenComponentResFile(aComponent: Component) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7015, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `OpenAComponentResFile`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenAComponentResFile(aComponent: Component, resRef: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenAComponentResFile")] fn OpenAComponentResFile(aComponent: Component, resRef: *mut INTEGER) -> u32; }
    let __r = OpenAComponentResFile(aComponent, resRef);
    __r as OSErr
}
/// `OpenAComponentResFile`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenAComponentResFile(aComponent: Component, resRef: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x702F, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) resRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseComponentResFile`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseComponentResFile(refnum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseComponentResFile")] fn CloseComponentResFile(refnum: INTEGER) -> u32; }
    let __r = CloseComponentResFile(refnum);
    __r as OSErr
}
/// `CloseComponentResFile`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseComponentResFile(refnum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7018, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetComponentResource`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentResource(aComponent: Component, resType: OSType, resID: INTEGER, theResource: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentResource")] fn GetComponentResource(aComponent: Component, resType: OSType, resID: INTEGER, theResource: *mut Handle) -> u32; }
    let __r = GetComponentResource(aComponent, resType, resID, theResource);
    __r as OSErr
}
/// `GetComponentResource`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentResource(aComponent: Component, resType: OSType, resID: INTEGER, theResource: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7035, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) resType as u32,
        a2 = in(reg) resID as u16,
        a3 = in(reg) theResource as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetComponentIndString`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentIndString(aComponent: Component, theString: *mut Byte, strListID: INTEGER, index: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentIndString")] fn GetComponentIndString(aComponent: Component, theString: *mut Byte, strListID: INTEGER, index: INTEGER) -> u32; }
    let __r = GetComponentIndString(aComponent, theString, strListID, index);
    __r as OSErr
}
/// `GetComponentIndString`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentIndString(aComponent: Component, theString: *mut Byte, strListID: INTEGER, index: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x7036, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) theString as usize as u32,
        a2 = in(reg) strListID as u16,
        a3 = in(reg) index as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetComponentInstanceStorage`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentInstanceStorage")] pub fn GetComponentInstanceStorage(aComponentInstance: ComponentInstance) -> Handle;
}
/// `GetComponentInstanceStorage`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentInstanceStorage(aComponentInstance: ComponentInstance) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700C, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponentInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetComponentInstanceStorage`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetComponentInstanceStorage")] pub fn SetComponentInstanceStorage(aComponentInstance: ComponentInstance, theStorage: Handle);
}
/// `SetComponentInstanceStorage`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetComponentInstanceStorage(aComponentInstance: ComponentInstance, theStorage: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700D, 0xA82A",
        a0 = in(reg) aComponentInstance as usize as u32,
        a1 = in(reg) theStorage as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetComponentInstanceA5`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentInstanceA5")] pub fn GetComponentInstanceA5(aComponentInstance: ComponentInstance) -> i32;
}
/// `GetComponentInstanceA5`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentInstanceA5(aComponentInstance: ComponentInstance) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700E, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponentInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetComponentInstanceA5`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetComponentInstanceA5")] pub fn SetComponentInstanceA5(aComponentInstance: ComponentInstance, theA5: i32);
}
/// `SetComponentInstanceA5`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetComponentInstanceA5(aComponentInstance: ComponentInstance, theA5: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700F, 0xA82A",
        a0 = in(reg) aComponentInstance as usize as u32,
        a1 = in(reg) theA5 as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountComponentInstances`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountComponentInstances")] pub fn CountComponentInstances(aComponent: Component) -> i32;
}
/// `CountComponentInstances`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountComponentInstances(aComponent: Component) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7013, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentFunction`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentFunction")] pub fn CallComponentFunction(params: *mut ComponentParameters, func: ComponentFunctionUPP) -> i32;
}
/// `CallComponentFunction`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentFunction(params: *mut ComponentParameters, func: ComponentFunctionUPP) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0xFFFF, 0xFFFF, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) params as usize as u32,
        a1 = in(reg) func as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentFunctionWithStorage`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentFunctionWithStorage")] pub fn CallComponentFunctionWithStorage(storage: Handle, params: *mut ComponentParameters, func: ComponentFunctionUPP) -> i32;
}
/// `CallComponentFunctionWithStorage`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentFunctionWithStorage(storage: Handle, params: *mut ComponentParameters, func: ComponentFunctionUPP) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0xFFFF, 0xFFFF, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) storage as usize as u32,
        a1 = in(reg) params as usize as u32,
        a2 = in(reg) func as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentFunctionWithStorageProcInfo`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentFunctionWithStorageProcInfo")] pub fn CallComponentFunctionWithStorageProcInfo(storage: Handle, params: *mut ComponentParameters, func: ProcPtr, funcProcInfo: i32) -> i32;
}
/// `CallComponentFunctionWithStorageProcInfo`, from the SDK's `Components`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CallComponentFunctionWithStorageProcInfo(storage: Handle, params: *mut ComponentParameters, func: ProcPtr, funcProcInfo: i32) -> i32 {
    extern "C" { fn __mtb_CallComponentFunctionWithStorageProcInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_CallComponentFunctionWithStorageProcInfo(storage as usize as u32, params as usize as u32, ::core::mem::transmute::<ProcPtr, u32>(func), funcProcInfo as u32);
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DelegateComponentCall`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DelegateComponentCall")] pub fn DelegateComponentCall(originalParams: *mut ComponentParameters, ci: ComponentInstance) -> i32;
}
/// `DelegateComponentCall`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DelegateComponentCall(originalParams: *mut ComponentParameters, ci: ComponentInstance) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7024, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) originalParams as usize as u32,
        a1 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `SetDefaultComponent`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDefaultComponent(aComponent: Component, flags: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDefaultComponent")] fn SetDefaultComponent(aComponent: Component, flags: INTEGER) -> u32; }
    let __r = SetDefaultComponent(aComponent, flags);
    __r as OSErr
}
/// `SetDefaultComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDefaultComponent(aComponent: Component, flags: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x701E, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) flags as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OpenDefaultComponent`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenDefaultComponent")] pub fn OpenDefaultComponent(componentType: OSType, componentSubType: OSType) -> ComponentInstance;
}
/// `OpenDefaultComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenDefaultComponent(componentType: OSType, componentSubType: OSType) -> ComponentInstance {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7021, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) componentType as u32,
        a1 = in(reg) componentSubType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ComponentInstance
}

/// `OpenADefaultComponent`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenADefaultComponent(componentType: OSType, componentSubType: OSType, ci: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenADefaultComponent")] fn OpenADefaultComponent(componentType: OSType, componentSubType: OSType, ci: *mut ComponentInstance) -> u32; }
    let __r = OpenADefaultComponent(componentType, componentSubType, ci);
    __r as OSErr
}
/// `OpenADefaultComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenADefaultComponent(componentType: OSType, componentSubType: OSType, ci: *mut ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x702E, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) componentType as u32,
        a1 = in(reg) componentSubType as u32,
        a2 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CaptureComponent`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CaptureComponent")] pub fn CaptureComponent(capturedComponent: Component, capturingComponent: Component) -> Component;
}
/// `CaptureComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CaptureComponent(capturedComponent: Component, capturingComponent: Component) -> Component {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701C, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) capturedComponent as usize as u32,
        a1 = in(reg) capturingComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Component
}

/// `UncaptureComponent`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UncaptureComponent(aComponent: Component) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UncaptureComponent")] fn UncaptureComponent(aComponent: Component) -> u32; }
    let __r = UncaptureComponent(aComponent);
    __r as OSErr
}
/// `UncaptureComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UncaptureComponent(aComponent: Component) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701D, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegisterComponentResourceFile`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterComponentResourceFile")] pub fn RegisterComponentResourceFile(resRefNum: INTEGER, global: INTEGER) -> i32;
}
/// `RegisterComponentResourceFile`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterComponentResourceFile(resRefNum: INTEGER, global: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7014, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) resRefNum as u16,
        a1 = in(reg) global as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `GetComponentIconSuite`, from the SDK's `Components`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetComponentIconSuite(aComponent: Component, iconSuite: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentIconSuite")] fn GetComponentIconSuite(aComponent: Component, iconSuite: *mut Handle) -> u32; }
    let __r = GetComponentIconSuite(aComponent, iconSuite);
    __r as OSErr
}
/// `GetComponentIconSuite`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentIconSuite(aComponent: Component, iconSuite: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7029, 0xA82A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aComponent as usize as u32,
        a1 = in(reg) iconSuite as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ComponentFunctionImplemented`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ComponentFunctionImplemented")] pub fn ComponentFunctionImplemented(ci: ComponentInstance, ftnNumber: INTEGER) -> i32;
}
/// `ComponentFunctionImplemented`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ComponentFunctionImplemented(ci: ComponentInstance, ftnNumber: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0xFFFD, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) ftnNumber as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetComponentVersion`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetComponentVersion")] pub fn GetComponentVersion(ci: ComponentInstance) -> i32;
}
/// `GetComponentVersion`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetComponentVersion(ci: ComponentInstance) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0xFFFC, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ComponentSetTarget`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ComponentSetTarget")] pub fn ComponentSetTarget(ci: ComponentInstance, target: ComponentInstance) -> i32;
}
/// `ComponentSetTarget`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ComponentSetTarget(ci: ComponentInstance, target: ComponentInstance) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0xFFFA, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) target as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentOpen`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentOpen")] pub fn CallComponentOpen(ci: ComponentInstance, self_: ComponentInstance) -> ComponentResult;
}
/// `CallComponentOpen`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentOpen(ci: ComponentInstance, self_: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0xFFFF, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) self_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentClose`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentClose")] pub fn CallComponentClose(ci: ComponentInstance, self_: ComponentInstance) -> ComponentResult;
}
/// `CallComponentClose`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentClose(ci: ComponentInstance, self_: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0xFFFE, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) self_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentCanDo`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentCanDo")] pub fn CallComponentCanDo(ci: ComponentInstance, ftnNumber: INTEGER) -> ComponentResult;
}
/// `CallComponentCanDo`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentCanDo(ci: ComponentInstance, ftnNumber: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0xFFFD, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) ftnNumber as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentVersion`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentVersion")] pub fn CallComponentVersion(ci: ComponentInstance) -> ComponentResult;
}
/// `CallComponentVersion`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentVersion(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0xFFFC, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentRegister`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentRegister")] pub fn CallComponentRegister(ci: ComponentInstance) -> ComponentResult;
}
/// `CallComponentRegister`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentRegister(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0xFFFB, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentTarget`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentTarget")] pub fn CallComponentTarget(ci: ComponentInstance, target: ComponentInstance) -> ComponentResult;
}
/// `CallComponentTarget`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentTarget(ci: ComponentInstance, target: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0xFFFA, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) target as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentUnregister`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentUnregister")] pub fn CallComponentUnregister(ci: ComponentInstance) -> ComponentResult;
}
/// `CallComponentUnregister`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentUnregister(ci: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0xFFF9, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentGetMPWorkFunction`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentGetMPWorkFunction")] pub fn CallComponentGetMPWorkFunction(ci: ComponentInstance, workFunction: *mut ComponentMPWorkFunctionUPP, refCon: *mut Ptr) -> ComponentResult;
}
/// `CallComponentGetMPWorkFunction`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentGetMPWorkFunction(ci: ComponentInstance, workFunction: *mut ComponentMPWorkFunctionUPP, refCon: *mut Ptr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0xFFF8, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) workFunction as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentGetPublicResource`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentGetPublicResource")] pub fn CallComponentGetPublicResource(ci: ComponentInstance, resourceType: OSType, resourceID: INTEGER, resource: *mut Handle) -> ComponentResult;
}
/// `CallComponentGetPublicResource`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallComponentGetPublicResource(ci: ComponentInstance, resourceType: OSType, resourceID: INTEGER, resource: *mut Handle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0xFFF6, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) resourceType as u32,
        a2 = in(reg) resourceID as u16,
        a3 = in(reg) resource as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegisterComponent`, from the SDK's `Components`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterComponent")] pub fn RegisterComponent(cd: *mut ComponentDescription, componentEntryPoint: ComponentRoutineUPP, global: INTEGER, componentName: Handle, componentInfo: Handle, componentIcon: Handle) -> Component;
}
/// `RegisterComponent`, from the SDK's `Components`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterComponent(cd: *mut ComponentDescription, componentEntryPoint: ComponentRoutineUPP, global: INTEGER, componentName: Handle, componentInfo: Handle, componentIcon: Handle) -> Component {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7001, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) cd as usize as u32,
        a1 = in(reg) componentEntryPoint as usize as u32,
        a2 = in(reg) global as u16,
        a3 = in(reg) componentName as usize as u32,
        a4 = in(reg) componentInfo as usize as u32,
        a5 = in(reg) componentIcon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Component
}

/// `InitCM`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitCM() -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitCM")] fn InitCM() -> u32; }
    let __r = InitCM();
    __r as CMErr
}
/// `InitCM`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitCM() -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0101 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetRefCon`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetRefCon")] pub fn CMGetRefCon(hConn: ConnHandle) -> i32;
}
/// `CMGetRefCon`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetRefCon(hConn: ConnHandle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0103, a0: hConn as usize as u32 };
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
    /// `CMSetRefCon`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetRefCon")] pub fn CMSetRefCon(hConn: ConnHandle, refCon: i32);
}
/// `CMSetRefCon`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetRefCon(hConn: ConnHandle, refCon: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0102, a1: refCon as u32, a0: hConn as usize as u32 };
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
    /// `CMGetUserData`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetUserData")] pub fn CMGetUserData(hConn: ConnHandle) -> i32;
}
/// `CMGetUserData`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetUserData(hConn: ConnHandle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0105, a0: hConn as usize as u32 };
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
    /// `CMSetUserData`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetUserData")] pub fn CMSetUserData(hConn: ConnHandle, userData: i32);
}
/// `CMSetUserData`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetUserData(hConn: ConnHandle, userData: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0104, a1: userData as u32, a0: hConn as usize as u32 };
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
    /// `CMGetToolName`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetToolName")] pub fn CMGetToolName(procID: INTEGER, name: *mut Byte);
}
/// `CMGetToolName`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetToolName(procID: INTEGER, name: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0106, a1: name as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMGetProcID`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMGetProcID(name: ConstStr255Param) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProcID")] fn CMGetProcID(name: ConstStr255Param) -> u32; }
    let __r = CMGetProcID(name);
    __r as INTEGER
}
/// `CMGetProcID`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetProcID(name: ConstStr255Param) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0107, a0: name as usize as u32 };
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
    /// `CMNew`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMNew")] pub fn CMNew(procID: INTEGER, flags: CMRecFlags, desiredSizes: ConstCMBufferSizesParam, refCon: i32, userData: i32) -> ConnHandle;
}
/// `CMNew`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMNew(procID: INTEGER, flags: CMRecFlags, desiredSizes: ConstCMBufferSizesParam, refCon: i32, userData: i32) -> ConnHandle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a4: u32, a3: u32, a2: u32, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0108, a4: userData as u32, a3: refCon as u32, a2: desiredSizes as usize as u32, a1: flags as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ConnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMDispose`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMDispose")] pub fn CMDispose(hConn: ConnHandle);
}
/// `CMDispose`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMDispose(hConn: ConnHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0109, a0: hConn as usize as u32 };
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
    /// `CMIdle`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMIdle")] pub fn CMIdle(hConn: ConnHandle);
}
/// `CMIdle`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMIdle(hConn: ConnHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x010A, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMOpen`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMOpen(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMOpen")] fn CMOpen(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32) -> u32; }
    let __r = CMOpen(hConn, async_, completor, timeout);
    __r as CMErr
}
/// `CMOpen`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMOpen(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u32, a2: u32, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x010B, a3: timeout as u32, a2: completor as usize as u32, a1: async_ as u8, p1: 0, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMListen`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMListen(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMListen")] fn CMListen(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32) -> u32; }
    let __r = CMListen(hConn, async_, completor, timeout);
    __r as CMErr
}
/// `CMListen`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMListen(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u32, a2: u32, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x010C, a3: timeout as u32, a2: completor as usize as u32, a1: async_ as u8, p1: 0, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMAccept`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMAccept(hConn: ConnHandle, accept: Boolean) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMAccept")] fn CMAccept(hConn: ConnHandle, accept: Boolean) -> u32; }
    let __r = CMAccept(hConn, accept);
    __r as CMErr
}
/// `CMAccept`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMAccept(hConn: ConnHandle, accept: Boolean) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x010D, a1: accept as u8, p1: 0, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMClose`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMClose(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, now: Boolean) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMClose")] fn CMClose(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, now: Boolean) -> u32; }
    let __r = CMClose(hConn, async_, completor, timeout, now);
    __r as CMErr
}
/// `CMClose`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMClose(hConn: ConnHandle, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, now: Boolean) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a4: u8, p4: u8, a3: u32, a2: u32, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x010E, a4: now as u8, p4: 0, a3: timeout as u32, a2: completor as usize as u32, a1: async_ as u8, p1: 0, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMAbort`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMAbort(hConn: ConnHandle) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMAbort")] fn CMAbort(hConn: ConnHandle) -> u32; }
    let __r = CMAbort(hConn);
    __r as CMErr
}
/// `CMAbort`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMAbort(hConn: ConnHandle) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x010F, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMStatus`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMStatus(hConn: ConnHandle, sizes: *mut i32, flags: *mut CMStatFlags) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMStatus")] fn CMStatus(hConn: ConnHandle, sizes: *mut i32, flags: *mut CMStatFlags) -> u32; }
    let __r = CMStatus(hConn, sizes, flags);
    __r as CMErr
}
/// `CMStatus`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMStatus(hConn: ConnHandle, sizes: *mut i32, flags: *mut CMStatFlags) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0110, a2: flags as usize as u32, a1: sizes as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMRead`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMRead(hConn: ConnHandle, theBuffer: *mut c_void, toRead: *mut i32, theChannel: CMChannel, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, flags: *mut CMFlags) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMRead")] fn CMRead(hConn: ConnHandle, theBuffer: *mut c_void, toRead: *mut i32, theChannel: CMChannel, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, flags: *mut CMFlags) -> u32; }
    let __r = CMRead(hConn, theBuffer, toRead, theChannel, async_, completor, timeout, flags);
    __r as CMErr
}
/// `CMRead`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMRead(hConn: ConnHandle, theBuffer: *mut c_void, toRead: *mut i32, theChannel: CMChannel, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, flags: *mut CMFlags) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a7: u32, a6: u32, a5: u32, a4: u8, p4: u8, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0111, a7: flags as usize as u32, a6: timeout as u32, a5: completor as usize as u32, a4: async_ as u8, p4: 0, a3: theChannel as u16, a2: toRead as usize as u32, a1: theBuffer as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMWrite`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMWrite(hConn: ConnHandle, theBuffer: *const c_void, toWrite: *mut i32, theChannel: CMChannel, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, flags: CMFlags) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMWrite")] fn CMWrite(hConn: ConnHandle, theBuffer: *const c_void, toWrite: *mut i32, theChannel: CMChannel, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, flags: CMFlags) -> u32; }
    let __r = CMWrite(hConn, theBuffer, toWrite, theChannel, async_, completor, timeout, flags);
    __r as CMErr
}
/// `CMWrite`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMWrite(hConn: ConnHandle, theBuffer: *const c_void, toWrite: *mut i32, theChannel: CMChannel, async_: Boolean, completor: ConnectionCompletionUPP, timeout: i32, flags: CMFlags) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a7: u16, a6: u32, a5: u32, a4: u8, p4: u8, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0112, a7: flags as u16, a6: timeout as u32, a5: completor as usize as u32, a4: async_ as u8, p4: 0, a3: theChannel as u16, a2: toWrite as usize as u32, a1: theBuffer as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMActivate`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMActivate")] pub fn CMActivate(hConn: ConnHandle, activate: Boolean);
}
/// `CMActivate`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMActivate(hConn: ConnHandle, activate: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x0113, a1: activate as u8, p1: 0, a0: hConn as usize as u32 };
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
    /// `CMResume`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMResume")] pub fn CMResume(hConn: ConnHandle, resume: Boolean);
}
/// `CMResume`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMResume(hConn: ConnHandle, resume: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x0114, a1: resume as u8, p1: 0, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMMenu`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMMenu(hConn: ConnHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMMenu")] fn CMMenu(hConn: ConnHandle, menuID: INTEGER, item: INTEGER) -> u32; }
    let __r = CMMenu(hConn, menuID, item);
    __r as Boolean
}
/// `CMMenu`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMMenu(hConn: ConnHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0115, a2: item as u16, a1: menuID as u16, a0: hConn as usize as u32 };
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
    /// `CMReset`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMReset")] pub fn CMReset(hConn: ConnHandle);
}
/// `CMReset`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMReset(hConn: ConnHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0116, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMValidate`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMValidate(hConn: ConnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMValidate")] fn CMValidate(hConn: ConnHandle) -> u32; }
    let __r = CMValidate(hConn);
    __r as Boolean
}
/// `CMValidate`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMValidate(hConn: ConnHandle) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0117, a0: hConn as usize as u32 };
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
    /// `CMDefault`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMDefault")] pub fn CMDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean);
}
/// `CMDefault`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u8, p2: u8, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0118, a2: allocate as u8, p2: 0, a1: procID as u16, a0: theConfig as usize as u32 };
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
    /// `CMSetupPreflight`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetupPreflight")] pub fn CMSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle;
}
/// `CMSetupPreflight`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0123, a1: magicCookie as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `CMSetupFilter`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetupFilter")] fn CMSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> u32; }
    let __r = CMSetupFilter(procID, theConfig, count, theDialog, theEvent, theItem, magicCookie);
    __r as Boolean
}
/// `CMSetupFilter`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a6: u32, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0122, a6: magicCookie as usize as u32, a5: theItem as usize as u32, a4: theEvent as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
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
    /// `CMSetupSetup`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetupSetup")] pub fn CMSetupSetup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32);
}
/// `CMSetupSetup`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetupSetup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0119, a4: magicCookie as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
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
    /// `CMSetupItem`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetupItem")] pub fn CMSetupItem(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32);
}
/// `CMSetupItem`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetupItem(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x011A, a5: magicCookie as usize as u32, a4: theItem as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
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
    /// `CMSetupXCleanup`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetupXCleanup")] pub fn CMSetupXCleanup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32);
}
/// `CMSetupXCleanup`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetupXCleanup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a5: u32, a4: u8, p4: u8, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x012E, a5: magicCookie as usize as u32, a4: OKed as u8, p4: 0, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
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
    /// `CMSetupPostflight`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetupPostflight")] pub fn CMSetupPostflight(procID: INTEGER);
}
/// `CMSetupPostflight`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetupPostflight(procID: INTEGER) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u16 }
    let mut __pb = __Pb { sel: 0x012B, a0: procID as u16 };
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
    /// `CMGetConfig`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetConfig")] pub fn CMGetConfig(hConn: ConnHandle) -> Ptr;
}
/// `CMGetConfig`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetConfig(hConn: ConnHandle) -> Ptr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x011C, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

/// `CMSetConfig`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMSetConfig(hConn: ConnHandle, thePtr: *const c_void) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetConfig")] fn CMSetConfig(hConn: ConnHandle, thePtr: *const c_void) -> u32; }
    let __r = CMSetConfig(hConn, thePtr);
    __r as INTEGER
}
/// `CMSetConfig`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMSetConfig(hConn: ConnHandle, thePtr: *const c_void) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x011D, a1: thePtr as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `CMIntlToEnglish`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMIntlToEnglish(hConn: ConnHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMIntlToEnglish")] fn CMIntlToEnglish(hConn: ConnHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = CMIntlToEnglish(hConn, inputPtr, outputPtr, language);
    __r as OSErr
}
/// `CMIntlToEnglish`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMIntlToEnglish(hConn: ConnHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x011E, a3: language as u16, a2: outputPtr as usize as u32, a1: inputPtr as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

/// `CMEnglishToIntl`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMEnglishToIntl(hConn: ConnHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMEnglishToIntl")] fn CMEnglishToIntl(hConn: ConnHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = CMEnglishToIntl(hConn, inputPtr, outputPtr, language);
    __r as OSErr
}
/// `CMEnglishToIntl`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMEnglishToIntl(hConn: ConnHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x011F, a3: language as u16, a2: outputPtr as usize as u32, a1: inputPtr as usize as u32, a0: hConn as usize as u32 };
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
    /// `CMAddSearch`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMAddSearch")] pub fn CMAddSearch(hConn: ConnHandle, theString: ConstStr255Param, flags: CMSearchFlags, callBack: ConnectionSearchCallBackUPP) -> i32;
}
/// `CMAddSearch`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMAddSearch(hConn: ConnHandle, theString: ConstStr255Param, flags: CMSearchFlags, callBack: ConnectionSearchCallBackUPP) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u32, a2: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0126, a3: callBack as usize as u32, a2: flags as u16, a1: theString as usize as u32, a0: hConn as usize as u32 };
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
    /// `CMRemoveSearch`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMRemoveSearch")] pub fn CMRemoveSearch(hConn: ConnHandle, refnum: i32);
}
/// `CMRemoveSearch`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMRemoveSearch(hConn: ConnHandle, refnum: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0127, a1: refnum as u32, a0: hConn as usize as u32 };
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
    /// `CMClearSearch`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMClearSearch")] pub fn CMClearSearch(hConn: ConnHandle);
}
/// `CMClearSearch`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMClearSearch(hConn: ConnHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0128, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMGetConnEnvirons`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMGetConnEnvirons(hConn: ConnHandle, theEnvirons: *mut ConnEnvironRec) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetConnEnvirons")] fn CMGetConnEnvirons(hConn: ConnHandle, theEnvirons: *mut ConnEnvironRec) -> u32; }
    let __r = CMGetConnEnvirons(hConn, theEnvirons);
    __r as CMErr
}
/// `CMGetConnEnvirons`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetConnEnvirons(hConn: ConnHandle, theEnvirons: *mut ConnEnvironRec) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x012C, a1: theEnvirons as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMChoose`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMChoose(hConn: *mut ConnHandle, where_: Point, idle: ConnectionChooseIdleUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMChoose")] fn CMChoose(hConn: *mut ConnHandle, where_: Point, idle: ConnectionChooseIdleUPP) -> u32; }
    let __r = CMChoose(hConn, where_, idle);
    __r as INTEGER
}
/// `CMChoose`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMChoose(hConn: *mut ConnHandle, where_: Point, idle: ConnectionChooseIdleUPP) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0124, a2: idle as usize as u32, a1: where_ as u32, a0: hConn as usize as u32 };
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
    /// `CMEvent`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMEvent")] pub fn CMEvent(hConn: ConnHandle, theEvent: *const EventRecord);
}
/// `CMEvent`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMEvent(hConn: ConnHandle, theEvent: *const EventRecord) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x012A, a1: theEvent as usize as u32, a0: hConn as usize as u32 };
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
    /// `CMGetErrorString`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetErrorString")] pub fn CMGetErrorString(hConn: ConnHandle, id: INTEGER, errMsg: *mut Byte);
}
/// `CMGetErrorString`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetErrorString(hConn: ConnHandle, id: INTEGER, errMsg: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x012F, a2: errMsg as usize as u32, a1: id as u16, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMNewIOPB`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMNewIOPB(hConn: ConnHandle, theIOPB: *mut CMIOPBPtr) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMNewIOPB")] fn CMNewIOPB(hConn: ConnHandle, theIOPB: *mut CMIOPBPtr) -> u32; }
    let __r = CMNewIOPB(hConn, theIOPB);
    __r as CMErr
}
/// `CMNewIOPB`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMNewIOPB(hConn: ConnHandle, theIOPB: *mut CMIOPBPtr) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0130, a1: theIOPB as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMDisposeIOPB`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMDisposeIOPB(hConn: ConnHandle, theIOPB: CMIOPBPtr) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMDisposeIOPB")] fn CMDisposeIOPB(hConn: ConnHandle, theIOPB: CMIOPBPtr) -> u32; }
    let __r = CMDisposeIOPB(hConn, theIOPB);
    __r as CMErr
}
/// `CMDisposeIOPB`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMDisposeIOPB(hConn: ConnHandle, theIOPB: CMIOPBPtr) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0131, a1: theIOPB as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMPBRead`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMPBRead(hConn: ConnHandle, theIOPB: CMIOPBPtr, async_: Boolean) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMPBRead")] fn CMPBRead(hConn: ConnHandle, theIOPB: CMIOPBPtr, async_: Boolean) -> u32; }
    let __r = CMPBRead(hConn, theIOPB, async_);
    __r as CMErr
}
/// `CMPBRead`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMPBRead(hConn: ConnHandle, theIOPB: CMIOPBPtr, async_: Boolean) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u8, p2: u8, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0132, a2: async_ as u8, p2: 0, a1: theIOPB as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMPBWrite`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMPBWrite(hConn: ConnHandle, theIOPB: CMIOPBPtr, async_: Boolean) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMPBWrite")] fn CMPBWrite(hConn: ConnHandle, theIOPB: CMIOPBPtr, async_: Boolean) -> u32; }
    let __r = CMPBWrite(hConn, theIOPB, async_);
    __r as CMErr
}
/// `CMPBWrite`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMPBWrite(hConn: ConnHandle, theIOPB: CMIOPBPtr, async_: Boolean) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u8, p2: u8, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0133, a2: async_ as u8, p2: 0, a1: theIOPB as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

/// `CMPBIOKill`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMPBIOKill(hConn: ConnHandle, theIOPB: CMIOPBPtr) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMPBIOKill")] fn CMPBIOKill(hConn: ConnHandle, theIOPB: CMIOPBPtr) -> u32; }
    let __r = CMPBIOKill(hConn, theIOPB);
    __r as CMErr
}
/// `CMPBIOKill`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMPBIOKill(hConn: ConnHandle, theIOPB: CMIOPBPtr) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0134, a1: theIOPB as usize as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMBreak`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMBreak")] pub fn CMBreak(hConn: ConnHandle, duration: i32, async_: Boolean, completor: ConnectionCompletionUPP);
}
/// `CMBreak`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMBreak(hConn: ConnHandle, duration: i32, async_: Boolean, completor: ConnectionCompletionUPP) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u32, a2: u8, p2: u8, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0125, a3: completor as usize as u32, a2: async_ as u8, p2: 0, a1: duration as u32, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `CMIOKill`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMIOKill(hConn: ConnHandle, which: INTEGER) -> CMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMIOKill")] fn CMIOKill(hConn: ConnHandle, which: INTEGER) -> u32; }
    let __r = CMIOKill(hConn, which);
    __r as CMErr
}
/// `CMIOKill`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMIOKill(hConn: ConnHandle, which: INTEGER) -> CMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0129, a1: which as u16, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CMErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetVersion`, from the SDK's `Connections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetVersion")] pub fn CMGetVersion(hConn: ConnHandle) -> Handle;
}
/// `CMGetVersion`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetVersion(hConn: ConnHandle) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0120, a0: hConn as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `CMGetCMVersion`, from the SDK's `Connections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CMGetCMVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetCMVersion")] fn CMGetCMVersion() -> u32; }
    let __r = CMGetCMVersion();
    __r as INTEGER
}
/// `CMGetCMVersion`, from the SDK's `Connections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CMGetCMVersion() -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0121 };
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
    /// `InitContextualMenus`, from the SDK's `ContextualMenus`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitContextualMenus")] pub fn InitContextualMenus() -> OSStatus;
}
/// `InitContextualMenus`, from the SDK's `ContextualMenus`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitContextualMenus() -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7001, 0xAA72",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

/// `IsShowContextualMenuClick`, from the SDK's `ContextualMenus`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsShowContextualMenuClick(inEvent: *const EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsShowContextualMenuClick")] fn IsShowContextualMenuClick(inEvent: *const EventRecord) -> u32; }
    let __r = IsShowContextualMenuClick(inEvent);
    __r as Boolean
}
/// `IsShowContextualMenuClick`, from the SDK's `ContextualMenus`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsShowContextualMenuClick(inEvent: *const EventRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xAA72",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inEvent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ContextualMenuSelect`, from the SDK's `ContextualMenus`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ContextualMenuSelect")] pub fn ContextualMenuSelect(inMenu: MenuHandle, inGlobalLocation: Point, inReserved: Boolean, inHelpType: UInt32, inHelpItemString: ConstStr255Param, inSelection: *const AEDesc, outUserSelectionType: *mut UInt32, outMenuID: *mut SInt16, outMenuItem: *mut UInt16) -> OSStatus;
}
/// `ContextualMenuSelect`, from the SDK's `ContextualMenus`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ContextualMenuSelect(inMenu: MenuHandle, inGlobalLocation: Point, inReserved: Boolean, inHelpType: UInt32, inHelpItemString: ConstStr255Param, inSelection: *const AEDesc, outUserSelectionType: *mut UInt32, outMenuID: *mut SInt16, outMenuItem: *mut UInt16) -> OSStatus {
    let __a: [u32; 9] = [inMenu as usize as u32, inGlobalLocation as u32, inReserved as u32, inHelpType as u32, inHelpItemString as usize as u32, inSelection as usize as u32, outUserSelectionType as usize as u32, outMenuID as usize as u32, outMenuItem as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.b (11,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x7003, 0xAA72",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

/// `ProcessIsContextualMenuClient`, from the SDK's `ContextualMenus`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ProcessIsContextualMenuClient(inPSN: *mut ProcessSerialNumber) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ProcessIsContextualMenuClient")] fn ProcessIsContextualMenuClient(inPSN: *mut ProcessSerialNumber) -> u32; }
    let __r = ProcessIsContextualMenuClient(inPSN);
    __r as Boolean
}
/// `ProcessIsContextualMenuClient`, from the SDK's `ContextualMenus`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ProcessIsContextualMenuClient(inPSN: *mut ProcessSerialNumber) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7004, 0xAA72",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inPSN as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetControlTitle` (trap `0xA95F`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetControlTitle")] pub fn SetControlTitle(c: ControlHandle, t: ConstStringPtr);
}
/// `SetControlTitle` (trap `0xA95F`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetControlTitle(c: ControlHandle, t: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA95F",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) t as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetControlTitle` (trap `0xA95E`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetControlTitle")] pub fn GetControlTitle(c: ControlHandle, t: StringPtr);
}
/// `GetControlTitle` (trap `0xA95E`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetControlTitle(c: ControlHandle, t: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA95E",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) t as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HideControl` (trap `0xA958`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideControl")] pub fn HideControl(c: ControlHandle);
}
/// `HideControl` (trap `0xA958`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HideControl(c: ControlHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA958",
        a0 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowControl` (trap `0xA957`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowControl")] pub fn ShowControl(c: ControlHandle);
}
/// `ShowControl` (trap `0xA957`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowControl(c: ControlHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA957",
        a0 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HiliteControl` (trap `0xA95D`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HiliteControl")] pub fn HiliteControl(c: ControlHandle, state: INTEGER);
}
/// `HiliteControl` (trap `0xA95D`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiliteControl(c: ControlHandle, state: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA95D",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) state as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawControls` (trap `0xA969`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawControls")] pub fn DrawControls(w: WindowPtr);
}
/// `DrawControls` (trap `0xA969`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawControls(w: WindowPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA969",
        a0 = in(reg) w as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Draw1Control` (trap `0xA96D`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Draw1Control")] pub fn Draw1Control(c: ControlHandle);
}
/// `Draw1Control` (trap `0xA96D`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Draw1Control(c: ControlHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA96D",
        a0 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpdateControls` (trap `0xA953`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateControls")] pub fn UpdateControls(wp: WindowPtr, rh: RgnHandle);
}
/// `UpdateControls` (trap `0xA953`), from the SDK's `ControlMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateControls(wp: WindowPtr, rh: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA953",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg) rh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewControl` (trap `0xA954`), from the SDK's `ControlMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewControl")] pub fn NewControl(wst: WindowPtr, r: *const Rect, title: ConstStringPtr, vis: Boolean, value: INTEGER, min: INTEGER, max: INTEGER, procid: INTEGER, rc: LONGINT) -> ControlHandle;
}
