#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieMasterTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieMasterTimeBase")] pub fn SetMovieMasterTimeBase(theMovie: Movie, tb: TimeBase, slaveZero: *const TimeRecord);
}
/// `SetMovieMasterTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieMasterTimeBase(theMovie: Movie, tb: TimeBase, slaveZero: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0167, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) tb as usize as u32,
        a2 = in(reg) slaveZero as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieMasterClock`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieMasterClock")] pub fn SetMovieMasterClock(theMovie: Movie, clockMeister: Component, slaveZero: *const TimeRecord);
}
/// `SetMovieMasterClock`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieMasterClock(theMovie: Movie, clockMeister: Component, slaveZero: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0168, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) clockMeister as usize as u32,
        a2 = in(reg) slaveZero as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieGWorld`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieGWorld")] pub fn GetMovieGWorld(theMovie: Movie, port: *mut CGrafPtr, gdh: *mut GDHandle);
}
/// `GetMovieGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieGWorld(theMovie: Movie, port: *mut CGrafPtr, gdh: *mut GDHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0015, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) port as usize as u32,
        a2 = in(reg) gdh as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMoviePict`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePict")] pub fn GetMoviePict(theMovie: Movie, time: TimeValue) -> PicHandle;
}
/// `GetMoviePict`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePict(theMovie: Movie, time: TimeValue) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x001D, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) time as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackPict`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackPict")] pub fn GetTrackPict(theTrack: Track, time: TimeValue) -> PicHandle;
}
/// `GetTrackPict`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackPict(theTrack: Track, time: TimeValue) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x001E, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) time as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMoviePosterPict`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePosterPict")] pub fn GetMoviePosterPict(theMovie: Movie) -> PicHandle;
}
/// `GetMoviePosterPict`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePosterPict(theMovie: Movie) -> PicHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00F7, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PicHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieDisplayClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieDisplayClipRgn")] pub fn GetMovieDisplayClipRgn(theMovie: Movie) -> RgnHandle;
}
/// `GetMovieDisplayClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieDisplayClipRgn(theMovie: Movie) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00FC, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieDisplayClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieDisplayClipRgn")] pub fn SetMovieDisplayClipRgn(theMovie: Movie, theClip: RgnHandle);
}
/// `SetMovieDisplayClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieDisplayClipRgn(theMovie: Movie, theClip: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00FD, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieClipRgn")] pub fn GetMovieClipRgn(theMovie: Movie) -> RgnHandle;
}
/// `GetMovieClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieClipRgn(theMovie: Movie) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0100, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieClipRgn")] pub fn SetMovieClipRgn(theMovie: Movie, theClip: RgnHandle);
}
/// `SetMovieClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieClipRgn(theMovie: Movie, theClip: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0101, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackClipRgn")] pub fn GetTrackClipRgn(theTrack: Track) -> RgnHandle;
}
/// `GetTrackClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackClipRgn(theTrack: Track) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0102, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackClipRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackClipRgn")] pub fn SetTrackClipRgn(theTrack: Track, theClip: RgnHandle);
}
/// `SetTrackClipRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackClipRgn(theTrack: Track, theClip: RgnHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0103, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieDisplayBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieDisplayBoundsRgn")] pub fn GetMovieDisplayBoundsRgn(theMovie: Movie) -> RgnHandle;
}
/// `GetMovieDisplayBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieDisplayBoundsRgn(theMovie: Movie) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00FB, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackDisplayBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackDisplayBoundsRgn")] pub fn GetTrackDisplayBoundsRgn(theTrack: Track) -> RgnHandle;
}
/// `GetTrackDisplayBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackDisplayBoundsRgn(theTrack: Track) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0112, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieBoundsRgn")] pub fn GetMovieBoundsRgn(theMovie: Movie) -> RgnHandle;
}
/// `GetMovieBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieBoundsRgn(theMovie: Movie) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00FE, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackMovieBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackMovieBoundsRgn")] pub fn GetTrackMovieBoundsRgn(theTrack: Track) -> RgnHandle;
}
/// `GetTrackMovieBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackMovieBoundsRgn(theTrack: Track) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00FF, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackBoundsRgn")] pub fn GetTrackBoundsRgn(theTrack: Track) -> RgnHandle;
}
/// `GetTrackBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackBoundsRgn(theTrack: Track) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0111, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackMatte`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackMatte")] pub fn GetTrackMatte(theTrack: Track) -> PixMapHandle;
}
/// `GetTrackMatte`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackMatte(theTrack: Track) -> PixMapHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0115, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as PixMapHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackMatte`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackMatte")] pub fn SetTrackMatte(theTrack: Track, theMatte: PixMapHandle);
}
/// `SetTrackMatte`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackMatte(theTrack: Track, theMatte: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0116, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) theMatte as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeMatte`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMatte")] pub fn DisposeMatte(theMatte: PixMapHandle);
}
/// `DisposeMatte`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMatte(theMatte: PixMapHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x014A, 0xAAAA",
        a0 = in(reg) theMatte as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovie")] pub fn NewMovie(newMovieFlags: i32) -> Movie;
}
/// `NewMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovie(newMovieFlags: i32) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0187, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) newMovieFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

