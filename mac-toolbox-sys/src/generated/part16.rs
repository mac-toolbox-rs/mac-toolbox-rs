/// `PBHMoveRenameSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHMoveRenameSync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHMoveRenameSync")] fn PBHMoveRenameSync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHMoveRenameSync(pb);
    __r as OSErr
}
/// `PBHMoveRenameSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHMoveRenameSync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7037, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHMoveRenameAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHMoveRenameAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHMoveRenameAsync")] fn PBHMoveRenameAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHMoveRenameAsync(pb);
    __r as OSErr
}
/// `PBHMoveRenameAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHMoveRenameAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7037, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenDenySync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenDenySync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenDenySync")] fn PBHOpenDenySync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenDenySync(pb);
    __r as OSErr
}
/// `PBHOpenDenySync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenDenySync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7038, 0xA260",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenDenyAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenDenyAsync(pb: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenDenyAsync")] fn PBHOpenDenyAsync(pb: HParmBlkPtr) -> u32; }
    let __r = PBHOpenDenyAsync(pb);
    __r as OSErr
}
/// `PBHOpenDenyAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenDenyAsync(pb: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7038, 0xA660",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `FSMakeFSSpec`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSMakeFSSpec(vRefNum: i16, dir_id: i32, file_name: ConstStringPtr, spec: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSMakeFSSpec")] fn FSMakeFSSpec(vRefNum: i16, dir_id: i32, file_name: ConstStringPtr, spec: FSSpecPtr) -> u32; }
    let __r = FSMakeFSSpec(vRefNum, dir_id, file_name, spec);
    __r as OSErr
}
/// `FSMakeFSSpec`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSMakeFSSpec(vRefNum: i16, dir_id: i32, file_name: ConstStringPtr, spec: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7001, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) dir_id as u32,
        a2 = in(reg) file_name as usize as u32,
        a3 = in(reg) spec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpExchangeFiles`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpExchangeFiles(src: FSSpecPtr, dst: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpExchangeFiles")] fn FSpExchangeFiles(src: FSSpecPtr, dst: FSSpecPtr) -> u32; }
    let __r = FSpExchangeFiles(src, dst);
    __r as OSErr
}
/// `FSpExchangeFiles`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpExchangeFiles(src: FSSpecPtr, dst: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700F, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) src as usize as u32,
        a1 = in(reg) dst as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpOpenDF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpOpenDF(spec: FSSpecPtr, perms: SignedByte, refNum_out: *mut i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpOpenDF")] fn FSpOpenDF(spec: FSSpecPtr, perms: SignedByte, refNum_out: *mut i16) -> u32; }
    let __r = FSpOpenDF(spec, perms, refNum_out);
    __r as OSErr
}
/// `FSpOpenDF`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpOpenDF(spec: FSSpecPtr, perms: SignedByte, refNum_out: *mut i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7002, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg_data) perms as u8,
        a2 = in(reg) refNum_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpOpenRF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpOpenRF(spec: FSSpecPtr, perms: SignedByte, refNum_out: *mut i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpOpenRF")] fn FSpOpenRF(spec: FSSpecPtr, perms: SignedByte, refNum_out: *mut i16) -> u32; }
    let __r = FSpOpenRF(spec, perms, refNum_out);
    __r as OSErr
}
/// `FSpOpenRF`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpOpenRF(spec: FSSpecPtr, perms: SignedByte, refNum_out: *mut i16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7003, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg_data) perms as u8,
        a2 = in(reg) refNum_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpCreate`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpCreate(spec: FSSpecPtr, creator: OSType, file_type: OSType, script: ScriptCode) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpCreate")] fn FSpCreate(spec: FSSpecPtr, creator: OSType, file_type: OSType, script: ScriptCode) -> u32; }
    let __r = FSpCreate(spec, creator, file_type, script);
    __r as OSErr
}
/// `FSpCreate`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpCreate(spec: FSSpecPtr, creator: OSType, file_type: OSType, script: ScriptCode) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x7004, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg) creator as u32,
        a2 = in(reg) file_type as u32,
        a3 = in(reg) script as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpDirCreate`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpDirCreate(spec: FSSpecPtr, script: ScriptCode, created_dir_id: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpDirCreate")] fn FSpDirCreate(spec: FSSpecPtr, script: ScriptCode, created_dir_id: *mut i32) -> u32; }
    let __r = FSpDirCreate(spec, script, created_dir_id);
    __r as OSErr
}
/// `FSpDirCreate`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpDirCreate(spec: FSSpecPtr, script: ScriptCode, created_dir_id: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7005, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg) script as u16,
        a2 = in(reg) created_dir_id as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpDelete`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpDelete(spec: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpDelete")] fn FSpDelete(spec: FSSpecPtr) -> u32; }
    let __r = FSpDelete(spec);
    __r as OSErr
}
/// `FSpDelete`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpDelete(spec: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7006, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpGetFInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpGetFInfo(spec: FSSpecPtr, fndr_info: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpGetFInfo")] fn FSpGetFInfo(spec: FSSpecPtr, fndr_info: *mut FInfo) -> u32; }
    let __r = FSpGetFInfo(spec, fndr_info);
    __r as OSErr
}
/// `FSpGetFInfo`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpGetFInfo(spec: FSSpecPtr, fndr_info: *mut FInfo) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7007, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg) fndr_info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpSetFInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpSetFInfo(spec: FSSpecPtr, fndr_info: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpSetFInfo")] fn FSpSetFInfo(spec: FSSpecPtr, fndr_info: *mut FInfo) -> u32; }
    let __r = FSpSetFInfo(spec, fndr_info);
    __r as OSErr
}
/// `FSpSetFInfo`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpSetFInfo(spec: FSSpecPtr, fndr_info: *mut FInfo) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7008, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg) fndr_info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpSetFLock`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpSetFLock(spec: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpSetFLock")] fn FSpSetFLock(spec: FSSpecPtr) -> u32; }
    let __r = FSpSetFLock(spec);
    __r as OSErr
}
/// `FSpSetFLock`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpSetFLock(spec: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7009, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpRstFLock`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpRstFLock(spec: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpRstFLock")] fn FSpRstFLock(spec: FSSpecPtr) -> u32; }
    let __r = FSpRstFLock(spec);
    __r as OSErr
}
/// `FSpRstFLock`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpRstFLock(spec: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700A, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpRename`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpRename(spec: FSSpecPtr, new_name: ConstStringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpRename")] fn FSpRename(spec: FSSpecPtr, new_name: ConstStringPtr) -> u32; }
    let __r = FSpRename(spec, new_name);
    __r as OSErr
}
/// `FSpRename`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpRename(spec: FSSpecPtr, new_name: ConstStringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700B, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg) new_name as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSpCatMove`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpCatMove(src: FSSpecPtr, dst: FSSpecPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpCatMove")] fn FSpCatMove(src: FSSpecPtr, dst: FSSpecPtr) -> u32; }
    let __r = FSpCatMove(src, dst);
    __r as OSErr
}
/// `FSpCatMove`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpCatMove(src: FSSpecPtr, dst: FSSpecPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700C, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) src as usize as u32,
        a1 = in(reg) dst as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FSpCreateResFile`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpCreateResFile")] pub fn FSpCreateResFile(spec: FSSpecPtr, creator: OSType, file_type: OSType, script: ScriptCode);
}
/// `FSpCreateResFile`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpCreateResFile(spec: FSSpecPtr, creator: OSType, file_type: OSType, script: ScriptCode) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x700E, 0xAA52",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg) creator as u32,
        a2 = in(reg) file_type as u32,
        a3 = in(reg) script as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FSpOpenResFile`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpOpenResFile(spec: FSSpecPtr, perms: SignedByte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpOpenResFile")] fn FSpOpenResFile(spec: FSSpecPtr, perms: SignedByte) -> u32; }
    let __r = FSpOpenResFile(spec, perms);
    __r as INTEGER
}
/// `FSpOpenResFile`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSpOpenResFile(spec: FSSpecPtr, perms: SignedByte) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x700D, 0xAA52",
        "move.w (%sp)+, %d0",
        a0 = in(reg) spec as usize as u32,
        a1 = in(reg_data) perms as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

