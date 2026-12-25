/// `AECoercePtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECoercePtr(data_type: DescType, data: Ptr, data_size: Size, result_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECoercePtr")] fn AECoercePtr(data_type: DescType, data: Ptr, data_size: Size, result_type: DescType, desc_out: *mut AEDesc) -> u32; }
    let __r = AECoercePtr(data_type, data, data_size, result_type, desc_out);
    __r as OSErr
}
/// `AECoercePtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECoercePtr(data_type: DescType, data: Ptr, data_size: Size, result_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A02, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) data_type as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) data_size as u32,
        a3 = in(reg) result_type as u32,
        a4 = in(reg) desc_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetEventHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: *mut AEEventHandlerUPP, refcon: *mut i32, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetEventHandler")] fn AEGetEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: *mut AEEventHandlerUPP, refcon: *mut i32, system_handler_p: Boolean) -> u32; }
    let __r = AEGetEventHandler(event_class, event_id, hdlr, refcon, system_handler_p);
    __r as OSErr
}
/// `AEGetEventHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: *mut AEEventHandlerUPP, refcon: *mut i32, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        ".short 0x303C, 0x0921, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) event_class as u32,
        a1 = in(reg) event_id as u32,
        a2 = in(reg) hdlr as usize as u32,
        a3 = in(reg) refcon as usize as u32,
        a4 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AERemoveEventHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AERemoveEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AERemoveEventHandler")] fn AERemoveEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> u32; }
    let __r = AERemoveEventHandler(event_class, event_id, hdlr, system_handler_p);
    __r as OSErr
}
/// `AERemoveEventHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AERemoveEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0x303C, 0x0720, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) event_class as u32,
        a1 = in(reg) event_id as u32,
        a2 = in(reg) hdlr as usize as u32,
        a3 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEProcessAppleEvent`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEProcessAppleEvent(evt: *mut EventRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEProcessAppleEvent")] fn AEProcessAppleEvent(evt: *mut EventRecord) -> u32; }
    let __r = AEProcessAppleEvent(evt);
    __r as OSErr
}
/// `AEProcessAppleEvent`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEProcessAppleEvent(evt: *mut EventRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x021B, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutDesc(list: *mut AEDescList, index: i32, desc: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutDesc")] fn AEPutDesc(list: *mut AEDescList, index: i32, desc: *mut AEDesc) -> u32; }
    let __r = AEPutDesc(list, index, desc);
    __r as OSErr
}
/// `AEPutDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutDesc(list: *mut AEDescList, index: i32, desc: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0609, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) desc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutAttributePtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutAttributePtr(evt: *mut AppleEvent, keyword: AEKeyword, type_: DescType, data: *const c_void, size: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutAttributePtr")] fn AEPutAttributePtr(evt: *mut AppleEvent, keyword: AEKeyword, type_: DescType, data: *const c_void, size: Size) -> u32; }
    let __r = AEPutAttributePtr(evt, keyword, type_, data, size);
    __r as OSErr
}
/// `AEPutAttributePtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutAttributePtr(evt: *mut AppleEvent, keyword: AEKeyword, type_: DescType, data: *const c_void, size: Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A16, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) type_ as u32,
        a3 = in(reg) data as usize as u32,
        a4 = in(reg) size as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutAttributeDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutAttributeDesc(evt: *mut AppleEvent, keyword: AEKeyword, desc: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutAttributeDesc")] fn AEPutAttributeDesc(evt: *mut AppleEvent, keyword: AEKeyword, desc: *mut AEDesc) -> u32; }
    let __r = AEPutAttributeDesc(evt, keyword, desc);
    __r as OSErr
}
/// `AEPutAttributeDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutAttributeDesc(evt: *mut AppleEvent, keyword: AEKeyword, desc: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0627, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) desc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetNthPtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetNthPtr(list: *mut AEDescList, index: i32, desired_type: DescType, keyword_out: *mut AEKeyword, type_out: *mut DescType, data: *mut c_void, max_size: i32, size_out: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetNthPtr")] fn AEGetNthPtr(list: *mut AEDescList, index: i32, desired_type: DescType, keyword_out: *mut AEKeyword, type_out: *mut DescType, data: *mut c_void, max_size: i32, size_out: *mut i32) -> u32; }
    let __r = AEGetNthPtr(list, index, desired_type, keyword_out, type_out, data, max_size, size_out);
    __r as OSErr
}
/// `AEGetNthPtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetNthPtr(list: *mut AEDescList, index: i32, desired_type: DescType, keyword_out: *mut AEKeyword, type_out: *mut DescType, data: *mut c_void, max_size: i32, size_out: *mut i32) -> OSErr {
    let __a: [u32; 8] = [list as usize as u32, index as u32, desired_type as u32, keyword_out as usize as u32, type_out as usize as u32, data as usize as u32, max_size as u32, size_out as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x303C, 0x100A, 0xA816",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetAttributePtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetAttributePtr(evt: *mut AppleEvent, keyword: AEKeyword, desired_type: DescType, type_out: *mut DescType, data: *mut c_void, max_size: Size, size_out: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetAttributePtr")] fn AEGetAttributePtr(evt: *mut AppleEvent, keyword: AEKeyword, desired_type: DescType, type_out: *mut DescType, data: *mut c_void, max_size: Size, size_out: *mut Size) -> u32; }
    let __r = AEGetAttributePtr(evt, keyword, desired_type, type_out, data, max_size, size_out);
    __r as OSErr
}
/// `AEGetAttributePtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetAttributePtr(evt: *mut AppleEvent, keyword: AEKeyword, desired_type: DescType, type_out: *mut DescType, data: *mut c_void, max_size: Size, size_out: *mut Size) -> OSErr {
    let __a: [u32; 7] = [evt as usize as u32, keyword as u32, desired_type as u32, type_out as usize as u32, data as usize as u32, max_size as u32, size_out as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0E15, 0xA816",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetArray`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetArray(list: *mut AEDescList, array_type: AEArrayType, array_ptr: AEArrayDataPointer, max_size: Size, return_item_type: *mut DescType, return_item_size: *mut Size, return_item_count: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetArray")] fn AEGetArray(list: *mut AEDescList, array_type: AEArrayType, array_ptr: AEArrayDataPointer, max_size: Size, return_item_type: *mut DescType, return_item_size: *mut Size, return_item_count: *mut i32) -> u32; }
    let __r = AEGetArray(list, array_type, array_ptr, max_size, return_item_type, return_item_size, return_item_count);
    __r as OSErr
}
/// `AEGetArray`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetArray(list: *mut AEDescList, array_type: AEArrayType, array_ptr: AEArrayDataPointer, max_size: Size, return_item_type: *mut DescType, return_item_size: *mut Size, return_item_count: *mut i32) -> OSErr {
    let __a: [u32; 7] = [list as usize as u32, array_type as i32 as u32, array_ptr as usize as u32, max_size as u32, return_item_type as usize as u32, return_item_size as usize as u32, return_item_count as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.b (7,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0D0C, 0xA816",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AECreateAppleEvent`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECreateAppleEvent(event_class: AEEventClass, event_id: AEEventID, target: *mut AEAddressDesc, return_id: i16, transaction_id: i32, evt: *mut AppleEvent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECreateAppleEvent")] fn AECreateAppleEvent(event_class: AEEventClass, event_id: AEEventID, target: *mut AEAddressDesc, return_id: i16, transaction_id: i32, evt: *mut AppleEvent) -> u32; }
    let __r = AECreateAppleEvent(event_class, event_id, target, return_id, transaction_id, evt);
    __r as OSErr
}
/// `AECreateAppleEvent`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECreateAppleEvent(event_class: AEEventClass, event_id: AEEventID, target: *mut AEAddressDesc, return_id: i16, transaction_id: i32, evt: *mut AppleEvent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0B14, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) event_class as u32,
        a1 = in(reg) event_id as u32,
        a2 = in(reg) target as usize as u32,
        a3 = in(reg) return_id as u16,
        a4 = in(reg) transaction_id as u32,
        a5 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEInstallCoercionHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEInstallCoercionHandler(from_type: DescType, to_type: DescType, hdlr: AECoerceDescUPP, refcon: i32, from_type_is_desc_p: Boolean, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEInstallCoercionHandler")] fn AEInstallCoercionHandler(from_type: DescType, to_type: DescType, hdlr: AECoerceDescUPP, refcon: i32, from_type_is_desc_p: Boolean, system_handler_p: Boolean) -> u32; }
    let __r = AEInstallCoercionHandler(from_type, to_type, hdlr, refcon, from_type_is_desc_p, system_handler_p);
    __r as OSErr
}
/// `AEInstallCoercionHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEInstallCoercionHandler(from_type: DescType, to_type: DescType, hdlr: AECoerceDescUPP, refcon: i32, from_type_is_desc_p: Boolean, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        "move.b {a5}, -(%sp)",
        ".short 0x303C, 0x0A22, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) from_type as u32,
        a1 = in(reg) to_type as u32,
        a2 = in(reg) hdlr as usize as u32,
        a3 = in(reg) refcon as u32,
        a4 = in(reg_data) from_type_is_desc_p as u8,
        a5 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEInstallEventHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEInstallEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: AEEventHandlerUPP, refcon: i32, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEInstallEventHandler")] fn AEInstallEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: AEEventHandlerUPP, refcon: i32, system_handler_p: Boolean) -> u32; }
    let __r = AEInstallEventHandler(event_class, event_id, hdlr, refcon, system_handler_p);
    __r as OSErr
}
/// `AEInstallEventHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEInstallEventHandler(event_class: AEEventClass, event_id: AEEventID, hdlr: AEEventHandlerUPP, refcon: i32, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        ".short 0x303C, 0x091F, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) event_class as u32,
        a1 = in(reg) event_id as u32,
        a2 = in(reg) hdlr as usize as u32,
        a3 = in(reg) refcon as u32,
        a4 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AERemoveCoercionHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AERemoveCoercionHandler(from_type: DescType, to_type: DescType, hdlr: AECoerceDescUPP, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AERemoveCoercionHandler")] fn AERemoveCoercionHandler(from_type: DescType, to_type: DescType, hdlr: AECoerceDescUPP, system_handler_p: Boolean) -> u32; }
    let __r = AERemoveCoercionHandler(from_type, to_type, hdlr, system_handler_p);
    __r as OSErr
}
/// `AERemoveCoercionHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AERemoveCoercionHandler(from_type: DescType, to_type: DescType, hdlr: AECoerceDescUPP, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0x303C, 0x0723, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) from_type as u32,
        a1 = in(reg) to_type as u32,
        a2 = in(reg) hdlr as usize as u32,
        a3 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutArray`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutArray(list: *mut AEDescList, type_: AEArrayType, array_data: AEArrayDataPointer, item_type: DescType, item_size: Size, item_count: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutArray")] fn AEPutArray(list: *mut AEDescList, type_: AEArrayType, array_data: AEArrayDataPointer, item_type: DescType, item_size: Size, item_count: i32) -> u32; }
    let __r = AEPutArray(list, type_, array_data, item_type, item_size, item_count);
    __r as OSErr
}
/// `AEPutArray`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutArray(list: *mut AEDescList, type_: AEArrayType, array_data: AEArrayDataPointer, item_type: DescType, item_size: Size, item_count: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0B0D, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg_data) type_ as u8,
        a2 = in(reg) array_data as usize as u32,
        a3 = in(reg) item_type as u32,
        a4 = in(reg) item_size as u32,
        a5 = in(reg) item_count as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AECreateList`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECreateList(list_elt_prefix: Ptr, list_elt_prefix_size: Size, is_record_p: Boolean, list_out: *mut AEDescList) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECreateList")] fn AECreateList(list_elt_prefix: Ptr, list_elt_prefix_size: Size, is_record_p: Boolean, list_out: *mut AEDescList) -> u32; }
    let __r = AECreateList(list_elt_prefix, list_elt_prefix_size, is_record_p, list_out);
    __r as OSErr
}
/// `AECreateList`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECreateList(list_elt_prefix: Ptr, list_elt_prefix_size: Size, is_record_p: Boolean, list_out: *mut AEDescList) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0706, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list_elt_prefix as usize as u32,
        a1 = in(reg) list_elt_prefix_size as u32,
        a2 = in(reg_data) is_record_p as u8,
        a3 = in(reg) list_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetAttributeDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetAttributeDesc(evt: *mut AppleEvent, keyword: AEKeyword, desired_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetAttributeDesc")] fn AEGetAttributeDesc(evt: *mut AppleEvent, keyword: AEKeyword, desired_type: DescType, desc_out: *mut AEDesc) -> u32; }
    let __r = AEGetAttributeDesc(evt, keyword, desired_type, desc_out);
    __r as OSErr
}
/// `AEGetAttributeDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetAttributeDesc(evt: *mut AppleEvent, keyword: AEKeyword, desired_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0826, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) desired_type as u32,
        a3 = in(reg) desc_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESizeOfAttribute`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESizeOfAttribute(evt: *mut AppleEvent, keyword: AEKeyword, type_out: *mut DescType, size_out: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESizeOfAttribute")] fn AESizeOfAttribute(evt: *mut AppleEvent, keyword: AEKeyword, type_out: *mut DescType, size_out: *mut Size) -> u32; }
    let __r = AESizeOfAttribute(evt, keyword, type_out, size_out);
    __r as OSErr
}
/// `AESizeOfAttribute`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESizeOfAttribute(evt: *mut AppleEvent, keyword: AEKeyword, type_out: *mut DescType, size_out: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0828, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) type_out as usize as u32,
        a3 = in(reg) size_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetNthDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetNthDesc(list: *mut AEDescList, index: i32, desired_type: DescType, keyword_out: *mut AEKeyword, desc_out: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetNthDesc")] fn AEGetNthDesc(list: *mut AEDescList, index: i32, desired_type: DescType, keyword_out: *mut AEKeyword, desc_out: *mut AEDesc) -> u32; }
    let __r = AEGetNthDesc(list, index, desired_type, keyword_out, desc_out);
    __r as OSErr
}
/// `AEGetNthDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetNthDesc(list: *mut AEDescList, index: i32, desired_type: DescType, keyword_out: *mut AEKeyword, desc_out: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A0B, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) desired_type as u32,
        a3 = in(reg) keyword_out as usize as u32,
        a4 = in(reg) desc_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESizeOfNthItem`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESizeOfNthItem(list: *mut AEDescList, index: i32, type_out: *mut DescType, size_out: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESizeOfNthItem")] fn AESizeOfNthItem(list: *mut AEDescList, index: i32, type_out: *mut DescType, size_out: *mut Size) -> u32; }
    let __r = AESizeOfNthItem(list, index, type_out, size_out);
    __r as OSErr
}
/// `AESizeOfNthItem`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESizeOfNthItem(list: *mut AEDescList, index: i32, type_out: *mut DescType, size_out: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x082A, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) type_out as usize as u32,
        a3 = in(reg) size_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutPtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutPtr(list: *mut AEDescList, index: i32, type_: DescType, data: *const c_void, data_size: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutPtr")] fn AEPutPtr(list: *mut AEDescList, index: i32, type_: DescType, data: *const c_void, data_size: Size) -> u32; }
    let __r = AEPutPtr(list, index, type_, data, data_size);
    __r as OSErr
}
/// `AEPutPtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutPtr(list: *mut AEDescList, index: i32, type_: DescType, data: *const c_void, data_size: Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A08, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) type_ as u32,
        a3 = in(reg) data as usize as u32,
        a4 = in(reg) data_size as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEInteractWithUser`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEInteractWithUser(timeout: i32, nm_req: NMRecPtr, idle_proc: IdleUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEInteractWithUser")] fn AEInteractWithUser(timeout: i32, nm_req: NMRecPtr, idle_proc: IdleUPP) -> u32; }
    let __r = AEInteractWithUser(timeout, nm_req, idle_proc);
    __r as OSErr
}
/// `AEInteractWithUser`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEInteractWithUser(timeout: i32, nm_req: NMRecPtr, idle_proc: IdleUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x061C, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) timeout as u32,
        a1 = in(reg) nm_req as usize as u32,
        a2 = in(reg) ::core::mem::transmute::<IdleUPP, u32>(idle_proc),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEManagerInfo`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEManagerInfo(keyword: AEKeyword, resultp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEManagerInfo")] fn AEManagerInfo(keyword: AEKeyword, resultp: *mut LONGINT) -> u32; }
    let __r = AEManagerInfo(keyword, resultp);
    __r as OSErr
}
/// `AEManagerInfo`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEManagerInfo(keyword: AEKeyword, resultp: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0441, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) keyword as u32,
        a1 = in(reg) resultp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEDisposeToken`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEDisposeToken(theToken: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEDisposeToken")] fn AEDisposeToken(theToken: *mut AEDesc) -> u32; }
    let __r = AEDisposeToken(theToken);
    __r as OSErr
}
/// `AEDisposeToken`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEDisposeToken(theToken: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x023A, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theToken as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEResolve`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEResolve(objectSpecifier: *mut AEDesc, callbackFlags: INTEGER, theToken: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEResolve")] fn AEResolve(objectSpecifier: *mut AEDesc, callbackFlags: INTEGER, theToken: *mut AEDesc) -> u32; }
    let __r = AEResolve(objectSpecifier, callbackFlags, theToken);
    __r as OSErr
}
/// `AEResolve`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEResolve(objectSpecifier: *mut AEDesc, callbackFlags: INTEGER, theToken: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0536, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) objectSpecifier as usize as u32,
        a1 = in(reg) callbackFlags as u16,
        a2 = in(reg) theToken as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AERemoveObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AERemoveObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: ProcPtr, isSysHandler: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AERemoveObjectAccessor")] fn AERemoveObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: ProcPtr, isSysHandler: Boolean) -> u32; }
    let __r = AERemoveObjectAccessor(desiredClass, containerType, theAccessor, isSysHandler);
    __r as OSErr
}
/// `AERemoveObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AERemoveObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: ProcPtr, isSysHandler: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0x303C, 0x0738, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desiredClass as u32,
        a1 = in(reg) containerType as u32,
        a2 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(theAccessor),
        a3 = in(reg_data) isSysHandler as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEInstallObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEInstallObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: ProcPtr, refcon: LONGINT, isSysHandler: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEInstallObjectAccessor")] fn AEInstallObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: ProcPtr, refcon: LONGINT, isSysHandler: Boolean) -> u32; }
    let __r = AEInstallObjectAccessor(desiredClass, containerType, theAccessor, refcon, isSysHandler);
    __r as OSErr
}
/// `AEInstallObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEInstallObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: ProcPtr, refcon: LONGINT, isSysHandler: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        ".short 0x303C, 0x0937, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desiredClass as u32,
        a1 = in(reg) containerType as u32,
        a2 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(theAccessor),
        a3 = in(reg) refcon as u32,
        a4 = in(reg_data) isSysHandler as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: *mut ProcPtr, accessorRefcon: *mut LONGINT, isSysHandler: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetObjectAccessor")] fn AEGetObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: *mut ProcPtr, accessorRefcon: *mut LONGINT, isSysHandler: Boolean) -> u32; }
    let __r = AEGetObjectAccessor(desiredClass, containerType, theAccessor, accessorRefcon, isSysHandler);
    __r as OSErr
}
/// `AEGetObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetObjectAccessor(desiredClass: DescType, containerType: DescType, theAccessor: *mut ProcPtr, accessorRefcon: *mut LONGINT, isSysHandler: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        ".short 0x303C, 0x0939, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desiredClass as u32,
        a1 = in(reg) containerType as u32,
        a2 = in(reg) theAccessor as usize as u32,
        a3 = in(reg) accessorRefcon as usize as u32,
        a4 = in(reg_data) isSysHandler as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AECallObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECallObjectAccessor(desiredClass: DescType, containerToken: *mut AEDesc, containerClass: DescType, keyForm: DescType, keyData: *mut AEDesc, theToken: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECallObjectAccessor")] fn AECallObjectAccessor(desiredClass: DescType, containerToken: *mut AEDesc, containerClass: DescType, keyForm: DescType, keyData: *mut AEDesc, theToken: *mut AEDesc) -> u32; }
    let __r = AECallObjectAccessor(desiredClass, containerToken, containerClass, keyForm, keyData, theToken);
    __r as OSErr
}
/// `AECallObjectAccessor`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECallObjectAccessor(desiredClass: DescType, containerToken: *mut AEDesc, containerClass: DescType, keyForm: DescType, keyData: *mut AEDesc, theToken: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0C3B, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desiredClass as u32,
        a1 = in(reg) containerToken as usize as u32,
        a2 = in(reg) containerClass as u32,
        a3 = in(reg) keyForm as u32,
        a4 = in(reg) keyData as usize as u32,
        a5 = in(reg) theToken as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESetObjectCallbacks`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESetObjectCallbacks(myCompareProc: ProcPtr, myCountProc: ProcPtr, myDisposeTokenProc: ProcPtr, myGetMarkTokenProc: ProcPtr, myMarkProc: ProcPtr, myAdjustMarksProc: ProcPtr, myGetErrDescProc: ProcPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESetObjectCallbacks")] fn AESetObjectCallbacks(myCompareProc: ProcPtr, myCountProc: ProcPtr, myDisposeTokenProc: ProcPtr, myGetMarkTokenProc: ProcPtr, myMarkProc: ProcPtr, myAdjustMarksProc: ProcPtr, myGetErrDescProc: ProcPtr) -> u32; }
    let __r = AESetObjectCallbacks(myCompareProc, myCountProc, myDisposeTokenProc, myGetMarkTokenProc, myMarkProc, myAdjustMarksProc, myGetErrDescProc);
    __r as OSErr
}
/// `AESetObjectCallbacks`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESetObjectCallbacks(myCompareProc: ProcPtr, myCountProc: ProcPtr, myDisposeTokenProc: ProcPtr, myGetMarkTokenProc: ProcPtr, myMarkProc: ProcPtr, myAdjustMarksProc: ProcPtr, myGetErrDescProc: ProcPtr) -> OSErr {
    let __a: [u32; 7] = [::core::mem::transmute::<ProcPtr, u32>(myCompareProc), ::core::mem::transmute::<ProcPtr, u32>(myCountProc), ::core::mem::transmute::<ProcPtr, u32>(myDisposeTokenProc), ::core::mem::transmute::<ProcPtr, u32>(myGetMarkTokenProc), ::core::mem::transmute::<ProcPtr, u32>(myMarkProc), ::core::mem::transmute::<ProcPtr, u32>(myAdjustMarksProc), ::core::mem::transmute::<ProcPtr, u32>(myGetErrDescProc)];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0E35, 0xA816",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEObjectInit`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEObjectInit() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEObjectInit")] fn AEObjectInit() -> u32; }
    let __r = AEObjectInit();
    __r as OSErr
}

