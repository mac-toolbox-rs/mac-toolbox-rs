/// `equalpt`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn equalpt(p1: *mut Point, p2: *mut Point) -> Boolean {
    extern "C" { fn __mtb_equalpt(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_equalpt(p1 as usize as u32, p2 as usize as u32);
    (__r as u8) as Boolean
}

/// `equalstring`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn equalstring(s1: *const c_char, s2: *const c_char, casesig: Boolean, diacsig: Boolean) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_equalstring")] fn equalstring(s1: *const c_char, s2: *const c_char, casesig: Boolean, diacsig: Boolean) -> u32; }
    let __r = equalstring(s1, s2, casesig, diacsig);
    __r as Boolean
}
/// `equalstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn equalstring(s1: *const c_char, s2: *const c_char, casesig: Boolean, diacsig: Boolean) -> Boolean {
    extern "C" { fn __mtb_equalstring(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_equalstring(s1 as usize as u32, s2 as usize as u32, casesig as u32, diacsig as u32);
    (__r as u8) as Boolean
}

/// `findcontrol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn findcontrol(p: *mut Point, w: WindowPtr, cp: *mut ControlHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_findcontrol")] fn findcontrol(p: *mut Point, w: WindowPtr, cp: *mut ControlHandle) -> u32; }
    let __r = findcontrol(p, w, cp);
    __r as INTEGER
}
/// `findcontrol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn findcontrol(p: *mut Point, w: WindowPtr, cp: *mut ControlHandle) -> INTEGER {
    extern "C" { fn __mtb_findcontrol(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_findcontrol(p as usize as u32, w as usize as u32, cp as usize as u32);
    (__r as u16) as INTEGER
}

/// `finddialogitem`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn finddialogitem(dp: DialogPtr, pt: *mut Point) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_finddialogitem")] fn finddialogitem(dp: DialogPtr, pt: *mut Point) -> u32; }
    let __r = finddialogitem(dp, pt);
    __r as INTEGER
}
/// `finddialogitem`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn finddialogitem(dp: DialogPtr, pt: *mut Point) -> INTEGER {
    extern "C" { fn __mtb_finddialogitem(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_finddialogitem(dp as usize as u32, pt as usize as u32);
    (__r as u16) as INTEGER
}

/// `findwindow`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn findwindow(p: *mut Point, wpp: *mut WindowPtr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_findwindow")] fn findwindow(p: *mut Point, wpp: *mut WindowPtr) -> u32; }
    let __r = findwindow(p, wpp);
    __r as INTEGER
}
/// `findwindow`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn findwindow(p: *mut Point, wpp: *mut WindowPtr) -> INTEGER {
    extern "C" { fn __mtb_findwindow(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_findwindow(p as usize as u32, wpp as usize as u32);
    (__r as u16) as INTEGER
}

/// `flushvol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn flushvol(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_flushvol")] fn flushvol(voln: *const c_char, vrn: INTEGER) -> u32; }
    let __r = flushvol(voln, vrn);
    __r as OSErr
}
/// `flushvol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn flushvol(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_flushvol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_flushvol(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `fsdelete`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn fsdelete(filen: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fsdelete")] fn fsdelete(filen: *const c_char, vrn: INTEGER) -> u32; }
    let __r = fsdelete(filen, vrn);
    __r as OSErr
}
/// `fsdelete`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn fsdelete(filen: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_fsdelete(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_fsdelete(filen as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

/// `fsopen`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn fsopen(filen: *const c_char, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fsopen")] fn fsopen(filen: *const c_char, vrn: INTEGER, rn: *mut INTEGER) -> u32; }
    let __r = fsopen(filen, vrn, rn);
    __r as OSErr
}
/// `fsopen`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn fsopen(filen: *const c_char, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_fsopen(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_fsopen(filen as usize as u32, vrn as i32 as u32, rn as usize as u32);
    (__r as u16) as OSErr
}

