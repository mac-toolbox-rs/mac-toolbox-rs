/// `GetMovieDataSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieDataSize(theMovie: Movie, startTime: TimeValue, duration: TimeValue) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0098, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) startTime as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackDataSize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackDataSize")] pub fn GetTrackDataSize(theTrack: Track, startTime: TimeValue, duration: TimeValue) -> i32;
}
/// `GetTrackDataSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackDataSize(theTrack: Track, startTime: TimeValue, duration: TimeValue) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0149, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) startTime as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaDataSize`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDataSize")] pub fn GetMediaDataSize(theMedia: Media, startTime: TimeValue, duration: TimeValue) -> i32;
}
/// `GetMediaDataSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaDataSize(theMedia: Media, startTime: TimeValue, duration: TimeValue) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0099, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) startTime as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `PtInMovie`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInMovie(theMovie: Movie, pt: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInMovie")] fn PtInMovie(theMovie: Movie, pt: Point) -> u32; }
    let __r = PtInMovie(theMovie, pt);
    __r as Boolean
}
/// `PtInMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInMovie(theMovie: Movie, pt: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x009A, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) pt as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PtInTrack`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInTrack(theTrack: Track, pt: Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInTrack")] fn PtInTrack(theTrack: Track, pt: Point) -> u32; }
    let __r = PtInTrack(theTrack, pt);
    __r as Boolean
}
/// `PtInTrack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PtInTrack(theTrack: Track, pt: Point) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x009B, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) pt as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieLanguage`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieLanguage")] pub fn SetMovieLanguage(theMovie: Movie, language: i32);
}
/// `SetMovieLanguage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieLanguage(theMovie: Movie, language: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x009C, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) language as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetUserData`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetUserData(theUserData: UserData, data: Handle, udType: OSType, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetUserData")] fn GetUserData(theUserData: UserData, data: Handle, udType: OSType, index: i32) -> u32; }
    let __r = GetUserData(theUserData, data, udType, index);
    __r as OSErr
}
/// `GetUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetUserData(theUserData: UserData, data: Handle, udType: OSType, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x009E, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) udType as u32,
        a3 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddUserData`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddUserData(theUserData: UserData, data: Handle, udType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddUserData")] fn AddUserData(theUserData: UserData, data: Handle, udType: OSType) -> u32; }
    let __r = AddUserData(theUserData, data, udType);
    __r as OSErr
}
/// `AddUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddUserData(theUserData: UserData, data: Handle, udType: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x009F, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) udType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveUserData`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveUserData(theUserData: UserData, udType: OSType, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveUserData")] fn RemoveUserData(theUserData: UserData, udType: OSType, index: i32) -> u32; }
    let __r = RemoveUserData(theUserData, udType, index);
    __r as OSErr
}
/// `RemoveUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveUserData(theUserData: UserData, udType: OSType, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00A0, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) udType as u32,
        a2 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CountUserDataType`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountUserDataType(theUserData: UserData, udType: OSType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountUserDataType")] fn CountUserDataType(theUserData: UserData, udType: OSType) -> u32; }
    let __r = CountUserDataType(theUserData, udType);
    __r as INTEGER
}
/// `CountUserDataType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountUserDataType(theUserData: UserData, udType: OSType) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x014B, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) udType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNextUserDataType`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextUserDataType")] pub fn GetNextUserDataType(theUserData: UserData, udType: OSType) -> i32;
}
/// `GetNextUserDataType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextUserDataType(theUserData: UserData, udType: OSType) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x01A5, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) udType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `GetUserDataItem`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetUserDataItem(theUserData: UserData, data: *mut c_void, size: i32, udType: OSType, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetUserDataItem")] fn GetUserDataItem(theUserData: UserData, data: *mut c_void, size: i32, udType: OSType, index: i32) -> u32; }
    let __r = GetUserDataItem(theUserData, data, size, udType, index);
    __r as OSErr
}
/// `GetUserDataItem`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetUserDataItem(theUserData: UserData, data: *mut c_void, size: i32, udType: OSType, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0126, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) size as u32,
        a3 = in(reg) udType as u32,
        a4 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetUserDataItem`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetUserDataItem(theUserData: UserData, data: *mut c_void, size: i32, udType: OSType, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetUserDataItem")] fn SetUserDataItem(theUserData: UserData, data: *mut c_void, size: i32, udType: OSType, index: i32) -> u32; }
    let __r = SetUserDataItem(theUserData, data, size, udType, index);
    __r as OSErr
}
/// `SetUserDataItem`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetUserDataItem(theUserData: UserData, data: *mut c_void, size: i32, udType: OSType, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x012E, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) size as u32,
        a3 = in(reg) udType as u32,
        a4 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddUserDataText`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddUserDataText(theUserData: UserData, data: Handle, udType: OSType, index: i32, itlRegionTag: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddUserDataText")] fn AddUserDataText(theUserData: UserData, data: Handle, udType: OSType, index: i32, itlRegionTag: INTEGER) -> u32; }
    let __r = AddUserDataText(theUserData, data, udType, index, itlRegionTag);
    __r as OSErr
}
/// `AddUserDataText`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddUserDataText(theUserData: UserData, data: Handle, udType: OSType, index: i32, itlRegionTag: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x303C, 0x014C, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) udType as u32,
        a3 = in(reg) index as u32,
        a4 = in(reg) itlRegionTag as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetUserDataText`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetUserDataText(theUserData: UserData, data: Handle, udType: OSType, index: i32, itlRegionTag: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetUserDataText")] fn GetUserDataText(theUserData: UserData, data: Handle, udType: OSType, index: i32, itlRegionTag: INTEGER) -> u32; }
    let __r = GetUserDataText(theUserData, data, udType, index, itlRegionTag);
    __r as OSErr
}
/// `GetUserDataText`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetUserDataText(theUserData: UserData, data: Handle, udType: OSType, index: i32, itlRegionTag: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        ".short 0x303C, 0x014D, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) udType as u32,
        a3 = in(reg) index as u32,
        a4 = in(reg) itlRegionTag as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveUserDataText`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveUserDataText(theUserData: UserData, udType: OSType, index: i32, itlRegionTag: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveUserDataText")] fn RemoveUserDataText(theUserData: UserData, udType: OSType, index: i32, itlRegionTag: INTEGER) -> u32; }
    let __r = RemoveUserDataText(theUserData, udType, index, itlRegionTag);
    __r as OSErr
}
/// `RemoveUserDataText`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveUserDataText(theUserData: UserData, udType: OSType, index: i32, itlRegionTag: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x014E, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) udType as u32,
        a2 = in(reg) index as u32,
        a3 = in(reg) itlRegionTag as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewUserData`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewUserData(theUserData: *mut UserData) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewUserData")] fn NewUserData(theUserData: *mut UserData) -> u32; }
    let __r = NewUserData(theUserData);
    __r as OSErr
}
/// `NewUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewUserData(theUserData: *mut UserData) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x012F, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeUserData`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeUserData(theUserData: UserData) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeUserData")] fn DisposeUserData(theUserData: UserData) -> u32; }
    let __r = DisposeUserData(theUserData);
    __r as OSErr
}
/// `DisposeUserData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeUserData(theUserData: UserData) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0130, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewUserDataFromHandle`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewUserDataFromHandle(h: Handle, theUserData: *mut UserData) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewUserDataFromHandle")] fn NewUserDataFromHandle(h: Handle, theUserData: *mut UserData) -> u32; }
    let __r = NewUserDataFromHandle(h, theUserData);
    __r as OSErr
}
/// `NewUserDataFromHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewUserDataFromHandle(h: Handle, theUserData: *mut UserData) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0131, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) h as usize as u32,
        a1 = in(reg) theUserData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PutUserDataIntoHandle`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PutUserDataIntoHandle(theUserData: UserData, h: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutUserDataIntoHandle")] fn PutUserDataIntoHandle(theUserData: UserData, h: Handle) -> u32; }
    let __r = PutUserDataIntoHandle(theUserData, h);
    __r as OSErr
}
/// `PutUserDataIntoHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PutUserDataIntoHandle(theUserData: UserData, h: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0132, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theUserData as usize as u32,
        a1 = in(reg) h as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaNextInterestingTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaNextInterestingTime")] pub fn GetMediaNextInterestingTime(theMedia: Media, interestingTimeFlags: INTEGER, time: TimeValue, rate: Fixed, interestingTime: *mut TimeValue, interestingDuration: *mut TimeValue);
}
/// `GetMediaNextInterestingTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaNextInterestingTime(theMedia: Media, interestingTimeFlags: INTEGER, time: TimeValue, rate: Fixed, interestingTime: *mut TimeValue, interestingDuration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x016D, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) interestingTimeFlags as u16,
        a2 = in(reg) time as u32,
        a3 = in(reg) rate as u32,
        a4 = in(reg) interestingTime as usize as u32,
        a5 = in(reg) interestingDuration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackNextInterestingTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackNextInterestingTime")] pub fn GetTrackNextInterestingTime(theTrack: Track, interestingTimeFlags: INTEGER, time: TimeValue, rate: Fixed, interestingTime: *mut TimeValue, interestingDuration: *mut TimeValue);
}
/// `GetTrackNextInterestingTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackNextInterestingTime(theTrack: Track, interestingTimeFlags: INTEGER, time: TimeValue, rate: Fixed, interestingTime: *mut TimeValue, interestingDuration: *mut TimeValue) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x00E2, 0xAAAA",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) interestingTimeFlags as u16,
        a2 = in(reg) time as u32,
        a3 = in(reg) rate as u32,
        a4 = in(reg) interestingTime as usize as u32,
        a5 = in(reg) interestingDuration as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieNextInterestingTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieNextInterestingTime")] pub fn GetMovieNextInterestingTime(theMovie: Movie, interestingTimeFlags: INTEGER, numMediaTypes: INTEGER, whichMediaTypes: *const OSType, time: TimeValue, rate: Fixed, interestingTime: *mut TimeValue, interestingDuration: *mut TimeValue);
}
/// `GetMovieNextInterestingTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieNextInterestingTime(theMovie: Movie, interestingTimeFlags: INTEGER, numMediaTypes: INTEGER, whichMediaTypes: *const OSType, time: TimeValue, rate: Fixed, interestingTime: *mut TimeValue, interestingDuration: *mut TimeValue) {
    let __a: [u32; 8] = [theMovie as usize as u32, interestingTimeFlags as i32 as u32, numMediaTypes as i32 as u32, whichMediaTypes as usize as u32, time as u32, rate as u32, interestingTime as usize as u32, interestingDuration as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x303C, 0x010E, 0xAAAA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CreateMovieFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateMovieFile(fileSpec: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, resRefNum: *mut INTEGER, newMovie: *mut Movie) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateMovieFile")] fn CreateMovieFile(fileSpec: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, resRefNum: *mut INTEGER, newMovie: *mut Movie) -> u32; }
    let __r = CreateMovieFile(fileSpec, creator, scriptTag, createMovieFileFlags, resRefNum, newMovie);
    __r as OSErr
}
/// `CreateMovieFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CreateMovieFile(fileSpec: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, resRefNum: *mut INTEGER, newMovie: *mut Movie) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0191, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileSpec as usize as u32,
        a1 = in(reg) creator as u32,
        a2 = in(reg) scriptTag as u16,
        a3 = in(reg) createMovieFileFlags as u32,
        a4 = in(reg) resRefNum as usize as u32,
        a5 = in(reg) newMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DeleteMovieFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteMovieFile(fileSpec: *const FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteMovieFile")] fn DeleteMovieFile(fileSpec: *const FSSpec) -> u32; }
    let __r = DeleteMovieFile(fileSpec);
    __r as OSErr
}
/// `DeleteMovieFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteMovieFile(fileSpec: *const FSSpec) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0175, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileSpec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewMovieFromHandle`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewMovieFromHandle(theMovie: *mut Movie, h: Handle, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromHandle")] fn NewMovieFromHandle(theMovie: *mut Movie, h: Handle, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> u32; }
    let __r = NewMovieFromHandle(theMovie, h, newMovieFlags, dataRefWasChanged);
    __r as OSErr
}
/// `NewMovieFromHandle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieFromHandle(theMovie: *mut Movie, h: Handle, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x00F1, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) h as usize as u32,
        a2 = in(reg) newMovieFlags as u16,
        a3 = in(reg) dataRefWasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewMovieFromDataFork`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewMovieFromDataFork(theMovie: *mut Movie, fRefNum: INTEGER, fileOffset: i32, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromDataFork")] fn NewMovieFromDataFork(theMovie: *mut Movie, fRefNum: INTEGER, fileOffset: i32, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> u32; }
    let __r = NewMovieFromDataFork(theMovie, fRefNum, fileOffset, newMovieFlags, dataRefWasChanged);
    __r as OSErr
}
/// `NewMovieFromDataFork`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieFromDataFork(theMovie: *mut Movie, fRefNum: INTEGER, fileOffset: i32, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x01B3, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) fRefNum as u16,
        a2 = in(reg) fileOffset as u32,
        a3 = in(reg) newMovieFlags as u16,
        a4 = in(reg) dataRefWasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddMovieResource`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMovieResource(theMovie: Movie, resRefNum: INTEGER, resId: *mut INTEGER, resName: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMovieResource")] fn AddMovieResource(theMovie: Movie, resRefNum: INTEGER, resId: *mut INTEGER, resName: StringPtr) -> u32; }
    let __r = AddMovieResource(theMovie, resRefNum, resId, resName);
    __r as OSErr
}
/// `AddMovieResource`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddMovieResource(theMovie: Movie, resRefNum: INTEGER, resId: *mut INTEGER, resName: StringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x00D7, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) resRefNum as u16,
        a2 = in(reg) resId as usize as u32,
        a3 = in(reg) resName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UpdateMovieResource`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateMovieResource(theMovie: Movie, resRefNum: INTEGER, resId: INTEGER, resName: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateMovieResource")] fn UpdateMovieResource(theMovie: Movie, resRefNum: INTEGER, resId: INTEGER, resName: StringPtr) -> u32; }
    let __r = UpdateMovieResource(theMovie, resRefNum, resId, resName);
    __r as OSErr
}
/// `UpdateMovieResource`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateMovieResource(theMovie: Movie, resRefNum: INTEGER, resId: INTEGER, resName: StringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x00D8, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) resRefNum as u16,
        a2 = in(reg) resId as u16,
        a3 = in(reg) resName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveMovieResource`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveMovieResource(resRefNum: INTEGER, resId: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveMovieResource")] fn RemoveMovieResource(resRefNum: INTEGER, resId: INTEGER) -> u32; }
    let __r = RemoveMovieResource(resRefNum, resId);
    __r as OSErr
}
/// `RemoveMovieResource`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveMovieResource(resRefNum: INTEGER, resId: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0176, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) resRefNum as u16,
        a1 = in(reg) resId as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `HasMovieChanged`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HasMovieChanged(theMovie: Movie) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HasMovieChanged")] fn HasMovieChanged(theMovie: Movie) -> u32; }
    let __r = HasMovieChanged(theMovie);
    __r as Boolean
}
/// `HasMovieChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HasMovieChanged(theMovie: Movie) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00D9, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClearMovieChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClearMovieChanged")] pub fn ClearMovieChanged(theMovie: Movie);
}
/// `ClearMovieChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClearMovieChanged(theMovie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0113, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlattenMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlattenMovie")] pub fn FlattenMovie(theMovie: Movie, movieFlattenFlags: i32, theFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, resId: *mut INTEGER, resName: StringPtr);
}
/// `FlattenMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlattenMovie(theMovie: Movie, movieFlattenFlags: i32, theFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, resId: *mut INTEGER, resName: StringPtr) {
    let __a: [u32; 8] = [theMovie as usize as u32, movieFlattenFlags as u32, theFile as usize as u32, creator as u32, scriptTag as i32 as u32, createMovieFileFlags as u32, resId as usize as u32, resName as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x303C, 0x019B, 0xAAAA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlattenMovieData`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlattenMovieData")] pub fn FlattenMovieData(theMovie: Movie, movieFlattenFlags: i32, theFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32) -> Movie;
}
/// `FlattenMovieData`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlattenMovieData(theMovie: Movie, movieFlattenFlags: i32, theFile: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.w {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x019C, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) movieFlattenFlags as u32,
        a2 = in(reg) theFile as usize as u32,
        a3 = in(reg) creator as u32,
        a4 = in(reg) scriptTag as u16,
        a5 = in(reg) createMovieFileFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieProgressProc`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieProgressProc")] pub fn SetMovieProgressProc(theMovie: Movie, p: MovieProgressProcPtr, refcon: i32);
}
/// `SetMovieProgressProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieProgressProc(theMovie: Movie, p: MovieProgressProcPtr, refcon: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x019A, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<MovieProgressProcPtr, u32>(p),
        a2 = in(reg) refcon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetVideoMediaGraphicsMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetVideoMediaGraphicsMode(mh: MediaHandler, graphicsMode: *mut i32, opColor: *mut RGBColor) -> HandlerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) graphicsMode as usize as u32,
        a2 = in(reg) opColor as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as HandlerError
}

/// `SetVideoMediaGraphicsMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetVideoMediaGraphicsMode(mh: MediaHandler, graphicsMode: i32, opColor: *const RGBColor) -> HandlerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) graphicsMode as u32,
        a2 = in(reg) opColor as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as HandlerError
}

/// `GetSoundMediaBalance`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSoundMediaBalance(mh: MediaHandler, balance: *mut INTEGER) -> HandlerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) balance as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as HandlerError
}

/// `SetSoundMediaBalance`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSoundMediaBalance(mh: MediaHandler, balance: INTEGER) -> HandlerError {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) balance as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as HandlerError
}

/// `SetTextProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTextProc(mh: MediaHandler, TextProc: TextMediaProcPtr, refcon: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0101, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<TextMediaProcPtr, u32>(TextProc),
        a2 = in(reg) refcon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `AddTextSample`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddTextSample(mh: MediaHandler, text: Ptr, size: u32, fontNum: INTEGER, fontSize: INTEGER, textFace: Style, textColor: *mut RGBColor, backColor: *mut RGBColor, textJustification: INTEGER, textBox: *mut Rect, displayFlags: i32, scrollDelay: TimeValue, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor, duration: TimeValue, sampleTime: *mut TimeValue) -> ComponentResult {
    let __a: [u32; 17] = [mh as usize as u32, text as usize as u32, size as u32, fontNum as i32 as u32, fontSize as i32 as u32, textFace as u32, textColor as usize as u32, backColor as usize as u32, textJustification as i32 as u32, textBox as usize as u32, displayFlags as u32, scrollDelay as u32, hiliteStart as i32 as u32, hiliteEnd as i32 as u32, rgbHiliteColor as usize as u32, duration as u32, sampleTime as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.b (23,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.w (34,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        "move.w (50,%a0), -(%sp)",
        "move.w (54,%a0), -(%sp)",
        "move.l (56,%a0), -(%sp)",
        "move.l (60,%a0), -(%sp)",
        "move.l (64,%a0), -(%sp)",
        ".short 0x2F3C, 0x0034, 0x0102, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `AddTESample`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddTESample(mh: MediaHandler, hTE: TEHandle, backColor: *mut RGBColor, textJustification: INTEGER, textBox: *mut Rect, displayFlags: i32, scrollDelay: TimeValue, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor, duration: TimeValue, sampleTime: *mut TimeValue) -> ComponentResult {
    let __a: [u32; 12] = [mh as usize as u32, hTE as usize as u32, backColor as usize as u32, textJustification as i32 as u32, textBox as usize as u32, displayFlags as u32, scrollDelay as u32, hiliteStart as i32 as u32, hiliteEnd as i32 as u32, rgbHiliteColor as usize as u32, duration as u32, sampleTime as usize as u32];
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
        "move.w (30,%a0), -(%sp)",
        "move.w (34,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        ".short 0x2F3C, 0x0026, 0x0103, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `AddHiliteSample`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddHiliteSample(mh: MediaHandler, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor, duration: TimeValue, sampleTime: *mut TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0104, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) hiliteStart as u16,
        a2 = in(reg) hiliteEnd as u16,
        a3 = in(reg) rgbHiliteColor as usize as u32,
        a4 = in(reg) duration as u32,
        a5 = in(reg) sampleTime as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `FindNextText`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindNextText(mh: MediaHandler, Text: Ptr, size: i32, findFlags: INTEGER, startTime: TimeValue, foundTime: *mut TimeValue, foundDuration: *mut TimeValue, offset: *mut i32) -> ComponentResult {
    let __a: [u32; 8] = [mh as usize as u32, Text as usize as u32, size as u32, findFlags as i32 as u32, startTime as u32, foundTime as usize as u32, foundDuration as usize as u32, offset as usize as u32];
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
        "move.l (28,%a0), -(%sp)",
        ".short 0x2F3C, 0x001A, 0x0105, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `HiliteTextSample`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiliteTextSample(mh: MediaHandler, sampleTime: TimeValue, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0106, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) sampleTime as u32,
        a2 = in(reg) hiliteStart as u16,
        a3 = in(reg) hiliteEnd as u16,
        a4 = in(reg) rgbHiliteColor as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPosterBox`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPosterBox")] pub fn GetPosterBox(theMovie: Movie, boxRect: *mut Rect);
}
/// `GetPosterBox`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPosterBox(theMovie: Movie, boxRect: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x016F, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) boxRect as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetPosterBox`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetPosterBox")] pub fn SetPosterBox(theMovie: Movie, boxRect: *const Rect);
}
/// `SetPosterBox`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetPosterBox(theMovie: Movie, boxRect: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0170, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) boxRect as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieSegmentDisplayBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieSegmentDisplayBoundsRgn")] pub fn GetMovieSegmentDisplayBoundsRgn(theMovie: Movie, time: TimeValue, duration: TimeValue) -> RgnHandle;
}
/// `GetMovieSegmentDisplayBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieSegmentDisplayBoundsRgn(theMovie: Movie, time: TimeValue, duration: TimeValue) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x016C, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackSegmentDisplayBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackSegmentDisplayBoundsRgn")] pub fn GetTrackSegmentDisplayBoundsRgn(theTrack: Track, time: TimeValue, duration: TimeValue) -> RgnHandle;
}
/// `GetTrackSegmentDisplayBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackSegmentDisplayBoundsRgn(theTrack: Track, time: TimeValue, duration: TimeValue) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x016B, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieCoverProcs`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieCoverProcs")] pub fn SetMovieCoverProcs(theMovie: Movie, uncoverProc: MovieRgnCoverProc, coverProc: MovieRgnCoverProc, refcon: i32);
}
/// `SetMovieCoverProcs`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieCoverProcs(theMovie: Movie, uncoverProc: MovieRgnCoverProc, coverProc: MovieRgnCoverProc, refcon: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0179, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<MovieRgnCoverProc, u32>(uncoverProc),
        a2 = in(reg) ::core::mem::transmute::<MovieRgnCoverProc, u32>(coverProc),
        a3 = in(reg) refcon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackStatus`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackStatus")] pub fn GetTrackStatus(theTrack: Track) -> ComponentResult;
}
/// `GetTrackStatus`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTrackStatus(theTrack: Track) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0172, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieStatus`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieStatus")] pub fn GetMovieStatus(theMovie: Movie, firstProblemTrack: *mut Track) -> ComponentResult;
}
/// `GetMovieStatus`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieStatus(theMovie: Movie, firstProblemTrack: *mut Track) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0173, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) firstProblemTrack as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `PutMovieOnScrap`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PutMovieOnScrap(theMovie: Movie, movieScrapFlags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutMovieOnScrap")] fn PutMovieOnScrap(theMovie: Movie, movieScrapFlags: i32) -> u32; }
    let __r = PutMovieOnScrap(theMovie, movieScrapFlags);
    __r as OSErr
}
/// `PutMovieOnScrap`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PutMovieOnScrap(theMovie: Movie, movieScrapFlags: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x018C, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) movieScrapFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewMovieFromScrap`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromScrap")] pub fn NewMovieFromScrap(newMovieFlags: i32) -> Movie;
}
/// `NewMovieFromScrap`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieFromScrap(newMovieFlags: i32) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x018D, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) newMovieFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

