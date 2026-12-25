/// `AddEmptyTrackToMovie`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddEmptyTrackToMovie(srcTrack: Track, dstMovie: Movie, dataRef: Handle, dataRefType: OSType, dstTrack: *mut Track) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddEmptyTrackToMovie")] fn AddEmptyTrackToMovie(srcTrack: Track, dstMovie: Movie, dataRef: Handle, dataRefType: OSType, dstTrack: *mut Track) -> u32; }
    let __r = AddEmptyTrackToMovie(srcTrack, dstMovie, dataRef, dataRefType, dstTrack);
    __r as OSErr
}

/// `AddImageDescriptionExtension`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddImageDescriptionExtension(desc: ImageDescriptionHandle, extension: Handle, idType: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddImageDescriptionExtension")] fn AddImageDescriptionExtension(desc: ImageDescriptionHandle, extension: Handle, idType: i32) -> u32; }
    let __r = AddImageDescriptionExtension(desc, extension, idType);
    __r as OSErr
}

/// `AddMediaSampleReferences`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMediaSampleReferences(theMedia: Media, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleRefs: SampleReferencePtr, sampleTime: *mut TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMediaSampleReferences")] fn AddMediaSampleReferences(theMedia: Media, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleRefs: SampleReferencePtr, sampleTime: *mut TimeValue) -> u32; }
    let __r = AddMediaSampleReferences(theMedia, sampleDescriptionH, numberOfSamples, sampleRefs, sampleTime);
    __r as OSErr
}

/// `AddSoundDescriptionExtension`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddSoundDescriptionExtension(desc: SoundDescriptionHandle, extension: Handle, idType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddSoundDescriptionExtension")] fn AddSoundDescriptionExtension(desc: SoundDescriptionHandle, extension: Handle, idType: OSType) -> u32; }
    let __r = AddSoundDescriptionExtension(desc, extension, idType);
    __r as OSErr
}

/// `AddTrackReference`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddTrackReference(theTrack: Track, refTrack: Track, refType: OSType, addedIndex: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddTrackReference")] fn AddTrackReference(theTrack: Track, refTrack: Track, refType: OSType, addedIndex: *mut i32) -> u32; }
    let __r = AddTrackReference(theTrack, refTrack, refType, addedIndex);
    __r as OSErr
}

/// `BeginFullScreen`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BeginFullScreen(restoreState: *mut Ptr, whichGD: GDHandle, desiredWidth: *mut INTEGER, desiredHeight: *mut INTEGER, newWindow: *mut WindowPtr, eraseColor: *mut RGBColor, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BeginFullScreen")] fn BeginFullScreen(restoreState: *mut Ptr, whichGD: GDHandle, desiredWidth: *mut INTEGER, desiredHeight: *mut INTEGER, newWindow: *mut WindowPtr, eraseColor: *mut RGBColor, flags: i32) -> u32; }
    let __r = BeginFullScreen(restoreState, whichGD, desiredWidth, desiredHeight, newWindow, eraseColor, flags);
    __r as OSErr
}

/// `CDSequenceChangedSourceData`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceChangedSourceData(sourceID: ImageSequenceDataSource) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceChangedSourceData")] fn CDSequenceChangedSourceData(sourceID: ImageSequenceDataSource) -> u32; }
    let __r = CDSequenceChangedSourceData(sourceID);
    __r as OSErr
}

/// `CDSequenceDisposeDataSource`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceDisposeDataSource(sourceID: ImageSequenceDataSource) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceDisposeDataSource")] fn CDSequenceDisposeDataSource(sourceID: ImageSequenceDataSource) -> u32; }
    let __r = CDSequenceDisposeDataSource(sourceID);
    __r as OSErr
}

/// `CDSequenceDisposeMemory`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceDisposeMemory(seqID: ImageSequence, data: Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceDisposeMemory")] fn CDSequenceDisposeMemory(seqID: ImageSequence, data: Ptr) -> u32; }
    let __r = CDSequenceDisposeMemory(seqID, data);
    __r as OSErr
}

/// `CDSequenceEquivalentImageDescription`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceEquivalentImageDescription(seqID: ImageSequence, newDesc: ImageDescriptionHandle, equivalent: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceEquivalentImageDescription")] fn CDSequenceEquivalentImageDescription(seqID: ImageSequence, newDesc: ImageDescriptionHandle, equivalent: *mut Boolean) -> u32; }
    let __r = CDSequenceEquivalentImageDescription(seqID, newDesc, equivalent);
    __r as OSErr
}

/// `CDSequenceFlush`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceFlush(seqID: ImageSequence) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceFlush")] fn CDSequenceFlush(seqID: ImageSequence) -> u32; }
    let __r = CDSequenceFlush(seqID);
    __r as OSErr
}

/// `CDSequenceInvalidate`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceInvalidate(seqID: ImageSequence, invalRgn: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceInvalidate")] fn CDSequenceInvalidate(seqID: ImageSequence, invalRgn: RgnHandle) -> u32; }
    let __r = CDSequenceInvalidate(seqID, invalRgn);
    __r as OSErr
}

/// `CDSequenceNewDataSource`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceNewDataSource(seqID: ImageSequence, sourceID: *mut ImageSequenceDataSource, sourceType: OSType, sourceInputNumber: i32, dataDescription: Handle, transferProc: *mut c_void, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceNewDataSource")] fn CDSequenceNewDataSource(seqID: ImageSequence, sourceID: *mut ImageSequenceDataSource, sourceType: OSType, sourceInputNumber: i32, dataDescription: Handle, transferProc: *mut c_void, refCon: *mut c_void) -> u32; }
    let __r = CDSequenceNewDataSource(seqID, sourceID, sourceType, sourceInputNumber, dataDescription, transferProc, refCon);
    __r as OSErr
}

/// `CDSequenceNewMemory`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceNewMemory(seqID: ImageSequence, data: *mut Ptr, dataSize: Size, dataUse: i32, memoryGoneProc: ICMMemoryDisposedUPP, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceNewMemory")] fn CDSequenceNewMemory(seqID: ImageSequence, data: *mut Ptr, dataSize: Size, dataUse: i32, memoryGoneProc: ICMMemoryDisposedUPP, refCon: *mut c_void) -> u32; }
    let __r = CDSequenceNewMemory(seqID, data, dataSize, dataUse, memoryGoneProc, refCon);
    __r as OSErr
}

/// `CDSequenceSetSourceData`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceSetSourceData(sourceID: ImageSequenceDataSource, data: *mut c_void, dataSize: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceSetSourceData")] fn CDSequenceSetSourceData(sourceID: ImageSequenceDataSource, data: *mut c_void, dataSize: i32) -> u32; }
    let __r = CDSequenceSetSourceData(sourceID, data, dataSize);
    __r as OSErr
}

/// `CDSequenceSetSourceDataQueue`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceSetSourceDataQueue(sourceID: ImageSequenceDataSource, dataQueue: QHdrPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceSetSourceDataQueue")] fn CDSequenceSetSourceDataQueue(sourceID: ImageSequenceDataSource, dataQueue: QHdrPtr) -> u32; }
    let __r = CDSequenceSetSourceDataQueue(sourceID, dataQueue);
    __r as OSErr
}

