/// `DMGetGDeviceByDisplayID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetGDeviceByDisplayID(displayID: DisplayIDType, displayDevice: *mut GDHandle, failToMain: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0520, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayID as u32,
        a1 = in(reg) displayDevice as usize as u32,
        a2 = in(reg_data) failToMain as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetDisplayComponent`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSetDisplayComponent(theDevice: GDHandle, displayComponent: Component) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSetDisplayComponent")] fn DMSetDisplayComponent(theDevice: GDHandle, displayComponent: Component) -> u32; }
    let __r = DMSetDisplayComponent(theDevice, displayComponent);
    __r as OSErr
}
/// `DMSetDisplayComponent`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetDisplayComponent(theDevice: GDHandle, displayComponent: Component) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0421, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDevice as usize as u32,
        a1 = in(reg) displayComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDisplayComponent`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDisplayComponent(theDevice: GDHandle, displayComponent: *mut Component) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDisplayComponent")] fn DMGetDisplayComponent(theDevice: GDHandle, displayComponent: *mut Component) -> u32; }
    let __r = DMGetDisplayComponent(theDevice, displayComponent);
    __r as OSErr
}
/// `DMGetDisplayComponent`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDisplayComponent(theDevice: GDHandle, displayComponent: *mut Component) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0422, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDevice as usize as u32,
        a1 = in(reg) displayComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewDisplay(newDevice: *mut GDHandle, driverRefNum: INTEGER, mode: u32, reserved: u32, displayID: DisplayIDType, displayComponent: Component, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewDisplay")] fn DMNewDisplay(newDevice: *mut GDHandle, driverRefNum: INTEGER, mode: u32, reserved: u32, displayID: DisplayIDType, displayComponent: Component, displayState: Handle) -> u32; }
    let __r = DMNewDisplay(newDevice, driverRefNum, mode, reserved, displayID, displayComponent, displayState);
    __r as OSErr
}
/// `DMNewDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewDisplay(newDevice: *mut GDHandle, driverRefNum: INTEGER, mode: u32, reserved: u32, displayID: DisplayIDType, displayComponent: Component, displayState: Handle) -> OSErr {
    let __a: [u32; 7] = [newDevice as usize as u32, driverRefNum as i32 as u32, mode as u32, reserved as u32, displayID as u32, displayComponent as usize as u32, displayState as usize as u32];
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
        ".short 0x303C, 0x0D23, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMDisposeDisplay`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMDisposeDisplay(disposeDevice: GDHandle, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMDisposeDisplay")] fn DMDisposeDisplay(disposeDevice: GDHandle, displayState: Handle) -> u32; }
    let __r = DMDisposeDisplay(disposeDevice, displayState);
    __r as OSErr
}
/// `DMDisposeDisplay`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMDisposeDisplay(disposeDevice: GDHandle, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0424, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) disposeDevice as usize as u32,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMResolveDisplayComponents`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMResolveDisplayComponents() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMResolveDisplayComponents")] fn DMResolveDisplayComponents() -> u32; }
    let __r = DMResolveDisplayComponents();
    __r as OSErr
}
/// `DMResolveDisplayComponents`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMResolveDisplayComponents() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x7025, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetGDeviceTablecloth`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetGDeviceTablecloth(displayDevice: GDHandle, useTablecloth: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0404, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayDevice as usize as u32,
        a1 = in(reg) useTablecloth as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetNextAnimateTime`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetNextAnimateTime(nextAnimateTime: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020F, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) nextAnimateTime as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetComponentAnimateTicks`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetComponentAnimateTicks(animationComponent: ComponentInstance, animationTicks: *mut UInt32, nextAnimateTick: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x060D, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) animationComponent as usize as u32,
        a1 = in(reg) animationTicks as usize as u32,
        a2 = in(reg) nextAnimateTick as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetComponentAnimateTicks`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetComponentAnimateTicks(animationComponent: ComponentInstance, animationTicks: UInt32, nextAnimateTick: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x060E, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) animationComponent as usize as u32,
        a1 = in(reg) animationTicks as u32,
        a2 = in(reg) nextAnimateTick as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetGDeviceTablecloth`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetGDeviceTablecloth(displayDevice: GDHandle, tableclothInstance: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0405, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayDevice as usize as u32,
        a1 = in(reg) tableclothInstance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMRegisterExtendedNotifyProc`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMRegisterExtendedNotifyProc(notifyProc: DMExtendedNotificationUPP, notifyUserData: *mut c_void, nofificationFlags: u16, whichPSN: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMRegisterExtendedNotifyProc")] fn DMRegisterExtendedNotifyProc(notifyProc: DMExtendedNotificationUPP, notifyUserData: *mut c_void, nofificationFlags: u16, whichPSN: *mut ProcessSerialNumber) -> u32; }
    let __r = DMRegisterExtendedNotifyProc(notifyProc, notifyUserData, nofificationFlags, whichPSN);
    __r as OSErr
}
/// `DMRegisterExtendedNotifyProc`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMRegisterExtendedNotifyProc(notifyProc: DMExtendedNotificationUPP, notifyUserData: *mut c_void, nofificationFlags: u16, whichPSN: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x07EF, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) notifyProc as usize as u32,
        a1 = in(reg) notifyUserData as usize as u32,
        a2 = in(reg) nofificationFlags as u16,
        a3 = in(reg) whichPSN as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMRemoveExtendedNotifyProc`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMRemoveExtendedNotifyProc(notifyProc: DMExtendedNotificationUPP, notifyUserData: *mut c_void, whichPSN: *mut ProcessSerialNumber, removeFlags: u16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMRemoveExtendedNotifyProc")] fn DMRemoveExtendedNotifyProc(notifyProc: DMExtendedNotificationUPP, notifyUserData: *mut c_void, whichPSN: *mut ProcessSerialNumber, removeFlags: u16) -> u32; }
    let __r = DMRemoveExtendedNotifyProc(notifyProc, notifyUserData, whichPSN, removeFlags);
    __r as OSErr
}
/// `DMRemoveExtendedNotifyProc`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMRemoveExtendedNotifyProc(notifyProc: DMExtendedNotificationUPP, notifyUserData: *mut c_void, whichPSN: *mut ProcessSerialNumber, removeFlags: u16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0726, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) notifyProc as usize as u32,
        a1 = in(reg) notifyUserData as usize as u32,
        a2 = in(reg) whichPSN as usize as u32,
        a3 = in(reg) removeFlags as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVPanelList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVPanelList(displayID: DisplayIDType, panelType: ResType, minimumFidelity: DMFidelityType, panelListFlags: u32, reserved: u32, thePanelCount: *mut ItemCount, thePanelList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVPanelList")] fn DMNewAVPanelList(displayID: DisplayIDType, panelType: ResType, minimumFidelity: DMFidelityType, panelListFlags: u32, reserved: u32, thePanelCount: *mut ItemCount, thePanelList: *mut DMListType) -> u32; }
    let __r = DMNewAVPanelList(displayID, panelType, minimumFidelity, panelListFlags, reserved, thePanelCount, thePanelList);
    __r as OSErr
}
/// `DMNewAVPanelList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVPanelList(displayID: DisplayIDType, panelType: ResType, minimumFidelity: DMFidelityType, panelListFlags: u32, reserved: u32, thePanelCount: *mut ItemCount, thePanelList: *mut DMListType) -> OSErr {
    let __a: [u32; 7] = [displayID as u32, panelType as u32, minimumFidelity as u32, panelListFlags as u32, reserved as u32, thePanelCount as usize as u32, thePanelList as usize as u32];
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
        ".short 0x303C, 0x0C27, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVEngineList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVEngineList(displayID: DisplayIDType, engineType: ResType, minimumFidelity: DMFidelityType, engineListFlags: u32, reserved: u32, engineCount: *mut ItemCount, engineList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVEngineList")] fn DMNewAVEngineList(displayID: DisplayIDType, engineType: ResType, minimumFidelity: DMFidelityType, engineListFlags: u32, reserved: u32, engineCount: *mut ItemCount, engineList: *mut DMListType) -> u32; }
    let __r = DMNewAVEngineList(displayID, engineType, minimumFidelity, engineListFlags, reserved, engineCount, engineList);
    __r as OSErr
}
/// `DMNewAVEngineList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVEngineList(displayID: DisplayIDType, engineType: ResType, minimumFidelity: DMFidelityType, engineListFlags: u32, reserved: u32, engineCount: *mut ItemCount, engineList: *mut DMListType) -> OSErr {
    let __a: [u32; 7] = [displayID as u32, engineType as u32, minimumFidelity as u32, engineListFlags as u32, reserved as u32, engineCount as usize as u32, engineList as usize as u32];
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
        ".short 0x303C, 0x0C28, 0xABEB",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVDeviceList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVDeviceList(deviceType: ResType, deviceListFlags: u32, reserved: u32, deviceCount: *mut ItemCount, deviceList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVDeviceList")] fn DMNewAVDeviceList(deviceType: ResType, deviceListFlags: u32, reserved: u32, deviceCount: *mut ItemCount, deviceList: *mut DMListType) -> u32; }
    let __r = DMNewAVDeviceList(deviceType, deviceListFlags, reserved, deviceCount, deviceList);
    __r as OSErr
}
/// `DMNewAVDeviceList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVDeviceList(deviceType: ResType, deviceListFlags: u32, reserved: u32, deviceCount: *mut ItemCount, deviceList: *mut DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A29, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) deviceType as u32,
        a1 = in(reg) deviceListFlags as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) deviceCount as usize as u32,
        a4 = in(reg) deviceList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVPortListByPortType`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVPortListByPortType(subType: ResType, portListFlags: u32, reserved: u32, devicePortCount: *mut ItemCount, theDevicePortList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVPortListByPortType")] fn DMNewAVPortListByPortType(subType: ResType, portListFlags: u32, reserved: u32, devicePortCount: *mut ItemCount, theDevicePortList: *mut DMListType) -> u32; }
    let __r = DMNewAVPortListByPortType(subType, portListFlags, reserved, devicePortCount, theDevicePortList);
    __r as OSErr
}
/// `DMNewAVPortListByPortType`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVPortListByPortType(subType: ResType, portListFlags: u32, reserved: u32, devicePortCount: *mut ItemCount, theDevicePortList: *mut DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A2A, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) subType as u32,
        a1 = in(reg) portListFlags as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) devicePortCount as usize as u32,
        a4 = in(reg) theDevicePortList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVPortListByDeviceAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVPortListByDeviceAVID(theID: AVIDType, minimumFidelity: DMFidelityType, portListFlags: u32, reserved: u32, devicePortCount: *mut ItemCount, theDevicePortList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVPortListByDeviceAVID")] fn DMNewAVPortListByDeviceAVID(theID: AVIDType, minimumFidelity: DMFidelityType, portListFlags: u32, reserved: u32, devicePortCount: *mut ItemCount, theDevicePortList: *mut DMListType) -> u32; }
    let __r = DMNewAVPortListByDeviceAVID(theID, minimumFidelity, portListFlags, reserved, devicePortCount, theDevicePortList);
    __r as OSErr
}
/// `DMNewAVPortListByDeviceAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVPortListByDeviceAVID(theID: AVIDType, minimumFidelity: DMFidelityType, portListFlags: u32, reserved: u32, devicePortCount: *mut ItemCount, theDevicePortList: *mut DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0C34, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theID as u32,
        a1 = in(reg) minimumFidelity as u32,
        a2 = in(reg) portListFlags as u32,
        a3 = in(reg) reserved as u32,
        a4 = in(reg) devicePortCount as usize as u32,
        a5 = in(reg) theDevicePortList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewDisplayModeList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewDisplayModeList(displayID: DisplayIDType, modeListFlags: u32, reserved: u32, thePanelCount: *mut ItemCount, thePanelList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewDisplayModeList")] fn DMNewDisplayModeList(displayID: DisplayIDType, modeListFlags: u32, reserved: u32, thePanelCount: *mut ItemCount, thePanelList: *mut DMListType) -> u32; }
    let __r = DMNewDisplayModeList(displayID, modeListFlags, reserved, thePanelCount, thePanelList);
    __r as OSErr
}
/// `DMNewDisplayModeList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewDisplayModeList(displayID: DisplayIDType, modeListFlags: u32, reserved: u32, thePanelCount: *mut ItemCount, thePanelList: *mut DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A36, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayID as u32,
        a1 = in(reg) modeListFlags as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) thePanelCount as usize as u32,
        a4 = in(reg) thePanelList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMDisposeList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMDisposeList(panelList: DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMDisposeList")] fn DMDisposeList(panelList: DMListType) -> u32; }
    let __r = DMDisposeList(panelList);
    __r as OSErr
}
/// `DMDisposeList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMDisposeList(panelList: DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x022C, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) panelList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetNameByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetNameByAVID(theID: AVIDType, nameFlags: u32, name: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetNameByAVID")] fn DMGetNameByAVID(theID: AVIDType, nameFlags: u32, name: *mut Byte) -> u32; }
    let __r = DMGetNameByAVID(theID, nameFlags, name);
    __r as OSErr
}
/// `DMGetNameByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetNameByAVID(theID: AVIDType, nameFlags: u32, name: *mut Byte) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x062D, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theID as u32,
        a1 = in(reg) nameFlags as u32,
        a2 = in(reg) name as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVIDByPortComponent`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVIDByPortComponent(thePortComponent: Component, portKind: ResType, reserved: u32, newID: *mut AVIDType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVIDByPortComponent")] fn DMNewAVIDByPortComponent(thePortComponent: Component, portKind: ResType, reserved: u32, newID: *mut AVIDType) -> u32; }
    let __r = DMNewAVIDByPortComponent(thePortComponent, portKind, reserved, newID);
    __r as OSErr
}
/// `DMNewAVIDByPortComponent`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVIDByPortComponent(thePortComponent: Component, portKind: ResType, reserved: u32, newID: *mut AVIDType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x082E, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thePortComponent as usize as u32,
        a1 = in(reg) portKind as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) newID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewAVIDByDeviceComponent`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewAVIDByDeviceComponent(theDeviceComponent: Component, portKind: ResType, reserved: u32, newID: *mut DisplayIDType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewAVIDByDeviceComponent")] fn DMNewAVIDByDeviceComponent(theDeviceComponent: Component, portKind: ResType, reserved: u32, newID: *mut DisplayIDType) -> u32; }
    let __r = DMNewAVIDByDeviceComponent(theDeviceComponent, portKind, reserved, newID);
    __r as OSErr
}
/// `DMNewAVIDByDeviceComponent`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewAVIDByDeviceComponent(theDeviceComponent: Component, portKind: ResType, reserved: u32, newID: *mut DisplayIDType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0833, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDeviceComponent as usize as u32,
        a1 = in(reg) portKind as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) newID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetPortComponentByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetPortComponentByAVID(thePortID: DisplayIDType, thePortComponent: *mut Component, theDesciption: *mut ComponentDescription, thePortKind: *mut ResType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetPortComponentByAVID")] fn DMGetPortComponentByAVID(thePortID: DisplayIDType, thePortComponent: *mut Component, theDesciption: *mut ComponentDescription, thePortKind: *mut ResType) -> u32; }
    let __r = DMGetPortComponentByAVID(thePortID, thePortComponent, theDesciption, thePortKind);
    __r as OSErr
}
/// `DMGetPortComponentByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetPortComponentByAVID(thePortID: DisplayIDType, thePortComponent: *mut Component, theDesciption: *mut ComponentDescription, thePortKind: *mut ResType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x082F, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) thePortID as u32,
        a1 = in(reg) thePortComponent as usize as u32,
        a2 = in(reg) theDesciption as usize as u32,
        a3 = in(reg) thePortKind as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDeviceComponentByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDeviceComponentByAVID(theDeviceID: AVIDType, theDeviceComponent: *mut Component, theDesciption: *mut ComponentDescription, theDeviceKind: *mut ResType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDeviceComponentByAVID")] fn DMGetDeviceComponentByAVID(theDeviceID: AVIDType, theDeviceComponent: *mut Component, theDesciption: *mut ComponentDescription, theDeviceKind: *mut ResType) -> u32; }
    let __r = DMGetDeviceComponentByAVID(theDeviceID, theDeviceComponent, theDesciption, theDeviceKind);
    __r as OSErr
}
/// `DMGetDeviceComponentByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDeviceComponentByAVID(theDeviceID: AVIDType, theDeviceComponent: *mut Component, theDesciption: *mut ComponentDescription, theDeviceKind: *mut ResType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0835, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDeviceID as u32,
        a1 = in(reg) theDeviceComponent as usize as u32,
        a2 = in(reg) theDesciption as usize as u32,
        a3 = in(reg) theDeviceKind as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSendDependentNotification`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSendDependentNotification(notifyType: ResType, notifyClass: ResType, displayID: AVIDType, notifyComponent: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSendDependentNotification")] fn DMSendDependentNotification(notifyType: ResType, notifyClass: ResType, displayID: AVIDType, notifyComponent: ComponentInstance) -> u32; }
    let __r = DMSendDependentNotification(notifyType, notifyClass, displayID, notifyComponent);
    __r as OSErr
}
/// `DMSendDependentNotification`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSendDependentNotification(notifyType: ResType, notifyClass: ResType, displayID: AVIDType, notifyComponent: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0830, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) notifyType as u32,
        a1 = in(reg) notifyClass as u32,
        a2 = in(reg) displayID as u32,
        a3 = in(reg) notifyComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMDisposeAVComponent`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMDisposeAVComponent(theAVComponent: Component) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMDisposeAVComponent")] fn DMDisposeAVComponent(theAVComponent: Component) -> u32; }
    let __r = DMDisposeAVComponent(theAVComponent);
    __r as OSErr
}
/// `DMDisposeAVComponent`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMDisposeAVComponent(theAVComponent: Component) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0231, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theAVComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSaveScreenPrefs`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSaveScreenPrefs(reserved1: u32, saveFlags: u32, reserved2: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSaveScreenPrefs")] fn DMSaveScreenPrefs(reserved1: u32, saveFlags: u32, reserved2: u32) -> u32; }
    let __r = DMSaveScreenPrefs(reserved1, saveFlags, reserved2);
    __r as OSErr
}
/// `DMSaveScreenPrefs`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSaveScreenPrefs(reserved1: u32, saveFlags: u32, reserved2: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0632, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) reserved1 as u32,
        a1 = in(reg) saveFlags as u32,
        a2 = in(reg) reserved2 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDeviceAVIDByPortAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDeviceAVIDByPortAVID(portAVID: AVIDType, deviceAVID: *mut AVIDType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDeviceAVIDByPortAVID")] fn DMGetDeviceAVIDByPortAVID(portAVID: AVIDType, deviceAVID: *mut AVIDType) -> u32; }
    let __r = DMGetDeviceAVIDByPortAVID(portAVID, deviceAVID);
    __r as OSErr
}
/// `DMGetDeviceAVIDByPortAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDeviceAVIDByPortAVID(portAVID: AVIDType, deviceAVID: *mut AVIDType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x043B, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) portAVID as u32,
        a1 = in(reg) deviceAVID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetEnableByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetEnableByAVID(theAVID: AVIDType, isAVIDEnabledNow: *mut Boolean, canChangeEnableNow: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetEnableByAVID")] fn DMGetEnableByAVID(theAVID: AVIDType, isAVIDEnabledNow: *mut Boolean, canChangeEnableNow: *mut Boolean) -> u32; }
    let __r = DMGetEnableByAVID(theAVID, isAVIDEnabledNow, canChangeEnableNow);
    __r as OSErr
}
/// `DMGetEnableByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetEnableByAVID(theAVID: AVIDType, isAVIDEnabledNow: *mut Boolean, canChangeEnableNow: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x063C, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theAVID as u32,
        a1 = in(reg) isAVIDEnabledNow as usize as u32,
        a2 = in(reg) canChangeEnableNow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetEnableByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSetEnableByAVID(theAVID: AVIDType, doEnable: Boolean, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSetEnableByAVID")] fn DMSetEnableByAVID(theAVID: AVIDType, doEnable: Boolean, displayState: Handle) -> u32; }
    let __r = DMSetEnableByAVID(theAVID, doEnable, displayState);
    __r as OSErr
}
/// `DMSetEnableByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetEnableByAVID(theAVID: AVIDType, doEnable: Boolean, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x053D, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theAVID as u32,
        a1 = in(reg_data) doEnable as u8,
        a2 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMConfirmConfiguration`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMConfirmConfiguration(filterProc: DMModalFilterUPP, confirmFlags: UInt32, reserved: UInt32, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMConfirmConfiguration")] fn DMConfirmConfiguration(filterProc: DMModalFilterUPP, confirmFlags: UInt32, reserved: UInt32, displayState: Handle) -> u32; }
    let __r = DMConfirmConfiguration(filterProc, confirmFlags, reserved, displayState);
    __r as OSErr
}
/// `DMConfirmConfiguration`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMConfirmConfiguration(filterProc: DMModalFilterUPP, confirmFlags: UInt32, reserved: UInt32, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x083F, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) filterProc as usize as u32,
        a1 = in(reg) confirmFlags as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetAVPowerState`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetAVPowerState(theID: AVIDType, getPowerState: AVPowerStatePtr, reserved1: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetAVPowerState")] fn DMGetAVPowerState(theID: AVIDType, getPowerState: AVPowerStatePtr, reserved1: UInt32) -> u32; }
    let __r = DMGetAVPowerState(theID, getPowerState, reserved1);
    __r as OSErr
}
/// `DMGetAVPowerState`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetAVPowerState(theID: AVIDType, getPowerState: AVPowerStatePtr, reserved1: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0839, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theID as u32,
        a1 = in(reg) getPowerState as usize as u32,
        a2 = in(reg) reserved1 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetDisplayMode`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetDisplayMode(theDevice: GDHandle, switchInfo: VDSwitchInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetDisplayMode")] fn DMGetDisplayMode(theDevice: GDHandle, switchInfo: VDSwitchInfoPtr) -> u32; }
    let __r = DMGetDisplayMode(theDevice, switchInfo);
    __r as OSErr
}
/// `DMGetDisplayMode`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetDisplayMode(theDevice: GDHandle, switchInfo: VDSwitchInfoPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x043E, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDevice as usize as u32,
        a1 = in(reg) switchInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetGraphicInfoByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetGraphicInfoByAVID(theID: AVIDType, theAVPcit: *mut PicHandle, theAVIconSuite: *mut Handle, theAVLocation: *mut AVLocationRec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetGraphicInfoByAVID")] fn DMGetGraphicInfoByAVID(theID: AVIDType, theAVPcit: *mut PicHandle, theAVIconSuite: *mut Handle, theAVLocation: *mut AVLocationRec) -> u32; }
    let __r = DMGetGraphicInfoByAVID(theID, theAVPcit, theAVIconSuite, theAVLocation);
    __r as OSErr
}
/// `DMGetGraphicInfoByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetGraphicInfoByAVID(theID: AVIDType, theAVPcit: *mut PicHandle, theAVIconSuite: *mut Handle, theAVLocation: *mut AVLocationRec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0838, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theID as u32,
        a1 = in(reg) theAVPcit as usize as u32,
        a2 = in(reg) theAVIconSuite as usize as u32,
        a3 = in(reg) theAVLocation as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetIndexedComponentFromList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetIndexedComponentFromList(panelList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMComponentListIteratorUPP, userData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetIndexedComponentFromList")] fn DMGetIndexedComponentFromList(panelList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMComponentListIteratorUPP, userData: *mut c_void) -> u32; }
    let __r = DMGetIndexedComponentFromList(panelList, itemIndex, reserved, listIterator, userData);
    __r as OSErr
}
/// `DMGetIndexedComponentFromList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetIndexedComponentFromList(panelList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMComponentListIteratorUPP, userData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A2B, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) panelList as usize as u32,
        a1 = in(reg) itemIndex as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) listIterator as usize as u32,
        a4 = in(reg) userData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetIndexedDisplayModeFromList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetIndexedDisplayModeFromList(panelList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMDisplayModeListIteratorUPP, userData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetIndexedDisplayModeFromList")] fn DMGetIndexedDisplayModeFromList(panelList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMDisplayModeListIteratorUPP, userData: *mut c_void) -> u32; }
    let __r = DMGetIndexedDisplayModeFromList(panelList, itemIndex, reserved, listIterator, userData);
    __r as OSErr
}
/// `DMGetIndexedDisplayModeFromList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetIndexedDisplayModeFromList(panelList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMDisplayModeListIteratorUPP, userData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A37, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) panelList as usize as u32,
        a1 = in(reg) itemIndex as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) listIterator as usize as u32,
        a4 = in(reg) userData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetAVPowerState`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSetAVPowerState(theID: AVIDType, setPowerState: AVPowerStatePtr, powerFlags: UInt32, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSetAVPowerState")] fn DMSetAVPowerState(theID: AVIDType, setPowerState: AVPowerStatePtr, powerFlags: UInt32, displayState: Handle) -> u32; }
    let __r = DMSetAVPowerState(theID, setPowerState, powerFlags, displayState);
    __r as OSErr
}
/// `DMSetAVPowerState`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetAVPowerState(theID: AVIDType, setPowerState: AVPowerStatePtr, powerFlags: UInt32, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x083A, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theID as u32,
        a1 = in(reg) setPowerState as usize as u32,
        a2 = in(reg) powerFlags as u32,
        a3 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetGammaByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetGammaByAVID(gammaAVID: AVIDType, getGammaFlags: UInt32, theGamma: *mut GammaTblHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetGammaByAVID")] fn DMGetGammaByAVID(gammaAVID: AVIDType, getGammaFlags: UInt32, theGamma: *mut GammaTblHandle) -> u32; }
    let __r = DMGetGammaByAVID(gammaAVID, getGammaFlags, theGamma);
    __r as OSErr
}
/// `DMGetGammaByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetGammaByAVID(gammaAVID: AVIDType, getGammaFlags: UInt32, theGamma: *mut GammaTblHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x06D0, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gammaAVID as u32,
        a1 = in(reg) getGammaFlags as u32,
        a2 = in(reg) theGamma as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetIndexedDisplayFromList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetIndexedDisplayFromList(theDisplayList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMDisplayListIteratorUPP, userData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetIndexedDisplayFromList")] fn DMGetIndexedDisplayFromList(theDisplayList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMDisplayListIteratorUPP, userData: *mut c_void) -> u32; }
    let __r = DMGetIndexedDisplayFromList(theDisplayList, itemIndex, reserved, listIterator, userData);
    __r as OSErr
}
/// `DMGetIndexedDisplayFromList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetIndexedDisplayFromList(theDisplayList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMDisplayListIteratorUPP, userData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0AD5, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDisplayList as usize as u32,
        a1 = in(reg) itemIndex as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) listIterator as usize as u32,
        a4 = in(reg) userData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetIndexedProfileFromList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetIndexedProfileFromList(profileList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMProfileListIteratorUPP, userData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetIndexedProfileFromList")] fn DMGetIndexedProfileFromList(profileList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMProfileListIteratorUPP, userData: *mut c_void) -> u32; }
    let __r = DMGetIndexedProfileFromList(profileList, itemIndex, reserved, listIterator, userData);
    __r as OSErr
}
/// `DMGetIndexedProfileFromList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetIndexedProfileFromList(profileList: DMListType, itemIndex: DMListIndexType, reserved: UInt32, listIterator: DMProfileListIteratorUPP, userData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0ADB, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) profileList as usize as u32,
        a1 = in(reg) itemIndex as u32,
        a2 = in(reg) reserved as u32,
        a3 = in(reg) listIterator as usize as u32,
        a4 = in(reg) userData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMGetMakeAndModelByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMGetMakeAndModelByAVID(theAVID: AVIDType, theMakeAndModel: DMMakeAndModelPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMGetMakeAndModelByAVID")] fn DMGetMakeAndModelByAVID(theAVID: AVIDType, theMakeAndModel: DMMakeAndModelPtr) -> u32; }
    let __r = DMGetMakeAndModelByAVID(theAVID, theMakeAndModel);
    __r as OSErr
}
/// `DMGetMakeAndModelByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMGetMakeAndModelByAVID(theAVID: AVIDType, theMakeAndModel: DMMakeAndModelPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x04D7, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theAVID as u32,
        a1 = in(reg) theMakeAndModel as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewDisplayList`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewDisplayList(displayListIncludeFlags: UInt32, reserved1: UInt32, reserved2: UInt32, theCount: *mut DMListIndexType, theDisplayList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewDisplayList")] fn DMNewDisplayList(displayListIncludeFlags: UInt32, reserved1: UInt32, reserved2: UInt32, theCount: *mut DMListIndexType, theDisplayList: *mut DMListType) -> u32; }
    let __r = DMNewDisplayList(displayListIncludeFlags, reserved1, reserved2, theCount, theDisplayList);
    __r as OSErr
}
/// `DMNewDisplayList`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewDisplayList(displayListIncludeFlags: UInt32, reserved1: UInt32, reserved2: UInt32, theCount: *mut DMListIndexType, theDisplayList: *mut DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0AD6, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayListIncludeFlags as u32,
        a1 = in(reg) reserved1 as u32,
        a2 = in(reg) reserved2 as u32,
        a3 = in(reg) theCount as usize as u32,
        a4 = in(reg) theDisplayList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMNewProfileListByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMNewProfileListByAVID(theAVID: AVIDType, reserved: UInt32, profileCount: *mut DMListIndexType, profileList: *mut DMListType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMNewProfileListByAVID")] fn DMNewProfileListByAVID(theAVID: AVIDType, reserved: UInt32, profileCount: *mut DMListIndexType, profileList: *mut DMListType) -> u32; }
    let __r = DMNewProfileListByAVID(theAVID, reserved, profileCount, profileList);
    __r as OSErr
}
/// `DMNewProfileListByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMNewProfileListByAVID(theAVID: AVIDType, reserved: UInt32, profileCount: *mut DMListIndexType, profileList: *mut DMListType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x08DC, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theAVID as u32,
        a1 = in(reg) reserved as u32,
        a2 = in(reg) profileCount as usize as u32,
        a3 = in(reg) profileList as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMResumeConfigure`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMResumeConfigure(displayState: Handle, reserved1: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMResumeConfigure")] fn DMResumeConfigure(displayState: Handle, reserved1: UInt32) -> u32; }
    let __r = DMResumeConfigure(displayState, reserved1);
    __r as OSErr
}
/// `DMResumeConfigure`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMResumeConfigure(displayState: Handle, reserved1: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x04E8, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayState as usize as u32,
        a1 = in(reg) reserved1 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSetGammaByAVID`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSetGammaByAVID(gammaAVID: AVIDType, setGammaFlags: UInt32, theGamma: GammaTblHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSetGammaByAVID")] fn DMSetGammaByAVID(gammaAVID: AVIDType, setGammaFlags: UInt32, theGamma: GammaTblHandle) -> u32; }
    let __r = DMSetGammaByAVID(gammaAVID, setGammaFlags, theGamma);
    __r as OSErr
}
/// `DMSetGammaByAVID`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSetGammaByAVID(gammaAVID: AVIDType, setGammaFlags: UInt32, theGamma: GammaTblHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x06D1, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gammaAVID as u32,
        a1 = in(reg) setGammaFlags as u32,
        a2 = in(reg) theGamma as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMSuspendConfigure`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMSuspendConfigure(displayState: Handle, reserved1: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMSuspendConfigure")] fn DMSuspendConfigure(displayState: Handle, reserved1: UInt32) -> u32; }
    let __r = DMSuspendConfigure(displayState, reserved1);
    __r as OSErr
}
/// `DMSuspendConfigure`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMSuspendConfigure(displayState: Handle, reserved1: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x04E9, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg) displayState as usize as u32,
        a1 = in(reg) reserved1 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DMUseScreenPrefs`, from the SDK's `Displays`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DMUseScreenPrefs(usePrefs: Boolean, displayState: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DMUseScreenPrefs")] fn DMUseScreenPrefs(usePrefs: Boolean, displayState: Handle) -> u32; }
    let __r = DMUseScreenPrefs(usePrefs, displayState);
    __r as OSErr
}
/// `DMUseScreenPrefs`, from the SDK's `Displays`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DMUseScreenPrefs(usePrefs: Boolean, displayState: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x03EC, 0xABEB",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) usePrefs as u8,
        a1 = in(reg) displayState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InstallTrackingHandler`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallTrackingHandler(trackingHandler: DragTrackingHandlerUPP, theWindow: WindowRef, handlerRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallTrackingHandler")] fn InstallTrackingHandler(trackingHandler: DragTrackingHandlerUPP, theWindow: WindowRef, handlerRefCon: *mut c_void) -> u32; }
    let __r = InstallTrackingHandler(trackingHandler, theWindow, handlerRefCon);
    __r as OSErr
}
/// `InstallTrackingHandler`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InstallTrackingHandler(trackingHandler: DragTrackingHandlerUPP, theWindow: WindowRef, handlerRefCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7001, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) trackingHandler as usize as u32,
        a1 = in(reg) theWindow as usize as u32,
        a2 = in(reg) handlerRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InstallReceiveHandler`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallReceiveHandler(receiveHandler: DragReceiveHandlerUPP, theWindow: WindowRef, handlerRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallReceiveHandler")] fn InstallReceiveHandler(receiveHandler: DragReceiveHandlerUPP, theWindow: WindowRef, handlerRefCon: *mut c_void) -> u32; }
    let __r = InstallReceiveHandler(receiveHandler, theWindow, handlerRefCon);
    __r as OSErr
}
/// `InstallReceiveHandler`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InstallReceiveHandler(receiveHandler: DragReceiveHandlerUPP, theWindow: WindowRef, handlerRefCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7002, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) receiveHandler as usize as u32,
        a1 = in(reg) theWindow as usize as u32,
        a2 = in(reg) handlerRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveTrackingHandler`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveTrackingHandler(trackingHandler: DragTrackingHandlerUPP, theWindow: WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveTrackingHandler")] fn RemoveTrackingHandler(trackingHandler: DragTrackingHandlerUPP, theWindow: WindowRef) -> u32; }
    let __r = RemoveTrackingHandler(trackingHandler, theWindow);
    __r as OSErr
}
/// `RemoveTrackingHandler`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveTrackingHandler(trackingHandler: DragTrackingHandlerUPP, theWindow: WindowRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7003, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) trackingHandler as usize as u32,
        a1 = in(reg) theWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveReceiveHandler`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveReceiveHandler(receiveHandler: DragReceiveHandlerUPP, theWindow: WindowRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveReceiveHandler")] fn RemoveReceiveHandler(receiveHandler: DragReceiveHandlerUPP, theWindow: WindowRef) -> u32; }
    let __r = RemoveReceiveHandler(receiveHandler, theWindow);
    __r as OSErr
}
/// `RemoveReceiveHandler`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveReceiveHandler(receiveHandler: DragReceiveHandlerUPP, theWindow: WindowRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7004, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) receiveHandler as usize as u32,
        a1 = in(reg) theWindow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewDrag`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewDrag(theDrag: *mut DragRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewDrag")] fn NewDrag(theDrag: *mut DragRef) -> u32; }
    let __r = NewDrag(theDrag);
    __r as OSErr
}
/// `NewDrag`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewDrag(theDrag: *mut DragRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7005, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeDrag`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeDrag(theDrag: DragRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeDrag")] fn DisposeDrag(theDrag: DragRef) -> u32; }
    let __r = DisposeDrag(theDrag);
    __r as OSErr
}
/// `DisposeDrag`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeDrag(theDrag: DragRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7006, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddDragItemFlavor`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddDragItemFlavor(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *const c_void, dataSize: Size, theFlags: FlavorFlags) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddDragItemFlavor")] fn AddDragItemFlavor(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *const c_void, dataSize: Size, theFlags: FlavorFlags) -> u32; }
    let __r = AddDragItemFlavor(theDrag, theItemRef, theType, dataPtr, dataSize, theFlags);
    __r as OSErr
}
/// `AddDragItemFlavor`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddDragItemFlavor(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *const c_void, dataSize: Size, theFlags: FlavorFlags) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7007, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) theType as u32,
        a3 = in(reg) dataPtr as usize as u32,
        a4 = in(reg) dataSize as u32,
        a5 = in(reg) theFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragItemFlavorData`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragItemFlavorData(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *const c_void, dataSize: Size, dataOffset: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragItemFlavorData")] fn SetDragItemFlavorData(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *const c_void, dataSize: Size, dataOffset: UInt32) -> u32; }
    let __r = SetDragItemFlavorData(theDrag, theItemRef, theType, dataPtr, dataSize, dataOffset);
    __r as OSErr
}
/// `SetDragItemFlavorData`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragItemFlavorData(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *const c_void, dataSize: Size, dataOffset: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7009, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) theType as u32,
        a3 = in(reg) dataPtr as usize as u32,
        a4 = in(reg) dataSize as u32,
        a5 = in(reg) dataOffset as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragSendProc`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragSendProc(theDrag: DragRef, sendProc: DragSendDataUPP, dragSendRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragSendProc")] fn SetDragSendProc(theDrag: DragRef, sendProc: DragSendDataUPP, dragSendRefCon: *mut c_void) -> u32; }
    let __r = SetDragSendProc(theDrag, sendProc, dragSendRefCon);
    __r as OSErr
}
/// `SetDragSendProc`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragSendProc(theDrag: DragRef, sendProc: DragSendDataUPP, dragSendRefCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x700A, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) sendProc as usize as u32,
        a2 = in(reg) dragSendRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragInputProc`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragInputProc(theDrag: DragRef, inputProc: DragInputUPP, dragInputRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragInputProc")] fn SetDragInputProc(theDrag: DragRef, inputProc: DragInputUPP, dragInputRefCon: *mut c_void) -> u32; }
    let __r = SetDragInputProc(theDrag, inputProc, dragInputRefCon);
    __r as OSErr
}
/// `SetDragInputProc`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragInputProc(theDrag: DragRef, inputProc: DragInputUPP, dragInputRefCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x700B, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) inputProc as usize as u32,
        a2 = in(reg) dragInputRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragDrawingProc`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragDrawingProc(theDrag: DragRef, drawingProc: DragDrawingUPP, dragDrawingRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragDrawingProc")] fn SetDragDrawingProc(theDrag: DragRef, drawingProc: DragDrawingUPP, dragDrawingRefCon: *mut c_void) -> u32; }
    let __r = SetDragDrawingProc(theDrag, drawingProc, dragDrawingRefCon);
    __r as OSErr
}
/// `SetDragDrawingProc`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragDrawingProc(theDrag: DragRef, drawingProc: DragDrawingUPP, dragDrawingRefCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x700C, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) drawingProc as usize as u32,
        a2 = in(reg) dragDrawingRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `TrackDrag`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TrackDrag(theDrag: DragRef, theEvent: *const EventRecord, theRegion: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackDrag")] fn TrackDrag(theDrag: DragRef, theEvent: *const EventRecord, theRegion: RgnHandle) -> u32; }
    let __r = TrackDrag(theDrag, theEvent, theRegion);
    __r as OSErr
}
/// `TrackDrag`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TrackDrag(theDrag: DragRef, theEvent: *const EventRecord, theRegion: RgnHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x700D, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theEvent as usize as u32,
        a2 = in(reg) theRegion as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CountDragItems`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountDragItems(theDrag: DragRef, numItems: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountDragItems")] fn CountDragItems(theDrag: DragRef, numItems: *mut UInt16) -> u32; }
    let __r = CountDragItems(theDrag, numItems);
    __r as OSErr
}
/// `CountDragItems`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountDragItems(theDrag: DragRef, numItems: *mut UInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700E, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) numItems as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragItemReferenceNumber`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragItemReferenceNumber(theDrag: DragRef, index: UInt16, theItemRef: *mut DragItemRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragItemReferenceNumber")] fn GetDragItemReferenceNumber(theDrag: DragRef, index: UInt16, theItemRef: *mut DragItemRef) -> u32; }
    let __r = GetDragItemReferenceNumber(theDrag, index, theItemRef);
    __r as OSErr
}
/// `GetDragItemReferenceNumber`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragItemReferenceNumber(theDrag: DragRef, index: UInt16, theItemRef: *mut DragItemRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x700F, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) theItemRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CountDragItemFlavors`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountDragItemFlavors(theDrag: DragRef, theItemRef: DragItemRef, numFlavors: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountDragItemFlavors")] fn CountDragItemFlavors(theDrag: DragRef, theItemRef: DragItemRef, numFlavors: *mut UInt16) -> u32; }
    let __r = CountDragItemFlavors(theDrag, theItemRef, numFlavors);
    __r as OSErr
}
/// `CountDragItemFlavors`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountDragItemFlavors(theDrag: DragRef, theItemRef: DragItemRef, numFlavors: *mut UInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7010, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) numFlavors as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFlavorType`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFlavorType(theDrag: DragRef, theItemRef: DragItemRef, index: UInt16, theType: *mut FlavorType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFlavorType")] fn GetFlavorType(theDrag: DragRef, theItemRef: DragItemRef, index: UInt16, theType: *mut FlavorType) -> u32; }
    let __r = GetFlavorType(theDrag, theItemRef, index, theType);
    __r as OSErr
}
/// `GetFlavorType`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFlavorType(theDrag: DragRef, theItemRef: DragItemRef, index: UInt16, theType: *mut FlavorType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7011, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) index as u16,
        a3 = in(reg) theType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFlavorFlags`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFlavorFlags(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, theFlags: *mut FlavorFlags) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFlavorFlags")] fn GetFlavorFlags(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, theFlags: *mut FlavorFlags) -> u32; }
    let __r = GetFlavorFlags(theDrag, theItemRef, theType, theFlags);
    __r as OSErr
}
/// `GetFlavorFlags`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFlavorFlags(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, theFlags: *mut FlavorFlags) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7012, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) theType as u32,
        a3 = in(reg) theFlags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFlavorDataSize`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFlavorDataSize(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataSize: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFlavorDataSize")] fn GetFlavorDataSize(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataSize: *mut Size) -> u32; }
    let __r = GetFlavorDataSize(theDrag, theItemRef, theType, dataSize);
    __r as OSErr
}
/// `GetFlavorDataSize`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFlavorDataSize(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataSize: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7013, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) theType as u32,
        a3 = in(reg) dataSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFlavorData`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFlavorData(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *mut c_void, dataSize: *mut Size, dataOffset: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFlavorData")] fn GetFlavorData(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *mut c_void, dataSize: *mut Size, dataOffset: UInt32) -> u32; }
    let __r = GetFlavorData(theDrag, theItemRef, theType, dataPtr, dataSize, dataOffset);
    __r as OSErr
}
/// `GetFlavorData`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFlavorData(theDrag: DragRef, theItemRef: DragItemRef, theType: FlavorType, dataPtr: *mut c_void, dataSize: *mut Size, dataOffset: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7014, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) theType as u32,
        a3 = in(reg) dataPtr as usize as u32,
        a4 = in(reg) dataSize as usize as u32,
        a5 = in(reg) dataOffset as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragItemBounds`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragItemBounds(theDrag: DragRef, theItemRef: DragItemRef, itemBounds: *mut Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragItemBounds")] fn GetDragItemBounds(theDrag: DragRef, theItemRef: DragItemRef, itemBounds: *mut Rect) -> u32; }
    let __r = GetDragItemBounds(theDrag, theItemRef, itemBounds);
    __r as OSErr
}
/// `GetDragItemBounds`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragItemBounds(theDrag: DragRef, theItemRef: DragItemRef, itemBounds: *mut Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7015, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) itemBounds as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragItemBounds`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragItemBounds(theDrag: DragRef, theItemRef: DragItemRef, itemBounds: *const Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragItemBounds")] fn SetDragItemBounds(theDrag: DragRef, theItemRef: DragItemRef, itemBounds: *const Rect) -> u32; }
    let __r = SetDragItemBounds(theDrag, theItemRef, itemBounds);
    __r as OSErr
}
/// `SetDragItemBounds`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragItemBounds(theDrag: DragRef, theItemRef: DragItemRef, itemBounds: *const Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7016, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) theItemRef as u32,
        a2 = in(reg) itemBounds as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDropLocation`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDropLocation(theDrag: DragRef, dropLocation: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDropLocation")] fn GetDropLocation(theDrag: DragRef, dropLocation: *mut AEDesc) -> u32; }
    let __r = GetDropLocation(theDrag, dropLocation);
    __r as OSErr
}
/// `GetDropLocation`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDropLocation(theDrag: DragRef, dropLocation: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7017, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) dropLocation as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDropLocation`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDropLocation(theDrag: DragRef, dropLocation: *const AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDropLocation")] fn SetDropLocation(theDrag: DragRef, dropLocation: *const AEDesc) -> u32; }
    let __r = SetDropLocation(theDrag, dropLocation);
    __r as OSErr
}
/// `SetDropLocation`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDropLocation(theDrag: DragRef, dropLocation: *const AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7018, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) dropLocation as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragAttributes`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragAttributes(theDrag: DragRef, flags: *mut DragAttributes) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragAttributes")] fn GetDragAttributes(theDrag: DragRef, flags: *mut DragAttributes) -> u32; }
    let __r = GetDragAttributes(theDrag, flags);
    __r as OSErr
}
/// `GetDragAttributes`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragAttributes(theDrag: DragRef, flags: *mut DragAttributes) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7019, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) flags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragMouse`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragMouse(theDrag: DragRef, mouse: *mut Point, globalPinnedMouse: *mut Point) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragMouse")] fn GetDragMouse(theDrag: DragRef, mouse: *mut Point, globalPinnedMouse: *mut Point) -> u32; }
    let __r = GetDragMouse(theDrag, mouse, globalPinnedMouse);
    __r as OSErr
}
/// `GetDragMouse`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragMouse(theDrag: DragRef, mouse: *mut Point, globalPinnedMouse: *mut Point) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701A, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) mouse as usize as u32,
        a2 = in(reg) globalPinnedMouse as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragMouse`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragMouse(theDrag: DragRef, globalPinnedMouse: Point) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragMouse")] fn SetDragMouse(theDrag: DragRef, globalPinnedMouse: Point) -> u32; }
    let __r = SetDragMouse(theDrag, globalPinnedMouse);
    __r as OSErr
}
/// `SetDragMouse`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragMouse(theDrag: DragRef, globalPinnedMouse: Point) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701B, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) globalPinnedMouse as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragOrigin`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragOrigin(theDrag: DragRef, globalInitialMouse: *mut Point) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragOrigin")] fn GetDragOrigin(theDrag: DragRef, globalInitialMouse: *mut Point) -> u32; }
    let __r = GetDragOrigin(theDrag, globalInitialMouse);
    __r as OSErr
}
/// `GetDragOrigin`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragOrigin(theDrag: DragRef, globalInitialMouse: *mut Point) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701C, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) globalInitialMouse as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragModifiers`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragModifiers(theDrag: DragRef, modifiers: *mut INTEGER, mouseDownModifiers: *mut INTEGER, mouseUpModifiers: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragModifiers")] fn GetDragModifiers(theDrag: DragRef, modifiers: *mut INTEGER, mouseDownModifiers: *mut INTEGER, mouseUpModifiers: *mut INTEGER) -> u32; }
    let __r = GetDragModifiers(theDrag, modifiers, mouseDownModifiers, mouseUpModifiers);
    __r as OSErr
}
/// `GetDragModifiers`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragModifiers(theDrag: DragRef, modifiers: *mut INTEGER, mouseDownModifiers: *mut INTEGER, mouseUpModifiers: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x701D, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) modifiers as usize as u32,
        a2 = in(reg) mouseDownModifiers as usize as u32,
        a3 = in(reg) mouseUpModifiers as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ShowDragHilite`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ShowDragHilite(theDrag: DragRef, hiliteFrame: RgnHandle, inside: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowDragHilite")] fn ShowDragHilite(theDrag: DragRef, hiliteFrame: RgnHandle, inside: Boolean) -> u32; }
    let __r = ShowDragHilite(theDrag, hiliteFrame, inside);
    __r as OSErr
}
/// `ShowDragHilite`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowDragHilite(theDrag: DragRef, hiliteFrame: RgnHandle, inside: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x701E, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) hiliteFrame as usize as u32,
        a2 = in(reg_data) inside as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HideDragHilite`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HideDragHilite(theDrag: DragRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideDragHilite")] fn HideDragHilite(theDrag: DragRef) -> u32; }
    let __r = HideDragHilite(theDrag);
    __r as OSErr
}
/// `HideDragHilite`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HideDragHilite(theDrag: DragRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701F, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DragPreScroll`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DragPreScroll(theDrag: DragRef, dH: INTEGER, dV: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragPreScroll")] fn DragPreScroll(theDrag: DragRef, dH: INTEGER, dV: INTEGER) -> u32; }
    let __r = DragPreScroll(theDrag, dH, dV);
    __r as OSErr
}
/// `DragPreScroll`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragPreScroll(theDrag: DragRef, dH: INTEGER, dV: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x7020, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) dH as u16,
        a2 = in(reg) dV as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DragPostScroll`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DragPostScroll(theDrag: DragRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragPostScroll")] fn DragPostScroll(theDrag: DragRef) -> u32; }
    let __r = DragPostScroll(theDrag);
    __r as OSErr
}
/// `DragPostScroll`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragPostScroll(theDrag: DragRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7021, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UpdateDragHilite`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateDragHilite(theDrag: DragRef, updateRgn: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateDragHilite")] fn UpdateDragHilite(theDrag: DragRef, updateRgn: RgnHandle) -> u32; }
    let __r = UpdateDragHilite(theDrag, updateRgn);
    __r as OSErr
}
/// `UpdateDragHilite`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateDragHilite(theDrag: DragRef, updateRgn: RgnHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7022, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) updateRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `WaitMouseMoved`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WaitMouseMoved(initialMouse: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WaitMouseMoved")] fn WaitMouseMoved(initialMouse: Point) -> u32; }
    let __r = WaitMouseMoved(initialMouse);
    __r as Boolean
}
/// `WaitMouseMoved`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WaitMouseMoved(initialMouse: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7023, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) initialMouse as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `ZoomRects`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ZoomRects(fromRect: *const Rect, toRect: *const Rect, zoomSteps: INTEGER, acceleration: ZoomAcceleration) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ZoomRects")] fn ZoomRects(fromRect: *const Rect, toRect: *const Rect, zoomSteps: INTEGER, acceleration: ZoomAcceleration) -> u32; }
    let __r = ZoomRects(fromRect, toRect, zoomSteps, acceleration);
    __r as OSErr
}
/// `ZoomRects`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ZoomRects(fromRect: *const Rect, toRect: *const Rect, zoomSteps: INTEGER, acceleration: ZoomAcceleration) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x7024, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromRect as usize as u32,
        a1 = in(reg) toRect as usize as u32,
        a2 = in(reg) zoomSteps as u16,
        a3 = in(reg) acceleration as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ZoomRegion`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ZoomRegion(region: RgnHandle, zoomDistance: Point, zoomSteps: INTEGER, acceleration: ZoomAcceleration) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ZoomRegion")] fn ZoomRegion(region: RgnHandle, zoomDistance: Point, zoomSteps: INTEGER, acceleration: ZoomAcceleration) -> u32; }
    let __r = ZoomRegion(region, zoomDistance, zoomSteps, acceleration);
    __r as OSErr
}
/// `ZoomRegion`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ZoomRegion(region: RgnHandle, zoomDistance: Point, zoomSteps: INTEGER, acceleration: ZoomAcceleration) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x7025, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) region as usize as u32,
        a1 = in(reg) zoomDistance as u32,
        a2 = in(reg) zoomSteps as u16,
        a3 = in(reg) acceleration as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDragHiliteColor`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDragHiliteColor(window: WindowRef, color: *mut RGBColor) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDragHiliteColor")] fn GetDragHiliteColor(window: WindowRef, color: *mut RGBColor) -> u32; }
    let __r = GetDragHiliteColor(window, color);
    __r as OSErr
}
/// `GetDragHiliteColor`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDragHiliteColor(window: WindowRef, color: *mut RGBColor) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7026, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) window as usize as u32,
        a1 = in(reg) color as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDragImage`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDragImage(theDrag: DragRef, imagePixMap: PixMapHandle, imageRgn: RgnHandle, imageOffsetPt: Point, theImageFlags: DragImageFlags) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDragImage")] fn SetDragImage(theDrag: DragRef, imagePixMap: PixMapHandle, imageRgn: RgnHandle, imageOffsetPt: Point, theImageFlags: DragImageFlags) -> u32; }
    let __r = SetDragImage(theDrag, imagePixMap, imageRgn, imageOffsetPt, theImageFlags);
    __r as OSErr
}
/// `SetDragImage`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDragImage(theDrag: DragRef, imagePixMap: PixMapHandle, imageRgn: RgnHandle, imageOffsetPt: Point, theImageFlags: DragImageFlags) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7027, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) imagePixMap as usize as u32,
        a2 = in(reg) imageRgn as usize as u32,
        a3 = in(reg) imageOffsetPt as u32,
        a4 = in(reg) theImageFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ChangeDragBehaviors`, from the SDK's `DragMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ChangeDragBehaviors(theDrag: DragRef, inBehaviorsToSet: DragBehaviors, inBehaviorsToClear: DragBehaviors) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ChangeDragBehaviors")] fn ChangeDragBehaviors(theDrag: DragRef, inBehaviorsToSet: DragBehaviors, inBehaviorsToClear: DragBehaviors) -> u32; }
    let __r = ChangeDragBehaviors(theDrag, inBehaviorsToSet, inBehaviorsToClear);
    __r as OSErr
}
/// `ChangeDragBehaviors`, from the SDK's `DragMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ChangeDragBehaviors(theDrag: DragRef, inBehaviorsToSet: DragBehaviors, inBehaviorsToClear: DragBehaviors) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7028, 0xABED",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theDrag as usize as u32,
        a1 = in(reg) inBehaviorsToSet as u32,
        a2 = in(reg) inBehaviorsToClear as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BeginWindowProxyDrag`, from the SDK's `DragMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BeginWindowProxyDrag")] pub fn BeginWindowProxyDrag(window: WindowRef, outNewDrag: *mut DragReference, outDragOutlineRgn: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EndWindowProxyDrag`, from the SDK's `DragMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndWindowProxyDrag")] pub fn EndWindowProxyDrag(window: WindowRef, theDrag: DragReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TrackWindowProxyFromExistingDrag`, from the SDK's `DragMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackWindowProxyFromExistingDrag")] pub fn TrackWindowProxyFromExistingDrag(window: WindowRef, startPt: Point, drag: DragReference, inDragOutlineRgn: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpStartup`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpStartup")] pub fn DSpStartup() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpShutdown`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpShutdown")] pub fn DSpShutdown() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpFindBestContext`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpFindBestContext")] pub fn DSpFindBestContext(inDesiredAttributes: DSpContextAttributesPtr, outContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpGetFirstContext`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpGetFirstContext")] pub fn DSpGetFirstContext(displayID: DisplayIDType, outContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpGetNextContext`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpGetNextContext")] pub fn DSpGetNextContext(inCurrentContext: DSpContextReference, outContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetAttributes`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetAttributes")] pub fn DSpContext_GetAttributes(inContext: DSpContextReference, outAttributes: DSpContextAttributesPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpCanUserSelectContext`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpCanUserSelectContext")] pub fn DSpCanUserSelectContext(inDesiredAttributes: DSpContextAttributesPtr, outUserCanSelectContext: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpUserSelectContext`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpUserSelectContext")] pub fn DSpUserSelectContext(inDesiredAttributes: DSpContextAttributesPtr, inDialogDisplayLocation: DisplayIDType, inEventProc: DSpEventProcPtr, outContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_Restore`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_Restore")] pub fn DSpContext_Restore(inFlatContext: *mut c_void, outRestoredContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetFlattenedSize`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetFlattenedSize")] pub fn DSpContext_GetFlattenedSize(inContext: DSpContextReference, outFlatContextSize: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_Flatten`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_Flatten")] pub fn DSpContext_Flatten(inContext: DSpContextReference, outFlatContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetDisplayID`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetDisplayID")] pub fn DSpContext_GetDisplayID(inContext: DSpContextReference, outDisplayID: *mut DisplayIDType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_Reserve`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_Reserve")] pub fn DSpContext_Reserve(inContext: DSpContextReference, inDesiredAttributes: DSpContextAttributesPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_Release`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_Release")] pub fn DSpContext_Release(inContext: DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SetState`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SetState")] pub fn DSpContext_SetState(inContext: DSpContextReference, inState: DSpContextState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetState`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetState")] pub fn DSpContext_GetState(inContext: DSpContextReference, outState: *mut DSpContextState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpSetBlankingColor`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpSetBlankingColor")] pub fn DSpSetBlankingColor(inRGBColor: *const RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_FadeGamma`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_FadeGamma")] pub fn DSpContext_FadeGamma(inContext: DSpContextReference, inPercentOfOriginalIntensity: SInt32, inZeroIntensityColor: *mut RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_FadeGammaOut`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_FadeGammaOut")] pub fn DSpContext_FadeGammaOut(inContext: DSpContextReference, inZeroIntensityColor: *mut RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_FadeGammaIn`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_FadeGammaIn")] pub fn DSpContext_FadeGammaIn(inContext: DSpContextReference, inZeroIntensityColor: *mut RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetBackBuffer`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetBackBuffer")] pub fn DSpContext_GetBackBuffer(inContext: DSpContextReference, inBufferKind: DSpBufferKind, outBackBuffer: *mut CGrafPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_InvalBackBufferRect`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_InvalBackBufferRect")] pub fn DSpContext_InvalBackBufferRect(inContext: DSpContextReference, inRect: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SwapBuffers`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SwapBuffers")] pub fn DSpContext_SwapBuffers(inContext: DSpContextReference, inBusyProc: DSpCallbackProcPtr, inUserRefCon: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_IsBusy`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_IsBusy")] pub fn DSpContext_IsBusy(inContext: DSpContextReference, outBusyFlag: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SetDirtyRectGridSize`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SetDirtyRectGridSize")] pub fn DSpContext_SetDirtyRectGridSize(inContext: DSpContextReference, inCellPixelWidth: UInt32, inCellPixelHeight: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetDirtyRectGridSize`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetDirtyRectGridSize")] pub fn DSpContext_GetDirtyRectGridSize(inContext: DSpContextReference, outCellPixelWidth: *mut UInt32, outCellPixelHeight: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetDirtyRectGridUnits`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetDirtyRectGridUnits")] pub fn DSpContext_GetDirtyRectGridUnits(inContext: DSpContextReference, outCellPixelWidth: *mut UInt32, outCellPixelHeight: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SetMaxFrameRate`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SetMaxFrameRate")] pub fn DSpContext_SetMaxFrameRate(inContext: DSpContextReference, inMaxFPS: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetMaxFrameRate`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetMaxFrameRate")] pub fn DSpContext_GetMaxFrameRate(inContext: DSpContextReference, outMaxFPS: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetMonitorFrequency`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetMonitorFrequency")] pub fn DSpContext_GetMonitorFrequency(inContext: DSpContextReference, outFrequency: *mut Fixed) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpAltBuffer_New`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpAltBuffer_New")] pub fn DSpAltBuffer_New(inContext: DSpContextReference, inVRAMBuffer: Boolean, outAltBuffer: *mut DSpAltBufferReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpAltBuffer_Dispose`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpAltBuffer_Dispose")] pub fn DSpAltBuffer_Dispose(inAltBuffer: DSpAltBufferReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpAltBuffer_GetCGrafPtr`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpAltBuffer_GetCGrafPtr")] pub fn DSpAltBuffer_GetCGrafPtr(inAltBuffer: DSpAltBufferReference, inBufferKind: DSpBufferKind, outCGrafPtr: *mut CGrafPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SetUnderlayAltBuffer`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SetUnderlayAltBuffer")] pub fn DSpContext_SetUnderlayAltBuffer(inContext: DSpContextReference, inNewUnderlay: DSpAltBufferReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetUnderlayAltBuffer`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetUnderlayAltBuffer")] pub fn DSpContext_GetUnderlayAltBuffer(inContext: DSpContextReference, outUnderlay: *mut DSpAltBufferReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpAltBuffer_InvalRect`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpAltBuffer_InvalRect")] pub fn DSpAltBuffer_InvalRect(inAltBuffer: DSpAltBufferReference, inInvalidRect: *const Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpFindContextFromPoint`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpFindContextFromPoint")] pub fn DSpFindContextFromPoint(inGlobalPoint: Point, outContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpGetMouse`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpGetMouse")] pub fn DSpGetMouse(outGlobalPoint: *mut Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GlobalToLocal`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GlobalToLocal")] pub fn DSpContext_GlobalToLocal(inContext: DSpContextReference, ioPoint: *mut Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_LocalToGlobal`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_LocalToGlobal")] pub fn DSpContext_LocalToGlobal(inContext: DSpContextReference, ioPoint: *mut Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SetCLUTEntries`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SetCLUTEntries")] pub fn DSpContext_SetCLUTEntries(inContext: DSpContextReference, inEntries: *const ColorSpec, inStartingEntry: UInt16, inEntryCount: UInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetCLUTEntries`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetCLUTEntries")] pub fn DSpContext_GetCLUTEntries(inContext: DSpContextReference, outEntries: *mut ColorSpec, inStartingEntry: UInt16, inEntryCount: UInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpProcessEvent`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpProcessEvent")] pub fn DSpProcessEvent(inEvent: *mut EventRecord, outEventWasProcessed: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpSetDebugMode`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpSetDebugMode")] pub fn DSpSetDebugMode(inDebugMode: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_SetVBLProc`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_SetVBLProc")] pub fn DSpContext_SetVBLProc(inContext: DSpContextReference, inProcPtr: DSpCallbackProcPtr, inRefCon: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpBlit_Faster`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpBlit_Faster")] pub fn DSpBlit_Faster(inBlitInfo: DSpBlitInfoPtr, inAsyncFlag: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpBlit_Fastest`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpBlit_Fastest")] pub fn DSpBlit_Fastest(inBlitInfo: DSpBlitInfoPtr, inAsyncFlag: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_GetFrontBuffer`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_GetFrontBuffer")] pub fn DSpContext_GetFrontBuffer(inContext: DSpContextReference, outBackBuffer: *mut CGrafPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_Queue`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_Queue")] pub fn DSpContext_Queue(inParentContext: DSpContextReference, inChildContext: DSpContextReference, inDesiredAttributes: DSpContextAttributesPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpContext_Switch`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpContext_Switch")] pub fn DSpContext_Switch(inOldContext: DSpContextReference, inNewContext: DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpFindBestContextOnDisplayID`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpFindBestContextOnDisplayID")] pub fn DSpFindBestContextOnDisplayID(inDesiredAttributes: DSpContextAttributesPtr, outContext: *mut DSpContextReference, inDisplayID: DisplayIDType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpGetCurrentContext`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpGetCurrentContext")] pub fn DSpGetCurrentContext(inDisplayID: DisplayIDType, outContext: *mut DSpContextReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DSpGetVersion`, from the SDK's `DrawSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DSpGetVersion")] pub fn DSpGetVersion() -> NumVersion;
}

