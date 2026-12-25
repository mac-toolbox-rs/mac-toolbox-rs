/// `NewAliasMinimal`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewAliasMinimal(target: FSSpecPtr, alias: *mut AliasHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7008, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) target as usize as u32,
        a1 = in(reg) alias as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewAliasMinimalFromFullPath`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewAliasMinimalFromFullPath(fullpathLength: i16, fullpath: Ptr, zoneName: *mut Byte, serverName: *mut Byte, alias: *mut AliasHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewAliasMinimalFromFullPath")] fn NewAliasMinimalFromFullPath(fullpathLength: i16, fullpath: Ptr, zoneName: *mut Byte, serverName: *mut Byte, alias: *mut AliasHandle) -> u32; }
    let __r = NewAliasMinimalFromFullPath(fullpathLength, fullpath, zoneName, serverName, alias);
    __r as OSErr
}
/// `NewAliasMinimalFromFullPath`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewAliasMinimalFromFullPath(fullpathLength: i16, fullpath: Ptr, zoneName: *mut Byte, serverName: *mut Byte, alias: *mut AliasHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7009, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fullpathLength as u16,
        a1 = in(reg) fullpath as usize as u32,
        a2 = in(reg) zoneName as usize as u32,
        a3 = in(reg) serverName as usize as u32,
        a4 = in(reg) alias as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UpdateAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateAlias(fromFile: FSSpecPtr, target: FSSpecPtr, alias: AliasHandle, wasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateAlias")] fn UpdateAlias(fromFile: FSSpecPtr, target: FSSpecPtr, alias: AliasHandle, wasChanged: *mut Boolean) -> u32; }
    let __r = UpdateAlias(fromFile, target, alias, wasChanged);
    __r as OSErr
}
/// `UpdateAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateAlias(fromFile: FSSpecPtr, target: FSSpecPtr, alias: AliasHandle, wasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7006, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) target as usize as u32,
        a2 = in(reg) alias as usize as u32,
        a3 = in(reg) wasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ResolveAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ResolveAlias(fromFile: FSSpecPtr, alias: AliasHandle, target: FSSpecPtr, wasAliased: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResolveAlias")] fn ResolveAlias(fromFile: FSSpecPtr, alias: AliasHandle, target: FSSpecPtr, wasAliased: *mut Boolean) -> u32; }
    let __r = ResolveAlias(fromFile, alias, target, wasAliased);
    __r as OSErr
}
/// `ResolveAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResolveAlias(fromFile: FSSpecPtr, alias: AliasHandle, target: FSSpecPtr, wasAliased: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7003, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) alias as usize as u32,
        a2 = in(reg) target as usize as u32,
        a3 = in(reg) wasAliased as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ResolveAliasFile`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ResolveAliasFile(theSpec: FSSpecPtr, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResolveAliasFile")] fn ResolveAliasFile(theSpec: FSSpecPtr, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean) -> u32; }
    let __r = ResolveAliasFile(theSpec, resolveAliasChains, targetIsFolder, wasAliased);
    __r as OSErr
}
/// `ResolveAliasFile`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResolveAliasFile(theSpec: FSSpecPtr, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700C, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theSpec as usize as u32,
        a1 = in(reg_data) resolveAliasChains as u8,
        a2 = in(reg) targetIsFolder as usize as u32,
        a3 = in(reg) wasAliased as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MatchAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MatchAlias(fromFile: FSSpecPtr, rulesMask: i32, alias: AliasHandle, aliasCount: *mut i16, aliasList: FSSpecArrayPtr, needsUpdate: *mut Boolean, aliasFilter: AliasFilterUPP, yourDataPtr: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MatchAlias")] fn MatchAlias(fromFile: FSSpecPtr, rulesMask: i32, alias: AliasHandle, aliasCount: *mut i16, aliasList: FSSpecArrayPtr, needsUpdate: *mut Boolean, aliasFilter: AliasFilterUPP, yourDataPtr: Ptr) -> u32; }
    let __r = MatchAlias(fromFile, rulesMask, alias, aliasCount, aliasList, needsUpdate, aliasFilter, yourDataPtr);
    __r as OSErr
}
/// `MatchAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MatchAlias(fromFile: FSSpecPtr, rulesMask: i32, alias: AliasHandle, aliasCount: *mut i16, aliasList: FSSpecArrayPtr, needsUpdate: *mut Boolean, aliasFilter: AliasFilterUPP, yourDataPtr: Ptr) -> OSErr {
    let __a: [u32; 8] = [fromFile as usize as u32, rulesMask as u32, alias as usize as u32, aliasCount as usize as u32, aliasList as usize as u32, needsUpdate as usize as u32, ::core::mem::transmute::<AliasFilterUPP, u32>(aliasFilter), yourDataPtr as usize as u32];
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
        ".short 0x7005, 0xA823",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetAliasInfo`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetAliasInfo(alias: AliasHandle, index: AliasTypeInfo, theString: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetAliasInfo")] fn GetAliasInfo(alias: AliasHandle, index: AliasTypeInfo, theString: *mut Byte) -> u32; }
    let __r = GetAliasInfo(alias, index, theString);
    __r as OSErr
}
/// `GetAliasInfo`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetAliasInfo(alias: AliasHandle, index: AliasTypeInfo, theString: *mut Byte) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7007, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) alias as usize as u32,
        a1 = in(reg) index as u16,
        a2 = in(reg) theString as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FollowFinderAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FollowFinderAlias(fromFile: *const FSSpec, alias: AliasHandle, logon: Boolean, target: *mut FSSpec, wasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FollowFinderAlias")] fn FollowFinderAlias(fromFile: *const FSSpec, alias: AliasHandle, logon: Boolean, target: *mut FSSpec, wasChanged: *mut Boolean) -> u32; }
    let __r = FollowFinderAlias(fromFile, alias, logon, target, wasChanged);
    __r as OSErr
}
/// `FollowFinderAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FollowFinderAlias(fromFile: *const FSSpec, alias: AliasHandle, logon: Boolean, target: *mut FSSpec, wasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x700F, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) alias as usize as u32,
        a2 = in(reg_data) logon as u8,
        a3 = in(reg) target as usize as u32,
        a4 = in(reg) wasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IsAliasFile`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsAliasFile(fileFSSpec: *const FSSpec, aliasFileFlag: *mut Boolean, folderFlag: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsAliasFile")] fn IsAliasFile(fileFSSpec: *const FSSpec, aliasFileFlag: *mut Boolean, folderFlag: *mut Boolean) -> u32; }
    let __r = IsAliasFile(fileFSSpec, aliasFileFlag, folderFlag);
    __r as OSErr
}
/// `IsAliasFile`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsAliasFile(fileFSSpec: *const FSSpec, aliasFileFlag: *mut Boolean, folderFlag: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x702A, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileFSSpec as usize as u32,
        a1 = in(reg) aliasFileFlag as usize as u32,
        a2 = in(reg) folderFlag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ResolveAliasFileWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ResolveAliasFileWithMountFlags(theSpec: *mut FSSpec, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean, mountFlags: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResolveAliasFileWithMountFlags")] fn ResolveAliasFileWithMountFlags(theSpec: *mut FSSpec, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean, mountFlags: u32) -> u32; }
    let __r = ResolveAliasFileWithMountFlags(theSpec, resolveAliasChains, targetIsFolder, wasAliased, mountFlags);
    __r as OSErr
}
/// `ResolveAliasFileWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResolveAliasFileWithMountFlags(theSpec: *mut FSSpec, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean, mountFlags: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7029, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theSpec as usize as u32,
        a1 = in(reg_data) resolveAliasChains as u8,
        a2 = in(reg) targetIsFolder as usize as u32,
        a3 = in(reg) wasAliased as usize as u32,
        a4 = in(reg) mountFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSNewAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSNewAlias(fromFile: *const FSRef, target: *const FSRef, inAlias: *mut AliasHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSNewAlias")] fn FSNewAlias(fromFile: *const FSRef, target: *const FSRef, inAlias: *mut AliasHandle) -> u32; }
    let __r = FSNewAlias(fromFile, target, inAlias);
    __r as OSErr
}
/// `FSNewAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSNewAlias(fromFile: *const FSRef, target: *const FSRef, inAlias: *mut AliasHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7036, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) target as usize as u32,
        a2 = in(reg) inAlias as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSNewAliasMinimal`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSNewAliasMinimal(target: *const FSRef, inAlias: *mut AliasHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSNewAliasMinimal")] fn FSNewAliasMinimal(target: *const FSRef, inAlias: *mut AliasHandle) -> u32; }
    let __r = FSNewAliasMinimal(target, inAlias);
    __r as OSErr
}
/// `FSNewAliasMinimal`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSNewAliasMinimal(target: *const FSRef, inAlias: *mut AliasHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7037, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) target as usize as u32,
        a1 = in(reg) inAlias as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSIsAliasFile`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSIsAliasFile(fileRef: *const FSRef, aliasFileFlag: *mut Boolean, folderFlag: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSIsAliasFile")] fn FSIsAliasFile(fileRef: *const FSRef, aliasFileFlag: *mut Boolean, folderFlag: *mut Boolean) -> u32; }
    let __r = FSIsAliasFile(fileRef, aliasFileFlag, folderFlag);
    __r as OSErr
}
/// `FSIsAliasFile`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSIsAliasFile(fileRef: *const FSRef, aliasFileFlag: *mut Boolean, folderFlag: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7038, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileRef as usize as u32,
        a1 = in(reg) aliasFileFlag as usize as u32,
        a2 = in(reg) folderFlag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSResolveAliasWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSResolveAliasWithMountFlags(fromFile: *const FSRef, inAlias: AliasHandle, target: *mut FSRef, wasChanged: *mut Boolean, mountFlags: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSResolveAliasWithMountFlags")] fn FSResolveAliasWithMountFlags(fromFile: *const FSRef, inAlias: AliasHandle, target: *mut FSRef, wasChanged: *mut Boolean, mountFlags: u32) -> u32; }
    let __r = FSResolveAliasWithMountFlags(fromFile, inAlias, target, wasChanged, mountFlags);
    __r as OSErr
}
/// `FSResolveAliasWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSResolveAliasWithMountFlags(fromFile: *const FSRef, inAlias: AliasHandle, target: *mut FSRef, wasChanged: *mut Boolean, mountFlags: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7039, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) inAlias as usize as u32,
        a2 = in(reg) target as usize as u32,
        a3 = in(reg) wasChanged as usize as u32,
        a4 = in(reg) mountFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSResolveAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSResolveAlias(fromFile: *const FSRef, alias: AliasHandle, target: *mut FSRef, wasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSResolveAlias")] fn FSResolveAlias(fromFile: *const FSRef, alias: AliasHandle, target: *mut FSRef, wasChanged: *mut Boolean) -> u32; }
    let __r = FSResolveAlias(fromFile, alias, target, wasChanged);
    __r as OSErr
}
/// `FSResolveAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSResolveAlias(fromFile: *const FSRef, alias: AliasHandle, target: *mut FSRef, wasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x703A, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) alias as usize as u32,
        a2 = in(reg) target as usize as u32,
        a3 = in(reg) wasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSResolveAliasFileWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSResolveAliasFileWithMountFlags(theRef: *mut FSRef, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean, mountFlags: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSResolveAliasFileWithMountFlags")] fn FSResolveAliasFileWithMountFlags(theRef: *mut FSRef, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean, mountFlags: u32) -> u32; }
    let __r = FSResolveAliasFileWithMountFlags(theRef, resolveAliasChains, targetIsFolder, wasAliased, mountFlags);
    __r as OSErr
}
/// `FSResolveAliasFileWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSResolveAliasFileWithMountFlags(theRef: *mut FSRef, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean, mountFlags: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x703B, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theRef as usize as u32,
        a1 = in(reg_data) resolveAliasChains as u8,
        a2 = in(reg) targetIsFolder as usize as u32,
        a3 = in(reg) wasAliased as usize as u32,
        a4 = in(reg) mountFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSResolveAliasFile`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSResolveAliasFile(theRef: *mut FSRef, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSResolveAliasFile")] fn FSResolveAliasFile(theRef: *mut FSRef, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean) -> u32; }
    let __r = FSResolveAliasFile(theRef, resolveAliasChains, targetIsFolder, wasAliased);
    __r as OSErr
}
/// `FSResolveAliasFile`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSResolveAliasFile(theRef: *mut FSRef, resolveAliasChains: Boolean, targetIsFolder: *mut Boolean, wasAliased: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x703C, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theRef as usize as u32,
        a1 = in(reg_data) resolveAliasChains as u8,
        a2 = in(reg) targetIsFolder as usize as u32,
        a3 = in(reg) wasAliased as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSFollowFinderAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSFollowFinderAlias(fromFile: *mut FSRef, alias: AliasHandle, logon: Boolean, target: *mut FSRef, wasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSFollowFinderAlias")] fn FSFollowFinderAlias(fromFile: *mut FSRef, alias: AliasHandle, logon: Boolean, target: *mut FSRef, wasChanged: *mut Boolean) -> u32; }
    let __r = FSFollowFinderAlias(fromFile, alias, logon, target, wasChanged);
    __r as OSErr
}
/// `FSFollowFinderAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSFollowFinderAlias(fromFile: *mut FSRef, alias: AliasHandle, logon: Boolean, target: *mut FSRef, wasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x703D, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) alias as usize as u32,
        a2 = in(reg_data) logon as u8,
        a3 = in(reg) target as usize as u32,
        a4 = in(reg) wasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSUpdateAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSUpdateAlias(fromFile: *const FSRef, target: *const FSRef, alias: AliasHandle, wasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSUpdateAlias")] fn FSUpdateAlias(fromFile: *const FSRef, target: *const FSRef, alias: AliasHandle, wasChanged: *mut Boolean) -> u32; }
    let __r = FSUpdateAlias(fromFile, target, alias, wasChanged);
    __r as OSErr
}
/// `FSUpdateAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSUpdateAlias(fromFile: *const FSRef, target: *const FSRef, alias: AliasHandle, wasChanged: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x703E, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) target as usize as u32,
        a2 = in(reg) alias as usize as u32,
        a3 = in(reg) wasChanged as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSFindFolder`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSFindFolder(vRefNum: INTEGER, folderType: OSType, createFolder: Boolean, foundRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSFindFolder")] fn FSFindFolder(vRefNum: INTEGER, folderType: OSType, createFolder: Boolean, foundRef: *mut FSRef) -> u32; }
    let __r = FSFindFolder(vRefNum, folderType, createFolder, foundRef);
    __r as OSErr
}
/// `FSFindFolder`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSFindFolder(vRefNum: INTEGER, folderType: OSType, createFolder: Boolean, foundRef: *mut FSRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7034, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) folderType as u32,
        a2 = in(reg_data) createFolder as u8,
        a3 = in(reg) foundRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindFolderExtended`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindFolderExtended(vol: INTEGER, foldType: OSType, createFolder: Boolean, flags: UInt32, data: *mut c_void, vRefNum: *mut INTEGER, dirID: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindFolderExtended")] fn FindFolderExtended(vol: INTEGER, foldType: OSType, createFolder: Boolean, flags: UInt32, data: *mut c_void, vRefNum: *mut INTEGER, dirID: *mut i32) -> u32; }
    let __r = FindFolderExtended(vol, foldType, createFolder, flags, data, vRefNum, dirID);
    __r as OSErr
}
/// `FindFolderExtended`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindFolderExtended(vol: INTEGER, foldType: OSType, createFolder: Boolean, flags: UInt32, data: *mut c_void, vRefNum: *mut INTEGER, dirID: *mut i32) -> OSErr {
    let __a: [u32; 7] = [vol as i32 as u32, foldType as u32, createFolder as u32, flags as u32, data as usize as u32, vRefNum as usize as u32, dirID as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w (2,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.b (11,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0B2C, 0xA823",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FSFindFolderExtended`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FSFindFolderExtended(vol: INTEGER, foldType: OSType, createFolder: Boolean, flags: UInt32, data: *mut c_void, foundRef: *mut FSRef) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FSFindFolderExtended")] fn FSFindFolderExtended(vol: INTEGER, foldType: OSType, createFolder: Boolean, flags: UInt32, data: *mut c_void, foundRef: *mut FSRef) -> u32; }
    let __r = FSFindFolderExtended(vol, foldType, createFolder, flags, data, foundRef);
    __r as OSErr
}
/// `FSFindFolderExtended`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FSFindFolderExtended(vol: INTEGER, foldType: OSType, createFolder: Boolean, flags: UInt32, data: *mut c_void, foundRef: *mut FSRef) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7035, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vol as u16,
        a1 = in(reg) foldType as u32,
        a2 = in(reg_data) createFolder as u8,
        a3 = in(reg) flags as u32,
        a4 = in(reg) data as usize as u32,
        a5 = in(reg) foundRef as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReleaseFolder`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReleaseFolder(vRefNum: INTEGER, folderType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReleaseFolder")] fn ReleaseFolder(vRefNum: INTEGER, folderType: OSType) -> u32; }
    let __r = ReleaseFolder(vRefNum, folderType);
    __r as OSErr
}
/// `ReleaseFolder`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReleaseFolder(vRefNum: INTEGER, folderType: OSType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700B, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) folderType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFolderName`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFolderName(vRefNum: INTEGER, foldType: OSType, foundVRefNum: *mut INTEGER, name: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFolderName")] fn GetFolderName(vRefNum: INTEGER, foldType: OSType, foundVRefNum: *mut INTEGER, name: StringPtr) -> u32; }
    let __r = GetFolderName(vRefNum, foldType, foundVRefNum, name);
    __r as OSErr
}
/// `GetFolderName`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFolderName(vRefNum: INTEGER, foldType: OSType, foundVRefNum: *mut INTEGER, name: StringPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700E, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) foldType as u32,
        a2 = in(reg) foundVRefNum as usize as u32,
        a3 = in(reg) name as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddFolderDescriptor`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddFolderDescriptor(foldType: FolderType, flags: FolderDescFlags, foldClass: FolderClass, foldLocation: FolderLocation, badgeSignature: OSType, badgeType: OSType, name: ConstStr63Param, replaceFlag: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddFolderDescriptor")] fn AddFolderDescriptor(foldType: FolderType, flags: FolderDescFlags, foldClass: FolderClass, foldLocation: FolderLocation, badgeSignature: OSType, badgeType: OSType, name: ConstStr63Param, replaceFlag: Boolean) -> u32; }
    let __r = AddFolderDescriptor(foldType, flags, foldClass, foldLocation, badgeSignature, badgeType, name, replaceFlag);
    __r as OSErr
}
/// `AddFolderDescriptor`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddFolderDescriptor(foldType: FolderType, flags: FolderDescFlags, foldClass: FolderClass, foldLocation: FolderLocation, badgeSignature: OSType, badgeType: OSType, name: ConstStr63Param, replaceFlag: Boolean) -> OSErr {
    let __a: [u32; 8] = [foldType as u32, flags as u32, foldClass as u32, foldLocation as u32, badgeSignature as u32, badgeType as u32, name as usize as u32, replaceFlag as u32];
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
        "move.b (31,%a0), -(%sp)",
        ".short 0x7020, 0xA823",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFolderDescriptor`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFolderDescriptor(foldType: FolderType, descSize: Size, foldDesc: *mut FolderDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFolderDescriptor")] fn GetFolderDescriptor(foldType: FolderType, descSize: Size, foldDesc: *mut FolderDesc) -> u32; }
    let __r = GetFolderDescriptor(foldType, descSize, foldDesc);
    __r as OSErr
}
/// `GetFolderDescriptor`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFolderDescriptor(foldType: FolderType, descSize: Size, foldDesc: *mut FolderDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7023, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) foldType as u32,
        a1 = in(reg) descSize as u32,
        a2 = in(reg) foldDesc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFolderTypes`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFolderTypes(requestedTypeCount: UInt32, totalTypeCount: *mut UInt32, theTypes: *mut FolderType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFolderTypes")] fn GetFolderTypes(requestedTypeCount: UInt32, totalTypeCount: *mut UInt32, theTypes: *mut FolderType) -> u32; }
    let __r = GetFolderTypes(requestedTypeCount, totalTypeCount, theTypes);
    __r as OSErr
}
/// `GetFolderTypes`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFolderTypes(requestedTypeCount: UInt32, totalTypeCount: *mut UInt32, theTypes: *mut FolderType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7024, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) requestedTypeCount as u32,
        a1 = in(reg) totalTypeCount as usize as u32,
        a2 = in(reg) theTypes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveFolderDescriptor`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveFolderDescriptor(foldType: FolderType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveFolderDescriptor")] fn RemoveFolderDescriptor(foldType: FolderType) -> u32; }
    let __r = RemoveFolderDescriptor(foldType);
    __r as OSErr
}
/// `RemoveFolderDescriptor`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveFolderDescriptor(foldType: FolderType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7021, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) foldType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `InvalidateFolderDescriptorCache`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InvalidateFolderDescriptorCache(vRefNum: INTEGER, dirID: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalidateFolderDescriptorCache")] fn InvalidateFolderDescriptorCache(vRefNum: INTEGER, dirID: i32) -> u32; }
    let __r = InvalidateFolderDescriptorCache(vRefNum, dirID);
    __r as OSErr
}
/// `InvalidateFolderDescriptorCache`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvalidateFolderDescriptorCache(vRefNum: INTEGER, dirID: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7025, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) dirID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `IdentifyFolder`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IdentifyFolder(vRefNum: INTEGER, dirID: i32, foldType: *mut FolderType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IdentifyFolder")] fn IdentifyFolder(vRefNum: INTEGER, dirID: i32, foldType: *mut FolderType) -> u32; }
    let __r = IdentifyFolder(vRefNum, dirID, foldType);
    __r as OSErr
}
/// `IdentifyFolder`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IdentifyFolder(vRefNum: INTEGER, dirID: i32, foldType: *mut FolderType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701F, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) dirID as u32,
        a2 = in(reg) foldType as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddFolderRouting`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddFolderRouting(fileType: OSType, routeFromFolder: FolderType, routeToFolder: FolderType, flags: RoutingFlags, replaceFlag: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddFolderRouting")] fn AddFolderRouting(fileType: OSType, routeFromFolder: FolderType, routeToFolder: FolderType, flags: RoutingFlags, replaceFlag: Boolean) -> u32; }
    let __r = AddFolderRouting(fileType, routeFromFolder, routeToFolder, flags, replaceFlag);
    __r as OSErr
}
/// `AddFolderRouting`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddFolderRouting(fileType: OSType, routeFromFolder: FolderType, routeToFolder: FolderType, flags: RoutingFlags, replaceFlag: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.b {a4}, -(%sp)",
        ".short 0x7026, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileType as u32,
        a1 = in(reg) routeFromFolder as u32,
        a2 = in(reg) routeToFolder as u32,
        a3 = in(reg) flags as u32,
        a4 = in(reg_data) replaceFlag as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveFolderRouting`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveFolderRouting(fileType: OSType, routeFromFolder: FolderType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveFolderRouting")] fn RemoveFolderRouting(fileType: OSType, routeFromFolder: FolderType) -> u32; }
    let __r = RemoveFolderRouting(fileType, routeFromFolder);
    __r as OSErr
}
/// `RemoveFolderRouting`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveFolderRouting(fileType: OSType, routeFromFolder: FolderType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7027, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileType as u32,
        a1 = in(reg) routeFromFolder as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindFolderRouting`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindFolderRouting(fileType: OSType, routeFromFolder: FolderType, routeToFolder: *mut FolderType, flags: *mut RoutingFlags) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindFolderRouting")] fn FindFolderRouting(fileType: OSType, routeFromFolder: FolderType, routeToFolder: *mut FolderType, flags: *mut RoutingFlags) -> u32; }
    let __r = FindFolderRouting(fileType, routeFromFolder, routeToFolder, flags);
    __r as OSErr
}
/// `FindFolderRouting`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindFolderRouting(fileType: OSType, routeFromFolder: FolderType, routeToFolder: *mut FolderType, flags: *mut RoutingFlags) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7022, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fileType as u32,
        a1 = in(reg) routeFromFolder as u32,
        a2 = in(reg) routeToFolder as usize as u32,
        a3 = in(reg) flags as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFolderRoutings`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFolderRoutings(requestedRoutingCount: UInt32, totalRoutingCount: *mut UInt32, routingSize: Size, theRoutings: *mut FolderRouting) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFolderRoutings")] fn GetFolderRoutings(requestedRoutingCount: UInt32, totalRoutingCount: *mut UInt32, routingSize: Size, theRoutings: *mut FolderRouting) -> u32; }
    let __r = GetFolderRoutings(requestedRoutingCount, totalRoutingCount, routingSize, theRoutings);
    __r as OSErr
}
/// `GetFolderRoutings`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetFolderRoutings(requestedRoutingCount: UInt32, totalRoutingCount: *mut UInt32, routingSize: Size, theRoutings: *mut FolderRouting) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x701E, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) requestedRoutingCount as u32,
        a1 = in(reg) totalRoutingCount as usize as u32,
        a2 = in(reg) routingSize as u32,
        a3 = in(reg) theRoutings as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FolderManagerRegisterNotificationProc`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FolderManagerRegisterNotificationProc(notificationProc: FolderManagerNotificationUPP, refCon: *mut c_void, options: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FolderManagerRegisterNotificationProc")] fn FolderManagerRegisterNotificationProc(notificationProc: FolderManagerNotificationUPP, refCon: *mut c_void, options: UInt32) -> u32; }
    let __r = FolderManagerRegisterNotificationProc(notificationProc, refCon, options);
    __r as OSErr
}
/// `FolderManagerRegisterNotificationProc`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FolderManagerRegisterNotificationProc(notificationProc: FolderManagerNotificationUPP, refCon: *mut c_void, options: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x062F, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) notificationProc as usize as u32,
        a1 = in(reg) refCon as usize as u32,
        a2 = in(reg) options as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FolderManagerUnregisterNotificationProc`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FolderManagerUnregisterNotificationProc(notificationProc: FolderManagerNotificationUPP, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FolderManagerUnregisterNotificationProc")] fn FolderManagerUnregisterNotificationProc(notificationProc: FolderManagerNotificationUPP, refCon: *mut c_void) -> u32; }
    let __r = FolderManagerUnregisterNotificationProc(notificationProc, refCon);
    __r as OSErr
}
/// `FolderManagerUnregisterNotificationProc`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FolderManagerUnregisterNotificationProc(notificationProc: FolderManagerNotificationUPP, refCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0430, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) notificationProc as usize as u32,
        a1 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ResolveAliasWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ResolveAliasWithMountFlags(fromFile: *const FSSpec, alias: AliasHandle, target: *mut FSSpec, wasChanged: *mut Boolean, mountFlags: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ResolveAliasWithMountFlags")] fn ResolveAliasWithMountFlags(fromFile: *const FSSpec, alias: AliasHandle, target: *mut FSSpec, wasChanged: *mut Boolean, mountFlags: u32) -> u32; }
    let __r = ResolveAliasWithMountFlags(fromFile, alias, target, wasChanged, mountFlags);
    __r as OSErr
}
/// `ResolveAliasWithMountFlags`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ResolveAliasWithMountFlags(fromFile: *const FSSpec, alias: AliasHandle, target: *mut FSSpec, wasChanged: *mut Boolean, mountFlags: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x702B, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) alias as usize as u32,
        a2 = in(reg) target as usize as u32,
        a3 = in(reg) wasChanged as usize as u32,
        a4 = in(reg) mountFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FolderManagerRegisterCallNotificationProcs`, from the SDK's `AliasMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FolderManagerRegisterCallNotificationProcs")] pub fn FolderManagerRegisterCallNotificationProcs(message: OSType, arg: *mut c_void, options: UInt32) -> OSStatus;
}
/// `FolderManagerRegisterCallNotificationProcs`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FolderManagerRegisterCallNotificationProcs(message: OSType, arg: *mut c_void, options: UInt32) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0631, 0xA823",
        "move.l (%sp)+, %d0",
        a0 = in(reg) message as u32,
        a1 = in(reg) arg as usize as u32,
        a2 = in(reg) options as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegisterAppearanceClient`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegisterAppearanceClient")] pub fn RegisterAppearanceClient() -> OSStatus;
}
/// `RegisterAppearanceClient`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RegisterAppearanceClient() -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7015, 0xAA74",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnregisterAppearanceClient`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnregisterAppearanceClient")] pub fn UnregisterAppearanceClient() -> OSStatus;
}
/// `UnregisterAppearanceClient`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnregisterAppearanceClient() -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7016, 0xAA74",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemePen`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemePen")] pub fn SetThemePen(inBrush: ThemeBrush, inDepth: SInt16, inIsColorDevice: Boolean) -> OSStatus;
}
/// `SetThemePen`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThemePen(inBrush: ThemeBrush, inDepth: SInt16, inIsColorDevice: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x7001, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inBrush as u16,
        a1 = in(reg) inDepth as u16,
        a2 = in(reg_data) inIsColorDevice as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemeBackground`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemeBackground")] pub fn SetThemeBackground(inBrush: ThemeBrush, inDepth: SInt16, inIsColorDevice: Boolean) -> OSStatus;
}
/// `SetThemeBackground`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThemeBackground(inBrush: ThemeBrush, inDepth: SInt16, inIsColorDevice: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x7002, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inBrush as u16,
        a1 = in(reg) inDepth as u16,
        a2 = in(reg_data) inIsColorDevice as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemeTextColor`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemeTextColor")] pub fn SetThemeTextColor(inColor: ThemeTextColor, inDepth: SInt16, inIsColorDevice: Boolean) -> OSStatus;
}
/// `SetThemeTextColor`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThemeTextColor(inColor: ThemeTextColor, inDepth: SInt16, inIsColorDevice: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x7003, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inColor as u16,
        a1 = in(reg) inDepth as u16,
        a2 = in(reg_data) inIsColorDevice as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemeWindowBackground`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemeWindowBackground")] pub fn SetThemeWindowBackground(inWindow: WindowRef, inBrush: ThemeBrush, inUpdate: Boolean) -> OSStatus;
}
/// `SetThemeWindowBackground`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetThemeWindowBackground(inWindow: WindowRef, inBrush: ThemeBrush, inUpdate: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x7004, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inWindow as usize as u32,
        a1 = in(reg) inBrush as u16,
        a2 = in(reg_data) inUpdate as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeWindowHeader`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeWindowHeader")] pub fn DrawThemeWindowHeader(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeWindowHeader`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeWindowHeader(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7005, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeWindowListViewHeader`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeWindowListViewHeader")] pub fn DrawThemeWindowListViewHeader(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeWindowListViewHeader`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeWindowListViewHeader(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7006, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemePlacard`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemePlacard")] pub fn DrawThemePlacard(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemePlacard`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemePlacard(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7007, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeEditTextFrame`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeEditTextFrame")] pub fn DrawThemeEditTextFrame(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeEditTextFrame`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeEditTextFrame(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7009, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeListBoxFrame`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeListBoxFrame")] pub fn DrawThemeListBoxFrame(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeListBoxFrame`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeListBoxFrame(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700A, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeFocusRect`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeFocusRect")] pub fn DrawThemeFocusRect(inRect: *const Rect, inHasFocus: Boolean) -> OSStatus;
}
/// `DrawThemeFocusRect`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeFocusRect(inRect: *const Rect, inHasFocus: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x700B, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg_data) inHasFocus as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemePrimaryGroup`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemePrimaryGroup")] pub fn DrawThemePrimaryGroup(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemePrimaryGroup`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemePrimaryGroup(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700C, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeSecondaryGroup`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeSecondaryGroup")] pub fn DrawThemeSecondaryGroup(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeSecondaryGroup`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeSecondaryGroup(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700D, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeSeparator`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeSeparator")] pub fn DrawThemeSeparator(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeSeparator`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeSeparator(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700E, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeModelessDialogFrame`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeModelessDialogFrame")] pub fn DrawThemeModelessDialogFrame(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}
/// `DrawThemeModelessDialogFrame`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeModelessDialogFrame(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7008, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeGenericWell`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeGenericWell")] pub fn DrawThemeGenericWell(inRect: *const Rect, inState: ThemeDrawState, inFillCenter: Boolean) -> OSStatus;
}
/// `DrawThemeGenericWell`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeGenericWell(inRect: *const Rect, inState: ThemeDrawState, inFillCenter: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x7022, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRect as usize as u32,
        a1 = in(reg) inState as u32,
        a2 = in(reg_data) inFillCenter as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeFocusRegion`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeFocusRegion")] pub fn DrawThemeFocusRegion(inRegion: RgnHandle, inHasFocus: Boolean) -> OSStatus;
}
/// `DrawThemeFocusRegion`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeFocusRegion(inRegion: RgnHandle, inHasFocus: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7023, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inRegion as usize as u32,
        a1 = in(reg_data) inHasFocus as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

/// `IsThemeInColor`, from the SDK's `Appearance`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsThemeInColor(inDepth: SInt16, inIsColorDevice: Boolean) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsThemeInColor")] fn IsThemeInColor(inDepth: SInt16, inIsColorDevice: Boolean) -> u32; }
    let __r = IsThemeInColor(inDepth, inIsColorDevice);
    __r as Boolean
}
/// `IsThemeInColor`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsThemeInColor(inDepth: SInt16, inIsColorDevice: Boolean) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7024, 0xAA74",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inDepth as u16,
        a1 = in(reg_data) inIsColorDevice as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeAccentColors`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeAccentColors")] pub fn GetThemeAccentColors(outColors: *mut CTabHandle) -> OSStatus;
}
/// `GetThemeAccentColors`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThemeAccentColors(outColors: *mut CTabHandle) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7025, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) outColors as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeMenuBarBackground`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeMenuBarBackground")] pub fn DrawThemeMenuBarBackground(inBounds: *const Rect, inState: ThemeMenuBarState, inAttributes: UInt32) -> OSStatus;
}
/// `DrawThemeMenuBarBackground`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeMenuBarBackground(inBounds: *const Rect, inState: ThemeMenuBarState, inAttributes: UInt32) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7018, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inBounds as usize as u32,
        a1 = in(reg) inState as u16,
        a2 = in(reg) inAttributes as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeMenuTitle`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeMenuTitle")] pub fn DrawThemeMenuTitle(inMenuBarRect: *const Rect, inTitleRect: *const Rect, inState: ThemeMenuState, inAttributes: UInt32, inTitleProc: MenuTitleDrawingUPP, inTitleData: UInt32) -> OSStatus;
}
/// `DrawThemeMenuTitle`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeMenuTitle(inMenuBarRect: *const Rect, inTitleRect: *const Rect, inState: ThemeMenuState, inAttributes: UInt32, inTitleProc: MenuTitleDrawingUPP, inTitleData: UInt32) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7019, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inMenuBarRect as usize as u32,
        a1 = in(reg) inTitleRect as usize as u32,
        a2 = in(reg) inState as u16,
        a3 = in(reg) inAttributes as u32,
        a4 = in(reg) inTitleProc as usize as u32,
        a5 = in(reg) inTitleData as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeMenuBarHeight`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeMenuBarHeight")] pub fn GetThemeMenuBarHeight(outHeight: *mut SInt16) -> OSStatus;
}
/// `GetThemeMenuBarHeight`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThemeMenuBarHeight(outHeight: *mut SInt16) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701A, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) outHeight as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeMenuBackground`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeMenuBackground")] pub fn DrawThemeMenuBackground(inMenuRect: *const Rect, inMenuType: ThemeMenuType) -> OSStatus;
}
/// `DrawThemeMenuBackground`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeMenuBackground(inMenuRect: *const Rect, inMenuType: ThemeMenuType) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x701B, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inMenuRect as usize as u32,
        a1 = in(reg) inMenuType as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeMenuBackgroundRegion`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeMenuBackgroundRegion")] pub fn GetThemeMenuBackgroundRegion(inMenuRect: *const Rect, menuType: ThemeMenuType, region: RgnHandle) -> OSStatus;
}
/// `GetThemeMenuBackgroundRegion`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThemeMenuBackgroundRegion(inMenuRect: *const Rect, menuType: ThemeMenuType, region: RgnHandle) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701C, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inMenuRect as usize as u32,
        a1 = in(reg) menuType as u16,
        a2 = in(reg) region as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeMenuItem`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeMenuItem")] pub fn DrawThemeMenuItem(inMenuRect: *const Rect, inItemRect: *const Rect, inVirtualMenuTop: SInt16, inVirtualMenuBottom: SInt16, inState: ThemeMenuState, inItemType: ThemeMenuItemType, inDrawProc: MenuItemDrawingUPP, inUserData: UInt32) -> OSStatus;
}
/// `DrawThemeMenuItem`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeMenuItem(inMenuRect: *const Rect, inItemRect: *const Rect, inVirtualMenuTop: SInt16, inVirtualMenuBottom: SInt16, inState: ThemeMenuState, inItemType: ThemeMenuItemType, inDrawProc: MenuItemDrawingUPP, inUserData: UInt32) -> OSStatus {
    let __a: [u32; 8] = [inMenuRect as usize as u32, inItemRect as usize as u32, inVirtualMenuTop as i32 as u32, inVirtualMenuBottom as i32 as u32, inState as u32, inItemType as u32, inDrawProc as usize as u32, inUserData as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x701D, 0xAA74",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeMenuSeparator`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeMenuSeparator")] pub fn DrawThemeMenuSeparator(inItemRect: *const Rect) -> OSStatus;
}
/// `DrawThemeMenuSeparator`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawThemeMenuSeparator(inItemRect: *const Rect) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701E, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inItemRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeMenuSeparatorHeight`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeMenuSeparatorHeight")] pub fn GetThemeMenuSeparatorHeight(outHeight: *mut SInt16) -> OSStatus;
}
/// `GetThemeMenuSeparatorHeight`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThemeMenuSeparatorHeight(outHeight: *mut SInt16) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701F, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) outHeight as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeMenuItemExtra`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeMenuItemExtra")] pub fn GetThemeMenuItemExtra(inItemType: ThemeMenuItemType, outHeight: *mut SInt16, outWidth: *mut SInt16) -> OSStatus;
}
/// `GetThemeMenuItemExtra`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThemeMenuItemExtra(inItemType: ThemeMenuItemType, outHeight: *mut SInt16, outWidth: *mut SInt16) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7020, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inItemType as u16,
        a1 = in(reg) outHeight as usize as u32,
        a2 = in(reg) outWidth as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeMenuTitleExtra`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeMenuTitleExtra")] pub fn GetThemeMenuTitleExtra(outWidth: *mut SInt16, inIsSquished: Boolean) -> OSStatus;
}
/// `GetThemeMenuTitleExtra`, from the SDK's `Appearance`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetThemeMenuTitleExtra(outWidth: *mut SInt16, inIsSquished: Boolean) -> OSStatus {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x7021, 0xAA74",
        "move.l (%sp)+, %d0",
        a0 = in(reg) outWidth as usize as u32,
        a1 = in(reg_data) inIsSquished as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSStatus
}

/// `IsAppearanceClient`, from the SDK's `Appearance`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsAppearanceClient(process: *const ProcessSerialNumber) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsAppearanceClient")] fn IsAppearanceClient(process: *const ProcessSerialNumber) -> u32; }
    let __r = IsAppearanceClient(process);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeDrawingState`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeDrawingState")] pub fn GetThemeDrawingState(outState: *mut ThemeDrawingState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemeDrawingState`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemeDrawingState")] pub fn SetThemeDrawingState(inState: ThemeDrawingState, inDisposeNow: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeThemeDrawingState`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeThemeDrawingState")] pub fn DisposeThemeDrawingState(inState: ThemeDrawingState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NormalizeThemeDrawingState`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NormalizeThemeDrawingState")] pub fn NormalizeThemeDrawingState() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTextColor`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTextColor")] pub fn GetThemeTextColor(inColor: ThemeTextColor, inDepth: SInt16, inColorDev: Boolean, outColor: *mut RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeBrushAsColor`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeBrushAsColor")] pub fn GetThemeBrushAsColor(inBrush: ThemeBrush, inDepth: SInt16, inColorDev: Boolean, outColor: *mut RGBColor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ApplyThemeBackground`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ApplyThemeBackground")] pub fn ApplyThemeBackground(inKind: ThemeBackgroundKind, bounds: *const Rect, inState: ThemeDrawState, inDepth: SInt16, inColorDev: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemeTextColorForWindow`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemeTextColorForWindow")] pub fn SetThemeTextColorForWindow(inWindow: WindowRef, isActive: Boolean, depth: SInt16, isColorDev: Boolean) -> OSStatus;
}