/// `HOpenResFile` (trap `0xA81A`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HOpenResFile(vref: INTEGER, dirid: LONGINT, file_name: ConstStringPtr, perm: SignedByte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HOpenResFile")] fn HOpenResFile(vref: INTEGER, dirid: LONGINT, file_name: ConstStringPtr, perm: SignedByte) -> u32; }
    let __r = HOpenResFile(vref, dirid, file_name, perm);
    __r as INTEGER
}
/// `HOpenResFile` (trap `0xA81A`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HOpenResFile(vref: INTEGER, dirid: LONGINT, file_name: ConstStringPtr, perm: SignedByte) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.b {a3}, -(%sp)",
        ".short 0xA81A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vref as u16,
        a1 = in(reg) dirid as u32,
        a2 = in(reg) file_name as usize as u32,
        a3 = in(reg_data) perm as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HCreateResFile` (trap `0xA81B`), from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HCreateResFile")] pub fn HCreateResFile(vrefnum: INTEGER, parid: LONGINT, name: ConstStringPtr);
}
/// `HCreateResFile` (trap `0xA81B`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HCreateResFile(vrefnum: INTEGER, parid: LONGINT, name: ConstStringPtr) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA81B",
        a0 = in(reg) vrefnum as u16,
        a1 = in(reg) parid as u32,
        a2 = in(reg) name as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `HCreate`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HCreate(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, creator: OSType, type_: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HCreate")] fn HCreate(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, creator: OSType, type_: OSType) -> u32; }
    let __r = HCreate(vref, dirid, name, creator, type_);
    __r as OSErr
}
/// `HCreate`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HCreate(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, creator: OSType, type_: OSType) -> OSErr {
    extern "C" { fn __mtb_HCreate(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_HCreate(vref as i32 as u32, dirid as u32, name as usize as u32, creator as u32, type_ as u32);
    (__r as u16) as OSErr
}

/// `HOpenRF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HOpenRF(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HOpenRF")] fn HOpenRF(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> u32; }
    let __r = HOpenRF(vref, dirid, name, perm, refp);
    __r as OSErr
}
/// `HOpenRF`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HOpenRF(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_HOpenRF(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_HOpenRF(vref as i32 as u32, dirid as u32, name as usize as u32, perm as i32 as u32, refp as usize as u32);
    (__r as u16) as OSErr
}

/// `HOpen`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HOpen(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HOpen")] fn HOpen(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> u32; }
    let __r = HOpen(vref, dirid, name, perm, refp);
    __r as OSErr
}
/// `HOpen`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HOpen(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_HOpen(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_HOpen(vref as i32 as u32, dirid as u32, name as usize as u32, perm as i32 as u32, refp as usize as u32);
    (__r as u16) as OSErr
}

/// `HOpenDF`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HOpenDF(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HOpenDF")] fn HOpenDF(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> u32; }
    let __r = HOpenDF(vref, dirid, name, perm, refp);
    __r as OSErr
}
/// `HOpenDF`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HOpenDF(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr, perm: SignedByte, refp: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_HOpenDF(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_HOpenDF(vref as i32 as u32, dirid as u32, name as usize as u32, perm as i32 as u32, refp as usize as u32);
    (__r as u16) as OSErr
}

/// `HRename`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HRename(vref: INTEGER, dirid: LONGINT, src: ConstStringPtr, dst: ConstStringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRename")] fn HRename(vref: INTEGER, dirid: LONGINT, src: ConstStringPtr, dst: ConstStringPtr) -> u32; }
    let __r = HRename(vref, dirid, src, dst);
    __r as OSErr
}
/// `HRename`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HRename(vref: INTEGER, dirid: LONGINT, src: ConstStringPtr, dst: ConstStringPtr) -> OSErr {
    extern "C" { fn __mtb_HRename(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_HRename(vref as i32 as u32, dirid as u32, src as usize as u32, dst as usize as u32);
    (__r as u16) as OSErr
}

/// `HDelete`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HDelete(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HDelete")] fn HDelete(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr) -> u32; }
    let __r = HDelete(vref, dirid, name);
    __r as OSErr
}
/// `HDelete`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HDelete(vref: INTEGER, dirid: LONGINT, name: ConstStringPtr) -> OSErr {
    extern "C" { fn __mtb_HDelete(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_HDelete(vref as i32 as u32, dirid as u32, name as usize as u32);
    (__r as u16) as OSErr
}

/// `GetWDInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetWDInfo(wd: INTEGER, vrefp: *mut INTEGER, dirp: *mut LONGINT, procp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWDInfo")] fn GetWDInfo(wd: INTEGER, vrefp: *mut INTEGER, dirp: *mut LONGINT, procp: *mut LONGINT) -> u32; }
    let __r = GetWDInfo(wd, vrefp, dirp, procp);
    __r as OSErr
}
/// `GetWDInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetWDInfo(wd: INTEGER, vrefp: *mut INTEGER, dirp: *mut LONGINT, procp: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_GetWDInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_GetWDInfo(wd as i32 as u32, vrefp as usize as u32, dirp as usize as u32, procp as usize as u32);
    (__r as u16) as OSErr
}