/// `GetMediaDataRef`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaDataRef(theMedia: Media, index: INTEGER, dataRef: *mut Handle, dataRefType: *mut OSType, dataRefAttributes: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDataRef")] fn GetMediaDataRef(theMedia: Media, index: INTEGER, dataRef: *mut Handle, dataRefType: *mut OSType, dataRefAttributes: *mut i32) -> u32; }
    let __r = GetMediaDataRef(theMedia, index, dataRef, dataRefType, dataRefAttributes);
    __r as OSErr
}
/// `GetMediaDataRef`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaDataRef(theMedia: Media, index: INTEGER, dataRef: *mut Handle, dataRefType: *mut OSType, dataRefAttributes: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0197, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) dataRef as usize as u32,
        a3 = in(reg) dataRefType as usize as u32,
        a4 = in(reg) dataRefAttributes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMediaDataRef`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaDataRef(theMedia: Media, index: INTEGER, dataRef: Handle, dataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaDataRef")] fn SetMediaDataRef(theMedia: Media, index: INTEGER, dataRef: Handle, dataRefType: OSType) -> u32; }
    let __r = SetMediaDataRef(theMedia, index, dataRef, dataRefType);
    __r as OSErr
}
/// `SetMediaDataRef`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaDataRef(theMedia: Media, index: INTEGER, dataRef: Handle, dataRefType: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x01C9, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) dataRef as usize as u32,
        a3 = in(reg) dataRefType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddMediaDataRef`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMediaDataRef(theMedia: Media, index: *mut INTEGER, dataRef: Handle, dataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMediaDataRef")] fn AddMediaDataRef(theMedia: Media, index: *mut INTEGER, dataRef: Handle, dataRefType: OSType) -> u32; }
    let __r = AddMediaDataRef(theMedia, index, dataRef, dataRefType);
    __r as OSErr
}
/// `AddMediaDataRef`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddMediaDataRef(theMedia: Media, index: *mut INTEGER, dataRef: Handle, dataRefType: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0198, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) index as usize as u32,
        a2 = in(reg) dataRef as usize as u32,
        a3 = in(reg) dataRefType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMediaDataRefCount`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaDataRefCount(theMedia: Media, count: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDataRefCount")] fn GetMediaDataRefCount(theMedia: Media, count: *mut INTEGER) -> u32; }
    let __r = GetMediaDataRefCount(theMedia, count);
    __r as OSErr
}
/// `GetMediaDataRefCount`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMediaDataRefCount(theMedia: Media, count: *mut INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0199, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) count as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMoviePlayHints`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePlayHints")] pub fn SetMoviePlayHints(theMovie: Movie, flags: i32, flagsMask: i32);
}
/// `SetMoviePlayHints`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviePlayHints(theMovie: Movie, flags: i32, flagsMask: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x01A1, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) flags as u32,
        a2 = in(reg) flagsMask as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMediaPlayHints`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaPlayHints")] pub fn SetMediaPlayHints(theMedia: Media, flags: i32, flagsMask: i32);
}
/// `SetMediaPlayHints`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMediaPlayHints(theMedia: Media, flags: i32, flagsMask: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x01A2, 0xAAAA",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) flags as u32,
        a2 = in(reg) flagsMask as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetMovie")] pub fn MCSetMovie(mc: MovieController, theMovie: Movie, movieWindow: WindowPtr, where_: Point) -> ComponentResult;
}
/// `MCSetMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetMovie(mc: MovieController, theMovie: Movie, movieWindow: WindowPtr, where_: Point) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) theMovie as usize as u32,
        a2 = in(reg) movieWindow as usize as u32,
        a3 = in(reg) where_ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