/// `DriverGestaltIsOn`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DriverGestaltIsOn(flags: DriverFlags) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DriverGestaltIsOn")] fn DriverGestaltIsOn(flags: DriverFlags) -> u32; }
    let __r = DriverGestaltIsOn(flags);
    __r as Boolean
}

/// `DriverGestaltOff`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DriverGestaltOff(refNum: DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DriverGestaltOff")] fn DriverGestaltOff(refNum: DriverRefNum) -> u32; }
    let __r = DriverGestaltOff(refNum);
    __r as OSErr
}

/// `DriverGestaltOn`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DriverGestaltOn(refNum: DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DriverGestaltOn")] fn DriverGestaltOn(refNum: DriverRefNum) -> u32; }
    let __r = DriverGestaltOn(refNum);
    __r as OSErr
}

/// `FindDriverCandidates`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindDriverCandidates(deviceID: RegEntryIDPtr, propBasedDriver: *mut Ptr, propBasedDriverSize: *mut RegPropertyValueSize, deviceName: StringPtr, propBasedDriverType: *mut DriverType, gotPropBasedDriver: *mut Boolean, fileBasedDrivers: FileBasedDriverRecordPtr, nFileBasedDrivers: *mut ItemCount) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindDriverCandidates")] fn FindDriverCandidates(deviceID: RegEntryIDPtr, propBasedDriver: *mut Ptr, propBasedDriverSize: *mut RegPropertyValueSize, deviceName: StringPtr, propBasedDriverType: *mut DriverType, gotPropBasedDriver: *mut Boolean, fileBasedDrivers: FileBasedDriverRecordPtr, nFileBasedDrivers: *mut ItemCount) -> u32; }
    let __r = FindDriverCandidates(deviceID, propBasedDriver, propBasedDriverSize, deviceName, propBasedDriverType, gotPropBasedDriver, fileBasedDrivers, nFileBasedDrivers);
    __r as OSErr
}

