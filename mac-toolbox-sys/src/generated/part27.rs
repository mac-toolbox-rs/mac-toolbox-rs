/// `SetMovieBox`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMovieBox(movie: Movie, boxp: *const Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00FA, 0xAAAA",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg) boxp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NewMovieController`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieController")] pub fn NewMovieController(movie: Movie, mrectp: *const Rect, flags: LONGINT) -> ComponentInstance;
}
/// `NewMovieController`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewMovieController(movie: Movie, mrectp: *const Rect, flags: LONGINT) -> ComponentInstance {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x018A, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) movie as usize as u32,
        a1 = in(reg) mrectp as usize as u32,
        a2 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as ComponentInstance
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeMovieController`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeMovieController")] pub fn DisposeMovieController(cntrller: ComponentInstance);
}
/// `DisposeMovieController`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeMovieController(cntrller: ComponentInstance) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x018B, 0xAAAA",
        a0 = in(reg) cntrller as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `OpenMovieFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenMovieFile(filespecp: *const FSSpec, refnump: *mut INTEGER, perm: u8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenMovieFile")] fn OpenMovieFile(filespecp: *const FSSpec, refnump: *mut INTEGER, perm: u8) -> u32; }
    let __r = OpenMovieFile(filespecp, refnump, perm);
    __r as OSErr
}
/// `OpenMovieFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn OpenMovieFile(filespecp: *const FSSpec, refnump: *mut INTEGER, perm: u8) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        ".short 0x303C, 0x0192, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) filespecp as usize as u32,
        a1 = in(reg) refnump as usize as u32,
        a2 = in(reg_data) perm as u8,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CodecManagerVersion`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CodecManagerVersion(version: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CodecManagerVersion")] fn CodecManagerVersion(version: *mut i32) -> u32; }
    let __r = CodecManagerVersion(version);
    __r as OSErr
}
/// `CodecManagerVersion`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CodecManagerVersion(version: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7000, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) version as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCodecNameList`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCodecNameList(list: *mut CodecNameSpecListPtr, showAll: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCodecNameList")] fn GetCodecNameList(list: *mut CodecNameSpecListPtr, showAll: INTEGER) -> u32; }
    let __r = GetCodecNameList(list, showAll);
    __r as OSErr
}
/// `GetCodecNameList`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCodecNameList(list: *mut CodecNameSpecListPtr, showAll: INTEGER) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x7001, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        a1 = in(reg) showAll as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DisposeCodecNameList`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisposeCodecNameList(list: CodecNameSpecListPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeCodecNameList")] fn DisposeCodecNameList(list: CodecNameSpecListPtr) -> u32; }
    let __r = DisposeCodecNameList(list);
    __r as OSErr
}
/// `DisposeCodecNameList`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisposeCodecNameList(list: CodecNameSpecListPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x700F, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) list as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCodecInfo`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCodecInfo(info: *mut CodecInfo, cType: CodecType, codec: CodecComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCodecInfo")] fn GetCodecInfo(info: *mut CodecInfo, cType: CodecType, codec: CodecComponent) -> u32; }
    let __r = GetCodecInfo(info, cType, codec);
    __r as OSErr
}
/// `GetCodecInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCodecInfo(info: *mut CodecInfo, cType: CodecType, codec: CodecComponent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7003, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) info as usize as u32,
        a1 = in(reg) cType as u32,
        a2 = in(reg) codec as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMaxCompressionSize`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMaxCompressionSize(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, quality: CodecQ, cType: CodecType, codec: CompressorComponent, size: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMaxCompressionSize")] fn GetMaxCompressionSize(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, quality: CodecQ, cType: CodecType, codec: CompressorComponent, size: *mut i32) -> u32; }
    let __r = GetMaxCompressionSize(src, srcRect, colorDepth, quality, cType, codec, size);
    __r as OSErr
}
/// `GetMaxCompressionSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMaxCompressionSize(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, quality: CodecQ, cType: CodecType, codec: CompressorComponent, size: *mut i32) -> OSErr {
    let __a: [u32; 7] = [src as usize as u32, srcRect as usize as u32, colorDepth as i32 as u32, quality as u32, cType as u32, codec as usize as u32, size as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x7004, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCompressionTime`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCompressionTime(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, cType: CodecType, codec: CompressorComponent, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, compressTime: *mut u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCompressionTime")] fn GetCompressionTime(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, cType: CodecType, codec: CompressorComponent, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, compressTime: *mut u32) -> u32; }
    let __r = GetCompressionTime(src, srcRect, colorDepth, cType, codec, spatialQuality, temporalQuality, compressTime);
    __r as OSErr
}
/// `GetCompressionTime`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCompressionTime(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, cType: CodecType, codec: CompressorComponent, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, compressTime: *mut u32) -> OSErr {
    let __a: [u32; 8] = [src as usize as u32, srcRect as usize as u32, colorDepth as i32 as u32, cType as u32, codec as usize as u32, spatialQuality as usize as u32, temporalQuality as usize as u32, compressTime as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x7005, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompressImage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompressImage(src: PixMapHandle, srcRect: *const Rect, quality: CodecQ, cType: CodecType, desc: ImageDescriptionHandle, data: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompressImage")] fn CompressImage(src: PixMapHandle, srcRect: *const Rect, quality: CodecQ, cType: CodecType, desc: ImageDescriptionHandle, data: Ptr) -> u32; }
    let __r = CompressImage(src, srcRect, quality, cType, desc, data);
    __r as OSErr
}
/// `CompressImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompressImage(src: PixMapHandle, srcRect: *const Rect, quality: CodecQ, cType: CodecType, desc: ImageDescriptionHandle, data: Ptr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7006, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) src as usize as u32,
        a1 = in(reg) srcRect as usize as u32,
        a2 = in(reg) quality as u32,
        a3 = in(reg) cType as u32,
        a4 = in(reg) desc as usize as u32,
        a5 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FCompressImage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FCompressImage(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, quality: CodecQ, cType: CodecType, codec: CompressorComponent, clut: CTabHandle, flags: CodecFlags, bufferSize: i32, flushProc: FlushProcRecordPtr, progressProc: ProgressProcRecordPtr, desc: ImageDescriptionHandle, data: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FCompressImage")] fn FCompressImage(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, quality: CodecQ, cType: CodecType, codec: CompressorComponent, clut: CTabHandle, flags: CodecFlags, bufferSize: i32, flushProc: FlushProcRecordPtr, progressProc: ProgressProcRecordPtr, desc: ImageDescriptionHandle, data: Ptr) -> u32; }
    let __r = FCompressImage(src, srcRect, colorDepth, quality, cType, codec, clut, flags, bufferSize, flushProc, progressProc, desc, data);
    __r as OSErr
}
/// `FCompressImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FCompressImage(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, quality: CodecQ, cType: CodecType, codec: CompressorComponent, clut: CTabHandle, flags: CodecFlags, bufferSize: i32, flushProc: FlushProcRecordPtr, progressProc: ProgressProcRecordPtr, desc: ImageDescriptionHandle, data: Ptr) -> OSErr {
    let __a: [u32; 13] = [src as usize as u32, srcRect as usize as u32, colorDepth as i32 as u32, quality as u32, cType as u32, codec as usize as u32, clut as usize as u32, flags as u32, bufferSize as u32, flushProc as usize as u32, progressProc as usize as u32, desc as usize as u32, data as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        "move.l (48,%a0), -(%sp)",
        ".short 0x7007, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DecompressImage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecompressImage(data: Ptr, desc: ImageDescriptionHandle, dst: PixMapHandle, srcRect: *const Rect, dstRect: *const Rect, mode: INTEGER, mask: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecompressImage")] fn DecompressImage(data: Ptr, desc: ImageDescriptionHandle, dst: PixMapHandle, srcRect: *const Rect, dstRect: *const Rect, mode: INTEGER, mask: RgnHandle) -> u32; }
    let __r = DecompressImage(data, desc, dst, srcRect, dstRect, mode, mask);
    __r as OSErr
}
/// `DecompressImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DecompressImage(data: Ptr, desc: ImageDescriptionHandle, dst: PixMapHandle, srcRect: *const Rect, dstRect: *const Rect, mode: INTEGER, mask: RgnHandle) -> OSErr {
    let __a: [u32; 7] = [data as usize as u32, desc as usize as u32, dst as usize as u32, srcRect as usize as u32, dstRect as usize as u32, mode as i32 as u32, mask as usize as u32];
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
        ".short 0x7008, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FDecompressImage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FDecompressImage(data: Ptr, desc: ImageDescriptionHandle, dst: PixMapHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, matte: PixMapHandle, matteRect: *const Rect, accuracy: CodecQ, codec: DecompressorComponent, bufferSize: i32, dataProc: DataProcRecordPtr, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FDecompressImage")] fn FDecompressImage(data: Ptr, desc: ImageDescriptionHandle, dst: PixMapHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, matte: PixMapHandle, matteRect: *const Rect, accuracy: CodecQ, codec: DecompressorComponent, bufferSize: i32, dataProc: DataProcRecordPtr, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = FDecompressImage(data, desc, dst, srcRect, matrix, mode, mask, matte, matteRect, accuracy, codec, bufferSize, dataProc, progressProc);
    __r as OSErr
}
/// `FDecompressImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FDecompressImage(data: Ptr, desc: ImageDescriptionHandle, dst: PixMapHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, matte: PixMapHandle, matteRect: *const Rect, accuracy: CodecQ, codec: DecompressorComponent, bufferSize: i32, dataProc: DataProcRecordPtr, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __a: [u32; 14] = [data as usize as u32, desc as usize as u32, dst as usize as u32, srcRect as usize as u32, matrix as usize as u32, mode as i32 as u32, mask as usize as u32, matte as usize as u32, matteRect as usize as u32, accuracy as u32, codec as usize as u32, bufferSize as u32, dataProc as usize as u32, progressProc as usize as u32];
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
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        "move.l (48,%a0), -(%sp)",
        "move.l (52,%a0), -(%sp)",
        ".short 0x7009, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompressSequenceBegin`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompressSequenceBegin(seqID: *mut ImageSequence, src: PixMapHandle, prev: PixMapHandle, srcRect: *const Rect, prevRect: *const Rect, colorDepth: INTEGER, cType: CodecType, codec: CompressorComponent, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32, clut: CTabHandle, flags: CodecFlags, desc: ImageDescriptionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompressSequenceBegin")] fn CompressSequenceBegin(seqID: *mut ImageSequence, src: PixMapHandle, prev: PixMapHandle, srcRect: *const Rect, prevRect: *const Rect, colorDepth: INTEGER, cType: CodecType, codec: CompressorComponent, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32, clut: CTabHandle, flags: CodecFlags, desc: ImageDescriptionHandle) -> u32; }
    let __r = CompressSequenceBegin(seqID, src, prev, srcRect, prevRect, colorDepth, cType, codec, spatialQuality, temporalQuality, keyFrameRate, clut, flags, desc);
    __r as OSErr
}
/// `CompressSequenceBegin`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompressSequenceBegin(seqID: *mut ImageSequence, src: PixMapHandle, prev: PixMapHandle, srcRect: *const Rect, prevRect: *const Rect, colorDepth: INTEGER, cType: CodecType, codec: CompressorComponent, spatialQuality: CodecQ, temporalQuality: CodecQ, keyFrameRate: i32, clut: CTabHandle, flags: CodecFlags, desc: ImageDescriptionHandle) -> OSErr {
    let __a: [u32; 14] = [seqID as usize as u32, src as usize as u32, prev as usize as u32, srcRect as usize as u32, prevRect as usize as u32, colorDepth as i32 as u32, cType as u32, codec as usize as u32, spatialQuality as u32, temporalQuality as u32, keyFrameRate as u32, clut as usize as u32, flags as u32, desc as usize as u32];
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
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        "move.l (44,%a0), -(%sp)",
        "move.w (50,%a0), -(%sp)",
        "move.l (52,%a0), -(%sp)",
        ".short 0x700A, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompressSequenceFrame`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompressSequenceFrame(seqID: ImageSequence, src: PixMapHandle, srcRect: *const Rect, flags: CodecFlags, data: Ptr, dataSize: *mut i32, similarity: *mut u8, asyncCompletionProc: CompletionProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompressSequenceFrame")] fn CompressSequenceFrame(seqID: ImageSequence, src: PixMapHandle, srcRect: *const Rect, flags: CodecFlags, data: Ptr, dataSize: *mut i32, similarity: *mut u8, asyncCompletionProc: CompletionProcRecordPtr) -> u32; }
    let __r = CompressSequenceFrame(seqID, src, srcRect, flags, data, dataSize, similarity, asyncCompletionProc);
    __r as OSErr
}
/// `CompressSequenceFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompressSequenceFrame(seqID: ImageSequence, src: PixMapHandle, srcRect: *const Rect, flags: CodecFlags, data: Ptr, dataSize: *mut i32, similarity: *mut u8, asyncCompletionProc: CompletionProcRecordPtr) -> OSErr {
    let __a: [u32; 8] = [seqID as u32, src as usize as u32, srcRect as usize as u32, flags as u32, data as usize as u32, dataSize as usize as u32, similarity as usize as u32, asyncCompletionProc as usize as u32];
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
        ".short 0x700B, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DecompressSequenceBegin`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecompressSequenceBegin(seqID: *mut ImageSequence, desc: ImageDescriptionHandle, port: CGrafPtr, gdh: GDHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, flags: CodecFlags, accuracy: CodecQ, codec: DecompressorComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecompressSequenceBegin")] fn DecompressSequenceBegin(seqID: *mut ImageSequence, desc: ImageDescriptionHandle, port: CGrafPtr, gdh: GDHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, flags: CodecFlags, accuracy: CodecQ, codec: DecompressorComponent) -> u32; }
    let __r = DecompressSequenceBegin(seqID, desc, port, gdh, srcRect, matrix, mode, mask, flags, accuracy, codec);
    __r as OSErr
}
/// `DecompressSequenceBegin`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DecompressSequenceBegin(seqID: *mut ImageSequence, desc: ImageDescriptionHandle, port: CGrafPtr, gdh: GDHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, flags: CodecFlags, accuracy: CodecQ, codec: DecompressorComponent) -> OSErr {
    let __a: [u32; 11] = [seqID as usize as u32, desc as usize as u32, port as usize as u32, gdh as usize as u32, srcRect as usize as u32, matrix as usize as u32, mode as i32 as u32, mask as usize as u32, flags as u32, accuracy as u32, codec as usize as u32];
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
        "move.w (34,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        ".short 0x700D, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DecompressSequenceFrame`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecompressSequenceFrame(seqID: ImageSequence, data: Ptr, inFlags: CodecFlags, outFlags: *mut CodecFlags, asyncCompletionProc: CompletionProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecompressSequenceFrame")] fn DecompressSequenceFrame(seqID: ImageSequence, data: Ptr, inFlags: CodecFlags, outFlags: *mut CodecFlags, asyncCompletionProc: CompletionProcRecordPtr) -> u32; }
    let __r = DecompressSequenceFrame(seqID, data, inFlags, outFlags, asyncCompletionProc);
    __r as OSErr
}
/// `DecompressSequenceFrame`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DecompressSequenceFrame(seqID: ImageSequence, data: Ptr, inFlags: CodecFlags, outFlags: *mut CodecFlags, asyncCompletionProc: CompletionProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x700E, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) inFlags as u16,
        a3 = in(reg) outFlags as usize as u32,
        a4 = in(reg) asyncCompletionProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceMatrix`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceMatrix(seqID: ImageSequence, matrix: MatrixRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceMatrix")] fn SetDSequenceMatrix(seqID: ImageSequence, matrix: MatrixRecordPtr) -> u32; }
    let __r = SetDSequenceMatrix(seqID, matrix);
    __r as OSErr
}
/// `SetDSequenceMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceMatrix(seqID: ImageSequence, matrix: MatrixRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7010, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) matrix as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceMatte`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceMatte(seqID: ImageSequence, matte: PixMapHandle, matteRect: *const Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceMatte")] fn SetDSequenceMatte(seqID: ImageSequence, matte: PixMapHandle, matteRect: *const Rect) -> u32; }
    let __r = SetDSequenceMatte(seqID, matte, matteRect);
    __r as OSErr
}
/// `SetDSequenceMatte`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceMatte(seqID: ImageSequence, matte: PixMapHandle, matteRect: *const Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7011, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) matte as usize as u32,
        a2 = in(reg) matteRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceMask`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceMask(seqID: ImageSequence, mask: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceMask")] fn SetDSequenceMask(seqID: ImageSequence, mask: RgnHandle) -> u32; }
    let __r = SetDSequenceMask(seqID, mask);
    __r as OSErr
}
/// `SetDSequenceMask`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceMask(seqID: ImageSequence, mask: RgnHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7012, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) mask as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceTransferMode`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceTransferMode(seqID: ImageSequence, mode: INTEGER, opColor: *const RGBColor) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceTransferMode")] fn SetDSequenceTransferMode(seqID: ImageSequence, mode: INTEGER, opColor: *const RGBColor) -> u32; }
    let __r = SetDSequenceTransferMode(seqID, mode, opColor);
    __r as OSErr
}
/// `SetDSequenceTransferMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceTransferMode(seqID: ImageSequence, mode: INTEGER, opColor: *const RGBColor) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7013, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) mode as u16,
        a2 = in(reg) opColor as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceDataProc`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceDataProc(seqID: ImageSequence, dataProc: DataProcRecordPtr, bufferSize: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceDataProc")] fn SetDSequenceDataProc(seqID: ImageSequence, dataProc: DataProcRecordPtr, bufferSize: i32) -> u32; }
    let __r = SetDSequenceDataProc(seqID, dataProc, bufferSize);
    __r as OSErr
}
/// `SetDSequenceDataProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceDataProc(seqID: ImageSequence, dataProc: DataProcRecordPtr, bufferSize: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7014, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) dataProc as usize as u32,
        a2 = in(reg) bufferSize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceAccuracy`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceAccuracy(seqID: ImageSequence, accuracy: CodecQ) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceAccuracy")] fn SetDSequenceAccuracy(seqID: ImageSequence, accuracy: CodecQ) -> u32; }
    let __r = SetDSequenceAccuracy(seqID, accuracy);
    __r as OSErr
}
/// `SetDSequenceAccuracy`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceAccuracy(seqID: ImageSequence, accuracy: CodecQ) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7034, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) accuracy as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetDSequenceSrcRect`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceSrcRect(seqID: ImageSequence, srcRect: *const Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceSrcRect")] fn SetDSequenceSrcRect(seqID: ImageSequence, srcRect: *const Rect) -> u32; }
    let __r = SetDSequenceSrcRect(seqID, srcRect);
    __r as OSErr
}
/// `SetDSequenceSrcRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDSequenceSrcRect(seqID: ImageSequence, srcRect: *const Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7035, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) srcRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDSequenceImageBuffer`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDSequenceImageBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDSequenceImageBuffer")] fn GetDSequenceImageBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> u32; }
    let __r = GetDSequenceImageBuffer(seqID, gworld);
    __r as OSErr
}
/// `GetDSequenceImageBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDSequenceImageBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7015, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) gworld as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetDSequenceScreenBuffer`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDSequenceScreenBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDSequenceScreenBuffer")] fn GetDSequenceScreenBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> u32; }
    let __r = GetDSequenceScreenBuffer(seqID, gworld);
    __r as OSErr
}
/// `GetDSequenceScreenBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDSequenceScreenBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7016, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) gworld as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCSequenceQuality`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequenceQuality(seqID: ImageSequence, spatialQuality: CodecQ, temporalQuality: CodecQ) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequenceQuality")] fn SetCSequenceQuality(seqID: ImageSequence, spatialQuality: CodecQ, temporalQuality: CodecQ) -> u32; }
    let __r = SetCSequenceQuality(seqID, spatialQuality, temporalQuality);
    __r as OSErr
}
/// `SetCSequenceQuality`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCSequenceQuality(seqID: ImageSequence, spatialQuality: CodecQ, temporalQuality: CodecQ) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7017, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) spatialQuality as u32,
        a2 = in(reg) temporalQuality as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCSequencePrev`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequencePrev(seqID: ImageSequence, prev: PixMapHandle, prevRect: *const Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequencePrev")] fn SetCSequencePrev(seqID: ImageSequence, prev: PixMapHandle, prevRect: *const Rect) -> u32; }
    let __r = SetCSequencePrev(seqID, prev, prevRect);
    __r as OSErr
}
/// `SetCSequencePrev`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCSequencePrev(seqID: ImageSequence, prev: PixMapHandle, prevRect: *const Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7018, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) prev as usize as u32,
        a2 = in(reg) prevRect as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCSequenceFlushProc`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequenceFlushProc(seqID: ImageSequence, flushProc: FlushProcRecordPtr, bufferSize: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequenceFlushProc")] fn SetCSequenceFlushProc(seqID: ImageSequence, flushProc: FlushProcRecordPtr, bufferSize: i32) -> u32; }
    let __r = SetCSequenceFlushProc(seqID, flushProc, bufferSize);
    __r as OSErr
}
/// `SetCSequenceFlushProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCSequenceFlushProc(seqID: ImageSequence, flushProc: FlushProcRecordPtr, bufferSize: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7033, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) flushProc as usize as u32,
        a2 = in(reg) bufferSize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCSequenceKeyFrameRate`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequenceKeyFrameRate(seqID: ImageSequence, keyframerate: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequenceKeyFrameRate")] fn SetCSequenceKeyFrameRate(seqID: ImageSequence, keyframerate: i32) -> u32; }
    let __r = SetCSequenceKeyFrameRate(seqID, keyframerate);
    __r as OSErr
}
/// `SetCSequenceKeyFrameRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCSequenceKeyFrameRate(seqID: ImageSequence, keyframerate: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7036, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) keyframerate as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCSequenceKeyFrameRate`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCSequenceKeyFrameRate(seqID: ImageSequence, keyframerate: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCSequenceKeyFrameRate")] fn GetCSequenceKeyFrameRate(seqID: ImageSequence, keyframerate: *mut i32) -> u32; }
    let __r = GetCSequenceKeyFrameRate(seqID, keyframerate);
    __r as OSErr
}
/// `GetCSequenceKeyFrameRate`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCSequenceKeyFrameRate(seqID: ImageSequence, keyframerate: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x004B, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) keyframerate as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCSequencePrevBuffer`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCSequencePrevBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCSequencePrevBuffer")] fn GetCSequencePrevBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> u32; }
    let __r = GetCSequencePrevBuffer(seqID, gworld);
    __r as OSErr
}
/// `GetCSequencePrevBuffer`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCSequencePrevBuffer(seqID: ImageSequence, gworld: *mut GWorldPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7019, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) gworld as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CDSequenceBusy`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceBusy(seqID: ImageSequence) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceBusy")] fn CDSequenceBusy(seqID: ImageSequence) -> u32; }
    let __r = CDSequenceBusy(seqID);
    __r as OSErr
}
/// `CDSequenceBusy`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CDSequenceBusy(seqID: ImageSequence) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701A, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CDSequenceEnd`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceEnd(seqID: ImageSequence) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceEnd")] fn CDSequenceEnd(seqID: ImageSequence) -> u32; }
    let __r = CDSequenceEnd(seqID);
    __r as OSErr
}
/// `CDSequenceEnd`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CDSequenceEnd(seqID: ImageSequence) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x701B, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCompressedImageSize`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCompressedImageSize(desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: DataProcRecordPtr, dataSize: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCompressedImageSize")] fn GetCompressedImageSize(desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: DataProcRecordPtr, dataSize: *mut i32) -> u32; }
    let __r = GetCompressedImageSize(desc, data, bufferSize, dataProc, dataSize);
    __r as OSErr
}
/// `GetCompressedImageSize`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCompressedImageSize(desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: DataProcRecordPtr, dataSize: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x701C, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) data as usize as u32,
        a2 = in(reg) bufferSize as u32,
        a3 = in(reg) dataProc as usize as u32,
        a4 = in(reg) dataSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSimilarity`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSimilarity(src: PixMapHandle, srcRect: *const Rect, desc: ImageDescriptionHandle, data: Ptr, similarity: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSimilarity")] fn GetSimilarity(src: PixMapHandle, srcRect: *const Rect, desc: ImageDescriptionHandle, data: Ptr, similarity: *mut Fixed) -> u32; }
    let __r = GetSimilarity(src, srcRect, desc, data, similarity);
    __r as OSErr
}
/// `GetSimilarity`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSimilarity(src: PixMapHandle, srcRect: *const Rect, desc: ImageDescriptionHandle, data: Ptr, similarity: *mut Fixed) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x701D, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) src as usize as u32,
        a1 = in(reg) srcRect as usize as u32,
        a2 = in(reg) desc as usize as u32,
        a3 = in(reg) data as usize as u32,
        a4 = in(reg) similarity as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetImageDescriptionCTable`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetImageDescriptionCTable(desc: ImageDescriptionHandle, ctable: *mut CTabHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetImageDescriptionCTable")] fn GetImageDescriptionCTable(desc: ImageDescriptionHandle, ctable: *mut CTabHandle) -> u32; }
    let __r = GetImageDescriptionCTable(desc, ctable);
    __r as OSErr
}
/// `GetImageDescriptionCTable`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetImageDescriptionCTable(desc: ImageDescriptionHandle, ctable: *mut CTabHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701E, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) ctable as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetImageDescriptionCTable`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetImageDescriptionCTable(desc: ImageDescriptionHandle, ctable: CTabHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetImageDescriptionCTable")] fn SetImageDescriptionCTable(desc: ImageDescriptionHandle, ctable: CTabHandle) -> u32; }
    let __r = SetImageDescriptionCTable(desc, ctable);
    __r as OSErr
}
/// `SetImageDescriptionCTable`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetImageDescriptionCTable(desc: ImageDescriptionHandle, ctable: CTabHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701F, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) ctable as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetImageDescriptionExtension`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetImageDescriptionExtension(desc: ImageDescriptionHandle, extension: *mut Handle, idType: i32, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetImageDescriptionExtension")] fn GetImageDescriptionExtension(desc: ImageDescriptionHandle, extension: *mut Handle, idType: i32, index: i32) -> u32; }
    let __r = GetImageDescriptionExtension(desc, extension, idType, index);
    __r as OSErr
}
/// `GetImageDescriptionExtension`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetImageDescriptionExtension(desc: ImageDescriptionHandle, extension: *mut Handle, idType: i32, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7020, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) extension as usize as u32,
        a2 = in(reg) idType as u32,
        a3 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetImageDescriptionExtension`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetImageDescriptionExtension(desc: ImageDescriptionHandle, extension: Handle, idType: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7021, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) extension as usize as u32,
        a2 = in(reg) idType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `RemoveImageDescriptionExtension`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveImageDescriptionExtension(desc: *mut *mut ImageDescription, type_: i32, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveImageDescriptionExtension")] fn RemoveImageDescriptionExtension(desc: *mut *mut ImageDescription, type_: i32, index: i32) -> u32; }
    let __r = RemoveImageDescriptionExtension(desc, type_, index);
    __r as OSErr
}
/// `RemoveImageDescriptionExtension`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RemoveImageDescriptionExtension(desc: *mut *mut ImageDescription, type_: i32, index: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x000C, 0x003A, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) type_ as u32,
        a2 = in(reg) index as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CountImageDescriptionExtensionType`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountImageDescriptionExtensionType(desc: *mut *mut ImageDescription, type_: i32, count: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountImageDescriptionExtensionType")] fn CountImageDescriptionExtensionType(desc: *mut *mut ImageDescription, type_: i32, count: *mut i32) -> u32; }
    let __r = CountImageDescriptionExtensionType(desc, type_, count);
    __r as OSErr
}
/// `CountImageDescriptionExtensionType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountImageDescriptionExtensionType(desc: *mut *mut ImageDescription, type_: i32, count: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x000C, 0x003B, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) type_ as u32,
        a2 = in(reg) count as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetNextImageDescriptionExtensionType`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetNextImageDescriptionExtensionType(desc: *mut *mut ImageDescription, type_: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextImageDescriptionExtensionType")] fn GetNextImageDescriptionExtensionType(desc: *mut *mut ImageDescription, type_: *mut i32) -> u32; }
    let __r = GetNextImageDescriptionExtensionType(desc, type_);
    __r as OSErr
}
/// `GetNextImageDescriptionExtensionType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextImageDescriptionExtensionType(desc: *mut *mut ImageDescription, type_: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x003C, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) desc as usize as u32,
        a1 = in(reg) type_ as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindCodec`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindCodec(cType: CodecType, specCodec: CodecComponent, compressor: *mut CompressorComponent, decompressor: *mut DecompressorComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindCodec")] fn FindCodec(cType: CodecType, specCodec: CodecComponent, compressor: *mut CompressorComponent, decompressor: *mut DecompressorComponent) -> u32; }
    let __r = FindCodec(cType, specCodec, compressor, decompressor);
    __r as OSErr
}
/// `FindCodec`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindCodec(cType: CodecType, specCodec: CodecComponent, compressor: *mut CompressorComponent, decompressor: *mut DecompressorComponent) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7023, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) cType as u32,
        a1 = in(reg) specCodec as usize as u32,
        a2 = in(reg) compressor as usize as u32,
        a3 = in(reg) decompressor as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompressPicture`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompressPicture(srcPicture: PicHandle, dstPicture: PicHandle, quality: CodecQ, cType: CodecType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompressPicture")] fn CompressPicture(srcPicture: PicHandle, dstPicture: PicHandle, quality: CodecQ, cType: CodecType) -> u32; }
    let __r = CompressPicture(srcPicture, dstPicture, quality, cType);
    __r as OSErr
}
/// `CompressPicture`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompressPicture(srcPicture: PicHandle, dstPicture: PicHandle, quality: CodecQ, cType: CodecType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7024, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcPicture as usize as u32,
        a1 = in(reg) dstPicture as usize as u32,
        a2 = in(reg) quality as u32,
        a3 = in(reg) cType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FCompressPicture`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FCompressPicture(srcPicture: PicHandle, dstPicture: PicHandle, colorDepth: INTEGER, clut: CTabHandle, quality: CodecQ, doDither: INTEGER, compressAgain: INTEGER, progressProc: ProgressProcRecordPtr, cType: CodecType, codec: CompressorComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FCompressPicture")] fn FCompressPicture(srcPicture: PicHandle, dstPicture: PicHandle, colorDepth: INTEGER, clut: CTabHandle, quality: CodecQ, doDither: INTEGER, compressAgain: INTEGER, progressProc: ProgressProcRecordPtr, cType: CodecType, codec: CompressorComponent) -> u32; }
    let __r = FCompressPicture(srcPicture, dstPicture, colorDepth, clut, quality, doDither, compressAgain, progressProc, cType, codec);
    __r as OSErr
}
/// `FCompressPicture`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FCompressPicture(srcPicture: PicHandle, dstPicture: PicHandle, colorDepth: INTEGER, clut: CTabHandle, quality: CodecQ, doDither: INTEGER, compressAgain: INTEGER, progressProc: ProgressProcRecordPtr, cType: CodecType, codec: CompressorComponent) -> OSErr {
    let __a: [u32; 10] = [srcPicture as usize as u32, dstPicture as usize as u32, colorDepth as i32 as u32, clut as usize as u32, quality as u32, doDither as i32 as u32, compressAgain as i32 as u32, progressProc as usize as u32, cType as u32, codec as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        ".short 0x7025, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `CompressPictureFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CompressPictureFile(srcRefNum: INTEGER, dstRefNum: INTEGER, quality: CodecQ, cType: CodecType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompressPictureFile")] fn CompressPictureFile(srcRefNum: INTEGER, dstRefNum: INTEGER, quality: CodecQ, cType: CodecType) -> u32; }
    let __r = CompressPictureFile(srcRefNum, dstRefNum, quality, cType);
    __r as OSErr
}
/// `CompressPictureFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CompressPictureFile(srcRefNum: INTEGER, dstRefNum: INTEGER, quality: CodecQ, cType: CodecType) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7026, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcRefNum as u16,
        a1 = in(reg) dstRefNum as u16,
        a2 = in(reg) quality as u32,
        a3 = in(reg) cType as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FCompressPictureFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FCompressPictureFile(srcRefNum: INTEGER, dstRefNum: INTEGER, colorDepth: INTEGER, clut: CTabHandle, quality: CodecQ, doDither: INTEGER, compressAgain: INTEGER, progressProc: ProgressProcRecordPtr, cType: CodecType, codec: CompressorComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FCompressPictureFile")] fn FCompressPictureFile(srcRefNum: INTEGER, dstRefNum: INTEGER, colorDepth: INTEGER, clut: CTabHandle, quality: CodecQ, doDither: INTEGER, compressAgain: INTEGER, progressProc: ProgressProcRecordPtr, cType: CodecType, codec: CompressorComponent) -> u32; }
    let __r = FCompressPictureFile(srcRefNum, dstRefNum, colorDepth, clut, quality, doDither, compressAgain, progressProc, cType, codec);
    __r as OSErr
}
/// `FCompressPictureFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FCompressPictureFile(srcRefNum: INTEGER, dstRefNum: INTEGER, colorDepth: INTEGER, clut: CTabHandle, quality: CodecQ, doDither: INTEGER, compressAgain: INTEGER, progressProc: ProgressProcRecordPtr, cType: CodecType, codec: CompressorComponent) -> OSErr {
    let __a: [u32; 10] = [srcRefNum as i32 as u32, dstRefNum as i32 as u32, colorDepth as i32 as u32, clut as usize as u32, quality as u32, doDither as i32 as u32, compressAgain as i32 as u32, progressProc as usize as u32, cType as u32, codec as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w (2,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.w (26,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        ".short 0x7027, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetPictureFileHeader`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPictureFileHeader(refNum: INTEGER, frame: *mut Rect, header: *mut OpenCPicParams) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPictureFileHeader")] fn GetPictureFileHeader(refNum: INTEGER, frame: *mut Rect, header: *mut OpenCPicParams) -> u32; }
    let __r = GetPictureFileHeader(refNum, frame, header);
    __r as OSErr
}
/// `GetPictureFileHeader`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPictureFileHeader(refNum: INTEGER, frame: *mut Rect, header: *mut OpenCPicParams) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7028, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) frame as usize as u32,
        a2 = in(reg) header as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DrawPictureFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DrawPictureFile(refNum: INTEGER, frame: *const Rect, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawPictureFile")] fn DrawPictureFile(refNum: INTEGER, frame: *const Rect, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = DrawPictureFile(refNum, frame, progressProc);
    __r as OSErr
}
/// `DrawPictureFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawPictureFile(refNum: INTEGER, frame: *const Rect, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7029, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) frame as usize as u32,
        a2 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DrawTrimmedPicture`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DrawTrimmedPicture(srcPicture: PicHandle, frame: *const Rect, trimMask: RgnHandle, doDither: INTEGER, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawTrimmedPicture")] fn DrawTrimmedPicture(srcPicture: PicHandle, frame: *const Rect, trimMask: RgnHandle, doDither: INTEGER, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = DrawTrimmedPicture(srcPicture, frame, trimMask, doDither, progressProc);
    __r as OSErr
}
/// `DrawTrimmedPicture`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawTrimmedPicture(srcPicture: PicHandle, frame: *const Rect, trimMask: RgnHandle, doDither: INTEGER, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x702E, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcPicture as usize as u32,
        a1 = in(reg) frame as usize as u32,
        a2 = in(reg) trimMask as usize as u32,
        a3 = in(reg) doDither as u16,
        a4 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `DrawTrimmedPictureFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DrawTrimmedPictureFile(srcRefnum: INTEGER, frame: *const Rect, trimMask: RgnHandle, doDither: INTEGER, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DrawTrimmedPictureFile")] fn DrawTrimmedPictureFile(srcRefnum: INTEGER, frame: *const Rect, trimMask: RgnHandle, doDither: INTEGER, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = DrawTrimmedPictureFile(srcRefnum, frame, trimMask, doDither, progressProc);
    __r as OSErr
}
/// `DrawTrimmedPictureFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DrawTrimmedPictureFile(srcRefnum: INTEGER, frame: *const Rect, trimMask: RgnHandle, doDither: INTEGER, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.w {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x702F, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) srcRefnum as u16,
        a1 = in(reg) frame as usize as u32,
        a2 = in(reg) trimMask as usize as u32,
        a3 = in(reg) doDither as u16,
        a4 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MakeThumbnailFromPicture`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeThumbnailFromPicture(picture: PicHandle, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeThumbnailFromPicture")] fn MakeThumbnailFromPicture(picture: PicHandle, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = MakeThumbnailFromPicture(picture, colorDepth, thumbnail, progressProc);
    __r as OSErr
}
/// `MakeThumbnailFromPicture`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeThumbnailFromPicture(picture: PicHandle, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x702A, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) picture as usize as u32,
        a1 = in(reg) colorDepth as u16,
        a2 = in(reg) thumbnail as usize as u32,
        a3 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MakeThumbnailFromPictureFile`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeThumbnailFromPictureFile(refNum: INTEGER, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeThumbnailFromPictureFile")] fn MakeThumbnailFromPictureFile(refNum: INTEGER, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = MakeThumbnailFromPictureFile(refNum, colorDepth, thumbnail, progressProc);
    __r as OSErr
}
/// `MakeThumbnailFromPictureFile`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeThumbnailFromPictureFile(refNum: INTEGER, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x702B, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) refNum as u16,
        a1 = in(reg) colorDepth as u16,
        a2 = in(reg) thumbnail as usize as u32,
        a3 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `MakeThumbnailFromPixMap`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeThumbnailFromPixMap(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeThumbnailFromPixMap")] fn MakeThumbnailFromPixMap(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = MakeThumbnailFromPixMap(src, srcRect, colorDepth, thumbnail, progressProc);
    __r as OSErr
}
/// `MakeThumbnailFromPixMap`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeThumbnailFromPixMap(src: PixMapHandle, srcRect: *const Rect, colorDepth: INTEGER, thumbnail: PicHandle, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x702C, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) src as usize as u32,
        a1 = in(reg) srcRect as usize as u32,
        a2 = in(reg) colorDepth as u16,
        a3 = in(reg) thumbnail as usize as u32,
        a4 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `TrimImage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TrimImage(desc: ImageDescriptionHandle, inData: Ptr, inBufferSize: i32, dataProc: DataProcRecordPtr, outData: Ptr, outBufferSize: i32, flushProc: FlushProcRecordPtr, trimRect: *mut Rect, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TrimImage")] fn TrimImage(desc: ImageDescriptionHandle, inData: Ptr, inBufferSize: i32, dataProc: DataProcRecordPtr, outData: Ptr, outBufferSize: i32, flushProc: FlushProcRecordPtr, trimRect: *mut Rect, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = TrimImage(desc, inData, inBufferSize, dataProc, outData, outBufferSize, flushProc, trimRect, progressProc);
    __r as OSErr
}
/// `TrimImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TrimImage(desc: ImageDescriptionHandle, inData: Ptr, inBufferSize: i32, dataProc: DataProcRecordPtr, outData: Ptr, outBufferSize: i32, flushProc: FlushProcRecordPtr, trimRect: *mut Rect, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __a: [u32; 9] = [desc as usize as u32, inData as usize as u32, inBufferSize as u32, dataProc as usize as u32, outData as usize as u32, outBufferSize as u32, flushProc as usize as u32, trimRect as usize as u32, progressProc as usize as u32];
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
        ".short 0x702D, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `ConvertImage`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ConvertImage(srcDD: ImageDescriptionHandle, srcData: Ptr, colorDepth: INTEGER, clut: CTabHandle, accuracy: CodecQ, quality: CodecQ, cType: CodecType, codec: CodecComponent, dstDD: ImageDescriptionHandle, dstData: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConvertImage")] fn ConvertImage(srcDD: ImageDescriptionHandle, srcData: Ptr, colorDepth: INTEGER, clut: CTabHandle, accuracy: CodecQ, quality: CodecQ, cType: CodecType, codec: CodecComponent, dstDD: ImageDescriptionHandle, dstData: Ptr) -> u32; }
    let __r = ConvertImage(srcDD, srcData, colorDepth, clut, accuracy, quality, cType, codec, dstDD, dstData);
    __r as OSErr
}
/// `ConvertImage`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ConvertImage(srcDD: ImageDescriptionHandle, srcData: Ptr, colorDepth: INTEGER, clut: CTabHandle, accuracy: CodecQ, quality: CodecQ, cType: CodecType, codec: CodecComponent, dstDD: ImageDescriptionHandle, dstData: Ptr) -> OSErr {
    let __a: [u32; 10] = [srcDD as usize as u32, srcData as usize as u32, colorDepth as i32 as u32, clut as usize as u32, accuracy as u32, quality as u32, cType as u32, codec as usize as u32, dstDD as usize as u32, dstData as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.w (10,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        ".short 0x7030, 0xAAA3",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCompressedPixMapInfo`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCompressedPixMapInfo(pix: PixMapPtr, desc: *mut ImageDescriptionHandle, data: *mut Ptr, bufferSize: *mut i32, dataProc: *mut DataProcRecord, progressProc: *mut ProgressProcRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCompressedPixMapInfo")] fn GetCompressedPixMapInfo(pix: PixMapPtr, desc: *mut ImageDescriptionHandle, data: *mut Ptr, bufferSize: *mut i32, dataProc: *mut DataProcRecord, progressProc: *mut ProgressProcRecord) -> u32; }
    let __r = GetCompressedPixMapInfo(pix, desc, data, bufferSize, dataProc, progressProc);
    __r as OSErr
}
/// `GetCompressedPixMapInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCompressedPixMapInfo(pix: PixMapPtr, desc: *mut ImageDescriptionHandle, data: *mut Ptr, bufferSize: *mut i32, dataProc: *mut DataProcRecord, progressProc: *mut ProgressProcRecord) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7037, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pix as usize as u32,
        a1 = in(reg) desc as usize as u32,
        a2 = in(reg) data as usize as u32,
        a3 = in(reg) bufferSize as usize as u32,
        a4 = in(reg) dataProc as usize as u32,
        a5 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCompressedPixMapInfo`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCompressedPixMapInfo(pix: PixMapPtr, desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: DataProcRecordPtr, progressProc: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCompressedPixMapInfo")] fn SetCompressedPixMapInfo(pix: PixMapPtr, desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: DataProcRecordPtr, progressProc: ProgressProcRecordPtr) -> u32; }
    let __r = SetCompressedPixMapInfo(pix, desc, data, bufferSize, dataProc, progressProc);
    __r as OSErr
}
/// `SetCompressedPixMapInfo`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCompressedPixMapInfo(pix: PixMapPtr, desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: DataProcRecordPtr, progressProc: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x7038, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pix as usize as u32,
        a1 = in(reg) desc as usize as u32,
        a2 = in(reg) data as usize as u32,
        a3 = in(reg) bufferSize as u32,
        a4 = in(reg) dataProc as usize as u32,
        a5 = in(reg) progressProc as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StdPix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StdPix")] pub fn StdPix(src: PixMapPtr, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, matte: PixMapPtr, matteRect: *const Rect, flags: INTEGER);
}
/// `StdPix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StdPix(src: PixMapPtr, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, matte: PixMapPtr, matteRect: *const Rect, flags: INTEGER) {
    let __a: [u32; 8] = [src as usize as u32, srcRect as usize as u32, matrix as usize as u32, mode as i32 as u32, mask as usize as u32, matte as usize as u32, matteRect as usize as u32, flags as i32 as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        ".short 0x700C, 0xAAA3",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TransformRgn`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TransformRgn(mp: MatrixRecordPtr, r: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransformRgn")] fn TransformRgn(mp: MatrixRecordPtr, r: RgnHandle) -> u32; }
    let __r = TransformRgn(mp, r);
    __r as OSErr
}
/// `TransformRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TransformRgn(mp: MatrixRecordPtr, r: RgnHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7039, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) mp as usize as u32,
        a1 = in(reg) r as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SFGetFilePreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFGetFilePreview")] pub fn SFGetFilePreview(where_: Point, prompt: ConstStr255Param, fileFilter: FileFilterProcPtr, numTypes: INTEGER, typeList: *mut OSType, dlgHook: DlgHookProcPtr, reply: *mut SFReply);
}
/// `SFGetFilePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFGetFilePreview(where_: Point, prompt: ConstStr255Param, fileFilter: FileFilterProcPtr, numTypes: INTEGER, typeList: *mut OSType, dlgHook: DlgHookProcPtr, reply: *mut SFReply) {
    let __a: [u32; 7] = [where_ as u32, prompt as usize as u32, ::core::mem::transmute::<FileFilterProcPtr, u32>(fileFilter), numTypes as i32 as u32, typeList as usize as u32, ::core::mem::transmute::<DlgHookProcPtr, u32>(dlgHook), reply as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0041, 0xAAA3",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SFPGetFilePreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFPGetFilePreview")] pub fn SFPGetFilePreview(where_: Point, prompt: ConstStr255Param, fileFilter: FileFilterProcPtr, numTypes: INTEGER, typeList: *mut OSType, dlgHook: DlgHookProcPtr, reply: *mut SFReply, dlgID: INTEGER, filterProc: ModalFilterProcPtr);
}
/// `SFPGetFilePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFPGetFilePreview(where_: Point, prompt: ConstStr255Param, fileFilter: FileFilterProcPtr, numTypes: INTEGER, typeList: *mut OSType, dlgHook: DlgHookProcPtr, reply: *mut SFReply, dlgID: INTEGER, filterProc: ModalFilterProcPtr) {
    let __a: [u32; 9] = [where_ as u32, prompt as usize as u32, ::core::mem::transmute::<FileFilterProcPtr, u32>(fileFilter), numTypes as i32 as u32, typeList as usize as u32, ::core::mem::transmute::<DlgHookProcPtr, u32>(dlgHook), reply as usize as u32, dlgID as i32 as u32, ::core::mem::transmute::<ModalFilterProcPtr, u32>(filterProc)];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.w (30,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        ".short 0x303C, 0x0042, 0xAAA3",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StandardGetFilePreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StandardGetFilePreview")] pub fn StandardGetFilePreview(fileFilter: FileFilterProcPtr, numTypes: INTEGER, typeList: *mut OSType, reply: *mut StandardFileReply);
}
/// `StandardGetFilePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StandardGetFilePreview(fileFilter: FileFilterProcPtr, numTypes: INTEGER, typeList: *mut OSType, reply: *mut StandardFileReply) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0043, 0xAAA3",
        a0 = in(reg) ::core::mem::transmute::<FileFilterProcPtr, u32>(fileFilter),
        a1 = in(reg) numTypes as u16,
        a2 = in(reg) typeList as usize as u32,
        a3 = in(reg) reply as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CustomGetFilePreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CustomGetFilePreview")] pub fn CustomGetFilePreview(fileFilter: FileFilterYDProcPtr, numTypes: INTEGER, typeList: *mut OSType, reply: *mut StandardFileReply, dlgID: INTEGER, where_: Point, dlgHook: DlgHookYDProcPtr, filterProc: ModalFilterYDProcPtr, activeList: *mut INTEGER, activateProc: ActivateYDProcPtr, yourDataPtr: *mut c_void);
}
/// `CustomGetFilePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CustomGetFilePreview(fileFilter: FileFilterYDProcPtr, numTypes: INTEGER, typeList: *mut OSType, reply: *mut StandardFileReply, dlgID: INTEGER, where_: Point, dlgHook: DlgHookYDProcPtr, filterProc: ModalFilterYDProcPtr, activeList: *mut INTEGER, activateProc: ActivateYDProcPtr, yourDataPtr: *mut c_void) {
    let __a: [u32; 11] = [::core::mem::transmute::<FileFilterYDProcPtr, u32>(fileFilter), numTypes as i32 as u32, typeList as usize as u32, reply as usize as u32, dlgID as i32 as u32, where_ as u32, ::core::mem::transmute::<DlgHookYDProcPtr, u32>(dlgHook), ::core::mem::transmute::<ModalFilterYDProcPtr, u32>(filterProc), activeList as usize as u32, ::core::mem::transmute::<ActivateYDProcPtr, u32>(activateProc), yourDataPtr as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.w (6,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        "move.l (40,%a0), -(%sp)",
        ".short 0x303C, 0x0044, 0xAAA3",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `MakeFilePreview`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeFilePreview(resRefNum: INTEGER, progress: ProgressProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeFilePreview")] fn MakeFilePreview(resRefNum: INTEGER, progress: ProgressProcRecordPtr) -> u32; }
    let __r = MakeFilePreview(resRefNum, progress);
    __r as OSErr
}
/// `MakeFilePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MakeFilePreview(resRefNum: INTEGER, progress: ProgressProcRecordPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0045, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) resRefNum as u16,
        a1 = in(reg) progress as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AddFilePreview`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddFilePreview(resRefNum: INTEGER, previewType: OSType, previewData: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddFilePreview")] fn AddFilePreview(resRefNum: INTEGER, previewType: OSType, previewData: Handle) -> u32; }
    let __r = AddFilePreview(resRefNum, previewType, previewData);
    __r as OSErr
}
/// `AddFilePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AddFilePreview(resRefNum: INTEGER, previewType: OSType, previewData: Handle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x0046, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) resRefNum as u16,
        a1 = in(reg) previewType as u32,
        a2 = in(reg) previewData as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AlignScreenRect`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AlignScreenRect")] pub fn AlignScreenRect(rp: *mut Rect, alignmentProc: AlignmentProcRecordPtr);
}
/// `AlignScreenRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AlignScreenRect(rp: *mut Rect, alignmentProc: AlignmentProcRecordPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x004C, 0xAAA3",
        a0 = in(reg) rp as usize as u32,
        a1 = in(reg) alignmentProc as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AlignWindow`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AlignWindow")] pub fn AlignWindow(wp: WindowPtr, front: Boolean, alignmentRect: *const Rect, alignmentProc: AlignmentProcRecordPtr);
}
/// `AlignWindow`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AlignWindow(wp: WindowPtr, front: Boolean, alignmentRect: *const Rect, alignmentProc: AlignmentProcRecordPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x000E, 0x004D, 0xAAA3",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg_data) front as u8,
        a2 = in(reg) alignmentRect as usize as u32,
        a3 = in(reg) alignmentProc as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DragAlignedWindow`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragAlignedWindow")] pub fn DragAlignedWindow(wp: WindowPtr, startPt: Point, boundsRect: *mut Rect, alignmentRect: *mut Rect, alignmentProc: AlignmentProcRecordPtr);
}
/// `DragAlignedWindow`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragAlignedWindow(wp: WindowPtr, startPt: Point, boundsRect: *mut Rect, alignmentRect: *mut Rect, alignmentProc: AlignmentProcRecordPtr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x203C, 0x0014, 0x004E, 0xAAA3",
        a0 = in(reg) wp as usize as u32,
        a1 = in(reg) startPt as u32,
        a2 = in(reg) boundsRect as usize as u32,
        a3 = in(reg) alignmentRect as usize as u32,
        a4 = in(reg) alignmentProc as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DragAlignedGrayRgn`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DragAlignedGrayRgn")] pub fn DragAlignedGrayRgn(theRgn: RgnHandle, startPt: Point, boundsRect: *mut Rect, slopRect: *mut Rect, axis: INTEGER, actionProc: ProcPtr, alignmentRect: *mut Rect, alignmentProc: AlignmentProcRecordPtr) -> i32;
}
/// `DragAlignedGrayRgn`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DragAlignedGrayRgn(theRgn: RgnHandle, startPt: Point, boundsRect: *mut Rect, slopRect: *mut Rect, axis: INTEGER, actionProc: ProcPtr, alignmentRect: *mut Rect, alignmentProc: AlignmentProcRecordPtr) -> i32 {
    let __a: [u32; 8] = [theRgn as usize as u32, startPt as u32, boundsRect as usize as u32, slopRect as usize as u32, axis as i32 as u32, ::core::mem::transmute::<ProcPtr, u32>(actionProc), alignmentRect as usize as u32, alignmentProc as usize as u32];
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.w (18,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        ".short 0x203C, 0x001E, 0x004F, 0xAAA3",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `SetCSequenceDataRateParams`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequenceDataRateParams(seqID: ImageSequence, params: DataRateParamsPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequenceDataRateParams")] fn SetCSequenceDataRateParams(seqID: ImageSequence, params: DataRateParamsPtr) -> u32; }
    let __r = SetCSequenceDataRateParams(seqID, params);
    __r as OSErr
}
/// `SetCSequenceDataRateParams`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCSequenceDataRateParams(seqID: ImageSequence, params: DataRateParamsPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0050, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) params as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetCSequenceFrameNumber`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequenceFrameNumber(seqID: ImageSequence, frameNumber: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequenceFrameNumber")] fn SetCSequenceFrameNumber(seqID: ImageSequence, frameNumber: i32) -> u32; }
    let __r = SetCSequenceFrameNumber(seqID, frameNumber);
    __r as OSErr
}
/// `SetCSequenceFrameNumber`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetCSequenceFrameNumber(seqID: ImageSequence, frameNumber: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0051, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) frameNumber as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewImageGWorld`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewImageGWorld(gworld: *mut GWorldPtr, idh: *mut *mut ImageDescription, flags: GWorldFlags) -> QDErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewImageGWorld")] fn NewImageGWorld(gworld: *mut GWorldPtr, idh: *mut *mut ImageDescription, flags: GWorldFlags) -> u32; }
    let __r = NewImageGWorld(gworld, idh, flags);
    __r as QDErr
}
/// `NewImageGWorld`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewImageGWorld(gworld: *mut GWorldPtr, idh: *mut *mut ImageDescription, flags: GWorldFlags) -> QDErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x000C, 0x0052, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gworld as usize as u32,
        a1 = in(reg) idh as usize as u32,
        a2 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as QDErr
}

