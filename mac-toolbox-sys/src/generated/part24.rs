#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetAsynchronous`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetAsynchronous")] pub fn OTSetAsynchronous(ref_: ProviderRef) -> OSStatus;
}
/// `OTSetAsynchronous`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSetAsynchronous(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTSetAsynchronous(_a0: u32) -> u32; }
    let __r = __mtb_OTSetAsynchronous(ref_ as usize as u32);
    __r as OSStatus
}

/// `OTIsSynchronous`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsSynchronous(ref_: ProviderRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsSynchronous")] fn OTIsSynchronous(ref_: ProviderRef) -> u32; }
    let __r = OTIsSynchronous(ref_);
    __r as Boolean
}
/// `OTIsSynchronous`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIsSynchronous(ref_: ProviderRef) -> Boolean {
    extern "C" { fn __mtb_OTIsSynchronous(_a0: u32) -> u32; }
    let __r = __mtb_OTIsSynchronous(ref_ as usize as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetBlocking`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetBlocking")] pub fn OTSetBlocking(ref_: ProviderRef) -> OSStatus;
}
/// `OTSetBlocking`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSetBlocking(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTSetBlocking(_a0: u32) -> u32; }
    let __r = __mtb_OTSetBlocking(ref_ as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetNonBlocking`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetNonBlocking")] pub fn OTSetNonBlocking(ref_: ProviderRef) -> OSStatus;
}
/// `OTSetNonBlocking`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSetNonBlocking(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTSetNonBlocking(_a0: u32) -> u32; }
    let __r = __mtb_OTSetNonBlocking(ref_ as usize as u32);
    __r as OSStatus
}

/// `OTIsBlocking`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsBlocking(ref_: ProviderRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsBlocking")] fn OTIsBlocking(ref_: ProviderRef) -> u32; }
    let __r = OTIsBlocking(ref_);
    __r as Boolean
}
/// `OTIsBlocking`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIsBlocking(ref_: ProviderRef) -> Boolean {
    extern "C" { fn __mtb_OTIsBlocking(_a0: u32) -> u32; }
    let __r = __mtb_OTIsBlocking(ref_ as usize as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInstallNotifier`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInstallNotifier")] pub fn OTInstallNotifier(ref_: ProviderRef, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus;
}
/// `OTInstallNotifier`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInstallNotifier(ref_: ProviderRef, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus {
    extern "C" { fn __mtb_OTInstallNotifier(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTInstallNotifier(ref_ as usize as u32, ::core::mem::transmute::<OTNotifyUPP, u32>(proc), contextPtr as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRemoveNotifier`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveNotifier")] pub fn OTRemoveNotifier(ref_: ProviderRef);
}
/// `OTRemoveNotifier`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRemoveNotifier(ref_: ProviderRef) {
    extern "C" { fn __mtb_OTRemoveNotifier(_a0: u32); }
    __mtb_OTRemoveNotifier(ref_ as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTUseSyncIdleEvents`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTUseSyncIdleEvents")] pub fn OTUseSyncIdleEvents(ref_: ProviderRef, useEvents: Boolean) -> OSStatus;
}
/// `OTUseSyncIdleEvents`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTUseSyncIdleEvents(ref_: ProviderRef, useEvents: Boolean) -> OSStatus {
    extern "C" { fn __mtb_OTUseSyncIdleEvents(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTUseSyncIdleEvents(ref_ as usize as u32, useEvents as u32);
    __r as OSStatus
}

/// `OTEnterNotifier`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTEnterNotifier(ref_: ProviderRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTEnterNotifier")] fn OTEnterNotifier(ref_: ProviderRef) -> u32; }
    let __r = OTEnterNotifier(ref_);
    __r as Boolean
}
/// `OTEnterNotifier`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTEnterNotifier(ref_: ProviderRef) -> Boolean {
    extern "C" { fn __mtb_OTEnterNotifier(_a0: u32) -> u32; }
    let __r = __mtb_OTEnterNotifier(ref_ as usize as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLeaveNotifier`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLeaveNotifier")] pub fn OTLeaveNotifier(ref_: ProviderRef);
}
/// `OTLeaveNotifier`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTLeaveNotifier(ref_: ProviderRef) {
    extern "C" { fn __mtb_OTLeaveNotifier(_a0: u32); }
    __mtb_OTLeaveNotifier(ref_ as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAckSends`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAckSends")] pub fn OTAckSends(ref_: ProviderRef) -> OSStatus;
}
/// `OTAckSends`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAckSends(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTAckSends(_a0: u32) -> u32; }
    let __r = __mtb_OTAckSends(ref_ as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDontAckSends`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDontAckSends")] pub fn OTDontAckSends(ref_: ProviderRef) -> OSStatus;
}
/// `OTDontAckSends`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTDontAckSends(ref_: ProviderRef) -> OSStatus {
    extern "C" { fn __mtb_OTDontAckSends(_a0: u32) -> u32; }
    let __r = __mtb_OTDontAckSends(ref_ as usize as u32);
    __r as OSStatus
}