/// `CreateOffsetDescriptor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateOffsetDescriptor(theOffset: i32, theDescriptor: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateOffsetDescriptor")] fn CreateOffsetDescriptor(theOffset: i32, theDescriptor: *mut AEDesc) -> u32; }
    let __r = CreateOffsetDescriptor(theOffset, theDescriptor);
    __r as OSErr
}

/// `CreateCompDescriptor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateCompDescriptor(comparisonOperator: DescType, operand1: *mut AEDesc, operand2: *mut AEDesc, disposeInputs: Boolean, theDescriptor: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateCompDescriptor")] fn CreateCompDescriptor(comparisonOperator: DescType, operand1: *mut AEDesc, operand2: *mut AEDesc, disposeInputs: Boolean, theDescriptor: *mut AEDesc) -> u32; }
    let __r = CreateCompDescriptor(comparisonOperator, operand1, operand2, disposeInputs, theDescriptor);
    __r as OSErr
}

/// `CreateLogicalDescriptor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateLogicalDescriptor(theLogicalTerms: *mut AEDescList, theLogicOperator: DescType, disposeInputs: Boolean, theDescriptor: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateLogicalDescriptor")] fn CreateLogicalDescriptor(theLogicalTerms: *mut AEDescList, theLogicOperator: DescType, disposeInputs: Boolean, theDescriptor: *mut AEDesc) -> u32; }
    let __r = CreateLogicalDescriptor(theLogicalTerms, theLogicOperator, disposeInputs, theDescriptor);
    __r as OSErr
}

