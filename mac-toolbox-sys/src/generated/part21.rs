#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIVersion`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIVersion")] pub fn MIDIVersion() -> NumVersion;
}
/// `MIDIVersion`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIVersion() -> NumVersion {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7004, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ::core::mem::transmute::<u32, NumVersion>(__r)
}

/// `MIDISignIn`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDISignIn(clientID: OSType, refCon: i32, icon: Handle, name: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISignIn")] fn MIDISignIn(clientID: OSType, refCon: i32, icon: Handle, name: ConstStr255Param) -> u32; }
    let __r = MIDISignIn(clientID, refCon, icon, name);
    __r as OSErr
}
/// `MIDISignIn`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISignIn(clientID: OSType, refCon: i32, icon: Handle, name: ConstStr255Param) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) refCon as u32,
        a2 = in(reg) icon as usize as u32,
        a3 = in(reg) name as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISignOut`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISignOut")] pub fn MIDISignOut(clientID: OSType);
}
/// `MIDISignOut`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISignOut(clientID: OSType) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0004, 0xA800",
        a0 = in(reg) clientID as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetClients`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetClients")] pub fn MIDIGetClients() -> MIDIIDListHdl;
}
/// `MIDIGetClients`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetClients() -> MIDIIDListHdl {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x203C, 0x000C, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MIDIIDListHdl
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetClientName`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetClientName")] pub fn MIDIGetClientName(clientID: OSType, name: *mut Byte);
}
/// `MIDIGetClientName`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetClientName(clientID: OSType, name: *mut Byte) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0010, 0x0004, 0xA800",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetClientName`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetClientName")] pub fn MIDISetClientName(clientID: OSType, name: ConstStr255Param);
}
/// `MIDISetClientName`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetClientName(clientID: OSType, name: ConstStr255Param) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0014, 0x0004, 0xA800",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetPorts`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetPorts")] pub fn MIDIGetPorts(clientID: OSType) -> MIDIIDListHdl;
}
/// `MIDIGetPorts`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetPorts(clientID: OSType) -> MIDIIDListHdl {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0018, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MIDIIDListHdl
}