/// `FindDriversForDevice`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindDriversForDevice(device: RegEntryIDPtr, fragmentSpec: *mut FSSpec, fileDriverDesc: *mut DriverDescription, memAddr: *mut Ptr, length: *mut i32, fragName: StringPtr, memDriverDesc: *mut DriverDescription) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindDriversForDevice")] fn FindDriversForDevice(device: RegEntryIDPtr, fragmentSpec: *mut FSSpec, fileDriverDesc: *mut DriverDescription, memAddr: *mut Ptr, length: *mut i32, fragName: StringPtr, memDriverDesc: *mut DriverDescription) -> u32; }
    let __r = FindDriversForDevice(device, fragmentSpec, fileDriverDesc, memAddr, length, fragName, memDriverDesc);
    __r as OSErr
}

/// `HigherDriverVersion`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HigherDriverVersion(driverVersion1: *mut NumVersion, driverVersion2: *mut NumVersion) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HigherDriverVersion")] fn HigherDriverVersion(driverVersion1: *mut NumVersion, driverVersion2: *mut NumVersion) -> u32; }
    let __r = HigherDriverVersion(driverVersion1, driverVersion2);
    __r as INTEGER
}

/// `HighestUnitNumber`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HighestUnitNumber() -> UnitNumber {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HighestUnitNumber")] fn HighestUnitNumber() -> u32; }
    let __r = HighestUnitNumber();
    __r as UnitNumber
}