/// `CreateObjSpecifier`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateObjSpecifier(desiredClass: DescType, theContainer: *mut AEDesc, keyForm: DescType, keyData: *mut AEDesc, disposeInputs: Boolean, objSpecifier: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateObjSpecifier")] fn CreateObjSpecifier(desiredClass: DescType, theContainer: *mut AEDesc, keyForm: DescType, keyData: *mut AEDesc, disposeInputs: Boolean, objSpecifier: *mut AEDesc) -> u32; }
    let __r = CreateObjSpecifier(desiredClass, theContainer, keyForm, keyData, disposeInputs, objSpecifier);
    __r as OSErr
}

/// `CreateRangeDescriptor`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateRangeDescriptor(rangeStart: *mut AEDesc, rangeStop: *mut AEDesc, disposeInputs: Boolean, theDescriptor: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateRangeDescriptor")] fn CreateRangeDescriptor(rangeStart: *mut AEDesc, rangeStop: *mut AEDesc, disposeInputs: Boolean, theDescriptor: *mut AEDesc) -> u32; }
    let __r = CreateRangeDescriptor(rangeStart, rangeStop, disposeInputs, theDescriptor);
    __r as OSErr
}

/// `AGStart`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGStart() -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGStart")] fn AGStart() -> u32; }
    let __r = AGStart();
    __r as AGErr
}

/// `AGQuit`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGQuit() -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGQuit")] fn AGQuit() -> u32; }
    let __r = AGQuit();
    __r as AGErr
}