/// `IsValidAppearanceFileType`, from the SDK's `Appearance`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsValidAppearanceFileType(fileType: OSType) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsValidAppearanceFileType")] fn IsValidAppearanceFileType(fileType: OSType) -> u32; }
    let __r = IsValidAppearanceFileType(fileType);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeFont`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeFont")] pub fn GetThemeFont(inFontID: ThemeFontID, inScript: ScriptCode, outFontName: *mut Byte, outFontSize: *mut SInt16, outStyle: *mut Style) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UseThemeFont`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UseThemeFont")] pub fn UseThemeFont(inFontID: ThemeFontID, inScript: ScriptCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeTabPane`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeTabPane")] pub fn DrawThemeTabPane(inRect: *const Rect, inState: ThemeDrawState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeTab`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeTab")] pub fn DrawThemeTab(inRect: *const Rect, inStyle: ThemeTabStyle, inDirection: ThemeTabDirection, labelProc: ThemeTabTitleDrawUPP, userData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTabRegion`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTabRegion")] pub fn GetThemeTabRegion(inRect: *const Rect, inStyle: ThemeTabStyle, inDirection: ThemeTabDirection, ioRgn: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetThemeCursor`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetThemeCursor")] pub fn SetThemeCursor(inCursor: ThemeCursor) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetAnimatedThemeCursor`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetAnimatedThemeCursor")] pub fn SetAnimatedThemeCursor(inCursor: ThemeCursor, inAnimationStep: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeScrollBarThumbStyle`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeScrollBarThumbStyle")] pub fn GetThemeScrollBarThumbStyle(outStyle: *mut ThemeScrollBarThumbStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeScrollBarArrowStyle`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeScrollBarArrowStyle")] pub fn GetThemeScrollBarArrowStyle(outStyle: *mut ThemeScrollBarArrowStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeCheckBoxStyle`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeCheckBoxStyle")] pub fn GetThemeCheckBoxStyle(outStyle: *mut ThemeCheckBoxStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeScrollBarArrows`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeScrollBarArrows")] pub fn DrawThemeScrollBarArrows(bounds: *const Rect, enableState: ThemeTrackEnableState, pressState: ThemeTrackPressState, isHoriz: Boolean, trackBounds: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeScrollBarTrackRect`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeScrollBarTrackRect")] pub fn GetThemeScrollBarTrackRect(bounds: *const Rect, enableState: ThemeTrackEnableState, pressState: ThemeTrackPressState, isHoriz: Boolean, trackBounds: *mut Rect) -> OSStatus;
}