/// `PBCloseImmed` (trap `0xA201`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseImmed")] fn PBCloseImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBCloseImmed(paramBlock);
    __r as OSErr
}
/// `PBCloseImmed` (trap `0xA201`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA201",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBControlImmed` (trap `0xA204`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBControlImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBControlImmed")] fn PBControlImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBControlImmed(paramBlock);
    __r as OSErr
}
/// `PBControlImmed` (trap `0xA204`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBControlImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA204",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBKillIOImmed` (trap `0xA206`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBKillIOImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBKillIOImmed")] fn PBKillIOImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBKillIOImmed(paramBlock);
    __r as OSErr
}
/// `PBKillIOImmed` (trap `0xA206`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBKillIOImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA206",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBOpenImmed` (trap `0xA200`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenImmed")] fn PBOpenImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBOpenImmed(paramBlock);
    __r as OSErr
}
/// `PBOpenImmed` (trap `0xA200`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA200",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBReadImmed` (trap `0xA202`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBReadImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBReadImmed")] fn PBReadImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBReadImmed(paramBlock);
    __r as OSErr
}
/// `PBReadImmed` (trap `0xA202`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBReadImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA202",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBStatusImmed` (trap `0xA205`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBStatusImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBStatusImmed")] fn PBStatusImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBStatusImmed(paramBlock);
    __r as OSErr
}
/// `PBStatusImmed` (trap `0xA205`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBStatusImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA205",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBWriteImmed` (trap `0xA203`), from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBWriteImmed(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBWriteImmed")] fn PBWriteImmed(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBWriteImmed(paramBlock);
    __r as OSErr
}
/// `PBWriteImmed` (trap `0xA203`), from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBWriteImmed(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA203",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBMakeFSSpecSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBMakeFSSpecSync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMakeFSSpecSync")] fn PBMakeFSSpecSync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBMakeFSSpecSync(paramBlock);
    __r as OSErr
}
/// `PBMakeFSSpecSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMakeFSSpecSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701B, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBMakeFSSpecAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBMakeFSSpecAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMakeFSSpecAsync")] fn PBMakeFSSpecAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBMakeFSSpecAsync(paramBlock);
    __r as OSErr
}
/// `PBMakeFSSpecAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMakeFSSpecAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701B, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBShareSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBShareSync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBShareSync")] fn PBShareSync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBShareSync(paramBlock);
    __r as OSErr
}
/// `PBShareSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBShareSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7042, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBShareAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBShareAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBShareAsync")] fn PBShareAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBShareAsync(paramBlock);
    __r as OSErr
}
/// `PBShareAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBShareAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7042, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBUnshareSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBUnshareSync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBUnshareSync")] fn PBUnshareSync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBUnshareSync(paramBlock);
    __r as OSErr
}
/// `PBUnshareSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBUnshareSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7043, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBUnshareAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBUnshareAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBUnshareAsync")] fn PBUnshareAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBUnshareAsync(paramBlock);
    __r as OSErr
}
/// `PBUnshareAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBUnshareAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7043, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetUGEntrySync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetUGEntrySync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetUGEntrySync")] fn PBGetUGEntrySync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBGetUGEntrySync(paramBlock);
    __r as OSErr
}
/// `PBGetUGEntrySync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetUGEntrySync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7044, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetUGEntryAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetUGEntryAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetUGEntryAsync")] fn PBGetUGEntryAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBGetUGEntryAsync(paramBlock);
    __r as OSErr
}
/// `PBGetUGEntryAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetUGEntryAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7044, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetForeignPrivsSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetForeignPrivsSync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForeignPrivsSync")] fn PBGetForeignPrivsSync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBGetForeignPrivsSync(paramBlock);
    __r as OSErr
}
/// `PBGetForeignPrivsSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForeignPrivsSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7060, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetForeignPrivsAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetForeignPrivsAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForeignPrivsAsync")] fn PBGetForeignPrivsAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBGetForeignPrivsAsync(paramBlock);
    __r as OSErr
}
/// `PBGetForeignPrivsAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForeignPrivsAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7060, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetForeignPrivsSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetForeignPrivsSync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetForeignPrivsSync")] fn PBSetForeignPrivsSync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBSetForeignPrivsSync(paramBlock);
    __r as OSErr
}
/// `PBSetForeignPrivsSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetForeignPrivsSync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7061, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBSetForeignPrivsAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetForeignPrivsAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetForeignPrivsAsync")] fn PBSetForeignPrivsAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBSetForeignPrivsAsync(paramBlock);
    __r as OSErr
}
/// `PBSetForeignPrivsAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetForeignPrivsAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7061, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenRFDenySync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenRFDenySync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenRFDenySync")] fn PBHOpenRFDenySync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBHOpenRFDenySync(paramBlock);
    __r as OSErr
}
/// `PBHOpenRFDenySync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenRFDenySync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7039, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBHOpenRFDenyAsync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBHOpenRFDenyAsync(paramBlock: HParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBHOpenRFDenyAsync")] fn PBHOpenRFDenyAsync(paramBlock: HParmBlkPtr) -> u32; }
    let __r = PBHOpenRFDenyAsync(paramBlock);
    __r as OSErr
}
/// `PBHOpenRFDenyAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBHOpenRFDenyAsync(paramBlock: HParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7039, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetVolMountInfoSize`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVolMountInfoSize(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVolMountInfoSize")] fn PBGetVolMountInfoSize(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBGetVolMountInfoSize(paramBlock);
    __r as OSErr
}
/// `PBGetVolMountInfoSize`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVolMountInfoSize(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x703F, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBGetVolMountInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetVolMountInfo(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetVolMountInfo")] fn PBGetVolMountInfo(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBGetVolMountInfo(paramBlock);
    __r as OSErr
}
/// `PBGetVolMountInfo`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetVolMountInfo(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7040, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PBVolumeMount`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBVolumeMount(paramBlock: ParmBlkPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBVolumeMount")] fn PBVolumeMount(paramBlock: ParmBlkPtr) -> u32; }
    let __r = PBVolumeMount(paramBlock);
    __r as OSErr
}
/// `PBVolumeMount`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBVolumeMount(paramBlock: ParmBlkPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7041, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `HGetVol`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HGetVol(volName: StringPtr, vRefNum: *mut INTEGER, dirID: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HGetVol")] fn HGetVol(volName: StringPtr, vRefNum: *mut INTEGER, dirID: *mut i32) -> u32; }
    let __r = HGetVol(volName, vRefNum, dirID);
    __r as OSErr
}
/// `HGetVol`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HGetVol(volName: StringPtr, vRefNum: *mut INTEGER, dirID: *mut i32) -> OSErr {
    extern "C" { fn __mtb_HGetVol(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_HGetVol(volName as usize as u32, vRefNum as usize as u32, dirID as usize as u32);
    (__r as u16) as OSErr
}

/// `HSetVol`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HSetVol(volName: ConstStr63Param, vRefNum: INTEGER, dirID: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSetVol")] fn HSetVol(volName: ConstStr63Param, vRefNum: INTEGER, dirID: i32) -> u32; }
    let __r = HSetVol(volName, vRefNum, dirID);
    __r as OSErr
}
/// `HSetVol`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HSetVol(volName: ConstStr63Param, vRefNum: INTEGER, dirID: i32) -> OSErr {
    extern "C" { fn __mtb_HSetVol(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_HSetVol(volName as usize as u32, vRefNum as i32 as u32, dirID as u32);
    (__r as u16) as OSErr
}

/// `DirCreate`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DirCreate(vRefNum: INTEGER, parentDirID: i32, directoryName: ConstStr255Param, createdDirID: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DirCreate")] fn DirCreate(vRefNum: INTEGER, parentDirID: i32, directoryName: ConstStr255Param, createdDirID: *mut i32) -> u32; }
    let __r = DirCreate(vRefNum, parentDirID, directoryName, createdDirID);
    __r as OSErr
}
/// `DirCreate`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DirCreate(vRefNum: INTEGER, parentDirID: i32, directoryName: ConstStr255Param, createdDirID: *mut i32) -> OSErr {
    extern "C" { fn __mtb_DirCreate(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_DirCreate(vRefNum as i32 as u32, parentDirID as u32, directoryName as usize as u32, createdDirID as usize as u32);
    (__r as u16) as OSErr
}

/// `HSetFInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HSetFInfo(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param, fndrInfo: *const FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSetFInfo")] fn HSetFInfo(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param, fndrInfo: *const FInfo) -> u32; }
    let __r = HSetFInfo(vRefNum, dirID, fileName, fndrInfo);
    __r as OSErr
}
/// `HSetFInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HSetFInfo(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param, fndrInfo: *const FInfo) -> OSErr {
    extern "C" { fn __mtb_HSetFInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_HSetFInfo(vRefNum as i32 as u32, dirID as u32, fileName as usize as u32, fndrInfo as usize as u32);
    (__r as u16) as OSErr
}

/// `HSetFLock`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HSetFLock(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HSetFLock")] fn HSetFLock(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param) -> u32; }
    let __r = HSetFLock(vRefNum, dirID, fileName);
    __r as OSErr
}
/// `HSetFLock`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HSetFLock(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param) -> OSErr {
    extern "C" { fn __mtb_HSetFLock(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_HSetFLock(vRefNum as i32 as u32, dirID as u32, fileName as usize as u32);
    (__r as u16) as OSErr
}

/// `HRstFLock`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HRstFLock(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HRstFLock")] fn HRstFLock(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param) -> u32; }
    let __r = HRstFLock(vRefNum, dirID, fileName);
    __r as OSErr
}
/// `HRstFLock`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn HRstFLock(vRefNum: INTEGER, dirID: i32, fileName: ConstStr255Param) -> OSErr {
    extern "C" { fn __mtb_HRstFLock(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_HRstFLock(vRefNum as i32 as u32, dirID as u32, fileName as usize as u32);
    (__r as u16) as OSErr
}

/// `CatMove`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CatMove(vRefNum: INTEGER, dirID: i32, oldName: ConstStr255Param, newDirID: i32, newName: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CatMove")] fn CatMove(vRefNum: INTEGER, dirID: i32, oldName: ConstStr255Param, newDirID: i32, newName: ConstStr255Param) -> u32; }
    let __r = CatMove(vRefNum, dirID, oldName, newDirID, newName);
    __r as OSErr
}
/// `CatMove`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CatMove(vRefNum: INTEGER, dirID: i32, oldName: ConstStr255Param, newDirID: i32, newName: ConstStr255Param) -> OSErr {
    extern "C" { fn __mtb_CatMove(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_CatMove(vRefNum as i32 as u32, dirID as u32, oldName as usize as u32, newDirID as u32, newName as usize as u32);
    (__r as u16) as OSErr
}

/// `OpenWD`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenWD(vRefNum: INTEGER, dirID: i32, procID: i32, wdRefNum: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenWD")] fn OpenWD(vRefNum: INTEGER, dirID: i32, procID: i32, wdRefNum: *mut INTEGER) -> u32; }
    let __r = OpenWD(vRefNum, dirID, procID, wdRefNum);
    __r as OSErr
}
/// `OpenWD`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn OpenWD(vRefNum: INTEGER, dirID: i32, procID: i32, wdRefNum: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_OpenWD(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_OpenWD(vRefNum as i32 as u32, dirID as u32, procID as u32, wdRefNum as usize as u32);
    (__r as u16) as OSErr
}

/// `CloseWD`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseWD(wdRefNum: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseWD")] fn CloseWD(wdRefNum: INTEGER) -> u32; }
    let __r = CloseWD(wdRefNum);
    __r as OSErr
}
/// `CloseWD`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CloseWD(wdRefNum: INTEGER) -> OSErr {
    extern "C" { fn __mtb_CloseWD(_a0: u32) -> u32; }
    let __r = __mtb_CloseWD(wdRefNum as i32 as u32);
    (__r as u16) as OSErr
}