/// `MIDIAddPort`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIAddPort(clientID: OSType, BufSize: INTEGER, refnum: *mut INTEGER, init: MIDIPortParamsPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIAddPort")] fn MIDIAddPort(clientID: OSType, BufSize: INTEGER, refnum: *mut INTEGER, init: MIDIPortParamsPtr) -> u32; }
    let __r = MIDIAddPort(clientID, BufSize, refnum, init);
    __r as OSErr
}
/// `MIDIAddPort`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIAddPort(clientID: OSType, BufSize: INTEGER, refnum: *mut INTEGER, init: MIDIPortParamsPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x001C, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) BufSize as u16,
        a2 = in(reg) refnum as usize as u32,
        a3 = in(reg) init as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetPortInfo`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetPortInfo")] pub fn MIDIGetPortInfo(clientID: OSType, portID: OSType) -> MIDIPortInfoHdl;
}
/// `MIDIGetPortInfo`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetPortInfo(clientID: OSType, portID: OSType) -> MIDIPortInfoHdl {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0020, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) portID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MIDIPortInfoHdl
}

/// `MIDIConnectData`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIConnectData(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIConnectData")] fn MIDIConnectData(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> u32; }
    let __r = MIDIConnectData(srcClID, srcPortID, dstClID, dstPortID);
    __r as OSErr
}
/// `MIDIConnectData`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIConnectData(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0024, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcClID as u32,
        a1 = in(reg) srcPortID as u32,
        a2 = in(reg) dstClID as u32,
        a3 = in(reg) dstPortID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MIDIUnConnectData`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIUnConnectData(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIUnConnectData")] fn MIDIUnConnectData(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> u32; }
    let __r = MIDIUnConnectData(srcClID, srcPortID, dstClID, dstPortID);
    __r as OSErr
}
/// `MIDIUnConnectData`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIUnConnectData(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0028, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcClID as u32,
        a1 = in(reg) srcPortID as u32,
        a2 = in(reg) dstClID as u32,
        a3 = in(reg) dstPortID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MIDIConnectTime`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIConnectTime(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIConnectTime")] fn MIDIConnectTime(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> u32; }
    let __r = MIDIConnectTime(srcClID, srcPortID, dstClID, dstPortID);
    __r as OSErr
}
/// `MIDIConnectTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIConnectTime(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x002C, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcClID as u32,
        a1 = in(reg) srcPortID as u32,
        a2 = in(reg) dstClID as u32,
        a3 = in(reg) dstPortID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MIDIUnConnectTime`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIUnConnectTime(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIUnConnectTime")] fn MIDIUnConnectTime(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> u32; }
    let __r = MIDIUnConnectTime(srcClID, srcPortID, dstClID, dstPortID);
    __r as OSErr
}
/// `MIDIUnConnectTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIUnConnectTime(srcClID: OSType, srcPortID: OSType, dstClID: OSType, dstPortID: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0030, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcClID as u32,
        a1 = in(reg) srcPortID as u32,
        a2 = in(reg) dstClID as u32,
        a3 = in(reg) dstPortID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIFlush`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIFlush")] pub fn MIDIFlush(refnum: INTEGER);
}
/// `MIDIFlush`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIFlush(refnum: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0034, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetReadHook`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetReadHook")] pub fn MIDIGetReadHook(refnum: INTEGER) -> ProcPtr;
}
/// `MIDIGetReadHook`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetReadHook(refnum: INTEGER) -> ProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0038, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ::core::mem::transmute::<u32, ProcPtr>(__r)
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetReadHook`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetReadHook")] pub fn MIDISetReadHook(refnum: INTEGER, hook: ProcPtr);
}
/// `MIDISetReadHook`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetReadHook(refnum: INTEGER, hook: ProcPtr) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x003C, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(hook),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetPortName`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetPortName")] pub fn MIDIGetPortName(clientID: OSType, portID: OSType, name: *mut Byte);
}
/// `MIDIGetPortName`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetPortName(clientID: OSType, portID: OSType, name: *mut Byte) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0040, 0x0004, 0xA800",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) portID as u32,
        a2 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetPortName`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetPortName")] pub fn MIDISetPortName(clientID: OSType, portID: OSType, name: ConstStr255Param);
}
/// `MIDISetPortName`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetPortName(clientID: OSType, portID: OSType, name: ConstStr255Param) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0044, 0x0004, 0xA800",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) portID as u32,
        a2 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIWakeUp`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIWakeUp")] pub fn MIDIWakeUp(refnum: INTEGER, time: i32, period: i32, timeProc: MIDITimeProcPtr);
}
/// `MIDIWakeUp`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIWakeUp(refnum: INTEGER, time: i32, period: i32, timeProc: MIDITimeProcPtr) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0048, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) time as u32,
        a2 = in(reg) period as u32,
        a3 = in(reg) ::core::mem::transmute::<MIDITimeProcPtr, u32>(timeProc),
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIRemovePort`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIRemovePort")] pub fn MIDIRemovePort(refnum: INTEGER);
}
/// `MIDIRemovePort`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIRemovePort(refnum: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x004C, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `MIDIGetSync`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIGetSync(refnum: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetSync")] fn MIDIGetSync(refnum: INTEGER) -> u32; }
    let __r = MIDIGetSync(refnum);
    __r as INTEGER
}
/// `MIDIGetSync`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetSync(refnum: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0050, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetSync`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetSync")] pub fn MIDISetSync(refnum: INTEGER, sync: INTEGER);
}
/// `MIDISetSync`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetSync(refnum: INTEGER, sync: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x203C, 0x0054, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) sync as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetCurTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetCurTime")] pub fn MIDIGetCurTime(refnum: INTEGER) -> i32;
}
/// `MIDIGetCurTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetCurTime(refnum: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0058, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetCurTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetCurTime")] pub fn MIDISetCurTime(refnum: INTEGER, time: i32);
}
/// `MIDISetCurTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetCurTime(refnum: INTEGER, time: i32) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x005C, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) time as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIStartTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIStartTime")] pub fn MIDIStartTime(refnum: INTEGER);
}
/// `MIDIStartTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIStartTime(refnum: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0060, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIStopTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIStopTime")] pub fn MIDIStopTime(refnum: INTEGER);
}
/// `MIDIStopTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIStopTime(refnum: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0064, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIPoll`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIPoll")] pub fn MIDIPoll(refnum: INTEGER, offsetTime: i32);
}
/// `MIDIPoll`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIPoll(refnum: INTEGER, offsetTime: i32) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0068, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) offsetTime as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `MIDIWritePacket`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIWritePacket(refnum: INTEGER, packet: MIDIPacketPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIWritePacket")] fn MIDIWritePacket(refnum: INTEGER, packet: MIDIPacketPtr) -> u32; }
    let __r = MIDIWritePacket(refnum, packet);
    __r as OSErr
}
/// `MIDIWritePacket`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIWritePacket(refnum: INTEGER, packet: MIDIPacketPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x006C, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) packet as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MIDIWorldChanged`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIWorldChanged(clientID: OSType) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIWorldChanged")] fn MIDIWorldChanged(clientID: OSType) -> u32; }
    let __r = MIDIWorldChanged(clientID);
    __r as Boolean
}
/// `MIDIWorldChanged`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIWorldChanged(clientID: OSType) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0070, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetOffsetTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetOffsetTime")] pub fn MIDIGetOffsetTime(refnum: INTEGER) -> i32;
}
/// `MIDIGetOffsetTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetOffsetTime(refnum: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0074, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetOffsetTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetOffsetTime")] pub fn MIDISetOffsetTime(refnum: INTEGER, offsetTime: i32);
}
/// `MIDISetOffsetTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetOffsetTime(refnum: INTEGER, offsetTime: i32) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0078, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) offsetTime as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIConvertTime`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIConvertTime")] pub fn MIDIConvertTime(srcFormat: INTEGER, dstFormat: INTEGER, time: i32) -> i32;
}
/// `MIDIConvertTime`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIConvertTime(srcFormat: INTEGER, dstFormat: INTEGER, time: i32) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x007C, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) srcFormat as u16,
        a1 = in(reg) dstFormat as u16,
        a2 = in(reg) time as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetRefCon`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetRefCon")] pub fn MIDIGetRefCon(refnum: INTEGER) -> i32;
}
/// `MIDIGetRefCon`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetRefCon(refnum: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0080, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetRefCon`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetRefCon")] pub fn MIDISetRefCon(refnum: INTEGER, refCon: i32);
}
/// `MIDISetRefCon`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetRefCon(refnum: INTEGER, refCon: i32) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0084, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) refCon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetClRefCon`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetClRefCon")] pub fn MIDIGetClRefCon(clientID: OSType) -> i32;
}
/// `MIDIGetClRefCon`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetClRefCon(clientID: OSType) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0088, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetClRefCon`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetClRefCon")] pub fn MIDISetClRefCon(clientID: OSType, refCon: i32);
}
/// `MIDISetClRefCon`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetClRefCon(clientID: OSType, refCon: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x008C, 0x0004, 0xA800",
        a0 = in(reg) clientID as u32,
        a1 = in(reg) refCon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `MIDIGetTCFormat`, from the SDK's `MIDI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MIDIGetTCFormat(refnum: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetTCFormat")] fn MIDIGetTCFormat(refnum: INTEGER) -> u32; }
    let __r = MIDIGetTCFormat(refnum);
    __r as INTEGER
}
/// `MIDIGetTCFormat`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetTCFormat(refnum: INTEGER) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0090, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetTCFormat`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetTCFormat")] pub fn MIDISetTCFormat(refnum: INTEGER, format: INTEGER);
}
/// `MIDISetTCFormat`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetTCFormat(refnum: INTEGER, format: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x203C, 0x0094, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) format as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDISetRunRate`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDISetRunRate")] pub fn MIDISetRunRate(refnum: INTEGER, rate: INTEGER, period: i32);
}
/// `MIDISetRunRate`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDISetRunRate(refnum: INTEGER, rate: INTEGER, period: i32) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0098, 0x0004, 0xA800",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) rate as u16,
        a2 = in(reg) period as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIGetClientIcon`, from the SDK's `MIDI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIGetClientIcon")] pub fn MIDIGetClientIcon(clientID: OSType) -> Handle;
}
/// `MIDIGetClientIcon`, from the SDK's `MIDI`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MIDIGetClientIcon(clientID: OSType) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x009C, 0x0004, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) clientID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleRefFromLangOrRegionCode`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleRefFromLangOrRegionCode")] pub fn LocaleRefFromLangOrRegionCode(lang: LangCode, region: RegionCode, locale: *mut LocaleRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleRefFromLocaleString`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleRefFromLocaleString")] pub fn LocaleRefFromLocaleString(localeString: *const c_char, locale: *mut LocaleRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleRefGetPartString`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleRefGetPartString")] pub fn LocaleRefGetPartString(locale: LocaleRef, partMask: LocalePartMask, maxStringLen: ByteCount, partString: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleStringToLangAndRegionCodes`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleStringToLangAndRegionCodes")] pub fn LocaleStringToLangAndRegionCodes(localeString: *const c_char, lang: *mut LangCode, region: *mut RegionCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleOperationCountLocales`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleOperationCountLocales")] pub fn LocaleOperationCountLocales(opClass: LocaleOperationClass, localeCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleOperationGetLocales`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleOperationGetLocales")] pub fn LocaleOperationGetLocales(opClass: LocaleOperationClass, maxLocaleCount: ItemCount, actualLocaleCount: *mut ItemCount, localeVariantList: *mut LocaleAndVariant) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleGetName`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleGetName")] pub fn LocaleGetName(locale: LocaleRef, opVariant: LocaleOperationVariant, nameMask: LocaleNameMask, displayLocale: LocaleRef, maxNameLen: UniCharCount, actualNameLen: *mut UniCharCount, displayName: *mut UniChar) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleCountNames`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleCountNames")] pub fn LocaleCountNames(locale: LocaleRef, opVariant: LocaleOperationVariant, nameMask: LocaleNameMask, nameCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleGetIndName`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleGetIndName")] pub fn LocaleGetIndName(locale: LocaleRef, opVariant: LocaleOperationVariant, nameMask: LocaleNameMask, nameIndex: ItemCount, maxNameLen: UniCharCount, actualNameLen: *mut UniCharCount, displayName: *mut UniChar, displayLocale: *mut LocaleRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleGetRegionLanguageName`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleGetRegionLanguageName")] pub fn LocaleGetRegionLanguageName(region: RegionCode, languageName: *mut Byte) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleOperationGetName`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleOperationGetName")] pub fn LocaleOperationGetName(opClass: LocaleOperationClass, displayLocale: LocaleRef, maxNameLen: UniCharCount, actualNameLen: *mut UniCharCount, displayName: *mut UniChar) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleOperationCountNames`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleOperationCountNames")] pub fn LocaleOperationCountNames(opClass: LocaleOperationClass, nameCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `LocaleOperationGetIndName`, from the SDK's `MacLocales`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LocaleOperationGetIndName")] pub fn LocaleOperationGetIndName(opClass: LocaleOperationClass, nameIndex: ItemCount, maxNameLen: UniCharCount, actualNameLen: *mut UniCharCount, displayName: *mut UniChar, displayLocale: *mut LocaleRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNActivate`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNActivate")] pub fn TXNActivate(iTXNObject: TXNObject, iTXNFrameID: TXNFrameID, iActiveState: TXNScrollBarState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNAdjustCursor`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNAdjustCursor")] pub fn TXNAdjustCursor(iTXNObject: TXNObject, ioCursorRgn: RgnHandle);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNAttachObjectToWindow`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNAttachObjectToWindow")] pub fn TXNAttachObjectToWindow(iTXNObject: TXNObject, iWindow: GWorldPtr, iIsActualWindow: Boolean) -> OSStatus;
}