/// `MCGetMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetMovie(mc: MovieController) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x4267, 0x2F3C, 0x0002, 0x0005, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCIsPlayerEvent`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCIsPlayerEvent")] pub fn MCIsPlayerEvent(mc: MovieController, e: *const EventRecord) -> ComponentResult;
}
/// `MCIsPlayerEvent`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCIsPlayerEvent(mc: MovieController, e: *const EventRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0007, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) e as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCDoAction`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCDoAction")] pub fn MCDoAction(mc: MovieController, action: INTEGER, params: *mut c_void) -> ComponentResult;
}
/// `MCDoAction`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCDoAction(mc: MovieController, action: INTEGER, params: *mut c_void) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0009, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) action as u16,
        a2 = in(reg) params as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetControllerAttached`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetControllerAttached")] pub fn MCSetControllerAttached(mc: MovieController, attach: Boolean) -> ComponentResult;
}
/// `MCSetControllerAttached`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetControllerAttached(mc: MovieController, attach: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x000A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg_data) attach as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCIsControllerAttached`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCIsControllerAttached")] pub fn MCIsControllerAttached(mc: MovieController) -> ComponentResult;
}
/// `MCIsControllerAttached`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCIsControllerAttached(mc: MovieController) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x000B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetControllerPort`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetControllerPort")] pub fn MCSetControllerPort(mc: MovieController, gp: CGrafPtr) -> ComponentResult;
}
/// `MCSetControllerPort`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetControllerPort(mc: MovieController, gp: CGrafPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x000C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) gp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetControllerPort`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetControllerPort")] pub fn MCGetControllerPort(mc: MovieController) -> CGrafPtr;
}
/// `MCGetControllerPort`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetControllerPort(mc: MovieController) -> CGrafPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x000D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CGrafPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetVisible`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetVisible")] pub fn MCSetVisible(mc: MovieController, visible: Boolean) -> ComponentResult;
}
/// `MCSetVisible`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetVisible(mc: MovieController, visible: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x000E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg_data) visible as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetVisible`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetVisible")] pub fn MCGetVisible(mc: MovieController) -> ComponentResult;
}
/// `MCGetVisible`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetVisible(mc: MovieController) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x000F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetControllerBoundsRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetControllerBoundsRect")] pub fn MCGetControllerBoundsRect(mc: MovieController, bounds: *mut Rect) -> ComponentResult;
}
/// `MCGetControllerBoundsRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetControllerBoundsRect(mc: MovieController, bounds: *mut Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0010, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) bounds as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetControllerBoundsRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetControllerBoundsRect")] pub fn MCSetControllerBoundsRect(mc: MovieController, bounds: *const Rect) -> ComponentResult;
}
/// `MCSetControllerBoundsRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetControllerBoundsRect(mc: MovieController, bounds: *const Rect) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0011, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) bounds as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetControllerBoundsRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetControllerBoundsRgn")] pub fn MCGetControllerBoundsRgn(mc: MovieController) -> RgnHandle;
}
/// `MCGetControllerBoundsRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetControllerBoundsRgn(mc: MovieController) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0012, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetWindowRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetWindowRgn")] pub fn MCGetWindowRgn(mc: MovieController, w: WindowPtr) -> RgnHandle;
}
/// `MCGetWindowRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetWindowRgn(mc: MovieController, w: WindowPtr) -> RgnHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0013, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) w as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as RgnHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCMovieChanged`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCMovieChanged")] pub fn MCMovieChanged(mc: MovieController, theMovie: Movie) -> ComponentResult;
}
/// `MCMovieChanged`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCMovieChanged(mc: MovieController, theMovie: Movie) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0014, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetDuration`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetDuration")] pub fn MCSetDuration(mc: MovieController, duration: TimeValue) -> ComponentResult;
}
/// `MCSetDuration`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetDuration(mc: MovieController, duration: TimeValue) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0015, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) duration as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetCurrentTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetCurrentTime")] pub fn MCGetCurrentTime(mc: MovieController, scale: *mut TimeScale) -> TimeValue;
}
/// `MCGetCurrentTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetCurrentTime(mc: MovieController, scale: *mut TimeScale) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0016, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) scale as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCNewAttachedController`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCNewAttachedController")] pub fn MCNewAttachedController(mc: MovieController, theMovie: Movie, w: WindowPtr, where_: Point) -> ComponentResult;
}
/// `MCNewAttachedController`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCNewAttachedController(mc: MovieController, theMovie: Movie, w: WindowPtr, where_: Point) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0017, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) theMovie as usize as u32,
        a2 = in(reg) w as usize as u32,
        a3 = in(reg) where_ as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCDraw`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCDraw")] pub fn MCDraw(mc: MovieController, w: WindowPtr) -> ComponentResult;
}
/// `MCDraw`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCDraw(mc: MovieController, w: WindowPtr) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0018, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) w as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCActivate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCActivate")] pub fn MCActivate(mc: MovieController, w: WindowPtr, activate: Boolean) -> ComponentResult;
}
/// `MCActivate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCActivate(mc: MovieController, w: WindowPtr, activate: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0019, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) w as usize as u32,
        a2 = in(reg_data) activate as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCIdle`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCIdle")] pub fn MCIdle(mc: MovieController) -> ComponentResult;
}
/// `MCIdle`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCIdle(mc: MovieController) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x001A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCKey`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCKey")] pub fn MCKey(mc: MovieController, key: c_char, modifiers: i32) -> ComponentResult;
}
/// `MCKey`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCKey(mc: MovieController, key: c_char, modifiers: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x001B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg_data) key as u8,
        a2 = in(reg) modifiers as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCClick`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCClick")] pub fn MCClick(mc: MovieController, w: WindowPtr, where_: Point, when: i32, modifiers: i32) -> ComponentResult;
}
/// `MCClick`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCClick(mc: MovieController, w: WindowPtr, where_: Point, when: i32, modifiers: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x001C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) w as usize as u32,
        a2 = in(reg) where_ as u32,
        a3 = in(reg) when as u32,
        a4 = in(reg) modifiers as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCEnableEditing`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCEnableEditing")] pub fn MCEnableEditing(mc: MovieController, enabled: Boolean) -> ComponentResult;
}
/// `MCEnableEditing`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCEnableEditing(mc: MovieController, enabled: Boolean) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x2F3C, 0x0002, 0x001D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg_data) enabled as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCIsEditingEnabled`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCIsEditingEnabled")] pub fn MCIsEditingEnabled(mc: MovieController) -> i32;
}
/// `MCIsEditingEnabled`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCIsEditingEnabled(mc: MovieController) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x001E, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCCopy`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCCopy")] pub fn MCCopy(mc: MovieController) -> Movie;
}
/// `MCCopy`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCCopy(mc: MovieController) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x001F, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCCut`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCCut")] pub fn MCCut(mc: MovieController) -> Movie;
}
/// `MCCut`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCCut(mc: MovieController) -> Movie {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0020, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Movie
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCPaste`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCPaste")] pub fn MCPaste(mc: MovieController, srcMovie: Movie) -> ComponentResult;
}
/// `MCPaste`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCPaste(mc: MovieController, srcMovie: Movie) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0021, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) srcMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCClear`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCClear")] pub fn MCClear(mc: MovieController) -> ComponentResult;
}
/// `MCClear`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCClear(mc: MovieController) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0022, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCUndo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCUndo")] pub fn MCUndo(mc: MovieController) -> ComponentResult;
}
/// `MCUndo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCUndo(mc: MovieController) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0000, 0x0023, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCPositionController`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCPositionController")] pub fn MCPositionController(mc: MovieController, movieRect: *const Rect, controllerRect: *const Rect, someFlags: i32) -> ComponentResult;
}
/// `MCPositionController`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCPositionController(mc: MovieController, movieRect: *const Rect, controllerRect: *const Rect, someFlags: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000C, 0x0024, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) movieRect as usize as u32,
        a2 = in(reg) controllerRect as usize as u32,
        a3 = in(reg) someFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetControllerInfo`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetControllerInfo")] pub fn MCGetControllerInfo(mc: MovieController, someFlags: *mut i32) -> ComponentResult;
}
/// `MCGetControllerInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetControllerInfo(mc: MovieController, someFlags: *mut i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0025, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) someFlags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetClip`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetClip")] pub fn MCSetClip(mc: MovieController, theClip: RgnHandle, movieClip: RgnHandle) -> ComponentResult;
}
/// `MCSetClip`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetClip(mc: MovieController, theClip: RgnHandle, movieClip: RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0028, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        a2 = in(reg) movieClip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetClip`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetClip")] pub fn MCGetClip(mc: MovieController, theClip: *mut RgnHandle, movieClip: *mut RgnHandle) -> ComponentResult;
}
/// `MCGetClip`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetClip(mc: MovieController, theClip: *mut RgnHandle, movieClip: *mut RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x0029, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) theClip as usize as u32,
        a2 = in(reg) movieClip as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCDrawBadge`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCDrawBadge")] pub fn MCDrawBadge(mc: MovieController, movieRgn: RgnHandle, badgeRgn: *mut RgnHandle) -> ComponentResult;
}
/// `MCDrawBadge`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCDrawBadge(mc: MovieController, movieRgn: RgnHandle, badgeRgn: *mut RgnHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x002A, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) movieRgn as usize as u32,
        a2 = in(reg) badgeRgn as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetUpEditMenu`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetUpEditMenu")] pub fn MCSetUpEditMenu(mc: MovieController, modifiers: i32, mh: MenuHandle) -> ComponentResult;
}
/// `MCSetUpEditMenu`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetUpEditMenu(mc: MovieController, modifiers: i32, mh: MenuHandle) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x002B, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) modifiers as u32,
        a2 = in(reg) mh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetMenuString`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetMenuString")] pub fn MCGetMenuString(mc: MovieController, modifiers: i32, item: INTEGER, aString: *mut u8) -> ComponentResult;
}
/// `MCGetMenuString`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCGetMenuString(mc: MovieController, modifiers: i32, item: INTEGER, aString: *mut u8) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0x000A, 0x002C, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) modifiers as u32,
        a2 = in(reg) item as u16,
        a3 = in(reg) aString as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetActionFilterWithRefCon`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetActionFilterWithRefCon")] pub fn MCSetActionFilterWithRefCon(mc: MovieController, filter: MCActionFilterWithRefCon, refCon: i32) -> ComponentResult;
}
/// `MCSetActionFilterWithRefCon`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MCSetActionFilterWithRefCon(mc: MovieController, filter: MCActionFilterWithRefCon, refCon: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0008, 0x002D, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mc as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<MCActionFilterWithRefCon, u32>(filter),
        a2 = in(reg) refCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewTimeBase")] pub fn NewTimeBase() -> TimeBase;
}
/// `NewTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewTimeBase() -> TimeBase {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x303C, 0x00A5, 0xAAAA",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TimeBase
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeTimeBase")] pub fn DisposeTimeBase(tb: TimeBase);
}
/// `DisposeTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeTimeBase(tb: TimeBase) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00B6, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseTime")] pub fn GetTimeBaseTime(tb: TimeBase, s: TimeScale, tr: *mut TimeRecord) -> TimeValue;
}
/// `GetTimeBaseTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseTime(tb: TimeBase, s: TimeScale, tr: *mut TimeRecord) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00A6, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) s as u32,
        a2 = in(reg) tr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseTime")] pub fn SetTimeBaseTime(tb: TimeBase, tr: *const TimeRecord);
}
/// `SetTimeBaseTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseTime(tb: TimeBase, tr: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00A7, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) tr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseValue`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseValue")] pub fn SetTimeBaseValue(tb: TimeBase, t: TimeValue, s: TimeScale);
}
/// `SetTimeBaseValue`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseValue(tb: TimeBase, t: TimeValue, s: TimeScale) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00A8, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) t as u32,
        a2 = in(reg) s as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseRate")] pub fn GetTimeBaseRate(tb: TimeBase) -> Fixed;
}
/// `GetTimeBaseRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseRate(tb: TimeBase) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00A9, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseRate")] pub fn SetTimeBaseRate(tb: TimeBase, r: Fixed);
}
/// `SetTimeBaseRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseRate(tb: TimeBase, r: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00AA, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) r as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseStartTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseStartTime")] pub fn GetTimeBaseStartTime(tb: TimeBase, s: TimeScale, tr: *mut TimeRecord) -> TimeValue;
}
/// `GetTimeBaseStartTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseStartTime(tb: TimeBase, s: TimeScale, tr: *mut TimeRecord) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00AB, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) s as u32,
        a2 = in(reg) tr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseStartTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseStartTime")] pub fn SetTimeBaseStartTime(tb: TimeBase, tr: *const TimeRecord);
}
/// `SetTimeBaseStartTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseStartTime(tb: TimeBase, tr: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00AC, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) tr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseStopTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseStopTime")] pub fn GetTimeBaseStopTime(tb: TimeBase, s: TimeScale, tr: *mut TimeRecord) -> TimeValue;
}
/// `GetTimeBaseStopTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseStopTime(tb: TimeBase, s: TimeScale, tr: *mut TimeRecord) -> TimeValue {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00AD, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) s as u32,
        a2 = in(reg) tr as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as TimeValue
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseStopTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseStopTime")] pub fn SetTimeBaseStopTime(tb: TimeBase, tr: *const TimeRecord);
}
/// `SetTimeBaseStopTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseStopTime(tb: TimeBase, tr: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00AE, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) tr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseFlags")] pub fn GetTimeBaseFlags(tb: TimeBase) -> i32;
}
/// `GetTimeBaseFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseFlags(tb: TimeBase) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00B1, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseFlags`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseFlags")] pub fn SetTimeBaseFlags(tb: TimeBase, timeBaseFlags: i32);
}
/// `SetTimeBaseFlags`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseFlags(tb: TimeBase, timeBaseFlags: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00B2, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) timeBaseFlags as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseMasterTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseMasterTimeBase")] pub fn SetTimeBaseMasterTimeBase(slave: TimeBase, master: TimeBase, slaveZero: *const TimeRecord);
}
/// `SetTimeBaseMasterTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseMasterTimeBase(slave: TimeBase, master: TimeBase, slaveZero: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00B4, 0xAAAA",
        a0 = in(reg) slave as usize as u32,
        a1 = in(reg) master as usize as u32,
        a2 = in(reg) slaveZero as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseMasterTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseMasterTimeBase")] pub fn GetTimeBaseMasterTimeBase(tb: TimeBase) -> TimeBase;
}
/// `GetTimeBaseMasterTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseMasterTimeBase(tb: TimeBase) -> TimeBase {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00AF, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TimeBase
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseMasterClock`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseMasterClock")] pub fn SetTimeBaseMasterClock(slave: TimeBase, clockMeister: Component, slaveZero: *const TimeRecord);
}
/// `SetTimeBaseMasterClock`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseMasterClock(slave: TimeBase, clockMeister: Component, slaveZero: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00B3, 0xAAAA",
        a0 = in(reg) slave as usize as u32,
        a1 = in(reg) clockMeister as usize as u32,
        a2 = in(reg) slaveZero as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseMasterClock`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseMasterClock")] pub fn GetTimeBaseMasterClock(tb: TimeBase) -> ComponentInstance;
}
/// `GetTimeBaseMasterClock`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseMasterClock(tb: TimeBase) -> ComponentInstance {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00B0, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ComponentInstance
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertTime")] pub fn ConvertTime(inout: *mut TimeRecord, newBase: TimeBase);
}
/// `ConvertTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ConvertTime(inout: *mut TimeRecord, newBase: TimeBase) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00B5, 0xAAAA",
        a0 = in(reg) inout as usize as u32,
        a1 = in(reg) newBase as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConvertTimeScale`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertTimeScale")] pub fn ConvertTimeScale(inout: *mut TimeRecord, newScale: TimeScale);
}
/// `ConvertTimeScale`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ConvertTimeScale(inout: *mut TimeRecord, newScale: TimeScale) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00B7, 0xAAAA",
        a0 = in(reg) inout as usize as u32,
        a1 = in(reg) newScale as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddTime")] pub fn AddTime(dst: *mut TimeRecord, src: *const TimeRecord);
}
/// `AddTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddTime(dst: *mut TimeRecord, src: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x010C, 0xAAAA",
        a0 = in(reg) dst as usize as u32,
        a1 = in(reg) src as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SubtractTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SubtractTime")] pub fn SubtractTime(dst: *mut TimeRecord, src: *const TimeRecord);
}
/// `SubtractTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SubtractTime(dst: *mut TimeRecord, src: *const TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x010D, 0xAAAA",
        a0 = in(reg) dst as usize as u32,
        a1 = in(reg) src as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseStatus`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseStatus")] pub fn GetTimeBaseStatus(tb: TimeBase, unpinnedTime: *mut TimeRecord) -> i32;
}
/// `GetTimeBaseStatus`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseStatus(tb: TimeBase, unpinnedTime: *mut TimeRecord) -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x010B, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) unpinnedTime as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeBaseZero`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeBaseZero")] pub fn SetTimeBaseZero(tb: TimeBase, zero: *mut TimeRecord);
}
/// `SetTimeBaseZero`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeBaseZero(tb: TimeBase, zero: *mut TimeRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0128, 0xAAAA",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) zero as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeBaseEffectiveRate`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeBaseEffectiveRate")] pub fn GetTimeBaseEffectiveRate(tb: TimeBase) -> Fixed;
}
/// `GetTimeBaseEffectiveRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeBaseEffectiveRate(tb: TimeBase) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0124, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewCallBack")] pub fn NewCallBack(tb: TimeBase, cbType: INTEGER) -> QTCallBack;
}
/// `NewCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewCallBack(tb: TimeBase, cbType: INTEGER) -> QTCallBack {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x00EB, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        a1 = in(reg) cbType as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as QTCallBack
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeCallBack")] pub fn DisposeCallBack(cb: QTCallBack);
}
/// `DisposeCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeCallBack(cb: QTCallBack) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00EC, 0xAAAA",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetCallBackType`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCallBackType(cb: QTCallBack) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCallBackType")] fn GetCallBackType(cb: QTCallBack) -> u32; }
    let __r = GetCallBackType(cb);
    __r as INTEGER
}
/// `GetCallBackType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCallBackType(cb: QTCallBack) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00ED, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCallBackTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCallBackTimeBase")] pub fn GetCallBackTimeBase(cb: QTCallBack) -> TimeBase;
}
/// `GetCallBackTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCallBackTimeBase(cb: QTCallBack) -> TimeBase {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00EE, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TimeBase
}