/// `FSpMakeFSRef`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSpMakeFSRef(source: *const FSSpec, newRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSpMakeFSRef")] fn FSpMakeFSRef(source: *const FSSpec, newRef: *mut FSRef) -> u32; }
    let __r = FSpMakeFSRef(source, newRef);
    __r as OSErr
}
/// `FSpMakeFSRef`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSpMakeFSRef(source: *const FSSpec, newRef: *mut FSRef) -> OSErr {
    extern "C" { fn __mtb_FSpMakeFSRef(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FSpMakeFSRef(source as usize as u32, newRef as usize as u32);
    (__r as u16) as OSErr
}

/// `FSMakeFSRefUnicode`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSMakeFSRefUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, textEncodingHint: TextEncoding, newRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSMakeFSRefUnicode")] fn FSMakeFSRefUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, textEncodingHint: TextEncoding, newRef: *mut FSRef) -> u32; }
    let __r = FSMakeFSRefUnicode(parentRef, nameLength, name, textEncodingHint, newRef);
    __r as OSErr
}
/// `FSMakeFSRefUnicode`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSMakeFSRefUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, textEncodingHint: TextEncoding, newRef: *mut FSRef) -> OSErr {
    extern "C" { fn __mtb_FSMakeFSRefUnicode(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_FSMakeFSRefUnicode(parentRef as usize as u32, nameLength as u32, name as usize as u32, textEncodingHint as u32, newRef as usize as u32);
    (__r as u16) as OSErr
}

/// `FSCompareFSRefs`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCompareFSRefs(ref1: *const FSRef, ref2: *const FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCompareFSRefs")] fn FSCompareFSRefs(ref1: *const FSRef, ref2: *const FSRef) -> u32; }
    let __r = FSCompareFSRefs(ref1, ref2);
    __r as OSErr
}
/// `FSCompareFSRefs`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCompareFSRefs(ref1: *const FSRef, ref2: *const FSRef) -> OSErr {
    extern "C" { fn __mtb_FSCompareFSRefs(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FSCompareFSRefs(ref1 as usize as u32, ref2 as usize as u32);
    (__r as u16) as OSErr
}

/// `FSCreateFileUnicode`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCreateFileUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCreateFileUnicode")] fn FSCreateFileUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec) -> u32; }
    let __r = FSCreateFileUnicode(parentRef, nameLength, name, whichInfo, catalogInfo, newRef, newSpec);
    __r as OSErr
}
/// `FSCreateFileUnicode`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCreateFileUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec) -> OSErr {
    extern "C" { fn __mtb_FSCreateFileUnicode(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32) -> u32; }
    let __r = __mtb_FSCreateFileUnicode(parentRef as usize as u32, nameLength as u32, name as usize as u32, whichInfo as u32, catalogInfo as usize as u32, newRef as usize as u32, newSpec as usize as u32);
    (__r as u16) as OSErr
}

/// `FSCreateDirectoryUnicode`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCreateDirectoryUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec, newDirID: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCreateDirectoryUnicode")] fn FSCreateDirectoryUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec, newDirID: *mut UInt32) -> u32; }
    let __r = FSCreateDirectoryUnicode(parentRef, nameLength, name, whichInfo, catalogInfo, newRef, newSpec, newDirID);
    __r as OSErr
}
/// `FSCreateDirectoryUnicode`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCreateDirectoryUnicode(parentRef: *const FSRef, nameLength: UniCharCount, name: *const UniChar, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo, newRef: *mut FSRef, newSpec: *mut FSSpec, newDirID: *mut UInt32) -> OSErr {
    extern "C" { fn __mtb_FSCreateDirectoryUnicode(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32) -> u32; }
    let __r = __mtb_FSCreateDirectoryUnicode(parentRef as usize as u32, nameLength as u32, name as usize as u32, whichInfo as u32, catalogInfo as usize as u32, newRef as usize as u32, newSpec as usize as u32, newDirID as usize as u32);
    (__r as u16) as OSErr
}

/// `FSDeleteObject`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSDeleteObject(ref_: *const FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSDeleteObject")] fn FSDeleteObject(ref_: *const FSRef) -> u32; }
    let __r = FSDeleteObject(ref_);
    __r as OSErr
}
/// `FSDeleteObject`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSDeleteObject(ref_: *const FSRef) -> OSErr {
    extern "C" { fn __mtb_FSDeleteObject(_a0: u32) -> u32; }
    let __r = __mtb_FSDeleteObject(ref_ as usize as u32);
    (__r as u16) as OSErr
}

