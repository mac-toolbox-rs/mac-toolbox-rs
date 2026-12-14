//! Rust-native Open Transport glue code.
//!
//! This module replaces the CodeWarrior XCOFF glue libraries (OpenTransportAppPPC.o
//! and OpenTptInetPPC.o) with pure Rust wrappers. This eliminates the bloated XCOFF
//! libraries that pull in 9+ shared libraries.
//!
//! The XCOFF glue maintained a global "client record" that was passed to all *Priv
//! functions in the OpenTransportLib shared library. We replicate this pattern here.
//!
//! ## Functions that need wrappers (use client record)
//!
//! - InitOpenTransport → InitOpenTransportPriv
//! - CloseOpenTransport → CloseOpenTransportPriv
//! - OTOpenEndpoint → OTOpenEndpointPriv
//! - OTCloseProvider → OTCloseProviderPriv
//!
//! ## Functions exported directly (no wrapper needed)
//!
//! Most OT functions (OTBind, OTConnect, OTSnd, OTRcv, etc.) are exported directly
//! by the shared library and don't need the client record wrapper.

use core::ptr::{addr_of, addr_of_mut};

// Import types from the bindings
use super::{
    EndpointRef, Gestalt, InetSvcRef, OSStatus, OTConfigurationRef, OTOpenFlags, ProviderRef,
    TEndpointInfo,
};

/// Gestalt selector for Open Transport: 'otan' = 0x6F74616E
const GESTALT_OPEN_TPT_PRESENT: u32 = 0x6F74616E; // 'otan'

/// Error code: Open Transport not found
const K_OT_NOT_FOUND_ERR: OSStatus = -3201;

// ============================================================================
// Static storage that replaces CodeWarrior glue code BSS/data sections
// ============================================================================

/// ASLM Library Manager pointer storage (replaces __gLibraryManager).
/// This is 4 bytes of zeroed BSS that Open Transport writes to during init.
static mut G_LIBRARY_MANAGER: u32 = 0;

/// ASLM SLM Global pointer storage (replaces __gSLMGlobal).
/// This is 4 bytes of zeroed BSS that Open Transport writes to during init.
static mut G_SLM_GLOBAL: u32 = 0;

/// Mixed Mode routine descriptor structure (replaces __gOTExitPatchRd).
/// 32-byte structure that describes the exit patch callback.
///
/// From XCOFF disassembly at 0x100408:
/// +0x00: 0xAAFE0700 - Mixed Mode trap + version
/// +0x04-0x0B: zeros
/// +0x0C: 0x00000030 - Selector info
/// +0x10: 0x00010004 - kPowerPCISA | kProcDescriptorIsPrepared
/// +0x14: proc pointer (we use 0 - no exit patch needed)
/// +0x18-0x1F: zeros
#[repr(C, align(4))]
struct RoutineDescriptor {
    go_mixed_mode_trap: u16, // 0xAAFE - Mixed Mode trap instruction
    version: u8,             // 0x07 - Routine descriptor version
    flags: u8,               // 0x00
    reserved1: u32,          // 0
    reserved2: u32,          // 0
    selector_info: u32,      // 0x30
    routine_flags: u32,      // 0x00010004 - kPowerPCISA | kProcDescriptorIsPrepared
    proc_info: u32,          // 0 - No exit patch code (was pointer to __OTExitPatch)
    reserved3: u32,          // 0
    reserved4: u32,          // 0
}

/// Exit patch routine descriptor (replaces __gOTExitPatchRd).
/// We don't have actual exit patch code, so proc_info is NULL.
static mut G_EXIT_PATCH_RD: RoutineDescriptor = RoutineDescriptor {
    go_mixed_mode_trap: 0xAAFE,
    version: 0x07,
    flags: 0x00,
    reserved1: 0,
    reserved2: 0,
    selector_info: 0x30,
    routine_flags: 0x00010004,
    proc_info: 0,
    reserved3: 0,
    reserved4: 0,
};

/// OT client record structure.
///
/// Based on XCOFF disassembly, the structure is 36 bytes:
/// - +0x00: Pointer used by OTCreateDeferredTask
/// - +0x04: Client ID (returned by OTWhoAmI)
/// - +0x08: Pointer to __gLibraryManager
/// - +0x0C: Pointer to __gSLMGlobal
/// - +0x10: Pointer to __gOTExitPatchRd
/// - +0x14..0x1F: Other fields
/// - +0x20: Flag byte (set to 1 during init)
/// - +0x21..0x23: Padding
#[repr(C, align(4))]
pub struct OTClientRecord {
    _data: [u8; 36],
}