/// `TXNCanRedo`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNCanRedo(iTXNObject: TXNObject, oActionKey: *mut TXNActionKey) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNCanRedo")] fn TXNCanRedo(iTXNObject: TXNObject, oActionKey: *mut TXNActionKey) -> u32; }
    let __r = TXNCanRedo(iTXNObject, oActionKey);
    __r as Boolean
}

/// `TXNCanUndo`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNCanUndo(iTXNObject: TXNObject, oActionKey: *mut TXNActionKey) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNCanUndo")] fn TXNCanUndo(iTXNObject: TXNObject, oActionKey: *mut TXNActionKey) -> u32; }
    let __r = TXNCanUndo(iTXNObject, oActionKey);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNClear`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNClear")] pub fn TXNClear(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNClick`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNClick")] pub fn TXNClick(iTXNObject: TXNObject, iEvent: *const EventRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNConvertFromPublicScrap`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNConvertFromPublicScrap")] pub fn TXNConvertFromPublicScrap() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNConvertToPublicScrap`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNConvertToPublicScrap")] pub fn TXNConvertToPublicScrap() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNCopy`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNCopy")] pub fn TXNCopy(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNCountRunsInRange`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNCountRunsInRange")] pub fn TXNCountRunsInRange(iTXNObject: TXNObject, iStartOffset: UInt32, iEndOffset: UInt32, oRunCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNCut`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNCut")] pub fn TXNCut(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNDataSize`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDataSize")] pub fn TXNDataSize(iTXNObject: TXNObject) -> ByteCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNDeleteObject`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDeleteObject")] pub fn TXNDeleteObject(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNDisposeFontMenuObject`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDisposeFontMenuObject")] pub fn TXNDisposeFontMenuObject(iTXNFontMenuObject: TXNFontMenuObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNDoFontMenuSelection`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDoFontMenuSelection")] pub fn TXNDoFontMenuSelection(iTXNObject: TXNObject, iTXNFontMenuObject: TXNFontMenuObject, iMenuID: SInt16, iMenuItem: SInt16) -> OSStatus;
}

/// `TXNDragReceiver`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNDragReceiver(iTXNObject: TXNObject, iTXNFrameID: TXNFrameID, iWindow: WindowPtr, iDragReference: DragReference, iDifferentObjectSameWindow: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDragReceiver")] fn TXNDragReceiver(iTXNObject: TXNObject, iTXNFrameID: TXNFrameID, iWindow: WindowPtr, iDragReference: DragReference, iDifferentObjectSameWindow: Boolean) -> u32; }
    let __r = TXNDragReceiver(iTXNObject, iTXNFrameID, iWindow, iDragReference, iDifferentObjectSameWindow);
    __r as OSErr
}

/// `TXNDragTracker`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNDragTracker(iTXNObject: TXNObject, iTXNFrameID: TXNFrameID, iMessage: DragTrackingMessage, iWindow: WindowPtr, iDragReference: DragReference, iDifferentObjectSameWindow: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDragTracker")] fn TXNDragTracker(iTXNObject: TXNObject, iTXNFrameID: TXNFrameID, iMessage: DragTrackingMessage, iWindow: WindowPtr, iDragReference: DragReference, iDifferentObjectSameWindow: Boolean) -> u32; }
    let __r = TXNDragTracker(iTXNObject, iTXNFrameID, iMessage, iWindow, iDragReference, iDifferentObjectSameWindow);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNDraw`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDraw")] pub fn TXNDraw(iTXNObject: TXNObject, iDrawPort: GWorldPtr);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNFocus`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNFocus")] pub fn TXNFocus(iTXNObject: TXNObject, iBecomingFocused: Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNForceUpdate`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNForceUpdate")] pub fn TXNForceUpdate(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetChangeCount`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetChangeCount")] pub fn TXNGetChangeCount(iTXNObject: TXNObject) -> ItemCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetContinuousTypeAttributes`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetContinuousTypeAttributes")] pub fn TXNGetContinuousTypeAttributes(iTxnObject: TXNObject, oContinuousFlags: *mut TXNContinuousFlags, ioCount: ItemCount, ioTypeAttributes: *mut TXNTypeAttributes) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetData`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetData")] pub fn TXNGetData(iTXNObject: TXNObject, iStartOffset: TXNOffset, iEndOffset: TXNOffset, oDataHandle: *mut Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetDataEncoded`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetDataEncoded")] pub fn TXNGetDataEncoded(iTXNObject: TXNObject, iStartOffset: TXNOffset, iEndOffset: TXNOffset, oDataHandle: *mut Handle, encoding: TXNDataType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetFontDefaults`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetFontDefaults")] pub fn TXNGetFontDefaults(iTXNObject: TXNObject, ioCount: *mut ItemCount, iFontDefaults: *mut TXNMacOSPreferredFontDescription) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetFontMenuHandle`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetFontMenuHandle")] pub fn TXNGetFontMenuHandle(iTXNFontMenuObject: TXNFontMenuObject, oFontMenuHandle: *mut MenuHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetIndexedRunInfoFromRange`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetIndexedRunInfoFromRange")] pub fn TXNGetIndexedRunInfoFromRange(iTXNObject: TXNObject, iIndex: ItemCount, iStartOffset: TXNOffset, iEndOffset: TXNOffset, oRunStartOffset: *mut TXNOffset, oRunEndOffset: *mut TXNOffset, oRunDataType: *mut TXNDataType, iTypeAttributeCount: ItemCount, ioTypeAttributes: *mut TXNTypeAttributes) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetSelection`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetSelection")] pub fn TXNGetSelection(iTXNObject: TXNObject, oStartOffset: *mut TXNOffset, oEndOffset: *mut TXNOffset);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetSleepTicks`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetSleepTicks")] pub fn TXNGetSleepTicks(iTXNObject: TXNObject) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetTXNObjectControls`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetTXNObjectControls")] pub fn TXNGetTXNObjectControls(iTXNObject: TXNObject, iControlCount: ItemCount, iControlTags: *mut TXNControlTag, oControlData: *mut TXNControlData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetViewRect`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetViewRect")] pub fn TXNGetViewRect(iTXNObject: TXNObject, oViewRect: *mut Rect);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGrowWindow`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGrowWindow")] pub fn TXNGrowWindow(iTXNObject: TXNObject, iEvent: *const EventRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNIdle`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNIdle")] pub fn TXNIdle(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNInitTextension`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNInitTextension")] pub fn TXNInitTextension(iDefaultFonts: *const TXNMacOSPreferredFontDescription, iCountDefaultFonts: ItemCount, iUsageFlags: TXNInitOptions) -> OSStatus;
}

/// `TXNIsObjectAttachedToWindow`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNIsObjectAttachedToWindow(iTXNObject: TXNObject) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNIsObjectAttachedToWindow")] fn TXNIsObjectAttachedToWindow(iTXNObject: TXNObject) -> u32; }
    let __r = TXNIsObjectAttachedToWindow(iTXNObject);
    __r as Boolean
}