/// `InstallDriverForDevice`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallDriverForDevice(device: RegEntryIDPtr, beginningUnit: UnitNumber, endingUnit: UnitNumber, refNum: *mut DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallDriverForDevice")] fn InstallDriverForDevice(device: RegEntryIDPtr, beginningUnit: UnitNumber, endingUnit: UnitNumber, refNum: *mut DriverRefNum) -> u32; }
    let __r = InstallDriverForDevice(device, beginningUnit, endingUnit, refNum);
    __r as OSErr
}

/// `InstallDriverFromDisk`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallDriverFromDisk(theDriverName: Ptr, theDevice: RegEntryIDPtr, theBeginningUnit: UnitNumber, theEndingUnit: UnitNumber, theRefNum: *mut DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallDriverFromDisk")] fn InstallDriverFromDisk(theDriverName: Ptr, theDevice: RegEntryIDPtr, theBeginningUnit: UnitNumber, theEndingUnit: UnitNumber, theRefNum: *mut DriverRefNum) -> u32; }
    let __r = InstallDriverFromDisk(theDriverName, theDevice, theBeginningUnit, theEndingUnit, theRefNum);
    __r as OSErr
}

/// `InstallDriverFromFile`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallDriverFromFile(fragmentSpec: FSSpecPtr, device: RegEntryIDPtr, beginningUnit: UnitNumber, endingUnit: UnitNumber, refNum: *mut DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallDriverFromFile")] fn InstallDriverFromFile(fragmentSpec: FSSpecPtr, device: RegEntryIDPtr, beginningUnit: UnitNumber, endingUnit: UnitNumber, refNum: *mut DriverRefNum) -> u32; }
    let __r = InstallDriverFromFile(fragmentSpec, device, beginningUnit, endingUnit, refNum);
    __r as OSErr
}

