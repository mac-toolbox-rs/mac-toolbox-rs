#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockCancelCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockCancelCallBack")] pub fn ClockCancelCallBack(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult;
}
/// `ClockCancelCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockCancelCallBack(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockRateChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockRateChanged")] pub fn ClockRateChanged(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult;
}
/// `ClockRateChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockRateChanged(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockTimeChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockTimeChanged")] pub fn ClockTimeChanged(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult;
}
/// `ClockTimeChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockTimeChanged(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockSetTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockSetTimeBase")] pub fn ClockSetTimeBase(clock: ComponentInstance, tb: TimeBase) -> ComponentResult;
}
/// `ClockSetTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockSetTimeBase(clock: ComponentInstance, tb: TimeBase) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0008, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) clock as usize as u32,
        a1 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockStartStopChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockStartStopChanged")] pub fn ClockStartStopChanged(aClock: ComponentInstance, cb: QTCallBack, startChanged: Boolean, stopChanged: Boolean) -> ComponentResult;
}
/// `ClockStartStopChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockStartStopChanged(aClock: ComponentInstance, cb: QTCallBack, startChanged: Boolean, stopChanged: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0009, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) cb as usize as u32,
        a2 = in(reg_data) startChanged as u8,
        a3 = in(reg_data) stopChanged as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGInitialize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGInitialize")] pub fn SGInitialize(s: SeqGrabComponent) -> ComponentResult;
}
/// `SGInitialize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGInitialize(s: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetDataOutput`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetDataOutput")] pub fn SGSetDataOutput(s: SeqGrabComponent, movieFile: *mut FSSpec, whereFlags: i32) -> ComponentResult;
}
/// `SGSetDataOutput`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetDataOutput(s: SeqGrabComponent, movieFile: *mut FSSpec, whereFlags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) movieFile as usize as u32,
        a2 = in(reg) whereFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetDataOutput`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetDataOutput")] pub fn SGGetDataOutput(s: SeqGrabComponent, movieFile: *mut FSSpec, whereFlags: *mut i32) -> ComponentResult;
}
/// `SGGetDataOutput`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetDataOutput(s: SeqGrabComponent, movieFile: *mut FSSpec, whereFlags: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) movieFile as usize as u32,
        a2 = in(reg) whereFlags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetGWorld`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetGWorld")] pub fn SGSetGWorld(s: SeqGrabComponent, gp: CGrafPtr, gd: GDHandle) -> ComponentResult;
}
/// `SGSetGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetGWorld(s: SeqGrabComponent, gp: CGrafPtr, gd: GDHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) gp as usize as u32,
        a2 = in(reg) gd as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetGWorld`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetGWorld")] pub fn SGGetGWorld(s: SeqGrabComponent, gp: *mut CGrafPtr, gd: *mut GDHandle) -> ComponentResult;
}
/// `SGGetGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetGWorld(s: SeqGrabComponent, gp: *mut CGrafPtr, gd: *mut GDHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) gp as usize as u32,
        a2 = in(reg) gd as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGNewChannel`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGNewChannel")] pub fn SGNewChannel(s: SeqGrabComponent, channelType: OSType, ref_: *mut SGChannel) -> ComponentResult;
}
/// `SGNewChannel`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGNewChannel(s: SeqGrabComponent, channelType: OSType, ref_: *mut SGChannel) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) channelType as u32,
        a2 = in(reg) ref_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGDisposeChannel`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGDisposeChannel")] pub fn SGDisposeChannel(s: SeqGrabComponent, c: SGChannel) -> ComponentResult;
}
/// `SGDisposeChannel`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGDisposeChannel(s: SeqGrabComponent, c: SGChannel) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGStartPreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGStartPreview")] pub fn SGStartPreview(s: SeqGrabComponent) -> ComponentResult;
}
/// `SGStartPreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGStartPreview(s: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0010, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGStartRecord`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGStartRecord")] pub fn SGStartRecord(s: SeqGrabComponent) -> ComponentResult;
}
/// `SGStartRecord`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGStartRecord(s: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0011, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGIdle`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGIdle")] pub fn SGIdle(s: SeqGrabComponent) -> ComponentResult;
}
/// `SGIdle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGIdle(s: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0012, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGStop`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGStop")] pub fn SGStop(s: SeqGrabComponent) -> ComponentResult;
}
/// `SGStop`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGStop(s: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0013, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPause`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPause")] pub fn SGPause(s: SeqGrabComponent, pause: Byte) -> ComponentResult;
}
/// `SGPause`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPause(s: SeqGrabComponent, pause: Byte) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0014, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg_data) pause as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPrepare`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPrepare")] pub fn SGPrepare(s: SeqGrabComponent, prepareForPreview: Boolean, prepareForRecord: Boolean) -> ComponentResult;
}
/// `SGPrepare`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPrepare(s: SeqGrabComponent, prepareForPreview: Boolean, prepareForRecord: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0015, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg_data) prepareForPreview as u8,
        a2 = in(reg_data) prepareForRecord as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGRelease`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGRelease")] pub fn SGRelease(s: SeqGrabComponent) -> ComponentResult;
}
/// `SGRelease`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGRelease(s: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0016, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetMovie")] pub fn SGGetMovie(s: SeqGrabComponent) -> Movie;
}
/// `SGGetMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetMovie(s: SeqGrabComponent) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0017, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetMaximumRecordTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetMaximumRecordTime")] pub fn SGSetMaximumRecordTime(s: SeqGrabComponent, ticks: u32) -> ComponentResult;
}
/// `SGSetMaximumRecordTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetMaximumRecordTime(s: SeqGrabComponent, ticks: u32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0018, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) ticks as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetMaximumRecordTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetMaximumRecordTime")] pub fn SGGetMaximumRecordTime(s: SeqGrabComponent, ticks: *mut u32) -> ComponentResult;
}
/// `SGGetMaximumRecordTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetMaximumRecordTime(s: SeqGrabComponent, ticks: *mut u32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0019, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) ticks as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetStorageSpaceRemaining`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetStorageSpaceRemaining")] pub fn SGGetStorageSpaceRemaining(s: SeqGrabComponent, bytes: *mut u32) -> ComponentResult;
}
/// `SGGetStorageSpaceRemaining`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetStorageSpaceRemaining(s: SeqGrabComponent, bytes: *mut u32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) bytes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetTimeRemaining`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetTimeRemaining")] pub fn SGGetTimeRemaining(s: SeqGrabComponent, ticksLeft: *mut i32) -> ComponentResult;
}
/// `SGGetTimeRemaining`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetTimeRemaining(s: SeqGrabComponent, ticksLeft: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) ticksLeft as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGrabPict`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGrabPict")] pub fn SGGrabPict(s: SeqGrabComponent, p: *mut PicHandle, bounds: *const Rect, offscreenDepth: INTEGER, grabPictFlags: i32) -> ComponentResult;
}
/// `SGGrabPict`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGrabPict(s: SeqGrabComponent, p: *mut PicHandle, bounds: *const Rect, offscreenDepth: INTEGER, grabPictFlags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x000E, 0x001C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) p as usize as u32,
        a2 = in(reg) bounds as usize as u32,
        a3 = in(reg) offscreenDepth as u16,
        a4 = in(reg) grabPictFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetLastMovieResID`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetLastMovieResID")] pub fn SGGetLastMovieResID(s: SeqGrabComponent, resID: *mut INTEGER) -> ComponentResult;
}
/// `SGGetLastMovieResID`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetLastMovieResID(s: SeqGrabComponent, resID: *mut INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) resID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetFlags")] pub fn SGSetFlags(s: SeqGrabComponent, sgFlags: i32) -> ComponentResult;
}
/// `SGSetFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetFlags(s: SeqGrabComponent, sgFlags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) sgFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetFlags")] pub fn SGGetFlags(s: SeqGrabComponent, sgFlags: *mut i32) -> ComponentResult;
}
/// `SGGetFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetFlags(s: SeqGrabComponent, sgFlags: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x001F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) sgFlags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetDataProc`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetDataProc")] pub fn SGSetDataProc(sg: SeqGrabComponent, proc: SGDataProc, refCon: i32) -> ComponentResult;
}
/// `SGSetDataProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetDataProc(sg: SeqGrabComponent, proc: SGDataProc, refCon: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0020, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) sg as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<SGDataProc, u32>(proc),
        a2 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGNewChannelFromComponent`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGNewChannelFromComponent")] pub fn SGNewChannelFromComponent(s: SeqGrabComponent, newChannel: *mut SGChannel, sgChannelComponent: Component) -> ComponentResult;
}
/// `SGNewChannelFromComponent`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGNewChannelFromComponent(s: SeqGrabComponent, newChannel: *mut SGChannel, sgChannelComponent: Component) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0021, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) newChannel as usize as u32,
        a2 = in(reg) sgChannelComponent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGDisposeDeviceList`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGDisposeDeviceList")] pub fn SGDisposeDeviceList(s: SeqGrabComponent, list: SGDeviceList) -> ComponentResult;
}
/// `SGDisposeDeviceList`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGDisposeDeviceList(s: SeqGrabComponent, list: SGDeviceList) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0022, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAppendDeviceListToMenu`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAppendDeviceListToMenu")] pub fn SGAppendDeviceListToMenu(s: SeqGrabComponent, list: SGDeviceList, mh: MenuHandle) -> ComponentResult;
}
/// `SGAppendDeviceListToMenu`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGAppendDeviceListToMenu(s: SeqGrabComponent, list: SGDeviceList, mh: MenuHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0023, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) list as usize as u32,
        a2 = in(reg) mh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetSettings")] pub fn SGSetSettings(s: SeqGrabComponent, ud: UserData, flags: i32) -> ComponentResult;
}
/// `SGSetSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetSettings(s: SeqGrabComponent, ud: UserData, flags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0024, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) ud as usize as u32,
        a2 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetSettings")] pub fn SGGetSettings(s: SeqGrabComponent, ud: *mut UserData, flags: i32) -> ComponentResult;
}
/// `SGGetSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetSettings(s: SeqGrabComponent, ud: *mut UserData, flags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0025, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) ud as usize as u32,
        a2 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetIndChannel`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetIndChannel")] pub fn SGGetIndChannel(s: SeqGrabComponent, index: INTEGER, ref_: *mut SGChannel, chanType: *mut OSType) -> ComponentResult;
}
/// `SGGetIndChannel`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetIndChannel(s: SeqGrabComponent, index: INTEGER, ref_: *mut SGChannel, chanType: *mut OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0026, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) ref_ as usize as u32,
        a3 = in(reg) chanType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGUpdate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGUpdate")] pub fn SGUpdate(s: SeqGrabComponent, updateRgn: RgnHandle) -> ComponentResult;
}
/// `SGUpdate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGUpdate(s: SeqGrabComponent, updateRgn: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0027, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) updateRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetPause`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetPause")] pub fn SGGetPause(s: SeqGrabComponent, paused: *mut Byte) -> ComponentResult;
}
/// `SGGetPause`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetPause(s: SeqGrabComponent, paused: *mut Byte) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0028, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) paused as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSettingsDialog`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSettingsDialog")] pub fn SGSettingsDialog(s: SeqGrabComponent, c: SGChannel, numPanels: INTEGER, panelList: *mut Component, flags: i32, proc: SGModalFilterProcPtr, procRefNum: i32) -> ComponentResult;
}
/// `SGSettingsDialog`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSettingsDialog(s: SeqGrabComponent, c: SGChannel, numPanels: INTEGER, panelList: *mut Component, flags: i32, proc: SGModalFilterProcPtr, procRefNum: i32) -> ComponentResult {
    let __a: [u32; 7] = [s as usize as u32, c as usize as u32, numPanels as i32 as u32, panelList as usize as u32, flags as u32, ::core::mem::transmute::<SGModalFilterProcPtr, u32>(proc), procRefNum as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x2F3C, 0x0016, 0x0029, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetAlignmentProc`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetAlignmentProc")] pub fn SGGetAlignmentProc(s: SeqGrabComponent, alignmentProc: AlignmentProcRecordPtr) -> ComponentResult;
}
/// `SGGetAlignmentProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetAlignmentProc(s: SeqGrabComponent, alignmentProc: AlignmentProcRecordPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x002A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) alignmentProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelSettings")] pub fn SGSetChannelSettings(s: SeqGrabComponent, c: SGChannel, ud: UserData, flags: i32) -> ComponentResult;
}
/// `SGSetChannelSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelSettings(s: SeqGrabComponent, c: SGChannel, ud: UserData, flags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x002B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) ud as usize as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelSettings")] pub fn SGGetChannelSettings(s: SeqGrabComponent, c: SGChannel, ud: *mut UserData, flags: i32) -> ComponentResult;
}
/// `SGGetChannelSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelSettings(s: SeqGrabComponent, c: SGChannel, ud: *mut UserData, flags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x002C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) ud as usize as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGWriteMovieData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGWriteMovieData")] pub fn SGWriteMovieData(s: SeqGrabComponent, c: SGChannel, p: Ptr, len: i32, offset: *mut i32) -> ComponentResult;
}
/// `SGWriteMovieData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGWriteMovieData(s: SeqGrabComponent, c: SGChannel, p: Ptr, len: i32, offset: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0100, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) p as usize as u32,
        a3 = in(reg) len as u32,
        a4 = in(reg) offset as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAddFrameReference`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAddFrameReference")] pub fn SGAddFrameReference(s: SeqGrabComponent, frameInfo: *mut seqGrabFrameInfo) -> ComponentResult;
}
/// `SGAddFrameReference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGAddFrameReference(s: SeqGrabComponent, frameInfo: *mut seqGrabFrameInfo) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) frameInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetNextFrameReference`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetNextFrameReference")] pub fn SGGetNextFrameReference(s: SeqGrabComponent, frameInfo: *mut seqGrabFrameInfo, frameDuration: *mut TimeValue, frameNumber: *mut i32) -> ComponentResult;
}
/// `SGGetNextFrameReference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetNextFrameReference(s: SeqGrabComponent, frameInfo: *mut seqGrabFrameInfo, frameDuration: *mut TimeValue, frameNumber: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) frameInfo as usize as u32,
        a2 = in(reg) frameDuration as usize as u32,
        a3 = in(reg) frameNumber as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetTimeBase")] pub fn SGGetTimeBase(s: SeqGrabComponent, tb: *mut TimeBase) -> ComponentResult;
}
/// `SGGetTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetTimeBase(s: SeqGrabComponent, tb: *mut TimeBase) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0103, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSortDeviceList`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSortDeviceList")] pub fn SGSortDeviceList(s: SeqGrabComponent, list: SGDeviceList) -> ComponentResult;
}
/// `SGSortDeviceList`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSortDeviceList(s: SeqGrabComponent, list: SGDeviceList) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0104, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAddMovieData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAddMovieData")] pub fn SGAddMovieData(s: SeqGrabComponent, c: SGChannel, p: Ptr, len: i32, offset: *mut i32, chRefCon: i32, time: TimeValue, writeType: INTEGER) -> ComponentResult;
}
/// `SGAddMovieData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGAddMovieData(s: SeqGrabComponent, c: SGChannel, p: Ptr, len: i32, offset: *mut i32, chRefCon: i32, time: TimeValue, writeType: INTEGER) -> ComponentResult {
    let __a: [u32; 8] = [s as usize as u32, c as usize as u32, p as usize as u32, len as u32, offset as usize as u32, chRefCon as u32, time as u32, writeType as i32 as u32];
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
        "move.w (30,%a0), -(%sp)",
        ".short 0x2F3C, 0x001A, 0x0105, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChangedSource`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChangedSource")] pub fn SGChangedSource(s: SeqGrabComponent, c: SGChannel) -> ComponentResult;
}
/// `SGChangedSource`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGChangedSource(s: SeqGrabComponent, c: SGChannel) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0106, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelUsage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelUsage")] pub fn SGSetChannelUsage(c: SGChannel, usage: i32) -> ComponentResult;
}
/// `SGSetChannelUsage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelUsage(c: SGChannel, usage: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0080, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) usage as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelUsage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelUsage")] pub fn SGGetChannelUsage(c: SGChannel, usage: *mut i32) -> ComponentResult;
}
/// `SGGetChannelUsage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelUsage(c: SGChannel, usage: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0081, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) usage as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelBounds`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelBounds")] pub fn SGSetChannelBounds(c: SGChannel, bounds: *const Rect) -> ComponentResult;
}
/// `SGSetChannelBounds`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelBounds(c: SGChannel, bounds: *const Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0082, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bounds as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelBounds`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelBounds")] pub fn SGGetChannelBounds(c: SGChannel, bounds: *mut Rect) -> ComponentResult;
}
/// `SGGetChannelBounds`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelBounds(c: SGChannel, bounds: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0083, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bounds as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelVolume`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelVolume")] pub fn SGSetChannelVolume(c: SGChannel, volume: INTEGER) -> ComponentResult;
}
/// `SGSetChannelVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelVolume(c: SGChannel, volume: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0084, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) volume as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelVolume`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelVolume")] pub fn SGGetChannelVolume(c: SGChannel, volume: *mut INTEGER) -> ComponentResult;
}
/// `SGGetChannelVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelVolume(c: SGChannel, volume: *mut INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0085, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) volume as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelInfo")] pub fn SGGetChannelInfo(c: SGChannel, channelInfo: *mut i32) -> ComponentResult;
}
/// `SGGetChannelInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelInfo(c: SGChannel, channelInfo: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0086, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) channelInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelPlayFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelPlayFlags")] pub fn SGSetChannelPlayFlags(c: SGChannel, playFlags: i32) -> ComponentResult;
}
/// `SGSetChannelPlayFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelPlayFlags(c: SGChannel, playFlags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0087, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) playFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelPlayFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelPlayFlags")] pub fn SGGetChannelPlayFlags(c: SGChannel, playFlags: *mut i32) -> ComponentResult;
}
/// `SGGetChannelPlayFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelPlayFlags(c: SGChannel, playFlags: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0088, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) playFlags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelMaxFrames`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelMaxFrames")] pub fn SGSetChannelMaxFrames(c: SGChannel, frameCount: i32) -> ComponentResult;
}
/// `SGSetChannelMaxFrames`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelMaxFrames(c: SGChannel, frameCount: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0089, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) frameCount as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelMaxFrames`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelMaxFrames")] pub fn SGGetChannelMaxFrames(c: SGChannel, frameCount: *mut i32) -> ComponentResult;
}
/// `SGGetChannelMaxFrames`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelMaxFrames(c: SGChannel, frameCount: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x008A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) frameCount as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelRefCon`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelRefCon")] pub fn SGSetChannelRefCon(c: SGChannel, refCon: i32) -> ComponentResult;
}
/// `SGSetChannelRefCon`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelRefCon(c: SGChannel, refCon: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x008B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelClip`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelClip")] pub fn SGSetChannelClip(c: SGChannel, theClip: RgnHandle) -> ComponentResult;
}
/// `SGSetChannelClip`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelClip(c: SGChannel, theClip: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x008C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelClip`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelClip")] pub fn SGGetChannelClip(c: SGChannel, theClip: *mut RgnHandle) -> ComponentResult;
}
/// `SGGetChannelClip`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelClip(c: SGChannel, theClip: *mut RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x008D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelSampleDescription`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelSampleDescription")] pub fn SGGetChannelSampleDescription(c: SGChannel, sampleDesc: Handle) -> ComponentResult;
}
/// `SGGetChannelSampleDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelSampleDescription(c: SGChannel, sampleDesc: Handle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x008E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) sampleDesc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelDeviceList`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelDeviceList")] pub fn SGGetChannelDeviceList(c: SGChannel, selectionFlags: i32, list: *mut SGDeviceList) -> ComponentResult;
}
/// `SGGetChannelDeviceList`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelDeviceList(c: SGChannel, selectionFlags: i32, list: *mut SGDeviceList) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x008F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) selectionFlags as u32,
        a2 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelDevice`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelDevice")] pub fn SGSetChannelDevice(c: SGChannel, name: StringPtr) -> ComponentResult;
}
/// `SGSetChannelDevice`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelDevice(c: SGChannel, name: StringPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0090, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) name as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelMatrix")] pub fn SGSetChannelMatrix(c: SGChannel, m: *const MatrixRecord) -> ComponentResult;
}
/// `SGSetChannelMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetChannelMatrix(c: SGChannel, m: *const MatrixRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0091, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) m as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelMatrix")] pub fn SGGetChannelMatrix(c: SGChannel, m: *mut MatrixRecord) -> ComponentResult;
}
/// `SGGetChannelMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelMatrix(c: SGChannel, m: *mut MatrixRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0092, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) m as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelTimeScale")] pub fn SGGetChannelTimeScale(c: SGChannel, scale: *mut TimeScale) -> ComponentResult;
}
/// `SGGetChannelTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetChannelTimeScale(c: SGChannel, scale: *mut TimeScale) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0093, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) scale as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGInitChannel`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGInitChannel")] pub fn SGInitChannel(c: SGChannel, owner: SeqGrabComponent) -> ComponentResult;
}
/// `SGInitChannel`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGInitChannel(c: SGChannel, owner: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0180, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) owner as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGWriteSamples`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGWriteSamples")] pub fn SGWriteSamples(c: SGChannel, m: Movie, theFile: AliasHandle) -> ComponentResult;
}
/// `SGWriteSamples`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGWriteSamples(c: SGChannel, m: Movie, theFile: AliasHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0181, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) m as usize as u32,
        a2 = in(reg) theFile as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetDataRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetDataRate")] pub fn SGGetDataRate(c: SGChannel, bytesPerSecond: *mut i32) -> ComponentResult;
}
/// `SGGetDataRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetDataRate(c: SGChannel, bytesPerSecond: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0182, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bytesPerSecond as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAlignChannelRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAlignChannelRect")] pub fn SGAlignChannelRect(c: SGChannel, r: *mut Rect) -> ComponentResult;
}
/// `SGAlignChannelRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGAlignChannelRect(c: SGChannel, r: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0183, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelCanRun`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelCanRun")] pub fn SGPanelCanRun(s: SeqGrabComponent, c: SGChannel) -> ComponentResult;
}
/// `SGPanelCanRun`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelCanRun(s: SeqGrabComponent, c: SGChannel) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0202, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelInstall`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelInstall")] pub fn SGPanelInstall(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER) -> ComponentResult;
}
/// `SGPanelInstall`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelInstall(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0203, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) d as usize as u32,
        a3 = in(reg) itemOffset as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelEvent`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelEvent")] pub fn SGPanelEvent(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER, theEvent: *mut EventRecord, itemHit: *mut INTEGER, handled: *mut Boolean) -> ComponentResult;
}
/// `SGPanelEvent`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelEvent(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER, theEvent: *mut EventRecord, itemHit: *mut INTEGER, handled: *mut Boolean) -> ComponentResult {
    let __a: [u32; 7] = [s as usize as u32, c as usize as u32, d as usize as u32, itemOffset as i32 as u32, theEvent as usize as u32, itemHit as usize as u32, handled as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x2F3C, 0x0016, 0x0204, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelItem`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelItem")] pub fn SGPanelItem(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER, itemNum: INTEGER) -> ComponentResult;
}
/// `SGPanelItem`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelItem(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER, itemNum: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0205, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) d as usize as u32,
        a3 = in(reg) itemOffset as u16,
        a4 = in(reg) itemNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelRemove`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelRemove")] pub fn SGPanelRemove(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER) -> ComponentResult;
}
/// `SGPanelRemove`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelRemove(s: SeqGrabComponent, c: SGChannel, d: DialogPtr, itemOffset: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0206, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) d as usize as u32,
        a3 = in(reg) itemOffset as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelSetGrabber`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelSetGrabber")] pub fn SGPanelSetGrabber(s: SeqGrabComponent, sg: SeqGrabComponent) -> ComponentResult;
}
/// `SGPanelSetGrabber`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelSetGrabber(s: SeqGrabComponent, sg: SeqGrabComponent) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0207, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) sg as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelSetResFile`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelSetResFile")] pub fn SGPanelSetResFile(s: SeqGrabComponent, resRef: INTEGER) -> ComponentResult;
}
/// `SGPanelSetResFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelSetResFile(s: SeqGrabComponent, resRef: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0208, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) resRef as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelGetSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelGetSettings")] pub fn SGPanelGetSettings(s: SeqGrabComponent, c: SGChannel, ud: *mut UserData, flags: i32) -> ComponentResult;
}
/// `SGPanelGetSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelGetSettings(s: SeqGrabComponent, c: SGChannel, ud: *mut UserData, flags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0209, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) ud as usize as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelSetSettings`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelSetSettings")] pub fn SGPanelSetSettings(s: SeqGrabComponent, c: SGChannel, ud: UserData, flags: i32) -> ComponentResult;
}
/// `SGPanelSetSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelSetSettings(s: SeqGrabComponent, c: SGChannel, ud: UserData, flags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x020A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) c as usize as u32,
        a2 = in(reg) ud as usize as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelValidateInput`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelValidateInput")] pub fn SGPanelValidateInput(s: SeqGrabComponent, ok: *mut Boolean) -> ComponentResult;
}
/// `SGPanelValidateInput`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGPanelValidateInput(s: SeqGrabComponent, ok: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x020B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) s as usize as u32,
        a1 = in(reg) ok as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetSrcVideoBounds`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetSrcVideoBounds")] pub fn SGGetSrcVideoBounds(c: SGChannel, r: *mut Rect) -> ComponentResult;
}
/// `SGGetSrcVideoBounds`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetSrcVideoBounds(c: SGChannel, r: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0100, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetVideoRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetVideoRect")] pub fn SGSetVideoRect(c: SGChannel, r: *mut Rect) -> ComponentResult;
}
/// `SGSetVideoRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetVideoRect(c: SGChannel, r: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetVideoRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetVideoRect")] pub fn SGGetVideoRect(c: SGChannel, r: *mut Rect) -> ComponentResult;
}
/// `SGGetVideoRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetVideoRect(c: SGChannel, r: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetVideoCompressorType`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetVideoCompressorType")] pub fn SGGetVideoCompressorType(c: SGChannel, compressorType: *mut OSType) -> ComponentResult;
}
/// `SGGetVideoCompressorType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetVideoCompressorType(c: SGChannel, compressorType: *mut OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0103, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) compressorType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetVideoCompressorType`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetVideoCompressorType")] pub fn SGSetVideoCompressorType(c: SGChannel, compressorType: OSType) -> ComponentResult;
}
/// `SGSetVideoCompressorType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetVideoCompressorType(c: SGChannel, compressorType: OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0104, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) compressorType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetVideoCompressor`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetVideoCompressor")] pub fn SGSetVideoCompressor(c: SGChannel, depth: INTEGER, compressor: CompressorComponent, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32) -> ComponentResult;
}
/// `SGSetVideoCompressor`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetVideoCompressor(c: SGChannel, depth: INTEGER, compressor: CompressorComponent, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0012, 0x0105, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) depth as u16,
        a2 = in(reg) compressor as usize as u32,
        a3 = in(reg) spatialQuality as u32,
        a4 = in(reg) temporalQuality as u32,
        a5 = in(reg) keyFrameRate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetVideoCompressor`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetVideoCompressor")] pub fn SGGetVideoCompressor(c: SGChannel, depth: *mut INTEGER, compressor: *mut CompressorComponent, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, keyFrameRate: *mut i32) -> ComponentResult;
}
/// `SGGetVideoCompressor`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetVideoCompressor(c: SGChannel, depth: *mut INTEGER, compressor: *mut CompressorComponent, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, keyFrameRate: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0014, 0x0106, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) depth as usize as u32,
        a2 = in(reg) compressor as usize as u32,
        a3 = in(reg) spatialQuality as usize as u32,
        a4 = in(reg) temporalQuality as usize as u32,
        a5 = in(reg) keyFrameRate as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetVideoDigitizerComponent`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetVideoDigitizerComponent")] pub fn SGGetVideoDigitizerComponent(c: SGChannel) -> ComponentInstance;
}
/// `SGGetVideoDigitizerComponent`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetVideoDigitizerComponent(c: SGChannel) -> ComponentInstance {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0107, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ComponentInstance
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetVideoDigitizerComponent`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetVideoDigitizerComponent")] pub fn SGSetVideoDigitizerComponent(c: SGChannel, vdig: ComponentInstance) -> ComponentResult;
}
/// `SGSetVideoDigitizerComponent`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetVideoDigitizerComponent(c: SGChannel, vdig: ComponentInstance) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0108, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) vdig as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGVideoDigitizerChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGVideoDigitizerChanged")] pub fn SGVideoDigitizerChanged(c: SGChannel) -> ComponentResult;
}
/// `SGVideoDigitizerChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGVideoDigitizerChanged(c: SGChannel) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0109, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetVideoBottlenecks`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetVideoBottlenecks")] pub fn SGSetVideoBottlenecks(c: SGChannel, vb: *mut VideoBottles) -> ComponentResult;
}
/// `SGSetVideoBottlenecks`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetVideoBottlenecks(c: SGChannel, vb: *mut VideoBottles) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x010A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) vb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetVideoBottlenecks`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetVideoBottlenecks")] pub fn SGGetVideoBottlenecks(c: SGChannel, vb: *mut VideoBottles) -> ComponentResult;
}
/// `SGGetVideoBottlenecks`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetVideoBottlenecks(c: SGChannel, vb: *mut VideoBottles) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x010B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) vb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGrabFrame`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGrabFrame")] pub fn SGGrabFrame(c: SGChannel, bufferNum: INTEGER) -> ComponentResult;
}
/// `SGGrabFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGrabFrame(c: SGChannel, bufferNum: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x010C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGrabFrameComplete`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGrabFrameComplete")] pub fn SGGrabFrameComplete(c: SGChannel, bufferNum: INTEGER, done: *mut Boolean) -> ComponentResult;
}
/// `SGGrabFrameComplete`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGrabFrameComplete(c: SGChannel, bufferNum: INTEGER, done: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x010D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        a2 = in(reg) done as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGDisplayFrame`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGDisplayFrame")] pub fn SGDisplayFrame(c: SGChannel, bufferNum: INTEGER, mp: *mut MatrixRecord, clipRgn: RgnHandle) -> ComponentResult;
}
/// `SGDisplayFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGDisplayFrame(c: SGChannel, bufferNum: INTEGER, mp: *mut MatrixRecord, clipRgn: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x010E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        a2 = in(reg) mp as usize as u32,
        a3 = in(reg) clipRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGCompressFrame`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGCompressFrame")] pub fn SGCompressFrame(c: SGChannel, bufferNum: INTEGER) -> ComponentResult;
}
/// `SGCompressFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGCompressFrame(c: SGChannel, bufferNum: INTEGER) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x010F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGCompressFrameComplete`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGCompressFrameComplete")] pub fn SGCompressFrameComplete(c: SGChannel, bufferNum: INTEGER, done: *mut Boolean, ci: *mut SGCompressInfo) -> ComponentResult;
}
/// `SGCompressFrameComplete`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGCompressFrameComplete(c: SGChannel, bufferNum: INTEGER, done: *mut Boolean, ci: *mut SGCompressInfo) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0110, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        a2 = in(reg) done as usize as u32,
        a3 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAddFrame`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAddFrame")] pub fn SGAddFrame(c: SGChannel, bufferNum: INTEGER, atTime: TimeValue, scale: TimeScale, ci: *const SGCompressInfo) -> ComponentResult;
}
/// `SGAddFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGAddFrame(c: SGChannel, bufferNum: INTEGER, atTime: TimeValue, scale: TimeScale, ci: *const SGCompressInfo) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x000E, 0x0111, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        a2 = in(reg) atTime as u32,
        a3 = in(reg) scale as u32,
        a4 = in(reg) ci as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGTransferFrameForCompress`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGTransferFrameForCompress")] pub fn SGTransferFrameForCompress(c: SGChannel, bufferNum: INTEGER, mp: *mut MatrixRecord, clipRgn: RgnHandle) -> ComponentResult;
}
/// `SGTransferFrameForCompress`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGTransferFrameForCompress(c: SGChannel, bufferNum: INTEGER, mp: *mut MatrixRecord, clipRgn: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x0112, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        a2 = in(reg) mp as usize as u32,
        a3 = in(reg) clipRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetCompressBuffer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetCompressBuffer")] pub fn SGSetCompressBuffer(c: SGChannel, depth: INTEGER, compressSize: *const Rect) -> ComponentResult;
}
/// `SGSetCompressBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetCompressBuffer(c: SGChannel, depth: INTEGER, compressSize: *const Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0113, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) depth as u16,
        a2 = in(reg) compressSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetCompressBuffer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetCompressBuffer")] pub fn SGGetCompressBuffer(c: SGChannel, depth: *mut INTEGER, compressSize: *mut Rect) -> ComponentResult;
}
/// `SGGetCompressBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetCompressBuffer(c: SGChannel, depth: *mut INTEGER, compressSize: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0114, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) depth as usize as u32,
        a2 = in(reg) compressSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetBufferInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetBufferInfo")] pub fn SGGetBufferInfo(c: SGChannel, bufferNum: INTEGER, bufferPM: *mut PixMapHandle, bufferRect: *mut Rect, compressBuffer: *mut GWorldPtr, compressBufferRect: *mut Rect) -> ComponentResult;
}
/// `SGGetBufferInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetBufferInfo(c: SGChannel, bufferNum: INTEGER, bufferPM: *mut PixMapHandle, bufferRect: *mut Rect, compressBuffer: *mut GWorldPtr, compressBufferRect: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0012, 0x0115, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) bufferNum as u16,
        a2 = in(reg) bufferPM as usize as u32,
        a3 = in(reg) bufferRect as usize as u32,
        a4 = in(reg) compressBuffer as usize as u32,
        a5 = in(reg) compressBufferRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetUseScreenBuffer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetUseScreenBuffer")] pub fn SGSetUseScreenBuffer(c: SGChannel, useScreenBuffer: Boolean) -> ComponentResult;
}
/// `SGSetUseScreenBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetUseScreenBuffer(c: SGChannel, useScreenBuffer: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0116, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg_data) useScreenBuffer as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetUseScreenBuffer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetUseScreenBuffer")] pub fn SGGetUseScreenBuffer(c: SGChannel, useScreenBuffer: *mut Boolean) -> ComponentResult;
}
/// `SGGetUseScreenBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetUseScreenBuffer(c: SGChannel, useScreenBuffer: *mut Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0117, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) useScreenBuffer as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGrabCompressComplete`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGrabCompressComplete")] pub fn SGGrabCompressComplete(c: SGChannel, done: *mut Boolean, ci: *mut SGCompressInfo, tr: *mut TimeRecord) -> ComponentResult;
}
/// `SGGrabCompressComplete`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGrabCompressComplete(c: SGChannel, done: *mut Boolean, ci: *mut SGCompressInfo, tr: *mut TimeRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0118, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) done as usize as u32,
        a2 = in(reg) ci as usize as u32,
        a3 = in(reg) tr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGDisplayCompress`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGDisplayCompress")] pub fn SGDisplayCompress(c: SGChannel, dataPtr: Ptr, desc: ImageDescriptionHandle, mp: *mut MatrixRecord, clipRgn: RgnHandle) -> ComponentResult;
}
/// `SGDisplayCompress`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGDisplayCompress(c: SGChannel, dataPtr: Ptr, desc: ImageDescriptionHandle, mp: *mut MatrixRecord, clipRgn: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0119, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) dataPtr as usize as u32,
        a2 = in(reg) desc as usize as u32,
        a3 = in(reg) mp as usize as u32,
        a4 = in(reg) clipRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetFrameRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetFrameRate")] pub fn SGSetFrameRate(c: SGChannel, frameRate: Fixed) -> ComponentResult;
}
/// `SGSetFrameRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetFrameRate(c: SGChannel, frameRate: Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x011A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) frameRate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetFrameRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetFrameRate")] pub fn SGGetFrameRate(c: SGChannel, frameRate: *mut Fixed) -> ComponentResult;
}
/// `SGGetFrameRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetFrameRate(c: SGChannel, frameRate: *mut Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x011B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) frameRate as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetSoundInputDriver`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetSoundInputDriver")] pub fn SGSetSoundInputDriver(c: SGChannel, driverName: *const u8) -> ComponentResult;
}
/// `SGSetSoundInputDriver`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetSoundInputDriver(c: SGChannel, driverName: *const u8) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0100, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) driverName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetSoundInputDriver`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetSoundInputDriver")] pub fn SGGetSoundInputDriver(c: SGChannel) -> i32;
}
/// `SGGetSoundInputDriver`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetSoundInputDriver(c: SGChannel) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSoundInputDriverChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSoundInputDriverChanged")] pub fn SGSoundInputDriverChanged(c: SGChannel) -> ComponentResult;
}
/// `SGSoundInputDriverChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSoundInputDriverChanged(c: SGChannel) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetSoundRecordChunkSize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetSoundRecordChunkSize")] pub fn SGSetSoundRecordChunkSize(c: SGChannel, seconds: i32) -> ComponentResult;
}
/// `SGSetSoundRecordChunkSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetSoundRecordChunkSize(c: SGChannel, seconds: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0103, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) seconds as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetSoundRecordChunkSize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetSoundRecordChunkSize")] pub fn SGGetSoundRecordChunkSize(c: SGChannel) -> i32;
}
/// `SGGetSoundRecordChunkSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetSoundRecordChunkSize(c: SGChannel) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0104, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetSoundInputRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetSoundInputRate")] pub fn SGSetSoundInputRate(c: SGChannel, rate: Fixed) -> ComponentResult;
}
/// `SGSetSoundInputRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetSoundInputRate(c: SGChannel, rate: Fixed) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0105, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) rate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetSoundInputRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetSoundInputRate")] pub fn SGGetSoundInputRate(c: SGChannel) -> Fixed;
}
/// `SGGetSoundInputRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetSoundInputRate(c: SGChannel) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0106, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetSoundInputParameters`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetSoundInputParameters")] pub fn SGSetSoundInputParameters(c: SGChannel, sampleSize: INTEGER, numChannels: INTEGER, compressionType: OSType) -> ComponentResult;
}
/// `SGSetSoundInputParameters`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGSetSoundInputParameters(c: SGChannel, sampleSize: INTEGER, numChannels: INTEGER, compressionType: OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0107, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) sampleSize as u16,
        a2 = in(reg) numChannels as u16,
        a3 = in(reg) compressionType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetSoundInputParameters`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetSoundInputParameters")] pub fn SGGetSoundInputParameters(c: SGChannel, sampleSize: *mut INTEGER, numChannels: *mut INTEGER, compressionType: *mut OSType) -> ComponentResult;
}
/// `SGGetSoundInputParameters`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SGGetSoundInputParameters(c: SGChannel, sampleSize: *mut INTEGER, numChannels: *mut INTEGER, compressionType: *mut OSType) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0108, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) sampleSize as usize as u32,
        a2 = in(reg) numChannels as usize as u32,
        a3 = in(reg) compressionType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetMaxSrcRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetMaxSrcRect")] pub fn VDGetMaxSrcRect(ci: VideoDigitizerComponent, inputStd: INTEGER, maxSrcRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDGetMaxSrcRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetMaxSrcRect(ci: VideoDigitizerComponent, inputStd: INTEGER, maxSrcRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputStd as u16,
        a2 = in(reg) maxSrcRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetActiveSrcRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetActiveSrcRect")] pub fn VDGetActiveSrcRect(ci: VideoDigitizerComponent, inputStd: INTEGER, activeSrcRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDGetActiveSrcRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetActiveSrcRect(ci: VideoDigitizerComponent, inputStd: INTEGER, activeSrcRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputStd as u16,
        a2 = in(reg) activeSrcRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetDigitizerRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetDigitizerRect")] pub fn VDSetDigitizerRect(ci: VideoDigitizerComponent, digitizerRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDSetDigitizerRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetDigitizerRect(ci: VideoDigitizerComponent, digitizerRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0003, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) digitizerRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetDigitizerRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetDigitizerRect")] pub fn VDGetDigitizerRect(ci: VideoDigitizerComponent, digitizerRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDGetDigitizerRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetDigitizerRect(ci: VideoDigitizerComponent, digitizerRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) digitizerRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetVBlankRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetVBlankRect")] pub fn VDGetVBlankRect(ci: VideoDigitizerComponent, inputStd: INTEGER, vBlankRect: *mut Rect) -> VideoDigitizerError;
}
/// `VDGetVBlankRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetVBlankRect(ci: VideoDigitizerComponent, inputStd: INTEGER, vBlankRect: *mut Rect) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) inputStd as u16,
        a2 = in(reg) vBlankRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetMaskPixMap`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetMaskPixMap")] pub fn VDGetMaskPixMap(ci: VideoDigitizerComponent, maskPixMap: PixMapHandle) -> VideoDigitizerError;
}
/// `VDGetMaskPixMap`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetMaskPixMap(ci: VideoDigitizerComponent, maskPixMap: PixMapHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0006, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) maskPixMap as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetPlayThruDestination`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetPlayThruDestination")] pub fn VDGetPlayThruDestination(ci: VideoDigitizerComponent, dest: *mut PixMapHandle, destRect: *mut Rect, m: *mut MatrixRecord, mask: *mut RgnHandle) -> VideoDigitizerError;
}
/// `VDGetPlayThruDestination`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetPlayThruDestination(ci: VideoDigitizerComponent, dest: *mut PixMapHandle, destRect: *mut Rect, m: *mut MatrixRecord, mask: *mut RgnHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0008, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) dest as usize as u32,
        a2 = in(reg) destRect as usize as u32,
        a3 = in(reg) m as usize as u32,
        a4 = in(reg) mask as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDUseThisCLUT`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDUseThisCLUT")] pub fn VDUseThisCLUT(ci: VideoDigitizerComponent, colorTableHandle: CTabHandle) -> VideoDigitizerError;
}
/// `VDUseThisCLUT`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDUseThisCLUT(ci: VideoDigitizerComponent, colorTableHandle: CTabHandle) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0009, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) colorTableHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetInputGammaValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetInputGammaValue")] pub fn VDSetInputGammaValue(ci: VideoDigitizerComponent, channel1: Fixed, channel2: Fixed, channel3: Fixed) -> VideoDigitizerError;
}
/// `VDSetInputGammaValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetInputGammaValue(ci: VideoDigitizerComponent, channel1: Fixed, channel2: Fixed, channel3: Fixed) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x000A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) channel1 as u32,
        a2 = in(reg) channel2 as u32,
        a3 = in(reg) channel3 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetInputGammaValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetInputGammaValue")] pub fn VDGetInputGammaValue(ci: VideoDigitizerComponent, channel1: *mut Fixed, channel2: *mut Fixed, channel3: *mut Fixed) -> VideoDigitizerError;
}
/// `VDGetInputGammaValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetInputGammaValue(ci: VideoDigitizerComponent, channel1: *mut Fixed, channel2: *mut Fixed, channel3: *mut Fixed) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x000B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) channel1 as usize as u32,
        a2 = in(reg) channel2 as usize as u32,
        a3 = in(reg) channel3 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetBrightness`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetBrightness")] pub fn VDSetBrightness(ci: VideoDigitizerComponent, brightness: *mut u16) -> VideoDigitizerError;
}
/// `VDSetBrightness`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetBrightness(ci: VideoDigitizerComponent, brightness: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) brightness as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetBrightness`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetBrightness")] pub fn VDGetBrightness(ci: VideoDigitizerComponent, brightness: *mut u16) -> VideoDigitizerError;
}
/// `VDGetBrightness`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDGetBrightness(ci: VideoDigitizerComponent, brightness: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) brightness as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetContrast`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetContrast")] pub fn VDSetContrast(ci: VideoDigitizerComponent, contrast: *mut u16) -> VideoDigitizerError;
}
/// `VDSetContrast`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetContrast(ci: VideoDigitizerComponent, contrast: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) contrast as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetHue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetHue")] pub fn VDSetHue(ci: VideoDigitizerComponent, hue: *mut u16) -> VideoDigitizerError;
}
/// `VDSetHue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetHue(ci: VideoDigitizerComponent, hue: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) hue as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetSharpness`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetSharpness")] pub fn VDSetSharpness(ci: VideoDigitizerComponent, sharpness: *mut u16) -> VideoDigitizerError;
}
/// `VDSetSharpness`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn VDSetSharpness(ci: VideoDigitizerComponent, sharpness: *mut u16) -> VideoDigitizerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0010, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ci as usize as u32,
        a1 = in(reg) sharpness as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as VideoDigitizerError
}
