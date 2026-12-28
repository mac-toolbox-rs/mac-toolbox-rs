#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsertResMenu` (trap `0xA951`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertResMenu")] pub fn InsertResMenu(mh: MenuHandle, restype: ResType, after: INTEGER);
}
/// `InsertResMenu` (trap `0xA951`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertResMenu(mh: MenuHandle, restype: ResType, after: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA951",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) restype as u32,
        a2 = in(reg) after as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsertMenuItem` (trap `0xA826`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertMenuItem")] pub fn InsertMenuItem(mh: MenuHandle, str: ConstStringPtr, after: INTEGER);
}
/// `InsertMenuItem` (trap `0xA826`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertMenuItem(mh: MenuHandle, str: ConstStringPtr, after: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA826",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) str as usize as u32,
        a2 = in(reg) after as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsertMenu` (trap `0xA935`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertMenu")] pub fn InsertMenu(mh: MenuHandle, before: INTEGER);
}
/// `InsertMenu` (trap `0xA935`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertMenu(mh: MenuHandle, before: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA935",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) before as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeleteMenu` (trap `0xA936`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteMenu")] pub fn DeleteMenu(mid: INTEGER);
}
/// `DeleteMenu` (trap `0xA936`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteMenu(mid: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA936",
        a0 = in(reg) mid as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewMBar` (trap `0xA9C0`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewMBar")] pub fn GetNewMBar(mbarid: INTEGER) -> Handle;
}
/// `GetNewMBar` (trap `0xA9C0`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewMBar(mbarid: INTEGER) -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA9C0",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mbarid as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenuBar` (trap `0xA93B`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuBar")] pub fn GetMenuBar() -> Handle;
}
/// `GetMenuBar` (trap `0xA93B`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuBar() -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xA93B",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMenuBar` (trap `0xA93C`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuBar")] pub fn SetMenuBar(ml: Handle);
}
/// `SetMenuBar` (trap `0xA93C`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuBar(ml: Handle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xA93C",
        a0 = in(reg) ml as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HiliteMenu` (trap `0xA938`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HiliteMenu")] pub fn HiliteMenu(mid: INTEGER);
}
/// `HiliteMenu` (trap `0xA938`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HiliteMenu(mid: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA938",
        a0 = in(reg) mid as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MenuSelect` (trap `0xA93D`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MenuSelect")] pub fn MenuSelect(p: Point) -> LONGINT;
}
/// `MenuSelect` (trap `0xA93D`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MenuSelect(p: Point) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA93D",
        "move.l (%sp)+, %d0",
        a0 = in(reg) p as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMenuBar` (trap `0xA94C`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMenuBar")] pub fn FlashMenuBar(mid: INTEGER);
}
/// `FlashMenuBar` (trap `0xA94C`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlashMenuBar(mid: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA94C",
        a0 = in(reg) mid as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MenuKey` (trap `0xA93E`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MenuKey")] pub fn MenuKey(thec: CharParameter) -> LONGINT;
}
/// `MenuKey` (trap `0xA93E`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MenuKey(thec: CharParameter) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA93E",
        "move.l (%sp)+, %d0",
        a0 = in(reg) thec as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMenuItemText` (trap `0xA947`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemText")] pub fn SetMenuItemText(mh: MenuHandle, item: INTEGER, str: ConstStringPtr);
}
/// `SetMenuItemText` (trap `0xA947`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemText(mh: MenuHandle, item: INTEGER, str: ConstStringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA947",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) str as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenuItemText` (trap `0xA946`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemText")] pub fn GetMenuItemText(mh: MenuHandle, item: INTEGER, str: StringPtr);
}
/// `GetMenuItemText` (trap `0xA946`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemText(mh: MenuHandle, item: INTEGER, str: StringPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA946",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) str as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisableItem` (trap `0xA93A`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisableItem")] pub fn DisableItem(mh: MenuHandle, item: INTEGER);
}
/// `DisableItem` (trap `0xA93A`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisableItem(mh: MenuHandle, item: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA93A",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnableItem` (trap `0xA939`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnableItem")] pub fn EnableItem(mh: MenuHandle, item: INTEGER);
}
/// `EnableItem` (trap `0xA939`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EnableItem(mh: MenuHandle, item: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xA939",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CheckItem` (trap `0xA945`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CheckItem")] pub fn CheckItem(mh: MenuHandle, item: INTEGER, cflag: Boolean);
}
/// `CheckItem` (trap `0xA945`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CheckItem(mh: MenuHandle, item: INTEGER, cflag: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xA945",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg_data) cflag as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetItemMark` (trap `0xA944`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetItemMark")] pub fn SetItemMark(mh: MenuHandle, item: INTEGER, mark: CharParameter);
}
/// `SetItemMark` (trap `0xA944`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetItemMark(mh: MenuHandle, item: INTEGER, mark: CharParameter) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA944",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) mark as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetItemMark` (trap `0xA943`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetItemMark")] pub fn GetItemMark(mh: MenuHandle, item: INTEGER, markp: *mut INTEGER);
}
/// `GetItemMark` (trap `0xA943`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetItemMark(mh: MenuHandle, item: INTEGER, markp: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA943",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) markp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetItemIcon` (trap `0xA940`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetItemIcon")] pub fn SetItemIcon(mh: MenuHandle, item: INTEGER, icon: Byte);
}
/// `SetItemIcon` (trap `0xA940`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetItemIcon(mh: MenuHandle, item: INTEGER, icon: Byte) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0xA940",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg_data) icon as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetItemIcon` (trap `0xA93F`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetItemIcon")] pub fn GetItemIcon(mh: MenuHandle, item: INTEGER, iconp: *mut INTEGER);
}
/// `GetItemIcon` (trap `0xA93F`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetItemIcon(mh: MenuHandle, item: INTEGER, iconp: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA93F",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) iconp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetItemStyle` (trap `0xA942`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetItemStyle")] pub fn SetItemStyle(mh: MenuHandle, item: INTEGER, style: INTEGER);
}
/// `SetItemStyle` (trap `0xA942`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetItemStyle(mh: MenuHandle, item: INTEGER, style: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA942",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) style as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetItemStyle` (trap `0xA941`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetItemStyle")] pub fn GetItemStyle(mh: MenuHandle, item: INTEGER, stylep: *mut INTEGER);
}
/// `GetItemStyle` (trap `0xA941`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetItemStyle(mh: MenuHandle, item: INTEGER, stylep: *mut INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA941",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) stylep as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `CountMItems` (trap `0xA950`), from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountMItems(mh: MenuHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountMItems")] fn CountMItems(mh: MenuHandle) -> u32; }
    let __r = CountMItems(mh);
    __r as INTEGER
}
/// `CountMItems` (trap `0xA950`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountMItems(mh: MenuHandle) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0xA950",
        "move.w (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenuHandle` (trap `0xA949`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuHandle")] pub fn GetMenuHandle(mid: INTEGER) -> MenuHandle;
}
/// `GetMenuHandle` (trap `0xA949`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuHandle(mid: INTEGER) -> MenuHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0xA949",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mid as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MenuHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMenuFlash` (trap `0xA94A`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuFlash")] pub fn SetMenuFlash(i: INTEGER);
}
/// `SetMenuFlash` (trap `0xA94A`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuFlash(i: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA94A",
        a0 = in(reg) i as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitProcMenu` (trap `0xA808`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitProcMenu")] pub fn InitProcMenu(mbid: INTEGER);
}
/// `InitProcMenu` (trap `0xA808`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitProcMenu(mbid: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA808",
        a0 = in(reg) mbid as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MenuChoice` (trap `0xAA66`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MenuChoice")] pub fn MenuChoice() -> LONGINT;
}
/// `MenuChoice` (trap `0xAA66`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MenuChoice() -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA66",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetItemCmd` (trap `0xA84E`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetItemCmd")] pub fn GetItemCmd(mh: MenuHandle, item: INTEGER, cmdp: *mut CharParameter);
}
/// `GetItemCmd` (trap `0xA84E`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetItemCmd(mh: MenuHandle, item: INTEGER, cmdp: *mut CharParameter) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0xA84E",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) cmdp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetItemCmd` (trap `0xA84F`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetItemCmd")] pub fn SetItemCmd(mh: MenuHandle, item: INTEGER, cmd: CharParameter);
}
/// `SetItemCmd` (trap `0xA84F`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetItemCmd(mh: MenuHandle, item: INTEGER, cmd: CharParameter) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0xA84F",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) item as u16,
        a2 = in(reg) cmd as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PopUpMenuSelect` (trap `0xA80B`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PopUpMenuSelect")] pub fn PopUpMenuSelect(mh: MenuHandle, top: INTEGER, left: INTEGER, item: INTEGER) -> LONGINT;
}
/// `PopUpMenuSelect` (trap `0xA80B`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PopUpMenuSelect(mh: MenuHandle, top: INTEGER, left: INTEGER, item: INTEGER) -> LONGINT {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0xA80B",
        "move.l (%sp)+, %d0",
        a0 = in(reg) mh as usize as u32,
        a1 = in(reg) top as u16,
        a2 = in(reg) left as u16,
        a3 = in(reg) item as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DeleteMCEntries` (trap `0xAA60`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteMCEntries")] pub fn DeleteMCEntries(arg0: INTEGER, arg1: INTEGER);
}
/// `DeleteMCEntries` (trap `0xAA60`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteMCEntries(arg0: INTEGER, arg1: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xAA60",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMCInfo` (trap `0xAA61`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMCInfo")] pub fn GetMCInfo() -> MCTableHandle;
}
/// `GetMCInfo` (trap `0xAA61`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMCInfo() -> MCTableHandle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0xAA61",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MCTableHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMCInfo` (trap `0xAA62`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMCInfo")] pub fn SetMCInfo(arg0: MCTableHandle);
}
/// `SetMCInfo` (trap `0xAA62`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMCInfo(arg0: MCTableHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA62",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeMCInfo` (trap `0xAA63`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMCInfo")] pub fn DisposeMCInfo(arg0: MCTableHandle);
}
/// `DisposeMCInfo` (trap `0xAA63`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMCInfo(arg0: MCTableHandle) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0xAA63",
        a0 = in(reg) arg0 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMCEntry` (trap `0xAA64`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMCEntry")] pub fn GetMCEntry(arg0: INTEGER, arg1: INTEGER) -> MCEntryPtr;
}
/// `GetMCEntry` (trap `0xAA64`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMCEntry(arg0: INTEGER, arg1: INTEGER) -> MCEntryPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0xAA64",
        "move.l (%sp)+, %d0",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as MCEntryPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMCEntries` (trap `0xAA65`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMCEntries")] pub fn SetMCEntries(arg0: INTEGER, arg1: MCTablePtr);
}
/// `SetMCEntries` (trap `0xAA65`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMCEntries(arg0: INTEGER, arg1: MCTablePtr) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0xAA65",
        a0 = in(reg) arg0 as u16,
        a1 = in(reg) arg1 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvalMenuBar` (trap `0xA81D`), from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalMenuBar")] pub fn InvalMenuBar();
}
/// `InvalMenuBar` (trap `0xA81D`), from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InvalMenuBar() {
    ::core::arch::asm!(
        ".short 0xA81D",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CheckMenuItem`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CheckMenuItem")] pub fn CheckMenuItem(mh: MenuHandle, item: INTEGER, cflag: Boolean);
}
/// `CheckMenuItem`, from the SDK's `MenuMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn CheckMenuItem(mh: MenuHandle, item: INTEGER, cflag: Boolean) {
    extern "C" { fn __mtb_CheckMenuItem(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_CheckMenuItem(mh as usize as u32, item as i32 as u32, cflag as u32);
}

/// `GetMBarHeight`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMBarHeight() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMBarHeight")] fn GetMBarHeight() -> u32; }
    let __r = GetMBarHeight();
    __r as INTEGER
}
/// `GetMBarHeight`, from the SDK's `MenuMgr`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetMBarHeight() -> INTEGER {
    extern "C" { fn __mtb_GetMBarHeight() -> u32; }
    let __r = __mtb_GetMBarHeight();
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsertFontResMenu`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertFontResMenu")] pub fn InsertFontResMenu(theMenu: MenuHandle, afterItem: INTEGER, scriptFilter: INTEGER);
}
/// `InsertFontResMenu`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertFontResMenu(theMenu: MenuHandle, afterItem: INTEGER, scriptFilter: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x303C, 0x0400, 0xA825",
        a0 = in(reg) theMenu as usize as u32,
        a1 = in(reg) afterItem as u16,
        a2 = in(reg) scriptFilter as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsertIntlResMenu`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertIntlResMenu")] pub fn InsertIntlResMenu(theMenu: MenuHandle, theType: ResType, afterItem: INTEGER, scriptFilter: INTEGER);
}
/// `InsertIntlResMenu`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InsertIntlResMenu(theMenu: MenuHandle, theType: ResType, afterItem: INTEGER, scriptFilter: INTEGER) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        ".short 0x303C, 0x0601, 0xA825",
        a0 = in(reg) theMenu as usize as u32,
        a1 = in(reg) theType as u32,
        a2 = in(reg) afterItem as u16,
        a3 = in(reg) scriptFilter as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MenuEvent`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MenuEvent")] pub fn MenuEvent(inEvent: *const EventRecord) -> UInt32;
}
/// `MenuEvent`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MenuEvent(inEvent: *const EventRecord) -> UInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x020C, 0xA825",
        "move.l (%sp)+, %d0",
        a0 = in(reg) inEvent as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as UInt32
}

/// `SetMenuItemCommandID`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemCommandID(inMenu: MenuRef, inItem: SInt16, inCommandID: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemCommandID")] fn SetMenuItemCommandID(inMenu: MenuRef, inItem: SInt16, inCommandID: UInt32) -> u32; }
    let __r = SetMenuItemCommandID(inMenu, inItem, inCommandID);
    __r as OSErr
}
/// `SetMenuItemCommandID`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemCommandID(inMenu: MenuRef, inItem: SInt16, inCommandID: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0502, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inCommandID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemCommandID`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemCommandID(inMenu: MenuRef, inItem: SInt16, outCommandID: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemCommandID")] fn GetMenuItemCommandID(inMenu: MenuRef, inItem: SInt16, outCommandID: *mut UInt32) -> u32; }
    let __r = GetMenuItemCommandID(inMenu, inItem, outCommandID);
    __r as OSErr
}
/// `GetMenuItemCommandID`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemCommandID(inMenu: MenuRef, inItem: SInt16, outCommandID: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0503, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outCommandID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemModifiers`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemModifiers(inMenu: MenuRef, inItem: SInt16, inModifiers: UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemModifiers")] fn SetMenuItemModifiers(inMenu: MenuRef, inItem: SInt16, inModifiers: UInt8) -> u32; }
    let __r = SetMenuItemModifiers(inMenu, inItem, inModifiers);
    __r as OSErr
}
/// `SetMenuItemModifiers`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemModifiers(inMenu: MenuRef, inItem: SInt16, inModifiers: UInt8) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0404, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg_data) inModifiers as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemModifiers`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemModifiers(inMenu: MenuRef, inItem: SInt16, outModifiers: *mut UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemModifiers")] fn GetMenuItemModifiers(inMenu: MenuRef, inItem: SInt16, outModifiers: *mut UInt8) -> u32; }
    let __r = GetMenuItemModifiers(inMenu, inItem, outModifiers);
    __r as OSErr
}
/// `GetMenuItemModifiers`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemModifiers(inMenu: MenuRef, inItem: SInt16, outModifiers: *mut UInt8) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0505, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outModifiers as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemIconHandle`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemIconHandle(inMenu: MenuRef, inItem: SInt16, inIconType: UInt8, inIconHandle: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemIconHandle")] fn SetMenuItemIconHandle(inMenu: MenuRef, inItem: SInt16, inIconType: UInt8, inIconHandle: Handle) -> u32; }
    let __r = SetMenuItemIconHandle(inMenu, inItem, inIconType, inIconHandle);
    __r as OSErr
}
/// `SetMenuItemIconHandle`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemIconHandle(inMenu: MenuRef, inItem: SInt16, inIconType: UInt8, inIconHandle: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0606, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg_data) inIconType as u8,
        a3 = in(reg) inIconHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemIconHandle`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemIconHandle(inMenu: MenuRef, inItem: SInt16, outIconType: *mut UInt8, outIconHandle: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemIconHandle")] fn GetMenuItemIconHandle(inMenu: MenuRef, inItem: SInt16, outIconType: *mut UInt8, outIconHandle: *mut Handle) -> u32; }
    let __r = GetMenuItemIconHandle(inMenu, inItem, outIconType, outIconHandle);
    __r as OSErr
}
/// `GetMenuItemIconHandle`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemIconHandle(inMenu: MenuRef, inItem: SInt16, outIconType: *mut UInt8, outIconHandle: *mut Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0707, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outIconType as usize as u32,
        a3 = in(reg) outIconHandle as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemTextEncoding`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemTextEncoding(inMenu: MenuRef, inItem: SInt16, inScriptID: TextEncoding) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemTextEncoding")] fn SetMenuItemTextEncoding(inMenu: MenuRef, inItem: SInt16, inScriptID: TextEncoding) -> u32; }
    let __r = SetMenuItemTextEncoding(inMenu, inItem, inScriptID);
    __r as OSErr
}
/// `SetMenuItemTextEncoding`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemTextEncoding(inMenu: MenuRef, inItem: SInt16, inScriptID: TextEncoding) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0508, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inScriptID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemTextEncoding`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemTextEncoding(inMenu: MenuRef, inItem: SInt16, outScriptID: *mut TextEncoding) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemTextEncoding")] fn GetMenuItemTextEncoding(inMenu: MenuRef, inItem: SInt16, outScriptID: *mut TextEncoding) -> u32; }
    let __r = GetMenuItemTextEncoding(inMenu, inItem, outScriptID);
    __r as OSErr
}
/// `GetMenuItemTextEncoding`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemTextEncoding(inMenu: MenuRef, inItem: SInt16, outScriptID: *mut TextEncoding) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0509, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outScriptID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemHierarchicalID`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemHierarchicalID(inMenu: MenuRef, inItem: SInt16, inHierID: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemHierarchicalID")] fn SetMenuItemHierarchicalID(inMenu: MenuRef, inItem: SInt16, inHierID: SInt16) -> u32; }
    let __r = SetMenuItemHierarchicalID(inMenu, inItem, inHierID);
    __r as OSErr
}
/// `SetMenuItemHierarchicalID`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemHierarchicalID(inMenu: MenuRef, inItem: SInt16, inHierID: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x303C, 0x040D, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inHierID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemHierarchicalID`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemHierarchicalID(inMenu: MenuRef, inItem: SInt16, outHierID: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemHierarchicalID")] fn GetMenuItemHierarchicalID(inMenu: MenuRef, inItem: SInt16, outHierID: *mut SInt16) -> u32; }
    let __r = GetMenuItemHierarchicalID(inMenu, inItem, outHierID);
    __r as OSErr
}
/// `GetMenuItemHierarchicalID`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemHierarchicalID(inMenu: MenuRef, inItem: SInt16, outHierID: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x050E, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outHierID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemFontID`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemFontID(inMenu: MenuRef, inItem: SInt16, inFontID: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemFontID")] fn SetMenuItemFontID(inMenu: MenuRef, inItem: SInt16, inFontID: SInt16) -> u32; }
    let __r = SetMenuItemFontID(inMenu, inItem, inFontID);
    __r as OSErr
}
/// `SetMenuItemFontID`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemFontID(inMenu: MenuRef, inItem: SInt16, inFontID: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x303C, 0x040F, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inFontID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemFontID`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemFontID(inMenu: MenuRef, inItem: SInt16, outFontID: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemFontID")] fn GetMenuItemFontID(inMenu: MenuRef, inItem: SInt16, outFontID: *mut SInt16) -> u32; }
    let __r = GetMenuItemFontID(inMenu, inItem, outFontID);
    __r as OSErr
}
/// `GetMenuItemFontID`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemFontID(inMenu: MenuRef, inItem: SInt16, outFontID: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0510, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outFontID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemRefCon`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemRefCon(inMenu: MenuRef, inItem: SInt16, inRefCon: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemRefCon")] fn SetMenuItemRefCon(inMenu: MenuRef, inItem: SInt16, inRefCon: UInt32) -> u32; }
    let __r = SetMenuItemRefCon(inMenu, inItem, inRefCon);
    __r as OSErr
}
/// `SetMenuItemRefCon`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemRefCon(inMenu: MenuRef, inItem: SInt16, inRefCon: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x050A, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inRefCon as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemRefCon`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemRefCon(inMenu: MenuRef, inItem: SInt16, outRefCon: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemRefCon")] fn GetMenuItemRefCon(inMenu: MenuRef, inItem: SInt16, outRefCon: *mut UInt32) -> u32; }
    let __r = GetMenuItemRefCon(inMenu, inItem, outRefCon);
    __r as OSErr
}
/// `GetMenuItemRefCon`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemRefCon(inMenu: MenuRef, inItem: SInt16, outRefCon: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x050B, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemRefCon2`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemRefCon2(inMenu: MenuRef, inItem: SInt16, inRefCon2: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemRefCon2")] fn SetMenuItemRefCon2(inMenu: MenuRef, inItem: SInt16, inRefCon2: UInt32) -> u32; }
    let __r = SetMenuItemRefCon2(inMenu, inItem, inRefCon2);
    __r as OSErr
}
/// `SetMenuItemRefCon2`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemRefCon2(inMenu: MenuRef, inItem: SInt16, inRefCon2: UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0511, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inRefCon2 as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemRefCon2`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemRefCon2(inMenu: MenuRef, inItem: SInt16, outRefCon2: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemRefCon2")] fn GetMenuItemRefCon2(inMenu: MenuRef, inItem: SInt16, outRefCon2: *mut UInt32) -> u32; }
    let __r = GetMenuItemRefCon2(inMenu, inItem, outRefCon2);
    __r as OSErr
}
/// `GetMenuItemRefCon2`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemRefCon2(inMenu: MenuRef, inItem: SInt16, outRefCon2: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0512, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outRefCon2 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetMenuItemKeyGlyph`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMenuItemKeyGlyph(inMenu: MenuRef, inItem: SInt16, inGlyph: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemKeyGlyph")] fn SetMenuItemKeyGlyph(inMenu: MenuRef, inItem: SInt16, inGlyph: SInt16) -> u32; }
    let __r = SetMenuItemKeyGlyph(inMenu, inItem, inGlyph);
    __r as OSErr
}
/// `SetMenuItemKeyGlyph`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMenuItemKeyGlyph(inMenu: MenuRef, inItem: SInt16, inGlyph: SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        ".short 0x303C, 0x0513, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) inGlyph as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMenuItemKeyGlyph`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuItemKeyGlyph(inMenu: MenuRef, inItem: SInt16, outGlyph: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemKeyGlyph")] fn GetMenuItemKeyGlyph(inMenu: MenuRef, inItem: SInt16, outGlyph: *mut SInt16) -> u32; }
    let __r = GetMenuItemKeyGlyph(inMenu, inItem, outGlyph);
    __r as OSErr
}
/// `GetMenuItemKeyGlyph`, from the SDK's `MenuMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMenuItemKeyGlyph(inMenu: MenuRef, inItem: SInt16, outGlyph: *mut SInt16) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0514, 0xA825",
        "move.w (%sp)+, %d0",
        a0 = in(reg) inMenu as usize as u32,
        a1 = in(reg) inItem as u16,
        a2 = in(reg) outGlyph as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnableMenuItemIcon`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnableMenuItemIcon")] pub fn EnableMenuItemIcon(theMenu: MenuRef, item: UInt16);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisableMenuItemIcon`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisableMenuItemIcon")] pub fn DisableMenuItemIcon(theMenu: MenuRef, item: UInt16);
}