/// `TXNIsScrapPastable`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNIsScrapPastable() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNIsScrapPastable")] fn TXNIsScrapPastable() -> u32; }
    let __r = TXNIsScrapPastable();
    __r as Boolean
}

/// `TXNIsSelectionEmpty`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNIsSelectionEmpty(iTXNObject: TXNObject) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNIsSelectionEmpty")] fn TXNIsSelectionEmpty(iTXNObject: TXNObject) -> u32; }
    let __r = TXNIsSelectionEmpty(iTXNObject);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNKeyDown`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNKeyDown")] pub fn TXNKeyDown(iTXNObject: TXNObject, iEvent: *const EventRecord);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNNewFontMenuObject`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNNewFontMenuObject")] pub fn TXNNewFontMenuObject(iFontMenuHandle: MenuHandle, iFontMenuID: SInt16, iStartHierMenuID: SInt16, oTXNFontMenuObject: *mut TXNFontMenuObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNNewObject`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNNewObject")] pub fn TXNNewObject(iFileSpec: *const FSSpec, iWindow: WindowPtr, iFrame: *mut Rect, iFrameOptions: TXNFrameOptions, iFrameType: TXNFrameType, iFileType: TXNFileType, iPermanentEncoding: TXNPermanentTextEncodingType, oTXNObject: *mut TXNObject, oTXNFrameID: *mut TXNFrameID, iRefCon: TXNObjectRefcon) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNPageSetup`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNPageSetup")] pub fn TXNPageSetup(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNPaste`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNPaste")] pub fn TXNPaste(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNPrepareFontMenu`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNPrepareFontMenu")] pub fn TXNPrepareFontMenu(iTXNObject: TXNObject, iTXNFontMenuObject: TXNFontMenuObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNPrint`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNPrint")] pub fn TXNPrint(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNRedo`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNRedo")] pub fn TXNRedo(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNResizeFrame`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNResizeFrame")] pub fn TXNResizeFrame(iTXNObject: TXNObject, iWidth: UInt32, iHeight: UInt32, iTXNFrameID: TXNFrameID);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNRevert`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNRevert")] pub fn TXNRevert(iTXNObject: TXNObject) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSave`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSave")] pub fn TXNSave(iTXNObject: TXNObject, iType: OSType, iResType: OSType, iPermanentEncoding: TXNPermanentTextEncodingType, iFileSpecification: *mut FSSpec, iDataReference: SInt16, iResourceReference: SInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSelectAll`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSelectAll")] pub fn TXNSelectAll(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetBackground`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetBackground")] pub fn TXNSetBackground(iTXNObject: TXNObject, iBackgroundInfo: *mut TXNBackground) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetData`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetData")] pub fn TXNSetData(iTXNObject: TXNObject, iDataType: TXNDataType, iDataPtr: *mut c_void, iDataSize: ByteCount, iStartOffset: TXNOffset, iEndOffset: TXNOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetDataFromFile`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetDataFromFile")] pub fn TXNSetDataFromFile(iTXNObject: TXNObject, iFileRefNum: SInt16, iFileType: OSType, iFileLength: ByteCount, iStartOffset: TXNOffset, iEndOffset: TXNOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetFontDefaults`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetFontDefaults")] pub fn TXNSetFontDefaults(iTXNObject: TXNObject, iCount: ItemCount, iFontDefaults: *mut TXNMacOSPreferredFontDescription) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetFrameBounds`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetFrameBounds")] pub fn TXNSetFrameBounds(iTXNObject: TXNObject, iTop: SInt32, iLeft: SInt32, iBottom: SInt32, iRight: SInt32, iTXNFrameID: TXNFrameID);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetSelection`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetSelection")] pub fn TXNSetSelection(iTXNObject: TXNObject, iStartOffset: TXNOffset, iEndOffset: TXNOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetTXNObjectControls`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetTXNObjectControls")] pub fn TXNSetTXNObjectControls(iTXNObject: TXNObject, iClearAll: Boolean, iControlCount: ItemCount, iControlTags: *mut TXNControlTag, iControlData: *mut TXNControlData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNSetTypeAttributes`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNSetTypeAttributes")] pub fn TXNSetTypeAttributes(iTXNObject: TXNObject, iAttrCount: ItemCount, iAttributes: *mut TXNTypeAttributes, iStartOffset: TXNOffset, iEndOffset: TXNOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNShowSelection`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNShowSelection")] pub fn TXNShowSelection(iTXNObject: TXNObject, iShowEnd: Boolean);
}