/// `OTIsAckingSends`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsAckingSends(ref_: ProviderRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsAckingSends")] fn OTIsAckingSends(ref_: ProviderRef) -> u32; }
    let __r = OTIsAckingSends(ref_);
    __r as Boolean
}
/// `OTIsAckingSends`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIsAckingSends(ref_: ProviderRef) -> Boolean {
    extern "C" { fn __mtb_OTIsAckingSends(_a0: u32) -> u32; }
    let __r = __mtb_OTIsAckingSends(ref_ as usize as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCancelSynchronousCalls`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelSynchronousCalls")] pub fn OTCancelSynchronousCalls(ref_: ProviderRef, err: OSStatus) -> OSStatus;
}
/// `OTCancelSynchronousCalls`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCancelSynchronousCalls(ref_: ProviderRef, err: OSStatus) -> OSStatus {
    extern "C" { fn __mtb_OTCancelSynchronousCalls(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTCancelSynchronousCalls(ref_ as usize as u32, err as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTIoctl`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIoctl")] pub fn OTIoctl(ref_: ProviderRef, cmd: UInt32, data: *mut c_void) -> SInt32;
}
/// `OTIoctl`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIoctl(ref_: ProviderRef, cmd: UInt32, data: *mut c_void) -> SInt32 {
    extern "C" { fn __mtb_OTIoctl(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTIoctl(ref_ as usize as u32, cmd as u32, data as usize as u32);
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetProviderPortRef`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetProviderPortRef")] pub fn OTGetProviderPortRef(ref_: ProviderRef) -> OTPortRef;
}
/// `OTGetProviderPortRef`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetProviderPortRef(ref_: ProviderRef) -> OTPortRef {
    extern "C" { fn __mtb_OTGetProviderPortRef(_a0: u32) -> u32; }
    let __r = __mtb_OTGetProviderPortRef(ref_ as usize as u32);
    __r as OTPortRef
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetEndpointInfo`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetEndpointInfo")] pub fn OTGetEndpointInfo(ref_: EndpointRef, info: *mut TEndpointInfo) -> OSStatus;
}
/// `OTGetEndpointInfo`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetEndpointInfo(ref_: EndpointRef, info: *mut TEndpointInfo) -> OSStatus {
    extern "C" { fn __mtb_OTGetEndpointInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTGetEndpointInfo(ref_ as usize as u32, info as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetEndpointState`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetEndpointState")] pub fn OTGetEndpointState(ref_: EndpointRef) -> OTResult;
}
/// `OTGetEndpointState`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetEndpointState(ref_: EndpointRef) -> OTResult {
    extern "C" { fn __mtb_OTGetEndpointState(_a0: u32) -> u32; }
    let __r = __mtb_OTGetEndpointState(ref_ as usize as u32);
    __r as OTResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLook`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLook")] pub fn OTLook(ref_: EndpointRef) -> OTResult;
}
/// `OTLook`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTLook(ref_: EndpointRef) -> OTResult {
    extern "C" { fn __mtb_OTLook(_a0: u32) -> u32; }
    let __r = __mtb_OTLook(ref_ as usize as u32);
    __r as OTResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCountDataBytes`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCountDataBytes")] pub fn OTCountDataBytes(ref_: EndpointRef, countPtr: *mut OTByteCount) -> OSStatus;
}
/// `OTCountDataBytes`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCountDataBytes(ref_: EndpointRef, countPtr: *mut OTByteCount) -> OSStatus {
    extern "C" { fn __mtb_OTCountDataBytes(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTCountDataBytes(ref_ as usize as u32, countPtr as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetProtAddress`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetProtAddress")] pub fn OTGetProtAddress(ref_: EndpointRef, boundAddr: *mut TBind, peerAddr: *mut TBind) -> OSStatus;
}
/// `OTGetProtAddress`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetProtAddress(ref_: EndpointRef, boundAddr: *mut TBind, peerAddr: *mut TBind) -> OSStatus {
    extern "C" { fn __mtb_OTGetProtAddress(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTGetProtAddress(ref_ as usize as u32, boundAddr as usize as u32, peerAddr as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTResolveAddress`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTResolveAddress")] pub fn OTResolveAddress(ref_: EndpointRef, reqAddr: *mut TBind, retAddr: *mut TBind, timeOut: OTTimeout) -> OSStatus;
}
/// `OTResolveAddress`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTResolveAddress(ref_: EndpointRef, reqAddr: *mut TBind, retAddr: *mut TBind, timeOut: OTTimeout) -> OSStatus {
    extern "C" { fn __mtb_OTResolveAddress(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTResolveAddress(ref_ as usize as u32, reqAddr as usize as u32, retAddr as usize as u32, timeOut as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFree`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFree")] pub fn OTFree(ptr: *mut c_void, structType: OTStructType) -> OTResult;
}
/// `OTFree`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTFree(ptr: *mut c_void, structType: OTStructType) -> OTResult {
    extern "C" { fn __mtb_OTFree(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTFree(ptr as usize as u32, structType as u32);
    __r as OTResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTOptionManagement`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTOptionManagement")] pub fn OTOptionManagement(ref_: EndpointRef, req: *mut TOptMgmt, ret: *mut TOptMgmt) -> OSStatus;
}
/// `OTOptionManagement`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTOptionManagement(ref_: EndpointRef, req: *mut TOptMgmt, ret: *mut TOptMgmt) -> OSStatus {
    extern "C" { fn __mtb_OTOptionManagement(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTOptionManagement(ref_ as usize as u32, req as usize as u32, ret as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTNextOption`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTNextOption")] pub fn OTNextOption(buffer: *mut UInt8, buflen: UInt32, prevOptPtr: *mut *mut TOption) -> OSStatus;
}
/// `OTNextOption`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTNextOption(buffer: *mut UInt8, buflen: UInt32, prevOptPtr: *mut *mut TOption) -> OSStatus {
    let _ = (buffer, buflen, prevOptPtr, );
    -3201i32 as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFindOption`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFindOption")] pub fn OTFindOption(buffer: *mut UInt8, buflen: UInt32, level: OTXTILevel, name: OTXTIName) -> *mut TOption;
}
/// `OTFindOption`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTFindOption(buffer: *mut UInt8, buflen: UInt32, level: OTXTILevel, name: OTXTIName) -> *mut TOption {
    let _ = (buffer, buflen, level, name, );
    0usize as *mut TOption
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTBind`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTBind")] pub fn OTBind(ref_: EndpointRef, reqAddr: *mut TBind, retAddr: *mut TBind) -> OSStatus;
}
/// `OTBind`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTBind(ref_: EndpointRef, reqAddr: *mut TBind, retAddr: *mut TBind) -> OSStatus {
    extern "C" { fn __mtb_OTBind(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTBind(ref_ as usize as u32, reqAddr as usize as u32, retAddr as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTUnbind`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTUnbind")] pub fn OTUnbind(ref_: EndpointRef) -> OSStatus;
}
/// `OTUnbind`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTUnbind(ref_: EndpointRef) -> OSStatus {
    extern "C" { fn __mtb_OTUnbind(_a0: u32) -> u32; }
    let __r = __mtb_OTUnbind(ref_ as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTConnect`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTConnect")] pub fn OTConnect(ref_: EndpointRef, sndCall: *mut TCall, rcvCall: *mut TCall) -> OSStatus;
}
/// `OTConnect`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTConnect(ref_: EndpointRef, sndCall: *mut TCall, rcvCall: *mut TCall) -> OSStatus {
    extern "C" { fn __mtb_OTConnect(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTConnect(ref_ as usize as u32, sndCall as usize as u32, rcvCall as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvConnect`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvConnect")] pub fn OTRcvConnect(ref_: EndpointRef, call: *mut TCall) -> OSStatus;
}
/// `OTRcvConnect`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRcvConnect(ref_: EndpointRef, call: *mut TCall) -> OSStatus {
    extern "C" { fn __mtb_OTRcvConnect(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTRcvConnect(ref_ as usize as u32, call as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTListen`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTListen")] pub fn OTListen(ref_: EndpointRef, call: *mut TCall) -> OSStatus;
}
/// `OTListen`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTListen(ref_: EndpointRef, call: *mut TCall) -> OSStatus {
    extern "C" { fn __mtb_OTListen(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTListen(ref_ as usize as u32, call as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAccept`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAccept")] pub fn OTAccept(listener: EndpointRef, worker: EndpointRef, call: *mut TCall) -> OSStatus;
}
/// `OTAccept`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAccept(listener: EndpointRef, worker: EndpointRef, call: *mut TCall) -> OSStatus {
    extern "C" { fn __mtb_OTAccept(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTAccept(listener as usize as u32, worker as usize as u32, call as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndDisconnect`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndDisconnect")] pub fn OTSndDisconnect(ref_: EndpointRef, call: *mut TCall) -> OSStatus;
}
/// `OTSndDisconnect`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSndDisconnect(ref_: EndpointRef, call: *mut TCall) -> OSStatus {
    extern "C" { fn __mtb_OTSndDisconnect(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTSndDisconnect(ref_ as usize as u32, call as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndOrderlyDisconnect`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndOrderlyDisconnect")] pub fn OTSndOrderlyDisconnect(ref_: EndpointRef) -> OSStatus;
}
/// `OTSndOrderlyDisconnect`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSndOrderlyDisconnect(ref_: EndpointRef) -> OSStatus {
    extern "C" { fn __mtb_OTSndOrderlyDisconnect(_a0: u32) -> u32; }
    let __r = __mtb_OTSndOrderlyDisconnect(ref_ as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvDisconnect`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvDisconnect")] pub fn OTRcvDisconnect(ref_: EndpointRef, discon: *mut TDiscon) -> OSStatus;
}
/// `OTRcvDisconnect`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRcvDisconnect(ref_: EndpointRef, discon: *mut TDiscon) -> OSStatus {
    extern "C" { fn __mtb_OTRcvDisconnect(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTRcvDisconnect(ref_ as usize as u32, discon as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvOrderlyDisconnect`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvOrderlyDisconnect")] pub fn OTRcvOrderlyDisconnect(ref_: EndpointRef) -> OSStatus;
}
/// `OTRcvOrderlyDisconnect`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRcvOrderlyDisconnect(ref_: EndpointRef) -> OSStatus {
    extern "C" { fn __mtb_OTRcvOrderlyDisconnect(_a0: u32) -> u32; }
    let __r = __mtb_OTRcvOrderlyDisconnect(ref_ as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcv`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcv")] pub fn OTRcv(ref_: EndpointRef, buf: *mut c_void, nbytes: OTByteCount, flags: *mut OTFlags) -> OTResult;
}
/// `OTRcv`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRcv(ref_: EndpointRef, buf: *mut c_void, nbytes: OTByteCount, flags: *mut OTFlags) -> OTResult {
    extern "C" { fn __mtb_OTRcv(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTRcv(ref_ as usize as u32, buf as usize as u32, nbytes as u32, flags as usize as u32);
    __r as OTResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSnd`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSnd")] pub fn OTSnd(ref_: EndpointRef, buf: *mut c_void, nbytes: OTByteCount, flags: OTFlags) -> OTResult;
}
/// `OTSnd`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSnd(ref_: EndpointRef, buf: *mut c_void, nbytes: OTByteCount, flags: OTFlags) -> OTResult {
    extern "C" { fn __mtb_OTSnd(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTSnd(ref_ as usize as u32, buf as usize as u32, nbytes as u32, flags as u32);
    __r as OTResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndUData`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndUData")] pub fn OTSndUData(ref_: EndpointRef, udata: *mut TUnitData) -> OSStatus;
}
/// `OTSndUData`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSndUData(ref_: EndpointRef, udata: *mut TUnitData) -> OSStatus {
    extern "C" { fn __mtb_OTSndUData(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTSndUData(ref_ as usize as u32, udata as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvUData`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvUData")] pub fn OTRcvUData(ref_: EndpointRef, udata: *mut TUnitData, flags: *mut OTFlags) -> OSStatus;
}
/// `OTRcvUData`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRcvUData(ref_: EndpointRef, udata: *mut TUnitData, flags: *mut OTFlags) -> OSStatus {
    extern "C" { fn __mtb_OTRcvUData(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTRcvUData(ref_ as usize as u32, udata as usize as u32, flags as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvUDErr`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvUDErr")] pub fn OTRcvUDErr(ref_: EndpointRef, uderr: *mut TUDErr) -> OSStatus;
}
/// `OTRcvUDErr`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRcvUDErr(ref_: EndpointRef, uderr: *mut TUDErr) -> OSStatus {
    extern "C" { fn __mtb_OTRcvUDErr(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTRcvUDErr(ref_ as usize as u32, uderr as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTIdle`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIdle")] pub fn OTIdle();
}
/// `OTIdle`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIdle() {
    extern "C" { fn __mtb_OTIdle(); }
    __mtb_OTIdle();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDelay`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDelay")] pub fn OTDelay(seconds: UInt32) -> OSStatus;
}
/// `OTDelay`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTDelay(seconds: UInt32) -> OSStatus {
    let _ = (seconds, );
    -3201i32 as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateConfiguration`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateConfiguration")] pub fn OTCreateConfiguration(path: *const c_char) -> OTConfigurationRef;
}
/// `OTCreateConfiguration`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCreateConfiguration(path: *const c_char) -> OTConfigurationRef {
    extern "C" { fn __mtb_OTCreateConfiguration(_a0: u32) -> u32; }
    let __r = __mtb_OTCreateConfiguration(path as usize as u32);
    __r as usize as OTConfigurationRef
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCloneConfiguration`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCloneConfiguration")] pub fn OTCloneConfiguration(cfig: OTConfigurationRef) -> OTConfigurationRef;
}
/// `OTCloneConfiguration`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCloneConfiguration(cfig: OTConfigurationRef) -> OTConfigurationRef {
    extern "C" { fn __mtb_OTCloneConfiguration(_a0: u32) -> u32; }
    let __r = __mtb_OTCloneConfiguration(cfig as usize as u32);
    __r as usize as OTConfigurationRef
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDestroyConfiguration`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDestroyConfiguration")] pub fn OTDestroyConfiguration(cfig: OTConfigurationRef);
}
/// `OTDestroyConfiguration`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTDestroyConfiguration(cfig: OTConfigurationRef) {
    extern "C" { fn __mtb_OTDestroyConfiguration(_a0: u32); }
    __mtb_OTDestroyConfiguration(cfig as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFreeMem`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFreeMem")] pub fn OTFreeMem(mem: *mut c_void);
}
/// `OTFreeMem`, from the SDK's `OpenTransport`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTFreeMem(mem: *mut c_void) {
    extern "C" { fn __mtb_OTFreeMem(_a0: u32); }
    __mtb_OTFreeMem(mem as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTMemcpy`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTMemcpy")] pub fn OTMemcpy(dest: *mut c_void, src: *const c_void, nBytes: OTByteCount);
}
/// `OTMemcpy`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTMemcpy(dest: *mut c_void, src: *const c_void, nBytes: OTByteCount) {
    let _ = (dest, src, nBytes, );
    
}

/// `OTMemcmp`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTMemcmp(mem1: *const c_void, mem2: *const c_void, nBytes: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTMemcmp")] fn OTMemcmp(mem1: *const c_void, mem2: *const c_void, nBytes: OTByteCount) -> u32; }
    let __r = OTMemcmp(mem1, mem2, nBytes);
    __r as Boolean
}
/// `OTMemcmp`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTMemcmp(mem1: *const c_void, mem2: *const c_void, nBytes: OTByteCount) -> Boolean {
    let _ = (mem1, mem2, nBytes, );
    0 as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTMemmove`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTMemmove")] pub fn OTMemmove(dest: *mut c_void, src: *const c_void, nBytes: OTByteCount);
}
/// `OTMemmove`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTMemmove(dest: *mut c_void, src: *const c_void, nBytes: OTByteCount) {
    let _ = (dest, src, nBytes, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTMemzero`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTMemzero")] pub fn OTMemzero(dest: *mut c_void, nBytes: OTByteCount);
}
/// `OTMemzero`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTMemzero(dest: *mut c_void, nBytes: OTByteCount) {
    let _ = (dest, nBytes, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTMemset`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTMemset")] pub fn OTMemset(dest: *mut c_void, toSet: OTUInt8Param, nBytes: OTByteCount);
}
/// `OTMemset`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTMemset(dest: *mut c_void, toSet: OTUInt8Param, nBytes: OTByteCount) {
    let _ = (dest, toSet, nBytes, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStrLength`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStrLength")] pub fn OTStrLength(str: *const c_char) -> OTByteCount;
}
/// `OTStrLength`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTStrLength(str: *const c_char) -> OTByteCount {
    let _ = (str, );
    -3201i32 as OTByteCount
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStrCopy`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStrCopy")] pub fn OTStrCopy(dest: *mut c_char, src: *const c_char);
}
/// `OTStrCopy`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTStrCopy(dest: *mut c_char, src: *const c_char) {
    let _ = (dest, src, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStrCat`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStrCat")] pub fn OTStrCat(dest: *mut c_char, src: *const c_char);
}
/// `OTStrCat`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTStrCat(dest: *mut c_char, src: *const c_char) {
    let _ = (dest, src, );
    
}

/// `OTStrEqual`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTStrEqual(src1: *const c_char, src2: *const c_char) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStrEqual")] fn OTStrEqual(src1: *const c_char, src2: *const c_char) -> u32; }
    let __r = OTStrEqual(src1, src2);
    __r as Boolean
}
/// `OTStrEqual`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTStrEqual(src1: *const c_char, src2: *const c_char) -> Boolean {
    let _ = (src1, src2, );
    0 as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetTimeStamp`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetTimeStamp")] pub fn OTGetTimeStamp(currentTime: *mut OTTimeStamp);
}
/// `OTGetTimeStamp`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetTimeStamp(currentTime: *mut OTTimeStamp) {
    let _ = (currentTime, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSubtractTimeStamps`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSubtractTimeStamps")] pub fn OTSubtractTimeStamps(result: *mut OTTimeStamp, startTime: *mut OTTimeStamp, endEnd: *mut OTTimeStamp) -> *mut OTTimeStamp;
}
/// `OTSubtractTimeStamps`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTSubtractTimeStamps(result: *mut OTTimeStamp, startTime: *mut OTTimeStamp, endEnd: *mut OTTimeStamp) -> *mut OTTimeStamp {
    let _ = (result, startTime, endEnd, );
    0usize as *mut OTTimeStamp
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTTimeStampInMilliseconds`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTTimeStampInMilliseconds")] pub fn OTTimeStampInMilliseconds(delta: *mut OTTimeStamp) -> UInt32;
}
/// `OTTimeStampInMilliseconds`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTTimeStampInMilliseconds(delta: *mut OTTimeStamp) -> UInt32 {
    let _ = (delta, );
    -3201i32 as UInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTTimeStampInMicroseconds`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTTimeStampInMicroseconds")] pub fn OTTimeStampInMicroseconds(delta: *mut OTTimeStamp) -> UInt32;
}
/// `OTTimeStampInMicroseconds`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTTimeStampInMicroseconds(delta: *mut OTTimeStamp) -> UInt32 {
    let _ = (delta, );
    -3201i32 as UInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTElapsedMilliseconds`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTElapsedMilliseconds")] pub fn OTElapsedMilliseconds(startTime: *mut OTTimeStamp) -> UInt32;
}
/// `OTElapsedMilliseconds`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTElapsedMilliseconds(startTime: *mut OTTimeStamp) -> UInt32 {
    let _ = (startTime, );
    -3201i32 as UInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTElapsedMicroseconds`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTElapsedMicroseconds")] pub fn OTElapsedMicroseconds(startTime: *mut OTTimeStamp) -> UInt32;
}
/// `OTElapsedMicroseconds`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTElapsedMicroseconds(startTime: *mut OTTimeStamp) -> UInt32 {
    let _ = (startTime, );
    -3201i32 as UInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetClockTimeInSecs`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetClockTimeInSecs")] pub fn OTGetClockTimeInSecs() -> UInt32;
}
/// `OTGetClockTimeInSecs`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetClockTimeInSecs() -> UInt32 {

    -3201i32 as UInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLIFOEnqueue`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLIFOEnqueue")] pub fn OTLIFOEnqueue(list: *mut OTLIFO, link: *mut OTLink);
}
/// `OTLIFOEnqueue`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTLIFOEnqueue(list: *mut OTLIFO, link: *mut OTLink) {
    let _ = (list, link, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLIFODequeue`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLIFODequeue")] pub fn OTLIFODequeue(list: *mut OTLIFO) -> *mut OTLink;
}
/// `OTLIFODequeue`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTLIFODequeue(list: *mut OTLIFO) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLIFOStealList`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLIFOStealList")] pub fn OTLIFOStealList(list: *mut OTLIFO) -> *mut OTLink;
}
/// `OTLIFOStealList`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTLIFOStealList(list: *mut OTLIFO) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTReverseList`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTReverseList")] pub fn OTReverseList(list: *mut OTLink) -> *mut OTLink;
}
/// `OTReverseList`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTReverseList(list: *mut OTLink) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAddFirst`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAddFirst")] pub fn OTAddFirst(list: *mut OTList, link: *mut OTLink);
}
/// `OTAddFirst`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAddFirst(list: *mut OTList, link: *mut OTLink) {
    let _ = (list, link, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAddLast`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAddLast")] pub fn OTAddLast(list: *mut OTList, link: *mut OTLink);
}
/// `OTAddLast`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAddLast(list: *mut OTList, link: *mut OTLink) {
    let _ = (list, link, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRemoveFirst`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveFirst")] pub fn OTRemoveFirst(list: *mut OTList) -> *mut OTLink;
}
/// `OTRemoveFirst`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRemoveFirst(list: *mut OTList) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRemoveLast`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveLast")] pub fn OTRemoveLast(list: *mut OTList) -> *mut OTLink;
}
/// `OTRemoveLast`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRemoveLast(list: *mut OTList) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetFirst`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetFirst")] pub fn OTGetFirst(list: *mut OTList) -> *mut OTLink;
}
/// `OTGetFirst`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetFirst(list: *mut OTList) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetLast`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetLast")] pub fn OTGetLast(list: *mut OTList) -> *mut OTLink;
}
/// `OTGetLast`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetLast(list: *mut OTList) -> *mut OTLink {
    let _ = (list, );
    0usize as *mut OTLink
}

/// `OTIsInList`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsInList(list: *mut OTList, link: *mut OTLink) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsInList")] fn OTIsInList(list: *mut OTList, link: *mut OTLink) -> u32; }
    let __r = OTIsInList(list, link);
    __r as Boolean
}
/// `OTIsInList`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIsInList(list: *mut OTList, link: *mut OTLink) -> Boolean {
    let _ = (list, link, );
    0 as Boolean
}

/// `OTRemoveLink`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTRemoveLink(list: *mut OTList, link: *mut OTLink) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveLink")] fn OTRemoveLink(list: *mut OTList, link: *mut OTLink) -> u32; }
    let __r = OTRemoveLink(list, link);
    __r as Boolean
}
/// `OTRemoveLink`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTRemoveLink(list: *mut OTList, link: *mut OTLink) -> Boolean {
    let _ = (list, link, );
    0 as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetIndexedLink`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetIndexedLink")] pub fn OTGetIndexedLink(list: *mut OTList, index: OTItemCount) -> *mut OTLink;
}
/// `OTGetIndexedLink`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTGetIndexedLink(list: *mut OTList, index: OTItemCount) -> *mut OTLink {
    let _ = (list, index, );
    0usize as *mut OTLink
}

/// `OTScheduleDeferredTask`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTScheduleDeferredTask(dtCookie: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTScheduleDeferredTask")] fn OTScheduleDeferredTask(dtCookie: i32) -> u32; }
    let __r = OTScheduleDeferredTask(dtCookie);
    __r as Boolean
}
/// `OTScheduleDeferredTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTScheduleDeferredTask(dtCookie: i32) -> Boolean {
    let _ = (dtCookie, );
    0 as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDestroyDeferredTask`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDestroyDeferredTask")] pub fn OTDestroyDeferredTask(dtCookie: i32) -> OSStatus;
}
/// `OTDestroyDeferredTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTDestroyDeferredTask(dtCookie: i32) -> OSStatus {
    let _ = (dtCookie, );
    -3201i32 as OSStatus
}

/// `OTScheduleSystemTask`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTScheduleSystemTask(stCookie: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTScheduleSystemTask")] fn OTScheduleSystemTask(stCookie: i32) -> u32; }
    let __r = OTScheduleSystemTask(stCookie);
    __r as Boolean
}
/// `OTScheduleSystemTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTScheduleSystemTask(stCookie: i32) -> Boolean {
    let _ = (stCookie, );
    0 as Boolean
}

/// `OTCancelSystemTask`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCancelSystemTask(stCookie: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelSystemTask")] fn OTCancelSystemTask(stCookie: i32) -> u32; }
    let __r = OTCancelSystemTask(stCookie);
    __r as Boolean
}
/// `OTCancelSystemTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCancelSystemTask(stCookie: i32) -> Boolean {
    let _ = (stCookie, );
    0 as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDestroySystemTask`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDestroySystemTask")] pub fn OTDestroySystemTask(stCookie: i32) -> OSStatus;
}
/// `OTDestroySystemTask`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTDestroySystemTask(stCookie: i32) -> OSStatus {
    let _ = (stCookie, );
    -3201i32 as OSStatus
}

/// `OTCanMakeSyncCall`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCanMakeSyncCall() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCanMakeSyncCall")] fn OTCanMakeSyncCall() -> u32; }
    let __r = OTCanMakeSyncCall();
    __r as Boolean
}
/// `OTCanMakeSyncCall`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCanMakeSyncCall() -> Boolean {

    0 as Boolean
}

/// `OTIsAtInterruptLevel`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsAtInterruptLevel() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsAtInterruptLevel")] fn OTIsAtInterruptLevel() -> u32; }
    let __r = OTIsAtInterruptLevel();
    __r as Boolean
}
/// `OTIsAtInterruptLevel`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTIsAtInterruptLevel() -> Boolean {

    0 as Boolean
}

/// `OTAtomicSetBit`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTAtomicSetBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAtomicSetBit")] fn OTAtomicSetBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> u32; }
    let __r = OTAtomicSetBit(bytePtr, bitNumber);
    __r as Boolean
}
/// `OTAtomicSetBit`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAtomicSetBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> Boolean {
    let _ = (bytePtr, bitNumber, );
    0 as Boolean
}

/// `OTAtomicClearBit`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTAtomicClearBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAtomicClearBit")] fn OTAtomicClearBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> u32; }
    let __r = OTAtomicClearBit(bytePtr, bitNumber);
    __r as Boolean
}
/// `OTAtomicClearBit`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAtomicClearBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> Boolean {
    let _ = (bytePtr, bitNumber, );
    0 as Boolean
}

/// `OTAtomicTestBit`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTAtomicTestBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAtomicTestBit")] fn OTAtomicTestBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> u32; }
    let __r = OTAtomicTestBit(bytePtr, bitNumber);
    __r as Boolean
}
/// `OTAtomicTestBit`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAtomicTestBit(bytePtr: *mut UInt8, bitNumber: OTByteCount) -> Boolean {
    let _ = (bytePtr, bitNumber, );
    0 as Boolean
}

/// `OTCompareAndSwapPtr`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCompareAndSwapPtr(oldValue: *mut c_void, newValue: *mut c_void, dest: *mut *mut c_void) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCompareAndSwapPtr")] fn OTCompareAndSwapPtr(oldValue: *mut c_void, newValue: *mut c_void, dest: *mut *mut c_void) -> u32; }
    let __r = OTCompareAndSwapPtr(oldValue, newValue, dest);
    __r as Boolean
}
/// `OTCompareAndSwapPtr`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCompareAndSwapPtr(oldValue: *mut c_void, newValue: *mut c_void, dest: *mut *mut c_void) -> Boolean {
    let _ = (oldValue, newValue, dest, );
    0 as Boolean
}

/// `OTCompareAndSwap32`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCompareAndSwap32(oldValue: UInt32, newValue: UInt32, dest: *mut UInt32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCompareAndSwap32")] fn OTCompareAndSwap32(oldValue: UInt32, newValue: UInt32, dest: *mut UInt32) -> u32; }
    let __r = OTCompareAndSwap32(oldValue, newValue, dest);
    __r as Boolean
}
/// `OTCompareAndSwap32`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTCompareAndSwap32(oldValue: UInt32, newValue: UInt32, dest: *mut UInt32) -> Boolean {
    let _ = (oldValue, newValue, dest, );
    0 as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAtomicAdd32`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAtomicAdd32")] pub fn OTAtomicAdd32(toAdd: SInt32, dest: *mut SInt32) -> SInt32;
}
/// `OTAtomicAdd32`, from the SDK's `OpenTransport`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAtomicAdd32(toAdd: SInt32, dest: *mut SInt32) -> SInt32 {
    let _ = (toAdd, dest, );
    -3201i32 as SInt32
}