/// `CDSequenceSetTimeBase`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceSetTimeBase(seqID: ImageSequence, base: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceSetTimeBase")] fn CDSequenceSetTimeBase(seqID: ImageSequence, base: *mut c_void) -> u32; }
    let __r = CDSequenceSetTimeBase(seqID, base);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CheckQuickTimeRegistration`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CheckQuickTimeRegistration")] pub fn CheckQuickTimeRegistration(registrationKey: *mut c_void, flags: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ClockGetRate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ClockGetRate")] pub fn ClockGetRate(aClock: ComponentInstance, rate: *mut Fixed) -> ComponentResult;
}

/// `CreateShortcutMovieFile`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CreateShortcutMovieFile(fileSpec: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, targetDataRef: Handle, targetDataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CreateShortcutMovieFile")] fn CreateShortcutMovieFile(fileSpec: *const FSSpec, creator: OSType, scriptTag: ScriptCode, createMovieFileFlags: i32, targetDataRef: Handle, targetDataRefType: OSType) -> u32; }
    let __r = CreateShortcutMovieFile(fileSpec, creator, scriptTag, createMovieFileFlags, targetDataRef, targetDataRefType);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveAddAtomToVectorStream`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveAddAtomToVectorStream")] pub fn CurveAddAtomToVectorStream(effect: ComponentInstance, atomType: OSType, atomSize: Size, pAtomData: *mut c_void, vectorStream: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveAddPathAtomToVectorStream`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveAddPathAtomToVectorStream")] pub fn CurveAddPathAtomToVectorStream(effect: ComponentInstance, pathData: Handle, vectorStream: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveAddZeroAtomToVectorStream`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveAddZeroAtomToVectorStream")] pub fn CurveAddZeroAtomToVectorStream(effect: ComponentInstance, vectorStream: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveCountPointsInPath`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveCountPointsInPath")] pub fn CurveCountPointsInPath(effect: ComponentInstance, aPath: *mut gxPaths, contourIndex: u32, pCount: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveCreateVectorStream`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveCreateVectorStream")] pub fn CurveCreateVectorStream(effect: ComponentInstance, pStream: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveGetAtomDataFromVectorStream`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveGetAtomDataFromVectorStream")] pub fn CurveGetAtomDataFromVectorStream(effect: ComponentInstance, vectorStream: Handle, atomType: i32, dataSize: *mut i32, dataPtr: *mut Ptr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveGetLength`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveGetLength")] pub fn CurveGetLength(effect: ComponentInstance, target: *mut gxPaths, index: i32, wideLength: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveGetNearestPathPoint`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveGetNearestPathPoint")] pub fn CurveGetNearestPathPoint(effect: ComponentInstance, aPath: *mut gxPaths, thePoint: *mut FixedPoint, contourIndex: *mut u32, pointIndex: *mut u32, theDelta: *mut Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveGetPathPoint`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveGetPathPoint")] pub fn CurveGetPathPoint(effect: ComponentInstance, aPath: *mut gxPaths, contourIndex: u32, pointIndex: u32, thePoint: *mut gxPoint, ptIsOnPath: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveInsertPointIntoPath`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveInsertPointIntoPath")] pub fn CurveInsertPointIntoPath(effect: ComponentInstance, aPoint: *mut gxPoint, thePath: Handle, contourIndex: u32, pointIndex: u32, ptIsOnPath: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveLengthToPoint`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveLengthToPoint")] pub fn CurveLengthToPoint(effect: ComponentInstance, target: *mut gxPaths, index: i32, length: Fixed, location: *mut FixedPoint, tangent: *mut FixedPoint) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveNewPath`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveNewPath")] pub fn CurveNewPath(effect: ComponentInstance, pPath: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurvePathPointToLength`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurvePathPointToLength")] pub fn CurvePathPointToLength(ci: ComponentInstance, aPath: *mut gxPaths, startDist: Fixed, endDist: Fixed, thePoint: *mut FixedPoint, pLength: *mut Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CurveSetPathPoint`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurveSetPathPoint")] pub fn CurveSetPathPoint(effect: ComponentInstance, aPath: *mut gxPaths, contourIndex: u32, pointIndex: u32, thePoint: *mut gxPoint, ptIsOnPath: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecBeginInterruptSafe`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecBeginInterruptSafe")] pub fn DataCodecBeginInterruptSafe(dc: DataCodecComponent, maxSrcSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecCompress`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecCompress")] pub fn DataCodecCompress(dc: DataCodecComponent, srcData: *mut c_void, srcSize: UInt32, dstData: *mut c_void, dstBufferSize: UInt32, actualDstSize: *mut UInt32, decompressSlop: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecCompressPartial`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecCompressPartial")] pub fn DataCodecCompressPartial(dc: DataCodecComponent, next_in: *mut *mut c_void, avail_in: *mut u32, total_in: *mut u32, next_out: *mut *mut c_void, avail_out: *mut u32, total_out: *mut u32, tryToFinish: Boolean, didFinish: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecDecompress`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecDecompress")] pub fn DataCodecDecompress(dc: DataCodecComponent, srcData: *mut c_void, srcSize: UInt32, dstData: *mut c_void, dstBufferSize: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecDecompressPartial`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecDecompressPartial")] pub fn DataCodecDecompressPartial(dc: DataCodecComponent, next_in: *mut *mut c_void, avail_in: *mut u32, total_in: *mut u32, next_out: *mut *mut c_void, avail_out: *mut u32, total_out: *mut u32, didFinish: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecEndInterruptSafe`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecEndInterruptSafe")] pub fn DataCodecEndInterruptSafe(dc: DataCodecComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHAddMovie`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHAddMovie")] pub fn DataHAddMovie(dh: DataHandler, theMovie: Movie, id: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHCanUseDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHCanUseDataRef")] pub fn DataHCanUseDataRef(dh: DataHandler, dataRef: Handle, useFlags: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHCloseForRead`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHCloseForRead")] pub fn DataHCloseForRead(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHCloseForWrite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHCloseForWrite")] pub fn DataHCloseForWrite(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHCompareDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHCompareDataRef")] pub fn DataHCompareDataRef(dh: DataHandler, dataRef: Handle, equal: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHCreateFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHCreateFile")] pub fn DataHCreateFile(dh: DataHandler, creator: OSType, deleteExisting: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHDoesBuffer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHDoesBuffer")] pub fn DataHDoesBuffer(dh: DataHandler, buffersReads: *mut Boolean, buffersWrites: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHFinishData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHFinishData")] pub fn DataHFinishData(dh: DataHandler, placeToPutDataPtr: Ptr, cancel: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHFlushCache`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHFlushCache")] pub fn DataHFlushCache(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHFlushData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHFlushData")] pub fn DataHFlushData(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetCacheSizeLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetCacheSizeLimit")] pub fn DataHGetCacheSizeLimit(dh: DataHandler, cacheSizeLimit: *mut Size) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetData")] pub fn DataHGetData(dh: DataHandler, h: Handle, hOffset: i32, offset: i32, size: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataAvailability`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataAvailability")] pub fn DataHGetDataAvailability(dh: DataHandler, offset: i32, len: i32, missing_offset: *mut i32, missing_len: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataInBuffer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataInBuffer")] pub fn DataHGetDataInBuffer(dh: DataHandler, startOffset: i32, size: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataRef")] pub fn DataHGetDataRef(dh: DataHandler, dataRef: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataRefWithAnchor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataRefWithAnchor")] pub fn DataHGetDataRefWithAnchor(dh: DataHandler, anchorDataRef: Handle, dataRefType: OSType, dataRef: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDeviceIndex`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDeviceIndex")] pub fn DataHGetDeviceIndex(dh: DataHandler, deviceIndex: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFileName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFileName")] pub fn DataHGetFileName(dh: DataHandler, str: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFileSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFileSize")] pub fn DataHGetFileSize(dh: DataHandler, fileSize: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFreeSpace`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFreeSpace")] pub fn DataHGetFreeSpace(dh: DataHandler, freeSize: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetInfoFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetInfoFlags")] pub fn DataHGetInfoFlags(dh: DataHandler, flags: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetMIMEType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetMIMEType")] pub fn DataHGetMIMEType(dh: DataHandler, mimeType: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetMacOSFileType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetMacOSFileType")] pub fn DataHGetMacOSFileType(dh: DataHandler, fileType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetMovie`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetMovie")] pub fn DataHGetMovie(dh: DataHandler, theMovie: *mut Movie, id: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetPreferredBlockSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetPreferredBlockSize")] pub fn DataHGetPreferredBlockSize(dh: DataHandler, blockSize: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetScheduleAheadTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetScheduleAheadTime")] pub fn DataHGetScheduleAheadTime(dh: DataHandler, millisecs: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetVolumeList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetVolumeList")] pub fn DataHGetVolumeList(dh: DataHandler, volumeList: *mut DataHVolumeList) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHIsStreamingDataHandler`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHIsStreamingDataHandler")] pub fn DataHIsStreamingDataHandler(dh: DataHandler, yes: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHOpenForRead`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHOpenForRead")] pub fn DataHOpenForRead(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHOpenForWrite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHOpenForWrite")] pub fn DataHOpenForWrite(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHPlaybackHints`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHPlaybackHints")] pub fn DataHPlaybackHints(dh: DataHandler, flags: i32, minFileOffset: u32, maxFileOffset: u32, bytesPerSecond: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHPollRead`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHPollRead")] pub fn DataHPollRead(dh: DataHandler, dataPtr: *mut c_void, dataSizeSoFar: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHPreextend`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHPreextend")] pub fn DataHPreextend(dh: DataHandler, maxToAdd: u32, spaceAdded: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHPutData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHPutData")] pub fn DataHPutData(dh: DataHandler, h: Handle, hOffset: i32, offset: *mut i32, size: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHReadAsync`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHReadAsync")] pub fn DataHReadAsync(dh: DataHandler, dataPtr: *mut c_void, dataSize: UInt32, dataOffset: *const wide, completion: DataHCompletionUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHResolveDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHResolveDataRef")] pub fn DataHResolveDataRef(dh: DataHandler, theDataRef: Handle, wasChanged: *mut Boolean, userInterfaceAllowed: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHScheduleData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHScheduleData")] pub fn DataHScheduleData(dh: DataHandler, placeToPutDataPtr: Ptr, fileOffset: i32, dataSize: i32, refCon: i32, scheduleRec: DataHSchedulePtr, completionRtn: DataHCompletionUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetCacheSizeLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetCacheSizeLimit")] pub fn DataHSetCacheSizeLimit(dh: DataHandler, cacheSizeLimit: Size) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetDataRef")] pub fn DataHSetDataRef(dh: DataHandler, dataRef: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetDataRefWithAnchor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetDataRefWithAnchor")] pub fn DataHSetDataRefWithAnchor(dh: DataHandler, anchorDataRef: Handle, dataRefType: OSType, dataRef: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetFileSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetFileSize")] pub fn DataHSetFileSize(dh: DataHandler, fileSize: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetMacOSFileType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetMacOSFileType")] pub fn DataHSetMacOSFileType(dh: DataHandler, fileType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetTimeBase`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetTimeBase")] pub fn DataHSetTimeBase(dh: DataHandler, tb: TimeBase) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHTask`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHTask")] pub fn DataHTask(dh: DataHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHUpdateMovie`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHUpdateMovie")] pub fn DataHUpdateMovie(dh: DataHandler, theMovie: Movie, id: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHWrite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHWrite")] pub fn DataHWrite(dh: DataHandler, data: Ptr, offset: i32, size: i32, completion: DataHCompletionUPP, refCon: i32) -> ComponentResult;
}

/// `DecompressSequenceBeginS`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecompressSequenceBeginS(seqID: *mut ImageSequence, desc: ImageDescriptionHandle, data: Ptr, dataSize: i32, port: CGrafPtr, gdh: GDHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, flags: CodecFlags, accuracy: CodecQ, codec: DecompressorComponent) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecompressSequenceBeginS")] fn DecompressSequenceBeginS(seqID: *mut ImageSequence, desc: ImageDescriptionHandle, data: Ptr, dataSize: i32, port: CGrafPtr, gdh: GDHandle, srcRect: *const Rect, matrix: MatrixRecordPtr, mode: INTEGER, mask: RgnHandle, flags: CodecFlags, accuracy: CodecQ, codec: DecompressorComponent) -> u32; }
    let __r = DecompressSequenceBeginS(seqID, desc, data, dataSize, port, gdh, srcRect, matrix, mode, mask, flags, accuracy, codec);
    __r as OSErr
}

/// `DecompressSequenceFrameS`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DecompressSequenceFrameS(seqID: ImageSequence, data: Ptr, dataSize: i32, inFlags: CodecFlags, outFlags: *mut CodecFlags, asyncCompletionProc: ICMCompletionProcRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DecompressSequenceFrameS")] fn DecompressSequenceFrameS(seqID: ImageSequence, data: Ptr, dataSize: i32, inFlags: CodecFlags, outFlags: *mut CodecFlags, asyncCompletionProc: ICMCompletionProcRecordPtr) -> u32; }
    let __r = DecompressSequenceFrameS(seqID, data, dataSize, inFlags, outFlags, asyncCompletionProc);
    __r as OSErr
}

/// `DeleteTrackReference`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteTrackReference(theTrack: Track, refType: OSType, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteTrackReference")] fn DeleteTrackReference(theTrack: Track, refType: OSType, index: i32) -> u32; }
    let __r = DeleteTrackReference(theTrack, refType, index);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeAllSprites`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeAllSprites")] pub fn DisposeAllSprites(theSpriteWorld: SpriteWorld);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeSprite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeSprite")] pub fn DisposeSprite(theSprite: Sprite);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisposeSpriteWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisposeSpriteWorld")] pub fn DisposeSpriteWorld(theSpriteWorld: SpriteWorld);
}