/// `AGGetStatus`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGGetStatus() -> AGStatus {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGGetStatus")] fn AGGetStatus() -> u32; }
    let __r = AGGetStatus();
    __r as AGStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AGGetAvailableDBTypes`, from the SDK's `AppleGuide`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGGetAvailableDBTypes")] pub fn AGGetAvailableDBTypes() -> UInt32;
}

/// `AGFileGetDBCount`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetDBCount(vRefNum: INTEGER, dirID: i32, databaseType: AGFileDBType, wantMixin: Boolean) -> AGFileCountType {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetDBCount")] fn AGFileGetDBCount(vRefNum: INTEGER, dirID: i32, databaseType: AGFileDBType, wantMixin: Boolean) -> u32; }
    let __r = AGFileGetDBCount(vRefNum, dirID, databaseType, wantMixin);
    __r as AGFileCountType
}

/// `AGFileGetIndDB`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetIndDB(vRefNum: INTEGER, dirID: i32, databaseType: AGFileDBType, wantMixin: Boolean, dbIndex: INTEGER, fileSpec: *mut AGFileFSSpecType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetIndDB")] fn AGFileGetIndDB(vRefNum: INTEGER, dirID: i32, databaseType: AGFileDBType, wantMixin: Boolean, dbIndex: INTEGER, fileSpec: *mut AGFileFSSpecType) -> u32; }
    let __r = AGFileGetIndDB(vRefNum, dirID, databaseType, wantMixin, dbIndex, fileSpec);
    __r as OSErr
}

/// `AGOpen`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGOpen(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, resultRefNum: *mut AGRefNum) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGOpen")] fn AGOpen(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, resultRefNum: *mut AGRefNum) -> u32; }
    let __r = AGOpen(fileSpec, flags, mixinControl, resultRefNum);
    __r as AGErr
}

/// `AGOpenWithView`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGOpenWithView(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, viewNum: INTEGER, resultRefNum: *mut AGRefNum) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGOpenWithView")] fn AGOpenWithView(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, viewNum: INTEGER, resultRefNum: *mut AGRefNum) -> u32; }
    let __r = AGOpenWithView(fileSpec, flags, mixinControl, viewNum, resultRefNum);
    __r as AGErr
}

/// `AGOpenWithSearch`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGOpenWithSearch(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, searchString: ConstStr255Param, resultRefNum: *mut AGRefNum) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGOpenWithSearch")] fn AGOpenWithSearch(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, searchString: ConstStr255Param, resultRefNum: *mut AGRefNum) -> u32; }
    let __r = AGOpenWithSearch(fileSpec, flags, mixinControl, searchString, resultRefNum);
    __r as AGErr
}

/// `AGOpenWithSequence`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGOpenWithSequence(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, sequenceID: INTEGER, resultRefNum: *mut AGRefNum) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGOpenWithSequence")] fn AGOpenWithSequence(fileSpec: *mut FSSpec, flags: UInt32, mixinControl: Handle, sequenceID: INTEGER, resultRefNum: *mut AGRefNum) -> u32; }
    let __r = AGOpenWithSequence(fileSpec, flags, mixinControl, sequenceID, resultRefNum);
    __r as AGErr
}

/// `AGClose`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGClose(resultRefNum: *mut AGRefNum) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGClose")] fn AGClose(resultRefNum: *mut AGRefNum) -> u32; }
    let __r = AGClose(resultRefNum);
    __r as AGErr
}

/// `AGIsDatabaseOpen`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGIsDatabaseOpen(refNum: AGRefNum) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGIsDatabaseOpen")] fn AGIsDatabaseOpen(refNum: AGRefNum) -> u32; }
    let __r = AGIsDatabaseOpen(refNum);
    __r as Boolean
}

/// `AGGetFrontWindowKind`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGGetFrontWindowKind(refNum: AGRefNum) -> AGWindowKind {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGGetFrontWindowKind")] fn AGGetFrontWindowKind(refNum: AGRefNum) -> u32; }
    let __r = AGGetFrontWindowKind(refNum);
    __r as AGWindowKind
}

/// `AGGeneral`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGGeneral(refNum: AGRefNum, theEvent: AGEvent) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGGeneral")] fn AGGeneral(refNum: AGRefNum, theEvent: AGEvent) -> u32; }
    let __r = AGGeneral(refNum, theEvent);
    __r as AGErr
}

/// `AGGetFSSpec`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGGetFSSpec(refNum: AGRefNum, fileSpec: *mut FSSpec) -> AGErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGGetFSSpec")] fn AGGetFSSpec(refNum: AGRefNum, fileSpec: *mut FSSpec) -> u32; }
    let __r = AGGetFSSpec(refNum, fileSpec);
    __r as AGErr
}

/// `AGFileGetDBMenuName`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetDBMenuName(fileSpec: *mut AGFileFSSpecType, menuItemNameStr: AGFileDBMenuNamePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetDBMenuName")] fn AGFileGetDBMenuName(fileSpec: *mut AGFileFSSpecType, menuItemNameStr: AGFileDBMenuNamePtr) -> u32; }
    let __r = AGFileGetDBMenuName(fileSpec, menuItemNameStr);
    __r as OSErr
}

/// `AGFileGetHelpMenuBalloonText`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetHelpMenuBalloonText(fileSpec: *mut AGFileFSSpecType, helpMenuBalloonString: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetHelpMenuBalloonText")] fn AGFileGetHelpMenuBalloonText(fileSpec: *mut AGFileFSSpecType, helpMenuBalloonString: *mut Byte) -> u32; }
    let __r = AGFileGetHelpMenuBalloonText(fileSpec, helpMenuBalloonString);
    __r as OSErr
}

/// `AGFileGetHelpMenuAppCreator`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetHelpMenuAppCreator(fileSpec: *mut AGFileFSSpecType, helpMenuAppCreator: *mut OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetHelpMenuAppCreator")] fn AGFileGetHelpMenuAppCreator(fileSpec: *mut AGFileFSSpecType, helpMenuAppCreator: *mut OSType) -> u32; }
    let __r = AGFileGetHelpMenuAppCreator(fileSpec, helpMenuAppCreator);
    __r as OSErr
}

/// `AGFileGetDBType`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetDBType(fileSpec: *mut AGFileFSSpecType, databaseType: *mut AGFileDBType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetDBType")] fn AGFileGetDBType(fileSpec: *mut AGFileFSSpecType, databaseType: *mut AGFileDBType) -> u32; }
    let __r = AGFileGetDBType(fileSpec, databaseType);
    __r as OSErr
}

/// `AGFileGetDBCountry`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetDBCountry(fileSpec: *mut AGFileFSSpecType, script: *mut AGFileDBScriptType, region: *mut AGFileDBRegionType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetDBCountry")] fn AGFileGetDBCountry(fileSpec: *mut AGFileFSSpecType, script: *mut AGFileDBScriptType, region: *mut AGFileDBRegionType) -> u32; }
    let __r = AGFileGetDBCountry(fileSpec, script, region);
    __r as OSErr
}

/// `AGFileGetDBVersion`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetDBVersion(fileSpec: *mut AGFileFSSpecType, majorRev: *mut AGFileMajorRevType, minorRev: *mut AGFileMinorRevType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetDBVersion")] fn AGFileGetDBVersion(fileSpec: *mut AGFileFSSpecType, majorRev: *mut AGFileMajorRevType, minorRev: *mut AGFileMinorRevType) -> u32; }
    let __r = AGFileGetDBVersion(fileSpec, majorRev, minorRev);
    __r as OSErr
}

/// `AGFileGetSelectorCount`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetSelectorCount(fileSpec: *mut AGFileFSSpecType) -> AGFileSelectorCountType {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetSelectorCount")] fn AGFileGetSelectorCount(fileSpec: *mut AGFileFSSpecType) -> u32; }
    let __r = AGFileGetSelectorCount(fileSpec);
    __r as AGFileSelectorCountType
}

/// `AGFileGetSelector`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetSelector(fileSpec: *mut AGFileFSSpecType, selectorNumber: AGFileSelectorIndexType, selector: *mut AGFileSelectorType, value: *mut AGFileSelectorValueType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetSelector")] fn AGFileGetSelector(fileSpec: *mut AGFileFSSpecType, selectorNumber: AGFileSelectorIndexType, selector: *mut AGFileSelectorType, value: *mut AGFileSelectorValueType) -> u32; }
    let __r = AGFileGetSelector(fileSpec, selectorNumber, selector, value);
    __r as OSErr
}

/// `AGFileIsMixin`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileIsMixin(fileSpec: *mut AGFileFSSpecType) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileIsMixin")] fn AGFileIsMixin(fileSpec: *mut AGFileFSSpecType) -> u32; }
    let __r = AGFileIsMixin(fileSpec);
    __r as Boolean
}

/// `AGFileGetMixinMatchSelector`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGFileGetMixinMatchSelector(fileSpec: *mut AGFileFSSpecType, mixinMatchSelector: *mut OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGFileGetMixinMatchSelector")] fn AGFileGetMixinMatchSelector(fileSpec: *mut AGFileFSSpecType, mixinMatchSelector: *mut OSType) -> u32; }
    let __r = AGFileGetMixinMatchSelector(fileSpec, mixinMatchSelector);
    __r as OSErr
}

/// `AGInstallCoachHandler`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGInstallCoachHandler(coachReplyProc: CoachReplyUPP, refCon: i32, resultRefNum: *mut AGCoachRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGInstallCoachHandler")] fn AGInstallCoachHandler(coachReplyProc: CoachReplyUPP, refCon: i32, resultRefNum: *mut AGCoachRefNum) -> u32; }
    let __r = AGInstallCoachHandler(coachReplyProc, refCon, resultRefNum);
    __r as OSErr
}

/// `AGRemoveCoachHandler`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGRemoveCoachHandler(resultRefNum: *mut AGCoachRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGRemoveCoachHandler")] fn AGRemoveCoachHandler(resultRefNum: *mut AGCoachRefNum) -> u32; }
    let __r = AGRemoveCoachHandler(resultRefNum);
    __r as OSErr
}

/// `AGInstallContextHandler`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGInstallContextHandler(contextReplyProc: ContextReplyUPP, eventID: AEEventID, refCon: i32, resultRefNum: *mut AGContextRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGInstallContextHandler")] fn AGInstallContextHandler(contextReplyProc: ContextReplyUPP, eventID: AEEventID, refCon: i32, resultRefNum: *mut AGContextRefNum) -> u32; }
    let __r = AGInstallContextHandler(contextReplyProc, eventID, refCon, resultRefNum);
    __r as OSErr
}

/// `AGRemoveContextHandler`, from the SDK's `AppleGuide`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AGRemoveContextHandler(resultRefNum: *mut AGContextRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AGRemoveContextHandler")] fn AGRemoveContextHandler(resultRefNum: *mut AGContextRefNum) -> u32; }
    let __r = AGRemoveContextHandler(resultRefNum);
    __r as OSErr
}

/// `MPPOpen`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MPPOpen() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPPOpen")] fn MPPOpen() -> u32; }
    let __r = MPPOpen();
    __r as OSErr
}
/// `MPPOpen`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn MPPOpen() -> OSErr {
    extern "C" { fn __mtb_MPPOpen() -> u32; }
    let __r = __mtb_MPPOpen();
    (__r as u16) as OSErr
}

/// `ATPLoad`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ATPLoad() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATPLoad")] fn ATPLoad() -> u32; }
    let __r = ATPLoad();
    __r as OSErr
}
/// `ATPLoad`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ATPLoad() -> OSErr {
    extern "C" { fn __mtb_ATPLoad() -> u32; }
    let __r = __mtb_ATPLoad();
    (__r as u16) as OSErr
}

/// `ATPUnload`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ATPUnload() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATPUnload")] fn ATPUnload() -> u32; }
    let __r = ATPUnload();
    __r as OSErr
}
/// `ATPUnload`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ATPUnload() -> OSErr {
    extern "C" { fn __mtb_ATPUnload() -> u32; }
    let __r = __mtb_ATPUnload();
    (__r as u16) as OSErr
}

/// `OpenXPP`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenXPP(xppRefnum: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenXPP")] fn OpenXPP(xppRefnum: *mut INTEGER) -> u32; }
    let __r = OpenXPP(xppRefnum);
    __r as OSErr
}
/// `OpenXPP`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OpenXPP(xppRefnum: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_OpenXPP(_a0: u32) -> u32; }
    let __r = __mtb_OpenXPP(xppRefnum as usize as u32);
    (__r as u16) as OSErr
}

/// `IsMPPOpen`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsMPPOpen() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsMPPOpen")] fn IsMPPOpen() -> u32; }
    let __r = IsMPPOpen();
    __r as Boolean
}
/// `IsMPPOpen`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IsMPPOpen() -> Boolean {
    extern "C" { fn __mtb_IsMPPOpen() -> u32; }
    let __r = __mtb_IsMPPOpen();
    (__r as u8) as Boolean
}

/// `IsATPOpen`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsATPOpen() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsATPOpen")] fn IsATPOpen() -> u32; }
    let __r = IsATPOpen();
    __r as Boolean
}
/// `IsATPOpen`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn IsATPOpen() -> Boolean {
    extern "C" { fn __mtb_IsATPOpen() -> u32; }
    let __r = __mtb_IsATPOpen();
    (__r as u8) as Boolean
}

/// `PWriteLAP`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PWriteLAP(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PWriteLAP")] fn PWriteLAP(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PWriteLAP(thePBptr, async_);
    __r as OSErr
}
/// `PWriteLAP`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PWriteLAP(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PWriteLAP(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PWriteLAP(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PDetachPH`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PDetachPH(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PDetachPH")] fn PDetachPH(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PDetachPH(thePBptr, async_);
    __r as OSErr
}
/// `PDetachPH`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PDetachPH(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PDetachPH(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PDetachPH(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PAttachPH`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PAttachPH(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PAttachPH")] fn PAttachPH(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PAttachPH(thePBptr, async_);
    __r as OSErr
}
/// `PAttachPH`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PAttachPH(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PAttachPH(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PAttachPH(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PWriteDDP`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PWriteDDP(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PWriteDDP")] fn PWriteDDP(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PWriteDDP(thePBptr, async_);
    __r as OSErr
}
/// `PWriteDDP`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PWriteDDP(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PWriteDDP(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PWriteDDP(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PCloseSkt`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PCloseSkt(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCloseSkt")] fn PCloseSkt(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PCloseSkt(thePBptr, async_);
    __r as OSErr
}
/// `PCloseSkt`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PCloseSkt(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PCloseSkt(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PCloseSkt(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `POpenSkt`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn POpenSkt(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_POpenSkt")] fn POpenSkt(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = POpenSkt(thePBptr, async_);
    __r as OSErr
}
/// `POpenSkt`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn POpenSkt(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_POpenSkt(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_POpenSkt(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PRegisterName`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PRegisterName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PRegisterName")] fn PRegisterName(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PRegisterName(thePBptr, async_);
    __r as OSErr
}
/// `PRegisterName`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PRegisterName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PRegisterName(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PRegisterName(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PLookupName`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PLookupName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PLookupName")] fn PLookupName(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PLookupName(thePBptr, async_);
    __r as OSErr
}
/// `PLookupName`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PLookupName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PLookupName(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PLookupName(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PConfirmName`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PConfirmName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PConfirmName")] fn PConfirmName(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PConfirmName(thePBptr, async_);
    __r as OSErr
}
/// `PConfirmName`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PConfirmName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PConfirmName(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PConfirmName(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PRemoveName`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PRemoveName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PRemoveName")] fn PRemoveName(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PRemoveName(thePBptr, async_);
    __r as OSErr
}
/// `PRemoveName`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PRemoveName(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PRemoveName(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PRemoveName(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PKillNBP`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PKillNBP(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PKillNBP")] fn PKillNBP(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PKillNBP(thePBptr, async_);
    __r as OSErr
}
/// `PKillNBP`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PKillNBP(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PKillNBP(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PKillNBP(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PSetSelfSend`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PSetSelfSend(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PSetSelfSend")] fn PSetSelfSend(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PSetSelfSend(thePBptr, async_);
    __r as OSErr
}
/// `PSetSelfSend`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PSetSelfSend(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PSetSelfSend(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PSetSelfSend(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PGetAppleTalkInfo`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PGetAppleTalkInfo(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PGetAppleTalkInfo")] fn PGetAppleTalkInfo(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PGetAppleTalkInfo(thePBptr, async_);
    __r as OSErr
}
/// `PGetAppleTalkInfo`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PGetAppleTalkInfo(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PGetAppleTalkInfo(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PGetAppleTalkInfo(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PATalkClosePrep`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PATalkClosePrep(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PATalkClosePrep")] fn PATalkClosePrep(thePBptr: MPPPBPtr, async_: Boolean) -> u32; }
    let __r = PATalkClosePrep(thePBptr, async_);
    __r as OSErr
}
/// `PATalkClosePrep`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PATalkClosePrep(thePBptr: MPPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PATalkClosePrep(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PATalkClosePrep(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `POpenATPSkt`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn POpenATPSkt(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_POpenATPSkt")] fn POpenATPSkt(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = POpenATPSkt(thePBptr, async_);
    __r as OSErr
}
/// `POpenATPSkt`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn POpenATPSkt(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_POpenATPSkt(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_POpenATPSkt(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PCloseATPSkt`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PCloseATPSkt(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCloseATPSkt")] fn PCloseATPSkt(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PCloseATPSkt(thePBptr, async_);
    __r as OSErr
}
/// `PCloseATPSkt`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PCloseATPSkt(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PCloseATPSkt(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PCloseATPSkt(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PSendRequest`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PSendRequest(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PSendRequest")] fn PSendRequest(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PSendRequest(thePBptr, async_);
    __r as OSErr
}
/// `PSendRequest`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PSendRequest(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PSendRequest(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PSendRequest(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PNSendRequest`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PNSendRequest(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PNSendRequest")] fn PNSendRequest(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PNSendRequest(thePBptr, async_);
    __r as OSErr
}
/// `PNSendRequest`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PNSendRequest(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PNSendRequest(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PNSendRequest(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PGetRequest`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PGetRequest(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PGetRequest")] fn PGetRequest(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PGetRequest(thePBptr, async_);
    __r as OSErr
}
/// `PGetRequest`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PGetRequest(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PGetRequest(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PGetRequest(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PSendResponse`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PSendResponse(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PSendResponse")] fn PSendResponse(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PSendResponse(thePBptr, async_);
    __r as OSErr
}
/// `PSendResponse`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PSendResponse(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PSendResponse(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PSendResponse(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PAddResponse`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PAddResponse(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PAddResponse")] fn PAddResponse(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PAddResponse(thePBptr, async_);
    __r as OSErr
}
/// `PAddResponse`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PAddResponse(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PAddResponse(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PAddResponse(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PRelTCB`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PRelTCB(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PRelTCB")] fn PRelTCB(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PRelTCB(thePBptr, async_);
    __r as OSErr
}
/// `PRelTCB`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PRelTCB(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PRelTCB(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PRelTCB(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PRelRspCB`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PRelRspCB(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PRelRspCB")] fn PRelRspCB(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PRelRspCB(thePBptr, async_);
    __r as OSErr
}
/// `PRelRspCB`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PRelRspCB(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PRelRspCB(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PRelRspCB(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PKillSendReq`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PKillSendReq(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PKillSendReq")] fn PKillSendReq(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PKillSendReq(thePBptr, async_);
    __r as OSErr
}
/// `PKillSendReq`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PKillSendReq(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PKillSendReq(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PKillSendReq(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `PKillGetReq`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PKillGetReq(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PKillGetReq")] fn PKillGetReq(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = PKillGetReq(thePBptr, async_);
    __r as OSErr
}
/// `PKillGetReq`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PKillGetReq(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_PKillGetReq(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PKillGetReq(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ATPKillAllGetReq`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ATPKillAllGetReq(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATPKillAllGetReq")] fn ATPKillAllGetReq(thePBptr: ATPPBPtr, async_: Boolean) -> u32; }
    let __r = ATPKillAllGetReq(thePBptr, async_);
    __r as OSErr
}
/// `ATPKillAllGetReq`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ATPKillAllGetReq(thePBptr: ATPPBPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ATPKillAllGetReq(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ATPKillAllGetReq(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPOpenSession`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPOpenSession(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPOpenSession")] fn ASPOpenSession(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPOpenSession(thePBptr, async_);
    __r as OSErr
}
/// `ASPOpenSession`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPOpenSession(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPOpenSession(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPOpenSession(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPCloseSession`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPCloseSession(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPCloseSession")] fn ASPCloseSession(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPCloseSession(thePBptr, async_);
    __r as OSErr
}
/// `ASPCloseSession`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPCloseSession(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPCloseSession(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPCloseSession(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPAbortOS`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPAbortOS(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPAbortOS")] fn ASPAbortOS(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPAbortOS(thePBptr, async_);
    __r as OSErr
}
/// `ASPAbortOS`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPAbortOS(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPAbortOS(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPAbortOS(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPGetParms`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPGetParms(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPGetParms")] fn ASPGetParms(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPGetParms(thePBptr, async_);
    __r as OSErr
}
/// `ASPGetParms`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPGetParms(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPGetParms(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPGetParms(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPCloseAll`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPCloseAll(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPCloseAll")] fn ASPCloseAll(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPCloseAll(thePBptr, async_);
    __r as OSErr
}
/// `ASPCloseAll`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPCloseAll(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPCloseAll(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPCloseAll(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPUserWrite`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPUserWrite(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPUserWrite")] fn ASPUserWrite(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPUserWrite(thePBptr, async_);
    __r as OSErr
}
/// `ASPUserWrite`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPUserWrite(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPUserWrite(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPUserWrite(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPUserCommand`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPUserCommand(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPUserCommand")] fn ASPUserCommand(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPUserCommand(thePBptr, async_);
    __r as OSErr
}
/// `ASPUserCommand`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPUserCommand(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPUserCommand(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPUserCommand(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `ASPGetStatus`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ASPGetStatus(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ASPGetStatus")] fn ASPGetStatus(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = ASPGetStatus(thePBptr, async_);
    __r as OSErr
}
/// `ASPGetStatus`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ASPGetStatus(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_ASPGetStatus(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ASPGetStatus(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `AFPCommand`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AFPCommand(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AFPCommand")] fn AFPCommand(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = AFPCommand(thePBptr, async_);
    __r as OSErr
}
/// `AFPCommand`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn AFPCommand(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_AFPCommand(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_AFPCommand(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `GetLocalZones`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetLocalZones(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetLocalZones")] fn GetLocalZones(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = GetLocalZones(thePBptr, async_);
    __r as OSErr
}
/// `GetLocalZones`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetLocalZones(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_GetLocalZones(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetLocalZones(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `GetZoneList`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetZoneList(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetZoneList")] fn GetZoneList(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = GetZoneList(thePBptr, async_);
    __r as OSErr
}
/// `GetZoneList`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetZoneList(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_GetZoneList(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetZoneList(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