/// `fsrename`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn fsrename(filen: *const c_char, vrn: INTEGER, newf: *const c_char) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_fsrename")] fn fsrename(filen: *const c_char, vrn: INTEGER, newf: *const c_char) -> u32; }
    let __r = fsrename(filen, vrn, newf);
    __r as OSErr
}
/// `fsrename`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn fsrename(filen: *const c_char, vrn: INTEGER, newf: *const c_char) -> OSErr {
    extern "C" { fn __mtb_fsrename(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_fsrename(filen as usize as u32, vrn as i32 as u32, newf as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `get1namedresource`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_get1namedresource")] pub fn get1namedresource(typ: ResType, s: *const c_char) -> Handle;
}
/// `get1namedresource`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn get1namedresource(typ: ResType, s: *const c_char) -> Handle {
    extern "C" { fn __mtb_get1namedresource(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_get1namedresource(typ as u32, s as usize as u32);
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getcontroltitle`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getcontroltitle")] pub fn getcontroltitle(c: ControlHandle, t: *mut c_char);
}
/// `getcontroltitle`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getcontroltitle(c: ControlHandle, t: *mut c_char) {
    extern "C" { fn __mtb_getcontroltitle(_a0: u32, _a1: u32); }
    __mtb_getcontroltitle(c as usize as u32, t as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getdialogitemtext`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getdialogitemtext")] pub fn getdialogitemtext(item: Handle, text: *mut c_char);
}
/// `getdialogitemtext`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getdialogitemtext(item: Handle, text: *mut c_char) {
    extern "C" { fn __mtb_getdialogitemtext(_a0: u32, _a1: u32); }
    __mtb_getdialogitemtext(item as usize as u32, text as usize as u32);
}

/// `getfinfo`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn getfinfo(filen: *const c_char, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getfinfo")] fn getfinfo(filen: *const c_char, vrn: INTEGER, fndrinfo: *mut FInfo) -> u32; }
    let __r = getfinfo(filen, vrn, fndrinfo);
    __r as OSErr
}
/// `getfinfo`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getfinfo(filen: *const c_char, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { fn __mtb_getfinfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_getfinfo(filen as usize as u32, vrn as i32 as u32, fndrinfo as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getfnum`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getfnum")] pub fn getfnum(fnam: *const c_char, fnum: *mut INTEGER);
}
/// `getfnum`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getfnum(fnam: *const c_char, fnum: *mut INTEGER) {
    extern "C" { fn __mtb_getfnum(_a0: u32, _a1: u32); }
    __mtb_getfnum(fnam as usize as u32, fnum as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getfontname`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getfontname")] pub fn getfontname(fnum: INTEGER, fnam: *mut c_char);
}
/// `getfontname`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getfontname(fnum: INTEGER, fnam: *mut c_char) {
    extern "C" { fn __mtb_getfontname(_a0: u32, _a1: u32); }
    __mtb_getfontname(fnum as i32 as u32, fnam as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getindstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getindstring")] pub fn getindstring(s: *mut c_char, sid: INTEGER, index: INTEGER);
}
/// `getindstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getindstring(s: *mut c_char, sid: INTEGER, index: INTEGER) {
    extern "C" { fn __mtb_getindstring(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_getindstring(s as usize as u32, sid as i32 as u32, index as i32 as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getmenuitemtext`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getmenuitemtext")] pub fn getmenuitemtext(mh: MenuHandle, item: INTEGER, str: *mut c_char);
}
/// `getmenuitemtext`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getmenuitemtext(mh: MenuHandle, item: INTEGER, str: *mut c_char) {
    extern "C" { fn __mtb_getmenuitemtext(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_getmenuitemtext(mh as usize as u32, item as i32 as u32, str as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getnamedresource`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getnamedresource")] pub fn getnamedresource(typ: ResType, nam: *const c_char) -> Handle;
}
/// `getnamedresource`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getnamedresource(typ: ResType, nam: *const c_char) -> Handle {
    extern "C" { fn __mtb_getnamedresource(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_getnamedresource(typ as u32, nam as usize as u32);
    __r as usize as Handle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getresinfo`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getresinfo")] pub fn getresinfo(res: Handle, id1: *mut INTEGER, typ: *mut ResType, name: *mut c_char);
}
/// `getresinfo`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getresinfo(res: Handle, id1: *mut INTEGER, typ: *mut ResType, name: *mut c_char) {
    extern "C" { fn __mtb_getresinfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_getresinfo(res as usize as u32, id1 as usize as u32, typ as usize as u32, name as usize as u32);
}

/// `getvinfo`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn getvinfo(drv: INTEGER, voln: *mut c_char, vrn: *mut INTEGER, freeb: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getvinfo")] fn getvinfo(drv: INTEGER, voln: *mut c_char, vrn: *mut INTEGER, freeb: *mut LONGINT) -> u32; }
    let __r = getvinfo(drv, voln, vrn, freeb);
    __r as OSErr
}
/// `getvinfo`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getvinfo(drv: INTEGER, voln: *mut c_char, vrn: *mut INTEGER, freeb: *mut LONGINT) -> OSErr {
    extern "C" { fn __mtb_getvinfo(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_getvinfo(drv as i32 as u32, voln as usize as u32, vrn as usize as u32, freeb as usize as u32);
    (__r as u16) as OSErr
}

/// `getvol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn getvol(voln: *mut c_char, vrn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getvol")] fn getvol(voln: *mut c_char, vrn: *mut INTEGER) -> u32; }
    let __r = getvol(voln, vrn);
    __r as OSErr
}
/// `getvol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getvol(voln: *mut c_char, vrn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_getvol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_getvol(voln as usize as u32, vrn as usize as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `getwtitle`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_getwtitle")] pub fn getwtitle(w: WindowPtr, t: *mut c_char);
}
/// `getwtitle`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn getwtitle(w: WindowPtr, t: *mut c_char) {
    extern "C" { fn __mtb_getwtitle(_a0: u32, _a1: u32); }
    __mtb_getwtitle(w as usize as u32, t as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `growwindow`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_growwindow")] pub fn growwindow(w: WindowPtr, startp: *mut Point, rp: *const Rect) -> LONGINT;
}
/// `growwindow`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn growwindow(w: WindowPtr, startp: *mut Point, rp: *const Rect) -> LONGINT {
    extern "C" { fn __mtb_growwindow(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_growwindow(w as usize as u32, startp as usize as u32, rp as usize as u32);
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `insertmenuitem`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_insertmenuitem")] pub fn insertmenuitem(mh: MenuHandle, str: *const c_char, after: INTEGER);
}
/// `insertmenuitem`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn insertmenuitem(mh: MenuHandle, str: *const c_char, after: INTEGER) {
    extern "C" { fn __mtb_insertmenuitem(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_insertmenuitem(mh as usize as u32, str as usize as u32, after as i32 as u32);
}

/// `iucomppstring`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn iucomppstring(aStr: *const c_char, bStr: *const c_char, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iucomppstring")] fn iucomppstring(aStr: *const c_char, bStr: *const c_char, itl2Handle: Handle) -> u32; }
    let __r = iucomppstring(aStr, bStr, itl2Handle);
    __r as INTEGER
}
/// `iucomppstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iucomppstring(aStr: *const c_char, bStr: *const c_char, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_iucomppstring(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_iucomppstring(aStr as usize as u32, bStr as usize as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `iucompstring`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn iucompstring(str1: *const c_char, str2: *const c_char) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iucompstring")] fn iucompstring(str1: *const c_char, str2: *const c_char) -> u32; }
    let __r = iucompstring(str1, str2);
    __r as INTEGER
}
/// `iucompstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iucompstring(str1: *const c_char, str2: *const c_char) -> INTEGER {
    extern "C" { fn __mtb_iucompstring(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_iucompstring(str1 as usize as u32, str2 as usize as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `iudatepstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iudatepstring")] pub fn iudatepstring(date: LONGINT, form: DateForm, p: *mut c_char, h: Handle);
}
/// `iudatepstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iudatepstring(date: LONGINT, form: DateForm, p: *mut c_char, h: Handle) {
    extern "C" { fn __mtb_iudatepstring(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_iudatepstring(date as u32, form as i32 as u32, p as usize as u32, h as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `iudatestring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iudatestring")] pub fn iudatestring(date: LONGINT, form: DateForm, p: *mut c_char);
}
/// `iudatestring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iudatestring(date: LONGINT, form: DateForm, p: *mut c_char) {
    extern "C" { fn __mtb_iudatestring(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_iudatestring(date as u32, form as i32 as u32, p as usize as u32);
}

/// `iuequalpstring`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn iuequalpstring(aStr: *const c_char, bStr: *const c_char, itl2Handle: Handle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iuequalpstring")] fn iuequalpstring(aStr: *const c_char, bStr: *const c_char, itl2Handle: Handle) -> u32; }
    let __r = iuequalpstring(aStr, bStr, itl2Handle);
    __r as INTEGER
}
/// `iuequalpstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iuequalpstring(aStr: *const c_char, bStr: *const c_char, itl2Handle: Handle) -> INTEGER {
    extern "C" { fn __mtb_iuequalpstring(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_iuequalpstring(aStr as usize as u32, bStr as usize as u32, itl2Handle as usize as u32);
    (__r as u16) as INTEGER
}

/// `iuequalstring`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn iuequalstring(str1: *const c_char, str2: *const c_char) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iuequalstring")] fn iuequalstring(str1: *const c_char, str2: *const c_char) -> u32; }
    let __r = iuequalstring(str1, str2);
    __r as INTEGER
}
/// `iuequalstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iuequalstring(str1: *const c_char, str2: *const c_char) -> INTEGER {
    extern "C" { fn __mtb_iuequalstring(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_iuequalstring(str1 as usize as u32, str2 as usize as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `iuldatestring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iuldatestring")] pub fn iuldatestring(datetimep: *mut LongDateTime, longflag: DateForm, result: *mut c_char, intlhand: Handle);
}
/// `iuldatestring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iuldatestring(datetimep: *mut LongDateTime, longflag: DateForm, result: *mut c_char, intlhand: Handle) {
    extern "C" { fn __mtb_iuldatestring(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_iuldatestring(datetimep as usize as u32, longflag as i32 as u32, result as usize as u32, intlhand as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `iultimestring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iultimestring")] pub fn iultimestring(datetimep: *mut LongDateTime, wantseconds: Boolean, result: *mut c_char, intlhand: Handle);
}
/// `iultimestring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iultimestring(datetimep: *mut LongDateTime, wantseconds: Boolean, result: *mut c_char, intlhand: Handle) {
    extern "C" { fn __mtb_iultimestring(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_iultimestring(datetimep as usize as u32, wantseconds as u32, result as usize as u32, intlhand as usize as u32);
}

/// `iustringorder`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn iustringorder(aStr: *const c_char, bStr: *const c_char, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iustringorder")] fn iustringorder(aStr: *const c_char, bStr: *const c_char, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> u32; }
    let __r = iustringorder(aStr, bStr, aScript, bScript, aLang, bLang);
    __r as INTEGER
}
/// `iustringorder`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iustringorder(aStr: *const c_char, bStr: *const c_char, aScript: ScriptCode, bScript: ScriptCode, aLang: LangCode, bLang: LangCode) -> INTEGER {
    extern "C" { fn __mtb_iustringorder(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32) -> u32; }
    let __r = __mtb_iustringorder(aStr as usize as u32, bStr as usize as u32, aScript as i32 as u32, bScript as i32 as u32, aLang as i32 as u32, bLang as i32 as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `iutimepstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iutimepstring")] pub fn iutimepstring(date: LONGINT, secs: Boolean, p: *mut c_char, h: Handle);
}
/// `iutimepstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iutimepstring(date: LONGINT, secs: Boolean, p: *mut c_char, h: Handle) {
    extern "C" { fn __mtb_iutimepstring(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_iutimepstring(date as u32, secs as u32, p as usize as u32, h as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `iutimestring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_iutimestring")] pub fn iutimestring(date: LONGINT, secs: Boolean, p: *mut c_char);
}
/// `iutimestring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn iutimestring(date: LONGINT, secs: Boolean, p: *mut c_char) {
    extern "C" { fn __mtb_iutimestring(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_iutimestring(date as u32, secs as u32, p as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `laddtocell`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_laddtocell")] pub fn laddtocell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle);
}
/// `laddtocell`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn laddtocell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_laddtocell(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_laddtocell(dp as usize as u32, dl as i32 as u32, &cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lcellsize`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lcellsize")] pub fn lcellsize(csize: *mut Point, list: ListHandle);
}
/// `lcellsize`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lcellsize(csize: *mut Point, list: ListHandle) {
    extern "C" { fn __mtb_lcellsize(_a0: u32, _a1: u32); }
    __mtb_lcellsize(csize as usize as u32, list as usize as u32);
}

/// `lclick`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn lclick(pt: *mut Point, mods: INTEGER, list: ListHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lclick")] fn lclick(pt: *mut Point, mods: INTEGER, list: ListHandle) -> u32; }
    let __r = lclick(pt, mods, list);
    __r as Boolean
}
/// `lclick`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lclick(pt: *mut Point, mods: INTEGER, list: ListHandle) -> Boolean {
    extern "C" { fn __mtb_lclick(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_lclick(pt as usize as u32, mods as i32 as u32, list as usize as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lclrcell`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lclrcell")] pub fn lclrcell(cell: Cell, list: ListHandle);
}
/// `lclrcell`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lclrcell(cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_lclrcell(_a0: u32, _a1: u32); }
    __mtb_lclrcell(&cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ldraw`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ldraw")] pub fn ldraw(cell: Cell, list: ListHandle);
}
/// `ldraw`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ldraw(cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_ldraw(_a0: u32, _a1: u32); }
    __mtb_ldraw(&cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lgetcell`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lgetcell")] pub fn lgetcell(dp: Ptr, dlp: *mut INTEGER, cell: Cell, list: ListHandle);
}
/// `lgetcell`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lgetcell(dp: Ptr, dlp: *mut INTEGER, cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_lgetcell(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_lgetcell(dp as usize as u32, dlp as usize as u32, &cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lgetcelldatalocation`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lgetcelldatalocation")] pub fn lgetcelldatalocation(offsetp: *mut INTEGER, lenp: *mut INTEGER, cell: Cell, list: ListHandle);
}
/// `lgetcelldatalocation`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lgetcelldatalocation(offsetp: *mut INTEGER, lenp: *mut INTEGER, cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_lgetcelldatalocation(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_lgetcelldatalocation(offsetp as usize as u32, lenp as usize as u32, &cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lnew`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lnew")] pub fn lnew(rview: *const Rect, bounds: *const Rect, csize: *mut Point, proc: INTEGER, wind: WindowPtr, draw: Boolean, grow: Boolean, scrollh: Boolean, scrollv: Boolean) -> ListHandle;
}
/// `lnew`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lnew(rview: *const Rect, bounds: *const Rect, csize: *mut Point, proc: INTEGER, wind: WindowPtr, draw: Boolean, grow: Boolean, scrollh: Boolean, scrollv: Boolean) -> ListHandle {
    extern "C" { fn __mtb_lnew(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32) -> u32; }
    let __r = __mtb_lnew(rview as usize as u32, bounds as usize as u32, csize as usize as u32, proc as i32 as u32, wind as usize as u32, draw as u32, grow as u32, scrollh as u32, scrollv as u32);
    __r as usize as ListHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lrect`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lrect")] pub fn lrect(cellrect: *mut Rect, cell: Cell, list: ListHandle);
}
/// `lrect`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lrect(cellrect: *mut Rect, cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_lrect(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_lrect(cellrect as usize as u32, &cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lsetcell`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lsetcell")] pub fn lsetcell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle);
}
/// `lsetcell`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lsetcell(dp: Ptr, dl: INTEGER, cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_lsetcell(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_lsetcell(dp as usize as u32, dl as i32 as u32, &cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `lsetselect`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_lsetselect")] pub fn lsetselect(setit: Boolean, cell: Cell, list: ListHandle);
}
/// `lsetselect`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn lsetselect(setit: Boolean, cell: Cell, list: ListHandle) {
    extern "C" { fn __mtb_lsetselect(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_lsetselect(setit as u32, &cell as *const Cell as usize as u32, list as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `menuselect`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_menuselect")] pub fn menuselect(p: *mut Point) -> LONGINT;
}
/// `menuselect`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn menuselect(p: *mut Point) -> LONGINT {
    extern "C" { fn __mtb_menuselect(_a0: u32) -> u32; }
    let __r = __mtb_menuselect(p as usize as u32);
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newcolordialog`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newcolordialog")] pub fn newcolordialog(arg0: *mut c_void, arg1: *const Rect, arg2: *const c_char, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT, arg8: Handle) -> DialogPtr;
}
/// `newcolordialog`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newcolordialog(arg0: *mut c_void, arg1: *const Rect, arg2: *const c_char, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT, arg8: Handle) -> DialogPtr {
    extern "C" { fn __mtb_newcolordialog(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32) -> u32; }
    let __r = __mtb_newcolordialog(arg0 as usize as u32, arg1 as usize as u32, arg2 as usize as u32, arg3 as u32, arg4 as i32 as u32, arg5 as usize as u32, arg6 as u32, arg7 as u32, arg8 as usize as u32);
    __r as usize as DialogPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newcontrol`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newcontrol")] pub fn newcontrol(wst: WindowPtr, r: *const Rect, title: *const c_char, vis: Boolean, value: INTEGER, min: INTEGER, max: INTEGER, procid: INTEGER, rc: LONGINT) -> ControlHandle;
}
/// `newcontrol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newcontrol(wst: WindowPtr, r: *const Rect, title: *const c_char, vis: Boolean, value: INTEGER, min: INTEGER, max: INTEGER, procid: INTEGER, rc: LONGINT) -> ControlHandle {
    extern "C" { fn __mtb_newcontrol(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32) -> u32; }
    let __r = __mtb_newcontrol(wst as usize as u32, r as usize as u32, title as usize as u32, vis as u32, value as i32 as u32, min as i32 as u32, max as i32 as u32, procid as i32 as u32, rc as u32);
    __r as usize as ControlHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newcwindow`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newcwindow")] pub fn newcwindow(storage: *mut c_void, arg1: *const Rect, arg2: *const c_char, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT) -> WindowPtr;
}
/// `newcwindow`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newcwindow(storage: *mut c_void, arg1: *const Rect, arg2: *const c_char, arg3: Boolean, arg4: INTEGER, arg5: WindowPtr, arg6: Boolean, arg7: LONGINT) -> WindowPtr {
    extern "C" { fn __mtb_newcwindow(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32) -> u32; }
    let __r = __mtb_newcwindow(storage as usize as u32, arg1 as usize as u32, arg2 as usize as u32, arg3 as u32, arg4 as i32 as u32, arg5 as usize as u32, arg6 as u32, arg7 as u32);
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newdialog`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newdialog")] pub fn newdialog(dst: *mut c_void, r: *const Rect, tit: *const c_char, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT, items: Handle) -> DialogPtr;
}
/// `newdialog`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newdialog(dst: *mut c_void, r: *const Rect, tit: *const c_char, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT, items: Handle) -> DialogPtr {
    extern "C" { fn __mtb_newdialog(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32) -> u32; }
    let __r = __mtb_newdialog(dst as usize as u32, r as usize as u32, tit as usize as u32, vis as u32, procid as i32 as u32, behind as usize as u32, gaflag as u32, rc as u32, items as usize as u32);
    __r as usize as DialogPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newmenu`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newmenu")] pub fn newmenu(mid: INTEGER, str: *const c_char) -> MenuHandle;
}
/// `newmenu`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newmenu(mid: INTEGER, str: *const c_char) -> MenuHandle {
    extern "C" { fn __mtb_newmenu(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_newmenu(mid as i32 as u32, str as usize as u32);
    __r as usize as MenuHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newstring")] pub fn newstring(s: *const c_char) -> StringHandle;
}
/// `newstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newstring(s: *const c_char) -> StringHandle {
    extern "C" { fn __mtb_newstring(_a0: u32) -> u32; }
    let __r = __mtb_newstring(s as usize as u32);
    __r as usize as StringHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `newwindow`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_newwindow")] pub fn newwindow(wst: *mut c_void, r: *const Rect, title: *const c_char, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT) -> WindowPtr;
}
/// `newwindow`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn newwindow(wst: *mut c_void, r: *const Rect, title: *const c_char, vis: Boolean, procid: INTEGER, behind: WindowPtr, gaflag: Boolean, rc: LONGINT) -> WindowPtr {
    extern "C" { fn __mtb_newwindow(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32) -> u32; }
    let __r = __mtb_newwindow(wst as usize as u32, r as usize as u32, title as usize as u32, vis as u32, procid as i32 as u32, behind as usize as u32, gaflag as u32, rc as u32);
    __r as usize as WindowPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `numtostring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_numtostring")] pub fn numtostring(l: LONGINT, s: *mut c_char);
}
/// `numtostring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn numtostring(l: LONGINT, s: *mut c_char) {
    extern "C" { fn __mtb_numtostring(_a0: u32, _a1: u32); }
    __mtb_numtostring(l as u32, s as usize as u32);
}

/// `opendeskacc`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn opendeskacc(acc: *const c_char) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_opendeskacc")] fn opendeskacc(acc: *const c_char) -> u32; }
    let __r = opendeskacc(acc);
    __r as INTEGER
}
/// `opendeskacc`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn opendeskacc(acc: *const c_char) -> INTEGER {
    extern "C" { fn __mtb_opendeskacc(_a0: u32) -> u32; }
    let __r = __mtb_opendeskacc(acc as usize as u32);
    (__r as u16) as INTEGER
}

/// `opendriver`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn opendriver(name: *const c_char, rnp: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_opendriver")] fn opendriver(name: *const c_char, rnp: *mut INTEGER) -> u32; }
    let __r = opendriver(name, rnp);
    __r as OSErr
}
/// `opendriver`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn opendriver(name: *const c_char, rnp: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_opendriver(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_opendriver(name as usize as u32, rnp as usize as u32);
    (__r as u16) as OSErr
}

/// `openresfile`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn openresfile(fn_: *const c_char) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_openresfile")] fn openresfile(fn_: *const c_char) -> u32; }
    let __r = openresfile(fn_);
    __r as INTEGER
}
/// `openresfile`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn openresfile(fn_: *const c_char) -> INTEGER {
    extern "C" { fn __mtb_openresfile(_a0: u32) -> u32; }
    let __r = __mtb_openresfile(fn_ as usize as u32);
    (__r as u16) as INTEGER
}

/// `openrf`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn openrf(filen: *const c_char, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_openrf")] fn openrf(filen: *const c_char, vrn: INTEGER, rn: *mut INTEGER) -> u32; }
    let __r = openrf(filen, vrn, rn);
    __r as OSErr
}
/// `openrf`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn openrf(filen: *const c_char, vrn: INTEGER, rn: *mut INTEGER) -> OSErr {
    extern "C" { fn __mtb_openrf(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_openrf(filen as usize as u32, vrn as i32 as u32, rn as usize as u32);
    (__r as u16) as OSErr
}

/// `openrfperm`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn openrfperm(fn_: *const c_char, vref: INTEGER, perm: Byte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_openrfperm")] fn openrfperm(fn_: *const c_char, vref: INTEGER, perm: Byte) -> u32; }
    let __r = openrfperm(fn_, vref, perm);
    __r as INTEGER
}
/// `openrfperm`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn openrfperm(fn_: *const c_char, vref: INTEGER, perm: Byte) -> INTEGER {
    extern "C" { fn __mtb_openrfperm(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_openrfperm(fn_ as usize as u32, vref as i32 as u32, perm as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `paramtext`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_paramtext")] pub fn paramtext(p0: *const c_char, p1: *const c_char, p2: *const c_char, p3: *const c_char);
}
/// `paramtext`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn paramtext(p0: *const c_char, p1: *const c_char, p2: *const c_char, p3: *const c_char) {
    extern "C" { fn __mtb_paramtext(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_paramtext(p0 as usize as u32, p1 as usize as u32, p2 as usize as u32, p3 as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `pinrect`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_pinrect")] pub fn pinrect(r: *const Rect, p: *mut Point) -> LONGINT;
}
/// `pinrect`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn pinrect(r: *const Rect, p: *mut Point) -> LONGINT {
    extern "C" { fn __mtb_pinrect(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_pinrect(r as usize as u32, p as usize as u32);
    __r as LONGINT
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `pt2rect`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_pt2rect")] pub fn pt2rect(p1: *mut Point, p2: *mut Point, dest: *mut Rect);
}
/// `pt2rect`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn pt2rect(p1: *mut Point, p2: *mut Point, dest: *mut Rect) {
    extern "C" { fn __mtb_pt2rect(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_pt2rect(p1 as usize as u32, p2 as usize as u32, dest as usize as u32);
}

/// `ptinrect`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ptinrect(p: *mut Point, r: *const Rect) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ptinrect")] fn ptinrect(p: *mut Point, r: *const Rect) -> u32; }
    let __r = ptinrect(p, r);
    __r as Boolean
}
/// `ptinrect`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ptinrect(p: *mut Point, r: *const Rect) -> Boolean {
    extern "C" { fn __mtb_ptinrect(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ptinrect(p as usize as u32, r as usize as u32);
    (__r as u8) as Boolean
}

/// `ptinrgn`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ptinrgn(p: *mut Point, rh: RgnHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ptinrgn")] fn ptinrgn(p: *mut Point, rh: RgnHandle) -> u32; }
    let __r = ptinrgn(p, rh);
    __r as Boolean
}
/// `ptinrgn`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ptinrgn(p: *mut Point, rh: RgnHandle) -> Boolean {
    extern "C" { fn __mtb_ptinrgn(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_ptinrgn(p as usize as u32, rh as usize as u32);
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `pttoangle`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_pttoangle")] pub fn pttoangle(rp: *const Rect, p: *mut Point, angle: *mut INTEGER);
}
/// `pttoangle`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn pttoangle(rp: *const Rect, p: *mut Point, angle: *mut INTEGER) {
    extern "C" { fn __mtb_pttoangle(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_pttoangle(rp as usize as u32, p as usize as u32, angle as usize as u32);
}

/// `relstring`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn relstring(s1: *const c_char, s2: *const c_char, casesig: Boolean, diacsig: Boolean) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_relstring")] fn relstring(s1: *const c_char, s2: *const c_char, casesig: Boolean, diacsig: Boolean) -> u32; }
    let __r = relstring(s1, s2, casesig, diacsig);
    __r as INTEGER
}
/// `relstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn relstring(s1: *const c_char, s2: *const c_char, casesig: Boolean, diacsig: Boolean) -> INTEGER {
    extern "C" { fn __mtb_relstring(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_relstring(s1 as usize as u32, s2 as usize as u32, casesig as u32, diacsig as u32);
    (__r as u16) as INTEGER
}

/// `rstflock`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn rstflock(filen: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_rstflock")] fn rstflock(filen: *const c_char, vrn: INTEGER) -> u32; }
    let __r = rstflock(filen, vrn);
    __r as OSErr
}
/// `rstflock`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn rstflock(filen: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_rstflock(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_rstflock(filen as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `setcontroltitle`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setcontroltitle")] pub fn setcontroltitle(c: ControlHandle, t: *const c_char);
}
/// `setcontroltitle`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setcontroltitle(c: ControlHandle, t: *const c_char) {
    extern "C" { fn __mtb_setcontroltitle(_a0: u32, _a1: u32); }
    __mtb_setcontroltitle(c as usize as u32, t as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `setdialogitemtext`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setdialogitemtext")] pub fn setdialogitemtext(item: Handle, text: *const c_char);
}
/// `setdialogitemtext`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setdialogitemtext(item: Handle, text: *const c_char) {
    extern "C" { fn __mtb_setdialogitemtext(_a0: u32, _a1: u32); }
    __mtb_setdialogitemtext(item as usize as u32, text as usize as u32);
}

/// `setfinfo`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn setfinfo(filen: *const c_char, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setfinfo")] fn setfinfo(filen: *const c_char, vrn: INTEGER, fndrinfo: *mut FInfo) -> u32; }
    let __r = setfinfo(filen, vrn, fndrinfo);
    __r as OSErr
}
/// `setfinfo`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setfinfo(filen: *const c_char, vrn: INTEGER, fndrinfo: *mut FInfo) -> OSErr {
    extern "C" { fn __mtb_setfinfo(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_setfinfo(filen as usize as u32, vrn as i32 as u32, fndrinfo as usize as u32);
    (__r as u16) as OSErr
}

/// `setflock`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn setflock(filen: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setflock")] fn setflock(filen: *const c_char, vrn: INTEGER) -> u32; }
    let __r = setflock(filen, vrn);
    __r as OSErr
}
/// `setflock`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setflock(filen: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_setflock(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_setflock(filen as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `setmenuitemtext`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setmenuitemtext")] pub fn setmenuitemtext(mh: MenuHandle, item: INTEGER, str: *const c_char);
}
/// `setmenuitemtext`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setmenuitemtext(mh: MenuHandle, item: INTEGER, str: *const c_char) {
    extern "C" { fn __mtb_setmenuitemtext(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_setmenuitemtext(mh as usize as u32, item as i32 as u32, str as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `setresinfo`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setresinfo")] pub fn setresinfo(res: Handle, id: INTEGER, name: *const c_char);
}
/// `setresinfo`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setresinfo(res: Handle, id: INTEGER, name: *const c_char) {
    extern "C" { fn __mtb_setresinfo(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_setresinfo(res as usize as u32, id as i32 as u32, name as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `setstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setstring")] pub fn setstring(h: StringHandle, s: *const c_char);
}
/// `setstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setstring(h: StringHandle, s: *const c_char) {
    extern "C" { fn __mtb_setstring(_a0: u32, _a1: u32); }
    __mtb_setstring(h as usize as u32, s as usize as u32);
}

/// `setvol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn setvol(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setvol")] fn setvol(voln: *const c_char, vrn: INTEGER) -> u32; }
    let __r = setvol(voln, vrn);
    __r as OSErr
}
/// `setvol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setvol(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_setvol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_setvol(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `setwtitle`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_setwtitle")] pub fn setwtitle(w: WindowPtr, t: *const c_char);
}
/// `setwtitle`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn setwtitle(w: WindowPtr, t: *const c_char) {
    extern "C" { fn __mtb_setwtitle(_a0: u32, _a1: u32); }
    __mtb_setwtitle(w as usize as u32, t as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `sfgetfile`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_sfgetfile")] pub fn sfgetfile(p: *mut Point, prompt: *const c_char, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply);
}
/// `sfgetfile`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn sfgetfile(p: *mut Point, prompt: *const c_char, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply) {
    extern "C" { fn __mtb_sfgetfile(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32); }
    __mtb_sfgetfile(p as usize as u32, prompt as usize as u32, filef as usize as u32, numt as i32 as u32, tl as usize as u32, dh as usize as u32, rep as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `sfpgetfile`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_sfpgetfile")] pub fn sfpgetfile(p: *mut Point, prompt: *const c_char, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP);
}
/// `sfpgetfile`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn sfpgetfile(p: *mut Point, prompt: *const c_char, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP) {
    extern "C" { fn __mtb_sfpgetfile(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32, _a7: u32, _a8: u32); }
    __mtb_sfpgetfile(p as usize as u32, prompt as usize as u32, filef as usize as u32, numt as i32 as u32, tl as usize as u32, dh as usize as u32, rep as usize as u32, dig as i32 as u32, fp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `sfpputfile`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_sfpputfile")] pub fn sfpputfile(p: *mut Point, prompt: *const c_char, name: *const c_char, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP);
}
/// `sfpputfile`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn sfpputfile(p: *mut Point, prompt: *const c_char, name: *const c_char, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP) {
    extern "C" { fn __mtb_sfpputfile(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32, _a5: u32, _a6: u32); }
    __mtb_sfpputfile(p as usize as u32, prompt as usize as u32, name as usize as u32, dh as usize as u32, rep as usize as u32, dig as i32 as u32, fp as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `sfputfile`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_sfputfile")] pub fn sfputfile(p: *mut Point, prompt: *const c_char, name: *const c_char, dh: DlgHookUPP, rep: *mut SFReply);
}
/// `sfputfile`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn sfputfile(p: *mut Point, prompt: *const c_char, name: *const c_char, dh: DlgHookUPP, rep: *mut SFReply) {
    extern "C" { fn __mtb_sfputfile(_a0: u32, _a1: u32, _a2: u32, _a3: u32, _a4: u32); }
    __mtb_sfputfile(p as usize as u32, prompt as usize as u32, name as usize as u32, dh as usize as u32, rep as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `shieldcursor`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_shieldcursor")] pub fn shieldcursor(rp: *mut Rect, p: *mut Point);
}
/// `shieldcursor`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn shieldcursor(rp: *mut Rect, p: *mut Point) {
    extern "C" { fn __mtb_shieldcursor(_a0: u32, _a1: u32); }
    __mtb_shieldcursor(rp as usize as u32, p as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stdline`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stdline")] pub fn stdline(p: *mut Point);
}
/// `stdline`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn stdline(p: *mut Point) {
    extern "C" { fn __mtb_stdline(_a0: u32); }
    __mtb_stdline(p as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stdtext`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stdtext")] pub fn stdtext(n: INTEGER, textbufp: Ptr, num: *mut Point, den: *mut Point);
}
/// `stdtext`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn stdtext(n: INTEGER, textbufp: Ptr, num: *mut Point, den: *mut Point) {
    extern "C" { fn __mtb_stdtext(_a0: u32, _a1: u32, _a2: u32, _a3: u32); }
    __mtb_stdtext(n as i32 as u32, textbufp as usize as u32, num as usize as u32, den as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stringtonum`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stringtonum")] pub fn stringtonum(s: *const c_char, lp: *mut LONGINT);
}
/// `stringtonum`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn stringtonum(s: *const c_char, lp: *mut LONGINT) {
    extern "C" { fn __mtb_stringtonum(_a0: u32, _a1: u32); }
    __mtb_stringtonum(s as usize as u32, lp as usize as u32);
}

/// `stringwidth`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn stringwidth(s: *const c_char) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stringwidth")] fn stringwidth(s: *const c_char) -> u32; }
    let __r = stringwidth(s);
    __r as INTEGER
}
/// `stringwidth`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn stringwidth(s: *const c_char) -> INTEGER {
    extern "C" { fn __mtb_stringwidth(_a0: u32) -> u32; }
    let __r = __mtb_stringwidth(s as usize as u32);
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stuffhex`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stuffhex")] pub fn stuffhex(p: Ptr, s: *const c_char);
}
/// `stuffhex`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn stuffhex(p: Ptr, s: *const c_char) {
    extern "C" { fn __mtb_stuffhex(_a0: u32, _a1: u32); }
    __mtb_stuffhex(p as usize as u32, s as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `subpt`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_subpt")] pub fn subpt(src: *mut Point, dst: *mut Point);
}
/// `subpt`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn subpt(src: *mut Point, dst: *mut Point) {
    extern "C" { fn __mtb_subpt(_a0: u32, _a1: u32); }
    __mtb_subpt(src as usize as u32, dst as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `teclick`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_teclick")] pub fn teclick(p: *mut Point, ext: Boolean, teh: TEHandle);
}
/// `teclick`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn teclick(p: *mut Point, ext: Boolean, teh: TEHandle) {
    extern "C" { fn __mtb_teclick(_a0: u32, _a1: u32, _a2: u32); }
    __mtb_teclick(p as usize as u32, ext as u32, teh as usize as u32);
}

/// `testcontrol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn testcontrol(c: ControlHandle, p: *mut Point) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_testcontrol")] fn testcontrol(c: ControlHandle, p: *mut Point) -> u32; }
    let __r = testcontrol(c, p);
    __r as INTEGER
}
/// `testcontrol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn testcontrol(c: ControlHandle, p: *mut Point) -> INTEGER {
    extern "C" { fn __mtb_testcontrol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_testcontrol(c as usize as u32, p as usize as u32);
    (__r as u16) as INTEGER
}

/// `trackbox`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn trackbox(wp: WindowPtr, pt: *mut Point, part: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_trackbox")] fn trackbox(wp: WindowPtr, pt: *mut Point, part: INTEGER) -> u32; }
    let __r = trackbox(wp, pt, part);
    __r as Boolean
}
/// `trackbox`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn trackbox(wp: WindowPtr, pt: *mut Point, part: INTEGER) -> Boolean {
    extern "C" { fn __mtb_trackbox(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_trackbox(wp as usize as u32, pt as usize as u32, part as i32 as u32);
    (__r as u8) as Boolean
}

/// `trackcontrol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn trackcontrol(c: ControlHandle, p: *mut Point, a: ControlActionUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_trackcontrol")] fn trackcontrol(c: ControlHandle, p: *mut Point, a: ControlActionUPP) -> u32; }
    let __r = trackcontrol(c, p, a);
    __r as INTEGER
}
/// `trackcontrol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn trackcontrol(c: ControlHandle, p: *mut Point, a: ControlActionUPP) -> INTEGER {
    extern "C" { fn __mtb_trackcontrol(_a0: u32, _a1: u32, _a2: u32) -> u32; }
    let __r = __mtb_trackcontrol(c as usize as u32, p as usize as u32, a as usize as u32);
    (__r as u16) as INTEGER
}

/// `trackgoaway`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn trackgoaway(w: WindowPtr, p: *mut Point) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_trackgoaway")] fn trackgoaway(w: WindowPtr, p: *mut Point) -> u32; }
    let __r = trackgoaway(w, p);
    __r as Boolean
}
/// `trackgoaway`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn trackgoaway(w: WindowPtr, p: *mut Point) -> Boolean {
    extern "C" { fn __mtb_trackgoaway(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_trackgoaway(w as usize as u32, p as usize as u32);
    (__r as u8) as Boolean
}

/// `unmountvol`, from the SDK's `CStringGlue`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn unmountvol(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_unmountvol")] fn unmountvol(voln: *const c_char, vrn: INTEGER) -> u32; }
    let __r = unmountvol(voln, vrn);
    __r as OSErr
}
/// `unmountvol`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn unmountvol(voln: *const c_char, vrn: INTEGER) -> OSErr {
    extern "C" { fn __mtb_unmountvol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_unmountvol(voln as usize as u32, vrn as i32 as u32);
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `upperstring`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_upperstring")] pub fn upperstring(s: *mut c_char, diac: Boolean);
}
/// `upperstring`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn upperstring(s: *mut c_char, diac: Boolean) {
    extern "C" { fn __mtb_upperstring(_a0: u32, _a1: u32); }
    __mtb_upperstring(s as usize as u32, diac as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `p2cstr`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_p2cstr")] pub fn p2cstr(aStr: StringPtr) -> *mut c_char;
}
/// `p2cstr`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn p2cstr(aStr: StringPtr) -> *mut c_char {
    extern "C" { fn __mtb_p2cstr(_a0: u32) -> u32; }
    let __r = __mtb_p2cstr(aStr as usize as u32);
    __r as usize as *mut c_char
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `c2pstr`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_c2pstr")] pub fn c2pstr(aStr: *mut c_char) -> StringPtr;
}
/// `c2pstr`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn c2pstr(aStr: *mut c_char) -> StringPtr {
    extern "C" { fn __mtb_c2pstr(_a0: u32) -> u32; }
    let __r = __mtb_c2pstr(aStr as usize as u32);
    __r as usize as StringPtr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `C2PStr`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_C2PStr")] pub fn C2PStr(cString: Ptr);
}
/// `C2PStr`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn C2PStr(cString: Ptr) {
    extern "C" { fn __mtb_C2PStr(_a0: u32); }
    __mtb_C2PStr(cString as usize as u32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `P2CStr`, from the SDK's `CStringGlue`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_P2CStr")] pub fn P2CStr(pString: StringPtr);
}
/// `P2CStr`, from the SDK's `CStringGlue`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn P2CStr(pString: StringPtr) {
    extern "C" { fn __mtb_P2CStr(_a0: u32); }
    __mtb_P2CStr(pString as usize as u32);
}

/// `InitCTBUtilities`, from the SDK's `CTBUtilities`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitCTBUtilities() -> CTBUErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitCTBUtilities")] fn InitCTBUtilities() -> u32; }
    let __r = InitCTBUtilities();
    __r as CTBUErr
}
/// `InitCTBUtilities`, from the SDK's `CTBUtilities`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitCTBUtilities() -> CTBUErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0401 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as CTBUErr
}

/// `CTBGetCTBVersion`, from the SDK's `CTBUtilities`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CTBGetCTBVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CTBGetCTBVersion")] fn CTBGetCTBVersion() -> u32; }
    let __r = CTBGetCTBVersion();
    __r as INTEGER
}
/// `CTBGetCTBVersion`, from the SDK's `CTBUtilities`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CTBGetCTBVersion() -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0405 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `StandardNBP`, from the SDK's `CTBUtilities`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StandardNBP(where_: Point, prompt: ConstStr255Param, numTypes: INTEGER, typeList: *mut NLTypeEntry, nameFilter: NameFilterUPP, zoneFilter: ZoneFilterUPP, hook: DlgHookUPP, theReply: *mut NBPReply) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StandardNBP")] fn StandardNBP(where_: Point, prompt: ConstStr255Param, numTypes: INTEGER, typeList: *mut NLTypeEntry, nameFilter: NameFilterUPP, zoneFilter: ZoneFilterUPP, hook: DlgHookUPP, theReply: *mut NBPReply) -> u32; }
    let __r = StandardNBP(where_, prompt, numTypes, typeList, nameFilter, zoneFilter, hook, theReply);
    __r as INTEGER
}
/// `StandardNBP`, from the SDK's `CTBUtilities`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StandardNBP(where_: Point, prompt: ConstStr255Param, numTypes: INTEGER, typeList: *mut NLTypeEntry, nameFilter: NameFilterUPP, zoneFilter: ZoneFilterUPP, hook: DlgHookUPP, theReply: *mut NBPReply) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a7: u32, a6: u32, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0406, a7: theReply as usize as u32, a6: hook as usize as u32, a5: zoneFilter as usize as u32, a4: nameFilter as usize as u32, a3: typeList as usize as u32, a2: numTypes as u16, a1: prompt as usize as u32, a0: where_ as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `CustomNBP`, from the SDK's `CTBUtilities`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CustomNBP(where_: Point, prompt: ConstStr255Param, numTypes: INTEGER, typeList: *mut NLTypeEntry, nameFilter: NameFilterUPP, zoneFilter: ZoneFilterUPP, hook: DlgHookUPP, userData: i32, dialogID: INTEGER, filter: ModalFilterUPP, theReply: *mut NBPReply) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CustomNBP")] fn CustomNBP(where_: Point, prompt: ConstStr255Param, numTypes: INTEGER, typeList: *mut NLTypeEntry, nameFilter: NameFilterUPP, zoneFilter: ZoneFilterUPP, hook: DlgHookUPP, userData: i32, dialogID: INTEGER, filter: ModalFilterUPP, theReply: *mut NBPReply) -> u32; }
    let __r = CustomNBP(where_, prompt, numTypes, typeList, nameFilter, zoneFilter, hook, userData, dialogID, filter, theReply);
    __r as INTEGER
}
/// `CustomNBP`, from the SDK's `CTBUtilities`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CustomNBP(where_: Point, prompt: ConstStr255Param, numTypes: INTEGER, typeList: *mut NLTypeEntry, nameFilter: NameFilterUPP, zoneFilter: ZoneFilterUPP, hook: DlgHookUPP, userData: i32, dialogID: INTEGER, filter: ModalFilterUPP, theReply: *mut NBPReply) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a10: u32, a9: u32, a8: u16, a7: u32, a6: u32, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0407, a10: theReply as usize as u32, a9: filter as usize as u32, a8: dialogID as u16, a7: userData as u32, a6: hook as usize as u32, a5: zoneFilter as usize as u32, a4: nameFilter as usize as u32, a3: typeList as usize as u32, a2: numTypes as u16, a1: prompt as usize as u32, a0: where_ as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `GetDiskFragment`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDiskFragment(fsp: *const FSSpec, offset: LONGINT, length: LONGINT, fragname: ConstStr63Param, flags: LoadFlags, connp: *mut ConnectionID, mainAddrp: *mut Ptr, errname: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDiskFragment")] fn GetDiskFragment(fsp: *const FSSpec, offset: LONGINT, length: LONGINT, fragname: ConstStr63Param, flags: LoadFlags, connp: *mut ConnectionID, mainAddrp: *mut Ptr, errname: *mut Byte) -> u32; }
    let __r = GetDiskFragment(fsp, offset, length, fragname, flags, connp, mainAddrp, errname);
    __r as OSErr
}
/// `GetDiskFragment`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDiskFragment(fsp: *const FSSpec, offset: LONGINT, length: LONGINT, fragname: ConstStr63Param, flags: LoadFlags, connp: *mut ConnectionID, mainAddrp: *mut Ptr, errname: *mut Byte) -> OSErr {
    let __a: [u32; 8] = [fsp as usize as u32, offset as u32, length as u32, fragname as usize as u32, flags as u32, connp as usize as u32, mainAddrp as usize as u32, errname as usize as u32];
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
        ".short 0x3F3C, 0x0002, 0xAA5A",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindSymbol`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindSymbol(connID: ConnectionID, symName: ConstStr255Param, symAddr: *mut Ptr, symClass: *mut SymClass) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindSymbol")] fn FindSymbol(connID: ConnectionID, symName: ConstStr255Param, symAddr: *mut Ptr, symClass: *mut SymClass) -> u32; }
    let __r = FindSymbol(connID, symName, symAddr, symClass);
    __r as OSErr
}
/// `FindSymbol`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindSymbol(connID: ConnectionID, symName: ConstStr255Param, symAddr: *mut Ptr, symClass: *mut SymClass) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0005, 0xAA5A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) connID as usize as u32,
        a1 = in(reg) symName as usize as u32,
        a2 = in(reg) symAddr as usize as u32,
        a3 = in(reg) symClass as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CloseConnection`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CloseConnection(cidp: *mut ConnectionID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloseConnection")] fn CloseConnection(cidp: *mut ConnectionID) -> u32; }
    let __r = CloseConnection(cidp);
    __r as OSErr
}
/// `CloseConnection`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloseConnection(cidp: *mut ConnectionID) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0004, 0xAA5A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cidp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSharedLibrary`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSharedLibrary(library: ConstStr63Param, arch: OSType, loadflags: LoadFlags, cidp: *mut ConnectionID, mainaddrp: *mut Ptr, errName: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSharedLibrary")] fn GetSharedLibrary(library: ConstStr63Param, arch: OSType, loadflags: LoadFlags, cidp: *mut ConnectionID, mainaddrp: *mut Ptr, errName: *mut Byte) -> u32; }
    let __r = GetSharedLibrary(library, arch, loadflags, cidp, mainaddrp, errName);
    __r as OSErr
}
/// `GetSharedLibrary`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSharedLibrary(library: ConstStr63Param, arch: OSType, loadflags: LoadFlags, cidp: *mut ConnectionID, mainaddrp: *mut Ptr, errName: *mut Byte) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x3F3C, 0x0001, 0xAA5A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) library as usize as u32,
        a1 = in(reg) arch as u32,
        a2 = in(reg) loadflags as u32,
        a3 = in(reg) cidp as usize as u32,
        a4 = in(reg) mainaddrp as usize as u32,
        a5 = in(reg) errName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMemFragment`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMemFragment(addr: *mut c_void, length: u32, fragname: ConstStr63Param, flags: LoadFlags, connp: *mut ConnectionID, mainAddrp: *mut Ptr, errname: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMemFragment")] fn GetMemFragment(addr: *mut c_void, length: u32, fragname: ConstStr63Param, flags: LoadFlags, connp: *mut ConnectionID, mainAddrp: *mut Ptr, errname: *mut Byte) -> u32; }
    let __r = GetMemFragment(addr, length, fragname, flags, connp, mainAddrp, errname);
    __r as OSErr
}
/// `GetMemFragment`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMemFragment(addr: *mut c_void, length: u32, fragname: ConstStr63Param, flags: LoadFlags, connp: *mut ConnectionID, mainAddrp: *mut Ptr, errname: *mut Byte) -> OSErr {
    let __a: [u32; 7] = [addr as usize as u32, length as u32, fragname as usize as u32, flags as u32, connp as usize as u32, mainAddrp as usize as u32, errname as usize as u32];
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
        ".short 0x3F3C, 0x0003, 0xAA5A",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CountSymbols`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountSymbols(id: ConnectionID, countp: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountSymbols")] fn CountSymbols(id: ConnectionID, countp: *mut LONGINT) -> u32; }
    let __r = CountSymbols(id, countp);
    __r as OSErr
}
/// `CountSymbols`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountSymbols(id: ConnectionID, countp: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xAA5A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as usize as u32,
        a1 = in(reg) countp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIndSymbol`, from the SDK's `CodeFragments`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndSymbol(id: ConnectionID, index: LONGINT, name: *mut Byte, addrp: *mut Ptr, classp: *mut SymClass) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndSymbol")] fn GetIndSymbol(id: ConnectionID, index: LONGINT, name: *mut Byte, addrp: *mut Ptr, classp: *mut SymClass) -> u32; }
    let __r = GetIndSymbol(id, index, name, addrp, classp);
    __r as OSErr
}
/// `GetIndSymbol`, from the SDK's `CodeFragments`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndSymbol(id: ConnectionID, index: LONGINT, name: *mut Byte, addrp: *mut Ptr, classp: *mut SymClass) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x0007, 0xAA5A",
        "move.w (%sp)+, %d0",
        a0 = in(reg) id as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) name as usize as u32,
        a3 = in(reg) addrp as usize as u32,
        a4 = in(reg) classp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IconServicesTerminate`, from the SDK's `CodeFragments`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IconServicesTerminate")] pub fn IconServicesTerminate();
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewCollection")] pub fn NewCollection() -> Collection;
}
/// `NewCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewCollection() -> Collection {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x7000, 0xABF6",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Collection
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeCollection")] pub fn DisposeCollection(c: Collection);
}
/// `DisposeCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeCollection(c: Collection) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7001, 0xABF6",
        a0 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CloneCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CloneCollection")] pub fn CloneCollection(c: Collection) -> Collection;
}
/// `CloneCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CloneCollection(c: Collection) -> Collection {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7002, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Collection
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountCollectionOwners`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountCollectionOwners")] pub fn CountCollectionOwners(c: Collection) -> SInt32;
}
/// `CountCollectionOwners`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountCollectionOwners(c: Collection) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7003, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyCollection")] pub fn CopyCollection(srcCollection: Collection, dstCollection: Collection) -> Collection;
}
/// `CopyCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyCollection(srcCollection: Collection, dstCollection: Collection) -> Collection {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7004, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) srcCollection as usize as u32,
        a1 = in(reg) dstCollection as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Collection
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCollectionDefaultAttributes`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCollectionDefaultAttributes")] pub fn GetCollectionDefaultAttributes(c: Collection) -> SInt32;
}
/// `GetCollectionDefaultAttributes`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCollectionDefaultAttributes(c: Collection) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7005, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetCollectionDefaultAttributes`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCollectionDefaultAttributes")] pub fn SetCollectionDefaultAttributes(c: Collection, whichAttributes: SInt32, newAttributes: SInt32);
}
/// `SetCollectionDefaultAttributes`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCollectionDefaultAttributes(c: Collection, whichAttributes: SInt32, newAttributes: SInt32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7006, 0xABF6",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) whichAttributes as u32,
        a2 = in(reg) newAttributes as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountCollectionItems`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountCollectionItems")] pub fn CountCollectionItems(c: Collection) -> SInt32;
}
/// `CountCollectionItems`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountCollectionItems(c: Collection) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7007, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

/// `AddCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddCollectionItem(c: Collection, tag: CollectionTag, id: SInt32, itemSize: SInt32, itemData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddCollectionItem")] fn AddCollectionItem(c: Collection, tag: CollectionTag, id: SInt32, itemSize: SInt32, itemData: *mut c_void) -> u32; }
    let __r = AddCollectionItem(c, tag, id, itemSize, itemData);
    __r as OSErr
}
/// `AddCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddCollectionItem(c: Collection, tag: CollectionTag, id: SInt32, itemSize: SInt32, itemData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7008, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        a3 = in(reg) itemSize as u32,
        a4 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCollectionItem(c: Collection, tag: CollectionTag, id: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCollectionItem")] fn GetCollectionItem(c: Collection, tag: CollectionTag, id: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> u32; }
    let __r = GetCollectionItem(c, tag, id, itemSize, itemData);
    __r as OSErr
}
/// `GetCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCollectionItem(c: Collection, tag: CollectionTag, id: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7009, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        a3 = in(reg) itemSize as usize as u32,
        a4 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveCollectionItem(c: Collection, tag: CollectionTag, id: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveCollectionItem")] fn RemoveCollectionItem(c: Collection, tag: CollectionTag, id: SInt32) -> u32; }
    let __r = RemoveCollectionItem(c, tag, id);
    __r as OSErr
}
/// `RemoveCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveCollectionItem(c: Collection, tag: CollectionTag, id: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x700A, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCollectionItemInfo(c: Collection, tag: CollectionTag, id: SInt32, whichAttributes: SInt32, newAttributes: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCollectionItemInfo")] fn SetCollectionItemInfo(c: Collection, tag: CollectionTag, id: SInt32, whichAttributes: SInt32, newAttributes: SInt32) -> u32; }
    let __r = SetCollectionItemInfo(c, tag, id, whichAttributes, newAttributes);
    __r as OSErr
}
/// `SetCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCollectionItemInfo(c: Collection, tag: CollectionTag, id: SInt32, whichAttributes: SInt32, newAttributes: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x700B, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        a3 = in(reg) whichAttributes as u32,
        a4 = in(reg) newAttributes as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCollectionItemInfo(c: Collection, tag: CollectionTag, id: SInt32, index: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCollectionItemInfo")] fn GetCollectionItemInfo(c: Collection, tag: CollectionTag, id: SInt32, index: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> u32; }
    let __r = GetCollectionItemInfo(c, tag, id, index, itemSize, attributes);
    __r as OSErr
}
/// `GetCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCollectionItemInfo(c: Collection, tag: CollectionTag, id: SInt32, index: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x700C, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        a3 = in(reg) index as usize as u32,
        a4 = in(reg) itemSize as usize as u32,
        a5 = in(reg) attributes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReplaceIndexedCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReplaceIndexedCollectionItem(c: Collection, index: SInt32, itemSize: SInt32, itemData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReplaceIndexedCollectionItem")] fn ReplaceIndexedCollectionItem(c: Collection, index: SInt32, itemSize: SInt32, itemData: *mut c_void) -> u32; }
    let __r = ReplaceIndexedCollectionItem(c, index, itemSize, itemData);
    __r as OSErr
}
/// `ReplaceIndexedCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReplaceIndexedCollectionItem(c: Collection, index: SInt32, itemSize: SInt32, itemData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700D, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) itemSize as u32,
        a3 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIndexedCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndexedCollectionItem(c: Collection, index: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndexedCollectionItem")] fn GetIndexedCollectionItem(c: Collection, index: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> u32; }
    let __r = GetIndexedCollectionItem(c, index, itemSize, itemData);
    __r as OSErr
}
/// `GetIndexedCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndexedCollectionItem(c: Collection, index: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x700E, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) itemSize as usize as u32,
        a3 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveIndexedCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveIndexedCollectionItem(c: Collection, index: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveIndexedCollectionItem")] fn RemoveIndexedCollectionItem(c: Collection, index: SInt32) -> u32; }
    let __r = RemoveIndexedCollectionItem(c, index);
    __r as OSErr
}
/// `RemoveIndexedCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveIndexedCollectionItem(c: Collection, index: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x700F, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetIndexedCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetIndexedCollectionItemInfo(c: Collection, index: SInt32, whichAttributes: SInt32, newAttributes: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIndexedCollectionItemInfo")] fn SetIndexedCollectionItemInfo(c: Collection, index: SInt32, whichAttributes: SInt32, newAttributes: SInt32) -> u32; }
    let __r = SetIndexedCollectionItemInfo(c, index, whichAttributes, newAttributes);
    __r as OSErr
}
/// `SetIndexedCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIndexedCollectionItemInfo(c: Collection, index: SInt32, whichAttributes: SInt32, newAttributes: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7010, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) whichAttributes as u32,
        a3 = in(reg) newAttributes as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIndexedCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndexedCollectionItemInfo(c: Collection, index: SInt32, tag: *mut CollectionTag, id: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndexedCollectionItemInfo")] fn GetIndexedCollectionItemInfo(c: Collection, index: SInt32, tag: *mut CollectionTag, id: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> u32; }
    let __r = GetIndexedCollectionItemInfo(c, index, tag, id, itemSize, attributes);
    __r as OSErr
}
/// `GetIndexedCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndexedCollectionItemInfo(c: Collection, index: SInt32, tag: *mut CollectionTag, id: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7011, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) tag as usize as u32,
        a3 = in(reg) id as usize as u32,
        a4 = in(reg) itemSize as usize as u32,
        a5 = in(reg) attributes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CollectionTagExists`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CollectionTagExists(c: Collection, tag: CollectionTag) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CollectionTagExists")] fn CollectionTagExists(c: Collection, tag: CollectionTag) -> u32; }
    let __r = CollectionTagExists(c, tag);
    __r as Boolean
}
/// `CollectionTagExists`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CollectionTagExists(c: Collection, tag: CollectionTag) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7012, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountCollectionTags`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountCollectionTags")] pub fn CountCollectionTags(c: Collection) -> SInt32;
}
/// `CountCollectionTags`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountCollectionTags(c: Collection) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7013, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

/// `GetIndexedCollectionTag`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndexedCollectionTag(c: Collection, tagIndex: SInt32, tag: *mut CollectionTag) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndexedCollectionTag")] fn GetIndexedCollectionTag(c: Collection, tagIndex: SInt32, tag: *mut CollectionTag) -> u32; }
    let __r = GetIndexedCollectionTag(c, tagIndex, tag);
    __r as OSErr
}
/// `GetIndexedCollectionTag`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndexedCollectionTag(c: Collection, tagIndex: SInt32, tag: *mut CollectionTag) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7014, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tagIndex as u32,
        a2 = in(reg) tag as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CountTaggedCollectionItems`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountTaggedCollectionItems")] pub fn CountTaggedCollectionItems(c: Collection, tag: CollectionTag) -> SInt32;
}
/// `CountTaggedCollectionItems`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountTaggedCollectionItems(c: Collection, tag: CollectionTag) -> SInt32 {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7015, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as SInt32
}

/// `GetTaggedCollectionItem`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTaggedCollectionItem(c: Collection, tag: CollectionTag, whichItem: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTaggedCollectionItem")] fn GetTaggedCollectionItem(c: Collection, tag: CollectionTag, whichItem: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> u32; }
    let __r = GetTaggedCollectionItem(c, tag, whichItem, itemSize, itemData);
    __r as OSErr
}
/// `GetTaggedCollectionItem`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTaggedCollectionItem(c: Collection, tag: CollectionTag, whichItem: SInt32, itemSize: *mut SInt32, itemData: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7016, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) whichItem as u32,
        a3 = in(reg) itemSize as usize as u32,
        a4 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetTaggedCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTaggedCollectionItemInfo(c: Collection, tag: CollectionTag, whichItem: SInt32, id: *mut SInt32, index: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTaggedCollectionItemInfo")] fn GetTaggedCollectionItemInfo(c: Collection, tag: CollectionTag, whichItem: SInt32, id: *mut SInt32, index: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> u32; }
    let __r = GetTaggedCollectionItemInfo(c, tag, whichItem, id, index, itemSize, attributes);
    __r as OSErr
}
/// `GetTaggedCollectionItemInfo`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTaggedCollectionItemInfo(c: Collection, tag: CollectionTag, whichItem: SInt32, id: *mut SInt32, index: *mut SInt32, itemSize: *mut SInt32, attributes: *mut SInt32) -> OSErr {
    let __a: [u32; 7] = [c as usize as u32, tag as u32, whichItem as u32, id as usize as u32, index as usize as u32, itemSize as usize as u32, attributes as usize as u32];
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
        ".short 0x7017, 0xABF6",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeCollection")] pub fn PurgeCollection(c: Collection, whichAttributes: SInt32, matchingAttributes: SInt32);
}
/// `PurgeCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeCollection(c: Collection, whichAttributes: SInt32, matchingAttributes: SInt32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7018, 0xABF6",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) whichAttributes as u32,
        a2 = in(reg) matchingAttributes as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PurgeCollectionTag`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PurgeCollectionTag")] pub fn PurgeCollectionTag(c: Collection, tag: CollectionTag);
}
/// `PurgeCollectionTag`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PurgeCollectionTag(c: Collection, tag: CollectionTag) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7019, 0xABF6",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) tag as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EmptyCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EmptyCollection")] pub fn EmptyCollection(c: Collection);
}
/// `EmptyCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EmptyCollection(c: Collection) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x701A, 0xABF6",
        a0 = in(reg) c as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `FlattenCollection`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlattenCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlattenCollection")] fn FlattenCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void) -> u32; }
    let __r = FlattenCollection(c, flattenProc, refCon);
    __r as OSErr
}
/// `FlattenCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlattenCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701B, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) flattenProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FlattenPartialCollection`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlattenPartialCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void, whichAttributes: SInt32, matchingAttributes: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlattenPartialCollection")] fn FlattenPartialCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void, whichAttributes: SInt32, matchingAttributes: SInt32) -> u32; }
    let __r = FlattenPartialCollection(c, flattenProc, refCon, whichAttributes, matchingAttributes);
    __r as OSErr
}
/// `FlattenPartialCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlattenPartialCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void, whichAttributes: SInt32, matchingAttributes: SInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x701C, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) flattenProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        a3 = in(reg) whichAttributes as u32,
        a4 = in(reg) matchingAttributes as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UnflattenCollection`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnflattenCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnflattenCollection")] fn UnflattenCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void) -> u32; }
    let __r = UnflattenCollection(c, flattenProc, refCon);
    __r as OSErr
}
/// `UnflattenCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnflattenCollection(c: Collection, flattenProc: CollectionFlattenUPP, refCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701D, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) flattenProc as usize as u32,
        a2 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCollectionExceptionProc`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCollectionExceptionProc")] pub fn GetCollectionExceptionProc(c: Collection) -> CollectionExceptionUPP;
}
/// `GetCollectionExceptionProc`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCollectionExceptionProc(c: Collection) -> CollectionExceptionUPP {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701E, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) c as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as CollectionExceptionUPP
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetCollectionExceptionProc`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCollectionExceptionProc")] pub fn SetCollectionExceptionProc(c: Collection, exceptionProc: CollectionExceptionUPP);
}
/// `SetCollectionExceptionProc`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCollectionExceptionProc(c: Collection, exceptionProc: CollectionExceptionUPP) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701F, 0xABF6",
        a0 = in(reg) c as usize as u32,
        a1 = in(reg) exceptionProc as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNewCollection`, from the SDK's `Collections`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNewCollection")] pub fn GetNewCollection(collectionID: SInt16) -> Collection;
}
/// `GetNewCollection`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNewCollection(collectionID: SInt16) -> Collection {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.w {a0}, -(%sp)",
        ".short 0x7020, 0xABF6",
        "move.l (%sp)+, %d0",
        a0 = in(reg) collectionID as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Collection
}

/// `AddCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddCollectionItemHdl(aCollection: Collection, tag: CollectionTag, id: SInt32, itemData: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddCollectionItemHdl")] fn AddCollectionItemHdl(aCollection: Collection, tag: CollectionTag, id: SInt32, itemData: Handle) -> u32; }
    let __r = AddCollectionItemHdl(aCollection, tag, id, itemData);
    __r as OSErr
}
/// `AddCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddCollectionItemHdl(aCollection: Collection, tag: CollectionTag, id: SInt32, itemData: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7021, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aCollection as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        a3 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCollectionItemHdl(aCollection: Collection, tag: CollectionTag, id: SInt32, itemData: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCollectionItemHdl")] fn GetCollectionItemHdl(aCollection: Collection, tag: CollectionTag, id: SInt32, itemData: Handle) -> u32; }
    let __r = GetCollectionItemHdl(aCollection, tag, id, itemData);
    __r as OSErr
}
/// `GetCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCollectionItemHdl(aCollection: Collection, tag: CollectionTag, id: SInt32, itemData: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7022, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aCollection as usize as u32,
        a1 = in(reg) tag as u32,
        a2 = in(reg) id as u32,
        a3 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ReplaceIndexedCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReplaceIndexedCollectionItemHdl(aCollection: Collection, index: SInt32, itemData: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReplaceIndexedCollectionItemHdl")] fn ReplaceIndexedCollectionItemHdl(aCollection: Collection, index: SInt32, itemData: Handle) -> u32; }
    let __r = ReplaceIndexedCollectionItemHdl(aCollection, index, itemData);
    __r as OSErr
}
/// `ReplaceIndexedCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ReplaceIndexedCollectionItemHdl(aCollection: Collection, index: SInt32, itemData: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7023, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aCollection as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetIndexedCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndexedCollectionItemHdl(aCollection: Collection, index: SInt32, itemData: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndexedCollectionItemHdl")] fn GetIndexedCollectionItemHdl(aCollection: Collection, index: SInt32, itemData: Handle) -> u32; }
    let __r = GetIndexedCollectionItemHdl(aCollection, index, itemData);
    __r as OSErr
}
/// `GetIndexedCollectionItemHdl`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndexedCollectionItemHdl(aCollection: Collection, index: SInt32, itemData: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7024, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aCollection as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) itemData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FlattenCollectionToHdl`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FlattenCollectionToHdl(aCollection: Collection, flattened: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlattenCollectionToHdl")] fn FlattenCollectionToHdl(aCollection: Collection, flattened: Handle) -> u32; }
    let __r = FlattenCollectionToHdl(aCollection, flattened);
    __r as OSErr
}
/// `FlattenCollectionToHdl`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FlattenCollectionToHdl(aCollection: Collection, flattened: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7025, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aCollection as usize as u32,
        a1 = in(reg) flattened as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `UnflattenCollectionFromHdl`, from the SDK's `Collections`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UnflattenCollectionFromHdl(aCollection: Collection, flattened: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnflattenCollectionFromHdl")] fn UnflattenCollectionFromHdl(aCollection: Collection, flattened: Handle) -> u32; }
    let __r = UnflattenCollectionFromHdl(aCollection, flattened);
    __r as OSErr
}
/// `UnflattenCollectionFromHdl`, from the SDK's `Collections`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UnflattenCollectionFromHdl(aCollection: Collection, flattened: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7026, 0xABF6",
        "move.w (%sp)+, %d0",
        a0 = in(reg) aCollection as usize as u32,
        a1 = in(reg) flattened as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PickColor`, from the SDK's `ColorPicker`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PickColor(theColorInfo: *mut ColorPickerInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PickColor")] fn PickColor(theColorInfo: *mut ColorPickerInfo) -> u32; }
    let __r = PickColor(theColorInfo);
    __r as OSErr
}

/// `NPickColor`, from the SDK's `ColorPicker`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NPickColor(theColorInfo: *mut NColorPickerInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NPickColor")] fn NPickColor(theColorInfo: *mut NColorPickerInfo) -> u32; }
    let __r = NPickColor(theColorInfo);
    __r as OSErr
}

/// `InitCRM`, from the SDK's `CommTool`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitCRM() -> CRMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitCRM")] fn InitCRM() -> u32; }
    let __r = InitCRM();
    __r as CRMErr
}