/// `EndFullScreen`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EndFullScreen(fullState: Ptr, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndFullScreen")] fn EndFullScreen(fullState: Ptr, flags: i32) -> u32; }
    let __r = EndFullScreen(fullState, flags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaFrameLabelToMovieTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaFrameLabelToMovieTime")] pub fn FlashMediaFrameLabelToMovieTime(mh: MediaHandler, theLabel: Ptr, movieTime: *mut TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaFrameNumberToMovieTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaFrameNumberToMovieTime")] pub fn FlashMediaFrameNumberToMovieTime(mh: MediaHandler, flashFrameNumber: i32, movieTime: *mut TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaGetDisplayedFrameNumber`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaGetDisplayedFrameNumber")] pub fn FlashMediaGetDisplayedFrameNumber(mh: MediaHandler, flashFrameNumber: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaGetRefConBounds`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaGetRefConBounds")] pub fn FlashMediaGetRefConBounds(mh: MediaHandler, refCon: i32, left: *mut i32, top: *mut i32, right: *mut i32, bottom: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaGetRefConID`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaGetRefConID")] pub fn FlashMediaGetRefConID(mh: MediaHandler, refCon: i32, refConID: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaIDToRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaIDToRefCon")] pub fn FlashMediaIDToRefCon(mh: MediaHandler, refConID: i32, refCon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaSetPan`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaSetPan")] pub fn FlashMediaSetPan(mh: MediaHandler, xPercent: INTEGER, yPercent: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaSetZoom`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaSetZoom")] pub fn FlashMediaSetZoom(mh: MediaHandler, factor: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaSetZoomRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaSetZoomRect")] pub fn FlashMediaSetZoomRect(mh: MediaHandler, left: i32, top: i32, right: i32, bottom: i32) -> ComponentResult;
}

/// `GDGetScale`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GDGetScale(gdh: GDHandle, scale: *mut Fixed, flags: *mut INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GDGetScale")] fn GDGetScale(gdh: GDHandle, scale: *mut Fixed, flags: *mut INTEGER) -> u32; }
    let __r = GDGetScale(gdh, scale, flags);
    __r as OSErr
}

/// `GDHasScale`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GDHasScale(gdh: GDHandle, depth: INTEGER, scale: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GDHasScale")] fn GDHasScale(gdh: GDHandle, depth: INTEGER, scale: *mut Fixed) -> u32; }
    let __r = GDHasScale(gdh, depth, scale);
    __r as OSErr
}

/// `GDSetScale`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GDSetScale(gdh: GDHandle, scale: Fixed, flags: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GDSetScale")] fn GDSetScale(gdh: GDHandle, scale: Fixed, flags: INTEGER) -> u32; }
    let __r = GDSetScale(gdh, scale, flags);
    __r as OSErr
}

/// `GetCSequenceMaxCompressionSize`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCSequenceMaxCompressionSize(seqID: ImageSequence, src: PixMapHandle, size: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCSequenceMaxCompressionSize")] fn GetCSequenceMaxCompressionSize(seqID: ImageSequence, src: PixMapHandle, size: *mut i32) -> u32; }
    let __r = GetCSequenceMaxCompressionSize(seqID, src, size);
    __r as OSErr
}

/// `GetDSequenceMatrix`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDSequenceMatrix(seqID: ImageSequence, matrix: MatrixRecordPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDSequenceMatrix")] fn GetDSequenceMatrix(seqID: ImageSequence, matrix: MatrixRecordPtr) -> u32; }
    let __r = GetDSequenceMatrix(seqID, matrix);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDataHandler`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDataHandler")] pub fn GetDataHandler(dataRef: Handle, dataHandlerSubType: OSType, flags: i32) -> Component;
}

/// `GetGraphicsImporterForDataRef`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetGraphicsImporterForDataRef(dataRef: Handle, dataRefType: OSType, gi: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGraphicsImporterForDataRef")] fn GetGraphicsImporterForDataRef(dataRef: Handle, dataRefType: OSType, gi: *mut ComponentInstance) -> u32; }
    let __r = GetGraphicsImporterForDataRef(dataRef, dataRefType, gi);
    __r as OSErr
}

/// `GetGraphicsImporterForDataRefWithFlags`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetGraphicsImporterForDataRefWithFlags(dataRef: Handle, dataRefType: OSType, gi: *mut ComponentInstance, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGraphicsImporterForDataRefWithFlags")] fn GetGraphicsImporterForDataRefWithFlags(dataRef: Handle, dataRefType: OSType, gi: *mut ComponentInstance, flags: i32) -> u32; }
    let __r = GetGraphicsImporterForDataRefWithFlags(dataRef, dataRefType, gi, flags);
    __r as OSErr
}

/// `GetGraphicsImporterForFile`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetGraphicsImporterForFile(theFile: *const FSSpec, gi: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGraphicsImporterForFile")] fn GetGraphicsImporterForFile(theFile: *const FSSpec, gi: *mut ComponentInstance) -> u32; }
    let __r = GetGraphicsImporterForFile(theFile, gi);
    __r as OSErr
}

/// `GetGraphicsImporterForFileWithFlags`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetGraphicsImporterForFileWithFlags(theFile: *const FSSpec, gi: *mut ComponentInstance, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetGraphicsImporterForFileWithFlags")] fn GetGraphicsImporterForFileWithFlags(theFile: *const FSSpec, gi: *mut ComponentInstance, flags: i32) -> u32; }
    let __r = GetGraphicsImporterForFileWithFlags(theFile, gi, flags);
    __r as OSErr
}

/// `GetMaxLoadedTimeInMovie`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMaxLoadedTimeInMovie(theMovie: Movie, time: *mut TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMaxLoadedTimeInMovie")] fn GetMaxLoadedTimeInMovie(theMovie: Movie, time: *mut TimeValue) -> u32; }
    let __r = GetMaxLoadedTimeInMovie(theMovie, time);
    __r as OSErr
}

/// `GetMediaInputMap`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaInputMap(theMedia: Media, inputMap: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaInputMap")] fn GetMediaInputMap(theMedia: Media, inputMap: *mut QTAtomContainer) -> u32; }
    let __r = GetMediaInputMap(theMedia, inputMap);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaPlayHints`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaPlayHints")] pub fn GetMediaPlayHints(theMedia: Media, flags: *mut i32);
}

/// `GetMediaPreferredChunkSize`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaPreferredChunkSize(theMedia: Media, maxChunkSize: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaPreferredChunkSize")] fn GetMediaPreferredChunkSize(theMedia: Media, maxChunkSize: *mut i32) -> u32; }
    let __r = GetMediaPreferredChunkSize(theMedia, maxChunkSize);
    __r as OSErr
}

/// `GetMediaPropertyAtom`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaPropertyAtom(theMedia: Media, propertyAtom: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaPropertyAtom")] fn GetMediaPropertyAtom(theMedia: Media, propertyAtom: *mut QTAtomContainer) -> u32; }
    let __r = GetMediaPropertyAtom(theMedia, propertyAtom);
    __r as OSErr
}

/// `GetMediaSampleReferences`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaSampleReferences(theMedia: Media, time: TimeValue, sampleTime: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfEntries: i32, actualNumberofEntries: *mut i32, sampleRefs: SampleReferencePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSampleReferences")] fn GetMediaSampleReferences(theMedia: Media, time: TimeValue, sampleTime: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfEntries: i32, actualNumberofEntries: *mut i32, sampleRefs: SampleReferencePtr) -> u32; }
    let __r = GetMediaSampleReferences(theMedia, time, sampleTime, sampleDescriptionH, sampleDescriptionIndex, maxNumberOfEntries, actualNumberofEntries, sampleRefs);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMediaSyncSampleCount`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSyncSampleCount")] pub fn GetMediaSyncSampleCount(theMedia: Media) -> i32;
}

/// `GetMovieColorTable`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieColorTable(theMovie: Movie, ctab: *mut CTabHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieColorTable")] fn GetMovieColorTable(theMovie: Movie, ctab: *mut CTabHandle) -> u32; }
    let __r = GetMovieColorTable(theMovie, ctab);
    __r as OSErr
}