/// `IsMenuItemIconEnabled`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsMenuItemIconEnabled(theMenu: MenuRef, item: UInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsMenuItemIconEnabled")] fn IsMenuItemIconEnabled(theMenu: MenuRef, item: UInt16) -> u32; }
    let __r = IsMenuItemIconEnabled(theMenu, item);
    __r as Boolean
}

/// `IsMenuItemEnabled`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsMenuItemEnabled(menu: MenuRef, item: UInt16) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsMenuItemEnabled")] fn IsMenuItemEnabled(menu: MenuRef, item: UInt16) -> u32; }
    let __r = IsMenuItemEnabled(menu, item);
    __r as Boolean
}

/// `IsMenuBarVisible`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsMenuBarVisible() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsMenuBarVisible")] fn IsMenuBarVisible() -> u32; }
    let __r = IsMenuBarVisible();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowMenuBar`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowMenuBar")] pub fn ShowMenuBar();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `HideMenuBar`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HideMenuBar")] pub fn HideMenuBar();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenuFont`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuFont")] pub fn GetMenuFont(menu: MenuRef, outFontID: *mut SInt16, outFontSize: *mut UInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMenuFont`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuFont")] pub fn SetMenuFont(menu: MenuRef, inFontID: SInt16, inFontSize: UInt16) -> OSStatus;
}