/// `TXNTSMCheck`, from the SDK's `MacTextEditor`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TXNTSMCheck(iTXNObject: TXNObject, iEvent: *mut EventRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNTSMCheck")] fn TXNTSMCheck(iTXNObject: TXNObject, iEvent: *mut EventRecord) -> u32; }
    let __r = TXNTSMCheck(iTXNObject, iEvent);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNTerminateTextension`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNTerminateTextension")] pub fn TXNTerminateTextension();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNUndo`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNUndo")] pub fn TXNUndo(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNUpdate`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNUpdate")] pub fn TXNUpdate(iTXNObject: TXNObject);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNZoomWindow`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNZoomWindow")] pub fn TXNZoomWindow(iTXNObject: TXNObject, iPart: INTEGER);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetLineCount`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetLineCount")] pub fn TXNGetLineCount(iTXNObject: TXNObject, oLineTotal: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNGetLineMetrics`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNGetLineMetrics")] pub fn TXNGetLineMetrics(iTXNObject: TXNObject, iLineNumber: UInt32, oLineWidth: *mut Fixed, oLineHeight: *mut Fixed) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TXNDrawUnicodeTextBox`, from the SDK's `MacTextEditor`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TXNDrawUnicodeTextBox")] pub fn TXNDrawUnicodeTextBox(iText: ConstUniCharArrayPtr, iLen: UInt32, ioBox: *mut Rect, iStyle: ATSUStyle, iOptions: *mut TXNTextBoxOptionsData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewEmptyHandle` (trap `0xA166`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewEmptyHandle")] pub fn NewEmptyHandle() -> Handle;
}
/// `NewEmptyHandle` (trap `0xA166`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewEmptyHandle() -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA166, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewEmptyHandleSys` (trap `0xA566`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewEmptyHandleSys")] pub fn NewEmptyHandleSys() -> Handle;
}
/// `NewEmptyHandleSys` (trap `0xA566`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewEmptyHandleSys() -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA566, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewHandle` (trap `0xA122`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewHandle")] pub fn NewHandle(size: Size) -> Handle;
}
/// `NewHandle` (trap `0xA122`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewHandle(size: Size) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA122, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewHandleClear` (trap `0xA322`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewHandleClear")] pub fn NewHandleClear(size: Size) -> Handle;
}
/// `NewHandleClear` (trap `0xA322`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewHandleClear(size: Size) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA322, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewHandleSys` (trap `0xA522`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewHandleSys")] pub fn NewHandleSys(size: Size) -> Handle;
}
/// `NewHandleSys` (trap `0xA522`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewHandleSys(size: Size) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA522, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewHandleSysClear` (trap `0xA722`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewHandleSysClear")] pub fn NewHandleSysClear(size: Size) -> Handle;
}
/// `NewHandleSysClear` (trap `0xA722`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewHandleSysClear(size: Size) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA722, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RecoverHandle` (trap `0xA128`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RecoverHandle")] pub fn RecoverHandle(p: Ptr) -> Handle;
}
/// `RecoverHandle` (trap `0xA128`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RecoverHandle(p: Ptr) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA128",
        inout("a0") p as usize as u32 => __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RecoverHandleSys` (trap `0xA528`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RecoverHandleSys")] pub fn RecoverHandleSys(p: Ptr) -> Handle;
}
/// `RecoverHandleSys` (trap `0xA528`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RecoverHandleSys(p: Ptr) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA528",
        inout("a0") p as usize as u32 => __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPtr` (trap `0xA11E`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPtr")] pub fn NewPtr(size: Size) -> Ptr;
}
/// `NewPtr` (trap `0xA11E`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPtr(size: Size) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA11E, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPtrClear` (trap `0xA31E`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPtrClear")] pub fn NewPtrClear(size: Size) -> Ptr;
}
/// `NewPtrClear` (trap `0xA31E`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPtrClear(size: Size) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA31E, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPtrSys` (trap `0xA51E`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPtrSys")] pub fn NewPtrSys(size: Size) -> Ptr;
}
/// `NewPtrSys` (trap `0xA51E`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPtrSys(size: Size) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA51E, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewPtrSysClear` (trap `0xA71E`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewPtrSysClear")] pub fn NewPtrSysClear(size: Size) -> Ptr;
}
/// `NewPtrSysClear` (trap `0xA71E`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewPtrSysClear(size: Size) -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA71E, 0x31C0, 0x0220",
        lateout("a0") __r,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FreeMem` (trap `0xA01C`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FreeMem")] pub fn FreeMem() -> i32;
}
/// `FreeMem` (trap `0xA01C`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FreeMem() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA01C",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FreeMemSys` (trap `0xA41C`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FreeMemSys")] pub fn FreeMemSys() -> i32;
}
/// `FreeMemSys` (trap `0xA41C`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FreeMemSys() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA41C",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MaxMem` (trap `0xA11D`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MaxMem")] pub fn MaxMem(growp: *mut Size) -> Size;
}
/// `MaxMem` (trap `0xA11D`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MaxMem(growp: *mut Size) -> Size {
    let __r: u32;
    let __o_growp: u32;
    ::core::arch::asm!(
        ".short 0xA11D",
        lateout("a0") __o_growp,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !growp.is_null() { *(growp as *mut u32) = __o_growp as u32; }
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MaxMemSys` (trap `0xA51D`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MaxMemSys")] pub fn MaxMemSys(growp: *mut Size) -> Size;
}
/// `MaxMemSys` (trap `0xA51D`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MaxMemSys(growp: *mut Size) -> Size {
    let __r: u32;
    let __o_growp: u32;
    ::core::arch::asm!(
        ".short 0xA51D",
        lateout("a0") __o_growp,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !growp.is_null() { *(growp as *mut u32) = __o_growp as u32; }
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompactMem` (trap `0xA04C`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompactMem")] pub fn CompactMem(sizeneeded: Size) -> Size;
}
/// `CompactMem` (trap `0xA04C`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompactMem(sizeneeded: Size) -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA04C",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") sizeneeded as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompactMemSys` (trap `0xA44C`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompactMemSys")] pub fn CompactMemSys(sizeneeded: Size) -> Size;
}
/// `CompactMemSys` (trap `0xA44C`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompactMemSys(sizeneeded: Size) -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA44C",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") sizeneeded as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReserveMem` (trap `0xA040`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReserveMem")] pub fn ReserveMem(needed: Size);
}
/// `ReserveMem` (trap `0xA040`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReserveMem(needed: Size) {
    ::core::arch::asm!(
        ".short 0xA040, 0x31C0, 0x0220",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") needed as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReserveMemSys` (trap `0xA440`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReserveMemSys")] pub fn ReserveMemSys(needed: Size);
}
/// `ReserveMemSys` (trap `0xA440`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReserveMemSys(needed: Size) {
    ::core::arch::asm!(
        ".short 0xA440, 0x31C0, 0x0220",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") needed as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeMem` (trap `0xA04D`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeMem")] pub fn PurgeMem(needed: Size);
}
/// `PurgeMem` (trap `0xA04D`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeMem(needed: Size) {
    ::core::arch::asm!(
        ".short 0xA04D, 0x31C0, 0x0220",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") needed as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeMemSys` (trap `0xA44D`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeMemSys")] pub fn PurgeMemSys(needed: Size);
}
/// `PurgeMemSys` (trap `0xA44D`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeMemSys(needed: Size) {
    ::core::arch::asm!(
        ".short 0xA44D, 0x31C0, 0x0220",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") needed as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MaxBlock` (trap `0xA061`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MaxBlock")] pub fn MaxBlock() -> Size;
}
/// `MaxBlock` (trap `0xA061`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MaxBlock() -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA061",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MaxBlockSys` (trap `0xA461`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MaxBlockSys")] pub fn MaxBlockSys() -> Size;
}
/// `MaxBlockSys` (trap `0xA461`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MaxBlockSys() -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA461",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeSpace` (trap `0xA162`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeSpace")] pub fn PurgeSpace(totalp: *mut Size, contigp: *mut Size);
}
/// `PurgeSpace` (trap `0xA162`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeSpace(totalp: *mut Size, contigp: *mut Size) {
    let __o_totalp: u32;
    let __o_contigp: u32;
    ::core::arch::asm!(
        ".short 0xA162",
        lateout("a0") __o_contigp,
        lateout("a1") _,
        lateout("d0") __o_totalp,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !totalp.is_null() { *(totalp as *mut u32) = __o_totalp as u32; }
    if !contigp.is_null() { *(contigp as *mut u32) = __o_contigp as u32; }
}

/// `PurgeSpaceSys` (trap `0xA562`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeSpaceSys(totalp: *mut Size, contigp: *mut Size) {
    let __o_totalp: u32;
    let __o_contigp: u32;
    ::core::arch::asm!(
        ".short 0xA562",
        lateout("a0") __o_contigp,
        lateout("a1") _,
        lateout("d0") __o_totalp,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !totalp.is_null() { *(totalp as *mut u32) = __o_totalp as u32; }
    if !contigp.is_null() { *(contigp as *mut u32) = __o_contigp as u32; }
}

/// `MemError`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MemError() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MemError")] fn MemError() -> u32; }
    let __r = MemError();
    __r as OSErr
}
/// `MemError`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MemError() -> OSErr {
    *(0x220 as *const OSErr)
}