/// `CallMeWhen`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CallMeWhen(cb: QTCallBack, callBackProc: QTCallBackProc, refcon: i32, param1: i32, param2: i32, param3: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallMeWhen")] fn CallMeWhen(cb: QTCallBack, callBackProc: QTCallBackProc, refcon: i32, param1: i32, param2: i32, param3: i32) -> u32; }
    let __r = CallMeWhen(cb, callBackProc, refcon, param1, param2, param3);
    __r as OSErr
}
/// `CallMeWhen`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CallMeWhen(cb: QTCallBack, callBackProc: QTCallBackProc, refcon: i32, param1: i32, param2: i32, param3: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x00B8, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cb as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<QTCallBackProc, u32>(callBackProc),
        a2 = in(reg) refcon as u32,
        a3 = in(reg) param1 as u32,
        a4 = in(reg) param2 as u32,
        a5 = in(reg) param3 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CancelCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CancelCallBack")] pub fn CancelCallBack(cb: QTCallBack);
}
/// `CancelCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CancelCallBack(cb: QTCallBack) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x00B9, 0xAAAA",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `AddCallBackToTimeBase`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddCallBackToTimeBase(cb: QTCallBack) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddCallBackToTimeBase")] fn AddCallBackToTimeBase(cb: QTCallBack) -> u32; }
    let __r = AddCallBackToTimeBase(cb);
    __r as OSErr
}
/// `AddCallBackToTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddCallBackToTimeBase(cb: QTCallBack) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0129, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveCallBackFromTimeBase`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveCallBackFromTimeBase(cb: QTCallBack) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveCallBackFromTimeBase")] fn RemoveCallBackFromTimeBase(cb: QTCallBack) -> u32; }
    let __r = RemoveCallBackFromTimeBase(cb);
    __r as OSErr
}
/// `RemoveCallBackFromTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveCallBackFromTimeBase(cb: QTCallBack) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x012A, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetFirstCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFirstCallBack")] pub fn GetFirstCallBack(tb: TimeBase) -> QTCallBack;
}
/// `GetFirstCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFirstCallBack(tb: TimeBase) -> QTCallBack {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x012B, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) tb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as QTCallBack
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNextCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextCallBack")] pub fn GetNextCallBack(cb: QTCallBack) -> QTCallBack;
}
/// `GetNextCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextCallBack(cb: QTCallBack) -> QTCallBack {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x012C, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as QTCallBack
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ExecuteCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExecuteCallBack")] pub fn ExecuteCallBack(cb: QTCallBack);
}
/// `ExecuteCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ExecuteCallBack(cb: QTCallBack) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x012D, 0xAAAA",
        a0 = in(reg) cb as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockGetTime`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockGetTime")] pub fn ClockGetTime(aClock: ComponentInstance, out: *mut TimeRecord) -> ComponentResult;
}
/// `ClockGetTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockGetTime(aClock: ComponentInstance, out: *mut TimeRecord) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0001, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockNewCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockNewCallBack")] pub fn ClockNewCallBack(aClock: ComponentInstance, tb: TimeBase, callBackType: INTEGER) -> QTCallBack;
}
/// `ClockNewCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockNewCallBack(aClock: ComponentInstance, tb: TimeBase, callBackType: INTEGER) -> QTCallBack {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x2F3C, 0x0006, 0x0002, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) tb as usize as u32,
        a2 = in(reg) callBackType as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as QTCallBack
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockDisposeCallBack`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockDisposeCallBack")] pub fn ClockDisposeCallBack(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult;
}
/// `ClockDisposeCallBack`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockDisposeCallBack(aClock: ComponentInstance, cb: QTCallBack) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x0004, 0x0003, 0x7000, 0xA82A",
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
    /// `ClockCallMeWhen`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockCallMeWhen")] pub fn ClockCallMeWhen(aClock: ComponentInstance, cb: QTCallBack, param1: i32, param2: i32, param3: i32) -> ComponentResult;
}
/// `ClockCallMeWhen`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClockCallMeWhen(aClock: ComponentInstance, cb: QTCallBack, param1: i32, param2: i32, param3: i32) -> ComponentResult {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x0010, 0x0004, 0x7000, 0xA82A",
        "move.l (%sp)+, %d0",
        a0 = in(reg) aClock as usize as u32,
        a1 = in(reg) cb as usize as u32,
        a2 = in(reg) param1 as u32,
        a3 = in(reg) param2 as u32,
        a4 = in(reg) param3 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as ComponentResult
}