/// `HitTestThemeScrollBarArrows`, from the SDK's `Appearance`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HitTestThemeScrollBarArrows(scrollBarBounds: *const Rect, enableState: ThemeTrackEnableState, pressState: ThemeTrackPressState, isHoriz: Boolean, ptHit: Point, trackBounds: *mut Rect, partcode: *mut ControlPartCode) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HitTestThemeScrollBarArrows")] fn HitTestThemeScrollBarArrows(scrollBarBounds: *const Rect, enableState: ThemeTrackEnableState, pressState: ThemeTrackPressState, isHoriz: Boolean, ptHit: Point, trackBounds: *mut Rect, partcode: *mut ControlPartCode) -> u32; }
    let __r = HitTestThemeScrollBarArrows(scrollBarBounds, enableState, pressState, isHoriz, ptHit, trackBounds, partcode);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTrackBounds`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTrackBounds")] pub fn GetThemeTrackBounds(drawInfo: *const ThemeTrackDrawInfo, bounds: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTrackThumbRgn`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTrackThumbRgn")] pub fn GetThemeTrackThumbRgn(drawInfo: *const ThemeTrackDrawInfo, thumbRgn: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTrackDragRect`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTrackDragRect")] pub fn GetThemeTrackDragRect(drawInfo: *const ThemeTrackDrawInfo, dragRect: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeTrack`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeTrack")] pub fn DrawThemeTrack(drawInfo: *const ThemeTrackDrawInfo, rgnGhost: RgnHandle, eraseProc: ThemeEraseUPP, eraseData: UInt32) -> OSStatus;
}

/// `HitTestThemeTrack`, from the SDK's `Appearance`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HitTestThemeTrack(drawInfo: *const ThemeTrackDrawInfo, mousePoint: Point, partHit: *mut AppearancePartCode) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HitTestThemeTrack")] fn HitTestThemeTrack(drawInfo: *const ThemeTrackDrawInfo, mousePoint: Point, partHit: *mut AppearancePartCode) -> u32; }
    let __r = HitTestThemeTrack(drawInfo, mousePoint, partHit);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTrackLiveValue`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTrackLiveValue")] pub fn GetThemeTrackLiveValue(drawInfo: *const ThemeTrackDrawInfo, relativePosition: SInt32, value: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeTrackTickMarks`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeTrackTickMarks")] pub fn DrawThemeTrackTickMarks(drawInfo: *const ThemeTrackDrawInfo, numTicks: ItemCount, eraseProc: ThemeEraseUPP, eraseData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTrackThumbPositionFromOffset`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTrackThumbPositionFromOffset")] pub fn GetThemeTrackThumbPositionFromOffset(drawInfo: *const ThemeTrackDrawInfo, thumbOffset: Point, relativePosition: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeTrackThumbPositionFromRegion`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeTrackThumbPositionFromRegion")] pub fn GetThemeTrackThumbPositionFromRegion(drawInfo: *const ThemeTrackDrawInfo, thumbRgn: RgnHandle, relativePosition: *mut SInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeChasingArrows`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeChasingArrows")] pub fn DrawThemeChasingArrows(bounds: *const Rect, index: UInt32, state: ThemeDrawState, eraseProc: ThemeEraseUPP, eraseData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemePopupArrow`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemePopupArrow")] pub fn DrawThemePopupArrow(bounds: *const Rect, orientation: ThemeArrowOrientation, size: ThemePopupArrowSize, state: ThemeDrawState, eraseProc: ThemeEraseUPP, eraseData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeStandaloneGrowBox`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeStandaloneGrowBox")] pub fn DrawThemeStandaloneGrowBox(origin: Point, growDirection: ThemeGrowDirection, isSmall: Boolean, state: ThemeDrawState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeStandaloneNoGrowBox`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeStandaloneNoGrowBox")] pub fn DrawThemeStandaloneNoGrowBox(origin: Point, growDirection: ThemeGrowDirection, isSmall: Boolean, state: ThemeDrawState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeStandaloneGrowBoxBounds`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeStandaloneGrowBoxBounds")] pub fn GetThemeStandaloneGrowBoxBounds(origin: Point, growDirection: ThemeGrowDirection, isSmall: Boolean, bounds: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeTickMark`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeTickMark")] pub fn DrawThemeTickMark(bounds: *const Rect, state: ThemeDrawState) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeButton`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeButton")] pub fn DrawThemeButton(inBounds: *const Rect, inKind: ThemeButtonKind, inNewInfo: *const ThemeButtonDrawInfo, inPrevInfo: *const ThemeButtonDrawInfo, inEraseProc: ThemeEraseUPP, inLabelProc: ThemeButtonDrawUPP, inUserData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeButtonRegion`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeButtonRegion")] pub fn GetThemeButtonRegion(inBounds: *const Rect, inKind: ThemeButtonKind, inNewInfo: *const ThemeButtonDrawInfo, outRegion: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeButtonContentBounds`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeButtonContentBounds")] pub fn GetThemeButtonContentBounds(inBounds: *const Rect, inKind: ThemeButtonKind, inDrawInfo: *const ThemeButtonDrawInfo, outBounds: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeButtonBackgroundBounds`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeButtonBackgroundBounds")] pub fn GetThemeButtonBackgroundBounds(inBounds: *const Rect, inKind: ThemeButtonKind, inDrawInfo: *const ThemeButtonDrawInfo, outBounds: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PlayThemeSound`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlayThemeSound")] pub fn PlayThemeSound(kind: ThemeSoundKind) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BeginThemeDragSound`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BeginThemeDragSound")] pub fn BeginThemeDragSound(kind: ThemeDragSoundKind) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EndThemeDragSound`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndThemeDragSound")] pub fn EndThemeDragSound() -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeWindowFrame`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeWindowFrame")] pub fn DrawThemeWindowFrame(flavor: ThemeWindowType, contRect: *const Rect, state: ThemeDrawState, metrics: *const ThemeWindowMetrics, attributes: ThemeWindowAttributes, titleProc: WindowTitleDrawingUPP, titleData: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeTitleBarWidget`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeTitleBarWidget")] pub fn DrawThemeTitleBarWidget(flavor: ThemeWindowType, contRect: *const Rect, state: ThemeDrawState, metrics: *const ThemeWindowMetrics, attributes: ThemeWindowAttributes, widget: ThemeTitleBarWidget) -> OSStatus;
}