/// `GetMenuExcludesMarkColumn`, from the SDK's `MenuMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMenuExcludesMarkColumn(menu: MenuRef) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuExcludesMarkColumn")] fn GetMenuExcludesMarkColumn(menu: MenuRef) -> u32; }
    let __r = GetMenuExcludesMarkColumn(menu);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMenuExcludesMarkColumn`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuExcludesMarkColumn")] pub fn SetMenuExcludesMarkColumn(menu: MenuRef, excludesMark: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenuItemProperty`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemProperty")] pub fn GetMenuItemProperty(menu: MenuRef, item: SInt16, propertyCreator: OSType, propertyTag: OSType, bufferSize: UInt32, actualSize: *mut UInt32, propertyBuffer: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMenuItemPropertySize`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMenuItemPropertySize")] pub fn GetMenuItemPropertySize(menu: MenuRef, item: SInt16, propertyCreator: OSType, propertyTag: OSType, size: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMenuItemProperty`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMenuItemProperty")] pub fn SetMenuItemProperty(menu: MenuRef, item: SInt16, propertyCreator: OSType, propertyTag: OSType, propertySize: UInt32, propertyData: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveMenuItemProperty`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveMenuItemProperty")] pub fn RemoveMenuItemProperty(menu: MenuRef, item: SInt16, propertyCreator: OSType, propertyTag: OSType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InsertMenuItemText`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InsertMenuItemText")] pub fn InsertMenuItemText(menu: MenuRef, inString: ConstStr255Param, afterItem: UInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AppendMenuItemText`, from the SDK's `MenuMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AppendMenuItemText")] pub fn AppendMenuItemText(menu: MenuRef, inString: ConstStr255Param) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewRoutineDescriptor`, from the SDK's `MixedMode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewRoutineDescriptor")] pub fn NewRoutineDescriptor(proc: ProcPtr, info: ProcInfoType, isa: ISAType) -> UniversalProcPtr;
}
/// `NewRoutineDescriptor`, from the SDK's `MixedMode`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewRoutineDescriptor(proc: ProcPtr, info: ProcInfoType, isa: ISAType) -> UniversalProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x7000, 0xAA59",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(proc),
        a1 = in(reg) info as u32,
        a2 = in(reg_data) isa as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as UniversalProcPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeRoutineDescriptor`, from the SDK's `MixedMode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeRoutineDescriptor")] pub fn DisposeRoutineDescriptor(ptr: UniversalProcPtr);
}
/// `DisposeRoutineDescriptor`, from the SDK's `MixedMode`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeRoutineDescriptor(ptr: UniversalProcPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7001, 0xAA59",
        a0 = in(reg) ptr as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewFatRoutineDescriptor`, from the SDK's `MixedMode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewFatRoutineDescriptor")] pub fn NewFatRoutineDescriptor(m68k: ProcPtr, ppc: ProcPtr, info: ProcInfoType) -> UniversalProcPtr;
}
/// `NewFatRoutineDescriptor`, from the SDK's `MixedMode`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewFatRoutineDescriptor(m68k: ProcPtr, ppc: ProcPtr, info: ProcInfoType) -> UniversalProcPtr {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7002, 0xAA59",
        "move.l (%sp)+, %d0",
        a0 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(m68k),
        a1 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(ppc),
        a2 = in(reg) info as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as UniversalProcPtr
}