/// `FSMoveObject`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSMoveObject(ref_: *const FSRef, destDirectory: *const FSRef, newRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSMoveObject")] fn FSMoveObject(ref_: *const FSRef, destDirectory: *const FSRef, newRef: *mut FSRef) -> u32; }
    let __r = FSMoveObject(ref_, destDirectory, newRef);
    __r as OSErr
}
/// `FSMoveObject`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSMoveObject(ref_: *const FSRef, destDirectory: *const FSRef, newRef: *mut FSRef) -> OSErr {
    extern "C" { fn __mtb_FSMoveObject(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSMoveObject(ref_ as usize as u32, destDirectory as usize as u32, newRef as usize as u32);
    (__r as u16) as OSErr
}

/// `FSExchangeObjects`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSExchangeObjects(ref_: *const FSRef, destRef: *const FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSExchangeObjects")] fn FSExchangeObjects(ref_: *const FSRef, destRef: *const FSRef) -> u32; }
    let __r = FSExchangeObjects(ref_, destRef);
    __r as OSErr
}
/// `FSExchangeObjects`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSExchangeObjects(ref_: *const FSRef, destRef: *const FSRef) -> OSErr {
    extern "C" { fn __mtb_FSExchangeObjects(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FSExchangeObjects(ref_ as usize as u32, destRef as usize as u32);
    (__r as u16) as OSErr
}

/// `FSRenameUnicode`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSRenameUnicode(ref_: *const FSRef, nameLength: UniCharCount, name: *const UniChar, textEncodingHint: TextEncoding, newRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSRenameUnicode")] fn FSRenameUnicode(ref_: *const FSRef, nameLength: UniCharCount, name: *const UniChar, textEncodingHint: TextEncoding, newRef: *mut FSRef) -> u32; }
    let __r = FSRenameUnicode(ref_, nameLength, name, textEncodingHint, newRef);
    __r as OSErr
}
/// `FSRenameUnicode`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSRenameUnicode(ref_: *const FSRef, nameLength: UniCharCount, name: *const UniChar, textEncodingHint: TextEncoding, newRef: *mut FSRef) -> OSErr {
    extern "C" { fn __mtb_FSRenameUnicode(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_FSRenameUnicode(ref_ as usize as u32, nameLength as u32, name as usize as u32, textEncodingHint as u32, newRef as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetCatalogInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetCatalogInfo(ref_: *const FSRef, whichInfo: FSCatalogInfoBitmap, catalogInfo: *mut FSCatalogInfo, outName: *mut HFSUniStr255, fsSpec: *mut FSSpec, parentRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetCatalogInfo")] fn FSGetCatalogInfo(ref_: *const FSRef, whichInfo: FSCatalogInfoBitmap, catalogInfo: *mut FSCatalogInfo, outName: *mut HFSUniStr255, fsSpec: *mut FSSpec, parentRef: *mut FSRef) -> u32; }
    let __r = FSGetCatalogInfo(ref_, whichInfo, catalogInfo, outName, fsSpec, parentRef);
    __r as OSErr
}
/// `FSGetCatalogInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetCatalogInfo(ref_: *const FSRef, whichInfo: FSCatalogInfoBitmap, catalogInfo: *mut FSCatalogInfo, outName: *mut HFSUniStr255, fsSpec: *mut FSSpec, parentRef: *mut FSRef) -> OSErr {
    extern "C" { fn __mtb_FSGetCatalogInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_FSGetCatalogInfo(ref_ as usize as u32, whichInfo as u32, catalogInfo as usize as u32, outName as usize as u32, fsSpec as usize as u32, parentRef as usize as u32);
    (__r as u16) as OSErr
}

/// `FSSetCatalogInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSSetCatalogInfo(ref_: *const FSRef, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSSetCatalogInfo")] fn FSSetCatalogInfo(ref_: *const FSRef, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo) -> u32; }
    let __r = FSSetCatalogInfo(ref_, whichInfo, catalogInfo);
    __r as OSErr
}
/// `FSSetCatalogInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSSetCatalogInfo(ref_: *const FSRef, whichInfo: FSCatalogInfoBitmap, catalogInfo: *const FSCatalogInfo) -> OSErr {
    extern "C" { fn __mtb_FSSetCatalogInfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSSetCatalogInfo(ref_ as usize as u32, whichInfo as u32, catalogInfo as usize as u32);
    (__r as u16) as OSErr
}

/// `FSOpenIterator`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSOpenIterator(container: *const FSRef, iteratorFlags: FSIteratorFlags, iterator: *mut FSIterator) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSOpenIterator")] fn FSOpenIterator(container: *const FSRef, iteratorFlags: FSIteratorFlags, iterator: *mut FSIterator) -> u32; }
    let __r = FSOpenIterator(container, iteratorFlags, iterator);
    __r as OSErr
}
/// `FSOpenIterator`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSOpenIterator(container: *const FSRef, iteratorFlags: FSIteratorFlags, iterator: *mut FSIterator) -> OSErr {
    extern "C" { fn __mtb_FSOpenIterator(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSOpenIterator(container as usize as u32, iteratorFlags as u32, iterator as usize as u32);
    (__r as u16) as OSErr
}

/// `FSCloseIterator`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCloseIterator(iterator: FSIterator) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCloseIterator")] fn FSCloseIterator(iterator: FSIterator) -> u32; }
    let __r = FSCloseIterator(iterator);
    __r as OSErr
}
/// `FSCloseIterator`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCloseIterator(iterator: FSIterator) -> OSErr {
    extern "C" { fn __mtb_FSCloseIterator(_a0: u32) -> u32; }
    let __r = __mtb_FSCloseIterator(iterator as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetCatalogInfoBulk`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetCatalogInfoBulk(iterator: FSIterator, maximumObjects: ItemCount, actualObjects: *mut ItemCount, containerChanged: *mut Boolean, whichInfo: FSCatalogInfoBitmap, catalogInfos: *mut FSCatalogInfo, refs: *mut FSRef, specs: *mut FSSpec, names: *mut HFSUniStr255) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetCatalogInfoBulk")] fn FSGetCatalogInfoBulk(iterator: FSIterator, maximumObjects: ItemCount, actualObjects: *mut ItemCount, containerChanged: *mut Boolean, whichInfo: FSCatalogInfoBitmap, catalogInfos: *mut FSCatalogInfo, refs: *mut FSRef, specs: *mut FSSpec, names: *mut HFSUniStr255) -> u32; }
    let __r = FSGetCatalogInfoBulk(iterator, maximumObjects, actualObjects, containerChanged, whichInfo, catalogInfos, refs, specs, names);
    __r as OSErr
}
/// `FSGetCatalogInfoBulk`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetCatalogInfoBulk(iterator: FSIterator, maximumObjects: ItemCount, actualObjects: *mut ItemCount, containerChanged: *mut Boolean, whichInfo: FSCatalogInfoBitmap, catalogInfos: *mut FSCatalogInfo, refs: *mut FSRef, specs: *mut FSSpec, names: *mut HFSUniStr255) -> OSErr {
    extern "C" { fn __mtb_FSGetCatalogInfoBulk(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32) -> u32; }
    let __r = __mtb_FSGetCatalogInfoBulk(iterator as usize as u32, maximumObjects as u32, actualObjects as usize as u32, containerChanged as usize as u32, whichInfo as u32, catalogInfos as usize as u32, refs as usize as u32, specs as usize as u32, names as usize as u32);
    (__r as u16) as OSErr
}

/// `FSCatalogSearch`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCatalogSearch(iterator: FSIterator, searchCriteria: *const FSSearchParams, maximumObjects: ItemCount, actualObjects: *mut ItemCount, containerChanged: *mut Boolean, whichInfo: FSCatalogInfoBitmap, catalogInfos: *mut FSCatalogInfo, refs: *mut FSRef, specs: *mut FSSpec, names: *mut HFSUniStr255) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCatalogSearch")] fn FSCatalogSearch(iterator: FSIterator, searchCriteria: *const FSSearchParams, maximumObjects: ItemCount, actualObjects: *mut ItemCount, containerChanged: *mut Boolean, whichInfo: FSCatalogInfoBitmap, catalogInfos: *mut FSCatalogInfo, refs: *mut FSRef, specs: *mut FSSpec, names: *mut HFSUniStr255) -> u32; }
    let __r = FSCatalogSearch(iterator, searchCriteria, maximumObjects, actualObjects, containerChanged, whichInfo, catalogInfos, refs, specs, names);
    __r as OSErr
}
/// `FSCatalogSearch`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCatalogSearch(iterator: FSIterator, searchCriteria: *const FSSearchParams, maximumObjects: ItemCount, actualObjects: *mut ItemCount, containerChanged: *mut Boolean, whichInfo: FSCatalogInfoBitmap, catalogInfos: *mut FSCatalogInfo, refs: *mut FSRef, specs: *mut FSSpec, names: *mut HFSUniStr255) -> OSErr {
    extern "C" { fn __mtb_FSCatalogSearch(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32, _a9: u32) -> u32; }
    let __r = __mtb_FSCatalogSearch(iterator as usize as u32, searchCriteria as usize as u32, maximumObjects as u32, actualObjects as usize as u32, containerChanged as usize as u32, whichInfo as u32, catalogInfos as usize as u32, refs as usize as u32, specs as usize as u32, names as usize as u32);
    (__r as u16) as OSErr
}

/// `FSCreateFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCreateFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCreateFork")] fn FSCreateFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar) -> u32; }
    let __r = FSCreateFork(ref_, forkNameLength, forkName);
    __r as OSErr
}
/// `FSCreateFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCreateFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar) -> OSErr {
    extern "C" { fn __mtb_FSCreateFork(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSCreateFork(ref_ as usize as u32, forkNameLength as u32, forkName as usize as u32);
    (__r as u16) as OSErr
}

/// `FSDeleteFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSDeleteFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSDeleteFork")] fn FSDeleteFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar) -> u32; }
    let __r = FSDeleteFork(ref_, forkNameLength, forkName);
    __r as OSErr
}
/// `FSDeleteFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSDeleteFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar) -> OSErr {
    extern "C" { fn __mtb_FSDeleteFork(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSDeleteFork(ref_ as usize as u32, forkNameLength as u32, forkName as usize as u32);
    (__r as u16) as OSErr
}

/// `FSIterateForks`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSIterateForks(ref_: *const FSRef, forkIterator: *mut CatPositionRec, forkName: *mut HFSUniStr255, forkSize: *mut SInt64, forkPhysicalSize: *mut UInt64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSIterateForks")] fn FSIterateForks(ref_: *const FSRef, forkIterator: *mut CatPositionRec, forkName: *mut HFSUniStr255, forkSize: *mut SInt64, forkPhysicalSize: *mut UInt64) -> u32; }
    let __r = FSIterateForks(ref_, forkIterator, forkName, forkSize, forkPhysicalSize);
    __r as OSErr
}
/// `FSIterateForks`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSIterateForks(ref_: *const FSRef, forkIterator: *mut CatPositionRec, forkName: *mut HFSUniStr255, forkSize: *mut SInt64, forkPhysicalSize: *mut UInt64) -> OSErr {
    extern "C" { fn __mtb_FSIterateForks(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_FSIterateForks(ref_ as usize as u32, forkIterator as usize as u32, forkName as usize as u32, forkSize as usize as u32, forkPhysicalSize as usize as u32);
    (__r as u16) as OSErr
}

/// `FSOpenFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSOpenFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar, permissions: SInt8, forkRefNum: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSOpenFork")] fn FSOpenFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar, permissions: SInt8, forkRefNum: *mut SInt16) -> u32; }
    let __r = FSOpenFork(ref_, forkNameLength, forkName, permissions, forkRefNum);
    __r as OSErr
}
/// `FSOpenFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSOpenFork(ref_: *const FSRef, forkNameLength: UniCharCount, forkName: *const UniChar, permissions: SInt8, forkRefNum: *mut SInt16) -> OSErr {
    extern "C" { fn __mtb_FSOpenFork(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32) -> u32; }
    let __r = __mtb_FSOpenFork(ref_ as usize as u32, forkNameLength as u32, forkName as usize as u32, permissions as i32 as u32, forkRefNum as usize as u32);
    (__r as u16) as OSErr
}

