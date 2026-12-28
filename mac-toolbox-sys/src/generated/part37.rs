/// `SndStopFilePlay`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndStopFilePlay(chanp: SndChannelPtr, async_: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x203C, 0x0308, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg_data) async_ as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndPlayDoubleBuffer`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndPlayDoubleBuffer(chanp: SndChannelPtr, paramp: SndDoubleBufferHeaderPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndPlayDoubleBuffer")] fn SndPlayDoubleBuffer(chanp: SndChannelPtr, paramp: SndDoubleBufferHeaderPtr) -> u32; }
    let __r = SndPlayDoubleBuffer(chanp, paramp);
    __r as OSErr
}
/// `SndPlayDoubleBuffer`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndPlayDoubleBuffer(chanp: SndChannelPtr, paramp: SndDoubleBufferHeaderPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0420, 0x0008, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg) paramp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Comp3to1`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Comp3to1")] pub fn Comp3to1(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT);
}
/// `Comp3to1`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Comp3to1(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT) {
    let __a: [u32; 7] = [inp as usize as u32, outp as usize as u32, cnt as u32, instatep as usize as u32, outstatep as usize as u32, numchannels as u32, whichchannel as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x203C, 0x0004, 0x0010, 0xA800",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Comp6to1`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Comp6to1")] pub fn Comp6to1(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT);
}
/// `Comp6to1`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Comp6to1(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT) {
    let __a: [u32; 7] = [inp as usize as u32, outp as usize as u32, cnt as u32, instatep as usize as u32, outstatep as usize as u32, numchannels as u32, whichchannel as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x203C, 0x000C, 0x0010, 0xA800",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Exp1to3`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Exp1to3")] pub fn Exp1to3(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT);
}
/// `Exp1to3`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Exp1to3(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT) {
    let __a: [u32; 7] = [inp as usize as u32, outp as usize as u32, cnt as u32, instatep as usize as u32, outstatep as usize as u32, numchannels as u32, whichchannel as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x203C, 0x0008, 0x0010, 0xA800",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Exp1to6`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Exp1to6")] pub fn Exp1to6(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT);
}
/// `Exp1to6`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn Exp1to6(inp: Ptr, outp: Ptr, cnt: LONGINT, instatep: Ptr, outstatep: Ptr, numchannels: LONGINT, whichchannel: LONGINT) {
    let __a: [u32; 7] = [inp as usize as u32, outp as usize as u32, cnt as u32, instatep as usize as u32, outstatep as usize as u32, numchannels as u32, whichchannel as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x203C, 0x0010, 0x0010, 0xA800",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SndRecord`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndRecord(filterp: ProcPtr, corner: Point, quality: OSType, sndhandlep: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndRecord")] fn SndRecord(filterp: ProcPtr, corner: Point, quality: OSType, sndhandlep: *mut Handle) -> u32; }
    let __r = SndRecord(filterp, corner, quality, sndhandlep);
    __r as OSErr
}
/// `SndRecord`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndRecord(filterp: ProcPtr, corner: Point, quality: OSType, sndhandlep: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0804, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(filterp),
        a1 = in(reg) corner as u32,
        a2 = in(reg) quality as u32,
        a3 = in(reg) sndhandlep as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndRecordToFile`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndRecordToFile(filterp: ProcPtr, corner: Point, quality: OSType, refnum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndRecordToFile")] fn SndRecordToFile(filterp: ProcPtr, corner: Point, quality: OSType, refnum: INTEGER) -> u32; }
    let __r = SndRecordToFile(filterp, corner, quality, refnum);
    __r as OSErr
}
/// `SndRecordToFile`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndRecordToFile(filterp: ProcPtr, corner: Point, quality: OSType, refnum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x203C, 0x0708, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(filterp),
        a1 = in(reg) corner as u32,
        a2 = in(reg) quality as u32,
        a3 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBOpenDevice`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBOpenDevice(name: ConstStringPtr, permission: INTEGER, inrefnump: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBOpenDevice")] fn SPBOpenDevice(name: ConstStringPtr, permission: INTEGER, inrefnump: *mut LONGINT) -> u32; }
    let __r = SPBOpenDevice(name, permission, inrefnump);
    __r as OSErr
}
/// `SPBOpenDevice`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBOpenDevice(name: ConstStringPtr, permission: INTEGER, inrefnump: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0518, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) name as usize as u32,
        a1 = in(reg) permission as u16,
        a2 = in(reg) inrefnump as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBCloseDevice`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBCloseDevice(inrefnum: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBCloseDevice")] fn SPBCloseDevice(inrefnum: LONGINT) -> u32; }
    let __r = SPBCloseDevice(inrefnum);
    __r as OSErr
}
/// `SPBCloseDevice`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBCloseDevice(inrefnum: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x021C, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inrefnum as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBRecord`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBRecord(inparamp: SPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBRecord")] fn SPBRecord(inparamp: SPBPtr, async_: Boolean) -> u32; }
    let __r = SPBRecord(inparamp, async_);
    __r as OSErr
}
/// `SPBRecord`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBRecord(inparamp: SPBPtr, async_: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x203C, 0x0320, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inparamp as usize as u32,
        a1 = in(reg_data) async_ as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBRecordToFile`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBRecordToFile(refnum: INTEGER, inparamp: SPBPtr, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBRecordToFile")] fn SPBRecordToFile(refnum: INTEGER, inparamp: SPBPtr, async_: Boolean) -> u32; }
    let __r = SPBRecordToFile(refnum, inparamp, async_);
    __r as OSErr
}
/// `SPBRecordToFile`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBRecordToFile(refnum: INTEGER, inparamp: SPBPtr, async_: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x203C, 0x0424, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) inparamp as usize as u32,
        a2 = in(reg_data) async_ as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBPauseRecording`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBPauseRecording(refnum: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBPauseRecording")] fn SPBPauseRecording(refnum: LONGINT) -> u32; }
    let __r = SPBPauseRecording(refnum);
    __r as OSErr
}
/// `SPBPauseRecording`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBPauseRecording(refnum: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0228, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBResumeRecording`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBResumeRecording(refnum: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBResumeRecording")] fn SPBResumeRecording(refnum: LONGINT) -> u32; }
    let __r = SPBResumeRecording(refnum);
    __r as OSErr
}
/// `SPBResumeRecording`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBResumeRecording(refnum: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x022C, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBStopRecording`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBStopRecording(refnum: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBStopRecording")] fn SPBStopRecording(refnum: LONGINT) -> u32; }
    let __r = SPBStopRecording(refnum);
    __r as OSErr
}
/// `SPBStopRecording`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBStopRecording(refnum: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0230, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBGetRecordingStatus`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBGetRecordingStatus(refnum: LONGINT, recordingstatus: *mut INTEGER, meterlevel: *mut INTEGER, totalsampstorecord: *mut LONGINT, numsampsrecorded: *mut LONGINT, totalmsecstorecord: *mut LONGINT, numbermsecsrecorded: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBGetRecordingStatus")] fn SPBGetRecordingStatus(refnum: LONGINT, recordingstatus: *mut INTEGER, meterlevel: *mut INTEGER, totalsampstorecord: *mut LONGINT, numsampsrecorded: *mut LONGINT, totalmsecstorecord: *mut LONGINT, numbermsecsrecorded: *mut LONGINT) -> u32; }
    let __r = SPBGetRecordingStatus(refnum, recordingstatus, meterlevel, totalsampstorecord, numsampsrecorded, totalmsecstorecord, numbermsecsrecorded);
    __r as OSErr
}
/// `SPBGetRecordingStatus`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBGetRecordingStatus(refnum: LONGINT, recordingstatus: *mut INTEGER, meterlevel: *mut INTEGER, totalsampstorecord: *mut LONGINT, numsampsrecorded: *mut LONGINT, totalmsecstorecord: *mut LONGINT, numbermsecsrecorded: *mut LONGINT) -> OSErr {
    let __a: [u32; 7] = [refnum as u32, recordingstatus as usize as u32, meterlevel as usize as u32, totalsampstorecord as usize as u32, numsampsrecorded as usize as u32, totalmsecstorecord as usize as u32, numbermsecsrecorded as usize as u32];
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
        ".short 0x203C, 0x0E34, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBGetDeviceInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBGetDeviceInfo(refnum: LONGINT, info: OSType, infop: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBGetDeviceInfo")] fn SPBGetDeviceInfo(refnum: LONGINT, info: OSType, infop: Ptr) -> u32; }
    let __r = SPBGetDeviceInfo(refnum, info, infop);
    __r as OSErr
}
/// `SPBGetDeviceInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBGetDeviceInfo(refnum: LONGINT, info: OSType, infop: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0638, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        a1 = in(reg) info as u32,
        a2 = in(reg) infop as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBSetDeviceInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBSetDeviceInfo(refnum: LONGINT, info: OSType, infop: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBSetDeviceInfo")] fn SPBSetDeviceInfo(refnum: LONGINT, info: OSType, infop: Ptr) -> u32; }
    let __r = SPBSetDeviceInfo(refnum, info, infop);
    __r as OSErr
}
/// `SPBSetDeviceInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBSetDeviceInfo(refnum: LONGINT, info: OSType, infop: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x063C, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        a1 = in(reg) info as u32,
        a2 = in(reg) infop as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetupSndHeader`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetupSndHeader(sndhandle: Handle, numchannels: INTEGER, rate: Fixed, size: INTEGER, compresion: OSType, basefreq: INTEGER, numbytes: LONGINT, headerlenp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetupSndHeader")] fn SetupSndHeader(sndhandle: Handle, numchannels: INTEGER, rate: Fixed, size: INTEGER, compresion: OSType, basefreq: INTEGER, numbytes: LONGINT, headerlenp: *mut INTEGER) -> u32; }
    let __r = SetupSndHeader(sndhandle, numchannels, rate, size, compresion, basefreq, numbytes, headerlenp);
    __r as OSErr
}
/// `SetupSndHeader`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetupSndHeader(sndhandle: Handle, numchannels: INTEGER, rate: Fixed, size: INTEGER, compresion: OSType, basefreq: INTEGER, numbytes: LONGINT, headerlenp: *mut INTEGER) -> OSErr {
    let __a: [u32; 8] = [sndhandle as usize as u32, numchannels as i32 as u32, rate as u32, size as i32 as u32, compresion as u32, basefreq as i32 as u32, numbytes as u32, headerlenp as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x203C, 0x0D48, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetupAIFFHeader`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetupAIFFHeader(refnum: INTEGER, numchannels: INTEGER, samplerate: Fixed, samplesize: INTEGER, compression: OSType, numbytes: LONGINT, numframes: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetupAIFFHeader")] fn SetupAIFFHeader(refnum: INTEGER, numchannels: INTEGER, samplerate: Fixed, samplesize: INTEGER, compression: OSType, numbytes: LONGINT, numframes: LONGINT) -> u32; }
    let __r = SetupAIFFHeader(refnum, numchannels, samplerate, samplesize, compression, numbytes, numframes);
    __r as OSErr
}
/// `SetupAIFFHeader`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetupAIFFHeader(refnum: INTEGER, numchannels: INTEGER, samplerate: Fixed, samplesize: INTEGER, compression: OSType, numbytes: LONGINT, numframes: LONGINT) -> OSErr {
    let __a: [u32; 7] = [refnum as i32 as u32, numchannels as i32 as u32, samplerate as u32, samplesize as i32 as u32, compression as u32, numbytes as u32, numframes as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w (2,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x203C, 0x0B4C, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBSignInDevice`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBSignInDevice(refnum: INTEGER, name: ConstStringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBSignInDevice")] fn SPBSignInDevice(refnum: INTEGER, name: ConstStringPtr) -> u32; }
    let __r = SPBSignInDevice(refnum, name);
    __r as OSErr
}
/// `SPBSignInDevice`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBSignInDevice(refnum: INTEGER, name: ConstStringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x030C, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        a1 = in(reg) name as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBSignOutDevice`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBSignOutDevice(refnum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBSignOutDevice")] fn SPBSignOutDevice(refnum: INTEGER) -> u32; }
    let __r = SPBSignOutDevice(refnum);
    __r as OSErr
}
/// `SPBSignOutDevice`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBSignOutDevice(refnum: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x203C, 0x0110, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBGetIndexedDevice`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBGetIndexedDevice(count: INTEGER, name: ConstStringPtr, deviceiconhandlep: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBGetIndexedDevice")] fn SPBGetIndexedDevice(count: INTEGER, name: ConstStringPtr, deviceiconhandlep: *mut Handle) -> u32; }
    let __r = SPBGetIndexedDevice(count, name, deviceiconhandlep);
    __r as OSErr
}
/// `SPBGetIndexedDevice`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBGetIndexedDevice(count: INTEGER, name: ConstStringPtr, deviceiconhandlep: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0514, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) count as u16,
        a1 = in(reg) name as usize as u32,
        a2 = in(reg) deviceiconhandlep as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBMillisecondsToBytes`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBMillisecondsToBytes(refnum: LONGINT, millip: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBMillisecondsToBytes")] fn SPBMillisecondsToBytes(refnum: LONGINT, millip: *mut LONGINT) -> u32; }
    let __r = SPBMillisecondsToBytes(refnum, millip);
    __r as OSErr
}
/// `SPBMillisecondsToBytes`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBMillisecondsToBytes(refnum: LONGINT, millip: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0440, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        a1 = in(reg) millip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SPBBytesToMilliseconds`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SPBBytesToMilliseconds(refnum: LONGINT, bytecountp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SPBBytesToMilliseconds")] fn SPBBytesToMilliseconds(refnum: LONGINT, bytecountp: *mut LONGINT) -> u32; }
    let __r = SPBBytesToMilliseconds(refnum, bytecountp);
    __r as OSErr
}
/// `SPBBytesToMilliseconds`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SPBBytesToMilliseconds(refnum: LONGINT, bytecountp: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0444, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refnum as u32,
        a1 = in(reg) bytecountp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSysBeepVolume`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSysBeepVolume(levelp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSysBeepVolume")] fn GetSysBeepVolume(levelp: *mut LONGINT) -> u32; }
    let __r = GetSysBeepVolume(levelp);
    __r as OSErr
}
/// `GetSysBeepVolume`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSysBeepVolume(levelp: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0224, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) levelp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetSysBeepVolume`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSysBeepVolume(level: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSysBeepVolume")] fn SetSysBeepVolume(level: LONGINT) -> u32; }
    let __r = SetSysBeepVolume(level);
    __r as OSErr
}
/// `SetSysBeepVolume`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSysBeepVolume(level: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0228, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) level as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDefaultOutputVolume`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDefaultOutputVolume(levelp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDefaultOutputVolume")] fn GetDefaultOutputVolume(levelp: *mut LONGINT) -> u32; }
    let __r = GetDefaultOutputVolume(levelp);
    __r as OSErr
}
/// `GetDefaultOutputVolume`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDefaultOutputVolume(levelp: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x022C, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) levelp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDefaultOutputVolume`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDefaultOutputVolume(level: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDefaultOutputVolume")] fn SetDefaultOutputVolume(level: LONGINT) -> u32; }
    let __r = SetDefaultOutputVolume(level);
    __r as OSErr
}
/// `SetDefaultOutputVolume`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDefaultOutputVolume(level: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0230, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) level as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSoundHeaderOffset`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSoundHeaderOffset(sndHandle: Handle, offset: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSoundHeaderOffset")] fn GetSoundHeaderOffset(sndHandle: Handle, offset: *mut LONGINT) -> u32; }
    let __r = GetSoundHeaderOffset(sndHandle, offset);
    __r as OSErr
}
/// `GetSoundHeaderOffset`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSoundHeaderOffset(sndHandle: Handle, offset: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0404, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sndHandle as usize as u32,
        a1 = in(reg) offset as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnsignedFixedMulDiv`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnsignedFixedMulDiv")] pub fn UnsignedFixedMulDiv(value: UnsignedFixed, multiplier: UnsignedFixed, divisor: UnsignedFixed) -> UnsignedFixed;
}
/// `UnsignedFixedMulDiv`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnsignedFixedMulDiv(value: UnsignedFixed, multiplier: UnsignedFixed, divisor: UnsignedFixed) -> UnsignedFixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x060C, 0x0018, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) value as u32,
        a1 = in(reg) multiplier as u32,
        a2 = in(reg) divisor as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as UnsignedFixed
}

/// `GetCompressionInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCompressionInfo(compressionID: INTEGER, format: OSType, numChannels: INTEGER, sampleSize: INTEGER, cp: CompressionInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCompressionInfo")] fn GetCompressionInfo(compressionID: INTEGER, format: OSType, numChannels: INTEGER, sampleSize: INTEGER, cp: CompressionInfoPtr) -> u32; }
    let __r = GetCompressionInfo(compressionID, format, numChannels, sampleSize, cp);
    __r as OSErr
}
/// `GetCompressionInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCompressionInfo(compressionID: INTEGER, format: OSType, numChannels: INTEGER, sampleSize: INTEGER, cp: CompressionInfoPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x203C, 0x0710, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) compressionID as u16,
        a1 = in(reg) format as u32,
        a2 = in(reg) numChannels as u16,
        a3 = in(reg) sampleSize as u16,
        a4 = in(reg) cp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetSoundPreference`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSoundPreference(theType: OSType, name: ConstStringPtr, settings: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSoundPreference")] fn SetSoundPreference(theType: OSType, name: ConstStringPtr, settings: Handle) -> u32; }
    let __r = SetSoundPreference(theType, name, settings);
    __r as OSErr
}
/// `SetSoundPreference`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSoundPreference(theType: OSType, name: ConstStringPtr, settings: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0634, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theType as u32,
        a1 = in(reg) name as usize as u32,
        a2 = in(reg) settings as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSoundPreference`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSoundPreference(theType: OSType, name: ConstStringPtr, settings: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSoundPreference")] fn GetSoundPreference(theType: OSType, name: ConstStringPtr, settings: Handle) -> u32; }
    let __r = GetSoundPreference(theType, name, settings);
    __r as OSErr
}
/// `GetSoundPreference`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSoundPreference(theType: OSType, name: ConstStringPtr, settings: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0638, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theType as u32,
        a1 = in(reg) name as usize as u32,
        a2 = in(reg) settings as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndGetInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndGetInfo(chan: SndChannelPtr, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndGetInfo")] fn SndGetInfo(chan: SndChannelPtr, selector: OSType, infoPtr: *mut c_void) -> u32; }
    let __r = SndGetInfo(chan, selector, infoPtr);
    __r as OSErr
}
/// `SndGetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndGetInfo(chan: SndChannelPtr, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x063C, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndSetInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndSetInfo(chan: SndChannelPtr, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndSetInfo")] fn SndSetInfo(chan: SndChannelPtr, selector: OSType, infoPtr: *mut c_void) -> u32; }
    let __r = SndSetInfo(chan, selector, infoPtr);
    __r as OSErr
}
/// `SndSetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndSetInfo(chan: SndChannelPtr, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0640, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndPlay` (trap `0xA805`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndPlay(chanp: SndChannelPtr, sndh: Handle, async_: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndPlay")] fn SndPlay(chanp: SndChannelPtr, sndh: Handle, async_: Boolean) -> u32; }
    let __r = SndPlay(chanp, sndh, async_);
    __r as OSErr
}
/// `SndPlay` (trap `0xA805`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndPlay(chanp: SndChannelPtr, sndh: Handle, async_: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xA805",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg) sndh as usize as u32,
        a2 = in(reg_data) async_ as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndNewChannel` (trap `0xA807`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndNewChannel(chanpp: *mut SndChannelPtr, synth: INTEGER, init: LONGINT, userroutinep: SndCallbackUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndNewChannel")] fn SndNewChannel(chanpp: *mut SndChannelPtr, synth: INTEGER, init: LONGINT, userroutinep: SndCallbackUPP) -> u32; }
    let __r = SndNewChannel(chanpp, synth, init, userroutinep);
    __r as OSErr
}
/// `SndNewChannel` (trap `0xA807`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndNewChannel(chanpp: *mut SndChannelPtr, synth: INTEGER, init: LONGINT, userroutinep: SndCallbackUPP) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA807",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanpp as usize as u32,
        a1 = in(reg) synth as u16,
        a2 = in(reg) init as u32,
        a3 = in(reg) userroutinep as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndAddModifier` (trap `0xA802`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndAddModifier(chanp: SndChannelPtr, mod_: ProcPtr, id: INTEGER, init: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndAddModifier")] fn SndAddModifier(chanp: SndChannelPtr, mod_: ProcPtr, id: INTEGER, init: LONGINT) -> u32; }
    let __r = SndAddModifier(chanp, mod_, id, init);
    __r as OSErr
}
/// `SndAddModifier` (trap `0xA802`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndAddModifier(chanp: SndChannelPtr, mod_: ProcPtr, id: INTEGER, init: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0xA802",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(mod_),
        a2 = in(reg) id as u16,
        a3 = in(reg) init as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndDoCommand` (trap `0xA803`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndDoCommand(chanp: SndChannelPtr, cmdp: *mut SndCommand, nowait: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndDoCommand")] fn SndDoCommand(chanp: SndChannelPtr, cmdp: *mut SndCommand, nowait: Boolean) -> u32; }
    let __r = SndDoCommand(chanp, cmdp, nowait);
    __r as OSErr
}
/// `SndDoCommand` (trap `0xA803`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndDoCommand(chanp: SndChannelPtr, cmdp: *mut SndCommand, nowait: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xA803",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg) cmdp as usize as u32,
        a2 = in(reg_data) nowait as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndDoImmediate` (trap `0xA804`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndDoImmediate(chanp: SndChannelPtr, cmdp: *mut SndCommand) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndDoImmediate")] fn SndDoImmediate(chanp: SndChannelPtr, cmdp: *mut SndCommand) -> u32; }
    let __r = SndDoImmediate(chanp, cmdp);
    __r as OSErr
}
/// `SndDoImmediate` (trap `0xA804`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndDoImmediate(chanp: SndChannelPtr, cmdp: *mut SndCommand) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA804",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg) cmdp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndControl` (trap `0xA806`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndControl(id: INTEGER, cmdp: *mut SndCommand) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndControl")] fn SndControl(id: INTEGER, cmdp: *mut SndCommand) -> u32; }
    let __r = SndControl(id, cmdp);
    __r as OSErr
}
/// `SndControl` (trap `0xA806`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndControl(id: INTEGER, cmdp: *mut SndCommand) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xA806",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as u16,
        a1 = in(reg) cmdp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SndDisposeChannel` (trap `0xA801`), from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SndDisposeChannel(chanp: SndChannelPtr, quitnow: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SndDisposeChannel")] fn SndDisposeChannel(chanp: SndChannelPtr, quitnow: Boolean) -> u32; }
    let __r = SndDisposeChannel(chanp, quitnow);
    __r as OSErr
}
/// `SndDisposeChannel` (trap `0xA801`), from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndDisposeChannel(chanp: SndChannelPtr, quitnow: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0xA801",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chanp as usize as u32,
        a1 = in(reg_data) quitnow as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FinaleUnknown1`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FinaleUnknown1() {
    ::core::arch::asm!(
        ".short 0x7000, 0xA800",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FinaleUnknown2`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FinaleUnknown2(arg0: ResType, arg1: LONGINT, arg2: Ptr, arg3: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0004, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as u32,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DirectorUnknown3`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DirectorUnknown3() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7004, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

/// `DirectorUnknown4`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DirectorUnknown4(arg0: ResType, arg1: INTEGER, arg2: Ptr, arg3: Ptr) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x001C, 0x0004, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) arg0 as u32,
        a1 = in(reg) arg1 as u16,
        a2 = in(reg) arg2 as usize as u32,
        a3 = in(reg) arg3 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `SndDispVersion`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SndDispVersion(dispatchID: INTEGER) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7000, 0xA800",
        "move.l (%sp)+, %d0",
        a0 = in(reg) dispatchID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `GetSoundOutputInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSoundOutputInfo(outputDevice: Component, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSoundOutputInfo")] fn GetSoundOutputInfo(outputDevice: Component, selector: OSType, infoPtr: *mut c_void) -> u32; }
    let __r = GetSoundOutputInfo(outputDevice, selector, infoPtr);
    __r as OSErr
}
/// `GetSoundOutputInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSoundOutputInfo(outputDevice: Component, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0644, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) outputDevice as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetSoundOutputInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSoundOutputInfo(outputDevice: Component, selector: OSType, infoPtr: *const c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSoundOutputInfo")] fn SetSoundOutputInfo(outputDevice: Component, selector: OSType, infoPtr: *const c_void) -> u32; }
    let __r = SetSoundOutputInfo(outputDevice, selector, infoPtr);
    __r as OSErr
}
/// `SetSoundOutputInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSoundOutputInfo(outputDevice: Component, selector: OSType, infoPtr: *const c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0648, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) outputDevice as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCompressionName`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCompressionName(compressionType: OSType, compressionName: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCompressionName")] fn GetCompressionName(compressionType: OSType, compressionName: *mut Byte) -> u32; }
    let __r = GetCompressionName(compressionType, compressionName);
    __r as OSErr
}
/// `GetCompressionName`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCompressionName(compressionType: OSType, compressionName: *mut Byte) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x044C, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) compressionType as u32,
        a1 = in(reg) compressionName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterOpen`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterOpen(inputFormat: *const SoundComponentData, outputFormat: *const SoundComponentData, sc: *mut SoundConverter) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterOpen")] fn SoundConverterOpen(inputFormat: *const SoundComponentData, outputFormat: *const SoundComponentData, sc: *mut SoundConverter) -> u32; }
    let __r = SoundConverterOpen(inputFormat, outputFormat, sc);
    __r as OSErr
}
/// `SoundConverterOpen`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterOpen(inputFormat: *const SoundComponentData, outputFormat: *const SoundComponentData, sc: *mut SoundConverter) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0650, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inputFormat as usize as u32,
        a1 = in(reg) outputFormat as usize as u32,
        a2 = in(reg) sc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterClose`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterClose(sc: SoundConverter) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterClose")] fn SoundConverterClose(sc: SoundConverter) -> u32; }
    let __r = SoundConverterClose(sc);
    __r as OSErr
}
/// `SoundConverterClose`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterClose(sc: SoundConverter) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0254, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterGetBufferSizes`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterGetBufferSizes(sc: SoundConverter, inputBytesTarget: u32, inputFrames: *mut u32, inputBytes: *mut u32, outputBytes: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterGetBufferSizes")] fn SoundConverterGetBufferSizes(sc: SoundConverter, inputBytesTarget: u32, inputFrames: *mut u32, inputBytes: *mut u32, outputBytes: *mut u32) -> u32; }
    let __r = SoundConverterGetBufferSizes(sc, inputBytesTarget, inputFrames, inputBytes, outputBytes);
    __r as OSErr
}
/// `SoundConverterGetBufferSizes`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterGetBufferSizes(sc: SoundConverter, inputBytesTarget: u32, inputFrames: *mut u32, inputBytes: *mut u32, outputBytes: *mut u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x203C, 0x0A58, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        a1 = in(reg) inputBytesTarget as u32,
        a2 = in(reg) inputFrames as usize as u32,
        a3 = in(reg) inputBytes as usize as u32,
        a4 = in(reg) outputBytes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterBeginConversion`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterBeginConversion(sc: SoundConverter) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterBeginConversion")] fn SoundConverterBeginConversion(sc: SoundConverter) -> u32; }
    let __r = SoundConverterBeginConversion(sc);
    __r as OSErr
}
/// `SoundConverterBeginConversion`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterBeginConversion(sc: SoundConverter) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x025C, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterConvertBuffer`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterConvertBuffer(sc: SoundConverter, inputPtr: *const c_void, inputFrames: u32, outputPtr: *mut c_void, outputFrames: *mut u32, outputBytes: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterConvertBuffer")] fn SoundConverterConvertBuffer(sc: SoundConverter, inputPtr: *const c_void, inputFrames: u32, outputPtr: *mut c_void, outputFrames: *mut u32, outputBytes: *mut u32) -> u32; }
    let __r = SoundConverterConvertBuffer(sc, inputPtr, inputFrames, outputPtr, outputFrames, outputBytes);
    __r as OSErr
}
/// `SoundConverterConvertBuffer`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterConvertBuffer(sc: SoundConverter, inputPtr: *const c_void, inputFrames: u32, outputPtr: *mut c_void, outputFrames: *mut u32, outputBytes: *mut u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x203C, 0x0C60, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        a1 = in(reg) inputPtr as usize as u32,
        a2 = in(reg) inputFrames as u32,
        a3 = in(reg) outputPtr as usize as u32,
        a4 = in(reg) outputFrames as usize as u32,
        a5 = in(reg) outputBytes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterEndConversion`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterEndConversion(sc: SoundConverter, outputPtr: *mut c_void, outputFrames: *mut u32, outputBytes: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterEndConversion")] fn SoundConverterEndConversion(sc: SoundConverter, outputPtr: *mut c_void, outputFrames: *mut u32, outputBytes: *mut u32) -> u32; }
    let __r = SoundConverterEndConversion(sc, outputPtr, outputFrames, outputBytes);
    __r as OSErr
}
/// `SoundConverterEndConversion`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterEndConversion(sc: SoundConverter, outputPtr: *mut c_void, outputFrames: *mut u32, outputBytes: *mut u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0864, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        a1 = in(reg) outputPtr as usize as u32,
        a2 = in(reg) outputFrames as usize as u32,
        a3 = in(reg) outputBytes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterGetInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterGetInfo(sc: SoundConverter, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterGetInfo")] fn SoundConverterGetInfo(sc: SoundConverter, selector: OSType, infoPtr: *mut c_void) -> u32; }
    let __r = SoundConverterGetInfo(sc, selector, infoPtr);
    __r as OSErr
}
/// `SoundConverterGetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterGetInfo(sc: SoundConverter, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0668, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterSetInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterSetInfo(sc: SoundConverter, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterSetInfo")] fn SoundConverterSetInfo(sc: SoundConverter, selector: OSType, infoPtr: *mut c_void) -> u32; }
    let __r = SoundConverterSetInfo(sc, selector, infoPtr);
    __r as OSErr
}
/// `SoundConverterSetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterSetInfo(sc: SoundConverter, selector: OSType, infoPtr: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x066C, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sc as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundConverterFillBuffer`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundConverterFillBuffer(sc: SoundConverter, fillBufferDataUPP: SoundConverterFillBufferDataUPP, fillBufferDataRefCon: *mut c_void, outputBuffer: *mut c_void, outputBufferByteSize: u32, bytesWritten: *mut u32, framesWritten: *mut u32, outputFlags: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundConverterFillBuffer")] fn SoundConverterFillBuffer(sc: SoundConverter, fillBufferDataUPP: SoundConverterFillBufferDataUPP, fillBufferDataRefCon: *mut c_void, outputBuffer: *mut c_void, outputBufferByteSize: u32, bytesWritten: *mut u32, framesWritten: *mut u32, outputFlags: *mut u32) -> u32; }
    let __r = SoundConverterFillBuffer(sc, fillBufferDataUPP, fillBufferDataRefCon, outputBuffer, outputBufferByteSize, bytesWritten, framesWritten, outputFlags);
    __r as OSErr
}
/// `SoundConverterFillBuffer`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundConverterFillBuffer(sc: SoundConverter, fillBufferDataUPP: SoundConverterFillBufferDataUPP, fillBufferDataRefCon: *mut c_void, outputBuffer: *mut c_void, outputBufferByteSize: u32, bytesWritten: *mut u32, framesWritten: *mut u32, outputFlags: *mut u32) -> OSErr {
    let __a: [u32; 8] = [sc as usize as u32, fillBufferDataUPP as usize as u32, fillBufferDataRefCon as usize as u32, outputBuffer as usize as u32, outputBufferByteSize as u32, bytesWritten as usize as u32, framesWritten as usize as u32, outputFlags as usize as u32];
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
        ".short 0x203C, 0x1078, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundManagerGetInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundManagerGetInfo(selector: OSType, infoPtr: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundManagerGetInfo")] fn SoundManagerGetInfo(selector: OSType, infoPtr: *mut c_void) -> u32; }
    let __r = SoundManagerGetInfo(selector, infoPtr);
    __r as OSErr
}
/// `SoundManagerGetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundManagerGetInfo(selector: OSType, infoPtr: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x047C, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) selector as u32,
        a1 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SoundManagerSetInfo`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SoundManagerSetInfo(selector: OSType, infoPtr: *const c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundManagerSetInfo")] fn SoundManagerSetInfo(selector: OSType, infoPtr: *const c_void) -> u32; }
    let __r = SoundManagerSetInfo(selector, infoPtr);
    __r as OSErr
}
/// `SoundManagerSetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundManagerSetInfo(selector: OSType, infoPtr: *const c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0480, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) selector as u32,
        a1 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ParseAIFFHeader`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ParseAIFFHeader(refNum: INTEGER, sndInfo: *mut SoundComponentData, numFrames: *mut u32, dataOffset: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ParseAIFFHeader")] fn ParseAIFFHeader(refNum: INTEGER, sndInfo: *mut SoundComponentData, numFrames: *mut u32, dataOffset: *mut u32) -> u32; }
    let __r = ParseAIFFHeader(refNum, sndInfo, numFrames, dataOffset);
    __r as OSErr
}
/// `ParseAIFFHeader`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ParseAIFFHeader(refNum: INTEGER, sndInfo: *mut SoundComponentData, numFrames: *mut u32, dataOffset: *mut u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0758, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) sndInfo as usize as u32,
        a2 = in(reg) numFrames as usize as u32,
        a3 = in(reg) dataOffset as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ParseSndHeader`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ParseSndHeader(sndHandle: Handle, sndInfo: *mut SoundComponentData, numFrames: *mut u32, dataOffset: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ParseSndHeader")] fn ParseSndHeader(sndHandle: Handle, sndInfo: *mut SoundComponentData, numFrames: *mut u32, dataOffset: *mut u32) -> u32; }
    let __r = ParseSndHeader(sndHandle, sndInfo, numFrames, dataOffset);
    __r as OSErr
}
/// `ParseSndHeader`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ParseSndHeader(sndHandle: Handle, sndInfo: *mut SoundComponentData, numFrames: *mut u32, dataOffset: *mut u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x085C, 0x0014, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) sndHandle as usize as u32,
        a1 = in(reg) sndInfo as usize as u32,
        a2 = in(reg) numFrames as usize as u32,
        a3 = in(reg) dataOffset as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `OpenMixerSoundComponent`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenMixerSoundComponent(outputDescription: SoundComponentDataPtr, outputFlags: i32, mixerComponent: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenMixerSoundComponent")] fn OpenMixerSoundComponent(outputDescription: SoundComponentDataPtr, outputFlags: i32, mixerComponent: *mut ComponentInstance) -> u32; }
    let __r = OpenMixerSoundComponent(outputDescription, outputFlags, mixerComponent);
    __r as OSErr
}
/// `OpenMixerSoundComponent`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenMixerSoundComponent(outputDescription: SoundComponentDataPtr, outputFlags: i32, mixerComponent: *mut ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0614, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) outputDescription as usize as u32,
        a1 = in(reg) outputFlags as u32,
        a2 = in(reg) mixerComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseMixerSoundComponent`, from the SDK's `SoundMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseMixerSoundComponent(ci: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseMixerSoundComponent")] fn CloseMixerSoundComponent(ci: ComponentInstance) -> u32; }
    let __r = CloseMixerSoundComponent(ci);
    __r as OSErr
}
/// `CloseMixerSoundComponent`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseMixerSoundComponent(ci: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0218, 0x0018, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentInitOutputDevice`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentInitOutputDevice")] pub fn SoundComponentInitOutputDevice(ti: ComponentInstance, actions: i32) -> ComponentResult;
}
/// `SoundComponentInitOutputDevice`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentInitOutputDevice(ti: ComponentInstance, actions: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) actions as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentSetSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentSetSource")] pub fn SoundComponentSetSource(ti: ComponentInstance, sourceID: SoundSource, source: ComponentInstance) -> ComponentResult;
}
/// `SoundComponentSetSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentSetSource(ti: ComponentInstance, sourceID: SoundSource, source: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        a2 = in(reg) source as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentGetSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentGetSource")] pub fn SoundComponentGetSource(ti: ComponentInstance, sourceID: SoundSource, source: *mut ComponentInstance) -> ComponentResult;
}
/// `SoundComponentGetSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentGetSource(ti: ComponentInstance, sourceID: SoundSource, source: *mut ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        a2 = in(reg) source as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentGetSourceData`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentGetSourceData")] pub fn SoundComponentGetSourceData(ti: ComponentInstance, sourceData: *mut SoundComponentDataPtr) -> ComponentResult;
}
/// `SoundComponentGetSourceData`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentGetSourceData(ti: ComponentInstance, sourceData: *mut SoundComponentDataPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentSetOutput`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentSetOutput")] pub fn SoundComponentSetOutput(ti: ComponentInstance, requested: SoundComponentDataPtr, actual: *mut SoundComponentDataPtr) -> ComponentResult;
}
/// `SoundComponentSetOutput`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentSetOutput(ti: ComponentInstance, requested: SoundComponentDataPtr, actual: *mut SoundComponentDataPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) requested as usize as u32,
        a2 = in(reg) actual as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentAddSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentAddSource")] pub fn SoundComponentAddSource(ti: ComponentInstance, sourceID: *mut SoundSource) -> ComponentResult;
}
/// `SoundComponentAddSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentAddSource(ti: ComponentInstance, sourceID: *mut SoundSource) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentRemoveSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentRemoveSource")] pub fn SoundComponentRemoveSource(ti: ComponentInstance, sourceID: SoundSource) -> ComponentResult;
}
/// `SoundComponentRemoveSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentRemoveSource(ti: ComponentInstance, sourceID: SoundSource) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentGetInfo`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentGetInfo")] pub fn SoundComponentGetInfo(ti: ComponentInstance, sourceID: SoundSource, selector: OSType, infoPtr: *mut c_void) -> ComponentResult;
}
/// `SoundComponentGetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentGetInfo(ti: ComponentInstance, sourceID: SoundSource, selector: OSType, infoPtr: *mut c_void) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0103, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        a2 = in(reg) selector as u32,
        a3 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentSetInfo`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentSetInfo")] pub fn SoundComponentSetInfo(ti: ComponentInstance, sourceID: SoundSource, selector: OSType, infoPtr: *mut c_void) -> ComponentResult;
}
/// `SoundComponentSetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentSetInfo(ti: ComponentInstance, sourceID: SoundSource, selector: OSType, infoPtr: *mut c_void) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0104, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        a2 = in(reg) selector as u32,
        a3 = in(reg) infoPtr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentStartSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentStartSource")] pub fn SoundComponentStartSource(ti: ComponentInstance, count: INTEGER, sources: *mut SoundSource) -> ComponentResult;
}
/// `SoundComponentStartSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentStartSource(ti: ComponentInstance, count: INTEGER, sources: *mut SoundSource) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0105, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) count as u16,
        a2 = in(reg) sources as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentStopSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentStopSource")] pub fn SoundComponentStopSource(ti: ComponentInstance, count: INTEGER, sources: *mut SoundSource) -> ComponentResult;
}
/// `SoundComponentStopSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentStopSource(ti: ComponentInstance, count: INTEGER, sources: *mut SoundSource) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0106, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) count as u16,
        a2 = in(reg) sources as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentPauseSource`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentPauseSource")] pub fn SoundComponentPauseSource(ti: ComponentInstance, count: INTEGER, sources: *mut SoundSource) -> ComponentResult;
}
/// `SoundComponentPauseSource`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentPauseSource(ti: ComponentInstance, count: INTEGER, sources: *mut SoundSource) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0107, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) count as u16,
        a2 = in(reg) sources as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SoundComponentPlaySourceBuffer`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SoundComponentPlaySourceBuffer")] pub fn SoundComponentPlaySourceBuffer(ti: ComponentInstance, sourceID: SoundSource, pb: SoundParamBlockPtr, actions: i32) -> ComponentResult;
}
/// `SoundComponentPlaySourceBuffer`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SoundComponentPlaySourceBuffer(ti: ComponentInstance, sourceID: SoundSource, pb: SoundParamBlockPtr, actions: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0108, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ti as usize as u32,
        a1 = in(reg) sourceID as usize as u32,
        a2 = in(reg) pb as usize as u32,
        a3 = in(reg) actions as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioGetVolume`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioGetVolume")] pub fn AudioGetVolume(ac: ComponentInstance, whichChannel: INTEGER, volume: *mut ShortFixed) -> ComponentResult;
}
/// `AudioGetVolume`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AudioGetVolume(ac: ComponentInstance, whichChannel: INTEGER, volume: *mut ShortFixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0000, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ac as usize as u32,
        a1 = in(reg) whichChannel as u16,
        a2 = in(reg) volume as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioSetVolume`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioSetVolume")] pub fn AudioSetVolume(ac: ComponentInstance, whichChannel: INTEGER, volume: ShortFixed) -> ComponentResult;
}
/// `AudioSetVolume`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AudioSetVolume(ac: ComponentInstance, whichChannel: INTEGER, volume: ShortFixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ac as usize as u32,
        a1 = in(reg) whichChannel as u16,
        a2 = in(reg) volume as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioGetMute`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioGetMute")] pub fn AudioGetMute(ac: ComponentInstance, whichChannel: INTEGER, mute: *mut INTEGER) -> ComponentResult;
}
/// `AudioGetMute`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AudioGetMute(ac: ComponentInstance, whichChannel: INTEGER, mute: *mut INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ac as usize as u32,
        a1 = in(reg) whichChannel as u16,
        a2 = in(reg) mute as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioSetMute`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioSetMute")] pub fn AudioSetMute(ac: ComponentInstance, whichChannel: INTEGER, mute: INTEGER) -> ComponentResult;
}
/// `AudioSetMute`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AudioSetMute(ac: ComponentInstance, whichChannel: INTEGER, mute: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ac as usize as u32,
        a1 = in(reg) whichChannel as u16,
        a2 = in(reg) mute as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioSetToDefaults`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioSetToDefaults")] pub fn AudioSetToDefaults(ac: ComponentInstance) -> ComponentResult;
}
/// `AudioSetToDefaults`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AudioSetToDefaults(ac: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ac as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioGetInfo`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioGetInfo")] pub fn AudioGetInfo(ac: ComponentInstance, info: AudioInfoPtr) -> ComponentResult;
}
/// `AudioGetInfo`, from the SDK's `SoundMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AudioGetInfo(ac: ComponentInstance, info: AudioInfoPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ac as usize as u32,
        a1 = in(reg) info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioGetBass`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioGetBass")] pub fn AudioGetBass(ac: ComponentInstance, whichChannel: SInt16, bass: *mut SInt16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioGetOutputDevice`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioGetOutputDevice")] pub fn AudioGetOutputDevice(ac: ComponentInstance, outputDevice: *mut Component) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioGetTreble`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioGetTreble")] pub fn AudioGetTreble(ac: ComponentInstance, whichChannel: SInt16, Treble: *mut SInt16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioMuteOnEvent`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioMuteOnEvent")] pub fn AudioMuteOnEvent(ac: ComponentInstance, muteOnEvent: SInt16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioSetBass`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioSetBass")] pub fn AudioSetBass(ac: ComponentInstance, whichChannel: SInt16, bass: SInt16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AudioSetTreble`, from the SDK's `SoundMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AudioSetTreble")] pub fn AudioSetTreble(ac: ComponentInstance, whichChannel: SInt16, Treble: SInt16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpConfigureSpeakerSetup`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpConfigureSpeakerSetup")] pub fn SSpConfigureSpeakerSetup(inEventProcPtr: SSpEventProcPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_New`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_New")] pub fn SSpListener_New(outListenerReference: *mut SSpListenerReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_Dispose`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_Dispose")] pub fn SSpListener_Dispose(inListenerReference: SSpListenerReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetMedium`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetMedium")] pub fn SSpListener_GetMedium(inListenerReference: SSpListenerReference, outMedium: *mut UInt32, outHumidity: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetMedium`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetMedium")] pub fn SSpListener_SetMedium(inListenerReference: SSpListenerReference, inMedium: UInt32, inHumidity: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetReverb`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetReverb")] pub fn SSpListener_GetReverb(inListenerReference: SSpListenerReference, outRoomSize: *mut f32, outRoomReflectivity: *mut f32, outReverbAttenuation: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetReverb`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetReverb")] pub fn SSpListener_SetReverb(inListenerReference: SSpListenerReference, inRoomSize: f32, inRoomReflectivity: f32, inReverbAttenuation: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetMetersPerUnit`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetMetersPerUnit")] pub fn SSpListener_GetMetersPerUnit(inListenerReference: SSpListenerReference, outMetersPerUnit: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetMetersPerUnit`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetMetersPerUnit")] pub fn SSpListener_SetMetersPerUnit(inListenerReference: SSpListenerReference, inMetersPerUnit: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_New`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_New")] pub fn SSpSource_New(outSourceReference: *mut SSpSourceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_Dispose`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_Dispose")] pub fn SSpSource_Dispose(inSourceReference: SSpSourceReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_CalcLocalization`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_CalcLocalization")] pub fn SSpSource_CalcLocalization(inSourceReference: SSpSourceReference, inListenerReference: SSpListenerReference, outLocalization: *mut SSpLocalizationData) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpGetCPULoadLimit`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpGetCPULoadLimit")] pub fn SSpGetCPULoadLimit(outCPULoadLimit: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetCPULoad`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetCPULoad")] pub fn SSpSource_GetCPULoad(inSourceReference: SSpSourceReference, outCPULoad: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetCPULoad`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetCPULoad")] pub fn SSpSource_SetCPULoad(inSourceReference: SSpSourceReference, inCPULoad: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetMode`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetMode")] pub fn SSpSource_GetMode(inSourceReference: SSpSourceReference, outMode: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetMode`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetMode")] pub fn SSpSource_SetMode(inSourceReference: SSpSourceReference, inMode: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetReferenceDistance`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetReferenceDistance")] pub fn SSpSource_GetReferenceDistance(inSourceReference: SSpSourceReference, outReferenceDistance: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetReferenceDistance`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetReferenceDistance")] pub fn SSpSource_SetReferenceDistance(inSourceReference: SSpSourceReference, inReferenceDistance: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetSize`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetSize")] pub fn SSpSource_GetSize(inSourceReference: SSpSourceReference, outLength: *mut f32, outWidth: *mut f32, outHeight: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetSize`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetSize")] pub fn SSpSource_SetSize(inSourceReference: SSpSourceReference, inLength: f32, inWidth: f32, inHeight: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetAngularAttenuation`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetAngularAttenuation")] pub fn SSpSource_GetAngularAttenuation(inSourceReference: SSpSourceReference, outConeAngle: *mut f32, outConeAttenuation: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetAngularAttenuation`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetAngularAttenuation")] pub fn SSpSource_SetAngularAttenuation(inSourceReference: SSpSourceReference, inConeAngle: f32, inConeAttenuation: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetActualVelocityfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetActualVelocityfv")] pub fn SSpListener_GetActualVelocityfv(inListenerReference: SSpListenerReference, outVelocity: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetCameraPlacementfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetCameraPlacementfv")] pub fn SSpListener_GetCameraPlacementfv(inListenerReference: SSpListenerReference, outCameraPlacement: *mut f32, outPointOfInterest: *mut f32, outUpVector: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetOrientationfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetOrientationfv")] pub fn SSpListener_GetOrientationfv(inListenerReference: SSpListenerReference, outOrientation: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetPositionfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetPositionfv")] pub fn SSpListener_GetPositionfv(inListenerReference: SSpListenerReference, outPosition: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetTransformfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetTransformfv")] pub fn SSpListener_GetTransformfv(inListenerReference: SSpListenerReference, outTransform: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetUpVectorfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetUpVectorfv")] pub fn SSpListener_GetUpVectorfv(inListenerReference: SSpListenerReference, outUpVector: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_GetVelocityfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_GetVelocityfv")] pub fn SSpListener_GetVelocityfv(inListenerReference: SSpListenerReference, outVelocity: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetCameraPlacementfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetCameraPlacementfv")] pub fn SSpListener_SetCameraPlacementfv(inListenerReference: SSpListenerReference, inCameraLocation: *const f32, inPointOfInterest: *const f32, inUpVector: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetOrientation3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetOrientation3f")] pub fn SSpListener_SetOrientation3f(inListenerReference: SSpListenerReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetOrientationfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetOrientationfv")] pub fn SSpListener_SetOrientationfv(inListenerReference: SSpListenerReference, inOrientation: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetPosition3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetPosition3f")] pub fn SSpListener_SetPosition3f(inListenerReference: SSpListenerReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetPositionfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetPositionfv")] pub fn SSpListener_SetPositionfv(inListenerReference: SSpListenerReference, inPosition: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetTransformfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetTransformfv")] pub fn SSpListener_SetTransformfv(inListenerReference: SSpListenerReference, inTransform: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetUpVector3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetUpVector3f")] pub fn SSpListener_SetUpVector3f(inListenerReference: SSpListenerReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetUpVectorfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetUpVectorfv")] pub fn SSpListener_SetUpVectorfv(inListenerReference: SSpListenerReference, inUpVector: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetVelocity3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetVelocity3f")] pub fn SSpListener_SetVelocity3f(inListenerReference: SSpListenerReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpListener_SetVelocityfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpListener_SetVelocityfv")] pub fn SSpListener_SetVelocityfv(inListenerReference: SSpListenerReference, inVelocity: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetActualVelocityfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetActualVelocityfv")] pub fn SSpSource_GetActualVelocityfv(inSourceReference: SSpSourceReference, outVelocity: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetCameraPlacementfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetCameraPlacementfv")] pub fn SSpSource_GetCameraPlacementfv(inSourceReference: SSpSourceReference, outCameraPlacement: *mut f32, outPointOfInterest: *mut f32, outUpVector: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetOrientationfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetOrientationfv")] pub fn SSpSource_GetOrientationfv(inSourceReference: SSpSourceReference, outOrientation: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetPositionfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetPositionfv")] pub fn SSpSource_GetPositionfv(inSourceReference: SSpSourceReference, outPosition: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetTransformfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetTransformfv")] pub fn SSpSource_GetTransformfv(inSourceReference: SSpSourceReference, outTransform: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetUpVectorfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetUpVectorfv")] pub fn SSpSource_GetUpVectorfv(inSourceReference: SSpSourceReference, outUpVector: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_GetVelocityfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_GetVelocityfv")] pub fn SSpSource_GetVelocityfv(inSourceReference: SSpSourceReference, outVelocity: *mut f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetCameraPlacementfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetCameraPlacementfv")] pub fn SSpSource_SetCameraPlacementfv(inSourceReference: SSpSourceReference, inCameraLocation: *const f32, inPointOfInterest: *const f32, inUpVector: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetOrientation3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetOrientation3f")] pub fn SSpSource_SetOrientation3f(inSourceReference: SSpSourceReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetOrientationfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetOrientationfv")] pub fn SSpSource_SetOrientationfv(inSourceReference: SSpSourceReference, inOrientation: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetPosition3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetPosition3f")] pub fn SSpSource_SetPosition3f(inSourceReference: SSpSourceReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetPositionfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetPositionfv")] pub fn SSpSource_SetPositionfv(inSourceReference: SSpSourceReference, inPosition: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetTransformfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetTransformfv")] pub fn SSpSource_SetTransformfv(inSourceReference: SSpSourceReference, inTransform: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetUpVector3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetUpVector3f")] pub fn SSpSource_SetUpVector3f(inSourceReference: SSpSourceReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetUpVectorfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetUpVectorfv")] pub fn SSpSource_SetUpVectorfv(inSourceReference: SSpSourceReference, inUpVector: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetVelocity3f`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetVelocity3f")] pub fn SSpSource_SetVelocity3f(inSourceReference: SSpSourceReference, inX: f32, inY: f32, inZ: f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SSpSource_SetVelocityfv`, from the SDK's `SoundSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SSpSource_SetVelocityfv")] pub fn SSpSource_SetVelocityfv(inSourceReference: SSpSourceReference, inVelocity: *const f32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpeechManagerVersion`, from the SDK's `SpeechManager`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpeechManagerVersion")] pub fn SpeechManagerVersion() -> NumVersion;
}
/// `SpeechManagerVersion`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpeechManagerVersion() -> NumVersion {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x700C, 0xA800",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ::core::mem::transmute::<u32, NumVersion>(__r)
}