/// `SaveMixedModeState`, from the SDK's `MixedMode`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SaveMixedModeState(statep: *mut c_void, vers: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7003, 0xAA59",
        "move.w (%sp)+, %d0",
        a0 = in(reg) statep as usize as u32,
        a1 = in(reg) vers as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RestoreMixedModeState`, from the SDK's `MixedMode`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RestoreMixedModeState(statep: *mut c_void, vers: u32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7004, 0xAA59",
        "move.w (%sp)+, %d0",
        a0 = in(reg) statep as usize as u32,
        a1 = in(reg) vers as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallUniversalProc`, from the SDK's `MixedMode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallUniversalProc")] pub fn CallUniversalProc(theProcPtr: UniversalProcPtr, procInfo: ProcInfoType, ...) -> LONGINT;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallOSTrapUniversalProc`, from the SDK's `MixedMode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallOSTrapUniversalProc")] pub fn CallOSTrapUniversalProc(theProc: UniversalProcPtr, procInfo: ProcInfoType, ...) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPProcessors`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPProcessors")] pub fn MPProcessors() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPProcessorsScheduled`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPProcessorsScheduled")] pub fn MPProcessorsScheduled() -> ItemCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateTask`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateTask")] pub fn MPCreateTask(entryPoint: TaskProc, parameter: *mut c_void, stackSize: ByteCount, notifyQueue: MPQueueID, terminationParameter1: *mut c_void, terminationParameter2: *mut c_void, options: MPTaskOptions, task: *mut MPTaskID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPTerminateTask`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPTerminateTask")] pub fn MPTerminateTask(task: MPTaskID, terminationStatus: OSStatus) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetTaskWeight`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetTaskWeight")] pub fn MPSetTaskWeight(task: MPTaskID, weight: MPTaskWeight) -> OSStatus;
}