/// `PutMovieIntoHandle`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PutMovieIntoHandle(theMovie: Movie, publicMovie: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutMovieIntoHandle")] fn PutMovieIntoHandle(theMovie: Movie, publicMovie: Handle) -> u32; }
    let __r = PutMovieIntoHandle(theMovie, publicMovie);
    __r as OSErr
}
/// `PutMovieIntoHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PutMovieIntoHandle(theMovie: Movie, publicMovie: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0022, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) publicMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PutMovieIntoDataFork`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PutMovieIntoDataFork(theMovie: Movie, fRefNum: INTEGER, offset: i32, maxSize: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutMovieIntoDataFork")] fn PutMovieIntoDataFork(theMovie: Movie, fRefNum: INTEGER, offset: i32, maxSize: i32) -> u32; }
    let __r = PutMovieIntoDataFork(theMovie, fRefNum, offset, maxSize);
    __r as OSErr
}
/// `PutMovieIntoDataFork`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PutMovieIntoDataFork(theMovie: Movie, fRefNum: INTEGER, offset: i32, maxSize: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x01B4, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) fRefNum as u16,
        a2 = in(reg) offset as u32,
        a3 = in(reg) maxSize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieCreationTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieCreationTime")] pub fn GetMovieCreationTime(theMovie: Movie) -> u32;
}
/// `GetMovieCreationTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieCreationTime(theMovie: Movie) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0026, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieModificationTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieModificationTime")] pub fn GetMovieModificationTime(theMovie: Movie) -> u32;
}
/// `GetMovieModificationTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieModificationTime(theMovie: Movie) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0027, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieTimeScale")] pub fn GetMovieTimeScale(theMovie: Movie) -> TimeScale;
}
/// `GetMovieTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieTimeScale(theMovie: Movie) -> TimeScale {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0029, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeScale
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieTimeScale")] pub fn SetMovieTimeScale(theMovie: Movie, timeScale: TimeScale);
}
/// `SetMovieTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieTimeScale(theMovie: Movie, timeScale: TimeScale) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x002A, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) timeScale as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieDuration`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieDuration")] pub fn GetMovieDuration(theMovie: Movie) -> TimeValue;
}
/// `GetMovieDuration`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieDuration(theMovie: Movie) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x002B, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieRate")] pub fn GetMovieRate(theMovie: Movie) -> Fixed;
}
/// `GetMovieRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieRate(theMovie: Movie) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x002C, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieRate")] pub fn SetMovieRate(theMovie: Movie, rate: Fixed);
}
/// `SetMovieRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieRate(theMovie: Movie, rate: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x002D, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) rate as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMoviePreferredRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePreferredRate")] pub fn SetMoviePreferredRate(theMovie: Movie, rate: Fixed);
}
/// `SetMoviePreferredRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviePreferredRate(theMovie: Movie, rate: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00F4, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) rate as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetMoviePreferredVolume`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMoviePreferredVolume(theMovie: Movie) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePreferredVolume")] fn GetMoviePreferredVolume(theMovie: Movie) -> u32; }
    let __r = GetMoviePreferredVolume(theMovie);
    __r as INTEGER
}
/// `GetMoviePreferredVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePreferredVolume(theMovie: Movie) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00F5, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMoviePreferredVolume`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePreferredVolume")] pub fn SetMoviePreferredVolume(theMovie: Movie, volume: INTEGER);
}
/// `SetMoviePreferredVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviePreferredVolume(theMovie: Movie, volume: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x00F6, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) volume as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieVolume`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieVolume")] pub fn SetMovieVolume(theMovie: Movie, volume: INTEGER);
}
/// `SetMovieVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieVolume(theMovie: Movie, volume: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x002F, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) volume as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieMatrix")] pub fn GetMovieMatrix(theMovie: Movie, matrix: *mut MatrixRecord);
}
/// `GetMovieMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieMatrix(theMovie: Movie, matrix: *mut MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0031, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) matrix as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieMatrix")] pub fn SetMovieMatrix(theMovie: Movie, matrix: *const MatrixRecord);
}
/// `SetMovieMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieMatrix(theMovie: Movie, matrix: *const MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0032, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) matrix as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMoviePreviewTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePreviewTime")] pub fn GetMoviePreviewTime(theMovie: Movie, previewTime: *mut TimeValue, previewDuration: *mut TimeValue);
}
/// `GetMoviePreviewTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePreviewTime(theMovie: Movie, previewTime: *mut TimeValue, previewDuration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0033, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) previewTime as usize as u32,
        a2 = in(reg) previewDuration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMoviePreviewTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePreviewTime")] pub fn SetMoviePreviewTime(theMovie: Movie, previewTime: TimeValue, previewDuration: TimeValue);
}
/// `SetMoviePreviewTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviePreviewTime(theMovie: Movie, previewTime: TimeValue, previewDuration: TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0034, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) previewTime as u32,
        a2 = in(reg) previewDuration as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMoviePosterTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePosterTime")] pub fn GetMoviePosterTime(theMovie: Movie) -> TimeValue;
}
/// `GetMoviePosterTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePosterTime(theMovie: Movie) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0035, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMoviePosterTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePosterTime")] pub fn SetMoviePosterTime(theMovie: Movie, posterTime: TimeValue);
}
/// `SetMoviePosterTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviePosterTime(theMovie: Movie, posterTime: TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0036, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) posterTime as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieSelection")] pub fn GetMovieSelection(theMovie: Movie, selectionTime: *mut TimeValue, selectionDuration: *mut TimeValue);
}
/// `GetMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieSelection(theMovie: Movie, selectionTime: *mut TimeValue, selectionDuration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0037, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) selectionTime as usize as u32,
        a2 = in(reg) selectionDuration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieSelection")] pub fn SetMovieSelection(theMovie: Movie, selectionTime: TimeValue, selectionDuration: TimeValue);
}
/// `SetMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieSelection(theMovie: Movie, selectionTime: TimeValue, selectionDuration: TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0038, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) selectionTime as u32,
        a2 = in(reg) selectionDuration as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieActiveSegment`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieActiveSegment")] pub fn SetMovieActiveSegment(theMovie: Movie, startTime: TimeValue, duration: TimeValue);
}
/// `SetMovieActiveSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieActiveSegment(theMovie: Movie, startTime: TimeValue, duration: TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x015C, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) startTime as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieActiveSegment`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieActiveSegment")] pub fn GetMovieActiveSegment(theMovie: Movie, startTime: *mut TimeValue, duration: *mut TimeValue);
}
/// `GetMovieActiveSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieActiveSegment(theMovie: Movie, startTime: *mut TimeValue, duration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x015D, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) startTime as usize as u32,
        a2 = in(reg) duration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieTime")] pub fn GetMovieTime(theMovie: Movie, currentTime: *mut TimeRecord) -> TimeValue;
}
/// `GetMovieTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieTime(theMovie: Movie, currentTime: *mut TimeRecord) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0039, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) currentTime as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieTime")] pub fn SetMovieTime(theMovie: Movie, newtime: *const TimeRecord);
}
/// `SetMovieTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieTime(theMovie: Movie, newtime: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x003C, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) newtime as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieTimeValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieTimeValue")] pub fn SetMovieTimeValue(theMovie: Movie, newtime: TimeValue);
}
/// `SetMovieTimeValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieTimeValue(theMovie: Movie, newtime: TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x003D, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) newtime as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieUserData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieUserData")] pub fn GetMovieUserData(theMovie: Movie) -> UserData;
}
/// `GetMovieUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieUserData(theMovie: Movie) -> UserData {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x003E, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as UserData
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieTrackCount`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieTrackCount")] pub fn GetMovieTrackCount(theMovie: Movie) -> i32;
}
/// `GetMovieTrackCount`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieTrackCount(theMovie: Movie) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x003F, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieTrack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieTrack")] pub fn GetMovieTrack(theMovie: Movie, trackID: i32) -> Track;
}
/// `GetMovieTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieTrack(theMovie: Movie, trackID: i32) -> Track {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0040, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) trackID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Track
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieIndTrack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieIndTrack")] pub fn GetMovieIndTrack(theMovie: Movie, index: i32) -> Track;
}
/// `GetMovieIndTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieIndTrack(theMovie: Movie, index: i32) -> Track {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0117, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Track
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackID`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackID")] pub fn GetTrackID(theTrack: Track) -> i32;
}
/// `GetTrackID`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackID(theTrack: Track) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0127, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackMovie")] pub fn GetTrackMovie(theTrack: Track) -> Movie;
}
/// `GetTrackMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackMovie(theTrack: Track) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00D0, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewMovieTrack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieTrack")] pub fn NewMovieTrack(theMovie: Movie, width: Fixed, height: Fixed, trackVolume: INTEGER) -> Track;
}
/// `NewMovieTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieTrack(theMovie: Movie, width: Fixed, height: Fixed, trackVolume: INTEGER) -> Track {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0188, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) width as u32,
        a2 = in(reg) height as u32,
        a3 = in(reg) trackVolume as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Track
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeMovieTrack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMovieTrack")] pub fn DisposeMovieTrack(theTrack: Track);
}
/// `DisposeMovieTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMovieTrack(theTrack: Track) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0042, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackCreationTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackCreationTime")] pub fn GetTrackCreationTime(theTrack: Track) -> u32;
}
/// `GetTrackCreationTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackCreationTime(theTrack: Track) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0043, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackModificationTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackModificationTime")] pub fn GetTrackModificationTime(theTrack: Track) -> u32;
}
/// `GetTrackModificationTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackModificationTime(theTrack: Track) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0044, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