/// `SpeechBusy`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpeechBusy() -> i16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpeechBusy")] fn SpeechBusy() -> u32; }
    let __r = SpeechBusy();
    __r as i16
}
/// `SpeechBusy`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpeechBusy() -> i16 {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x203C, 0x003C, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i16
}

/// `SpeechBusySystemWide`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpeechBusySystemWide() -> i16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpeechBusySystemWide")] fn SpeechBusySystemWide() -> u32; }
    let __r = SpeechBusySystemWide();
    __r as i16
}
/// `SpeechBusySystemWide`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpeechBusySystemWide() -> i16 {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x203C, 0x0040, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i16
}

/// `CountVoices`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountVoices(numVoices: *mut i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountVoices")] fn CountVoices(numVoices: *mut i16) -> u32; }
    let __r = CountVoices(numVoices);
    __r as OSErr
}
/// `CountVoices`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountVoices(numVoices: *mut i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0108, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) numVoices as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeSpeechChannel`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeSpeechChannel(chan: SpeechChannel) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeSpeechChannel")] fn DisposeSpeechChannel(chan: SpeechChannel) -> u32; }
    let __r = DisposeSpeechChannel(chan);
    __r as OSErr
}
/// `DisposeSpeechChannel`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeSpeechChannel(chan: SpeechChannel) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x021C, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SpeakString`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpeakString(textToBeSpoken: ConstStringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpeakString")] fn SpeakString(textToBeSpoken: ConstStringPtr) -> u32; }
    let __r = SpeakString(textToBeSpoken);
    __r as OSErr
}
/// `SpeakString`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpeakString(textToBeSpoken: ConstStringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0220, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) textToBeSpoken as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `StopSpeech`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StopSpeech(chan: SpeechChannel) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StopSpeech")] fn StopSpeech(chan: SpeechChannel) -> u32; }
    let __r = StopSpeech(chan);
    __r as OSErr
}
/// `StopSpeech`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StopSpeech(chan: SpeechChannel) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x022C, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ContinueSpeech`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ContinueSpeech(chan: SpeechChannel) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ContinueSpeech")] fn ContinueSpeech(chan: SpeechChannel) -> u32; }
    let __r = ContinueSpeech(chan);
    __r as OSErr
}
/// `ContinueSpeech`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ContinueSpeech(chan: SpeechChannel) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x203C, 0x0238, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIndVoice`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndVoice(index: i16, voice: *mut VoiceSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndVoice")] fn GetIndVoice(index: i16, voice: *mut VoiceSpec) -> u32; }
    let __r = GetIndVoice(index, voice);
    __r as OSErr
}
/// `GetIndVoice`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndVoice(index: i16, voice: *mut VoiceSpec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x030C, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) index as u16,
        a1 = in(reg) voice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewSpeechChannel`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewSpeechChannel(voice: *mut VoiceSpec, chan: *mut SpeechChannel) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewSpeechChannel")] fn NewSpeechChannel(voice: *mut VoiceSpec, chan: *mut SpeechChannel) -> u32; }
    let __r = NewSpeechChannel(voice, chan);
    __r as OSErr
}
/// `NewSpeechChannel`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewSpeechChannel(voice: *mut VoiceSpec, chan: *mut SpeechChannel) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0418, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) voice as usize as u32,
        a1 = in(reg) chan as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `StopSpeechAt`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StopSpeechAt(chan: SpeechChannel, whereToStop: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StopSpeechAt")] fn StopSpeechAt(chan: SpeechChannel, whereToStop: i32) -> u32; }
    let __r = StopSpeechAt(chan, whereToStop);
    __r as OSErr
}
/// `StopSpeechAt`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StopSpeechAt(chan: SpeechChannel, whereToStop: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0430, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) whereToStop as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PauseSpeechAt`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PauseSpeechAt(chan: SpeechChannel, whereToPause: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PauseSpeechAt")] fn PauseSpeechAt(chan: SpeechChannel, whereToPause: i32) -> u32; }
    let __r = PauseSpeechAt(chan, whereToPause);
    __r as OSErr
}
/// `PauseSpeechAt`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PauseSpeechAt(chan: SpeechChannel, whereToPause: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0434, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) whereToPause as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetSpeechRate`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpeechRate(chan: SpeechChannel, rate: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpeechRate")] fn SetSpeechRate(chan: SpeechChannel, rate: Fixed) -> u32; }
    let __r = SetSpeechRate(chan, rate);
    __r as OSErr
}
/// `SetSpeechRate`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSpeechRate(chan: SpeechChannel, rate: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0444, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) rate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSpeechRate`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSpeechRate(chan: SpeechChannel, rate: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSpeechRate")] fn GetSpeechRate(chan: SpeechChannel, rate: *mut Fixed) -> u32; }
    let __r = GetSpeechRate(chan, rate);
    __r as OSErr
}
/// `GetSpeechRate`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSpeechRate(chan: SpeechChannel, rate: *mut Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0448, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) rate as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetSpeechPitch`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpeechPitch(chan: SpeechChannel, pitch: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpeechPitch")] fn SetSpeechPitch(chan: SpeechChannel, pitch: Fixed) -> u32; }
    let __r = SetSpeechPitch(chan, pitch);
    __r as OSErr
}
/// `SetSpeechPitch`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSpeechPitch(chan: SpeechChannel, pitch: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x044C, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) pitch as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSpeechPitch`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSpeechPitch(chan: SpeechChannel, pitch: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSpeechPitch")] fn GetSpeechPitch(chan: SpeechChannel, pitch: *mut Fixed) -> u32; }
    let __r = GetSpeechPitch(chan, pitch);
    __r as OSErr
}
/// `GetSpeechPitch`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSpeechPitch(chan: SpeechChannel, pitch: *mut Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0450, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) pitch as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UseDictionary`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UseDictionary(chan: SpeechChannel, dictionary: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UseDictionary")] fn UseDictionary(chan: SpeechChannel, dictionary: Handle) -> u32; }
    let __r = UseDictionary(chan, dictionary);
    __r as OSErr
}
/// `UseDictionary`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UseDictionary(chan: SpeechChannel, dictionary: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0460, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) dictionary as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MakeVoiceSpec`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeVoiceSpec(creator: OSType, id: OSType, voice: *mut VoiceSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeVoiceSpec")] fn MakeVoiceSpec(creator: OSType, id: OSType, voice: *mut VoiceSpec) -> u32; }
    let __r = MakeVoiceSpec(creator, id, voice);
    __r as OSErr
}
/// `MakeVoiceSpec`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeVoiceSpec(creator: OSType, id: OSType, voice: *mut VoiceSpec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0604, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) creator as u32,
        a1 = in(reg) id as u32,
        a2 = in(reg) voice as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetVoiceDescription`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetVoiceDescription(voice: *const VoiceSpec, info: *mut VoiceDescription, infoLength: LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVoiceDescription")] fn GetVoiceDescription(voice: *const VoiceSpec, info: *mut VoiceDescription, infoLength: LONGINT) -> u32; }
    let __r = GetVoiceDescription(voice, info, infoLength);
    __r as OSErr
}