/// `InstallDriverFromMemory`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InstallDriverFromMemory(memory: Ptr, length: i32, fragName: ConstStr63Param, device: RegEntryIDPtr, beginningUnit: UnitNumber, endingUnit: UnitNumber, refNum: *mut DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallDriverFromMemory")] fn InstallDriverFromMemory(memory: Ptr, length: i32, fragName: ConstStr63Param, device: RegEntryIDPtr, beginningUnit: UnitNumber, endingUnit: UnitNumber, refNum: *mut DriverRefNum) -> u32; }
    let __r = InstallDriverFromMemory(memory, length, fragName, device, beginningUnit, endingUnit, refNum);
    __r as OSErr
}

/// `LookupDrivers`, from the SDK's `DriverLoader`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LookupDrivers(beginningUnit: UnitNumber, endingUnit: UnitNumber, emptyUnits: Boolean, returnedRefNums: *mut ItemCount, refNums: *mut DriverRefNum) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LookupDrivers")] fn LookupDrivers(beginningUnit: UnitNumber, endingUnit: UnitNumber, emptyUnits: Boolean, returnedRefNums: *mut ItemCount, refNums: *mut DriverRefNum) -> u32; }
    let __r = LookupDrivers(beginningUnit, endingUnit, emptyUnits, returnedRefNums, refNums);
    __r as OSErr
}