/// `GetMovieCoverProcs`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieCoverProcs(theMovie: Movie, uncoverProc: *mut MovieRgnCoverUPP, coverProc: *mut MovieRgnCoverUPP, refcon: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieCoverProcs")] fn GetMovieCoverProcs(theMovie: Movie, uncoverProc: *mut MovieRgnCoverUPP, coverProc: *mut MovieRgnCoverUPP, refcon: *mut i32) -> u32; }
    let __r = GetMovieCoverProcs(theMovie, uncoverProc, coverProc, refcon);
    __r as OSErr
}

/// `GetMovieDefaultDataRef`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieDefaultDataRef(theMovie: Movie, dataRef: *mut Handle, dataRefType: *mut OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieDefaultDataRef")] fn GetMovieDefaultDataRef(theMovie: Movie, dataRef: *mut Handle, dataRefType: *mut OSType) -> u32; }
    let __r = GetMovieDefaultDataRef(theMovie, dataRef, dataRefType);
    __r as OSErr
}

/// `GetMovieImporterForDataRef`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieImporterForDataRef(dataRefType: OSType, dataRef: Handle, flags: i32, importer: *mut Component) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieImporterForDataRef")] fn GetMovieImporterForDataRef(dataRefType: OSType, dataRef: Handle, flags: i32, importer: *mut Component) -> u32; }
    let __r = GetMovieImporterForDataRef(dataRefType, dataRef, flags, importer);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieIndTrackType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieIndTrackType")] pub fn GetMovieIndTrackType(theMovie: Movie, index: i32, trackType: OSType, flags: i32) -> Track;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieNaturalBoundsRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieNaturalBoundsRect")] pub fn GetMovieNaturalBoundsRect(theMovie: Movie, naturalBounds: *mut Rect);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieProgressProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieProgressProc")] pub fn GetMovieProgressProc(theMovie: Movie, p: *mut MovieProgressUPP, refcon: *mut i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNextTrackForCompositing`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextTrackForCompositing")] pub fn GetNextTrackForCompositing(theMovie: Movie, theTrack: Track) -> Track;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetNextTrackReferenceType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextTrackReferenceType")] pub fn GetNextTrackReferenceType(theTrack: Track, refType: OSType) -> OSType;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetPrevTrackForCompositing`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPrevTrackForCompositing")] pub fn GetPrevTrackForCompositing(theMovie: Movie, theTrack: Track) -> Track;
}

/// `GetSoundDescriptionExtension`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSoundDescriptionExtension(desc: SoundDescriptionHandle, extension: *mut Handle, idType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSoundDescriptionExtension")] fn GetSoundDescriptionExtension(desc: SoundDescriptionHandle, extension: *mut Handle, idType: OSType) -> u32; }
    let __r = GetSoundDescriptionExtension(desc, extension, idType);
    __r as OSErr
}

/// `GetSpriteProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSpriteProperty(theSprite: Sprite, propertyType: i32, propertyValue: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSpriteProperty")] fn GetSpriteProperty(theSprite: Sprite, propertyType: i32, propertyValue: *mut c_void) -> u32; }
    let __r = GetSpriteProperty(theSprite, propertyType, propertyValue);
    __r as OSErr
}