/// `GetMyZone`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMyZone(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMyZone")] fn GetMyZone(thePBptr: XPPParmBlkPtr, async_: Boolean) -> u32; }
    let __r = GetMyZone(thePBptr, async_);
    __r as OSErr
}
/// `GetMyZone`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetMyZone(thePBptr: XPPParmBlkPtr, async_: Boolean) -> OSErr {
    extern "C" { fn __mtb_GetMyZone(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetMyZone(thePBptr as usize as u32, async_ as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BuildLAPwds`, from the SDK's `AppleTalk`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BuildLAPwds")] pub fn BuildLAPwds(wdsPtr: Ptr, dataPtr: Ptr, destHost: INTEGER, protoType: INTEGER, frameLen: INTEGER);
}
/// `BuildLAPwds`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BuildLAPwds(wdsPtr: Ptr, dataPtr: Ptr, destHost: INTEGER, protoType: INTEGER, frameLen: INTEGER) {
    extern "C" { fn __mtb_BuildLAPwds(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32); }
    __mtb_BuildLAPwds(wdsPtr as usize as u32, dataPtr as usize as u32, destHost as i32 as u32, protoType as i32 as u32, frameLen as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BuildDDPwds`, from the SDK's `AppleTalk`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BuildDDPwds")] pub fn BuildDDPwds(wdsPtr: Ptr, headerPtr: Ptr, dataPtr: Ptr, netAddr: AddrBlock, ddpType: INTEGER, dataLen: INTEGER);
}
/// `BuildDDPwds`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BuildDDPwds(wdsPtr: Ptr, headerPtr: Ptr, dataPtr: Ptr, netAddr: AddrBlock, ddpType: INTEGER, dataLen: INTEGER) {
    extern "C" { fn __mtb_BuildDDPwds(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32); }
    __mtb_BuildDDPwds(wdsPtr as usize as u32, headerPtr as usize as u32, dataPtr as usize as u32, &netAddr as *const AddrBlock as usize as u32, ddpType as i32 as u32, dataLen as i32 as u32);
}

/// `BuildBDS`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BuildBDS(buffPtr: Ptr, bdsPtr: Ptr, buffSize: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BuildBDS")] fn BuildBDS(buffPtr: Ptr, bdsPtr: Ptr, buffSize: INTEGER) -> u32; }
    let __r = BuildBDS(buffPtr, bdsPtr, buffSize);
    __r as INTEGER
}
/// `BuildBDS`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BuildBDS(buffPtr: Ptr, bdsPtr: Ptr, buffSize: INTEGER) -> INTEGER {
    extern "C" { fn __mtb_BuildBDS(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_BuildBDS(buffPtr as usize as u32, bdsPtr as usize as u32, buffSize as i32 as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NBPSetEntity`, from the SDK's `AppleTalk`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NBPSetEntity")] pub fn NBPSetEntity(buffer: Ptr, nbpObject: ConstStr32Param, nbpType: ConstStr32Param, nbpZone: ConstStr32Param);
}
/// `NBPSetEntity`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn NBPSetEntity(buffer: Ptr, nbpObject: ConstStr32Param, nbpType: ConstStr32Param, nbpZone: ConstStr32Param) {
    extern "C" { fn __mtb_NBPSetEntity(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_NBPSetEntity(buffer as usize as u32, nbpObject as usize as u32, nbpType as usize as u32, nbpZone as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NBPSetNTE`, from the SDK's `AppleTalk`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NBPSetNTE")] pub fn NBPSetNTE(ntePtr: Ptr, nbpObject: ConstStr32Param, nbpType: ConstStr32Param, nbpZone: ConstStr32Param, socket: INTEGER);
}
/// `NBPSetNTE`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn NBPSetNTE(ntePtr: Ptr, nbpObject: ConstStr32Param, nbpType: ConstStr32Param, nbpZone: ConstStr32Param, socket: INTEGER) {
    extern "C" { fn __mtb_NBPSetNTE(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32); }
    __mtb_NBPSetNTE(ntePtr as usize as u32, nbpObject as usize as u32, nbpType as usize as u32, nbpZone as usize as u32, socket as i32 as u32);
}

/// `NBPExtract`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NBPExtract(theBuffer: Ptr, numInBuf: INTEGER, whichOne: INTEGER, abEntity: *mut EntityName, address: *mut AddrBlock) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NBPExtract")] fn NBPExtract(theBuffer: Ptr, numInBuf: INTEGER, whichOne: INTEGER, abEntity: *mut EntityName, address: *mut AddrBlock) -> u32; }
    let __r = NBPExtract(theBuffer, numInBuf, whichOne, abEntity, address);
    __r as OSErr
}
/// `NBPExtract`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn NBPExtract(theBuffer: Ptr, numInBuf: INTEGER, whichOne: INTEGER, abEntity: *mut EntityName, address: *mut AddrBlock) -> OSErr {
    extern "C" { fn __mtb_NBPExtract(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_NBPExtract(theBuffer as usize as u32, numInBuf as i32 as u32, whichOne as i32 as u32, abEntity as usize as u32, address as usize as u32);
    (__r as u16) as OSErr
}

/// `GetNodeAddress`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetNodeAddress(myNode: *mut INTEGER, myNet: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNodeAddress")] fn GetNodeAddress(myNode: *mut INTEGER, myNet: *mut INTEGER) -> u32; }
    let __r = GetNodeAddress(myNode, myNet);
    __r as OSErr
}
/// `GetNodeAddress`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetNodeAddress(myNode: *mut INTEGER, myNet: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_GetNodeAddress(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetNodeAddress(myNode as usize as u32, myNet as usize as u32);
    (__r as u16) as OSErr
}