/// `GetTrackEnabled`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTrackEnabled(theTrack: Track) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackEnabled")] fn GetTrackEnabled(theTrack: Track) -> u32; }
    let __r = GetTrackEnabled(theTrack);
    __r as Boolean
}
/// `GetTrackEnabled`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackEnabled(theTrack: Track) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0045, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackEnabled`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackEnabled")] pub fn SetTrackEnabled(theTrack: Track, isEnabled: Boolean);
}
/// `SetTrackEnabled`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackEnabled(theTrack: Track, isEnabled: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x303C, 0x0046, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg_data) isEnabled as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackUsage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackUsage")] pub fn GetTrackUsage(theTrack: Track) -> i32;
}
/// `GetTrackUsage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackUsage(theTrack: Track) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0047, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackUsage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackUsage")] pub fn SetTrackUsage(theTrack: Track, usage: i32);
}
/// `SetTrackUsage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackUsage(theTrack: Track, usage: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0048, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) usage as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackDuration`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackDuration")] pub fn GetTrackDuration(theTrack: Track) -> TimeValue;
}
/// `GetTrackDuration`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackDuration(theTrack: Track) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x004B, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackOffset`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackOffset")] pub fn GetTrackOffset(theTrack: Track) -> TimeValue;
}
/// `GetTrackOffset`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackOffset(theTrack: Track) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x004C, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackOffset`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackOffset")] pub fn SetTrackOffset(theTrack: Track, movieOffsetTime: TimeValue);
}
/// `SetTrackOffset`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackOffset(theTrack: Track, movieOffsetTime: TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x004D, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) movieOffsetTime as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetTrackLayer`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTrackLayer(theTrack: Track) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackLayer")] fn GetTrackLayer(theTrack: Track) -> u32; }
    let __r = GetTrackLayer(theTrack);
    __r as INTEGER
}
/// `GetTrackLayer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackLayer(theTrack: Track) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0050, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackLayer`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackLayer")] pub fn SetTrackLayer(theTrack: Track, layer: INTEGER);
}
/// `SetTrackLayer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackLayer(theTrack: Track, layer: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0051, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) layer as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackAlternate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackAlternate")] pub fn GetTrackAlternate(theTrack: Track) -> Track;
}
/// `GetTrackAlternate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackAlternate(theTrack: Track) -> Track {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0052, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Track
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackAlternate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackAlternate")] pub fn SetTrackAlternate(theTrack: Track, alternateT: Track);
}
/// `SetTrackAlternate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackAlternate(theTrack: Track, alternateT: Track) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0053, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) alternateT as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetAutoTrackAlternatesEnabled`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetAutoTrackAlternatesEnabled")] pub fn SetAutoTrackAlternatesEnabled(theMovie: Movie, enable: Boolean);
}
/// `SetAutoTrackAlternatesEnabled`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetAutoTrackAlternatesEnabled(theMovie: Movie, enable: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x303C, 0x015E, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg_data) enable as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SelectMovieAlternates`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SelectMovieAlternates")] pub fn SelectMovieAlternates(theMovie: Movie);
}
/// `SelectMovieAlternates`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SelectMovieAlternates(theMovie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x015F, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetTrackVolume`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTrackVolume(theTrack: Track) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackVolume")] fn GetTrackVolume(theTrack: Track) -> u32; }
    let __r = GetTrackVolume(theTrack);
    __r as INTEGER
}
/// `GetTrackVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackVolume(theTrack: Track) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0054, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackVolume`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackVolume")] pub fn SetTrackVolume(theTrack: Track, volume: INTEGER);
}
/// `SetTrackVolume`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackVolume(theTrack: Track, volume: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0055, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) volume as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackMatrix")] pub fn GetTrackMatrix(theTrack: Track, matrix: *mut MatrixRecord);
}
/// `GetTrackMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackMatrix(theTrack: Track, matrix: *mut MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0056, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) matrix as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackMatrix")] pub fn SetTrackMatrix(theTrack: Track, matrix: *const MatrixRecord);
}
/// `SetTrackMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackMatrix(theTrack: Track, matrix: *const MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0057, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) matrix as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackDimensions`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackDimensions")] pub fn GetTrackDimensions(theTrack: Track, width: *mut Fixed, height: *mut Fixed);
}
/// `GetTrackDimensions`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackDimensions(theTrack: Track, width: *mut Fixed, height: *mut Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x005D, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) width as usize as u32,
        a2 = in(reg) height as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackDimensions`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackDimensions")] pub fn SetTrackDimensions(theTrack: Track, width: Fixed, height: Fixed);
}
/// `SetTrackDimensions`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTrackDimensions(theTrack: Track, width: Fixed, height: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x005E, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) width as u32,
        a2 = in(reg) height as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackUserData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackUserData")] pub fn GetTrackUserData(theTrack: Track) -> UserData;
}
/// `GetTrackUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackUserData(theTrack: Track) -> UserData {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x005F, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as UserData
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewTrackMedia`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewTrackMedia")] pub fn NewTrackMedia(theTrack: Track, mediaType: OSType, timeScale: TimeScale, dataRef: Handle, dataRefType: OSType) -> Media;
}
/// `NewTrackMedia`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewTrackMedia(theTrack: Track, mediaType: OSType, timeScale: TimeScale, dataRef: Handle, dataRefType: OSType) -> Media {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x018E, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) mediaType as u32,
        a2 = in(reg) timeScale as u32,
        a3 = in(reg) dataRef as usize as u32,
        a4 = in(reg) dataRefType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Media
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeTrackMedia`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeTrackMedia")] pub fn DisposeTrackMedia(theMedia: Media);
}
/// `DisposeTrackMedia`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeTrackMedia(theMedia: Media) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0061, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackMedia`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackMedia")] pub fn GetTrackMedia(theTrack: Track) -> Media;
}
/// `GetTrackMedia`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackMedia(theTrack: Track) -> Media {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0062, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Media
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaTrack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaTrack")] pub fn GetMediaTrack(theMedia: Media) -> Track;
}
/// `GetMediaTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaTrack(theMedia: Media) -> Track {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00C5, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Track
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaCreationTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaCreationTime")] pub fn GetMediaCreationTime(theMedia: Media) -> u32;
}
/// `GetMediaCreationTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaCreationTime(theMedia: Media) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0066, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaModificationTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaModificationTime")] pub fn GetMediaModificationTime(theMedia: Media) -> u32;
}
/// `GetMediaModificationTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaModificationTime(theMedia: Media) -> u32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0067, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as u32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaTimeScale")] pub fn GetMediaTimeScale(theMedia: Media) -> TimeScale;
}
/// `GetMediaTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaTimeScale(theMedia: Media) -> TimeScale {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0068, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeScale
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMediaTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaTimeScale")] pub fn SetMediaTimeScale(theMedia: Media, timeScale: TimeScale);
}
/// `SetMediaTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaTimeScale(theMedia: Media, timeScale: TimeScale) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0069, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) timeScale as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaDuration`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDuration")] pub fn GetMediaDuration(theMedia: Media) -> TimeValue;
}
/// `GetMediaDuration`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaDuration(theMedia: Media) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x006A, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