/// `OTAtomicAdd16`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTAtomicAdd16(toAdd: SInt32, where_: *mut SInt16) -> SInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAtomicAdd16")] fn OTAtomicAdd16(toAdd: SInt32, where_: *mut SInt16) -> u32; }
    let __r = OTAtomicAdd16(toAdd, where_);
    __r as SInt16
}

/// `OTAtomicAdd8`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTAtomicAdd8(toAdd: SInt32, where_: *mut SInt8) -> SInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAtomicAdd8")] fn OTAtomicAdd8(toAdd: SInt32, where_: *mut SInt8) -> u32; }
    let __r = OTAtomicAdd8(toAdd, where_);
    __r as SInt8
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTBufferDataSize`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTBufferDataSize")] pub fn OTBufferDataSize(buf: *mut OTBuffer) -> u32;
}

/// `OTCanLoadLibraries`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCanLoadLibraries() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCanLoadLibraries")] fn OTCanLoadLibraries() -> u32; }
    let __r = OTCanLoadLibraries();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCancelReply`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelReply")] pub fn OTCancelReply(ref_: EndpointRef, sequence: OTSequence) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCancelRequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelRequest")] pub fn OTCancelRequest(ref_: EndpointRef, sequence: OTSequence) -> OSStatus;
}