/// `MPTaskIsPreemptive`, from the SDK's `Multiprocessing`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MPTaskIsPreemptive(taskID: MPTaskID) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPTaskIsPreemptive")] fn MPTaskIsPreemptive(taskID: MPTaskID) -> u32; }
    let __r = MPTaskIsPreemptive(taskID);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPExit`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPExit")] pub fn MPExit(status: OSStatus);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPYield`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPYield")] pub fn MPYield();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCurrentTaskID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCurrentTaskID")] pub fn MPCurrentTaskID() -> MPTaskID;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetTaskType`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetTaskType")] pub fn MPSetTaskType(task: MPTaskID, taskType: OSType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPAllocateTaskStorageIndex`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPAllocateTaskStorageIndex")] pub fn MPAllocateTaskStorageIndex(index: *mut TaskStorageIndex) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeallocateTaskStorageIndex`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeallocateTaskStorageIndex")] pub fn MPDeallocateTaskStorageIndex(index: TaskStorageIndex) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetTaskStorageValue`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetTaskStorageValue")] pub fn MPSetTaskStorageValue(index: TaskStorageIndex, value: TaskStorageValue) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetTaskStorageValue`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetTaskStorageValue")] pub fn MPGetTaskStorageValue(index: TaskStorageIndex) -> TaskStorageValue;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateQueue`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateQueue")] pub fn MPCreateQueue(queue: *mut MPQueueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeleteQueue`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeleteQueue")] pub fn MPDeleteQueue(queue: MPQueueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPNotifyQueue`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPNotifyQueue")] pub fn MPNotifyQueue(queue: MPQueueID, param1: *mut c_void, param2: *mut c_void, param3: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPWaitOnQueue`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPWaitOnQueue")] pub fn MPWaitOnQueue(queue: MPQueueID, param1: *mut *mut c_void, param2: *mut *mut c_void, param3: *mut *mut c_void, timeout: Duration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetQueueReserve`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetQueueReserve")] pub fn MPSetQueueReserve(queue: MPQueueID, count: ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateSemaphore`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateSemaphore")] pub fn MPCreateSemaphore(maximumValue: MPSemaphoreCount, initialValue: MPSemaphoreCount, semaphore: *mut MPSemaphoreID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeleteSemaphore`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeleteSemaphore")] pub fn MPDeleteSemaphore(semaphore: MPSemaphoreID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSignalSemaphore`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSignalSemaphore")] pub fn MPSignalSemaphore(semaphore: MPSemaphoreID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPWaitOnSemaphore`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPWaitOnSemaphore")] pub fn MPWaitOnSemaphore(semaphore: MPSemaphoreID, timeout: Duration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateCriticalRegion`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateCriticalRegion")] pub fn MPCreateCriticalRegion(criticalRegion: *mut MPCriticalRegionID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeleteCriticalRegion`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeleteCriticalRegion")] pub fn MPDeleteCriticalRegion(criticalRegion: MPCriticalRegionID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPEnterCriticalRegion`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPEnterCriticalRegion")] pub fn MPEnterCriticalRegion(criticalRegion: MPCriticalRegionID, timeout: Duration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPExitCriticalRegion`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPExitCriticalRegion")] pub fn MPExitCriticalRegion(criticalRegion: MPCriticalRegionID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateEvent`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateEvent")] pub fn MPCreateEvent(event: *mut MPEventID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeleteEvent`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeleteEvent")] pub fn MPDeleteEvent(event: MPEventID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetEvent`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetEvent")] pub fn MPSetEvent(event: MPEventID, flags: MPEventFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPWaitForEvent`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPWaitForEvent")] pub fn MPWaitForEvent(event: MPEventID, flags: *mut MPEventFlags, timeout: Duration) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateNotification`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateNotification")] pub fn MPCreateNotification(notificationID: *mut MPNotificationID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeleteNotification`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeleteNotification")] pub fn MPDeleteNotification(notificationID: MPNotificationID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPModifyNotification`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPModifyNotification")] pub fn MPModifyNotification(notificationID: MPNotificationID, anID: MPOpaqueID, notifyParam1: *mut c_void, notifyParam2: *mut c_void, notifyParam3: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPModifyNotificationParameters`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPModifyNotificationParameters")] pub fn MPModifyNotificationParameters(notificationID: MPNotificationID, kind: MPOpaqueIDClass, notifyParam1: *mut c_void, notifyParam2: *mut c_void, notifyParam3: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCauseNotification`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCauseNotification")] pub fn MPCauseNotification(notificationID: MPNotificationID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDelayUntil`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDelayUntil")] pub fn MPDelayUntil(expirationTime: *mut AbsoluteTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCreateTimer`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCreateTimer")] pub fn MPCreateTimer(timerID: *mut MPTimerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDeleteTimer`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDeleteTimer")] pub fn MPDeleteTimer(timerID: MPTimerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetTimerNotify`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetTimerNotify")] pub fn MPSetTimerNotify(timerID: MPTimerID, anID: MPOpaqueID, notifyParam1: *mut c_void, notifyParam2: *mut c_void, notifyParam3: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPArmTimer`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPArmTimer")] pub fn MPArmTimer(timerID: MPTimerID, expirationTime: *mut AbsoluteTime, options: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPCancelTimer`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPCancelTimer")] pub fn MPCancelTimer(timerID: MPTimerID, timeRemaining: *mut AbsoluteTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPAllocateAligned`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPAllocateAligned")] pub fn MPAllocateAligned(size: ByteCount, alignment: UInt8, options: OptionBits) -> LogicalAddress;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPAllocate`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPAllocate")] pub fn MPAllocate(size: ByteCount) -> LogicalAddress;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPFree`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPFree")] pub fn MPFree(object: LogicalAddress);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetAllocatedBlockSize`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetAllocatedBlockSize")] pub fn MPGetAllocatedBlockSize(object: LogicalAddress) -> ByteCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPBlockCopy`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPBlockCopy")] pub fn MPBlockCopy(source: LogicalAddress, destination: LogicalAddress, size: ByteCount);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPBlockClear`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPBlockClear")] pub fn MPBlockClear(address: LogicalAddress, size: ByteCount);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDataToCode`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDataToCode")] pub fn MPDataToCode(address: LogicalAddress, size: ByteCount);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetExceptionHandler`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetExceptionHandler")] pub fn MPSetExceptionHandler(task: MPTaskID, exceptionQ: MPQueueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDisposeTaskException`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDisposeTaskException")] pub fn MPDisposeTaskException(task: MPTaskID, action: OptionBits) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPThrowException`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPThrowException")] pub fn MPThrowException(task: MPTaskID, kind: MPExceptionKind) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPRegisterDebugger`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPRegisterDebugger")] pub fn MPRegisterDebugger(queue: MPQueueID, level: MPDebuggerLevel) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPUnregisterDebugger`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPUnregisterDebugger")] pub fn MPUnregisterDebugger(queue: MPQueueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPRemoteCall`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPRemoteCall")] pub fn MPRemoteCall(remoteProc: MPRemoteProcedure, parameter: *mut c_void, context: MPRemoteContext) -> *mut c_void;
}

/// `_MPIsFullyInitialized`, from the SDK's `Multiprocessing`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn _MPIsFullyInitialized() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp__MPIsFullyInitialized")] fn _MPIsFullyInitialized() -> u32; }
    let __r = _MPIsFullyInitialized();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AbsoluteToDuration`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AbsoluteToDuration")] pub fn AbsoluteToDuration(absoluteTime: AbsoluteTime) -> Duration;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPExtractTaskState`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPExtractTaskState")] pub fn MPExtractTaskState(task: MPTaskID, kind: MPTaskStateKind, info: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPSetTaskState`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPSetTaskState")] pub fn MPSetTaskState(task: MPTaskID, kind: MPTaskStateKind, info: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextTaskID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextTaskID")] pub fn MPGetNextTaskID(owningProcessID: MPProcessID, taskID: *mut MPTaskID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextCpuID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextCpuID")] pub fn MPGetNextCpuID(owningCoherenceID: MPCoherenceID, cpuID: *mut MPCpuID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPDelayUntilSys`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPDelayUntilSys")] pub fn MPDelayUntilSys(expirationTime: *mut AbsoluteTime) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetAddressSpaceInfo`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetAddressSpaceInfo")] pub fn MPGetAddressSpaceInfo(id: MPAddressSpaceID, version: PBVersion, info_o: *mut MPAddressSpaceInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetCriticalRegionInfo`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetCriticalRegionInfo")] pub fn MPGetCriticalRegionInfo(id: MPCriticalRegionID, version: PBVersion, info_o: *mut MPCriticalRegionInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetEventInfo`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetEventInfo")] pub fn MPGetEventInfo(id: MPEventID, version: PBVersion, info_o: *mut MPEventInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextAddressSpaceID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextAddressSpaceID")] pub fn MPGetNextAddressSpaceID(owningProcessID: MPProcessID, addressSpaceID: *mut MPAddressSpaceID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextAreaID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextAreaID")] pub fn MPGetNextAreaID(owningSpaceID: MPAddressSpaceID, areaID: *mut MPAreaID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextCoherenceID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextCoherenceID")] pub fn MPGetNextCoherenceID(coherenceID: *mut MPCoherenceID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextConsoleID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextConsoleID")] pub fn MPGetNextConsoleID(consoleID: *mut MPConsoleID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextCriticalRegionID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextCriticalRegionID")] pub fn MPGetNextCriticalRegionID(owningProcessID: MPProcessID, criticalRegionID: *mut MPCriticalRegionID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextEventID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextEventID")] pub fn MPGetNextEventID(owningProcessID: MPProcessID, eventID: *mut MPEventID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextID")] pub fn MPGetNextID(kind: MPOpaqueIDClass, id: *mut MPOpaqueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextNotificationID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextNotificationID")] pub fn MPGetNextNotificationID(owningProcessID: MPProcessID, notificationID: *mut MPNotificationID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextProcessID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextProcessID")] pub fn MPGetNextProcessID(processID: *mut MPProcessID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextQueueID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextQueueID")] pub fn MPGetNextQueueID(owningProcessID: MPProcessID, queueID: *mut MPQueueID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextSemaphoreID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextSemaphoreID")] pub fn MPGetNextSemaphoreID(owningProcessID: MPProcessID, semaphoreID: *mut MPSemaphoreID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNextTimerID`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNextTimerID")] pub fn MPGetNextTimerID(owningProcessID: MPProcessID, timerID: *mut MPTimerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetNotificationInfo`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetNotificationInfo")] pub fn MPGetNotificationInfo(id: MPNotificationID, version: PBVersion, info_o: *mut MPNotificationInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetPageSize`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetPageSize")] pub fn MPGetPageSize(pageClass: MPPageSizeClass) -> ByteCount;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetPageSizeClasses`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetPageSizeClasses")] pub fn MPGetPageSizeClasses() -> MPPageSizeClass;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetQueueInfo`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetQueueInfo")] pub fn MPGetQueueInfo(id: MPQueueID, version: PBVersion, info_o: *mut MPQueueInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MPGetSemaphoreInfo`, from the SDK's `Multiprocessing`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MPGetSemaphoreInfo")] pub fn MPGetSemaphoreInfo(id: MPSemaphoreID, version: PBVersion, info_o: *mut MPSemaphoreInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLAddServiceToServicesList`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLAddServiceToServicesList")] pub fn NSLAddServiceToServicesList(serviceList: NSLServicesList, serviceType: NSLServiceType) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLCancelRequest`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLCancelRequest")] pub fn NSLCancelRequest(ref_: NSLRequestRef) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLCloseNavigationAPI`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLCloseNavigationAPI")] pub fn NSLCloseNavigationAPI(theClient: NSLClientRef);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLContinueLookup`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLContinueLookup")] pub fn NSLContinueLookup(asyncInfo: *mut NSLClientAsyncInfo) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLCopyNeighborhood`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLCopyNeighborhood")] pub fn NSLCopyNeighborhood(neighborhood: NSLNeighborhood) -> NSLNeighborhood;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLDeleteRequest`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLDeleteRequest")] pub fn NSLDeleteRequest(ref_: NSLRequestRef) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLDisposeServicesList`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLDisposeServicesList")] pub fn NSLDisposeServicesList(theList: NSLServicesList);
}

/// `NSLDisposeThread`, from the SDK's `NSL`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NSLDisposeThread(threadToDump: ThreadID, threadResult: *mut c_void, recycleThread: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLDisposeThread")] fn NSLDisposeThread(threadToDump: ThreadID, threadResult: *mut c_void, recycleThread: Boolean) -> u32; }
    let __r = NSLDisposeThread(threadToDump, threadResult, recycleThread);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLErrorToString`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLErrorToString")] pub fn NSLErrorToString(theErr: NSLError, errorString: *mut c_char, solutionString: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLFreeNeighborhood`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLFreeNeighborhood")] pub fn NSLFreeNeighborhood(neighborhood: NSLNeighborhood) -> NSLNeighborhood;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLGetDefaultDialogOptions`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetDefaultDialogOptions")] pub fn NSLGetDefaultDialogOptions(dialogOptions: *mut NSLDialogOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLGetErrorStringsFromResource`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetErrorStringsFromResource")] pub fn NSLGetErrorStringsFromResource(theErr: OSStatus, fileSpecPtr: FSSpecPtr, errorResID: SInt16, errorString: *mut c_char, solutionString: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLGetNameFromNeighborhood`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetNameFromNeighborhood")] pub fn NSLGetNameFromNeighborhood(neighborhood: NSLNeighborhood, name: *mut *mut c_char, length: *mut i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLGetNeighborhoodLength`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetNeighborhoodLength")] pub fn NSLGetNeighborhoodLength(neighborhood: NSLNeighborhood) -> i32;
}

/// `NSLGetNextNeighborhood`, from the SDK's `NSL`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NSLGetNextNeighborhood(infoPtr: NSLClientAsyncInfoPtr, neighborhood: *mut NSLNeighborhood, neighborhoodlength: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetNextNeighborhood")] fn NSLGetNextNeighborhood(infoPtr: NSLClientAsyncInfoPtr, neighborhood: *mut NSLNeighborhood, neighborhoodlength: *mut i32) -> u32; }
    let __r = NSLGetNextNeighborhood(infoPtr, neighborhood, neighborhoodlength);
    __r as Boolean
}

/// `NSLGetNextUrl`, from the SDK's `NSL`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NSLGetNextUrl(infoPtr: NSLClientAsyncInfoPtr, urlPtr: *mut *mut c_char, urlLength: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetNextUrl")] fn NSLGetNextUrl(infoPtr: NSLClientAsyncInfoPtr, urlPtr: *mut *mut c_char, urlLength: *mut i32) -> u32; }
    let __r = NSLGetNextUrl(infoPtr, urlPtr, urlLength);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLGetServiceFromURL`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLGetServiceFromURL")] pub fn NSLGetServiceFromURL(theURL: *mut c_char, svcString: *mut *mut c_char, svcLen: *mut UInt16) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLHexDecodeText`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLHexDecodeText")] pub fn NSLHexDecodeText(encodedText: *mut c_char, encodedTextLen: UInt16, decodedTextBuffer: *mut c_char, decodedTextBufferLen: *mut UInt16, textChanged: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLHexEncodeText`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLHexEncodeText")] pub fn NSLHexEncodeText(rawText: *mut c_char, rawTextLen: UInt16, newTextBuffer: *mut c_char, newTextBufferLen: *mut UInt16, textChanged: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLLibraryVersion`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLLibraryVersion")] pub fn NSLLibraryVersion() -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLMakeNewNeighborhood`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLMakeNewNeighborhood")] pub fn NSLMakeNewNeighborhood(name: *mut c_char, protocolList: *mut c_char) -> NSLNeighborhood;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLMakeNewServicesList`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLMakeNewServicesList")] pub fn NSLMakeNewServicesList(initialServiceList: *mut c_char) -> NSLServicesList;
}

/// `NSLNewThread`, from the SDK's `NSL`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NSLNewThread(threadStyle: ThreadStyle, threadEntry: ThreadEntryProcPtr, threadParam: *mut c_void, stackSize: Size, options: ThreadOptions, threadResult: *mut *mut c_void, threadMade: *mut ThreadID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLNewThread")] fn NSLNewThread(threadStyle: ThreadStyle, threadEntry: ThreadEntryProcPtr, threadParam: *mut c_void, stackSize: Size, options: ThreadOptions, threadResult: *mut *mut c_void, threadMade: *mut ThreadID) -> u32; }
    let __r = NSLNewThread(threadStyle, threadEntry, threadParam, stackSize, options, threadResult, threadMade);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLOpenNavigationAPI`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLOpenNavigationAPI")] pub fn NSLOpenNavigationAPI(newref: *mut NSLClientRef) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLPrepareRequest`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLPrepareRequest")] pub fn NSLPrepareRequest(notifier: NSLClientNotifyUPP, contextPtr: *mut c_void, theClient: NSLClientRef, ref_: *mut NSLRequestRef, bufPtr: *mut c_char, bufLen: u32, infoPtr: *mut NSLClientAsyncInfoPtr) -> NSLError;
}