/// `GetMediaLanguage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaLanguage(theMedia: Media) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaLanguage")] fn GetMediaLanguage(theMedia: Media) -> u32; }
    let __r = GetMediaLanguage(theMedia);
    __r as INTEGER
}
/// `GetMediaLanguage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaLanguage(theMedia: Media) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x006B, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMediaLanguage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaLanguage")] pub fn SetMediaLanguage(theMedia: Media, language: INTEGER);
}
/// `SetMediaLanguage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaLanguage(theMedia: Media, language: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x006C, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) language as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetMediaQuality`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaQuality(theMedia: Media) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaQuality")] fn GetMediaQuality(theMedia: Media) -> u32; }
    let __r = GetMediaQuality(theMedia);
    __r as INTEGER
}
/// `GetMediaQuality`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaQuality(theMedia: Media) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x006D, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMediaQuality`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaQuality")] pub fn SetMediaQuality(theMedia: Media, quality: INTEGER);
}
/// `SetMediaQuality`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaQuality(theMedia: Media, quality: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x006E, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) quality as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaHandlerDescription`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaHandlerDescription")] pub fn GetMediaHandlerDescription(theMedia: Media, mediaType: *mut OSType, creatorName: *mut u8, creatorManufacturer: *mut OSType);
}
/// `GetMediaHandlerDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaHandlerDescription(theMedia: Media, mediaType: *mut OSType, creatorName: *mut u8, creatorManufacturer: *mut OSType) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x006F, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) mediaType as usize as u32,
        a2 = in(reg) creatorName as usize as u32,
        a3 = in(reg) creatorManufacturer as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaUserData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaUserData")] pub fn GetMediaUserData(theMedia: Media) -> UserData;
}
/// `GetMediaUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaUserData(theMedia: Media) -> UserData {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0070, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as UserData
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaHandler`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaHandler")] pub fn GetMediaHandler(theMedia: Media) -> MediaHandler;
}
/// `GetMediaHandler`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaHandler(theMedia: Media) -> MediaHandler {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0071, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MediaHandler
}

/// `SetMediaHandler`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaHandler(theMedia: Media, mH: MediaHandlerComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaHandler")] fn SetMediaHandler(theMedia: Media, mH: MediaHandlerComponent) -> u32; }
    let __r = SetMediaHandler(theMedia, mH);
    __r as OSErr
}
/// `SetMediaHandler`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaHandler(theMedia: Media, mH: MediaHandlerComponent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0190, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) mH as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `BeginMediaEdits`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BeginMediaEdits(theMedia: Media) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BeginMediaEdits")] fn BeginMediaEdits(theMedia: Media) -> u32; }
    let __r = BeginMediaEdits(theMedia);
    __r as OSErr
}
/// `BeginMediaEdits`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BeginMediaEdits(theMedia: Media) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0072, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `EndMediaEdits`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EndMediaEdits(theMedia: Media) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndMediaEdits")] fn EndMediaEdits(theMedia: Media) -> u32; }
    let __r = EndMediaEdits(theMedia);
    __r as OSErr
}
/// `EndMediaEdits`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EndMediaEdits(theMedia: Media) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0073, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaDataHandlerDescription`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDataHandlerDescription")] pub fn GetMediaDataHandlerDescription(theMedia: Media, index: INTEGER, dhType: *mut OSType, creatorName: *mut u8, creatorManufacturer: *mut OSType);
}
/// `GetMediaDataHandlerDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaDataHandlerDescription(theMedia: Media, index: INTEGER, dhType: *mut OSType, creatorName: *mut u8, creatorManufacturer: *mut OSType) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x019E, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) dhType as usize as u32,
        a3 = in(reg) creatorName as usize as u32,
        a4 = in(reg) creatorManufacturer as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaDataHandler`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDataHandler")] pub fn GetMediaDataHandler(theMedia: Media, index: INTEGER) -> DataHandler;
}
/// `GetMediaDataHandler`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaDataHandler(theMedia: Media, index: INTEGER) -> DataHandler {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x019F, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as DataHandler
}

/// `SetMediaDataHandler`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaDataHandler(theMedia: Media, index: INTEGER, dataHandler: DataHandlerComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaDataHandler")] fn SetMediaDataHandler(theMedia: Media, index: INTEGER, dataHandler: DataHandlerComponent) -> u32; }
    let __r = SetMediaDataHandler(theMedia, index, dataHandler);
    __r as OSErr
}
/// `SetMediaDataHandler`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaDataHandler(theMedia: Media, index: INTEGER, dataHandler: DataHandlerComponent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x01A0, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) dataHandler as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaSampleDescriptionCount`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSampleDescriptionCount")] pub fn GetMediaSampleDescriptionCount(theMedia: Media) -> i32;
}
/// `GetMediaSampleDescriptionCount`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaSampleDescriptionCount(theMedia: Media) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0077, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaSampleDescription`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSampleDescription")] pub fn GetMediaSampleDescription(theMedia: Media, index: i32, descH: SampleDescriptionHandle);
}
/// `GetMediaSampleDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaSampleDescription(theMedia: Media, index: i32, descH: SampleDescriptionHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0078, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) descH as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `SetMediaSampleDescription`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaSampleDescription(theMedia: Media, index: i32, descH: SampleDescriptionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaSampleDescription")] fn SetMediaSampleDescription(theMedia: Media, index: i32, descH: SampleDescriptionHandle) -> u32; }
    let __r = SetMediaSampleDescription(theMedia, index, descH);
    __r as OSErr
}
/// `SetMediaSampleDescription`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaSampleDescription(theMedia: Media, index: i32, descH: SampleDescriptionHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x01D0, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) descH as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaSampleCount`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSampleCount")] pub fn GetMediaSampleCount(theMedia: Media) -> i32;
}
/// `GetMediaSampleCount`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaSampleCount(theMedia: Media) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0079, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SampleNumToMediaTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SampleNumToMediaTime")] pub fn SampleNumToMediaTime(theMedia: Media, logicalSampleNum: i32, sampleTime: *mut TimeValue, sampleDuration: *mut TimeValue);
}
/// `SampleNumToMediaTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SampleNumToMediaTime(theMedia: Media, logicalSampleNum: i32, sampleTime: *mut TimeValue, sampleDuration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x007A, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) logicalSampleNum as u32,
        a2 = in(reg) sampleTime as usize as u32,
        a3 = in(reg) sampleDuration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaTimeToSampleNum`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaTimeToSampleNum")] pub fn MediaTimeToSampleNum(theMedia: Media, time: TimeValue, sampleNum: *mut i32, sampleTime: *mut TimeValue, sampleDuration: *mut TimeValue);
}
/// `MediaTimeToSampleNum`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MediaTimeToSampleNum(theMedia: Media, time: TimeValue, sampleNum: *mut i32, sampleTime: *mut TimeValue, sampleDuration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x007B, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) sampleNum as usize as u32,
        a3 = in(reg) sampleTime as usize as u32,
        a4 = in(reg) sampleDuration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `AddMediaSample`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMediaSample(theMedia: Media, dataIn: Handle, inOffset: i32, size: u32, durationPerSample: TimeValue, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleFlags: INTEGER, sampleTime: *mut TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMediaSample")] fn AddMediaSample(theMedia: Media, dataIn: Handle, inOffset: i32, size: u32, durationPerSample: TimeValue, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleFlags: INTEGER, sampleTime: *mut TimeValue) -> u32; }
    let __r = AddMediaSample(theMedia, dataIn, inOffset, size, durationPerSample, sampleDescriptionH, numberOfSamples, sampleFlags, sampleTime);
    __r as OSErr
}
/// `AddMediaSample`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddMediaSample(theMedia: Media, dataIn: Handle, inOffset: i32, size: u32, durationPerSample: TimeValue, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleFlags: INTEGER, sampleTime: *mut TimeValue) -> OSErr {
    let __a: [u32; 9] = [theMedia as usize as u32, dataIn as usize as u32, inOffset as u32, size as u32, durationPerSample as u32, sampleDescriptionH as usize as u32, numberOfSamples as u32, sampleFlags as i32 as u32, sampleTime as usize as u32];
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
        "move.w (30,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x303C, 0x007C, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddMediaSampleReference`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMediaSampleReference(theMedia: Media, dataOffset: i32, size: u32, durationPerSample: TimeValue, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleFlags: INTEGER, sampleTime: *mut TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMediaSampleReference")] fn AddMediaSampleReference(theMedia: Media, dataOffset: i32, size: u32, durationPerSample: TimeValue, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleFlags: INTEGER, sampleTime: *mut TimeValue) -> u32; }
    let __r = AddMediaSampleReference(theMedia, dataOffset, size, durationPerSample, sampleDescriptionH, numberOfSamples, sampleFlags, sampleTime);
    __r as OSErr
}
/// `AddMediaSampleReference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddMediaSampleReference(theMedia: Media, dataOffset: i32, size: u32, durationPerSample: TimeValue, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleFlags: INTEGER, sampleTime: *mut TimeValue) -> OSErr {
    let __a: [u32; 8] = [theMedia as usize as u32, dataOffset as u32, size as u32, durationPerSample as u32, sampleDescriptionH as usize as u32, numberOfSamples as u32, sampleFlags as i32 as u32, sampleTime as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x303C, 0x007D, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMediaSample`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaSample(theMedia: Media, dataOut: Handle, maxSizeToGrow: i32, size: *mut i32, time: TimeValue, sampleTime: *mut TimeValue, durationPerSample: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfSamples: i32, numberOfSamples: *mut i32, sampleFlags: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSample")] fn GetMediaSample(theMedia: Media, dataOut: Handle, maxSizeToGrow: i32, size: *mut i32, time: TimeValue, sampleTime: *mut TimeValue, durationPerSample: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfSamples: i32, numberOfSamples: *mut i32, sampleFlags: *mut INTEGER) -> u32; }
    let __r = GetMediaSample(theMedia, dataOut, maxSizeToGrow, size, time, sampleTime, durationPerSample, sampleDescriptionH, sampleDescriptionIndex, maxNumberOfSamples, numberOfSamples, sampleFlags);
    __r as OSErr
}
/// `GetMediaSample`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaSample(theMedia: Media, dataOut: Handle, maxSizeToGrow: i32, size: *mut i32, time: TimeValue, sampleTime: *mut TimeValue, durationPerSample: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfSamples: i32, numberOfSamples: *mut i32, sampleFlags: *mut INTEGER) -> OSErr {
    let __a: [u32; 12] = [theMedia as usize as u32, dataOut as usize as u32, maxSizeToGrow as u32, size as usize as u32, time as u32, sampleTime as usize as u32, durationPerSample as usize as u32, sampleDescriptionH as usize as u32, sampleDescriptionIndex as usize as u32, maxNumberOfSamples as u32, numberOfSamples as usize as u32, sampleFlags as usize as u32];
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
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        ".short 0x303C, 0x007E, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMediaSampleReference`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaSampleReference(theMedia: Media, dataOffset: *mut i32, size: *mut i32, time: TimeValue, sampleTime: *mut TimeValue, durationPerSample: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfSamples: i32, numberOfSamples: *mut i32, sampleFlags: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSampleReference")] fn GetMediaSampleReference(theMedia: Media, dataOffset: *mut i32, size: *mut i32, time: TimeValue, sampleTime: *mut TimeValue, durationPerSample: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfSamples: i32, numberOfSamples: *mut i32, sampleFlags: *mut INTEGER) -> u32; }
    let __r = GetMediaSampleReference(theMedia, dataOffset, size, time, sampleTime, durationPerSample, sampleDescriptionH, sampleDescriptionIndex, maxNumberOfSamples, numberOfSamples, sampleFlags);
    __r as OSErr
}
/// `GetMediaSampleReference`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaSampleReference(theMedia: Media, dataOffset: *mut i32, size: *mut i32, time: TimeValue, sampleTime: *mut TimeValue, durationPerSample: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfSamples: i32, numberOfSamples: *mut i32, sampleFlags: *mut INTEGER) -> OSErr {
    let __a: [u32; 11] = [theMedia as usize as u32, dataOffset as usize as u32, size as usize as u32, time as u32, sampleTime as usize as u32, durationPerSample as usize as u32, sampleDescriptionH as usize as u32, sampleDescriptionIndex as usize as u32, maxNumberOfSamples as u32, numberOfSamples as usize as u32, sampleFlags as usize as u32];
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
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        ".short 0x303C, 0x007F, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMediaShadowSync`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaShadowSync(theMedia: Media, frameDiffSampleNum: i32, syncSampleNum: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaShadowSync")] fn SetMediaShadowSync(theMedia: Media, frameDiffSampleNum: i32, syncSampleNum: i32) -> u32; }
    let __r = SetMediaShadowSync(theMedia, frameDiffSampleNum, syncSampleNum);
    __r as OSErr
}
/// `SetMediaShadowSync`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaShadowSync(theMedia: Media, frameDiffSampleNum: i32, syncSampleNum: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0121, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) frameDiffSampleNum as u32,
        a2 = in(reg) syncSampleNum as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMediaShadowSync`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaShadowSync(theMedia: Media, frameDiffSampleNum: i32, syncSampleNum: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaShadowSync")] fn GetMediaShadowSync(theMedia: Media, frameDiffSampleNum: i32, syncSampleNum: *mut i32) -> u32; }
    let __r = GetMediaShadowSync(theMedia, frameDiffSampleNum, syncSampleNum);
    __r as OSErr
}
/// `GetMediaShadowSync`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaShadowSync(theMedia: Media, frameDiffSampleNum: i32, syncSampleNum: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0122, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) frameDiffSampleNum as u32,
        a2 = in(reg) syncSampleNum as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InsertMediaIntoTrack`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertMediaIntoTrack(theTrack: Track, trackStart: TimeValue, mediaTime: TimeValue, mediaDuration: TimeValue, mediaRate: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertMediaIntoTrack")] fn InsertMediaIntoTrack(theTrack: Track, trackStart: TimeValue, mediaTime: TimeValue, mediaDuration: TimeValue, mediaRate: Fixed) -> u32; }
    let __r = InsertMediaIntoTrack(theTrack, trackStart, mediaTime, mediaDuration, mediaRate);
    __r as OSErr
}
/// `InsertMediaIntoTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertMediaIntoTrack(theTrack: Track, trackStart: TimeValue, mediaTime: TimeValue, mediaDuration: TimeValue, mediaRate: Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0183, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) trackStart as u32,
        a2 = in(reg) mediaTime as u32,
        a3 = in(reg) mediaDuration as u32,
        a4 = in(reg) mediaRate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InsertTrackSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertTrackSegment(srcTrack: Track, dstTrack: Track, srcIn: TimeValue, srcDuration: TimeValue, dstIn: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertTrackSegment")] fn InsertTrackSegment(srcTrack: Track, dstTrack: Track, srcIn: TimeValue, srcDuration: TimeValue, dstIn: TimeValue) -> u32; }
    let __r = InsertTrackSegment(srcTrack, dstTrack, srcIn, srcDuration, dstIn);
    __r as OSErr
}
/// `InsertTrackSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertTrackSegment(srcTrack: Track, dstTrack: Track, srcIn: TimeValue, srcDuration: TimeValue, dstIn: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0085, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcTrack as usize as u32,
        a1 = in(reg) dstTrack as usize as u32,
        a2 = in(reg) srcIn as u32,
        a3 = in(reg) srcDuration as u32,
        a4 = in(reg) dstIn as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InsertMovieSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertMovieSegment(srcMovie: Movie, dstMovie: Movie, srcIn: TimeValue, srcDuration: TimeValue, dstIn: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertMovieSegment")] fn InsertMovieSegment(srcMovie: Movie, dstMovie: Movie, srcIn: TimeValue, srcDuration: TimeValue, dstIn: TimeValue) -> u32; }
    let __r = InsertMovieSegment(srcMovie, dstMovie, srcIn, srcDuration, dstIn);
    __r as OSErr
}
/// `InsertMovieSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertMovieSegment(srcMovie: Movie, dstMovie: Movie, srcIn: TimeValue, srcDuration: TimeValue, dstIn: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0086, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcMovie as usize as u32,
        a1 = in(reg) dstMovie as usize as u32,
        a2 = in(reg) srcIn as u32,
        a3 = in(reg) srcDuration as u32,
        a4 = in(reg) dstIn as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InsertEmptyTrackSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertEmptyTrackSegment(dstTrack: Track, dstIn: TimeValue, dstDuration: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertEmptyTrackSegment")] fn InsertEmptyTrackSegment(dstTrack: Track, dstIn: TimeValue, dstDuration: TimeValue) -> u32; }
    let __r = InsertEmptyTrackSegment(dstTrack, dstIn, dstDuration);
    __r as OSErr
}
/// `InsertEmptyTrackSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertEmptyTrackSegment(dstTrack: Track, dstIn: TimeValue, dstDuration: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0087, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dstTrack as usize as u32,
        a1 = in(reg) dstIn as u32,
        a2 = in(reg) dstDuration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InsertEmptyMovieSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InsertEmptyMovieSegment(dstMovie: Movie, dstIn: TimeValue, dstDuration: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertEmptyMovieSegment")] fn InsertEmptyMovieSegment(dstMovie: Movie, dstIn: TimeValue, dstDuration: TimeValue) -> u32; }
    let __r = InsertEmptyMovieSegment(dstMovie, dstIn, dstDuration);
    __r as OSErr
}
/// `InsertEmptyMovieSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertEmptyMovieSegment(dstMovie: Movie, dstIn: TimeValue, dstDuration: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0088, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) dstMovie as usize as u32,
        a1 = in(reg) dstIn as u32,
        a2 = in(reg) dstDuration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteTrackSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteTrackSegment(theTrack: Track, in_: TimeValue, duration: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteTrackSegment")] fn DeleteTrackSegment(theTrack: Track, in_: TimeValue, duration: TimeValue) -> u32; }
    let __r = DeleteTrackSegment(theTrack, in_, duration);
    __r as OSErr
}
/// `DeleteTrackSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteTrackSegment(theTrack: Track, in_: TimeValue, duration: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0089, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) in_ as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteMovieSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteMovieSegment(theMovie: Movie, in_: TimeValue, duration: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteMovieSegment")] fn DeleteMovieSegment(theMovie: Movie, in_: TimeValue, duration: TimeValue) -> u32; }
    let __r = DeleteMovieSegment(theMovie, in_, duration);
    __r as OSErr
}
/// `DeleteMovieSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteMovieSegment(theMovie: Movie, in_: TimeValue, duration: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x008A, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) in_ as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ScaleTrackSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ScaleTrackSegment(theTrack: Track, in_: TimeValue, oldDuration: TimeValue, newDuration: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScaleTrackSegment")] fn ScaleTrackSegment(theTrack: Track, in_: TimeValue, oldDuration: TimeValue, newDuration: TimeValue) -> u32; }
    let __r = ScaleTrackSegment(theTrack, in_, oldDuration, newDuration);
    __r as OSErr
}
/// `ScaleTrackSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ScaleTrackSegment(theTrack: Track, in_: TimeValue, oldDuration: TimeValue, newDuration: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x008B, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) in_ as u32,
        a2 = in(reg) oldDuration as u32,
        a3 = in(reg) newDuration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ScaleMovieSegment`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ScaleMovieSegment(theMovie: Movie, in_: TimeValue, oldDuration: TimeValue, newDuration: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScaleMovieSegment")] fn ScaleMovieSegment(theMovie: Movie, in_: TimeValue, oldDuration: TimeValue, newDuration: TimeValue) -> u32; }
    let __r = ScaleMovieSegment(theMovie, in_, oldDuration, newDuration);
    __r as OSErr
}
/// `ScaleMovieSegment`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ScaleMovieSegment(theMovie: Movie, in_: TimeValue, oldDuration: TimeValue, newDuration: TimeValue) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x008C, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) in_ as u32,
        a2 = in(reg) oldDuration as u32,
        a3 = in(reg) newDuration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CutMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CutMovieSelection")] pub fn CutMovieSelection(theMovie: Movie) -> Movie;
}
/// `CutMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CutMovieSelection(theMovie: Movie) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x008D, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyMovieSelection")] pub fn CopyMovieSelection(theMovie: Movie) -> Movie;
}
/// `CopyMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyMovieSelection(theMovie: Movie) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x008E, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PasteMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PasteMovieSelection")] pub fn PasteMovieSelection(theMovie: Movie, src: Movie);
}
/// `PasteMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PasteMovieSelection(theMovie: Movie, src: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x008F, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) src as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMovieSelection")] pub fn AddMovieSelection(theMovie: Movie, src: Movie);
}
/// `AddMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddMovieSelection(theMovie: Movie, src: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0152, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) src as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClearMovieSelection`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClearMovieSelection")] pub fn ClearMovieSelection(theMovie: Movie);
}
/// `ClearMovieSelection`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClearMovieSelection(theMovie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00E1, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PasteHandleIntoMovie`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PasteHandleIntoMovie(h: Handle, handleType: OSType, theMovie: Movie, flags: i32, userComp: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PasteHandleIntoMovie")] fn PasteHandleIntoMovie(h: Handle, handleType: OSType, theMovie: Movie, flags: i32, userComp: ComponentInstance) -> u32; }
    let __r = PasteHandleIntoMovie(h, handleType, theMovie, flags, userComp);
    __r as OSErr
}
/// `PasteHandleIntoMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PasteHandleIntoMovie(h: Handle, handleType: OSType, theMovie: Movie, flags: i32, userComp: ComponentInstance) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x00CB, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) handleType as u32,
        a2 = in(reg) theMovie as usize as u32,
        a3 = in(reg) flags as u32,
        a4 = in(reg) userComp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PutMovieIntoTypedHandle`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PutMovieIntoTypedHandle(theMovie: Movie, targetTrack: Track, handleType: OSType, publicMovie: Handle, start: TimeValue, dur: TimeValue, flags: i32, userComp: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutMovieIntoTypedHandle")] fn PutMovieIntoTypedHandle(theMovie: Movie, targetTrack: Track, handleType: OSType, publicMovie: Handle, start: TimeValue, dur: TimeValue, flags: i32, userComp: ComponentInstance) -> u32; }
    let __r = PutMovieIntoTypedHandle(theMovie, targetTrack, handleType, publicMovie, start, dur, flags, userComp);
    __r as OSErr
}
/// `PutMovieIntoTypedHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PutMovieIntoTypedHandle(theMovie: Movie, targetTrack: Track, handleType: OSType, publicMovie: Handle, start: TimeValue, dur: TimeValue, flags: i32, userComp: ComponentInstance) -> OSErr {
    let __a: [u32; 8] = [theMovie as usize as u32, targetTrack as usize as u32, handleType as u32, publicMovie as usize as u32, start as u32, dur as u32, flags as u32, userComp as usize as u32];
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
        ".short 0x303C, 0x01CD, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IsScrapMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsScrapMovie")] pub fn IsScrapMovie(targetTrack: Track) -> Component;
}
/// `IsScrapMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsScrapMovie(targetTrack: Track) -> Component {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00CC, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) targetTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Component
}