/// `GetTrackDisplayMatrix`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTrackDisplayMatrix(theTrack: Track, matrix: *mut MatrixRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackDisplayMatrix")] fn GetTrackDisplayMatrix(theTrack: Track, matrix: *mut MatrixRecord) -> u32; }
    let __r = GetTrackDisplayMatrix(theTrack, matrix);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackLoadSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackLoadSettings")] pub fn GetTrackLoadSettings(theTrack: Track, preloadTime: *mut TimeValue, preloadDuration: *mut TimeValue, preloadFlags: *mut i32, defaultHints: *mut i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackReference")] pub fn GetTrackReference(theTrack: Track, refType: OSType, index: i32) -> Track;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTrackReferenceCount`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackReferenceCount")] pub fn GetTrackReferenceCount(theTrack: Track, refType: OSType) -> i32;
}

/// `GetTrackSoundLocalizationSettings`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetTrackSoundLocalizationSettings(theTrack: Track, settings: *mut Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTrackSoundLocalizationSettings")] fn GetTrackSoundLocalizationSettings(theTrack: Track, settings: *mut Handle) -> u32; }
    let __r = GetTrackSoundLocalizationSettings(theTrack, settings);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportCanTranscode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportCanTranscode")] pub fn GraphicsExportCanTranscode(ci: GraphicsExportComponent, canTranscode: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportCanUseCompressor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportCanUseCompressor")] pub fn GraphicsExportCanUseCompressor(ci: GraphicsExportComponent, canUseCompressor: *mut Boolean, qtAtomContainerPtr: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportDoExport`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportDoExport")] pub fn GraphicsExportDoExport(ci: GraphicsExportComponent, actualSizeWritten: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportDoStandaloneExport`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportDoStandaloneExport")] pub fn GraphicsExportDoStandaloneExport(ci: GraphicsExportComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportDoTranscode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportDoTranscode")] pub fn GraphicsExportDoTranscode(ci: GraphicsExportComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportDoUseCompressor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportDoUseCompressor")] pub fn GraphicsExportDoUseCompressor(ci: GraphicsExportComponent, qtAtomContainer: *mut c_void, outDesc: *mut ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportDrawInputImage`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportDrawInputImage")] pub fn GraphicsExportDrawInputImage(ci: GraphicsExportComponent, gw: CGrafPtr, gd: GDHandle, srcRect: *const Rect, dstRect: *const Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetColorSyncProfile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetColorSyncProfile")] pub fn GraphicsExportGetColorSyncProfile(ci: GraphicsExportComponent, colorSyncProfile: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetCompressionMethod`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetCompressionMethod")] pub fn GraphicsExportGetCompressionMethod(ci: GraphicsExportComponent, compressionMethod: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetCompressionQuality`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetCompressionQuality")] pub fn GraphicsExportGetCompressionQuality(ci: GraphicsExportComponent, spatialQuality: *mut CodecQ) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetDefaultFileNameExtension`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetDefaultFileNameExtension")] pub fn GraphicsExportGetDefaultFileNameExtension(ci: GraphicsExportComponent, fileNameExtension: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetDefaultFileTypeAndCreator`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetDefaultFileTypeAndCreator")] pub fn GraphicsExportGetDefaultFileTypeAndCreator(ci: GraphicsExportComponent, fileType: *mut OSType, fileCreator: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetDepth`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetDepth")] pub fn GraphicsExportGetDepth(ci: GraphicsExportComponent, depth: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetDontRecompress`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetDontRecompress")] pub fn GraphicsExportGetDontRecompress(ci: GraphicsExportComponent, dontRecompress: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputDataReference")] pub fn GraphicsExportGetInputDataReference(ci: GraphicsExportComponent, dataRef: *mut Handle, dataRefType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputDataSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputDataSize")] pub fn GraphicsExportGetInputDataSize(ci: GraphicsExportComponent, size: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputFile")] pub fn GraphicsExportGetInputFile(ci: GraphicsExportComponent, theFile: *mut FSSpec) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputGWorld")] pub fn GraphicsExportGetInputGWorld(ci: GraphicsExportComponent, gworld: *mut GWorldPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputGraphicsImporter`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputGraphicsImporter")] pub fn GraphicsExportGetInputGraphicsImporter(ci: GraphicsExportComponent, grip: *mut GraphicsImportComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputHandle")] pub fn GraphicsExportGetInputHandle(ci: GraphicsExportComponent, h: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputImageDepth`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputImageDepth")] pub fn GraphicsExportGetInputImageDepth(ci: GraphicsExportComponent, inputDepth: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputImageDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputImageDescription")] pub fn GraphicsExportGetInputImageDescription(ci: GraphicsExportComponent, desc: *mut ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputImageDimensions`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputImageDimensions")] pub fn GraphicsExportGetInputImageDimensions(ci: GraphicsExportComponent, dimensions: *mut Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputOffsetAndLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputOffsetAndLimit")] pub fn GraphicsExportGetInputOffsetAndLimit(ci: GraphicsExportComponent, offset: *mut u32, limit: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputPicture`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputPicture")] pub fn GraphicsExportGetInputPicture(ci: GraphicsExportComponent, picture: *mut PicHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputPixmap`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputPixmap")] pub fn GraphicsExportGetInputPixmap(ci: GraphicsExportComponent, pixmap: *mut PixMapHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInputPtr`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInputPtr")] pub fn GraphicsExportGetInputPtr(ci: GraphicsExportComponent, p: *mut Ptr, size: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetInterlaceStyle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetInterlaceStyle")] pub fn GraphicsExportGetInterlaceStyle(ci: GraphicsExportComponent, interlaceStyle: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetMIMETypeList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetMIMETypeList")] pub fn GraphicsExportGetMIMETypeList(ci: GraphicsExportComponent, qtAtomContainerPtr: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetMetaData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetMetaData")] pub fn GraphicsExportGetMetaData(ci: GraphicsExportComponent, userData: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetOutputDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetOutputDataReference")] pub fn GraphicsExportGetOutputDataReference(ci: GraphicsExportComponent, dataRef: *mut Handle, dataRefType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetOutputFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetOutputFile")] pub fn GraphicsExportGetOutputFile(ci: GraphicsExportComponent, theFile: *mut FSSpec) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetOutputFileTypeAndCreator`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetOutputFileTypeAndCreator")] pub fn GraphicsExportGetOutputFileTypeAndCreator(ci: GraphicsExportComponent, fileType: *mut OSType, fileCreator: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetOutputHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetOutputHandle")] pub fn GraphicsExportGetOutputHandle(ci: GraphicsExportComponent, h: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetOutputMark`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetOutputMark")] pub fn GraphicsExportGetOutputMark(ci: GraphicsExportComponent, mark: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetOutputOffsetAndMaxSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetOutputOffsetAndMaxSize")] pub fn GraphicsExportGetOutputOffsetAndMaxSize(ci: GraphicsExportComponent, offset: *mut u32, maxSize: *mut u32, truncateFile: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetProgressProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetProgressProc")] pub fn GraphicsExportGetProgressProc(ci: GraphicsExportComponent, progressProc: ICMProgressProcRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetResolution`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetResolution")] pub fn GraphicsExportGetResolution(ci: GraphicsExportComponent, horizontalResolution: *mut Fixed, verticalResolution: *mut Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetSettingsAsAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetSettingsAsAtomContainer")] pub fn GraphicsExportGetSettingsAsAtomContainer(ci: GraphicsExportComponent, qtAtomContainerPtr: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetSettingsAsText`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetSettingsAsText")] pub fn GraphicsExportGetSettingsAsText(ci: GraphicsExportComponent, theText: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportGetTargetDataSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportGetTargetDataSize")] pub fn GraphicsExportGetTargetDataSize(ci: GraphicsExportComponent, targetDataSize: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportMayExporterReadInputData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportMayExporterReadInputData")] pub fn GraphicsExportMayExporterReadInputData(ci: GraphicsExportComponent, mayReadInputData: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportReadInputData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportReadInputData")] pub fn GraphicsExportReadInputData(ci: GraphicsExportComponent, dataPtr: *mut c_void, dataOffset: u32, dataSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportReadOutputData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportReadOutputData")] pub fn GraphicsExportReadOutputData(ci: GraphicsExportComponent, dataPtr: *mut c_void, dataOffset: u32, dataSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportRequestSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportRequestSettings")] pub fn GraphicsExportRequestSettings(ci: GraphicsExportComponent, filterProc: ModalFilterYDUPP, yourDataProc: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetColorSyncProfile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetColorSyncProfile")] pub fn GraphicsExportSetColorSyncProfile(ci: GraphicsExportComponent, colorSyncProfile: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetCompressionMethod`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetCompressionMethod")] pub fn GraphicsExportSetCompressionMethod(ci: GraphicsExportComponent, compressionMethod: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetDepth`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetDepth")] pub fn GraphicsExportSetDepth(ci: GraphicsExportComponent, depth: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetDontRecompress`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetDontRecompress")] pub fn GraphicsExportSetDontRecompress(ci: GraphicsExportComponent, dontRecompress: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputDataReference")] pub fn GraphicsExportSetInputDataReference(ci: GraphicsExportComponent, dataRef: Handle, dataRefType: OSType, desc: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputFile")] pub fn GraphicsExportSetInputFile(ci: GraphicsExportComponent, theFile: *const FSSpec, desc: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputGWorld")] pub fn GraphicsExportSetInputGWorld(ci: GraphicsExportComponent, gworld: GWorldPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputGraphicsImporter`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputGraphicsImporter")] pub fn GraphicsExportSetInputGraphicsImporter(ci: GraphicsExportComponent, grip: GraphicsImportComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputHandle")] pub fn GraphicsExportSetInputHandle(ci: GraphicsExportComponent, h: Handle, desc: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputOffsetAndLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputOffsetAndLimit")] pub fn GraphicsExportSetInputOffsetAndLimit(ci: GraphicsExportComponent, offset: u32, limit: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputPicture`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputPicture")] pub fn GraphicsExportSetInputPicture(ci: GraphicsExportComponent, picture: PicHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputPixmap`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputPixmap")] pub fn GraphicsExportSetInputPixmap(ci: GraphicsExportComponent, pixmap: PixMapHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInputPtr`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInputPtr")] pub fn GraphicsExportSetInputPtr(ci: GraphicsExportComponent, p: Ptr, size: u32, desc: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetInterlaceStyle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetInterlaceStyle")] pub fn GraphicsExportSetInterlaceStyle(ci: GraphicsExportComponent, interlaceStyle: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetMetaData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetMetaData")] pub fn GraphicsExportSetMetaData(ci: GraphicsExportComponent, userData: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetOutputDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetOutputDataReference")] pub fn GraphicsExportSetOutputDataReference(ci: GraphicsExportComponent, dataRef: Handle, dataRefType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetOutputFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetOutputFile")] pub fn GraphicsExportSetOutputFile(ci: GraphicsExportComponent, theFile: *const FSSpec) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetOutputFileTypeAndCreator`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetOutputFileTypeAndCreator")] pub fn GraphicsExportSetOutputFileTypeAndCreator(ci: GraphicsExportComponent, fileType: OSType, fileCreator: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetOutputHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetOutputHandle")] pub fn GraphicsExportSetOutputHandle(ci: GraphicsExportComponent, h: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetOutputMark`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetOutputMark")] pub fn GraphicsExportSetOutputMark(ci: GraphicsExportComponent, mark: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetOutputOffsetAndMaxSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetOutputOffsetAndMaxSize")] pub fn GraphicsExportSetOutputOffsetAndMaxSize(ci: GraphicsExportComponent, offset: u32, maxSize: u32, truncateFile: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetProgressProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetProgressProc")] pub fn GraphicsExportSetProgressProc(ci: GraphicsExportComponent, progressProc: ICMProgressProcRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetResolution`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetResolution")] pub fn GraphicsExportSetResolution(ci: GraphicsExportComponent, horizontalResolution: Fixed, verticalResolution: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetSettingsFromAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetSettingsFromAtomContainer")] pub fn GraphicsExportSetSettingsFromAtomContainer(ci: GraphicsExportComponent, qtAtomContainer: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetTargetDataSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetTargetDataSize")] pub fn GraphicsExportSetTargetDataSize(ci: GraphicsExportComponent, targetDataSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportWriteOutputData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportWriteOutputData")] pub fn GraphicsExportWriteOutputData(ci: GraphicsExportComponent, dataPtr: *mut c_void, dataSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportDoExportImageFileDialog`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportDoExportImageFileDialog")] pub fn GraphicsImportDoExportImageFileDialog(ci: GraphicsImportComponent, inDefaultSpec: *const FSSpec, prompt: StringPtr, filterProc: ModalFilterYDUPP, outExportedType: *mut OSType, outExportedSpec: *mut FSSpec, outScriptTag: *mut ScriptCode) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportDoesDrawAllPixels`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportDoesDrawAllPixels")] pub fn GraphicsImportDoesDrawAllPixels(ci: GraphicsImportComponent, drawsAllPixels: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportDraw`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportDraw")] pub fn GraphicsImportDraw(ci: GraphicsImportComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportExportImageFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportExportImageFile")] pub fn GraphicsImportExportImageFile(ci: GraphicsImportComponent, fileType: OSType, fileCreator: OSType, fss: *const FSSpec, scriptTag: ScriptCode) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetAliasedDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetAliasedDataReference")] pub fn GraphicsImportGetAliasedDataReference(ci: GraphicsImportComponent, dataRef: *mut Handle, dataRefType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetAsPicture`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetAsPicture")] pub fn GraphicsImportGetAsPicture(ci: GraphicsImportComponent, picture: *mut PicHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetBoundsRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetBoundsRect")] pub fn GraphicsImportGetBoundsRect(ci: GraphicsImportComponent, bounds: *mut Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetClip`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetClip")] pub fn GraphicsImportGetClip(ci: GraphicsImportComponent, clipRgn: *mut RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetColorSyncProfile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetColorSyncProfile")] pub fn GraphicsImportGetColorSyncProfile(ci: GraphicsImportComponent, profile: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataFile")] pub fn GraphicsImportGetDataFile(ci: GraphicsImportComponent, theFile: *mut FSSpec) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataHandle")] pub fn GraphicsImportGetDataHandle(ci: GraphicsImportComponent, h: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataOffsetAndSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataOffsetAndSize")] pub fn GraphicsImportGetDataOffsetAndSize(ci: GraphicsImportComponent, offset: *mut u32, size: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataOffsetAndSize64`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataOffsetAndSize64")] pub fn GraphicsImportGetDataOffsetAndSize64(ci: GraphicsImportComponent, offset: *mut wide, size: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataReference")] pub fn GraphicsImportGetDataReference(ci: GraphicsImportComponent, dataRef: *mut Handle, dataRefType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataReferenceOffsetAndLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataReferenceOffsetAndLimit")] pub fn GraphicsImportGetDataReferenceOffsetAndLimit(ci: GraphicsImportComponent, offset: *mut u32, limit: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDataReferenceOffsetAndLimit64`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDataReferenceOffsetAndLimit64")] pub fn GraphicsImportGetDataReferenceOffsetAndLimit64(ci: GraphicsImportComponent, offset: *mut wide, limit: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDefaultClip`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDefaultClip")] pub fn GraphicsImportGetDefaultClip(ci: GraphicsImportComponent, defaultRgn: *mut RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDefaultGraphicsMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDefaultGraphicsMode")] pub fn GraphicsImportGetDefaultGraphicsMode(ci: GraphicsImportComponent, defaultGraphicsMode: *mut i32, defaultOpColor: *mut RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDefaultMatrix`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDefaultMatrix")] pub fn GraphicsImportGetDefaultMatrix(ci: GraphicsImportComponent, defaultMatrix: *mut MatrixRecord) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDefaultSourceRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDefaultSourceRect")] pub fn GraphicsImportGetDefaultSourceRect(ci: GraphicsImportComponent, defaultSourceRect: *mut Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetDestRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetDestRect")] pub fn GraphicsImportGetDestRect(ci: GraphicsImportComponent, destRect: *mut Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetExportImageTypeList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetExportImageTypeList")] pub fn GraphicsImportGetExportImageTypeList(ci: GraphicsImportComponent, arg1: *mut QTAtomContainerPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetExportSettingsAsAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetExportSettingsAsAtomContainer")] pub fn GraphicsImportGetExportSettingsAsAtomContainer(ci: GraphicsImportComponent, arg1: *mut QTAtomContainerPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetFlags")] pub fn GraphicsImportGetFlags(ci: GraphicsImportComponent, flags: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetGWorld")] pub fn GraphicsImportGetGWorld(ci: GraphicsImportComponent, port: *mut CGrafPtr, gd: *mut GDHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetGraphicsMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetGraphicsMode")] pub fn GraphicsImportGetGraphicsMode(ci: GraphicsImportComponent, graphicsMode: *mut i32, opColor: *mut RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetImageCount`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetImageCount")] pub fn GraphicsImportGetImageCount(ci: GraphicsImportComponent, imageCount: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetImageDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetImageDescription")] pub fn GraphicsImportGetImageDescription(ci: GraphicsImportComponent, desc: *mut ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetImageIndex`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetImageIndex")] pub fn GraphicsImportGetImageIndex(ci: GraphicsImportComponent, imageIndex: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetMIMETypeList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetMIMETypeList")] pub fn GraphicsImportGetMIMETypeList(ci: GraphicsImportComponent, arg1: *mut QTAtomContainerPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetMatrix`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetMatrix")] pub fn GraphicsImportGetMatrix(ci: GraphicsImportComponent, matrix: *mut MatrixRecord) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetMetaData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetMetaData")] pub fn GraphicsImportGetMetaData(ci: GraphicsImportComponent, userData: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetNaturalBounds`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetNaturalBounds")] pub fn GraphicsImportGetNaturalBounds(ci: GraphicsImportComponent, naturalBounds: *mut Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetProgressProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetProgressProc")] pub fn GraphicsImportGetProgressProc(ci: GraphicsImportComponent, progressProc: ICMProgressProcRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetQuality`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetQuality")] pub fn GraphicsImportGetQuality(ci: GraphicsImportComponent, quality: *mut CodecQ) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportGetSourceRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportGetSourceRect")] pub fn GraphicsImportGetSourceRect(ci: GraphicsImportComponent, sourceRect: *mut Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportReadData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportReadData")] pub fn GraphicsImportReadData(ci: GraphicsImportComponent, dataPtr: *mut c_void, dataOffset: u32, dataSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportReadData64`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportReadData64")] pub fn GraphicsImportReadData64(ci: GraphicsImportComponent, dataPtr: *mut c_void, dataOffset: *const wide, dataSize: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSaveAsPicture`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSaveAsPicture")] pub fn GraphicsImportSaveAsPicture(ci: GraphicsImportComponent, fss: *const FSSpec, scriptTag: ScriptCode) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSaveAsQuickTimeImageFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSaveAsQuickTimeImageFile")] pub fn GraphicsImportSaveAsQuickTimeImageFile(ci: GraphicsImportComponent, fss: *const FSSpec, scriptTag: ScriptCode) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetBoundsRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetBoundsRect")] pub fn GraphicsImportSetBoundsRect(ci: GraphicsImportComponent, bounds: *const Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetClip`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetClip")] pub fn GraphicsImportSetClip(ci: GraphicsImportComponent, clipRgn: RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetDataFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetDataFile")] pub fn GraphicsImportSetDataFile(ci: GraphicsImportComponent, theFile: *const FSSpec) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetDataHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetDataHandle")] pub fn GraphicsImportSetDataHandle(ci: GraphicsImportComponent, h: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetDataReference")] pub fn GraphicsImportSetDataReference(ci: GraphicsImportComponent, dataRef: Handle, dataRefType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetDataReferenceOffsetAndLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetDataReferenceOffsetAndLimit")] pub fn GraphicsImportSetDataReferenceOffsetAndLimit(ci: GraphicsImportComponent, offset: u32, limit: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetDataReferenceOffsetAndLimit64`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetDataReferenceOffsetAndLimit64")] pub fn GraphicsImportSetDataReferenceOffsetAndLimit64(ci: GraphicsImportComponent, offset: *const wide, limit: *const wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetDestRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetDestRect")] pub fn GraphicsImportSetDestRect(ci: GraphicsImportComponent, destRect: *const Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetExportSettingsFromAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetExportSettingsFromAtomContainer")] pub fn GraphicsImportSetExportSettingsFromAtomContainer(ci: GraphicsImportComponent, arg1: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetFlags")] pub fn GraphicsImportSetFlags(ci: GraphicsImportComponent, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetGWorld")] pub fn GraphicsImportSetGWorld(ci: GraphicsImportComponent, port: CGrafPtr, gd: GDHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetGraphicsMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetGraphicsMode")] pub fn GraphicsImportSetGraphicsMode(ci: GraphicsImportComponent, graphicsMode: i32, opColor: *const RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetImageIndex`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetImageIndex")] pub fn GraphicsImportSetImageIndex(ci: GraphicsImportComponent, imageIndex: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetMatrix`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetMatrix")] pub fn GraphicsImportSetMatrix(ci: GraphicsImportComponent, matrix: *const MatrixRecord) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetProgressProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetProgressProc")] pub fn GraphicsImportSetProgressProc(ci: GraphicsImportComponent, progressProc: ICMProgressProcRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetQuality`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetQuality")] pub fn GraphicsImportSetQuality(ci: GraphicsImportComponent, quality: CodecQ) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportSetSourceRect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportSetSourceRect")] pub fn GraphicsImportSetSourceRect(ci: GraphicsImportComponent, sourceRect: *const Rect) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImportValidate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImportValidate")] pub fn GraphicsImportValidate(ci: GraphicsImportComponent, valid: *mut Boolean) -> ComponentResult;
}