/// `OTCancelTimerTask`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCancelTimerTask(timerTask: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelTimerTask")] fn OTCancelTimerTask(timerTask: i32) -> u32; }
    let __r = OTCancelTimerTask(timerTask);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCancelUReply`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelUReply")] pub fn OTCancelUReply(ref_: EndpointRef, seq: OTSequence) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCancelURequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCancelURequest")] pub fn OTCancelURequest(ref_: EndpointRef, seq: OTSequence) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTChangePortState`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTChangePortState")] pub fn OTChangePortState(ref_: OTPortRef, theChange: OTEventCode, why: OSStatus) -> OSStatus;
}

/// `OTCompareAndSwap16`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCompareAndSwap16(oldVal: UInt32, newVal: UInt32, where_: *mut UInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCompareAndSwap16")] fn OTCompareAndSwap16(oldVal: UInt32, newVal: UInt32, where_: *mut UInt16) -> u32; }
    let __r = OTCompareAndSwap16(oldVal, newVal, where_);
    __r as Boolean
}

/// `OTCompareAndSwap8`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCompareAndSwap8(oldVal: UInt32, newVal: UInt32, where_: *mut UInt8) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCompareAndSwap8")] fn OTCompareAndSwap8(oldVal: UInt32, newVal: UInt32, where_: *mut UInt8) -> u32; }
    let __r = OTCompareAndSwap8(oldVal, newVal, where_);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateOptionString`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateOptionString")] pub fn OTCreateOptionString(endptName: *const c_char, opt: *mut *mut TOption, bufEnd: *mut c_void, string: *mut c_char, stringSize: u32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateOptions`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateOptions")] pub fn OTCreateOptions(endptName: *const c_char, strPtr: *mut *mut c_char, buf: *mut TNetbuf) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreatePortRef`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreatePortRef")] pub fn OTCreatePortRef(busType: UInt8, devType: UInt16, slot: UInt16, other: UInt16) -> OTPortRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateTimerTask`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateTimerTask")] pub fn OTCreateTimerTask(proc: OTProcessProcPtr, arg: *mut c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDeleteName`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDeleteName")] pub fn OTDeleteName(ref_: MapperRef, name: *mut TNetbuf) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDeleteNameByID`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDeleteNameByID")] pub fn OTDeleteNameByID(ref_: MapperRef, nameID: OTNameID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDequeue`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDequeue")] pub fn OTDequeue(listHead: *mut *mut c_void, linkOffset: u32) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDestroyTimerTask`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDestroyTimerTask")] pub fn OTDestroyTimerTask(TimerTask: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTEnqueue`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTEnqueue")] pub fn OTEnqueue(listHead: *mut *mut c_void, object: *mut c_void, linkOffset: u32);
}