/// `FSReadFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSReadFork(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64, requestCount: ByteCount, buffer: *mut c_void, actualCount: *mut ByteCount) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSReadFork")] fn FSReadFork(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64, requestCount: ByteCount, buffer: *mut c_void, actualCount: *mut ByteCount) -> u32; }
    let __r = FSReadFork(forkRefNum, positionMode, positionOffset, requestCount, buffer, actualCount);
    __r as OSErr
}
/// `FSReadFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSReadFork(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64, requestCount: ByteCount, buffer: *mut c_void, actualCount: *mut ByteCount) -> OSErr {
    extern "C" { fn __mtb_FSReadFork(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_FSReadFork(forkRefNum as i32 as u32, positionMode as u32, &positionOffset as *const SInt64 as usize as u32, requestCount as u32, buffer as usize as u32, actualCount as usize as u32);
    (__r as u16) as OSErr
}

/// `FSWriteFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSWriteFork(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64, requestCount: ByteCount, buffer: *const c_void, actualCount: *mut ByteCount) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSWriteFork")] fn FSWriteFork(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64, requestCount: ByteCount, buffer: *const c_void, actualCount: *mut ByteCount) -> u32; }
    let __r = FSWriteFork(forkRefNum, positionMode, positionOffset, requestCount, buffer, actualCount);
    __r as OSErr
}
/// `FSWriteFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSWriteFork(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64, requestCount: ByteCount, buffer: *const c_void, actualCount: *mut ByteCount) -> OSErr {
    extern "C" { fn __mtb_FSWriteFork(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_FSWriteFork(forkRefNum as i32 as u32, positionMode as u32, &positionOffset as *const SInt64 as usize as u32, requestCount as u32, buffer as usize as u32, actualCount as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetForkPosition`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetForkPosition(forkRefNum: SInt16, position: *mut SInt64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetForkPosition")] fn FSGetForkPosition(forkRefNum: SInt16, position: *mut SInt64) -> u32; }
    let __r = FSGetForkPosition(forkRefNum, position);
    __r as OSErr
}
/// `FSGetForkPosition`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetForkPosition(forkRefNum: SInt16, position: *mut SInt64) -> OSErr {
    extern "C" { fn __mtb_FSGetForkPosition(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FSGetForkPosition(forkRefNum as i32 as u32, position as usize as u32);
    (__r as u16) as OSErr
}

/// `FSSetForkPosition`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSSetForkPosition(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSSetForkPosition")] fn FSSetForkPosition(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64) -> u32; }
    let __r = FSSetForkPosition(forkRefNum, positionMode, positionOffset);
    __r as OSErr
}
/// `FSSetForkPosition`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSSetForkPosition(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64) -> OSErr {
    extern "C" { fn __mtb_FSSetForkPosition(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSSetForkPosition(forkRefNum as i32 as u32, positionMode as u32, &positionOffset as *const SInt64 as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetForkSize`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetForkSize(forkRefNum: SInt16, forkSize: *mut SInt64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetForkSize")] fn FSGetForkSize(forkRefNum: SInt16, forkSize: *mut SInt64) -> u32; }
    let __r = FSGetForkSize(forkRefNum, forkSize);
    __r as OSErr
}
/// `FSGetForkSize`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetForkSize(forkRefNum: SInt16, forkSize: *mut SInt64) -> OSErr {
    extern "C" { fn __mtb_FSGetForkSize(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_FSGetForkSize(forkRefNum as i32 as u32, forkSize as usize as u32);
    (__r as u16) as OSErr
}

/// `FSSetForkSize`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSSetForkSize(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSSetForkSize")] fn FSSetForkSize(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64) -> u32; }
    let __r = FSSetForkSize(forkRefNum, positionMode, positionOffset);
    __r as OSErr
}
/// `FSSetForkSize`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSSetForkSize(forkRefNum: SInt16, positionMode: UInt16, positionOffset: SInt64) -> OSErr {
    extern "C" { fn __mtb_FSSetForkSize(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSSetForkSize(forkRefNum as i32 as u32, positionMode as u32, &positionOffset as *const SInt64 as usize as u32);
    (__r as u16) as OSErr
}

/// `FSAllocateFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSAllocateFork(forkRefNum: SInt16, flags: FSAllocationFlags, positionMode: UInt16, positionOffset: SInt64, requestCount: UInt64, actualCount: *mut UInt64) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSAllocateFork")] fn FSAllocateFork(forkRefNum: SInt16, flags: FSAllocationFlags, positionMode: UInt16, positionOffset: SInt64, requestCount: UInt64, actualCount: *mut UInt64) -> u32; }
    let __r = FSAllocateFork(forkRefNum, flags, positionMode, positionOffset, requestCount, actualCount);
    __r as OSErr
}
/// `FSAllocateFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSAllocateFork(forkRefNum: SInt16, flags: FSAllocationFlags, positionMode: UInt16, positionOffset: SInt64, requestCount: UInt64, actualCount: *mut UInt64) -> OSErr {
    extern "C" { fn __mtb_FSAllocateFork(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_FSAllocateFork(forkRefNum as i32 as u32, flags as u32, positionMode as u32, &positionOffset as *const SInt64 as usize as u32, &requestCount as *const UInt64 as usize as u32, actualCount as usize as u32);
    (__r as u16) as OSErr
}

/// `FSFlushFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSFlushFork(forkRefNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSFlushFork")] fn FSFlushFork(forkRefNum: SInt16) -> u32; }
    let __r = FSFlushFork(forkRefNum);
    __r as OSErr
}
/// `FSFlushFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSFlushFork(forkRefNum: SInt16) -> OSErr {
    extern "C" { fn __mtb_FSFlushFork(_a0: u32) -> u32; }
    let __r = __mtb_FSFlushFork(forkRefNum as i32 as u32);
    (__r as u16) as OSErr
}

/// `FSCloseFork`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSCloseFork(forkRefNum: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSCloseFork")] fn FSCloseFork(forkRefNum: SInt16) -> u32; }
    let __r = FSCloseFork(forkRefNum);
    __r as OSErr
}
/// `FSCloseFork`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSCloseFork(forkRefNum: SInt16) -> OSErr {
    extern "C" { fn __mtb_FSCloseFork(_a0: u32) -> u32; }
    let __r = __mtb_FSCloseFork(forkRefNum as i32 as u32);
    (__r as u16) as OSErr
}

/// `FSGetForkCBInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetForkCBInfo(desiredRefNum: SInt16, volume: FSVolumeRefNum, iterator: *mut SInt16, actualRefNum: *mut SInt16, forkInfo: *mut FSForkInfo, ref_: *mut FSRef, outForkName: *mut HFSUniStr255) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetForkCBInfo")] fn FSGetForkCBInfo(desiredRefNum: SInt16, volume: FSVolumeRefNum, iterator: *mut SInt16, actualRefNum: *mut SInt16, forkInfo: *mut FSForkInfo, ref_: *mut FSRef, outForkName: *mut HFSUniStr255) -> u32; }
    let __r = FSGetForkCBInfo(desiredRefNum, volume, iterator, actualRefNum, forkInfo, ref_, outForkName);
    __r as OSErr
}
/// `FSGetForkCBInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetForkCBInfo(desiredRefNum: SInt16, volume: FSVolumeRefNum, iterator: *mut SInt16, actualRefNum: *mut SInt16, forkInfo: *mut FSForkInfo, ref_: *mut FSRef, outForkName: *mut HFSUniStr255) -> OSErr {
    extern "C" { fn __mtb_FSGetForkCBInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32) -> u32; }
    let __r = __mtb_FSGetForkCBInfo(desiredRefNum as i32 as u32, volume as i32 as u32, iterator as usize as u32, actualRefNum as usize as u32, forkInfo as usize as u32, ref_ as usize as u32, outForkName as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetVolumeInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetVolumeInfo(volume: FSVolumeRefNum, volumeIndex: ItemCount, actualVolume: *mut FSVolumeRefNum, whichInfo: FSVolumeInfoBitmap, info: *mut FSVolumeInfo, volumeName: *mut HFSUniStr255, rootDirectory: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetVolumeInfo")] fn FSGetVolumeInfo(volume: FSVolumeRefNum, volumeIndex: ItemCount, actualVolume: *mut FSVolumeRefNum, whichInfo: FSVolumeInfoBitmap, info: *mut FSVolumeInfo, volumeName: *mut HFSUniStr255, rootDirectory: *mut FSRef) -> u32; }
    let __r = FSGetVolumeInfo(volume, volumeIndex, actualVolume, whichInfo, info, volumeName, rootDirectory);
    __r as OSErr
}
/// `FSGetVolumeInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetVolumeInfo(volume: FSVolumeRefNum, volumeIndex: ItemCount, actualVolume: *mut FSVolumeRefNum, whichInfo: FSVolumeInfoBitmap, info: *mut FSVolumeInfo, volumeName: *mut HFSUniStr255, rootDirectory: *mut FSRef) -> OSErr {
    extern "C" { fn __mtb_FSGetVolumeInfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32) -> u32; }
    let __r = __mtb_FSGetVolumeInfo(volume as i32 as u32, volumeIndex as u32, actualVolume as usize as u32, whichInfo as u32, info as usize as u32, volumeName as usize as u32, rootDirectory as usize as u32);
    (__r as u16) as OSErr
}