impl OTClientRecord {
    const fn new() -> Self {
        Self { _data: [0u8; 36] }
    }
}

/// Global client record, initialized by InitOpenTransport.
///
/// This is equivalent to `__gOTClientRecord` in the glue.
static mut OT_CLIENT_RECORD: OTClientRecord = OTClientRecord::new();

// Import the *Priv functions from OpenTransportLib shared library.
// These are the actual implementations that the glue called.
unsafe extern "C" {
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitOpenTransportPriv")]
    unsafe fn InitOpenTransportPriv(flags: u32, client: *mut OTClientRecord) -> OSStatus;
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseOpenTransportPriv")]
    unsafe fn CloseOpenTransportPriv(client: *mut OTClientRecord);
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTOpenEndpointPriv")]
    unsafe fn OTOpenEndpointPriv(
        config: OTConfigurationRef,
        flags: u32,
        info: *mut TEndpointInfo,
        err: *mut OSStatus,
        client: *mut OTClientRecord,
    ) -> EndpointRef;
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTCloseProviderPriv")]
    unsafe fn OTCloseProviderPriv(provider: ProviderRef, client: *mut OTClientRecord) -> OSStatus;
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OTOpenInternetServicesPriv")]
    unsafe fn OTOpenInternetServicesPriv(
        config: OTConfigurationRef,
        flags: u32,
        err: *mut OSStatus,
        client: *mut OTClientRecord,
    ) -> InetSvcRef;
}

/// Open the Internet services provider (name lookups) and wait until it is
/// open.
///
/// # Safety
///
/// `config` comes from `OTCreateConfiguration`; the call consumes it.
#[allow(non_snake_case)]
pub unsafe fn OTOpenInternetServices(
    config: OTConfigurationRef,
    flags: OTOpenFlags,
    err: *mut OSStatus,
) -> InetSvcRef {
    OTOpenInternetServicesPriv(config, flags, err, &raw mut OT_CLIENT_RECORD)
}

// ============================================================================
// Public wrapper functions matching the original API
// ============================================================================

/// Initialize Open Transport.
///
/// This must be called before any other OT functions. Returns noErr (0) on success.
#[no_mangle]
pub unsafe extern "C" fn InitOpenTransport() -> OSStatus {
    // Check if Open Transport is available via Gestalt
    let mut gestalt_result: i32 = 0;
    let err = Gestalt(GESTALT_OPEN_TPT_PRESENT, &mut gestalt_result);
    if err != 0 || (gestalt_result & 1) == 0 {
        return K_OT_NOT_FOUND_ERR;
    }

    // Set up client record fields BEFORE calling InitOpenTransportPriv.
    // This matches exactly what the XCOFF glue did.
    let base = addr_of_mut!(OT_CLIENT_RECORD._data) as *mut u8;

    // Offset 0x08: pointer to library manager storage
    (base.add(0x08) as *mut u32).write(addr_of!(G_LIBRARY_MANAGER) as u32);

    // Offset 0x0C: pointer to SLM global storage
    (base.add(0x0C) as *mut u32).write(addr_of!(G_SLM_GLOBAL) as u32);

    // Offset 0x10: pointer to exit patch routine descriptor
    (base.add(0x10) as *mut u32).write(addr_of!(G_EXIT_PATCH_RD) as u32);

    // Offset 0x20: flag byte (set to 1)
    *base.add(0x20) = 1;

    // The XCOFF glue used flags=3 for normal app initialization
    // (flags=1 was for InitOpenTransportUtilities)
    InitOpenTransportPriv(3, &raw mut OT_CLIENT_RECORD)
}

/// Close Open Transport.
///
/// This should be called when the application is done with networking.
#[no_mangle]
pub unsafe extern "C" fn CloseOpenTransport() {
    CloseOpenTransportPriv(&raw mut OT_CLIENT_RECORD);
}

/// Open a new endpoint.
///
/// Creates a new endpoint using the specified configuration.
#[no_mangle]
pub unsafe extern "C" fn OTOpenEndpoint(
    config: OTConfigurationRef,
    flags: u32,
    info: *mut TEndpointInfo,
    err: *mut OSStatus,
) -> EndpointRef {
    OTOpenEndpointPriv(config, flags, info, err, &raw mut OT_CLIENT_RECORD)
}

/// Close a provider (endpoint).
///
/// Closes the specified endpoint and releases its resources.
#[no_mangle]
pub unsafe extern "C" fn OTCloseProvider(provider: ProviderRef) -> OSStatus {
    OTCloseProviderPriv(provider, &raw mut OT_CLIENT_RECORD)
}