/// `OTEnterGate`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTEnterGate(gate: *mut OTGate, link: *mut OTLink) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTEnterGate")] fn OTEnterGate(gate: *mut OTGate, link: *mut OTLink) -> u32; }
    let __r = OTEnterGate(gate, link);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTEnterInterrupt`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTEnterInterrupt")] pub fn OTEnterInterrupt();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFindAndRemoveLink`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFindAndRemoveLink")] pub fn OTFindAndRemoveLink(list: *mut OTList, proc: OTListSearchProcPtr, refPtr: *const c_void) -> *mut OTLink;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFindLink`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFindLink")] pub fn OTFindLink(list: *mut OTList, proc: OTListSearchProcPtr, refPtr: *const c_void) -> *mut OTLink;
}

/// `OTFindPort`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTFindPort(record: *mut OTPortRecord, portName: *const c_char) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFindPort")] fn OTFindPort(record: *mut OTPortRecord, portName: *const c_char) -> u32; }
    let __r = OTFindPort(record, portName);
    __r as Boolean
}

/// `OTFindPortByRef`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTFindPortByRef(record: *mut OTPortRecord, ref_: OTPortRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFindPortByRef")] fn OTFindPortByRef(record: *mut OTPortRecord, ref_: OTPortRef) -> u32; }
    let __r = OTFindPortByRef(record, ref_);
    __r as Boolean
}

/// `OTGetBusTypeFromPortRef`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTGetBusTypeFromPortRef(ref_: OTPortRef) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetBusTypeFromPortRef")] fn OTGetBusTypeFromPortRef(ref_: OTPortRef) -> u32; }
    let __r = OTGetBusTypeFromPortRef(ref_);
    __r as UInt16
}

/// `OTGetDeviceTypeFromPortRef`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTGetDeviceTypeFromPortRef(ref_: OTPortRef) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetDeviceTypeFromPortRef")] fn OTGetDeviceTypeFromPortRef(ref_: OTPortRef) -> u32; }
    let __r = OTGetDeviceTypeFromPortRef(ref_);
    __r as UInt16
}

/// `OTGetIndexedPort`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTGetIndexedPort(record: *mut OTPortRecord, index: u32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetIndexedPort")] fn OTGetIndexedPort(record: *mut OTPortRecord, index: u32) -> u32; }
    let __r = OTGetIndexedPort(record, index);
    __r as Boolean
}

/// `OTGetSlotFromPortRef`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTGetSlotFromPortRef(ref_: OTPortRef, other: *mut UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetSlotFromPortRef")] fn OTGetSlotFromPortRef(ref_: OTPortRef, other: *mut UInt16) -> u32; }
    let __r = OTGetSlotFromPortRef(ref_, other);
    __r as UInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetUserPortNameFromPortRef`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetUserPortNameFromPortRef")] pub fn OTGetUserPortNameFromPortRef(ref_: OTPortRef, friendlyName: *mut Byte);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitGate`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitGate")] pub fn OTInitGate(gate: *mut OTGate, proc: OTGateProcPtr);
}

/// `OTLeaveGate`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTLeaveGate(gate: *mut OTGate) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLeaveGate")] fn OTLeaveGate(gate: *mut OTGate) -> u32; }
    let __r = OTLeaveGate(gate);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLeaveInterrupt`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLeaveInterrupt")] pub fn OTLeaveInterrupt();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTLookupName`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTLookupName")] pub fn OTLookupName(ref_: MapperRef, req: *mut TLookupRequest, reply: *mut TLookupReply) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvReply`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvReply")] pub fn OTRcvReply(ref_: EndpointRef, reply: *mut TReply, replyFlags: *mut OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvRequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvRequest")] pub fn OTRcvRequest(ref_: EndpointRef, req: *mut TRequest, reqFlags: *mut OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvUReply`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvUReply")] pub fn OTRcvUReply(ref_: EndpointRef, reply: *mut TUnitReply, replyFlags: *mut OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRcvURequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRcvURequest")] pub fn OTRcvURequest(ref_: EndpointRef, req: *mut TUnitRequest, reqFlags: *mut OTFlags) -> OSStatus;
}

/// `OTReadBuffer`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTReadBuffer(info: *mut OTBufferInfo, buf: *mut c_void, len: *mut u32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTReadBuffer")] fn OTReadBuffer(info: *mut OTBufferInfo, buf: *mut c_void, len: *mut u32) -> u32; }
    let __r = OTReadBuffer(info, buf, len);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRegisterName`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRegisterName")] pub fn OTRegisterName(ref_: MapperRef, req: *mut TRegisterRequest, reply: *mut TRegisterReply) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRegisterPort`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRegisterPort")] pub fn OTRegisterPort(portInfo: *mut OTPortRecord, ref_: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTReleaseBuffer`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTReleaseBuffer")] pub fn OTReleaseBuffer(buf: *mut OTBuffer);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTScanPorts`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTScanPorts")] pub fn OTScanPorts();
}

/// `OTScheduleInterruptTask`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTScheduleInterruptTask(dtCookie: i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTScheduleInterruptTask")] fn OTScheduleInterruptTask(dtCookie: i32) -> u32; }
    let __r = OTScheduleInterruptTask(dtCookie);
    __r as Boolean
}

/// `OTScheduleTimerTask`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTScheduleTimerTask(timerTask: i32, milliSeconds: OTTimeout) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTScheduleTimerTask")] fn OTScheduleTimerTask(timerTask: i32, milliSeconds: OTTimeout) -> u32; }
    let __r = OTScheduleTimerTask(timerTask, milliSeconds);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndReply`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndReply")] pub fn OTSndReply(ref_: EndpointRef, reply: *mut TReply, replyFlags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndRequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndRequest")] pub fn OTSndRequest(ref_: EndpointRef, req: *mut TRequest, reqFlags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndUReply`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndUReply")] pub fn OTSndUReply(ref_: EndpointRef, reply: *mut TUnitReply, replyFlags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSndURequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSndURequest")] pub fn OTSndURequest(ref_: EndpointRef, req: *mut TUnitRequest, reqFlags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSync`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSync")] pub fn OTSync(ref_: EndpointRef) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTUnregisterPort`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTUnregisterPort")] pub fn OTUnregisterPort(portName: *const c_char, ref_: *mut *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTYieldPortRequest`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTYieldPortRequest")] pub fn OTYieldPortRequest(ref_: ProviderRef, port: OTPortRef, buffer: *mut OTClientList, bufferSize: u32) -> OSStatus;
}

/// `OTClearBit`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTClearBit(bitMap: *mut UInt8, bitNo: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTClearBit")] fn OTClearBit(bitMap: *mut UInt8, bitNo: OTByteCount) -> u32; }
    let __r = OTClearBit(bitMap, bitNo);
    __r as Boolean
}

/// `OTSetBit`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSetBit(bitMap: *mut UInt8, bitNo: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetBit")] fn OTSetBit(bitMap: *mut UInt8, bitNo: OTByteCount) -> u32; }
    let __r = OTSetBit(bitMap, bitNo);
    __r as Boolean
}

/// `OTTestBit`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTTestBit(bitMap: *mut UInt8, bitNo: OTByteCount) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTTestBit")] fn OTTestBit(bitMap: *mut UInt8, bitNo: OTByteCount) -> u32; }
    let __r = OTTestBit(bitMap, bitNo);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetFirstClearBit`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetFirstClearBit")] pub fn OTSetFirstClearBit(bitMap: *mut UInt8, startBit: OTByteCount, numBits: OTByteCount) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetBusTypeInPortRef`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetBusTypeInPortRef")] pub fn OTSetBusTypeInPortRef(ref_: OTPortRef, busType: OTBusType) -> OTPortRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetDeviceTypeInPortRef`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetDeviceTypeInPortRef")] pub fn OTSetDeviceTypeInPortRef(ref_: OTPortRef, devType: OTDeviceType) -> OTPortRef;
}

/// `OTGetPortIconFromPortRef`, from the SDK's `OpenTransport`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTGetPortIconFromPortRef(ref_: OTPortRef, iconLocation: *mut OTResourceLocator) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetPortIconFromPortRef")] fn OTGetPortIconFromPortRef(ref_: OTPortRef, iconLocation: *mut OTResourceLocator) -> u32; }
    let __r = OTGetPortIconFromPortRef(ref_, iconLocation);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTPutMessage`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTPutMessage")] pub fn OTPutMessage(ref_: ProviderRef, ctlbuf: *const strbuf, databuf: *const strbuf, flags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTPutPriorityMessage`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTPutPriorityMessage")] pub fn OTPutPriorityMessage(ref_: ProviderRef, ctlbuf: *const strbuf, databuf: *const strbuf, band: OTBand, flags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetMessage`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetMessage")] pub fn OTGetMessage(ref_: ProviderRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, flagsPtr: *mut OTFlags) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetPriorityMessage`, from the SDK's `OpenTransport`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetPriorityMessage")] pub fn OTGetPriorityMessage(ref_: ProviderRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, bandPtr: *mut OTBand, flagsPtr: *mut OTFlags) -> OTResult;
}

/// `OTCfigIsPort`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCfigIsPort(cfig: OTConfigurationRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigIsPort")] fn OTCfigIsPort(cfig: OTConfigurationRef) -> u32; }
    let __r = OTCfigIsPort(cfig);
    __r as Boolean
}

/// `OTIsDependentPort`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsDependentPort(parent: OTPortRef, child: OTPortRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsDependentPort")] fn OTIsDependentPort(parent: OTPortRef, child: OTPortRef) -> u32; }
    let __r = OTIsDependentPort(parent, child);
    __r as Boolean
}

/// `OTIsInHashList`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsInHashList(hashList: *mut OTHashList, link: *mut OTLink) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsInHashList")] fn OTIsInHashList(hashList: *mut OTHashList, link: *mut OTLink) -> u32; }
    let __r = OTIsInHashList(hashList, link);
    __r as Boolean
}