/// `FSSetVolumeInfo`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSSetVolumeInfo(volume: FSVolumeRefNum, whichInfo: FSVolumeInfoBitmap, info: *const FSVolumeInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSSetVolumeInfo")] fn FSSetVolumeInfo(volume: FSVolumeRefNum, whichInfo: FSVolumeInfoBitmap, info: *const FSVolumeInfo) -> u32; }
    let __r = FSSetVolumeInfo(volume, whichInfo, info);
    __r as OSErr
}
/// `FSSetVolumeInfo`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSSetVolumeInfo(volume: FSVolumeRefNum, whichInfo: FSVolumeInfoBitmap, info: *const FSVolumeInfo) -> OSErr {
    extern "C" { fn __mtb_FSSetVolumeInfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_FSSetVolumeInfo(volume as i32 as u32, whichInfo as u32, info as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetDataForkName`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetDataForkName(dataForkName: *mut HFSUniStr255) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetDataForkName")] fn FSGetDataForkName(dataForkName: *mut HFSUniStr255) -> u32; }
    let __r = FSGetDataForkName(dataForkName);
    __r as OSErr
}
/// `FSGetDataForkName`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetDataForkName(dataForkName: *mut HFSUniStr255) -> OSErr {
    extern "C" { fn __mtb_FSGetDataForkName(_a0: u32) -> u32; }
    let __r = __mtb_FSGetDataForkName(dataForkName as usize as u32);
    (__r as u16) as OSErr
}

/// `FSGetResourceForkName`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSGetResourceForkName(resourceForkName: *mut HFSUniStr255) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSGetResourceForkName")] fn FSGetResourceForkName(resourceForkName: *mut HFSUniStr255) -> u32; }
    let __r = FSGetResourceForkName(resourceForkName);
    __r as OSErr
}
/// `FSGetResourceForkName`, from the SDK's `FileMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn FSGetResourceForkName(resourceForkName: *mut HFSUniStr255) -> OSErr {
    extern "C" { fn __mtb_FSGetResourceForkName(_a0: u32) -> u32; }
    let __r = __mtb_FSGetResourceForkName(resourceForkName as usize as u32);
    (__r as u16) as OSErr
}

/// `PBMakeFSRefSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBMakeFSRefSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMakeFSRefSync")] fn PBMakeFSRefSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBMakeFSRefSync(paramBlock);
    __r as OSErr
}
/// `PBMakeFSRefSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMakeFSRefSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x706E, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBMakeFSRefAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMakeFSRefAsync")] pub fn PBMakeFSRefAsync(paramBlock: *mut FSRefParam);
}
/// `PBMakeFSRefAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMakeFSRefAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x706E, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBMakeFSRefUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBMakeFSRefUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMakeFSRefUnicodeSync")] fn PBMakeFSRefUnicodeSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBMakeFSRefUnicodeSync(paramBlock);
    __r as OSErr
}
/// `PBMakeFSRefUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMakeFSRefUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x707A, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBMakeFSRefUnicodeAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMakeFSRefUnicodeAsync")] pub fn PBMakeFSRefUnicodeAsync(paramBlock: *mut FSRefParam);
}
/// `PBMakeFSRefUnicodeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMakeFSRefUnicodeAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x707A, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCompareFSRefsSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCompareFSRefsSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCompareFSRefsSync")] fn PBCompareFSRefsSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBCompareFSRefsSync(paramBlock);
    __r as OSErr
}
/// `PBCompareFSRefsSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCompareFSRefsSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x707C, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCompareFSRefsAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCompareFSRefsAsync")] pub fn PBCompareFSRefsAsync(paramBlock: *mut FSRefParam);
}
/// `PBCompareFSRefsAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCompareFSRefsAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x707C, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCreateFileUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateFileUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateFileUnicodeSync")] fn PBCreateFileUnicodeSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBCreateFileUnicodeSync(paramBlock);
    __r as OSErr
}
/// `PBCreateFileUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateFileUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7070, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCreateFileUnicodeAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateFileUnicodeAsync")] pub fn PBCreateFileUnicodeAsync(paramBlock: *mut FSRefParam);
}
/// `PBCreateFileUnicodeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateFileUnicodeAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7070, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCreateDirectoryUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateDirectoryUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateDirectoryUnicodeSync")] fn PBCreateDirectoryUnicodeSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBCreateDirectoryUnicodeSync(paramBlock);
    __r as OSErr
}
/// `PBCreateDirectoryUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateDirectoryUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7071, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCreateDirectoryUnicodeAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateDirectoryUnicodeAsync")] pub fn PBCreateDirectoryUnicodeAsync(paramBlock: *mut FSRefParam);
}
/// `PBCreateDirectoryUnicodeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateDirectoryUnicodeAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7071, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBDeleteObjectSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDeleteObjectSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteObjectSync")] fn PBDeleteObjectSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBDeleteObjectSync(paramBlock);
    __r as OSErr
}
/// `PBDeleteObjectSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteObjectSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7072, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBDeleteObjectAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteObjectAsync")] pub fn PBDeleteObjectAsync(paramBlock: *mut FSRefParam);
}
/// `PBDeleteObjectAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteObjectAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7072, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBMoveObjectSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBMoveObjectSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMoveObjectSync")] fn PBMoveObjectSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBMoveObjectSync(paramBlock);
    __r as OSErr
}
/// `PBMoveObjectSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMoveObjectSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7073, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBMoveObjectAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBMoveObjectAsync")] pub fn PBMoveObjectAsync(paramBlock: *mut FSRefParam);
}
/// `PBMoveObjectAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBMoveObjectAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7073, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBExchangeObjectsSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBExchangeObjectsSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBExchangeObjectsSync")] fn PBExchangeObjectsSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBExchangeObjectsSync(paramBlock);
    __r as OSErr
}
/// `PBExchangeObjectsSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBExchangeObjectsSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7075, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBExchangeObjectsAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBExchangeObjectsAsync")] pub fn PBExchangeObjectsAsync(paramBlock: *mut FSRefParam);
}
/// `PBExchangeObjectsAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBExchangeObjectsAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7075, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBRenameUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBRenameUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBRenameUnicodeSync")] fn PBRenameUnicodeSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBRenameUnicodeSync(paramBlock);
    __r as OSErr
}
/// `PBRenameUnicodeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBRenameUnicodeSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7074, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBRenameUnicodeAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBRenameUnicodeAsync")] pub fn PBRenameUnicodeAsync(paramBlock: *mut FSRefParam);
}
/// `PBRenameUnicodeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBRenameUnicodeAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7074, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetCatalogInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetCatalogInfoSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetCatalogInfoSync")] fn PBGetCatalogInfoSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBGetCatalogInfoSync(paramBlock);
    __r as OSErr
}
/// `PBGetCatalogInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetCatalogInfoSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7076, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBGetCatalogInfoAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetCatalogInfoAsync")] pub fn PBGetCatalogInfoAsync(paramBlock: *mut FSRefParam);
}
/// `PBGetCatalogInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetCatalogInfoAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7076, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBSetCatalogInfoSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetCatalogInfoSync(paramBlock: *mut FSRefParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetCatalogInfoSync")] fn PBSetCatalogInfoSync(paramBlock: *mut FSRefParam) -> u32; }
    let __r = PBSetCatalogInfoSync(paramBlock);
    __r as OSErr
}
/// `PBSetCatalogInfoSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetCatalogInfoSync(paramBlock: *mut FSRefParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7077, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBSetCatalogInfoAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetCatalogInfoAsync")] pub fn PBSetCatalogInfoAsync(paramBlock: *mut FSRefParam);
}
/// `PBSetCatalogInfoAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetCatalogInfoAsync(paramBlock: *mut FSRefParam) {
    ::core::arch::asm!(
        ".short 0x7077, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBOpenIteratorSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenIteratorSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenIteratorSync")] fn PBOpenIteratorSync(paramBlock: *mut FSCatalogBulkParam) -> u32; }
    let __r = PBOpenIteratorSync(paramBlock);
    __r as OSErr
}
/// `PBOpenIteratorSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenIteratorSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7078, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBOpenIteratorAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenIteratorAsync")] pub fn PBOpenIteratorAsync(paramBlock: *mut FSCatalogBulkParam);
}
/// `PBOpenIteratorAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenIteratorAsync(paramBlock: *mut FSCatalogBulkParam) {
    ::core::arch::asm!(
        ".short 0x7078, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCloseIteratorSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCloseIteratorSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseIteratorSync")] fn PBCloseIteratorSync(paramBlock: *mut FSCatalogBulkParam) -> u32; }
    let __r = PBCloseIteratorSync(paramBlock);
    __r as OSErr
}
/// `PBCloseIteratorSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseIteratorSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x705B, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCloseIteratorAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCloseIteratorAsync")] pub fn PBCloseIteratorAsync(paramBlock: *mut FSCatalogBulkParam);
}
/// `PBCloseIteratorAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCloseIteratorAsync(paramBlock: *mut FSCatalogBulkParam) {
    ::core::arch::asm!(
        ".short 0x705B, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetCatalogInfoBulkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetCatalogInfoBulkSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetCatalogInfoBulkSync")] fn PBGetCatalogInfoBulkSync(paramBlock: *mut FSCatalogBulkParam) -> u32; }
    let __r = PBGetCatalogInfoBulkSync(paramBlock);
    __r as OSErr
}
/// `PBGetCatalogInfoBulkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetCatalogInfoBulkSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x705C, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBGetCatalogInfoBulkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetCatalogInfoBulkAsync")] pub fn PBGetCatalogInfoBulkAsync(paramBlock: *mut FSCatalogBulkParam);
}
/// `PBGetCatalogInfoBulkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetCatalogInfoBulkAsync(paramBlock: *mut FSCatalogBulkParam) {
    ::core::arch::asm!(
        ".short 0x705C, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCatalogSearchSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCatalogSearchSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCatalogSearchSync")] fn PBCatalogSearchSync(paramBlock: *mut FSCatalogBulkParam) -> u32; }
    let __r = PBCatalogSearchSync(paramBlock);
    __r as OSErr
}
/// `PBCatalogSearchSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCatalogSearchSync(paramBlock: *mut FSCatalogBulkParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x705D, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCatalogSearchAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCatalogSearchAsync")] pub fn PBCatalogSearchAsync(paramBlock: *mut FSCatalogBulkParam);
}
/// `PBCatalogSearchAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCatalogSearchAsync(paramBlock: *mut FSCatalogBulkParam) {
    ::core::arch::asm!(
        ".short 0x705D, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBCreateForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBCreateForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateForkSync")] fn PBCreateForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBCreateForkSync(paramBlock);
    __r as OSErr
}
/// `PBCreateForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x707D, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBCreateForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBCreateForkAsync")] pub fn PBCreateForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBCreateForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBCreateForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x707D, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBDeleteForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBDeleteForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteForkSync")] fn PBDeleteForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBDeleteForkSync(paramBlock);
    __r as OSErr
}
/// `PBDeleteForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x707E, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBDeleteForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBDeleteForkAsync")] pub fn PBDeleteForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBDeleteForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBDeleteForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x707E, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBIterateForksSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBIterateForksSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBIterateForksSync")] fn PBIterateForksSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBIterateForksSync(paramBlock);
    __r as OSErr
}
/// `PBIterateForksSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBIterateForksSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x707F, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBIterateForksAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBIterateForksAsync")] pub fn PBIterateForksAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBIterateForksAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBIterateForksAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x707F, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBOpenForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBOpenForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenForkSync")] fn PBOpenForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBOpenForkSync(paramBlock);
    __r as OSErr
}
/// `PBOpenForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7079, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBOpenForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBOpenForkAsync")] pub fn PBOpenForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBOpenForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBOpenForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7079, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBReadForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBReadForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBReadForkSync")] fn PBReadForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBReadForkSync(paramBlock);
    __r as OSErr
}
/// `PBReadForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBReadForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7051, 0xA2A8",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBReadForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBReadForkAsync")] pub fn PBReadForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBReadForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBReadForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7051, 0xA6A8",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBWriteForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBWriteForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBWriteForkSync")] fn PBWriteForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBWriteForkSync(paramBlock);
    __r as OSErr
}
/// `PBWriteForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBWriteForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7052, 0xA2A8",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBWriteForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBWriteForkAsync")] pub fn PBWriteForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBWriteForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBWriteForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7052, 0xA6A8",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetForkPositionSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetForkPositionSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForkPositionSync")] fn PBGetForkPositionSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBGetForkPositionSync(paramBlock);
    __r as OSErr
}
/// `PBGetForkPositionSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForkPositionSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7053, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBGetForkPositionAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForkPositionAsync")] pub fn PBGetForkPositionAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBGetForkPositionAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForkPositionAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7053, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBSetForkPositionSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetForkPositionSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetForkPositionSync")] fn PBSetForkPositionSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBSetForkPositionSync(paramBlock);
    __r as OSErr
}
/// `PBSetForkPositionSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetForkPositionSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7054, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBSetForkPositionAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetForkPositionAsync")] pub fn PBSetForkPositionAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBSetForkPositionAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetForkPositionAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7054, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBGetForkSizeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBGetForkSizeSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForkSizeSync")] fn PBGetForkSizeSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBGetForkSizeSync(paramBlock);
    __r as OSErr
}
/// `PBGetForkSizeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForkSizeSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7055, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBGetForkSizeAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBGetForkSizeAsync")] pub fn PBGetForkSizeAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBGetForkSizeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBGetForkSizeAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7055, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBSetForkSizeSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBSetForkSizeSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetForkSizeSync")] fn PBSetForkSizeSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBSetForkSizeSync(paramBlock);
    __r as OSErr
}
/// `PBSetForkSizeSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetForkSizeSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7056, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBSetForkSizeAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBSetForkSizeAsync")] pub fn PBSetForkSizeAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBSetForkSizeAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBSetForkSizeAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7056, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBAllocateForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBAllocateForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBAllocateForkSync")] fn PBAllocateForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBAllocateForkSync(paramBlock);
    __r as OSErr
}
/// `PBAllocateForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBAllocateForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7057, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBAllocateForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBAllocateForkAsync")] pub fn PBAllocateForkAsync(paramBlock: *mut FSForkIOParam);
}
/// `PBAllocateForkAsync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBAllocateForkAsync(paramBlock: *mut FSForkIOParam) {
    ::core::arch::asm!(
        ".short 0x7057, 0xA660",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `PBFlushForkSync`, from the SDK's `FileMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PBFlushForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBFlushForkSync")] fn PBFlushForkSync(paramBlock: *mut FSForkIOParam) -> u32; }
    let __r = PBFlushForkSync(paramBlock);
    __r as OSErr
}
/// `PBFlushForkSync`, from the SDK's `FileMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PBFlushForkSync(paramBlock: *mut FSForkIOParam) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7058, 0xA260",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PBFlushForkAsync`, from the SDK's `FileMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PBFlushForkAsync")] pub fn PBFlushForkAsync(paramBlock: *mut FSForkIOParam);
}