/// `CopyTrackSettings`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CopyTrackSettings(srcTrack: Track, dstTrack: Track) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyTrackSettings")] fn CopyTrackSettings(srcTrack: Track, dstTrack: Track) -> u32; }
    let __r = CopyTrackSettings(srcTrack, dstTrack);
    __r as OSErr
}
/// `CopyTrackSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyTrackSettings(srcTrack: Track, dstTrack: Track) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0153, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcTrack as usize as u32,
        a1 = in(reg) dstTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CopyMovieSettings`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CopyMovieSettings(srcMovie: Movie, dstMovie: Movie) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyMovieSettings")] fn CopyMovieSettings(srcMovie: Movie, dstMovie: Movie) -> u32; }
    let __r = CopyMovieSettings(srcMovie, dstMovie);
    __r as OSErr
}
/// `CopyMovieSettings`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyMovieSettings(srcMovie: Movie, dstMovie: Movie) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0154, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcMovie as usize as u32,
        a1 = in(reg) dstMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewMovieEditState`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieEditState")] pub fn NewMovieEditState(theMovie: Movie) -> MovieEditState;
}
/// `NewMovieEditState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieEditState(theMovie: Movie) -> MovieEditState {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0104, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MovieEditState
}

/// `UseMovieEditState`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UseMovieEditState(theMovie: Movie, toState: MovieEditState) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UseMovieEditState")] fn UseMovieEditState(theMovie: Movie, toState: MovieEditState) -> u32; }
    let __r = UseMovieEditState(theMovie, toState);
    __r as OSErr
}
/// `UseMovieEditState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UseMovieEditState(theMovie: Movie, toState: MovieEditState) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0105, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) toState as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeMovieEditState`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeMovieEditState(state: MovieEditState) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMovieEditState")] fn DisposeMovieEditState(state: MovieEditState) -> u32; }
    let __r = DisposeMovieEditState(state);
    __r as OSErr
}
/// `DisposeMovieEditState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMovieEditState(state: MovieEditState) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0106, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) state as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewTrackEditState`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewTrackEditState")] pub fn NewTrackEditState(theTrack: Track) -> TrackEditState;
}
/// `NewTrackEditState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewTrackEditState(theTrack: Track) -> TrackEditState {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0107, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TrackEditState
}