/// `OTIsMasterConfigurator`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsMasterConfigurator(cfigor: TOTConfiguratorRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsMasterConfigurator")] fn OTIsMasterConfigurator(cfigor: TOTConfiguratorRef) -> u32; }
    let __r = OTIsMasterConfigurator(cfigor);
    __r as Boolean
}

/// `OTIsPortCompatibleWith`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTIsPortCompatibleWith(port: *const OTPortRecord, protocolName: *mut c_char) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTIsPortCompatibleWith")] fn OTIsPortCompatibleWith(port: *const OTPortRecord, protocolName: *mut c_char) -> u32; }
    let __r = OTIsPortCompatibleWith(port, protocolName);
    __r as Boolean
}

/// `OTRemoveLinkFromHashList`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTRemoveLinkFromHashList(hashList: *mut OTHashList, linkToRemove: *mut OTLink) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveLinkFromHashList")] fn OTRemoveLinkFromHashList(hashList: *mut OTHashList, linkToRemove: *mut OTLink) -> u32; }
    let __r = OTRemoveLinkFromHashList(hashList, linkToRemove);
    __r as Boolean
}

/// `OTSMCallStateProc`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMCallStateProc(sm: *mut OTStateMachine, proc: OTStateProcPtr, state: UInt32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMCallStateProc")] fn OTSMCallStateProc(sm: *mut OTStateMachine, proc: OTStateProcPtr, state: UInt32) -> u32; }
    let __r = OTSMCallStateProc(sm, proc, state);
    __r as Boolean
}

/// `OTSMCreateControlStream`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMCreateControlStream(sm: *mut OTStateMachine, cfig: OTConfigurationRef, cfigor: TOTConfiguratorRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMCreateControlStream")] fn OTSMCreateControlStream(sm: *mut OTStateMachine, cfig: OTConfigurationRef, cfigor: TOTConfiguratorRef) -> u32; }
    let __r = OTSMCreateControlStream(sm, cfig, cfigor);
    __r as Boolean
}

/// `OTSMCreateStream`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMCreateStream(sm: *mut OTStateMachine, cfig: OTConfigurationRef, flags: OTOpenFlags) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMCreateStream")] fn OTSMCreateStream(sm: *mut OTStateMachine, cfig: OTConfigurationRef, flags: OTOpenFlags) -> u32; }
    let __r = OTSMCreateStream(sm, cfig, flags);
    __r as Boolean
}

/// `OTSMGetMessage`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMGetMessage(sm: *mut OTStateMachine, strm: StreamRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, flagsPtr: *mut OTFlags) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMGetMessage")] fn OTSMGetMessage(sm: *mut OTStateMachine, strm: StreamRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, flagsPtr: *mut OTFlags) -> u32; }
    let __r = OTSMGetMessage(sm, strm, ctlbuf, databuf, flagsPtr);
    __r as Boolean
}

/// `OTSMIoctl`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMIoctl(sm: *mut OTStateMachine, strm: StreamRef, cmd: UInt32, data: SInt32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMIoctl")] fn OTSMIoctl(sm: *mut OTStateMachine, strm: StreamRef, cmd: UInt32, data: SInt32) -> u32; }
    let __r = OTSMIoctl(sm, strm, cmd, data);
    __r as Boolean
}

/// `OTSMOpenStream`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMOpenStream(sm: *mut OTStateMachine, name: *const c_char, flags: OTOpenFlags) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMOpenStream")] fn OTSMOpenStream(sm: *mut OTStateMachine, name: *const c_char, flags: OTOpenFlags) -> u32; }
    let __r = OTSMOpenStream(sm, name, flags);
    __r as Boolean
}

/// `OTSMPutMessage`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMPutMessage(sm: *mut OTStateMachine, strm: StreamRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, flags: OTFlags) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMPutMessage")] fn OTSMPutMessage(sm: *mut OTStateMachine, strm: StreamRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, flags: OTFlags) -> u32; }
    let __r = OTSMPutMessage(sm, strm, ctlbuf, databuf, flags);
    __r as Boolean
}

/// `OTSMWaitForComplete`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMWaitForComplete(sm: *mut OTStateMachine) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMWaitForComplete")] fn OTSMWaitForComplete(sm: *mut OTStateMachine) -> u32; }
    let __r = OTSMWaitForComplete(sm);
    __r as Boolean
}

/// `OTStreamIsBlocking`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTStreamIsBlocking(strm: StreamRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamIsBlocking")] fn OTStreamIsBlocking(strm: StreamRef) -> u32; }
    let __r = OTStreamIsBlocking(strm);
    __r as Boolean
}

/// `OTStreamIsSynchronous`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTStreamIsSynchronous(strm: StreamRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamIsSynchronous")] fn OTStreamIsSynchronous(strm: StreamRef) -> u32; }
    let __r = OTStreamIsSynchronous(strm);
    __r as Boolean
}

/// `StoreIntoNetbuf`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StoreIntoNetbuf(netBuf: *mut TNetbuf, source: *mut c_void, len: SInt32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StoreIntoNetbuf")] fn StoreIntoNetbuf(netBuf: *mut TNetbuf, source: *mut c_void, len: SInt32) -> u32; }
    let __r = StoreIntoNetbuf(netBuf, source, len);
    __r as Boolean
}

/// `StoreMsgIntoNetbuf`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StoreMsgIntoNetbuf(netBuf: *mut TNetbuf, buffer: *mut OTBuffer) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StoreMsgIntoNetbuf")] fn StoreMsgIntoNetbuf(netBuf: *mut TNetbuf, buffer: *mut OTBuffer) -> u32; }
    let __r = StoreMsgIntoNetbuf(netBuf, buffer);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAsyncCreateStream`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAsyncCreateStream")] pub fn OTAsyncCreateStream(cfig: OTConfigurationRef, oFlags: OTOpenFlags, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigAddChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigAddChild")] pub fn OTCfigAddChild(cfig: OTConfigurationRef, child: OTConfigurationRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigPopChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigPopChild")] pub fn OTCfigPopChild(cfig: OTConfigurationRef, index: OTItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigSetPath`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigSetPath")] pub fn OTCfigSetPath(cfig: OTConfigurationRef, path: *const c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTConfigureChildren`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTConfigureChildren")] pub fn OTConfigureChildren(cfig: OTConfigurationRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateControlStream`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateControlStream")] pub fn OTCreateControlStream(cfig: OTConfigurationRef, cfigor: TOTConfiguratorRef, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTNotifyUser`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTNotifyUser")] pub fn OTNotifyUser(theFile: *mut FSSpec, rsrcID: SInt32, index: OTItemCount, parm1: *mut c_char, parm2: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTPeekMessage`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTPeekMessage")] pub fn OTPeekMessage(strm: StreamRef, readInfo: *mut OTReadInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSMReturnToCaller`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMReturnToCaller")] pub fn OTSMReturnToCaller(sm: *mut OTStateMachine) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamClose`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamClose")] pub fn OTStreamClose(strm: StreamRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamInstallNotifier`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamInstallNotifier")] pub fn OTStreamInstallNotifier(strm: StreamRef, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamPutMessage`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamPutMessage")] pub fn OTStreamPutMessage(strm: StreamRef, ctlbuf: *const strbuf, databuf: *const strbuf, flags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamPutPriorityMessage`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamPutPriorityMessage")] pub fn OTStreamPutPriorityMessage(strm: StreamRef, ctlbuf: *const strbuf, databuf: *const strbuf, band: OTBand, flags: OTFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamUseSyncIdleEvents`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamUseSyncIdleEvents")] pub fn OTStreamUseSyncIdleEvents(strm: StreamRef, useEvents: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTReadMessage`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTReadMessage")] pub fn OTReadMessage(strm: StreamRef, readInfo: *mut OTReadInfo) -> *mut OTBuffer;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCalculateHashListMemoryNeeds`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCalculateHashListMemoryNeeds")] pub fn OTCalculateHashListMemoryNeeds(numEntries: OTItemCount) -> OTByteCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigCloneConfiguration`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigCloneConfiguration")] pub fn OTCfigCloneConfiguration(cfig: OTConfigurationRef) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigGetChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigGetChild")] pub fn OTCfigGetChild(cfig: OTConfigurationRef, index: OTItemCount) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigGetParent`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigGetParent")] pub fn OTCfigGetParent(cfig: OTConfigurationRef) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigNewChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigNewChild")] pub fn OTCfigNewChild(cfig: OTConfigurationRef, path: *const c_char, errPtr: *mut OSStatus) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigNewConfiguration`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigNewConfiguration")] pub fn OTCfigNewConfiguration(path: *const c_char) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigPushChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigPushChild")] pub fn OTCfigPushChild(cfig: OTConfigurationRef, index: OTItemCount, path: *const c_char, errPtr: *mut OSStatus) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigPushNewSingleChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigPushNewSingleChild")] pub fn OTCfigPushNewSingleChild(cfig: OTConfigurationRef, path: *const c_char, errPtr: *mut OSStatus) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigPushParent`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigPushParent")] pub fn OTCfigPushParent(cfig: OTConfigurationRef, path: *const c_char, errPtr: *mut OSStatus) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigRemoveChild`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigRemoveChild")] pub fn OTCfigRemoveChild(cfig: OTConfigurationRef, index: OTItemCount) -> OTConfigurationRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFindInHashList`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFindInHashList")] pub fn OTFindInHashList(hashList: *mut OTHashList, searchProc: OTHashSearchProcPtr, refPtr: *const c_void, hashValue: UInt32) -> *mut OTLink;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRemoveFromHashList`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveFromHashList")] pub fn OTRemoveFromHashList(hashList: *mut OTHashList, searchProc: OTHashSearchProcPtr, refPtr: *const c_void, hashValue: UInt32) -> *mut OTLink;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigGetPortRef`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigGetPortRef")] pub fn OTCfigGetPortRef(cfig: OTConfigurationRef) -> OTPortRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAsyncStreamPoll`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAsyncStreamPoll")] pub fn OTAsyncStreamPoll(fds: *mut PollRef, nfds: UInt32, timeout: OTTimeout, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitHashList`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitHashList")] pub fn OTInitHashList(memory: *mut c_void, numBytes: OTByteCount, hashProc: OTHashProcPtr) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamGetMessage`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamGetMessage")] pub fn OTStreamGetMessage(strm: StreamRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, flags: *mut OTFlags) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamGetPriorityMessage`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamGetPriorityMessage")] pub fn OTStreamGetPriorityMessage(strm: StreamRef, ctlbuf: *mut strbuf, databuf: *mut strbuf, band: *mut OTBand, flags: *mut OTFlags) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamIoctl`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamIoctl")] pub fn OTStreamIoctl(strm: StreamRef, cmd: UInt32, data: *mut c_void) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamPoll`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamPoll")] pub fn OTStreamPoll(fds: *mut PollRef, nfds: UInt32, timeout: OTTimeout) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamRead`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamRead")] pub fn OTStreamRead(strm: StreamRef, buf: *mut c_void, len: OTByteCount) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamWrite`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamWrite")] pub fn OTStreamWrite(strm: StreamRef, buf: *mut c_void, len: OTByteCount) -> OTResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateStateMachine`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateStateMachine")] pub fn OTCreateStateMachine(buf: *mut c_void, bufSize: OTByteCount, structSize: OTByteCount, proc: OTNotifyUPP, contextPtr: *mut c_void) -> *mut OTStateMachine;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCreateStream`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCreateStream")] pub fn OTCreateStream(cfig: OTConfigurationRef, oFlags: OTOpenFlags, errPtr: *mut OSStatus) -> StreamRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTRemoveStreamFromProvider`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTRemoveStreamFromProvider")] pub fn OTRemoveStreamFromProvider(ref_: ProviderRef) -> StreamRef;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigGetOptionNetbuf`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigGetOptionNetbuf")] pub fn OTCfigGetOptionNetbuf(cfig: OTConfigurationRef) -> *mut TNetbuf;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTNewConfigurator`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTNewConfigurator")] pub fn OTNewConfigurator(userData: *mut c_void, configure: OTCFConfigureProcPtr, createStream: OTCFCreateStreamProcPtr, handleEvent: OTCFHandleSystemEventProcPtr) -> TOTConfiguratorRef;
}