/// `GetBridgeAddress`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetBridgeAddress() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBridgeAddress")] fn GetBridgeAddress() -> u32; }
    let __r = GetBridgeAddress();
    __r as INTEGER
}
/// `GetBridgeAddress`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetBridgeAddress() -> INTEGER {
    extern "C" { fn __mtb_GetBridgeAddress() -> u32; }
    let __r = __mtb_GetBridgeAddress();
    (__r as u16) as INTEGER
}

/// `LAPAddATQ`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LAPAddATQ(theATQEntry: ATQEntryPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAPAddATQ")] fn LAPAddATQ(theATQEntry: ATQEntryPtr) -> u32; }
    let __r = LAPAddATQ(theATQEntry);
    __r as OSErr
}
/// `LAPAddATQ`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn LAPAddATQ(theATQEntry: ATQEntryPtr) -> OSErr {
    extern "C" { fn __mtb_LAPAddATQ(_a0: u32) -> u32; }
    let __r = __mtb_LAPAddATQ(theATQEntry as usize as u32);
    (__r as u16) as OSErr
}

/// `LAPRmvATQ`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LAPRmvATQ(theATQEntry: ATQEntryPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LAPRmvATQ")] fn LAPRmvATQ(theATQEntry: ATQEntryPtr) -> u32; }
    let __r = LAPRmvATQ(theATQEntry);
    __r as OSErr
}
/// `LAPRmvATQ`, from the SDK's `AppleTalk`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn LAPRmvATQ(theATQEntry: ATQEntryPtr) -> OSErr {
    extern "C" { fn __mtb_LAPRmvATQ(_a0: u32) -> u32; }
    let __r = __mtb_LAPRmvATQ(theATQEntry as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATEvent`, from the SDK's `AppleTalk`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATEvent")] pub fn ATEvent(event: i32, infoPtr: Ptr);
}

/// `ATPreFlightEvent`, from the SDK's `AppleTalk`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ATPreFlightEvent(event: i32, cancel: i32, infoPtr: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATPreFlightEvent")] fn ATPreFlightEvent(event: i32, cancel: i32, infoPtr: Ptr) -> u32; }
    let __r = ATPreFlightEvent(event, cancel, infoPtr);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NumToString`, from the SDK's `BinaryDecimal`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NumToString")] pub fn NumToString(l: LONGINT, s: StringPtr);
}
/// `NumToString`, from the SDK's `BinaryDecimal`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NumToString(l: LONGINT, s: StringPtr) {
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0000, 0xA9EE",
        inout("a0") s as usize as u32 => _,
        lateout("a1") _,
        inout("d0") l as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StringToNum`, from the SDK's `BinaryDecimal`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StringToNum")] pub fn StringToNum(s: ConstStringPtr, lp: *mut LONGINT);
}
/// `StringToNum`, from the SDK's `BinaryDecimal`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StringToNum(s: ConstStringPtr, lp: *mut LONGINT) {
    let __o_lp: u32;
    ::core::arch::asm!(
        ".short 0x3F3C, 0x0001, 0xA9EE",
        inout("a0") s as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __o_lp,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !lp.is_null() { *(lp as *mut u32) = __o_lp as u32; }
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMCloneProfileRef`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMCloneProfileRef")] pub fn CMCloneProfileRef(prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMCloseProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMCloseProfile")] pub fn CMCloseProfile(prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertFixedXYZToXYZ`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertFixedXYZToXYZ")] pub fn CMConvertFixedXYZToXYZ(src: *const CMFixedXYZColor, dst: *mut CMXYZColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertHLSToRGB`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertHLSToRGB")] pub fn CMConvertHLSToRGB(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertHSVToRGB`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertHSVToRGB")] pub fn CMConvertHSVToRGB(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertLabToXYZ`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertLabToXYZ")] pub fn CMConvertLabToXYZ(src: *const CMColor, white: *const CMXYZColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertLuvToXYZ`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertLuvToXYZ")] pub fn CMConvertLuvToXYZ(src: *const CMColor, white: *const CMXYZColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertRGBToGray`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertRGBToGray")] pub fn CMConvertRGBToGray(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertRGBToHLS`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertRGBToHLS")] pub fn CMConvertRGBToHLS(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertRGBToHSV`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertRGBToHSV")] pub fn CMConvertRGBToHSV(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertXYZToFixedXYZ`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertXYZToFixedXYZ")] pub fn CMConvertXYZToFixedXYZ(src: *const CMXYZColor, dst: *mut CMFixedXYZColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertXYZToLab`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertXYZToLab")] pub fn CMConvertXYZToLab(src: *const CMColor, white: *const CMXYZColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertXYZToLuv`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertXYZToLuv")] pub fn CMConvertXYZToLuv(src: *const CMColor, white: *const CMXYZColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertXYZToYxy`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertXYZToYxy")] pub fn CMConvertXYZToYxy(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMConvertYxyToXYZ`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMConvertYxyToXYZ")] pub fn CMConvertYxyToXYZ(src: *const CMColor, dst: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMCopyProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMCopyProfile")] pub fn CMCopyProfile(targetProf: *mut CMProfileRef, targetLocation: *const CMProfileLocation, prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMCountProfileElements`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMCountProfileElements")] pub fn CMCountProfileElements(prof: CMProfileRef, elementCount: *mut u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMDisposeProfileSearch`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMDisposeProfileSearch")] pub fn CMDisposeProfileSearch(search: CMProfileSearchRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMEnableMatchingComment`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMEnableMatchingComment")] pub fn CMEnableMatchingComment(enableIt: Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMEndMatching`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMEndMatching")] pub fn CMEndMatching(myRef: CMMatchRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMFlattenProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMFlattenProfile")] pub fn CMFlattenProfile(prof: CMProfileRef, flags: u32, proc: CMFlattenUPP, refCon: *mut c_void, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetCWInfo`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetCWInfo")] pub fn CMGetCWInfo(cw: CMWorldRef, info: *mut CMCWInfoRecord) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetColorSyncFolderSpec`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetColorSyncFolderSpec")] pub fn CMGetColorSyncFolderSpec(vRefNum: INTEGER, createFolder: Boolean, foundVRefNum: *mut INTEGER, foundDirID: *mut i32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetDefaultProfileBySpace`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetDefaultProfileBySpace")] pub fn CMGetDefaultProfileBySpace(dataColorSpace: OSType, prof: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetIndNamedColorValue`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetIndNamedColorValue")] pub fn CMGetIndNamedColorValue(prof: CMProfileRef, index: u32, deviceColor: *mut CMColor, PCSColor: *mut CMColor) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetIndProfileElement`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetIndProfileElement")] pub fn CMGetIndProfileElement(prof: CMProfileRef, index: u32, elementSize: *mut u32, elementData: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetIndProfileElementInfo`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetIndProfileElementInfo")] pub fn CMGetIndProfileElementInfo(prof: CMProfileRef, index: u32, tag: *mut OSType, elementSize: *mut u32, refs: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetNamedColorIndex`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetNamedColorIndex")] pub fn CMGetNamedColorIndex(prof: CMProfileRef, name: StringPtr, index: *mut u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetNamedColorInfo`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetNamedColorInfo")] pub fn CMGetNamedColorInfo(prof: CMProfileRef, deviceChannels: *mut u32, deviceColorSpace: *mut OSType, PCSColorSpace: *mut OSType, count: *mut u32, prefix: StringPtr, suffix: StringPtr) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetNamedColorName`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetNamedColorName")] pub fn CMGetNamedColorName(prof: CMProfileRef, index: u32, name: StringPtr) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetNamedColorValue`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetNamedColorValue")] pub fn CMGetNamedColorValue(prof: CMProfileRef, name: StringPtr, deviceColor: *mut CMColor, PCSColor: *mut CMColor) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetPS2ColorRendering`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetPS2ColorRendering")] pub fn CMGetPS2ColorRendering(srcProf: CMProfileRef, dstProf: CMProfileRef, flags: u32, proc: CMFlattenUPP, refCon: *mut c_void, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetPS2ColorRenderingIntent`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetPS2ColorRenderingIntent")] pub fn CMGetPS2ColorRenderingIntent(srcProf: CMProfileRef, flags: u32, proc: CMFlattenUPP, refCon: *mut c_void, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetPS2ColorRenderingVMSize`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetPS2ColorRenderingVMSize")] pub fn CMGetPS2ColorRenderingVMSize(srcProf: CMProfileRef, dstProf: CMProfileRef, vmSize: *mut u32, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetPS2ColorSpace`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetPS2ColorSpace")] pub fn CMGetPS2ColorSpace(srcProf: CMProfileRef, flags: u32, proc: CMFlattenUPP, refCon: *mut c_void, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetPartialProfileElement`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetPartialProfileElement")] pub fn CMGetPartialProfileElement(prof: CMProfileRef, tag: OSType, offset: u32, byteCount: *mut u32, elementData: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetPreferredCMM`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetPreferredCMM")] pub fn CMGetPreferredCMM(cmmType: *mut OSType, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetProfileByAVID`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProfileByAVID")] pub fn CMGetProfileByAVID(theAVID: AVIDType, prof: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetProfileElement`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProfileElement")] pub fn CMGetProfileElement(prof: CMProfileRef, tag: OSType, elementSize: *mut u32, elementData: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetProfileHeader`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProfileHeader")] pub fn CMGetProfileHeader(prof: CMProfileRef, header: *mut CMAppleProfileHeader) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetProfileLocation`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProfileLocation")] pub fn CMGetProfileLocation(prof: CMProfileRef, theProfile: *mut CMProfileLocation) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetProfileRefCount`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProfileRefCount")] pub fn CMGetProfileRefCount(prof: CMProfileRef, count: *mut i32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetScriptProfileDescription`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetScriptProfileDescription")] pub fn CMGetScriptProfileDescription(prof: CMProfileRef, name: *mut Byte, code: *mut ScriptCode) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetSystemProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetSystemProfile")] pub fn CMGetSystemProfile(prof: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMIterateColorSyncFolder`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMIterateColorSyncFolder")] pub fn CMIterateColorSyncFolder(proc: CMProfileIterateUPP, seed: *mut u32, count: *mut u32, refCon: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMNewProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMNewProfile")] pub fn CMNewProfile(prof: *mut CMProfileRef, theProfile: *const CMProfileLocation) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMNewProfileSearch`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMNewProfileSearch")] pub fn CMNewProfileSearch(searchSpec: *mut CMSearchRecord, refCon: *mut c_void, count: *mut u32, searchResult: *mut CMProfileSearchRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMOpenProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMOpenProfile")] pub fn CMOpenProfile(prof: *mut CMProfileRef, theProfile: *const CMProfileLocation) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMProfileElementExists`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMProfileElementExists")] pub fn CMProfileElementExists(prof: CMProfileRef, tag: OSType, found: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMProfileIdentifierFolderSearch`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMProfileIdentifierFolderSearch")] pub fn CMProfileIdentifierFolderSearch(ident: CMProfileIdentifierPtr, matchedCount: *mut u32, searchResult: *mut CMProfileSearchRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMProfileIdentifierListSearch`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMProfileIdentifierListSearch")] pub fn CMProfileIdentifierListSearch(ident: CMProfileIdentifierPtr, profileList: *mut CMProfileRef, listSize: u32, matchedCount: *mut u32, matchedList: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMProfileModified`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMProfileModified")] pub fn CMProfileModified(prof: CMProfileRef, modified: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMRemoveProfileElement`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMRemoveProfileElement")] pub fn CMRemoveProfileElement(prof: CMProfileRef, tag: OSType) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSearchGetIndProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSearchGetIndProfile")] pub fn CMSearchGetIndProfile(search: CMProfileSearchRef, index: u32, prof: *mut CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSearchGetIndProfileFileSpec`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSearchGetIndProfileFileSpec")] pub fn CMSearchGetIndProfileFileSpec(search: CMProfileSearchRef, index: u32, profileFile: *mut FSSpec) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetDefaultProfileBySpace`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetDefaultProfileBySpace")] pub fn CMSetDefaultProfileBySpace(dataColorSpace: OSType, prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetPartialProfileElement`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetPartialProfileElement")] pub fn CMSetPartialProfileElement(prof: CMProfileRef, tag: OSType, offset: u32, byteCount: u32, elementData: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetProfileByAVID`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetProfileByAVID")] pub fn CMSetProfileByAVID(theAVID: AVIDType, prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetProfileElement`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetProfileElement")] pub fn CMSetProfileElement(prof: CMProfileRef, tag: OSType, elementSize: u32, elementData: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetProfileElementReference`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetProfileElementReference")] pub fn CMSetProfileElementReference(prof: CMProfileRef, elementTag: OSType, referenceTag: OSType) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetProfileElementSize`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetProfileElementSize")] pub fn CMSetProfileElementSize(prof: CMProfileRef, tag: OSType, elementSize: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetProfileHeader`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetProfileHeader")] pub fn CMSetProfileHeader(prof: CMProfileRef, header: *const CMAppleProfileHeader) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetSystemProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetSystemProfile")] pub fn CMSetSystemProfile(profileFileSpec: *const FSSpec) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMUnflattenProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMUnflattenProfile")] pub fn CMUnflattenProfile(resultFileSpec: *mut FSSpec, proc: CMFlattenUPP, refCon: *mut c_void, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMUpdateProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMUpdateProfile")] pub fn CMUpdateProfile(prof: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMUpdateProfileSearch`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMUpdateProfileSearch")] pub fn CMUpdateProfileSearch(search: CMProfileSearchRef, refCon: *mut c_void, count: *mut u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMValidateProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMValidateProfile")] pub fn CMValidateProfile(prof: CMProfileRef, valid: *mut Boolean, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWCheckBitmap`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWCheckBitmap")] pub fn CWCheckBitmap(cw: CMWorldRef, bitMap: *const CMBitmap, progressProc: CMBitmapCallBackUPP, refCon: *mut c_void, resultBitMap: *mut CMBitmap) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWCheckColors`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWCheckColors")] pub fn CWCheckColors(cw: CMWorldRef, myColors: *mut CMColor, count: u32, result: *mut i32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWCheckPixMap`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWCheckPixMap")] pub fn CWCheckPixMap(cw: CMWorldRef, myPixMap: *mut PixMap, progressProc: CMBitmapCallBackUPP, refCon: *mut c_void, resultBitMap: *mut BitMap) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWConcatColorWorld`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWConcatColorWorld")] pub fn CWConcatColorWorld(cw: *mut CMWorldRef, profileSet: *mut CMConcatProfileSet) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWDisposeColorWorld`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWDisposeColorWorld")] pub fn CWDisposeColorWorld(cw: CMWorldRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWMatchBitmap`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWMatchBitmap")] pub fn CWMatchBitmap(cw: CMWorldRef, bitMap: *mut CMBitmap, progressProc: CMBitmapCallBackUPP, refCon: *mut c_void, matchedBitMap: *mut CMBitmap) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWMatchColors`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWMatchColors")] pub fn CWMatchColors(cw: CMWorldRef, myColors: *mut CMColor, count: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWMatchPixMap`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWMatchPixMap")] pub fn CWMatchPixMap(cw: CMWorldRef, myPixMap: *mut PixMap, progressProc: CMBitmapCallBackUPP, refCon: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CWNewLinkProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CWNewLinkProfile")] pub fn CWNewLinkProfile(prof: *mut CMProfileRef, targetLocation: *const CMProfileLocation, profileSet: *mut CMConcatProfileSet) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCMBeginMatching`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCMBeginMatching")] pub fn NCMBeginMatching(src: CMProfileRef, dst: CMProfileRef, myRef: *mut CMMatchRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCMDrawMatchedPicture`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCMDrawMatchedPicture")] pub fn NCMDrawMatchedPicture(myPicture: PicHandle, dst: CMProfileRef, myRect: *mut Rect);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCMGetProfileLocation`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCMGetProfileLocation")] pub fn NCMGetProfileLocation(prof: CMProfileRef, profLoc: *mut CMProfileLocation, locationSize: *mut u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCMUseProfileComment`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCMUseProfileComment")] pub fn NCMUseProfileComment(prof: CMProfileRef, flags: u32) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCWNewColorWorld`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCWNewColorWorld")] pub fn NCWNewColorWorld(cw: *mut CMWorldRef, src: CMProfileRef, dst: CMProfileRef) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetProfileDescriptions`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetProfileDescriptions")] pub fn CMGetProfileDescriptions(prof: CMProfileRef, aName: *mut c_char, aCount: *mut UInt32, mName: *mut Byte, mCode: *mut ScriptCode, uName: *mut UniChar, uCount: *mut UniCharCount) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMSetProfileDescriptions`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMSetProfileDescriptions")] pub fn CMSetProfileDescriptions(prof: CMProfileRef, aName: *const c_char, aCount: UInt32, mName: ConstStr255Param, mCode: ScriptCode, uName: *const UniChar, uCount: UniCharCount) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCWConcatColorWorld`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCWConcatColorWorld")] pub fn NCWConcatColorWorld(cw: *mut CMWorldRef, profileSet: *mut NCMConcatProfileSet, proc: CMConcatCallBackUPP, refCon: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCWNewLinkProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCWNewLinkProfile")] pub fn NCWNewLinkProfile(prof: *mut CMProfileRef, targetLocation: *const CMProfileLocation, profileSet: *mut NCMConcatProfileSet, proc: CMConcatCallBackUPP, refCon: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NCMUnflattenProfile`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NCMUnflattenProfile")] pub fn NCMUnflattenProfile(targetLocation: *mut CMProfileLocation, proc: CMFlattenUPP, refCon: *mut c_void, preferredCMMnotfound: *mut Boolean) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMIterateCMMInfo`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMIterateCMMInfo")] pub fn CMIterateCMMInfo(proc: CMMIterateUPP, count: *mut UInt32, refCon: *mut c_void) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMValidImage`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMValidImage")] pub fn CMValidImage(spec: *const FSSpec) -> CMError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CMGetImageSpace`, from the SDK's `CMApplication`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CMGetImageSpace")] pub fn CMGetImageSpace(spec: *const FSSpec, space: *mut OSType) -> CMError;
}