/// `HitTestDSequenceData`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HitTestDSequenceData(seqID: ImageSequence, data: *mut c_void, dataSize: Size, where_: Point, hit: *mut i32, hitFlags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HitTestDSequenceData")] fn HitTestDSequenceData(seqID: ImageSequence, data: *mut c_void, dataSize: Size, where_: Point, hit: *mut i32, hitFlags: i32) -> u32; }
    let __r = HitTestDSequenceData(seqID, data, dataSize, where_, hit, hitFlags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ICMDecompressComplete`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMDecompressComplete")] pub fn ICMDecompressComplete(seqID: ImageSequence, err: OSErr, flag: INTEGER, completionRtn: ICMCompletionProcRecordPtr);
}

/// `ICMGetPixelFormatInfo`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMGetPixelFormatInfo(PixelFormat: OSType, theInfo: ICMPixelFormatInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMGetPixelFormatInfo")] fn ICMGetPixelFormatInfo(PixelFormat: OSType, theInfo: ICMPixelFormatInfoPtr) -> u32; }
    let __r = ICMGetPixelFormatInfo(PixelFormat, theInfo);
    __r as OSErr
}

/// `ICMSequenceLockBits`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMSequenceLockBits(seqID: ImageSequence, dst: PixMapPtr, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMSequenceLockBits")] fn ICMSequenceLockBits(seqID: ImageSequence, dst: PixMapPtr, flags: i32) -> u32; }
    let __r = ICMSequenceLockBits(seqID, dst, flags);
    __r as OSErr
}

/// `ICMSequenceUnlockBits`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMSequenceUnlockBits(seqID: ImageSequence, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMSequenceUnlockBits")] fn ICMSequenceUnlockBits(seqID: ImageSequence, flags: i32) -> u32; }
    let __r = ICMSequenceUnlockBits(seqID, flags);
    __r as OSErr
}

/// `ICMSetPixelFormatInfo`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMSetPixelFormatInfo(PixelFormat: OSType, theInfo: ICMPixelFormatInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMSetPixelFormatInfo")] fn ICMSetPixelFormatInfo(PixelFormat: OSType, theInfo: ICMPixelFormatInfoPtr) -> u32; }
    let __r = ICMSetPixelFormatInfo(PixelFormat, theInfo);
    __r as OSErr
}

/// `ICMShieldSequenceCursor`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMShieldSequenceCursor(seqID: ImageSequence) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMShieldSequenceCursor")] fn ICMShieldSequenceCursor(seqID: ImageSequence) -> u32; }
    let __r = ICMShieldSequenceCursor(seqID);
    __r as OSErr
}

/// `ITextAddString`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ITextAddString(container: QTAtomContainer, parentAtom: QTAtom, theRegionCode: RegionCode, theString: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ITextAddString")] fn ITextAddString(container: QTAtomContainer, parentAtom: QTAtom, theRegionCode: RegionCode, theString: ConstStr255Param) -> u32; }
    let __r = ITextAddString(container, parentAtom, theRegionCode, theString);
    __r as OSErr
}

/// `ITextGetString`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ITextGetString(container: QTAtomContainer, parentAtom: QTAtom, requestedRegion: RegionCode, foundRegion: *mut RegionCode, theString: StringPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ITextGetString")] fn ITextGetString(container: QTAtomContainer, parentAtom: QTAtom, requestedRegion: RegionCode, foundRegion: *mut RegionCode, theString: StringPtr) -> u32; }
    let __r = ITextGetString(container, parentAtom, requestedRegion, foundRegion, theString);
    __r as OSErr
}

/// `ITextRemoveString`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ITextRemoveString(container: QTAtomContainer, parentAtom: QTAtom, theRegionCode: RegionCode, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ITextRemoveString")] fn ITextRemoveString(container: QTAtomContainer, parentAtom: QTAtom, theRegionCode: RegionCode, flags: i32) -> u32; }
    let __r = ITextRemoveString(container, parentAtom, theRegionCode, flags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecCancelTrigger`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecCancelTrigger")] pub fn ImageCodecCancelTrigger(ci: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecCreateStandardParameterDialog`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecCreateStandardParameterDialog")] pub fn ImageCodecCreateStandardParameterDialog(ci: ComponentInstance, parameterDescription: QTAtomContainer, parameters: QTAtomContainer, dialogOptions: QTParameterDialogOptions, existingDialog: DialogPtr, existingUserItem: INTEGER, createdDialog: *mut QTParameterDialog) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecDismissStandardParameterDialog`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecDismissStandardParameterDialog")] pub fn ImageCodecDismissStandardParameterDialog(ci: ComponentInstance, createdDialog: QTParameterDialog) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecDisposeImageGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecDisposeImageGWorld")] pub fn ImageCodecDisposeImageGWorld(ci: ComponentInstance, theGW: GWorldPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecDisposeMemory`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecDisposeMemory")] pub fn ImageCodecDisposeMemory(ci: ComponentInstance, data: Ptr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecEffectConvertEffectSourceToFormat`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecEffectConvertEffectSourceToFormat")] pub fn ImageCodecEffectConvertEffectSourceToFormat(effect: ComponentInstance, sourceToConvert: EffectSourcePtr, requestedDesc: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecEffectDisposeSMPTEFrame`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecEffectDisposeSMPTEFrame")] pub fn ImageCodecEffectDisposeSMPTEFrame(effect: ComponentInstance, frameRef: SMPTEFrameReference) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecEffectGetSpeed`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecEffectGetSpeed")] pub fn ImageCodecEffectGetSpeed(effect: ComponentInstance, parameters: QTAtomContainer, pFPS: *mut Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecEffectPrepareSMPTEFrame`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecEffectPrepareSMPTEFrame")] pub fn ImageCodecEffectPrepareSMPTEFrame(effect: ComponentInstance, destPixMap: PixMapPtr, returnValue: *mut SMPTEFrameReference) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecEffectRenderSMPTEFrame`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecEffectRenderSMPTEFrame")] pub fn ImageCodecEffectRenderSMPTEFrame(effect: ComponentInstance, destPixMap: PixMapPtr, frameRef: SMPTEFrameReference, effectPercentageEven: Fixed, effectPercentageOdd: Fixed, pSourceRect: *mut Rect, pMatrix: *mut MatrixRecord, effectNumber: SMPTEWipeType, xRepeat: i32, yRepeat: i32, flags: SMPTEFlags, penWidth: Fixed, strokeValue: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecEffectSetup`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecEffectSetup")] pub fn ImageCodecEffectSetup(effect: ComponentInstance, p: *mut CodecDecompressParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecExtractAndCombineFields`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecExtractAndCombineFields")] pub fn ImageCodecExtractAndCombineFields(ci: ComponentInstance, fieldFlags: i32, data1: *mut c_void, dataSize1: i32, desc1: ImageDescriptionHandle, data2: *mut c_void, dataSize2: i32, desc2: ImageDescriptionHandle, outputData: *mut c_void, outDataSize: *mut i32, descOut: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecFlush`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecFlush")] pub fn ImageCodecFlush(ci: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecFlushFrame`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecFlushFrame")] pub fn ImageCodecFlushFrame(ci: ComponentInstance, flags: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetBaseMPWorkFunction`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetBaseMPWorkFunction")] pub fn ImageCodecGetBaseMPWorkFunction(ci: ComponentInstance, workFunction: *mut ComponentMPWorkFunctionUPP, refCon: *mut *mut c_void, drawProc: ImageCodecMPDrawBandUPP, drawProcRefCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetCompressedImageSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetCompressedImageSize")] pub fn ImageCodecGetCompressedImageSize(ci: ComponentInstance, desc: ImageDescriptionHandle, data: Ptr, bufferSize: i32, dataProc: ICMDataProcRecordPtr, dataSize: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetParameterList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetParameterList")] pub fn ImageCodecGetParameterList(ci: ComponentInstance, parameterDescription: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetParameterListHandle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetParameterListHandle")] pub fn ImageCodecGetParameterListHandle(ci: ComponentInstance, parameterDescriptionHandle: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetSettings")] pub fn ImageCodecGetSettings(ci: ComponentInstance, settings: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetSettingsAsText`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetSettingsAsText")] pub fn ImageCodecGetSettingsAsText(ci: ComponentInstance, text: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecHitTestData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecHitTestData")] pub fn ImageCodecHitTestData(ci: ComponentInstance, desc: ImageDescriptionHandle, data: *mut c_void, dataSize: Size, where_: Point, hit: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecHitTestDataWithFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecHitTestDataWithFlags")] pub fn ImageCodecHitTestDataWithFlags(ci: ComponentInstance, desc: ImageDescriptionHandle, data: *mut c_void, dataSize: Size, where_: Point, hit: *mut i32, hitFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecIsImageDescriptionEquivalent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecIsImageDescriptionEquivalent")] pub fn ImageCodecIsImageDescriptionEquivalent(ci: ComponentInstance, newDesc: ImageDescriptionHandle, equivalent: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecIsStandardParameterDialogEvent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecIsStandardParameterDialogEvent")] pub fn ImageCodecIsStandardParameterDialogEvent(ci: ComponentInstance, pEvent: *mut EventRecord, createdDialog: QTParameterDialog) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecNewImageBufferMemory`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecNewImageBufferMemory")] pub fn ImageCodecNewImageBufferMemory(ci: ComponentInstance, params: *mut CodecDecompressParams, flags: i32, memoryGoneProc: ICMMemoryDisposedUPP, refCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecNewImageGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecNewImageGWorld")] pub fn ImageCodecNewImageGWorld(ci: ComponentInstance, params: *mut CodecDecompressParams, newGW: *mut GWorldPtr, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecNewMemory`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecNewMemory")] pub fn ImageCodecNewMemory(ci: ComponentInstance, data: *mut Ptr, dataSize: Size, dataUse: i32, memoryGoneProc: ICMMemoryDisposedUPP, refCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecPreflight`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecPreflight")] pub fn ImageCodecPreflight(ci: ComponentInstance, params: *mut CodecDecompressParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecQueueStarting`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecQueueStarting")] pub fn ImageCodecQueueStarting(ci: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecQueueStopping`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecQueueStopping")] pub fn ImageCodecQueueStopping(ci: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecRequestSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecRequestSettings")] pub fn ImageCodecRequestSettings(ci: ComponentInstance, settings: Handle, rp: *mut Rect, filterProc: ModalFilterUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecSetSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecSetSettings")] pub fn ImageCodecSetSettings(ci: ComponentInstance, settings: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecSetTimeBase`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecSetTimeBase")] pub fn ImageCodecSetTimeBase(ci: ComponentInstance, base: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecSetTimeCode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecSetTimeCode")] pub fn ImageCodecSetTimeCode(ci: ComponentInstance, timeCodeFormat: *mut c_void, timeCodeTime: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecStandardParameterDialogDoAction`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecStandardParameterDialogDoAction")] pub fn ImageCodecStandardParameterDialogDoAction(ci: ComponentInstance, createdDialog: QTParameterDialog, action: i32, params: *mut c_void) -> ComponentResult;
}

/// `ImageFieldSequenceBegin`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageFieldSequenceBegin(ifs: *mut ImageFieldSequence, desc1: ImageDescriptionHandle, desc2: ImageDescriptionHandle, descOut: ImageDescriptionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageFieldSequenceBegin")] fn ImageFieldSequenceBegin(ifs: *mut ImageFieldSequence, desc1: ImageDescriptionHandle, desc2: ImageDescriptionHandle, descOut: ImageDescriptionHandle) -> u32; }
    let __r = ImageFieldSequenceBegin(ifs, desc1, desc2, descOut);
    __r as OSErr
}

/// `ImageFieldSequenceEnd`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageFieldSequenceEnd(ifs: ImageFieldSequence) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageFieldSequenceEnd")] fn ImageFieldSequenceEnd(ifs: ImageFieldSequence) -> u32; }
    let __r = ImageFieldSequenceEnd(ifs);
    __r as OSErr
}

/// `ImageFieldSequenceExtractCombine`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageFieldSequenceExtractCombine(ifs: ImageFieldSequence, fieldFlags: i32, data1: *mut c_void, dataSize1: i32, data2: *mut c_void, dataSize2: i32, outputData: *mut c_void, outDataSize: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageFieldSequenceExtractCombine")] fn ImageFieldSequenceExtractCombine(ifs: ImageFieldSequence, fieldFlags: i32, data1: *mut c_void, dataSize1: i32, data2: *mut c_void, dataSize2: i32, outputData: *mut c_void, outDataSize: *mut i32) -> u32; }
    let __r = ImageFieldSequenceExtractCombine(ifs, fieldFlags, data1, dataSize1, data2, dataSize2, outputData, outDataSize);
    __r as OSErr
}

/// `ImageTranscodeDisposeFrameData`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageTranscodeDisposeFrameData(its: ImageTranscodeSequence, dstData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscodeDisposeFrameData")] fn ImageTranscodeDisposeFrameData(its: ImageTranscodeSequence, dstData: *mut c_void) -> u32; }
    let __r = ImageTranscodeDisposeFrameData(its, dstData);
    __r as OSErr
}

/// `ImageTranscodeFrame`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageTranscodeFrame(its: ImageTranscodeSequence, srcData: *mut c_void, srcDataSize: i32, dstData: *mut *mut c_void, dstDataSize: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscodeFrame")] fn ImageTranscodeFrame(its: ImageTranscodeSequence, srcData: *mut c_void, srcDataSize: i32, dstData: *mut *mut c_void, dstDataSize: *mut i32) -> u32; }
    let __r = ImageTranscodeFrame(its, srcData, srcDataSize, dstData, dstDataSize);
    __r as OSErr
}

/// `ImageTranscodeSequenceBegin`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageTranscodeSequenceBegin(its: *mut ImageTranscodeSequence, srcDesc: ImageDescriptionHandle, destType: OSType, dstDesc: *mut ImageDescriptionHandle, data: *mut c_void, dataSize: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscodeSequenceBegin")] fn ImageTranscodeSequenceBegin(its: *mut ImageTranscodeSequence, srcDesc: ImageDescriptionHandle, destType: OSType, dstDesc: *mut ImageDescriptionHandle, data: *mut c_void, dataSize: i32) -> u32; }
    let __r = ImageTranscodeSequenceBegin(its, srcDesc, destType, dstDesc, data, dataSize);
    __r as OSErr
}

/// `ImageTranscodeSequenceEnd`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ImageTranscodeSequenceEnd(its: ImageTranscodeSequence) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscodeSequenceEnd")] fn ImageTranscodeSequenceEnd(its: ImageTranscodeSequence) -> u32; }
    let __r = ImageTranscodeSequenceEnd(its);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageTranscoderBeginSequence`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscoderBeginSequence")] pub fn ImageTranscoderBeginSequence(itc: ImageTranscoderComponent, srcDesc: ImageDescriptionHandle, dstDesc: *mut ImageDescriptionHandle, data: *mut c_void, dataSize: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageTranscoderConvert`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscoderConvert")] pub fn ImageTranscoderConvert(itc: ImageTranscoderComponent, srcData: *mut c_void, srcDataSize: i32, dstData: *mut *mut c_void, dstDataSize: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageTranscoderDisposeData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscoderDisposeData")] pub fn ImageTranscoderDisposeData(itc: ImageTranscoderComponent, dstData: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageTranscoderEndSequence`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageTranscoderEndSequence")] pub fn ImageTranscoderEndSequence(itc: ImageTranscoderComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentCloseComponentResFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentCloseComponentResFile")] pub fn InstrumentCloseComponentResFile(ci: ComponentInstance, resFile: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentGetComponentRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentGetComponentRefCon")] pub fn InstrumentGetComponentRefCon(ci: ComponentInstance, refCon: *mut *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentGetInst`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentGetInst")] pub fn InstrumentGetInst(ci: ComponentInstance, instID: i32, atomicInst: *mut AtomicInstrument, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentGetSynthesizerType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentGetSynthesizerType")] pub fn InstrumentGetSynthesizerType(ci: ComponentInstance, synthesizerType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentInitialize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentInitialize")] pub fn InstrumentInitialize(ci: ComponentInstance, initFormat: i32, initParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentOpenComponentResFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentOpenComponentResFile")] pub fn InstrumentOpenComponentResFile(ci: ComponentInstance, resFile: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InstrumentSetComponentRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InstrumentSetComponentRefCon")] pub fn InstrumentSetComponentRefCon(ci: ComponentInstance, refCon: *mut c_void) -> ComponentResult;
}

/// `InvalidateMovieRegion`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InvalidateMovieRegion(theMovie: Movie, invalidRgn: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalidateMovieRegion")] fn InvalidateMovieRegion(theMovie: Movie, invalidRgn: RgnHandle) -> u32; }
    let __r = InvalidateMovieRegion(theMovie, invalidRgn);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InvalidateSprite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalidateSprite")] pub fn InvalidateSprite(theSprite: Sprite);
}

/// `InvalidateSpriteWorld`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InvalidateSpriteWorld(theSpriteWorld: SpriteWorld, invalidArea: *mut Rect) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InvalidateSpriteWorld")] fn InvalidateSpriteWorld(theSpriteWorld: SpriteWorld, invalidArea: *mut Rect) -> u32; }
    let __r = InvalidateSpriteWorld(theSpriteWorld, invalidArea);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCAdjustCursor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCAdjustCursor")] pub fn MCAdjustCursor(mc: MovieController, w: WindowPtr, where_: Point, modifiers: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetDoActionsProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetDoActionsProc")] pub fn MCGetDoActionsProc(mc: MovieController, doMCActionProc: *mut DoMCActionUPP, doMCActionRefCon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetIndMovie`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetIndMovie")] pub fn MCGetIndMovie(mc: MovieController, index: INTEGER) -> Movie;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCGetInterfaceElement`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCGetInterfaceElement")] pub fn MCGetInterfaceElement(mc: MovieController, whichElement: MCInterfaceElement, element: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCInvalidate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCInvalidate")] pub fn MCInvalidate(mc: MovieController, w: WindowPtr, invalidRgn: RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCPtInController`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCPtInController")] pub fn MCPtInController(mc: MovieController, thePt: Point, inController: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCRemoveAMovie`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCRemoveAMovie")] pub fn MCRemoveAMovie(mc: MovieController, m: Movie) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCRemoveAllMovies`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCRemoveAllMovies")] pub fn MCRemoveAllMovies(mc: MovieController) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCRemoveMovie`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCRemoveMovie")] pub fn MCRemoveMovie(mc: MovieController) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIImportGetSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIImportGetSettings")] pub fn MIDIImportGetSettings(ci: TextExportComponent, setting: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MIDIImportSetSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MIDIImportSetSettings")] pub fn MIDIImportSetSettings(ci: TextExportComponent, setting: i32) -> ComponentResult;
}