/// `UseTrackEditState`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UseTrackEditState(theTrack: Track, state: TrackEditState) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UseTrackEditState")] fn UseTrackEditState(theTrack: Track, state: TrackEditState) -> u32; }
    let __r = UseTrackEditState(theTrack, state);
    __r as OSErr
}
/// `UseTrackEditState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UseTrackEditState(theTrack: Track, state: TrackEditState) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0108, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) state as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeTrackEditState`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeTrackEditState(state: TrackEditState) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeTrackEditState")] fn DisposeTrackEditState(state: TrackEditState) -> u32; }
    let __r = DisposeTrackEditState(state);
    __r as OSErr
}
/// `DisposeTrackEditState`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeTrackEditState(state: TrackEditState) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0109, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) state as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ConvertFileToMovieFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ConvertFileToMovieFile(inputFile: *const FSSpec, outputFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, resID: *mut INTEGER, flags: i32, userComp: ComponentInstance, proc: MovieProgressProcPtr, refcon: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertFileToMovieFile")] fn ConvertFileToMovieFile(inputFile: *const FSSpec, outputFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, resID: *mut INTEGER, flags: i32, userComp: ComponentInstance, proc: MovieProgressProcPtr, refcon: i32) -> u32; }
    let __r = ConvertFileToMovieFile(inputFile, outputFile, creator, scriptTag, resID, flags, userComp, proc, refcon);
    __r as OSErr
}
/// `ConvertFileToMovieFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ConvertFileToMovieFile(inputFile: *const FSSpec, outputFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, resID: *mut INTEGER, flags: i32, userComp: ComponentInstance, proc: MovieProgressProcPtr, refcon: i32) -> OSErr {
    let __a: [u32; 9] = [inputFile as usize as u32, outputFile as usize as u32, creator as u32, scriptTag as i32 as u32, resID as usize as u32, flags as u32, userComp as usize as u32, ::core::mem::transmute::<MovieProgressProcPtr, u32>(proc), refcon as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x303C, 0x01CB, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ConvertMovieToFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ConvertMovieToFile(theMovie: Movie, onlyTrack: Track, outputFile: *const FSSpec, fileType: OSType, creator: OSType, scriptTag: ScriptCode, resID: *mut INTEGER, flags: i32, userComp: ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertMovieToFile")] fn ConvertMovieToFile(theMovie: Movie, onlyTrack: Track, outputFile: *const FSSpec, fileType: OSType, creator: OSType, scriptTag: ScriptCode, resID: *mut INTEGER, flags: i32, userComp: ComponentInstance) -> u32; }
    let __r = ConvertMovieToFile(theMovie, onlyTrack, outputFile, fileType, creator, scriptTag, resID, flags, userComp);
    __r as OSErr
}
/// `ConvertMovieToFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ConvertMovieToFile(theMovie: Movie, onlyTrack: Track, outputFile: *const FSSpec, fileType: OSType, creator: OSType, scriptTag: ScriptCode, resID: *mut INTEGER, flags: i32, userComp: ComponentInstance) -> OSErr {
    let __a: [u32; 9] = [theMovie as usize as u32, onlyTrack as usize as u32, outputFile as usize as u32, fileType as u32, creator as u32, scriptTag as i32 as u32, resID as usize as u32, flags as u32, userComp as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x303C, 0x01CC, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TrackTimeToMediaTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrackTimeToMediaTime")] pub fn TrackTimeToMediaTime(value: TimeValue, theTrack: Track) -> TimeValue;
}
/// `TrackTimeToMediaTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TrackTimeToMediaTime(value: TimeValue, theTrack: Track) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0096, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) value as u32,
        a1 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackEditRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackEditRate")] pub fn GetTrackEditRate(theTrack: Track, atTime: TimeValue) -> Fixed;
}
/// `GetTrackEditRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackEditRate(theTrack: Track, atTime: TimeValue) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0123, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) atTime as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieDataSize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieDataSize")] pub fn GetMovieDataSize(theMovie: Movie, startTime: TimeValue, duration: TimeValue) -> i32;
}