/// `NSLServiceIsInServiceList`, from the SDK's `NSL`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NSLServiceIsInServiceList(serviceList: NSLServicesList, svcToFind: NSLServiceType) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLServiceIsInServiceList")] fn NSLServiceIsInServiceList(serviceList: NSLServicesList, svcToFind: NSLServiceType) -> u32; }
    let __r = NSLServiceIsInServiceList(serviceList, svcToFind);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLStandardDeregisterURL`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLStandardDeregisterURL")] pub fn NSLStandardDeregisterURL(urlToDeregister: NSLPath, neighborhoodToDeregisterIn: NSLNeighborhood) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLStandardGetURL`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLStandardGetURL")] pub fn NSLStandardGetURL(dialogOptions: *mut NSLDialogOptions, eventproc: NSLEventUPP, eventProcContextPtr: *mut c_void, filterproc: NSLURLFilterUPP, serviceTypeList: *mut c_char, urlSelectedURL: *mut *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLStandardRegisterURL`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLStandardRegisterURL")] pub fn NSLStandardRegisterURL(urlToRegister: NSLPath, neighborhoodToRegisterIn: NSLNeighborhood) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSLStartNeighborhoodLookup`, from the SDK's `NSL`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSLStartNeighborhoodLookup")] pub fn NSLStartNeighborhoodLookup(ref_: NSLRequestRef, neighborhood: NSLNeighborhood, asyncInfo: *mut NSLClientAsyncInfo) -> NSLError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIDDispose`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIDDispose")] pub fn RegistryEntryIDDispose(id: *mut RegEntryID);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIterateCreate`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIterateCreate")] pub fn RegistryEntryIterateCreate(cookie: *mut RegEntryIter) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIterateDispose`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIterateDispose")] pub fn RegistryEntryIterateDispose(cookie: *mut RegEntryIter);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIterate`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIterate")] pub fn RegistryEntryIterate(cookie: *mut RegEntryIter, relationship: RegEntryIterationOp, foundEntry: *mut RegEntryID, done: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyCreate`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyCreate")] pub fn RegistryPropertyCreate(entryID: *const RegEntryID, propertyName: *const RegPropertyName, propertyValue: *const c_void, propertySize: RegPropertyValueSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyGetSize`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyGetSize")] pub fn RegistryPropertyGetSize(entryID: *const RegEntryID, propertyName: *const RegPropertyName, propertySize: *mut RegPropertyValueSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyGet`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyGet")] pub fn RegistryPropertyGet(entryID: *const RegEntryID, propertyName: *const RegPropertyName, propertyValue: *mut c_void, propertySize: *mut RegPropertyValueSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertySet`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertySet")] pub fn RegistryPropertySet(entryID: *const RegEntryID, propertyName: *const RegPropertyName, propertyValue: *const c_void, propertySize: RegPropertyValueSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryCStrEntryCreate`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryCStrEntryCreate")] pub fn RegistryCStrEntryCreate(parentEntry: *const RegEntryID, name: *const RegCStrPathName, newEntry: *mut RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryCStrEntryLookup`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryCStrEntryLookup")] pub fn RegistryCStrEntryLookup(searchPointID: *const RegEntryID, pathName: *const RegCStrPathName, foundEntry: *mut RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryCStrEntryToName`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryCStrEntryToName")] pub fn RegistryCStrEntryToName(entryID: *const RegEntryID, parentEntry: *mut RegEntryID, nameComponent: *mut RegCStrEntryName, done: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryCStrEntryToPath`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryCStrEntryToPath")] pub fn RegistryCStrEntryToPath(entryID: *const RegEntryID, pathName: *mut RegCStrPathName, pathSize: RegPathNameSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryDelete`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryDelete")] pub fn RegistryEntryDelete(id: *const RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryGetMod`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryGetMod")] pub fn RegistryEntryGetMod(entry: *const RegEntryID, modifiers: *mut RegEntryModifiers) -> OSStatus;
}

/// `RegistryEntryIDCompare`, from the SDK's `NameRegistry`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RegistryEntryIDCompare(id1: *const RegEntryID, id2: *const RegEntryID) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIDCompare")] fn RegistryEntryIDCompare(id1: *const RegEntryID, id2: *const RegEntryID) -> u32; }
    let __r = RegistryEntryIDCompare(id1, id2);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIDCopy`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIDCopy")] pub fn RegistryEntryIDCopy(src: *const RegEntryID, dst: *mut RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIDInit`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIDInit")] pub fn RegistryEntryIDInit(id: *mut RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryIterateSet`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryIterateSet")] pub fn RegistryEntryIterateSet(cookie: *mut RegEntryIter, startEntryID: *const RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryMod`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryMod")] pub fn RegistryEntryMod(cookie: *mut RegEntryIter, relationship: RegEntryIterationOp, foundEntry: *mut RegEntryID, done: *mut Boolean, matchingModifiers: RegEntryModifiers) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryPropertyMod`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryPropertyMod")] pub fn RegistryEntryPropertyMod(cookie: *mut RegEntryIter, relationship: RegEntryIterationOp, foundEntry: *mut RegEntryID, done: *mut Boolean, matchingModifiers: RegEntryModifiers) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntrySearch`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntrySearch")] pub fn RegistryEntrySearch(cookie: *mut RegEntryIter, relationship: RegEntryIterationOp, foundEntry: *mut RegEntryID, done: *mut Boolean, propertyName: *const RegPropertyName, propertyValue: *const c_void, propertySize: RegPropertyValueSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntrySetMod`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntrySetMod")] pub fn RegistryEntrySetMod(entry: *const RegEntryID, modifiers: RegEntryModifiers) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryEntryToPathSize`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryEntryToPathSize")] pub fn RegistryEntryToPathSize(entryID: *const RegEntryID, pathSize: *mut RegPathNameSize) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyDelete`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyDelete")] pub fn RegistryPropertyDelete(entryID: *const RegEntryID, propertyName: *const RegPropertyName) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyGetMod`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyGetMod")] pub fn RegistryPropertyGetMod(entry: *const RegEntryID, name: *const RegPropertyName, modifiers: *mut RegPropertyModifiers) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyIterate`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyIterate")] pub fn RegistryPropertyIterate(cookie: *mut RegPropertyIter, foundProperty: *mut RegPropertyName, done: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyIterateCreate`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyIterateCreate")] pub fn RegistryPropertyIterateCreate(entry: *const RegEntryID, cookie: *mut RegPropertyIter) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertyIterateDispose`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertyIterateDispose")] pub fn RegistryPropertyIterateDispose(cookie: *mut RegPropertyIter) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RegistryPropertySetMod`, from the SDK's `NameRegistry`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RegistryPropertySetMod")] pub fn RegistryPropertySetMod(entry: *const RegEntryID, name: *const RegPropertyName, modifiers: RegPropertyModifiers) -> OSStatus;
}