/// `MakeImageDescriptionForEffect`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeImageDescriptionForEffect(effectType: OSType, idh: *mut ImageDescriptionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeImageDescriptionForEffect")] fn MakeImageDescriptionForEffect(effectType: OSType, idh: *mut ImageDescriptionHandle) -> u32; }
    let __r = MakeImageDescriptionForEffect(effectType, idh);
    __r as OSErr
}

/// `MakeImageDescriptionForPixMap`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeImageDescriptionForPixMap(pixmap: PixMapHandle, idh: *mut ImageDescriptionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeImageDescriptionForPixMap")] fn MakeImageDescriptionForPixMap(pixmap: PixMapHandle, idh: *mut ImageDescriptionHandle) -> u32; }
    let __r = MakeImageDescriptionForPixMap(pixmap, idh);
    __r as OSErr
}

/// `MakeMediaTimeTable`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeMediaTimeTable(theMedia: Media, offsets: *mut *mut i32, startTime: TimeValue, endTime: TimeValue, timeIncrement: TimeValue, firstDataRefIndex: INTEGER, lastDataRefIndex: INTEGER, retdataRefSkew: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeMediaTimeTable")] fn MakeMediaTimeTable(theMedia: Media, offsets: *mut *mut i32, startTime: TimeValue, endTime: TimeValue, timeIncrement: TimeValue, firstDataRefIndex: INTEGER, lastDataRefIndex: INTEGER, retdataRefSkew: *mut i32) -> u32; }
    let __r = MakeMediaTimeTable(theMedia, offsets, startTime, endTime, timeIncrement, firstDataRefIndex, lastDataRefIndex, retdataRefSkew);
    __r as OSErr
}