/// `GetCSequenceDataRateParams`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCSequenceDataRateParams(seqID: ImageSequence, params: DataRateParamsPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCSequenceDataRateParams")] fn GetCSequenceDataRateParams(seqID: ImageSequence, params: DataRateParamsPtr) -> u32; }
    let __r = GetCSequenceDataRateParams(seqID, params);
    __r as OSErr
}
/// `GetCSequenceDataRateParams`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCSequenceDataRateParams(seqID: ImageSequence, params: DataRateParamsPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0053, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) params as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetCSequenceFrameNumber`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCSequenceFrameNumber(seqID: ImageSequence, frameNumber: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCSequenceFrameNumber")] fn GetCSequenceFrameNumber(seqID: ImageSequence, frameNumber: *mut i32) -> u32; }
    let __r = GetCSequenceFrameNumber(seqID, frameNumber);
    __r as OSErr
}
/// `GetCSequenceFrameNumber`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCSequenceFrameNumber(seqID: ImageSequence, frameNumber: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0054, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) seqID as u32,
        a1 = in(reg) frameNumber as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetBestDeviceRect`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetBestDeviceRect(gdh: *mut GDHandle, rp: *mut Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBestDeviceRect")] fn GetBestDeviceRect(gdh: *mut GDHandle, rp: *mut Rect) -> u32; }
    let __r = GetBestDeviceRect(gdh, rp);
    __r as OSErr
}
/// `GetBestDeviceRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetBestDeviceRect(gdh: *mut GDHandle, rp: *mut Rect) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x203C, 0x0008, 0x0055, 0xAAA3",
        "move.w (%sp)+, %d0",
        a0 = in(reg) gdh as usize as u32,
        a1 = in(reg) rp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMatrixType`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMatrixType(m: *mut MatrixRecord) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMatrixType")] fn GetMatrixType(m: *mut MatrixRecord) -> u32; }
    let __r = GetMatrixType(m);
    __r as INTEGER
}
/// `GetMatrixType`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMatrixType(m: *mut MatrixRecord) -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x7014, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) m as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CopyMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CopyMatrix")] pub fn CopyMatrix(m1: *mut MatrixRecord, m2: *mut MatrixRecord);
}
/// `CopyMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CopyMatrix(m1: *mut MatrixRecord, m2: *mut MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7020, 0xABC2",
        a0 = in(reg) m1 as usize as u32,
        a1 = in(reg) m2 as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `EqualMatrix`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EqualMatrix(m1: *const MatrixRecord, m2: *const MatrixRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EqualMatrix")] fn EqualMatrix(m1: *const MatrixRecord, m2: *const MatrixRecord) -> u32; }
    let __r = EqualMatrix(m1, m2);
    __r as Boolean
}
/// `EqualMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EqualMatrix(m1: *const MatrixRecord, m2: *const MatrixRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x7021, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) m1 as usize as u32,
        a1 = in(reg) m2 as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetIdentityMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIdentityMatrix")] pub fn SetIdentityMatrix(matrix: *mut MatrixRecord);
}
/// `SetIdentityMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIdentityMatrix(matrix: *mut MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x7015, 0xABC2",
        a0 = in(reg) matrix as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TranslateMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TranslateMatrix")] pub fn TranslateMatrix(m: *mut MatrixRecord, deltaH: Fixed, deltaV: Fixed);
}
/// `TranslateMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TranslateMatrix(m: *mut MatrixRecord, deltaH: Fixed, deltaV: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7019, 0xABC2",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) deltaH as u32,
        a2 = in(reg) deltaV as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RotateMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RotateMatrix")] pub fn RotateMatrix(m: *mut MatrixRecord, degrees: Fixed, aboutX: Fixed, aboutY: Fixed);
}
/// `RotateMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RotateMatrix(m: *mut MatrixRecord, degrees: Fixed, aboutX: Fixed, aboutY: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x7016, 0xABC2",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) degrees as u32,
        a2 = in(reg) aboutX as u32,
        a3 = in(reg) aboutY as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ScaleMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ScaleMatrix")] pub fn ScaleMatrix(m: *mut MatrixRecord, scaleX: Fixed, scaleY: Fixed, aboutX: Fixed, aboutY: Fixed);
}
/// `ScaleMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ScaleMatrix(m: *mut MatrixRecord, scaleX: Fixed, scaleY: Fixed, aboutX: Fixed, aboutY: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7017, 0xABC2",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) scaleX as u32,
        a2 = in(reg) scaleY as u32,
        a3 = in(reg) aboutX as u32,
        a4 = in(reg) aboutY as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SkewMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SkewMatrix")] pub fn SkewMatrix(m: *mut MatrixRecord, skewX: Fixed, skewY: Fixed, aboutX: Fixed, aboutY: Fixed);
}
/// `SkewMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SkewMatrix(m: *mut MatrixRecord, skewX: Fixed, skewY: Fixed, aboutX: Fixed, aboutY: Fixed) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7018, 0xABC2",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) skewX as u32,
        a2 = in(reg) skewY as u32,
        a3 = in(reg) aboutX as u32,
        a4 = in(reg) aboutY as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `TransformFixedPoints`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TransformFixedPoints(m: *mut MatrixRecord, fpt: *mut FixedPoint, count: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransformFixedPoints")] fn TransformFixedPoints(m: *mut MatrixRecord, fpt: *mut FixedPoint, count: i32) -> u32; }
    let __r = TransformFixedPoints(m, fpt, count);
    __r as OSErr
}
/// `TransformFixedPoints`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TransformFixedPoints(m: *mut MatrixRecord, fpt: *mut FixedPoint, count: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7022, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) fpt as usize as u32,
        a2 = in(reg) count as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `TransformPoints`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TransformPoints(mp: *mut MatrixRecord, pt1: *mut Point, count: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransformPoints")] fn TransformPoints(mp: *mut MatrixRecord, pt1: *mut Point, count: i32) -> u32; }
    let __r = TransformPoints(mp, pt1, count);
    __r as OSErr
}
/// `TransformPoints`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TransformPoints(mp: *mut MatrixRecord, pt1: *mut Point, count: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7023, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) mp as usize as u32,
        a1 = in(reg) pt1 as usize as u32,
        a2 = in(reg) count as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `TransformFixedRect`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TransformFixedRect(m: *mut MatrixRecord, fr: *mut FixedRect, fpp: *mut FixedPoint) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransformFixedRect")] fn TransformFixedRect(m: *mut MatrixRecord, fr: *mut FixedRect, fpp: *mut FixedPoint) -> u32; }
    let __r = TransformFixedRect(m, fr, fpp);
    __r as Boolean
}
/// `TransformFixedRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TransformFixedRect(m: *mut MatrixRecord, fr: *mut FixedRect, fpp: *mut FixedPoint) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7024, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) fr as usize as u32,
        a2 = in(reg) fpp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `TransformRect`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TransformRect(m: *mut MatrixRecord, r: *mut Rect, fpp: *mut FixedPoint) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TransformRect")] fn TransformRect(m: *mut MatrixRecord, r: *mut Rect, fpp: *mut FixedPoint) -> u32; }
    let __r = TransformRect(m, r, fpp);
    __r as Boolean
}
/// `TransformRect`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TransformRect(m: *mut MatrixRecord, r: *mut Rect, fpp: *mut FixedPoint) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7025, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) r as usize as u32,
        a2 = in(reg) fpp as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `InverseMatrix`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InverseMatrix(m: *mut MatrixRecord, im: *mut MatrixRecord) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InverseMatrix")] fn InverseMatrix(m: *mut MatrixRecord, im: *mut MatrixRecord) -> u32; }
    let __r = InverseMatrix(m, im);
    __r as Boolean
}
/// `InverseMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InverseMatrix(m: *mut MatrixRecord, im: *mut MatrixRecord) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701C, 0xABC2",
        "move.w (%sp)+, %d0",
        a0 = in(reg) m as usize as u32,
        a1 = in(reg) im as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ConcatMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ConcatMatrix")] pub fn ConcatMatrix(a: *mut MatrixRecord, b: *mut MatrixRecord);
}
/// `ConcatMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ConcatMatrix(a: *mut MatrixRecord, b: *mut MatrixRecord) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x701B, 0xABC2",
        a0 = in(reg) a as usize as u32,
        a1 = in(reg) b as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RectMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RectMatrix")] pub fn RectMatrix(matrix: *mut MatrixRecord, srcRect: *mut Rect, dstRect: *mut Rect);
}
/// `RectMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn RectMatrix(matrix: *mut MatrixRecord, srcRect: *mut Rect, dstRect: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701E, 0xABC2",
        a0 = in(reg) matrix as usize as u32,
        a1 = in(reg) srcRect as usize as u32,
        a2 = in(reg) dstRect as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MapMatrix`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MapMatrix")] pub fn MapMatrix(matrix: *mut MatrixRecord, fromRect: *mut Rect, toRect: *mut Rect);
}
/// `MapMatrix`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MapMatrix(matrix: *mut MatrixRecord, fromRect: *mut Rect, toRect: *mut Rect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x701D, 0xABC2",
        a0 = in(reg) matrix as usize as u32,
        a1 = in(reg) fromRect as usize as u32,
        a2 = in(reg) toRect as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetMoviesError`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMoviesError() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviesError")] fn GetMoviesError() -> u32; }
    let __r = GetMoviesError();
    __r as OSErr
}
/// `GetMoviesError`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviesError() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x303C, 0x0003, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClearMoviesStickyError`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClearMoviesStickyError")] pub fn ClearMoviesStickyError();
}
/// `ClearMoviesStickyError`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ClearMoviesStickyError() {
    ::core::arch::asm!(
        ".short 0x303C, 0x00DE, 0xAAAA",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetMoviesStickyError`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMoviesStickyError() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviesStickyError")] fn GetMoviesStickyError() -> u32; }
    let __r = GetMoviesStickyError();
    __r as OSErr
}
/// `GetMoviesStickyError`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviesStickyError() -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x303C, 0x0004, 0xAAAA",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMoviesErrorProc`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviesErrorProc")] pub fn SetMoviesErrorProc(errProc: ErrorProcPtr, refcon: i32);
}
/// `SetMoviesErrorProc`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviesErrorProc(errProc: ErrorProcPtr, refcon: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x00EF, 0xAAAA",
        a0 = in(reg) ::core::mem::transmute::<ErrorProcPtr, u32>(errProc),
        a1 = in(reg) refcon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `LoadMovieIntoRam`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LoadMovieIntoRam(theMovie: Movie, time: TimeValue, duration: TimeValue, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LoadMovieIntoRam")] fn LoadMovieIntoRam(theMovie: Movie, time: TimeValue, duration: TimeValue, flags: i32) -> u32; }
    let __r = LoadMovieIntoRam(theMovie, time, duration, flags);
    __r as OSErr
}
/// `LoadMovieIntoRam`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoadMovieIntoRam(theMovie: Movie, time: TimeValue, duration: TimeValue, flags: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0007, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) duration as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `LoadTrackIntoRam`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LoadTrackIntoRam(theTrack: Track, time: TimeValue, duration: TimeValue, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LoadTrackIntoRam")] fn LoadTrackIntoRam(theTrack: Track, time: TimeValue, duration: TimeValue, flags: i32) -> u32; }
    let __r = LoadTrackIntoRam(theTrack, time, duration, flags);
    __r as OSErr
}
/// `LoadTrackIntoRam`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoadTrackIntoRam(theTrack: Track, time: TimeValue, duration: TimeValue, flags: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x016E, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theTrack as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) duration as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `LoadMediaIntoRam`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LoadMediaIntoRam(theMedia: Media, time: TimeValue, duration: TimeValue, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LoadMediaIntoRam")] fn LoadMediaIntoRam(theMedia: Media, time: TimeValue, duration: TimeValue, flags: i32) -> u32; }
    let __r = LoadMediaIntoRam(theMedia, time, duration, flags);
    __r as OSErr
}
/// `LoadMediaIntoRam`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LoadMediaIntoRam(theMedia: Media, time: TimeValue, duration: TimeValue, flags: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0008, 0xAAAA",
        "move.w (%sp)+, %d0",
        a0 = in(reg) theMedia as usize as u32,
        a1 = in(reg) time as u32,
        a2 = in(reg) duration as u32,
        a3 = in(reg) flags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetMovieActive`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieActive(theMovie: Movie) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieActive")] fn GetMovieActive(theMovie: Movie) -> u32; }
    let __r = GetMovieActive(theMovie);
    __r as Boolean
}
/// `GetMovieActive`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieActive(theMovie: Movie) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x000A, 0xAAAA",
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
    /// `GoToEndOfMovie`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GoToEndOfMovie")] pub fn GoToEndOfMovie(theMovie: Movie);
}
/// `GoToEndOfMovie`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GoToEndOfMovie(theMovie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x000E, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetMoviePreviewMode`, from the SDK's `QuickTime`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMoviePreviewMode(theMovie: Movie) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePreviewMode")] fn GetMoviePreviewMode(theMovie: Movie) -> u32; }
    let __r = GetMoviePreviewMode(theMovie);
    __r as Boolean
}
/// `GetMoviePreviewMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMoviePreviewMode(theMovie: Movie) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x000F, 0xAAAA",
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
    /// `SetMoviePreviewMode`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePreviewMode")] pub fn SetMoviePreviewMode(theMovie: Movie, usePreview: Boolean);
}
/// `SetMoviePreviewMode`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetMoviePreviewMode(theMovie: Movie, usePreview: Boolean) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.b {a1}, -(%sp)",
        ".short 0x303C, 0x0010, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg_data) usePreview as u8,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowMoviePoster`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowMoviePoster")] pub fn ShowMoviePoster(theMovie: Movie);
}
/// `ShowMoviePoster`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ShowMoviePoster(theMovie: Movie) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0011, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PlayMoviePreview`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PlayMoviePreview")] pub fn PlayMoviePreview(theMovie: Movie, callOutProc: MoviePreviewCallOutProc, refcon: i32);
}
/// `PlayMoviePreview`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PlayMoviePreview(theMovie: Movie, callOutProc: MoviePreviewCallOutProc, refcon: i32) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x303C, 0x00F2, 0xAAAA",
        a0 = in(reg) theMovie as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<MoviePreviewCallOutProc, u32>(callOutProc),
        a2 = in(reg) refcon as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieTimeBase`, from the SDK's `QuickTime`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieTimeBase")] pub fn GetMovieTimeBase(theMovie: Movie) -> TimeBase;
}
/// `GetMovieTimeBase`, from the SDK's `QuickTime`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetMovieTimeBase(theMovie: Movie) -> TimeBase {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x303C, 0x0012, 0xAAAA",
        "move.l (%sp)+, %d0",
        a0 = in(reg) theMovie as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TimeBase
}