/// `HGetState` (trap `0xA069`), from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HGetState(h: Handle) -> SignedByte {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HGetState")] fn HGetState(h: Handle) -> u32; }
    let __r = HGetState(h);
    __r as SignedByte
}
/// `HGetState` (trap `0xA069`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HGetState(h: Handle) -> SignedByte {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA069",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as SignedByte
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HSetState` (trap `0xA06A`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSetState")] pub fn HSetState(h: Handle, flags: SignedByte);
}
/// `HSetState` (trap `0xA06A`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HSetState(h: Handle, flags: SignedByte) {
    ::core::arch::asm!(
        ".short 0xA06A, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        inout("d0") flags as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HLock` (trap `0xA029`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HLock")] pub fn HLock(h: Handle);
}
/// `HLock` (trap `0xA029`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HLock(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA029, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HUnlock` (trap `0xA02A`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HUnlock")] pub fn HUnlock(h: Handle);
}
/// `HUnlock` (trap `0xA02A`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HUnlock(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA02A, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HPurge` (trap `0xA049`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HPurge")] pub fn HPurge(h: Handle);
}
/// `HPurge` (trap `0xA049`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HPurge(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA049, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HNoPurge` (trap `0xA04A`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HNoPurge")] pub fn HNoPurge(h: Handle);
}
/// `HNoPurge` (trap `0xA04A`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HNoPurge(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA04A, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HSetRBit` (trap `0xA067`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSetRBit")] pub fn HSetRBit(h: Handle);
}
/// `HSetRBit` (trap `0xA067`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HSetRBit(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA067, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HClrRBit` (trap `0xA068`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HClrRBit")] pub fn HClrRBit(h: Handle);
}
/// `HClrRBit` (trap `0xA068`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HClrRBit(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA068, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitApplZone` (trap `0xA02C`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitApplZone")] pub fn InitApplZone();
}
/// `InitApplZone` (trap `0xA02C`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitApplZone() {
    ::core::arch::asm!(
        ".short 0xA02C",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetApplBase` (trap `0xA057`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetApplBase")] pub fn SetApplBase(newbase: Ptr);
}
/// `SetApplBase` (trap `0xA057`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetApplBase(newbase: Ptr) {
    ::core::arch::asm!(
        ".short 0xA057",
        inout("a0") newbase as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoreMasters` (trap `0xA036`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoreMasters")] pub fn MoreMasters();
}
/// `MoreMasters` (trap `0xA036`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoreMasters() {
    ::core::arch::asm!(
        ".short 0xA036",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitZone`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitZone")] pub fn InitZone(pGrowZone: GrowZoneUPP, cMoreMasters: i16, limitPtr: Ptr, startPtr: THz);
}
/// `InitZone`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn InitZone(pGrowZone: GrowZoneUPP, cMoreMasters: i16, limitPtr: Ptr, startPtr: THz) {
    extern "C" { fn __mtb_InitZone(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_InitZone(pGrowZone as usize as u32, cMoreMasters as i32 as u32, limitPtr as usize as u32, startPtr as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetZone` (trap `0xA11A`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetZone")] pub fn GetZone() -> THz;
}
/// `GetZone` (trap `0xA11A`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetZone() -> THz {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA11A",
        lateout("a0") __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as THz
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetZone` (trap `0xA01B`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetZone")] pub fn SetZone(hz: THz);
}
/// `SetZone` (trap `0xA01B`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetZone(hz: THz) {
    ::core::arch::asm!(
        ".short 0xA01B",
        inout("a0") hz as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeHandle` (trap `0xA023`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeHandle")] pub fn DisposeHandle(h: Handle);
}
/// `DisposeHandle` (trap `0xA023`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeHandle(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA023, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetHandleSize` (trap `0xA025`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetHandleSize")] pub fn GetHandleSize(h: Handle) -> Size;
}
/// `GetHandleSize` (trap `0xA025`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetHandleSize(h: Handle) -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA025",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetHandleSize` (trap `0xA024`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetHandleSize")] pub fn SetHandleSize(h: Handle, newsize: Size);
}
/// `SetHandleSize` (trap `0xA024`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetHandleSize(h: Handle, newsize: Size) {
    ::core::arch::asm!(
        ".short 0xA024, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        inout("d0") newsize as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HandleZone` (trap `0xA126`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HandleZone")] pub fn HandleZone(h: Handle) -> THz;
}
/// `HandleZone` (trap `0xA126`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HandleZone(h: Handle) -> THz {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA126, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as THz
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReallocateHandle` (trap `0xA027`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReallocateHandle")] pub fn ReallocateHandle(h: Handle, size: Size);
}
/// `ReallocateHandle` (trap `0xA027`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReallocateHandle(h: Handle, size: Size) {
    ::core::arch::asm!(
        ".short 0xA027, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        inout("d0") size as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposePtr` (trap `0xA01F`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposePtr")] pub fn DisposePtr(p: Ptr);
}
/// `DisposePtr` (trap `0xA01F`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposePtr(p: Ptr) {
    ::core::arch::asm!(
        ".short 0xA01F, 0x31C0, 0x0220",
        inout("a0") p as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPtrSize` (trap `0xA021`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPtrSize")] pub fn GetPtrSize(p: Ptr) -> Size;
}
/// `GetPtrSize` (trap `0xA021`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPtrSize(p: Ptr) -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA021",
        inout("a0") p as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPtrSize` (trap `0xA020`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPtrSize")] pub fn SetPtrSize(p: Ptr, newsize: Size);
}
/// `SetPtrSize` (trap `0xA020`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPtrSize(p: Ptr, newsize: Size) {
    ::core::arch::asm!(
        ".short 0xA020, 0x31C0, 0x0220",
        inout("a0") p as usize as u32 => _,
        lateout("a1") _,
        inout("d0") newsize as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PtrZone` (trap `0xA148`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtrZone")] pub fn PtrZone(p: Ptr) -> THz;
}
/// `PtrZone` (trap `0xA148`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtrZone(p: Ptr) -> THz {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA148, 0x31C0, 0x0220",
        inout("a0") p as usize as u32 => __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as THz
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockMove` (trap `0xA02E`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockMove")] pub fn BlockMove(src: *const c_void, dst: *mut c_void, cnt: Size);
}
/// `BlockMove` (trap `0xA02E`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BlockMove(src: *const c_void, dst: *mut c_void, cnt: Size) {
    ::core::arch::asm!(
        ".short 0xA02E, 0x31C0, 0x0220",
        inout("a0") src as usize as u32 => _,
        inout("a1") dst as usize as u32 => _,
        inout("d0") cnt as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockMoveData` (trap `0xA22E`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockMoveData")] pub fn BlockMoveData(src: *const c_void, dst: *mut c_void, cnt: Size);
}
/// `BlockMoveData` (trap `0xA22E`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BlockMoveData(src: *const c_void, dst: *mut c_void, cnt: Size) {
    ::core::arch::asm!(
        ".short 0xA22E, 0x31C0, 0x0220",
        inout("a0") src as usize as u32 => _,
        inout("a1") dst as usize as u32 => _,
        inout("d0") cnt as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MaxApplZone` (trap `0xA063`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MaxApplZone")] pub fn MaxApplZone();
}
/// `MaxApplZone` (trap `0xA063`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MaxApplZone() {
    ::core::arch::asm!(
        ".short 0xA063",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MoveHHi` (trap `0xA064`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MoveHHi")] pub fn MoveHHi(h: Handle);
}
/// `MoveHHi` (trap `0xA064`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MoveHHi(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA064, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetApplLimit` (trap `0xA02D`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetApplLimit")] pub fn SetApplLimit(newlimit: Ptr);
}
/// `SetApplLimit` (trap `0xA02D`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetApplLimit(newlimit: Ptr) {
    ::core::arch::asm!(
        ".short 0xA02D, 0x31C0, 0x0220",
        inout("a0") newlimit as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetGrowZone` (trap `0xA04B`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetGrowZone")] pub fn SetGrowZone(newgz: GrowZoneUPP);
}
/// `SetGrowZone` (trap `0xA04B`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetGrowZone(newgz: GrowZoneUPP) {
    ::core::arch::asm!(
        ".short 0xA04B",
        inout("a0") newgz as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EmptyHandle` (trap `0xA02B`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EmptyHandle")] pub fn EmptyHandle(h: Handle);
}
/// `EmptyHandle` (trap `0xA02B`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EmptyHandle(h: Handle) {
    ::core::arch::asm!(
        ".short 0xA02B, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HLockHi`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HLockHi")] pub fn HLockHi(h: Handle);
}
/// `HLockHi`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HLockHi(h: Handle) {
    MoveHHi(h); HLock(h);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SystemZone`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SystemZone")] pub fn SystemZone() -> THz;
}
/// `SystemZone`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SystemZone() -> THz {
    extern "C" { fn __mtb_SystemZone() -> u32; }
    let __r = __mtb_SystemZone();
    __r as usize as THz
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ApplicationZone`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ApplicationZone")] pub fn ApplicationZone() -> THz;
}
/// `ApplicationZone`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ApplicationZone() -> THz {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x2038, 0x02AA",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as usize as THz
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StackSpace` (trap `0xA065`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StackSpace")] pub fn StackSpace() -> Size;
}
/// `StackSpace` (trap `0xA065`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StackSpace() -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA065",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetApplLimit`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetApplLimit")] pub fn GetApplLimit() -> Ptr;
}
/// `GetApplLimit`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetApplLimit() -> Ptr {
    extern "C" { fn __mtb_GetApplLimit() -> u32; }
    let __r = __mtb_GetApplLimit();
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TopMem`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TopMem")] pub fn TopMem() -> Ptr;
}
/// `TopMem`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn TopMem() -> Ptr {
    extern "C" { fn __mtb_TopMem() -> u32; }
    let __r = __mtb_TopMem();
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GZSaveHnd`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GZSaveHnd")] pub fn GZSaveHnd() -> Handle;
}
/// `GZSaveHnd`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GZSaveHnd() -> Handle {
    extern "C" { fn __mtb_GZSaveHnd() -> u32; }
    let __r = __mtb_GZSaveHnd();
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempFreeMem`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempFreeMem")] pub fn TempFreeMem() -> i32;
}
/// `TempFreeMem`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempFreeMem() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x3F3C, 0x0018, 0xA88F",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempMaxMem`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempMaxMem")] pub fn TempMaxMem(grow: *mut Size) -> Size;
}
/// `TempMaxMem`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempMaxMem(grow: *mut Size) -> Size {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0015, 0xA88F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) grow as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Size
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempTopMem`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempTopMem")] pub fn TempTopMem() -> Ptr;
}
/// `TempTopMem`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempTopMem() -> Ptr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x3F3C, 0x0016, 0xA88F",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempNewHandle`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempNewHandle")] pub fn TempNewHandle(logical_size: Size, result_code: *mut OSErr) -> Handle;
}
/// `TempNewHandle`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempNewHandle(logical_size: Size, result_code: *mut OSErr) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x001D, 0xA88F",
        "move.l (%sp)+, %d0",
        a0 = in(reg) logical_size as u32,
        a1 = in(reg) result_code as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempHLock`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempHLock")] pub fn TempHLock(h: Handle, result_code: *mut OSErr);
}
/// `TempHLock`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempHLock(h: Handle, result_code: *mut OSErr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x001E, 0xA88F",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) result_code as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempHUnlock`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempHUnlock")] pub fn TempHUnlock(h: Handle, result_code: *mut OSErr);
}
/// `TempHUnlock`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempHUnlock(h: Handle, result_code: *mut OSErr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x001F, 0xA88F",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) result_code as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TempDisposeHandle`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TempDisposeHandle")] pub fn TempDisposeHandle(h: Handle, result_code: *mut OSErr);
}
/// `TempDisposeHandle`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TempDisposeHandle(h: Handle, result_code: *mut OSErr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0020, 0xA88F",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) result_code as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `HoldMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HoldMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HoldMemory")] fn HoldMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = HoldMemory(address, count);
    __r as OSErr
}
/// `HoldMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HoldMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7000, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `UnholdMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnholdMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnholdMemory")] fn UnholdMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = UnholdMemory(address, count);
    __r as OSErr
}
/// `UnholdMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnholdMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `LockMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LockMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LockMemory")] fn LockMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = LockMemory(address, count);
    __r as OSErr
}
/// `LockMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LockMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `LockMemoryContiguous`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LockMemoryContiguous(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LockMemoryContiguous")] fn LockMemoryContiguous(address: *mut c_void, count: u32) -> u32; }
    let __r = LockMemoryContiguous(address, count);
    __r as OSErr
}
/// `LockMemoryContiguous`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LockMemoryContiguous(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7004, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `UnlockMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnlockMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnlockMemory")] fn UnlockMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = UnlockMemory(address, count);
    __r as OSErr
}
/// `UnlockMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnlockMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7003, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebuggerGetMax`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebuggerGetMax")] pub fn DebuggerGetMax() -> i32;
}
/// `DebuggerGetMax`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebuggerGetMax() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7000, 0xA08D",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebuggerEnter`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebuggerEnter")] pub fn DebuggerEnter();
}
/// `DebuggerEnter`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebuggerEnter() {
    ::core::arch::asm!(
        ".short 0x7001, 0xA08D",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebuggerExit`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebuggerExit")] pub fn DebuggerExit();
}
/// `DebuggerExit`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebuggerExit() {
    ::core::arch::asm!(
        ".short 0x7002, 0xA08D",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DebuggerPoll`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebuggerPoll")] pub fn DebuggerPoll();
}
/// `DebuggerPoll`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebuggerPoll() {
    ::core::arch::asm!(
        ".short 0x7003, 0xA08D",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetPageState`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPageState(address: *const c_void) -> PageState {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPageState")] fn GetPageState(address: *const c_void) -> u32; }
    let __r = GetPageState(address);
    __r as PageState
}
/// `GetPageState`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPageState(address: *const c_void) -> PageState {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7004, 0xA08D",
        inout("a0") address as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as PageState
}

/// `PageFaultFatal`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PageFaultFatal() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PageFaultFatal")] fn PageFaultFatal() -> u32; }
    let __r = PageFaultFatal();
    __r as Boolean
}
/// `PageFaultFatal`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PageFaultFatal() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA08D",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `DebuggerLockMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DebuggerLockMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebuggerLockMemory")] fn DebuggerLockMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = DebuggerLockMemory(address, count);
    __r as OSErr
}
/// `DebuggerLockMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebuggerLockMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA08D",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DebuggerUnlockMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DebuggerUnlockMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DebuggerUnlockMemory")] fn DebuggerUnlockMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = DebuggerUnlockMemory(address, count);
    __r as OSErr
}
/// `DebuggerUnlockMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DebuggerUnlockMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7007, 0xA08D",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockZero`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockZero")] pub fn BlockZero(destPtr: *mut c_void, byteCount: Size);
}
/// `BlockZero`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BlockZero(destPtr: *mut c_void, byteCount: Size) {
    extern "C" { fn __mtb_BlockZero(_a0: u32, _a1: u32); }
    __mtb_BlockZero(destPtr as usize as u32, byteCount as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockZeroUncached`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockZeroUncached")] pub fn BlockZeroUncached(destPtr: *mut c_void, byteCount: Size);
}
/// `BlockZeroUncached`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BlockZeroUncached(destPtr: *mut c_void, byteCount: Size) {
    extern "C" { fn __mtb_BlockZeroUncached(_a0: u32, _a1: u32); }
    __mtb_BlockZeroUncached(destPtr as usize as u32, byteCount as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockMoveUncached`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockMoveUncached")] pub fn BlockMoveUncached(srcPtr: *const c_void, destPtr: *mut c_void, byteCount: Size);
}
/// `BlockMoveUncached`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BlockMoveUncached(srcPtr: *const c_void, destPtr: *mut c_void, byteCount: Size) {
    extern "C" { fn __mtb_BlockMoveUncached(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_BlockMoveUncached(srcPtr as usize as u32, destPtr as usize as u32, byteCount as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BlockMoveDataUncached`, from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BlockMoveDataUncached")] pub fn BlockMoveDataUncached(srcPtr: *const c_void, destPtr: *mut c_void, byteCount: Size);
}
/// `BlockMoveDataUncached`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BlockMoveDataUncached(srcPtr: *const c_void, destPtr: *mut c_void, byteCount: Size) {
    extern "C" { fn __mtb_BlockMoveDataUncached(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_BlockMoveDataUncached(srcPtr as usize as u32, destPtr as usize as u32, byteCount as u32);
}

/// `DisposeZone`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeZone(zone: THz) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701D, 0xA0A4",
        inout("a0") zone as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InlineGetHandleSize` (trap `0xA025`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InlineGetHandleSize")] pub fn InlineGetHandleSize(h: Handle) -> Size;
}
/// `InlineGetHandleSize` (trap `0xA025`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InlineGetHandleSize(h: Handle) -> Size {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA025",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Size
}

/// `GetPhysical`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPhysical(addresses: *mut LogicalToPhysicalTable, physicalEntryCount: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPhysical")] fn GetPhysical(addresses: *mut LogicalToPhysicalTable, physicalEntryCount: *mut u32) -> u32; }
    let __r = GetPhysical(addresses, physicalEntryCount);
    __r as OSErr
}
/// `GetPhysical`, from the SDK's `MemoryMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetPhysical(addresses: *mut LogicalToPhysicalTable, physicalEntryCount: *mut u32) -> OSErr {
    extern "C" { fn __mtb_GetPhysical(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetPhysical(addresses as usize as u32, physicalEntryCount as usize as u32);
    (__r as u16) as OSErr
}

/// `LockMemoryForOutput`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LockMemoryForOutput(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LockMemoryForOutput")] fn LockMemoryForOutput(address: *mut c_void, count: u32) -> u32; }
    let __r = LockMemoryForOutput(address, count);
    __r as OSErr
}
/// `LockMemoryForOutput`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LockMemoryForOutput(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `MakeMemoryResident`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeMemoryResident(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeMemoryResident")] fn MakeMemoryResident(address: *mut c_void, count: u32) -> u32; }
    let __r = MakeMemoryResident(address, count);
    __r as OSErr
}
/// `MakeMemoryResident`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeMemoryResident(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `ReleaseMemoryData`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReleaseMemoryData(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReleaseMemoryData")] fn ReleaseMemoryData(address: *mut c_void, count: u32) -> u32; }
    let __r = ReleaseMemoryData(address, count);
    __r as OSErr
}
/// `ReleaseMemoryData`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReleaseMemoryData(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700C, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `MakeMemoryNonResident`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeMemoryNonResident(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeMemoryNonResident")] fn MakeMemoryNonResident(address: *mut c_void, count: u32) -> u32; }
    let __r = MakeMemoryNonResident(address, count);
    __r as OSErr
}
/// `MakeMemoryNonResident`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeMemoryNonResident(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700D, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `FlushMemory`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlushMemory(address: *mut c_void, count: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlushMemory")] fn FlushMemory(address: *mut c_void, count: u32) -> u32; }
    let __r = FlushMemory(address, count);
    __r as OSErr
}
/// `FlushMemory`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlushMemory(address: *mut c_void, count: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700E, 0xA05C",
        inout("a0") address as usize as u32 => _,
        inout("a1") count as u32 => _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ReallocateHandleSys` (trap `0xA427`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReallocateHandleSys")] pub fn ReallocateHandleSys(h: Handle, byteCount: Size);
}
/// `ReallocateHandleSys` (trap `0xA427`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReallocateHandleSys(h: Handle, byteCount: Size) {
    ::core::arch::asm!(
        ".short 0xA427, 0x31C0, 0x0220",
        inout("a0") h as usize as u32 => _,
        lateout("a1") _,
        inout("d0") byteCount as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `GetVolumeVirtualMemoryInfo`, from the SDK's `MemoryMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetVolumeVirtualMemoryInfo(volVMInfo: VolumeVirtualMemoryInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVolumeVirtualMemoryInfo")] fn GetVolumeVirtualMemoryInfo(volVMInfo: VolumeVirtualMemoryInfoPtr) -> u32; }
    let __r = GetVolumeVirtualMemoryInfo(volVMInfo);
    __r as OSErr
}
/// `GetVolumeVirtualMemoryInfo`, from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetVolumeVirtualMemoryInfo(volVMInfo: VolumeVirtualMemoryInfoPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700F, 0xA05C",
        inout("a0") volVMInfo as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeSpaceContiguous` (trap `0xA062`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeSpaceContiguous")] pub fn PurgeSpaceContiguous() -> SInt32;
}
/// `PurgeSpaceContiguous` (trap `0xA062`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeSpaceContiguous() -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA062",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeSpaceSysContiguous` (trap `0xA562`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeSpaceSysContiguous")] pub fn PurgeSpaceSysContiguous() -> SInt32;
}
/// `PurgeSpaceSysContiguous` (trap `0xA562`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeSpaceSysContiguous() -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA562",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeSpaceSysTotal` (trap `0xA562`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeSpaceSysTotal")] pub fn PurgeSpaceSysTotal() -> SInt32;
}
/// `PurgeSpaceSysTotal` (trap `0xA562`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeSpaceSysTotal() -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA562",
        lateout("a0") __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeSpaceTotal` (trap `0xA062`), from the SDK's `MemoryMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeSpaceTotal")] pub fn PurgeSpaceTotal() -> SInt32;
}
/// `PurgeSpaceTotal` (trap `0xA062`), from the SDK's `MemoryMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeSpaceTotal() -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA062",
        lateout("a0") __r,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawMenuBar` (trap `0xA937`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawMenuBar")] pub fn DrawMenuBar();
}
/// `DrawMenuBar` (trap `0xA937`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawMenuBar() {
    ::core::arch::asm!(
        ".short 0xA937",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClearMenuBar` (trap `0xA934`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClearMenuBar")] pub fn ClearMenuBar();
}
/// `ClearMenuBar` (trap `0xA934`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClearMenuBar() {
    ::core::arch::asm!(
        ".short 0xA934",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitMenus` (trap `0xA930`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitMenus")] pub fn InitMenus();
}
/// `InitMenus` (trap `0xA930`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitMenus() {
    ::core::arch::asm!(
        ".short 0xA930",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewMenu` (trap `0xA931`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMenu")] pub fn NewMenu(mid: INTEGER, str: ConstStringPtr) -> MenuHandle;
}
/// `NewMenu` (trap `0xA931`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMenu(mid: INTEGER, str: ConstStringPtr) -> MenuHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA931",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mid as u16,
        a1 = in(reg) str as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MenuHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CalcMenuSize` (trap `0xA948`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CalcMenuSize")] pub fn CalcMenuSize(mh: MenuHandle);
}
/// `CalcMenuSize` (trap `0xA948`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CalcMenuSize(mh: MenuHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA948",
        a0 = in(reg) mh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenu` (trap `0xA9BF`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenu")] pub fn GetMenu(rid: INTEGER) -> MenuHandle;
}
/// `GetMenu` (trap `0xA9BF`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenu(rid: INTEGER) -> MenuHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9BF",
        "move.l (%sp)+, %d0",
        a0 = in(reg) rid as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MenuHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeMenu` (trap `0xA932`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMenu")] pub fn DisposeMenu(mh: MenuHandle);
}
/// `DisposeMenu` (trap `0xA932`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMenu(mh: MenuHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA932",
        a0 = in(reg) mh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AppendMenu` (trap `0xA933`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AppendMenu")] pub fn AppendMenu(mh: MenuHandle, str: ConstStringPtr);
}
/// `AppendMenu` (trap `0xA933`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AppendMenu(mh: MenuHandle, str: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA933",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) str as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AppendResMenu` (trap `0xA94D`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AppendResMenu")] pub fn AppendResMenu(mh: MenuHandle, restype: ResType);
}
/// `AppendResMenu` (trap `0xA94D`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AppendResMenu(mh: MenuHandle, restype: ResType) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA94D",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) restype as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeleteMenuItem` (trap `0xA952`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteMenuItem")] pub fn DeleteMenuItem(mh: MenuHandle, item: INTEGER);
}
/// `DeleteMenuItem` (trap `0xA952`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteMenuItem(mh: MenuHandle, item: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA952",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}