/// `MakeTrackTimeTable`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MakeTrackTimeTable(trackH: Track, offsets: *mut *mut i32, startTime: TimeValue, endTime: TimeValue, timeIncrement: TimeValue, firstDataRefIndex: INTEGER, lastDataRefIndex: INTEGER, retdataRefSkew: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MakeTrackTimeTable")] fn MakeTrackTimeTable(trackH: Track, offsets: *mut *mut i32, startTime: TimeValue, endTime: TimeValue, timeIncrement: TimeValue, firstDataRefIndex: INTEGER, lastDataRefIndex: INTEGER, retdataRefSkew: *mut i32) -> u32; }
    let __r = MakeTrackTimeTable(trackH, offsets, startTime, endTime, timeIncrement, firstDataRefIndex, lastDataRefIndex, retdataRefSkew);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetCameraAngleAspect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetCameraAngleAspect")] pub fn Media3DGetCameraAngleAspect(mh: MediaHandler, fov: *mut QTFloatSingle, aspectRatioXToY: *mut QTFloatSingle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetCameraData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetCameraData")] pub fn Media3DGetCameraData(mh: MediaHandler, cameraData: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetCameraRange`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetCameraRange")] pub fn Media3DGetCameraRange(mh: MediaHandler, tQ3CameraRange: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetCurrentGroup`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetCurrentGroup")] pub fn Media3DGetCurrentGroup(mh: MediaHandler, group: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetNamedObjectList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetNamedObjectList")] pub fn Media3DGetNamedObjectList(mh: MediaHandler, objectList: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetRendererList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetRendererList")] pub fn Media3DGetRendererList(mh: MediaHandler, rendererList: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DRotateNamedObjectTo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DRotateNamedObjectTo")] pub fn Media3DRotateNamedObjectTo(mh: MediaHandler, objectName: *mut c_char, xDegrees: Fixed, yDegrees: Fixed, zDegrees: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DScaleNamedObjectTo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DScaleNamedObjectTo")] pub fn Media3DScaleNamedObjectTo(mh: MediaHandler, objectName: *mut c_char, xScale: Fixed, yScale: Fixed, zScale: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DSetCameraAngleAspect`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DSetCameraAngleAspect")] pub fn Media3DSetCameraAngleAspect(mh: MediaHandler, fov: QTFloatSingle, aspectRatioXToY: QTFloatSingle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DSetCameraData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DSetCameraData")] pub fn Media3DSetCameraData(mh: MediaHandler, cameraData: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DSetCameraRange`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DSetCameraRange")] pub fn Media3DSetCameraRange(mh: MediaHandler, tQ3CameraRange: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DTranslateNamedObjectTo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DTranslateNamedObjectTo")] pub fn Media3DTranslateNamedObjectTo(mh: MediaHandler, objectName: *mut c_char, x: Fixed, y: Fixed, z: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaChangedNonPrimarySource`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaChangedNonPrimarySource")] pub fn MediaChangedNonPrimarySource(mh: MediaHandler, inputIndex: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaCompare`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaCompare")] pub fn MediaCompare(mh: MediaHandler, isOK: *mut Boolean, srcMedia: Media, srcMediaComponent: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaCurrentMediaQueuedData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaCurrentMediaQueuedData")] pub fn MediaCurrentMediaQueuedData(mh: MediaHandler, milliSecs: *mut i32) -> ComponentResult;
}