/// `GetThemeWindowRegionHit`, from the SDK's `Appearance`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetThemeWindowRegionHit(flavor: ThemeWindowType, inContRect: *const Rect, state: ThemeDrawState, metrics: *const ThemeWindowMetrics, inAttributes: ThemeWindowAttributes, inPoint: Point, outRegionHit: *mut WindowRegionCode) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeWindowRegionHit")] fn GetThemeWindowRegionHit(flavor: ThemeWindowType, inContRect: *const Rect, state: ThemeDrawState, metrics: *const ThemeWindowMetrics, inAttributes: ThemeWindowAttributes, inPoint: Point, outRegionHit: *mut WindowRegionCode) -> u32; }
    let __r = GetThemeWindowRegionHit(flavor, inContRect, state, metrics, inAttributes, inPoint, outRegionHit);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetThemeWindowRegion`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetThemeWindowRegion")] pub fn GetThemeWindowRegion(flavor: ThemeWindowType, contRect: *const Rect, state: ThemeDrawState, metrics: *const ThemeWindowMetrics, attributes: ThemeWindowAttributes, winRegion: WindowRegionCode, rgn: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DrawThemeScrollBarDelimiters`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawThemeScrollBarDelimiters")] pub fn DrawThemeScrollBarDelimiters(flavor: ThemeWindowType, inContRect: *const Rect, state: ThemeDrawState, attributes: ThemeWindowAttributes) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IterateThemes`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IterateThemes")] pub fn IterateThemes(inProc: ThemeIteratorUPP, inUserData: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTheme`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTheme")] pub fn GetTheme(ioCollection: Collection) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTheme`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTheme")] pub fn SetTheme(ioCollection: Collection) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstallWindowContentPaintProc`, from the SDK's `Appearance`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstallWindowContentPaintProc")] pub fn InstallWindowContentPaintProc(window: WindowRef, paintProc: WindowPaintUPP, options: WindowPaintProcOptions, refCon: *mut c_void) -> OSStatus;
}