/// `NavServicesCanRun`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavServicesCanRun() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavServicesCanRun")] fn NavServicesCanRun() -> u32; }
    let __r = NavServicesCanRun();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NavLibraryVersion`, from the SDK's `Navigation`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavLibraryVersion")] pub fn NavLibraryVersion() -> u32;
}

/// `NavLoad`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavLoad() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavLoad")] fn NavLoad() -> u32; }
    let __r = NavLoad();
    __r as OSErr
}

/// `NavUnload`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavUnload() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavUnload")] fn NavUnload() -> u32; }
    let __r = NavUnload();
    __r as OSErr
}

/// `NavDisposeReply`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavDisposeReply(reply: *mut NavReplyRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavDisposeReply")] fn NavDisposeReply(reply: *mut NavReplyRecord) -> u32; }
    let __r = NavDisposeReply(reply);
    __r as OSErr
}

/// `NavGetFile`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavGetFile(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, previewProc: NavPreviewUPP, filterProc: NavObjectFilterUPP, typeList: NavTypeListHandle, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavGetFile")] fn NavGetFile(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, previewProc: NavPreviewUPP, filterProc: NavObjectFilterUPP, typeList: NavTypeListHandle, callBackUD: *mut c_void) -> u32; }
    let __r = NavGetFile(defaultLocation, reply, dialogOptions, eventProc, previewProc, filterProc, typeList, callBackUD);
    __r as OSErr
}

/// `NavChooseFile`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavChooseFile(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, previewProc: NavPreviewUPP, filterProc: NavObjectFilterUPP, typeList: NavTypeListHandle, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavChooseFile")] fn NavChooseFile(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, previewProc: NavPreviewUPP, filterProc: NavObjectFilterUPP, typeList: NavTypeListHandle, callBackUD: *mut c_void) -> u32; }
    let __r = NavChooseFile(defaultLocation, reply, dialogOptions, eventProc, previewProc, filterProc, typeList, callBackUD);
    __r as OSErr
}

/// `NavTranslateFile`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavTranslateFile(translateInfo: *mut NavReplyRecord, howToTranslate: NavTranslationOptions) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavTranslateFile")] fn NavTranslateFile(translateInfo: *mut NavReplyRecord, howToTranslate: NavTranslationOptions) -> u32; }
    let __r = NavTranslateFile(translateInfo, howToTranslate);
    __r as OSErr
}

/// `NavChooseVolume`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavChooseVolume(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, filterProc: NavObjectFilterUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavChooseVolume")] fn NavChooseVolume(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, filterProc: NavObjectFilterUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavChooseVolume(defaultLocation, reply, dialogOptions, eventProc, filterProc, callBackUD);
    __r as OSErr
}

/// `NavChooseFolder`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavChooseFolder(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, filterProc: NavObjectFilterUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavChooseFolder")] fn NavChooseFolder(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, filterProc: NavObjectFilterUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavChooseFolder(defaultLocation, reply, dialogOptions, eventProc, filterProc, callBackUD);
    __r as OSErr
}

/// `NavChooseObject`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavChooseObject(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, filterProc: NavObjectFilterUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavChooseObject")] fn NavChooseObject(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, filterProc: NavObjectFilterUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavChooseObject(defaultLocation, reply, dialogOptions, eventProc, filterProc, callBackUD);
    __r as OSErr
}

/// `NavNewFolder`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavNewFolder(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavNewFolder")] fn NavNewFolder(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavNewFolder(defaultLocation, reply, dialogOptions, eventProc, callBackUD);
    __r as OSErr
}

/// `NavPutFile`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavPutFile(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, fileType: OSType, fileCreator: OSType, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavPutFile")] fn NavPutFile(defaultLocation: *mut AEDesc, reply: *mut NavReplyRecord, dialogOptions: *mut NavDialogOptions, eventProc: NavEventUPP, fileType: OSType, fileCreator: OSType, callBackUD: *mut c_void) -> u32; }
    let __r = NavPutFile(defaultLocation, reply, dialogOptions, eventProc, fileType, fileCreator, callBackUD);
    __r as OSErr
}

/// `NavAskSaveChanges`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavAskSaveChanges(dialogOptions: *mut NavDialogOptions, action: NavAskSaveChangesAction, reply: *mut NavAskSaveChangesResult, eventProc: NavEventUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavAskSaveChanges")] fn NavAskSaveChanges(dialogOptions: *mut NavDialogOptions, action: NavAskSaveChangesAction, reply: *mut NavAskSaveChangesResult, eventProc: NavEventUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavAskSaveChanges(dialogOptions, action, reply, eventProc, callBackUD);
    __r as OSErr
}

/// `NavCustomAskSaveChanges`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavCustomAskSaveChanges(dialogOptions: *mut NavDialogOptions, reply: *mut NavAskSaveChangesResult, eventProc: NavEventUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavCustomAskSaveChanges")] fn NavCustomAskSaveChanges(dialogOptions: *mut NavDialogOptions, reply: *mut NavAskSaveChangesResult, eventProc: NavEventUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavCustomAskSaveChanges(dialogOptions, reply, eventProc, callBackUD);
    __r as OSErr
}

/// `NavAskDiscardChanges`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavAskDiscardChanges(dialogOptions: *mut NavDialogOptions, reply: *mut NavAskDiscardChangesResult, eventProc: NavEventUPP, callBackUD: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavAskDiscardChanges")] fn NavAskDiscardChanges(dialogOptions: *mut NavDialogOptions, reply: *mut NavAskDiscardChangesResult, eventProc: NavEventUPP, callBackUD: *mut c_void) -> u32; }
    let __r = NavAskDiscardChanges(dialogOptions, reply, eventProc, callBackUD);
    __r as OSErr
}

/// `NavCompleteSave`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavCompleteSave(translateInfo: *mut NavReplyRecord, howToTranslate: NavTranslationOptions) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavCompleteSave")] fn NavCompleteSave(translateInfo: *mut NavReplyRecord, howToTranslate: NavTranslationOptions) -> u32; }
    let __r = NavCompleteSave(translateInfo, howToTranslate);
    __r as OSErr
}

/// `NavCreatePreview`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavCreatePreview(theObject: *mut AEDesc, previewDataType: OSType, previewData: *const c_void, previewDataSize: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavCreatePreview")] fn NavCreatePreview(theObject: *mut AEDesc, previewDataType: OSType, previewData: *const c_void, previewDataSize: Size) -> u32; }
    let __r = NavCreatePreview(theObject, previewDataType, previewData, previewDataSize);
    __r as OSErr
}

/// `NavCustomControl`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavCustomControl(context: NavContext, selector: NavCustomControlMessage, parms: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavCustomControl")] fn NavCustomControl(context: NavContext, selector: NavCustomControlMessage, parms: *mut c_void) -> u32; }
    let __r = NavCustomControl(context, selector, parms);
    __r as OSErr
}

/// `NavGetDefaultDialogOptions`, from the SDK's `Navigation`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NavGetDefaultDialogOptions(dialogOptions: *mut NavDialogOptions) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NavGetDefaultDialogOptions")] fn NavGetDefaultDialogOptions(dialogOptions: *mut NavDialogOptions) -> u32; }
    let __r = NavGetDefaultDialogOptions(dialogOptions);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpInitialize`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpInitialize")] pub fn NSpInitialize(inStandardMessageSize: UInt32, inBufferSize: UInt32, inQElements: UInt32, inGameID: NSpGameID, inTimeout: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpInstallCallbackHandler`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpInstallCallbackHandler")] pub fn NSpInstallCallbackHandler(inHandler: NSpCallbackProcPtr, inContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpDoModalJoinDialog`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpDoModalJoinDialog")] pub fn NSpDoModalJoinDialog(inGameType: ConstStr31Param, inEntityListLabel: ConstStr31Param, ioName: *mut Byte, ioPassword: *mut Byte) -> NSpAddressReference;
}

/// `NSpDoModalHostDialog`, from the SDK's `NetSprocket`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NSpDoModalHostDialog(ioProtocolList: NSpProtocolListReference, ioGameName: *mut Byte, ioPlayerName: *mut Byte, ioPassword: *mut Byte) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpDoModalHostDialog")] fn NSpDoModalHostDialog(ioProtocolList: NSpProtocolListReference, ioGameName: *mut Byte, ioPlayerName: *mut Byte, ioPassword: *mut Byte) -> u32; }
    let __r = NSpDoModalHostDialog(ioProtocolList, ioGameName, ioPlayerName, ioPassword);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGame_Host`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGame_Host")] pub fn NSpGame_Host(outGame: *mut NSpGameReference, inProtocolList: NSpProtocolListReference, inMaxPlayers: UInt32, inGameName: ConstStr31Param, inPassword: ConstStr31Param, inPlayerName: ConstStr31Param, inPlayerType: NSpPlayerType, inTopology: NSpTopology, inFlags: NSpFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGame_Join`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGame_Join")] pub fn NSpGame_Join(outGame: *mut NSpGameReference, inAddress: NSpAddressReference, inName: ConstStr31Param, inPassword: ConstStr31Param, inType: NSpPlayerType, inUserDataLen: UInt32, inUserData: *mut c_void, inFlags: NSpFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGame_EnableAdvertising`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGame_EnableAdvertising")] pub fn NSpGame_EnableAdvertising(inGame: NSpGameReference, inProtocol: NSpProtocolReference, inEnable: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGame_Dispose`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGame_Dispose")] pub fn NSpGame_Dispose(inGame: NSpGameReference, inFlags: NSpFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpInstallJoinRequestHandler`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpInstallJoinRequestHandler")] pub fn NSpInstallJoinRequestHandler(inHandler: NSpJoinRequestHandlerProcPtr, inContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpMessage_Send`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpMessage_Send")] pub fn NSpMessage_Send(inGame: NSpGameReference, inMessage: *mut NSpMessageHeader, inFlags: NSpFlags) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpMessage_Get`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpMessage_Get")] pub fn NSpMessage_Get(inGame: NSpGameReference) -> *mut NSpMessageHeader;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpMessage_Release`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpMessage_Release")] pub fn NSpMessage_Release(inGame: NSpGameReference, inMessage: *mut NSpMessageHeader);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpInstallAsyncMessageHandler`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpInstallAsyncMessageHandler")] pub fn NSpInstallAsyncMessageHandler(inHandler: NSpMessageHandlerProcPtr, inContext: *mut c_void) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocol_New`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocol_New")] pub fn NSpProtocol_New(inDefinitionString: *const c_char, outReference: *mut NSpProtocolReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocol_Dispose`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocol_Dispose")] pub fn NSpProtocol_Dispose(inProtocolRef: NSpProtocolReference);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocol_ExtractDefinitionString`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocol_ExtractDefinitionString")] pub fn NSpProtocol_ExtractDefinitionString(inProtocolRef: NSpProtocolReference, outDefinitionString: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_New`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_New")] pub fn NSpProtocolList_New(inProtocolRef: NSpProtocolReference, outList: *mut NSpProtocolListReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_Dispose`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_Dispose")] pub fn NSpProtocolList_Dispose(inProtocolList: NSpProtocolListReference);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_Append`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_Append")] pub fn NSpProtocolList_Append(inProtocolList: NSpProtocolListReference, inProtocolRef: NSpProtocolReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_Remove`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_Remove")] pub fn NSpProtocolList_Remove(inProtocolList: NSpProtocolListReference, inProtocolRef: NSpProtocolReference) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_RemoveIndexed`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_RemoveIndexed")] pub fn NSpProtocolList_RemoveIndexed(inProtocolList: NSpProtocolListReference, inIndex: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_GetCount`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_GetCount")] pub fn NSpProtocolList_GetCount(inProtocolList: NSpProtocolListReference) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocolList_GetIndexedRef`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocolList_GetIndexedRef")] pub fn NSpProtocolList_GetIndexedRef(inProtocolList: NSpProtocolListReference, inIndex: UInt32) -> NSpProtocolReference;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocol_CreateAppleTalk`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocol_CreateAppleTalk")] pub fn NSpProtocol_CreateAppleTalk(inNBPName: ConstStr31Param, inNBPType: ConstStr31Param, inMaxRTT: UInt32, inMinThruput: UInt32) -> NSpProtocolReference;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpProtocol_CreateIP`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpProtocol_CreateIP")] pub fn NSpProtocol_CreateIP(inPort: InetPort, inMaxRTT: UInt32, inMinThruput: UInt32) -> NSpProtocolReference;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_GetMyID`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_GetMyID")] pub fn NSpPlayer_GetMyID(inGame: NSpGameReference) -> NSpPlayerID;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_GetInfo`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_GetInfo")] pub fn NSpPlayer_GetInfo(inGame: NSpGameReference, inPlayerID: NSpPlayerID, outInfo: *mut NSpPlayerInfoPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_ReleaseInfo`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_ReleaseInfo")] pub fn NSpPlayer_ReleaseInfo(inGame: NSpGameReference, inInfo: NSpPlayerInfoPtr);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_GetEnumeration`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_GetEnumeration")] pub fn NSpPlayer_GetEnumeration(inGame: NSpGameReference, outPlayers: *mut NSpPlayerEnumerationPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_ReleaseEnumeration`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_ReleaseEnumeration")] pub fn NSpPlayer_ReleaseEnumeration(inGame: NSpGameReference, inPlayers: NSpPlayerEnumerationPtr);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_GetRoundTripTime`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_GetRoundTripTime")] pub fn NSpPlayer_GetRoundTripTime(inGame: NSpGameReference, inPlayer: NSpPlayerID, inTimeout: UInt32) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpPlayer_GetThruput`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpPlayer_GetThruput")] pub fn NSpPlayer_GetThruput(inGame: NSpGameReference, inPlayer: NSpPlayerID, inTimeout: UInt32) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_New`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_New")] pub fn NSpGroup_New(inGame: NSpGameReference, outGroupID: *mut NSpGroupID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_Dispose`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_Dispose")] pub fn NSpGroup_Dispose(inGame: NSpGameReference, inGroupID: NSpGroupID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_AddPlayer`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_AddPlayer")] pub fn NSpGroup_AddPlayer(inGame: NSpGameReference, inGroupID: NSpGroupID, inPlayerID: NSpPlayerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_RemovePlayer`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_RemovePlayer")] pub fn NSpGroup_RemovePlayer(inGame: NSpGameReference, inGroupID: NSpGroupID, inPlayerID: NSpPlayerID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_GetInfo`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_GetInfo")] pub fn NSpGroup_GetInfo(inGame: NSpGameReference, inGroupID: NSpGroupID, outInfo: *mut NSpGroupInfoPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_ReleaseInfo`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_ReleaseInfo")] pub fn NSpGroup_ReleaseInfo(inGame: NSpGameReference, inInfo: NSpGroupInfoPtr);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_GetEnumeration`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_GetEnumeration")] pub fn NSpGroup_GetEnumeration(inGame: NSpGameReference, outGroups: *mut NSpGroupEnumerationPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGroup_ReleaseEnumeration`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGroup_ReleaseEnumeration")] pub fn NSpGroup_ReleaseEnumeration(inGame: NSpGameReference, inGroups: NSpGroupEnumerationPtr);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpClearMessageHeader`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpClearMessageHeader")] pub fn NSpClearMessageHeader(inGame: NSpGameReference, ioMessage: *mut NSpMessageHeader);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGetCurrentTimeStamp`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGetCurrentTimeStamp")] pub fn NSpGetCurrentTimeStamp(inGame: NSpGameReference) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpConvertOTAddrToAddressReference`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpConvertOTAddrToAddressReference")] pub fn NSpConvertOTAddrToAddressReference(inAddress: *mut OTAddress) -> NSpAddressReference;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpConvertAddressReferenceToOTAddr`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpConvertAddressReferenceToOTAddr")] pub fn NSpConvertAddressReferenceToOTAddr(inAddress: NSpAddressReference) -> *mut OTAddress;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpReleaseAddressReference`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpReleaseAddressReference")] pub fn NSpReleaseAddressReference(inAddress: NSpAddressReference);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGame_GetInfo`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGame_GetInfo")] pub fn NSpGame_GetInfo(inGame: NSpGameReference, ioInfo: *mut NSpGameInfo) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpGetVersion`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpGetVersion")] pub fn NSpGetVersion() -> NumVersion;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NSpMessage_SendTo`, from the SDK's `NetSprocket`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NSpMessage_SendTo")] pub fn NSpMessage_SendTo(inGame: NSpGameReference, inTo: NSpPlayerID, inWhat: SInt32, inData: *mut c_void, inDataLen: UInt32, inFlags: NSpFlags) -> OSStatus;
}