/// `OTCfigNumberOfChildren`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCfigNumberOfChildren(cfig: OTConfigurationRef) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigNumberOfChildren")] fn OTCfigNumberOfChildren(cfig: OTConfigurationRef) -> u32; }
    let __r = OTCfigNumberOfChildren(cfig);
    __r as UInt16
}

/// `OTSMGetState`, from the SDK's `OpenTransportProtocol`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSMGetState(sm: *mut OTStateMachine) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMGetState")] fn OTSMGetState(sm: *mut OTStateMachine) -> u32; }
    let __r = OTSMGetState(sm);
    __r as UInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigGetInstallFlags`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigGetInstallFlags")] pub fn OTCfigGetInstallFlags(cfig: OTConfigurationRef) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetRandomNumber`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetRandomNumber")] pub fn OTGetRandomNumber(seed: *mut UInt32, lo: UInt32, hi: UInt32) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetRandomSeed`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetRandomSeed")] pub fn OTGetRandomSeed() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTNewControlMask`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTNewControlMask")] pub fn OTNewControlMask() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigGetProviderName`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigGetProviderName")] pub fn OTCfigGetProviderName(cfig: OTConfigurationRef) -> *const c_char;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAllocSharedClientMem`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAllocSharedClientMem")] pub fn OTAllocSharedClientMem(size: OTByteCount) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetConfiguratorUserData`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetConfiguratorUserData")] pub fn OTGetConfiguratorUserData(cfigor: TOTConfiguratorRef) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSMGetClientData`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMGetClientData")] pub fn OTSMGetClientData(sm: *mut OTStateMachine) -> *mut c_void;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTAddToHashList`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTAddToHashList")] pub fn OTAddToHashList(hashList: *mut OTHashList, linkToAdd: *mut OTLink);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigChangeProviderName`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigChangeProviderName")] pub fn OTCfigChangeProviderName(cfig: OTConfigurationRef, name: *const c_char);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigDeleteConfiguration`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigDeleteConfiguration")] pub fn OTCfigDeleteConfiguration(cfig: OTConfigurationRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCfigSetPortRef`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCfigSetPortRef")] pub fn OTCfigSetPortRef(cfig: OTConfigurationRef, portRef: OTPortRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCloseMatchingProviders`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCloseMatchingProviders")] pub fn OTCloseMatchingProviders(mask: UInt32, port: OTPortRef, reason: OTResult, doneDeal: OTBooleanParam);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCloseProviderByStream`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCloseProviderByStream")] pub fn OTCloseProviderByStream(ref_: StreamRef, reason: OTResult, doneDeal: OTBooleanParam);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTCloseProvidersByUseCount`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCloseProvidersByUseCount")] pub fn OTCloseProvidersByUseCount(useCount: *mut SInt32, reason: OTResult, doneDeal: OTBooleanParam);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTConfiguratorUnloaded`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTConfiguratorUnloaded")] pub fn OTConfiguratorUnloaded(cfigor: TOTConfiguratorRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDeleteConfigurator`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDeleteConfigurator")] pub fn OTDeleteConfigurator(cfigor: TOTConfiguratorRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTDestroyStateMachine`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTDestroyStateMachine")] pub fn OTDestroyStateMachine(sm: *mut OTStateMachine);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTFreeSharedClientMem`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTFreeSharedClientMem")] pub fn OTFreeSharedClientMem(mem: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTNotifyAllClients`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTNotifyAllClients")] pub fn OTNotifyAllClients(code: OTEventCode, result: OTResult, cookie: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTPutBackBuffer`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTPutBackBuffer")] pub fn OTPutBackBuffer(strm: StreamRef, buffer: *mut OTBuffer);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSMComplete`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMComplete")] pub fn OTSMComplete(sm: *mut OTStateMachine);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSMInstallCompletionProc`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMInstallCompletionProc")] pub fn OTSMInstallCompletionProc(sm: *mut OTStateMachine, completeProc: OTSMCompleteProcPtr, contextPtr: *mut c_void);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSMPopCallback`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMPopCallback")] pub fn OTSMPopCallback(sm: *mut OTStateMachine);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSMSetState`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSMSetState")] pub fn OTSMSetState(sm: *mut OTStateMachine, state: UInt32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamRemoveNotifier`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamRemoveNotifier")] pub fn OTStreamRemoveNotifier(strm: StreamRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamSetAsynchronous`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamSetAsynchronous")] pub fn OTStreamSetAsynchronous(strm: StreamRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamSetBlocking`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamSetBlocking")] pub fn OTStreamSetBlocking(strm: StreamRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamSetControlMask`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamSetControlMask")] pub fn OTStreamSetControlMask(strm: StreamRef, mask: UInt32, setClear: Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamSetNonBlocking`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamSetNonBlocking")] pub fn OTStreamSetNonBlocking(strm: StreamRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTStreamSetSynchronous`, from the SDK's `OpenTransportProtocol`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTStreamSetSynchronous")] pub fn OTStreamSetSynchronous(strm: StreamRef);
}

/// `OTOpenInternetServices`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTOpenInternetServices(cfig: OTConfigurationRef, oflag: OTOpenFlags, err: *mut OSStatus) -> InetSvcRef {
    extern "C" { fn __mtb_OTOpenInternetServices(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTOpenInternetServices(cfig as usize as u32, oflag as u32, err as usize as u32);
    __r as usize as InetSvcRef
}

/// `OTAsyncOpenInternetServices`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTAsyncOpenInternetServices(cfig: OTConfigurationRef, oflag: OTOpenFlags, proc: OTNotifyUPP, contextPtr: *mut c_void) -> OSStatus {
    extern "C" { fn __mtb_OTAsyncOpenInternetServices(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTAsyncOpenInternetServices(cfig as usize as u32, oflag as u32, ::core::mem::transmute::<OTNotifyUPP, u32>(proc), contextPtr as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetStringToHost`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetStringToHost")] pub fn OTInetStringToHost(str: *const c_char, host: *mut InetHost) -> OSStatus;
}
/// `OTInetStringToHost`, from the SDK's `OpenTransportProviders`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetStringToHost(str: *const c_char, host: *mut InetHost) -> OSStatus {
    let _ = (str, host, );
    -3201i32 as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetHostToString`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetHostToString")] pub fn OTInetHostToString(host: InetHost, str: *mut c_char);
}
/// `OTInetHostToString`, from the SDK's `OpenTransportProviders`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetHostToString(host: InetHost, str: *mut c_char) {
    let _ = (host, str, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetGetInterfaceInfo`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetGetInterfaceInfo")] pub fn OTInetGetInterfaceInfo(info: *mut InetInterfaceInfo, val: SInt32) -> OSStatus;
}
/// `OTInetGetInterfaceInfo`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetGetInterfaceInfo(info: *mut InetInterfaceInfo, val: SInt32) -> OSStatus {
    extern "C" { fn __mtb_OTInetGetInterfaceInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_OTInetGetInterfaceInfo(info as usize as u32, val as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetGetSecondaryAddresses`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetGetSecondaryAddresses")] pub fn OTInetGetSecondaryAddresses(addr: *mut InetHost, count: *mut UInt32, val: SInt32) -> OSStatus;
}
/// `OTInetGetSecondaryAddresses`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetGetSecondaryAddresses(addr: *mut InetHost, count: *mut UInt32, val: SInt32) -> OSStatus {
    extern "C" { fn __mtb_OTInetGetSecondaryAddresses(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTInetGetSecondaryAddresses(addr as usize as u32, count as usize as u32, val as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetStringToAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetStringToAddress")] pub fn OTInetStringToAddress(ref_: InetSvcRef, name: *mut c_char, hinfo: *mut InetHostInfo) -> OSStatus;
}
/// `OTInetStringToAddress`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetStringToAddress(ref_: InetSvcRef, name: *mut c_char, hinfo: *mut InetHostInfo) -> OSStatus {
    extern "C" { fn __mtb_OTInetStringToAddress(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTInetStringToAddress(ref_ as usize as u32, name as usize as u32, hinfo as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetAddressToName`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetAddressToName")] pub fn OTInetAddressToName(ref_: InetSvcRef, addr: InetHost, name: *mut c_char) -> OSStatus;
}
/// `OTInetAddressToName`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetAddressToName(ref_: InetSvcRef, addr: InetHost, name: *mut c_char) -> OSStatus {
    extern "C" { fn __mtb_OTInetAddressToName(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTInetAddressToName(ref_ as usize as u32, addr as u32, name as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetSysInfo`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetSysInfo")] pub fn OTInetSysInfo(ref_: InetSvcRef, name: *mut c_char, sysinfo: *mut InetSysInfo) -> OSStatus;
}
/// `OTInetSysInfo`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetSysInfo(ref_: InetSvcRef, name: *mut c_char, sysinfo: *mut InetSysInfo) -> OSStatus {
    extern "C" { fn __mtb_OTInetSysInfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_OTInetSysInfo(ref_ as usize as u32, name as usize as u32, sysinfo as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetMailExchange`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetMailExchange")] pub fn OTInetMailExchange(ref_: InetSvcRef, name: *mut c_char, num: *mut UInt16, mx: *mut InetMailExchange) -> OSStatus;
}
/// `OTInetMailExchange`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetMailExchange(ref_: InetSvcRef, name: *mut c_char, num: *mut UInt16, mx: *mut InetMailExchange) -> OSStatus {
    extern "C" { fn __mtb_OTInetMailExchange(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OTInetMailExchange(ref_ as usize as u32, name as usize as u32, num as usize as u32, mx as usize as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetQuery`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetQuery")] pub fn OTInetQuery(ref_: InetSvcRef, name: *mut c_char, qClass: UInt16, qType: UInt16, buf: *mut c_char, buflen: OTByteCount, argv: *mut *mut c_void, argvlen: OTByteCount, requestFlags: OTFlags) -> OSStatus;
}
/// `OTInetQuery`, from the SDK's `OpenTransportProviders`.
///
/// On 68k this is the SDK's code for the call (`otnative.c`, through
/// `src/glue68k.c`): it calls Apple's 68k Open Transport libraries, and
/// fails with `kOTNotFoundErr` when `InitOpenTransport` did not find them.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInetQuery(ref_: InetSvcRef, name: *mut c_char, qClass: UInt16, qType: UInt16, buf: *mut c_char, buflen: OTByteCount, argv: *mut *mut c_void, argvlen: OTByteCount, requestFlags: OTFlags) -> OSStatus {
    extern "C" { fn __mtb_OTInetQuery(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32) -> u32; }
    let __r = __mtb_OTInetQuery(ref_ as usize as u32, name as usize as u32, qClass as u32, qType as u32, buf as usize as u32, buflen as u32, argv as usize as u32, argvlen as u32, requestFlags as u32);
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitInetAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitInetAddress")] pub fn OTInitInetAddress(addr: *mut InetAddress, port: InetPort, host: InetHost);
}
/// `OTInitInetAddress`, from the SDK's `OpenTransportProviders`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInitInetAddress(addr: *mut InetAddress, port: InetPort, host: InetHost) {
    let _ = (addr, port, host, );
    
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitDNSAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitDNSAddress")] pub fn OTInitDNSAddress(addr: *mut DNSAddress, str: *mut c_char) -> OTByteCount;
}
/// `OTInitDNSAddress`, from the SDK's `OpenTransportProviders`.
///
/// Not available on 68k: this stub fails with `kOTNotFoundErr`.
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OTInitDNSAddress(addr: *mut DNSAddress, str: *mut c_char) -> OTByteCount {
    let _ = (addr, str, );
    -3201i32 as OTByteCount
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitDDPAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitDDPAddress")] pub fn OTInitDDPAddress(address: *mut DDPAddress, net: UInt16, node: UInt8, socket: UInt8, ddpType: UInt8);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitNBPAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitNBPAddress")] pub fn OTInitNBPAddress(address: *mut NBPAddress, name: *const c_char) -> u32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitDDPNBPAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitDDPNBPAddress")] pub fn OTInitDDPNBPAddress(address: *mut DDPNBPAddress, name: *const c_char, net: UInt16, node: UInt8, socket: UInt8, ddpType: UInt8) -> u32;
}

/// `OTCompareDDPAddresses`, from the SDK's `OpenTransportProviders`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTCompareDDPAddresses(addr1: *const DDPAddress, addr2: *const DDPAddress) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCompareDDPAddresses")] fn OTCompareDDPAddresses(addr1: *const DDPAddress, addr2: *const DDPAddress) -> u32; }
    let __r = OTCompareDDPAddresses(addr1, addr2);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInitNBPEntity`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInitNBPEntity")] pub fn OTInitNBPEntity(nbpEntity: *mut NBPEntity);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTGetNBPEntityLengthAsAddress`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTGetNBPEntityLengthAsAddress")] pub fn OTGetNBPEntityLengthAsAddress(nbpEntity: *const NBPEntity) -> u32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetAddressFromNBPEntity`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetAddressFromNBPEntity")] pub fn OTSetAddressFromNBPEntity(nameBuf: *mut UInt8, entity: *const NBPEntity) -> u32;
}

/// `OTSetNBPEntityFromAddress`, from the SDK's `OpenTransportProviders`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSetNBPEntityFromAddress(entity: *mut NBPEntity, addrBuf: *const UInt8, len: u32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetNBPEntityFromAddress")] fn OTSetNBPEntityFromAddress(entity: *mut NBPEntity, addrBuf: *const UInt8, len: u32) -> u32; }
    let __r = OTSetNBPEntityFromAddress(entity, addrBuf, len);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTSetAddressFromNBPString`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetAddressFromNBPString")] pub fn OTSetAddressFromNBPString(addrBuf: *mut UInt8, nbpName: *const c_char, len: SInt32) -> u32;
}

/// `OTSetNBPName`, from the SDK's `OpenTransportProviders`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSetNBPName(entity: *mut NBPEntity, name: *const c_char) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetNBPName")] fn OTSetNBPName(entity: *mut NBPEntity, name: *const c_char) -> u32; }
    let __r = OTSetNBPName(entity, name);
    __r as Boolean
}

/// `OTSetNBPType`, from the SDK's `OpenTransportProviders`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSetNBPType(entity: *mut NBPEntity, typeVal: *const c_char) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetNBPType")] fn OTSetNBPType(entity: *mut NBPEntity, typeVal: *const c_char) -> u32; }
    let __r = OTSetNBPType(entity, typeVal);
    __r as Boolean
}

/// `OTSetNBPZone`, from the SDK's `OpenTransportProviders`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OTSetNBPZone(entity: *mut NBPEntity, zone: *const c_char) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTSetNBPZone")] fn OTSetNBPZone(entity: *mut NBPEntity, zone: *const c_char) -> u32; }
    let __r = OTSetNBPZone(entity, zone);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTExtractNBPName`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTExtractNBPName")] pub fn OTExtractNBPName(entity: *const NBPEntity, name: *mut c_char);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTExtractNBPType`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTExtractNBPType")] pub fn OTExtractNBPType(entity: *const NBPEntity, typeVal: *mut c_char);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTExtractNBPZone`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTExtractNBPZone")] pub fn OTExtractNBPZone(entity: *const NBPEntity, zone: *mut c_char);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTATalkGetMyZone`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTATalkGetMyZone")] pub fn OTATalkGetMyZone(ref_: ATSvcRef, zone: *mut TNetbuf) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTATalkGetLocalZones`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTATalkGetLocalZones")] pub fn OTATalkGetLocalZones(ref_: ATSvcRef, zones: *mut TNetbuf) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTATalkGetZoneList`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTATalkGetZoneList")] pub fn OTATalkGetZoneList(ref_: ATSvcRef, zones: *mut TNetbuf) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTATalkGetInfo`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTATalkGetInfo")] pub fn OTATalkGetInfo(ref_: ATSvcRef, info: *mut TNetbuf) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `OTInetGetDHCPConfigInfo`, from the SDK's `OpenTransportProviders`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTInetGetDHCPConfigInfo")] pub fn OTInetGetDHCPConfigInfo(buf: *mut InetDHCPOption, bufSize: UInt32, index: SInt32, opt: SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getmsg`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getmsg")] pub fn getmsg(fd: i32, ctlbuf: *mut strbuf, databuf: *mut strbuf, flagsp: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getpmsg`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getpmsg")] pub fn getpmsg(fd: i32, ctlbuf: *mut strbuf, databuf: *mut strbuf, bandp: *mut i32, flagsp: *mut i32) -> i32;
}