/// `_AE_hdlr_table_alloc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_table_alloc(table_return: *mut AE_hdlr_table_h, system_zone: u8, imports: *const c_void, sizes: i32, capacity_hint: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x092E, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) table_return as usize as u32,
        a1 = in(reg_data) system_zone as u8,
        a2 = in(reg) imports as usize as u32,
        a3 = in(reg) sizes as u32,
        a4 = in(reg) capacity_hint as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `_AE_hdlr_table_free`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_table_free(imports: *const c_void, table: *mut AE_hdlr_table_h) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x042F, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) imports as usize as u32,
        a1 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `_AE_hdlr_install_unique`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_install_unique(hdlr: *mut AE_hdlr_t, key: *mut AE_hdlr_selector_t, imports: *const c_void, table: AE_hdlr_table_h) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0830, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) hdlr as usize as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) imports as usize as u32,
        a3 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `_AE_hdlr_install`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_install(hdlr: *mut AE_hdlr_t, key: *mut AE_hdlr_selector_t, imports: *const c_void, table: AE_hdlr_table_h) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0831, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) hdlr as usize as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) imports as usize as u32,
        a3 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `_AE_hdlr_delete`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_delete(key: *mut AE_hdlr_selector_t, imports: *const c_void, table: AE_hdlr_table_h) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0632, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) key as usize as u32,
        a1 = in(reg) imports as usize as u32,
        a2 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `_AE_hdlr_lookup`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_lookup(result: *mut AE_hdlr_t, key: *mut AE_hdlr_selector_t, imports: *const c_void, table: AE_hdlr_table_h) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0833, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) result as usize as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) imports as usize as u32,
        a3 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `_AE_hdlr_get_key`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn _AE_hdlr_get_key(key: *mut AE_hdlr_selector_t, index: i32, imports: *const c_void, table: AE_hdlr_table_h) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0834, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) key as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) imports as usize as u32,
        a3 = in(reg) table as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetCoercionHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetCoercionHandler(from_type: DescType, to_type: DescType, hdlr_out: *mut AECoerceDescUPP, refcon_out: *mut i32, from_type_is_desc_p_out: *mut Boolean, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetCoercionHandler")] fn AEGetCoercionHandler(from_type: DescType, to_type: DescType, hdlr_out: *mut AECoerceDescUPP, refcon_out: *mut i32, from_type_is_desc_p_out: *mut Boolean, system_handler_p: Boolean) -> u32; }
    let __r = AEGetCoercionHandler(from_type, to_type, hdlr_out, refcon_out, from_type_is_desc_p_out, system_handler_p);
    __r as OSErr
}
/// `AEGetCoercionHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetCoercionHandler(from_type: DescType, to_type: DescType, hdlr_out: *mut AECoerceDescUPP, refcon_out: *mut i32, from_type_is_desc_p_out: *mut Boolean, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.b {a5}, -(%sp)",
        ".short 0x303C, 0x0B24, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) from_type as u32,
        a1 = in(reg) to_type as u32,
        a2 = in(reg) hdlr_out as usize as u32,
        a3 = in(reg) refcon_out as usize as u32,
        a4 = in(reg) from_type_is_desc_p_out as usize as u32,
        a5 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AECreateDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECreateDesc(type_: DescType, data: *const c_void, data_size: Size, desc_out: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECreateDesc")] fn AECreateDesc(type_: DescType, data: *const c_void, data_size: Size, desc_out: *mut AEDesc) -> u32; }
    let __r = AECreateDesc(type_, data, data_size, desc_out);
    __r as OSErr
}
/// `AECreateDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECreateDesc(type_: DescType, data: *const c_void, data_size: Size, desc_out: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0825, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) type_ as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) data_size as u32,
        a3 = in(reg) desc_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEDisposeDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEDisposeDesc(desc: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEDisposeDesc")] fn AEDisposeDesc(desc: *mut AEDesc) -> u32; }
    let __r = AEDisposeDesc(desc);
    __r as OSErr
}
/// `AEDisposeDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEDisposeDesc(desc: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0204, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AECoerceDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECoerceDesc(desc: *mut AEDesc, result_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECoerceDesc")] fn AECoerceDesc(desc: *mut AEDesc, result_type: DescType, desc_out: *mut AEDesc) -> u32; }
    let __r = AECoerceDesc(desc, result_type, desc_out);
    __r as OSErr
}
/// `AECoerceDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECoerceDesc(desc: *mut AEDesc, result_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0603, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) result_type as u32,
        a2 = in(reg) desc_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetParamPtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetParamPtr(record: *mut AERecord, keyword: AEKeyword, desired_type: DescType, type_out: *mut DescType, data: Ptr, max_size: Size, size_out: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetParamPtr")] fn AEGetParamPtr(record: *mut AERecord, keyword: AEKeyword, desired_type: DescType, type_out: *mut DescType, data: Ptr, max_size: Size, size_out: *mut Size) -> u32; }
    let __r = AEGetParamPtr(record, keyword, desired_type, type_out, data, max_size, size_out);
    __r as OSErr
}
/// `AEGetParamPtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetParamPtr(record: *mut AERecord, keyword: AEKeyword, desired_type: DescType, type_out: *mut DescType, data: Ptr, max_size: Size, size_out: *mut Size) -> OSErr {
    let __a: [u32; 7] = [record as usize as u32, keyword as u32, desired_type as u32, type_out as usize as u32, data as usize as u32, max_size as u32, size_out as usize as u32];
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
        ".short 0x303C, 0x0E11, 0xA816",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetParamDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetParamDesc(record: *mut AERecord, keyword: AEKeyword, desired_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetParamDesc")] fn AEGetParamDesc(record: *mut AERecord, keyword: AEKeyword, desired_type: DescType, desc_out: *mut AEDesc) -> u32; }
    let __r = AEGetParamDesc(record, keyword, desired_type, desc_out);
    __r as OSErr
}
/// `AEGetParamDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetParamDesc(record: *mut AERecord, keyword: AEKeyword, desired_type: DescType, desc_out: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0812, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) record as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) desired_type as u32,
        a3 = in(reg) desc_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutParamPtr`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutParamPtr(record: *mut AERecord, keyword: AEKeyword, type_: DescType, data: *const c_void, data_size: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutParamPtr")] fn AEPutParamPtr(record: *mut AERecord, keyword: AEKeyword, type_: DescType, data: *const c_void, data_size: Size) -> u32; }
    let __r = AEPutParamPtr(record, keyword, type_, data, data_size);
    __r as OSErr
}
/// `AEPutParamPtr`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutParamPtr(record: *mut AERecord, keyword: AEKeyword, type_: DescType, data: *const c_void, data_size: Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x303C, 0x0A0F, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) record as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) type_ as u32,
        a3 = in(reg) data as usize as u32,
        a4 = in(reg) data_size as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEPutParamDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEPutParamDesc(record: *mut AERecord, keyword: AEKeyword, desc: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEPutParamDesc")] fn AEPutParamDesc(record: *mut AERecord, keyword: AEKeyword, desc: *mut AEDesc) -> u32; }
    let __r = AEPutParamDesc(record, keyword, desc);
    __r as OSErr
}
/// `AEPutParamDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEPutParamDesc(record: *mut AERecord, keyword: AEKeyword, desc: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0610, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) record as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) desc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESizeOfParam`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESizeOfParam(record: *mut AERecord, keyword: AEKeyword, type_out: *mut DescType, size_out: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESizeOfParam")] fn AESizeOfParam(record: *mut AERecord, keyword: AEKeyword, type_out: *mut DescType, size_out: *mut Size) -> u32; }
    let __r = AESizeOfParam(record, keyword, type_out, size_out);
    __r as OSErr
}
/// `AESizeOfParam`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESizeOfParam(record: *mut AERecord, keyword: AEKeyword, type_out: *mut DescType, size_out: *mut Size) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0829, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) record as usize as u32,
        a1 = in(reg) keyword as u32,
        a2 = in(reg) type_out as usize as u32,
        a3 = in(reg) size_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESetInteractionAllowed`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESetInteractionAllowed(level: AEInteractionAllowed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESetInteractionAllowed")] fn AESetInteractionAllowed(level: AEInteractionAllowed) -> u32; }
    let __r = AESetInteractionAllowed(level);
    __r as OSErr
}
/// `AESetInteractionAllowed`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESetInteractionAllowed(level: AEInteractionAllowed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.b {a0}, -(%sp)",
        ".short 0x303C, 0x011E, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg_data) level as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEResetTimer`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEResetTimer(evt: *mut AppleEvent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEResetTimer")] fn AEResetTimer(evt: *mut AppleEvent) -> u32; }
    let __r = AEResetTimer(evt);
    __r as OSErr
}
/// `AEResetTimer`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEResetTimer(evt: *mut AppleEvent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0219, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetTheCurrentEvent(return_evt: *mut AppleEvent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetTheCurrentEvent")] fn AEGetTheCurrentEvent(return_evt: *mut AppleEvent) -> u32; }
    let __r = AEGetTheCurrentEvent(return_evt);
    __r as OSErr
}
/// `AEGetTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetTheCurrentEvent(return_evt: *mut AppleEvent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x021A, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) return_evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESetTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESetTheCurrentEvent(evt: *mut AppleEvent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESetTheCurrentEvent")] fn AESetTheCurrentEvent(evt: *mut AppleEvent) -> u32; }
    let __r = AESetTheCurrentEvent(evt);
    __r as OSErr
}
/// `AESetTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESetTheCurrentEvent(evt: *mut AppleEvent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x022C, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESuspendTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESuspendTheCurrentEvent(evt: *mut AppleEvent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESuspendTheCurrentEvent")] fn AESuspendTheCurrentEvent(evt: *mut AppleEvent) -> u32; }
    let __r = AESuspendTheCurrentEvent(evt);
    __r as OSErr
}
/// `AESuspendTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESuspendTheCurrentEvent(evt: *mut AppleEvent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x022B, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEResumeTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEResumeTheCurrentEvent(evt: *mut AppleEvent, reply: *mut AppleEvent, dispatcher: AEEventHandlerUPP, refcon: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEResumeTheCurrentEvent")] fn AEResumeTheCurrentEvent(evt: *mut AppleEvent, reply: *mut AppleEvent, dispatcher: AEEventHandlerUPP, refcon: i32) -> u32; }
    let __r = AEResumeTheCurrentEvent(evt, reply, dispatcher, refcon);
    __r as OSErr
}
/// `AEResumeTheCurrentEvent`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEResumeTheCurrentEvent(evt: *mut AppleEvent, reply: *mut AppleEvent, dispatcher: AEEventHandlerUPP, refcon: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0818, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) evt as usize as u32,
        a1 = in(reg) reply as usize as u32,
        a2 = in(reg) dispatcher as usize as u32,
        a3 = in(reg) refcon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetInteractionAllowed`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetInteractionAllowed(return_level: *mut AEInteractionAllowed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetInteractionAllowed")] fn AEGetInteractionAllowed(return_level: *mut AEInteractionAllowed) -> u32; }
    let __r = AEGetInteractionAllowed(return_level);
    __r as OSErr
}
/// `AEGetInteractionAllowed`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetInteractionAllowed(return_level: *mut AEInteractionAllowed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x021D, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) return_level as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEDuplicateDesc`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEDuplicateDesc(src: *mut AEDesc, dst: *mut AEDesc) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEDuplicateDesc")] fn AEDuplicateDesc(src: *mut AEDesc, dst: *mut AEDesc) -> u32; }
    let __r = AEDuplicateDesc(src, dst);
    __r as OSErr
}
/// `AEDuplicateDesc`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEDuplicateDesc(src: *mut AEDesc, dst: *mut AEDesc) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0405, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) src as usize as u32,
        a1 = in(reg) dst as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AECountItems`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AECountItems(list: *mut AEDescList, count_out: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AECountItems")] fn AECountItems(list: *mut AEDescList, count_out: *mut i32) -> u32; }
    let __r = AECountItems(list, count_out);
    __r as OSErr
}
/// `AECountItems`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AECountItems(list: *mut AEDescList, count_out: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0407, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) count_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEDeleteItem`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEDeleteItem(list: *mut AEDescList, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEDeleteItem")] fn AEDeleteItem(list: *mut AEDescList, index: i32) -> u32; }
    let __r = AEDeleteItem(list, index);
    __r as OSErr
}
/// `AEDeleteItem`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEDeleteItem(list: *mut AEDescList, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x040E, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEDeleteParam`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEDeleteParam(record: *mut AERecord, keyword: AEKeyword) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEDeleteParam")] fn AEDeleteParam(record: *mut AERecord, keyword: AEKeyword) -> u32; }
    let __r = AEDeleteParam(record, keyword);
    __r as OSErr
}
/// `AEDeleteParam`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEDeleteParam(record: *mut AERecord, keyword: AEKeyword) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0413, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) record as usize as u32,
        a1 = in(reg) keyword as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEInstallSpecialHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEInstallSpecialHandler(function_class: AEKeyword, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEInstallSpecialHandler")] fn AEInstallSpecialHandler(function_class: AEKeyword, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> u32; }
    let __r = AEInstallSpecialHandler(function_class, hdlr, system_handler_p);
    __r as OSErr
}
/// `AEInstallSpecialHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEInstallSpecialHandler(function_class: AEKeyword, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0500, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) function_class as u32,
        a1 = in(reg) hdlr as usize as u32,
        a2 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AERemoveSpecialHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AERemoveSpecialHandler(function_class: AEKeyword, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AERemoveSpecialHandler")] fn AERemoveSpecialHandler(function_class: AEKeyword, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> u32; }
    let __r = AERemoveSpecialHandler(function_class, hdlr, system_handler_p);
    __r as OSErr
}
/// `AERemoveSpecialHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AERemoveSpecialHandler(function_class: AEKeyword, hdlr: AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0501, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) function_class as u32,
        a1 = in(reg) hdlr as usize as u32,
        a2 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AEGetSpecialHandler`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AEGetSpecialHandler(function_class: AEKeyword, hdlr_out: *mut AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AEGetSpecialHandler")] fn AEGetSpecialHandler(function_class: AEKeyword, hdlr_out: *mut AEEventHandlerUPP, system_handler_p: Boolean) -> u32; }
    let __r = AEGetSpecialHandler(function_class, hdlr_out, system_handler_p);
    __r as OSErr
}
/// `AEGetSpecialHandler`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AEGetSpecialHandler(function_class: AEKeyword, hdlr_out: *mut AEEventHandlerUPP, system_handler_p: Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x052D, 0xA816",
        "move.w (%sp)+, %d0",
        a0 = in(reg) function_class as u32,
        a1 = in(reg) hdlr_out as usize as u32,
        a2 = in(reg_data) system_handler_p as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AESend`, from the SDK's `AppleEvents`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AESend(evt: *mut AppleEvent, reply: *mut AppleEvent, send_mode: AESendMode, send_priority: AESendPriority, timeout: i32, idle_proc: IdleUPP, filter_proc: EventFilterUPP) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AESend")] fn AESend(evt: *mut AppleEvent, reply: *mut AppleEvent, send_mode: AESendMode, send_priority: AESendPriority, timeout: i32, idle_proc: IdleUPP, filter_proc: EventFilterUPP) -> u32; }
    let __r = AESend(evt, reply, send_mode, send_priority, timeout, idle_proc, filter_proc);
    __r as OSErr
}
/// `AESend`, from the SDK's `AppleEvents`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AESend(evt: *mut AppleEvent, reply: *mut AppleEvent, send_mode: AESendMode, send_priority: AESendPriority, timeout: i32, idle_proc: IdleUPP, filter_proc: EventFilterUPP) -> OSErr {
    let __a: [u32; 7] = [evt as usize as u32, reply as usize as u32, send_mode as u32, send_priority as i32 as u32, timeout as u32, ::core::mem::transmute::<IdleUPP, u32>(idle_proc), ::core::mem::transmute::<EventFilterUPP, u32>(filter_proc)];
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
        ".short 0x303C, 0x0D17, 0xA816",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}
