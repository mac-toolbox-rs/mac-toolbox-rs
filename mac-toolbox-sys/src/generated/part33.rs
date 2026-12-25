#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaDisposeTargetRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaDisposeTargetRefCon")] pub fn MediaDisposeTargetRefCon(mh: MediaHandler, targetRefCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaDoIdleActions`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaDoIdleActions")] pub fn MediaDoIdleActions(mh: MediaHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaEnterEmptyEdit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaEnterEmptyEdit")] pub fn MediaEnterEmptyEdit(mh: MediaHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaFlushNonPrimarySourceData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaFlushNonPrimarySourceData")] pub fn MediaFlushNonPrimarySourceData(mh: MediaHandler, inputIndex: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaForceUpdate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaForceUpdate")] pub fn MediaForceUpdate(mh: MediaHandler, forceUpdateFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGSetActiveSegment`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGSetActiveSegment")] pub fn MediaGSetActiveSegment(mh: MediaHandler, activeStart: TimeValue, activeDuration: TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetActionsForQTEvent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetActionsForQTEvent")] pub fn MediaGetActionsForQTEvent(mh: MediaHandler, event: QTEventRecordPtr, targetRefCon: i32, container: *mut QTAtomContainer, atom: *mut QTAtom) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetClock`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetClock")] pub fn MediaGetClock(mh: MediaHandler, clock: *mut ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetDrawingRgn`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetDrawingRgn")] pub fn MediaGetDrawingRgn(mh: MediaHandler, partialRgn: *mut RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetEffectiveSoundBalance`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetEffectiveSoundBalance")] pub fn MediaGetEffectiveSoundBalance(mh: MediaHandler, balance: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetEffectiveVolume`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetEffectiveVolume")] pub fn MediaGetEffectiveVolume(mh: MediaHandler, volume: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetErrorString`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetErrorString")] pub fn MediaGetErrorString(mh: MediaHandler, theError: ComponentResult, errorString: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetGraphicsMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetGraphicsMode")] pub fn MediaGetGraphicsMode(mh: MediaHandler, mode: *mut i32, opColor: *mut RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetInvalidRegion`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetInvalidRegion")] pub fn MediaGetInvalidRegion(mh: MediaHandler, rgn: RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetName")] pub fn MediaGetName(mh: MediaHandler, name: *mut Byte, requestedLanguage: i32, actualLanguage: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetNextStepTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetNextStepTime")] pub fn MediaGetNextStepTime(mh: MediaHandler, flags: INTEGER, mediaTimeIn: TimeValue, mediaTimeOut: *mut TimeValue, rate: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetOffscreenBufferSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetOffscreenBufferSize")] pub fn MediaGetOffscreenBufferSize(mh: MediaHandler, bounds: *mut Rect, depth: INTEGER, ctab: CTabHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSampleDataPointer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSampleDataPointer")] pub fn MediaGetSampleDataPointer(mh: MediaHandler, sampleNum: i32, dataPtr: *mut Ptr, dataSize: *mut i32, sampleDescIndex: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundBalance`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundBalance")] pub fn MediaGetSoundBalance(mh: MediaHandler, balance: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundBassAndTreble`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundBassAndTreble")] pub fn MediaGetSoundBassAndTreble(mh: MediaHandler, bass: *mut INTEGER, treble: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundEqualizerBandLevels`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundEqualizerBandLevels")] pub fn MediaGetSoundEqualizerBandLevels(mh: MediaHandler, bandLevels: *mut UInt8) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundEqualizerBands`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundEqualizerBands")] pub fn MediaGetSoundEqualizerBands(mh: MediaHandler, spectrumInfo: MediaEQSpectrumBandsRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundLevelMeterInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundLevelMeterInfo")] pub fn MediaGetSoundLevelMeterInfo(mh: MediaHandler, levelInfo: LevelMeterInfoPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundLevelMeteringEnabled`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundLevelMeteringEnabled")] pub fn MediaGetSoundLevelMeteringEnabled(mh: MediaHandler, enabled: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetSoundOutputComponent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetSoundOutputComponent")] pub fn MediaGetSoundOutputComponent(mh: MediaHandler, outputComponent: *mut Component) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetVideoParam`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetVideoParam")] pub fn MediaGetVideoParam(mh: MediaHandler, whichParam: i32, value: *mut u16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaHitTestForTargetRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaHitTestForTargetRefCon")] pub fn MediaHitTestForTargetRefCon(mh: MediaHandler, flags: i32, loc: Point, targetRefCon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaHitTestTargetRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaHitTestTargetRefCon")] pub fn MediaHitTestTargetRefCon(mh: MediaHandler, targetRefCon: i32, flags: i32, loc: Point, wasHit: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaInvalidateRegion`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaInvalidateRegion")] pub fn MediaInvalidateRegion(mh: MediaHandler, invalRgn: RgnHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaMakeMediaTimeTable`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaMakeMediaTimeTable")] pub fn MediaMakeMediaTimeTable(mh: MediaHandler, offsets: *mut *mut i32, startTime: TimeValue, endTime: TimeValue, timeIncrement: TimeValue, firstDataRefIndex: INTEGER, lastDataRefIndex: INTEGER, RetDataRefSkew: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaPrePrerollBegin`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaPrePrerollBegin")] pub fn MediaPrePrerollBegin(mh: MediaHandler, time: TimeValue, rate: Fixed, completeProc: PrePrerollCompleteUPP, refcon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaPrePrerollCancel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaPrePrerollCancel")] pub fn MediaPrePrerollCancel(mh: MediaHandler, refcon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaReleaseSampleDataPointer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaReleaseSampleDataPointer")] pub fn MediaReleaseSampleDataPointer(mh: MediaHandler, sampleNum: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaResolveTargetRefCon`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaResolveTargetRefCon")] pub fn MediaResolveTargetRefCon(mh: MediaHandler, container: QTAtomContainer, atom: QTAtom, targetRefCon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSampleDescriptionB2N`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSampleDescriptionB2N")] pub fn MediaSampleDescriptionB2N(mh: MediaHandler, sampleDescriptionH: SampleDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSampleDescriptionN2B`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSampleDescriptionN2B")] pub fn MediaSampleDescriptionN2B(mh: MediaHandler, sampleDescriptionH: SampleDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetActionsCallback`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetActionsCallback")] pub fn MediaSetActionsCallback(mh: MediaHandler, actionsCallbackProc: ActionsUPP, refcon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetDoMCActionCallback`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetDoMCActionCallback")] pub fn MediaSetDoMCActionCallback(mh: MediaHandler, doMCActionCallbackProc: DoMCActionUPP, refcon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetGraphicsMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetGraphicsMode")] pub fn MediaSetGraphicsMode(mh: MediaHandler, mode: i32, opColor: *const RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetHints`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetHints")] pub fn MediaSetHints(mh: MediaHandler, hints: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetNonPrimarySourceData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetNonPrimarySourceData")] pub fn MediaSetNonPrimarySourceData(mh: MediaHandler, inputIndex: i32, dataDescriptionSeed: i32, dataDescription: Handle, data: *mut c_void, dataSize: i32, asyncCompletionProc: ICMCompletionProcRecordPtr, transferProc: UniversalProcPtr, refCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetScreenLock`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetScreenLock")] pub fn MediaSetScreenLock(mh: MediaHandler, lockIt: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetSoundBalance`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetSoundBalance")] pub fn MediaSetSoundBalance(mh: MediaHandler, balance: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetSoundBassAndTreble`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetSoundBassAndTreble")] pub fn MediaSetSoundBassAndTreble(mh: MediaHandler, bass: INTEGER, treble: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetSoundEqualizerBands`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetSoundEqualizerBands")] pub fn MediaSetSoundEqualizerBands(mh: MediaHandler, spectrumInfo: MediaEQSpectrumBandsRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetSoundLevelMeteringEnabled`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetSoundLevelMeteringEnabled")] pub fn MediaSetSoundLevelMeteringEnabled(mh: MediaHandler, enable: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetSoundLocalizationData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetSoundLocalizationData")] pub fn MediaSetSoundLocalizationData(mh: MediaHandler, data: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetSoundOutputComponent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetSoundOutputComponent")] pub fn MediaSetSoundOutputComponent(mh: MediaHandler, outputComponent: Component) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetTrackInputMapReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetTrackInputMapReference")] pub fn MediaSetTrackInputMapReference(mh: MediaHandler, inputMap: QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetVideoParam`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetVideoParam")] pub fn MediaSetVideoParam(mh: MediaHandler, whichParam: i32, value: *mut u16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaTargetRefConsEqual`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaTargetRefConsEqual")] pub fn MediaTargetRefConsEqual(mh: MediaHandler, firstRefCon: i32, secondRefCon: i32, equal: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaTimeBaseChanged`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaTimeBaseChanged")] pub fn MediaTimeBaseChanged(mh: MediaHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaTrackPropertyAtomChanged`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaTrackPropertyAtomChanged")] pub fn MediaTrackPropertyAtomChanged(mh: MediaHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaTrackReferencesChanged`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaTrackReferencesChanged")] pub fn MediaTrackReferencesChanged(mh: MediaHandler) -> ComponentResult;
}

/// `MovieExecuteWiredActions`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MovieExecuteWiredActions(theMovie: Movie, flags: i32, actions: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExecuteWiredActions")] fn MovieExecuteWiredActions(theMovie: Movie, flags: i32, actions: QTAtomContainer) -> u32; }
    let __r = MovieExecuteWiredActions(theMovie, flags, actions);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportAddDataSource`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportAddDataSource")] pub fn MovieExportAddDataSource(ci: MovieExportComponent, trackType: OSType, scale: TimeScale, trackID: *mut i32, getPropertyProc: MovieExportGetPropertyUPP, getDataProc: MovieExportGetDataUPP, refCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportDisposeGetDataAndPropertiesProcs`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportDisposeGetDataAndPropertiesProcs")] pub fn MovieExportDisposeGetDataAndPropertiesProcs(ci: MovieExportComponent, getPropertyProc: MovieExportGetPropertyUPP, getDataProc: MovieExportGetDataUPP, refCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportFromProceduresToDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportFromProceduresToDataRef")] pub fn MovieExportFromProceduresToDataRef(ci: MovieExportComponent, dataRef: Handle, dataRefType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportGetSettingsAsAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportGetSettingsAsAtomContainer")] pub fn MovieExportGetSettingsAsAtomContainer(ci: MovieExportComponent, settings: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportGetSourceMediaType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportGetSourceMediaType")] pub fn MovieExportGetSourceMediaType(ci: MovieExportComponent, mediaType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportNewGetDataAndPropertiesProcs`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportNewGetDataAndPropertiesProcs")] pub fn MovieExportNewGetDataAndPropertiesProcs(ci: MovieExportComponent, trackType: OSType, scale: *mut TimeScale, theMovie: Movie, theTrack: Track, startTime: TimeValue, duration: TimeValue, getPropertyProc: *mut MovieExportGetPropertyUPP, getDataProc: *mut MovieExportGetDataUPP, refCon: *mut *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportSetGetMoviePropertyProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportSetGetMoviePropertyProc")] pub fn MovieExportSetGetMoviePropertyProc(ci: MovieExportComponent, getPropertyProc: MovieExportGetPropertyUPP, refCon: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportSetSampleDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportSetSampleDescription")] pub fn MovieExportSetSampleDescription(ci: MovieExportComponent, desc: SampleDescriptionHandle, mediaType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportSetSettingsFromAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportSetSettingsFromAtomContainer")] pub fn MovieExportSetSettingsFromAtomContainer(ci: MovieExportComponent, settings: QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportToDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportToDataRef")] pub fn MovieExportToDataRef(ci: MovieExportComponent, dataRef: Handle, dataRefType: OSType, theMovie: Movie, onlyThisTrack: Track, startTime: TimeValue, duration: TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportValidate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportValidate")] pub fn MovieExportValidate(ci: MovieExportComponent, theMovie: Movie, onlyThisTrack: Track, valid: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetAuxiliaryDataType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetAuxiliaryDataType")] pub fn MovieImportGetAuxiliaryDataType(ci: MovieImportComponent, auxType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetFileType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetFileType")] pub fn MovieImportGetFileType(ci: MovieImportComponent, fileType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetMIMETypeList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetMIMETypeList")] pub fn MovieImportGetMIMETypeList(ci: MovieImportComponent, mimeInfo: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetSampleDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetSampleDescription")] pub fn MovieImportGetSampleDescription(ci: MovieImportComponent, desc: *mut SampleDescriptionHandle, mediaType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetSettingsAsAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetSettingsAsAtomContainer")] pub fn MovieImportGetSettingsAsAtomContainer(ci: MovieImportComponent, settings: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportIdle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportIdle")] pub fn MovieImportIdle(ci: MovieImportComponent, inFlags: i32, outFlags: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetOffsetAndLimit`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetOffsetAndLimit")] pub fn MovieImportSetOffsetAndLimit(ci: MovieImportComponent, offset: u32, limit: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetSettingsFromAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetSettingsFromAtomContainer")] pub fn MovieImportSetSettingsFromAtomContainer(ci: MovieImportComponent, settings: QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportValidate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportValidate")] pub fn MovieImportValidate(ci: MovieImportComponent, theFile: *const FSSpec, theData: Handle, valid: *mut Boolean) -> ComponentResult;
}

/// `MovieSearchText`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MovieSearchText(theMovie: Movie, text: Ptr, size: i32, searchFlags: i32, searchTrack: *mut Track, searchTime: *mut TimeValue, searchOffset: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieSearchText")] fn MovieSearchText(theMovie: Movie, text: Ptr, size: i32, searchFlags: i32, searchTrack: *mut Track, searchTime: *mut TimeValue, searchOffset: *mut i32) -> u32; }
    let __r = MovieSearchText(theMovie, text, size, searchFlags, searchTrack, searchTime, searchOffset);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicDerivedCloseResFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicDerivedCloseResFile")] pub fn MusicDerivedCloseResFile(mc: MusicComponent, resRefNum: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicDerivedMIDISend`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicDerivedMIDISend")] pub fn MusicDerivedMIDISend(mc: MusicComponent, packet: *mut MusicMIDIPacket) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicDerivedOpenResFile`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicDerivedOpenResFile")] pub fn MusicDerivedOpenResFile(mc: MusicComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicDerivedSetMIDI`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicDerivedSetMIDI")] pub fn MusicDerivedSetMIDI(mc: MusicComponent, midiProc: MusicMIDISendProcPtr, refcon: i32, midiChannel: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicFindTone`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicFindTone")] pub fn MusicFindTone(mc: MusicComponent, td: *mut ToneDescription, libraryIndexOut: *mut i32, fit: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGenericConfigure`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGenericConfigure")] pub fn MusicGenericConfigure(mc: MusicComponent, mode: i32, flags: i32, baseResID: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGenericGetKnobList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGenericGetKnobList")] pub fn MusicGenericGetKnobList(mc: MusicComponent, knobType: i32, gkdlH: *mut GenericKnobDescriptionListHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGenericSetResourceNumbers`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGenericSetResourceNumbers")] pub fn MusicGenericSetResourceNumbers(mc: MusicComponent, resourceIDH: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetDescription")] pub fn MusicGetDescription(mc: MusicComponent, sd: *mut SynthesizerDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetDeviceConnection`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetDeviceConnection")] pub fn MusicGetDeviceConnection(mc: MusicComponent, index: i32, id1: *mut i32, id2: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetDrumKnobDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetDrumKnobDescription")] pub fn MusicGetDrumKnobDescription(mc: MusicComponent, knobIndex: i32, mkd: *mut KnobDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetDrumNames`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetDrumNames")] pub fn MusicGetDrumNames(mc: MusicComponent, modifiableInstruments: i32, instrumentNumbers: *mut Handle, instrumentNames: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetInfoText`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetInfoText")] pub fn MusicGetInfoText(mc: MusicComponent, selector: i32, textH: *mut Handle, styleH: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetInstrumentAboutInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetInstrumentAboutInfo")] pub fn MusicGetInstrumentAboutInfo(mc: MusicComponent, part: i32, iai: *mut InstrumentAboutInfo) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetInstrumentInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetInstrumentInfo")] pub fn MusicGetInstrumentInfo(mc: MusicComponent, getInstrumentInfoFlags: i32, infoListH: *mut InstrumentInfoListHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetInstrumentKnobDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetInstrumentKnobDescription")] pub fn MusicGetInstrumentKnobDescription(mc: MusicComponent, knobIndex: i32, mkd: *mut KnobDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetInstrumentNames`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetInstrumentNames")] pub fn MusicGetInstrumentNames(mc: MusicComponent, modifiableInstruments: i32, instrumentNames: *mut Handle, instrumentCategoryLasts: *mut Handle, instrumentCategoryNames: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetKnob`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetKnob")] pub fn MusicGetKnob(mc: MusicComponent, knobID: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetKnobDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetKnobDescription")] pub fn MusicGetKnobDescription(mc: MusicComponent, knobIndex: i32, mkd: *mut KnobDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetKnobSettingStrings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetKnobSettingStrings")] pub fn MusicGetKnobSettingStrings(mc: MusicComponent, knobIndex: i32, isGlobal: i32, settingsNames: *mut Handle, settingsCategoryLasts: *mut Handle, settingsCategoryNames: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetMIDIPorts`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetMIDIPorts")] pub fn MusicGetMIDIPorts(mc: MusicComponent, inputPortCount: *mut i32, outputPortCount: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetMIDIProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetMIDIProc")] pub fn MusicGetMIDIProc(mc: MusicComponent, MIDISendProc: *mut MusicMIDISendUPP, refCon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetMasterTune`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetMasterTune")] pub fn MusicGetMasterTune(mc: MusicComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetPart`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetPart")] pub fn MusicGetPart(mc: MusicComponent, part: i32, MIDIChannel: *mut i32, polyphony: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetPartAtomicInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetPartAtomicInstrument")] pub fn MusicGetPartAtomicInstrument(mc: MusicComponent, part: i32, ai: *mut AtomicInstrument, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetPartController`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetPartController")] pub fn MusicGetPartController(mc: MusicComponent, part: i32, controllerNumber: MusicController) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetPartInstrumentNumber`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetPartInstrumentNumber")] pub fn MusicGetPartInstrumentNumber(mc: MusicComponent, part: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetPartKnob`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetPartKnob")] pub fn MusicGetPartKnob(mc: MusicComponent, part: i32, knobID: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetPartName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetPartName")] pub fn MusicGetPartName(mc: MusicComponent, part: i32, name: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicMediaGetIndexedTunePlayer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicMediaGetIndexedTunePlayer")] pub fn MusicMediaGetIndexedTunePlayer(ti: ComponentInstance, sampleDescIndex: i32, tp: *mut ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicPlayNote`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicPlayNote")] pub fn MusicPlayNote(mc: MusicComponent, part: i32, pitch: i32, velocity: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicReceiveMIDI`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicReceiveMIDI")] pub fn MusicReceiveMIDI(mc: MusicComponent, readHook: MusicMIDIReadHookUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicResetPart`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicResetPart")] pub fn MusicResetPart(mc: MusicComponent, Part: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSendMIDI`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSendMIDI")] pub fn MusicSendMIDI(mc: MusicComponent, portIndex: i32, mp: *mut MusicMIDIPacket) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetKnob`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetKnob")] pub fn MusicSetKnob(mc: MusicComponent, knobID: i32, knobValue: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetMIDIProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetMIDIProc")] pub fn MusicSetMIDIProc(mc: MusicComponent, MIDISendProc: MusicMIDISendUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetMasterTune`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetMasterTune")] pub fn MusicSetMasterTune(mc: MusicComponent, masterTune: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetOfflineTimeTo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetOfflineTimeTo")] pub fn MusicSetOfflineTimeTo(mc: MusicComponent, newTimeStamp: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPart`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPart")] pub fn MusicSetPart(mc: MusicComponent, part: i32, MIDIChannel: i32, polyphony: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartAtomicInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartAtomicInstrument")] pub fn MusicSetPartAtomicInstrument(mc: MusicComponent, part: i32, aiP: AtomicInstrumentPtr, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartController`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartController")] pub fn MusicSetPartController(mc: MusicComponent, part: i32, controllerNumber: MusicController, controllerValue: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartInstrumentNumber`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartInstrumentNumber")] pub fn MusicSetPartInstrumentNumber(mc: MusicComponent, part: i32, instrumentNumber: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartKnob`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartKnob")] pub fn MusicSetPartKnob(mc: MusicComponent, part: i32, knobID: i32, knobValue: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartName")] pub fn MusicSetPartName(mc: MusicComponent, part: i32, name: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicSetPartSoundLocalization`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicSetPartSoundLocalization")] pub fn MusicSetPartSoundLocalization(mc: MusicComponent, part: i32, data: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicStartOffline`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicStartOffline")] pub fn MusicStartOffline(mc: MusicComponent, numChannels: *mut u32, sampleRate: *mut UnsignedFixed, sampleSize: *mut u16, dataProc: MusicOfflineDataUPP, dataProcRefCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicStorePartInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicStorePartInstrument")] pub fn MusicStorePartInstrument(mc: MusicComponent, part: i32, instrumentNumber: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicTask`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicTask")] pub fn MusicTask(mc: MusicComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicUseDeviceConnection`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicUseDeviceConnection")] pub fn MusicUseDeviceConnection(mc: MusicComponent, id1: i32, id2: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NACopyrightDialog`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NACopyrightDialog")] pub fn NACopyrightDialog(na: NoteAllocator, p: PicHandle, author: StringPtr, copyright: StringPtr, other: StringPtr, title: StringPtr, filterProc: ModalFilterUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NADisposeNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NADisposeNoteChannel")] pub fn NADisposeNoteChannel(na: NoteAllocator, noteChannel: NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAFindNoteChannelTone`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAFindNoteChannelTone")] pub fn NAFindNoteChannelTone(na: NoteAllocator, noteChannel: NoteChannel, td: *mut ToneDescription, instrumentNumber: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetController`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetController")] pub fn NAGetController(na: NoteAllocator, noteChannel: NoteChannel, controllerNumber: i32, controllerValue: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetDefaultMIDIInput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetDefaultMIDIInput")] pub fn NAGetDefaultMIDIInput(na: NoteAllocator, sc: *mut SynthesizerConnections) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetIndNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetIndNoteChannel")] pub fn NAGetIndNoteChannel(na: NoteAllocator, index: i32, nc: *mut NoteChannel, seed: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetKnob`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetKnob")] pub fn NAGetKnob(na: NoteAllocator, noteChannel: NoteChannel, knobNumber: i32, knobValue: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetMIDIPorts`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetMIDIPorts")] pub fn NAGetMIDIPorts(na: NoteAllocator, inputPorts: *mut Handle, outputPorts: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetNoteChannelInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetNoteChannelInfo")] pub fn NAGetNoteChannelInfo(na: NoteAllocator, noteChannel: NoteChannel, index: *mut i32, part: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetNoteRequest`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetNoteRequest")] pub fn NAGetNoteRequest(na: NoteAllocator, noteChannel: NoteChannel, nrOut: *mut NoteRequest) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAGetRegisteredMusicDevice`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAGetRegisteredMusicDevice")] pub fn NAGetRegisteredMusicDevice(na: NoteAllocator, index: i32, synthType: *mut OSType, name: *mut Byte, connections: *mut SynthesizerConnections, mc: *mut MusicComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NALoseDefaultMIDIInput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NALoseDefaultMIDIInput")] pub fn NALoseDefaultMIDIInput(na: NoteAllocator) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NANewNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NANewNoteChannel")] pub fn NANewNoteChannel(na: NoteAllocator, noteRequest: *mut NoteRequest, outChannel: *mut NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NANewNoteChannelFromAtomicInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NANewNoteChannelFromAtomicInstrument")] pub fn NANewNoteChannelFromAtomicInstrument(na: NoteAllocator, instrument: AtomicInstrumentPtr, flags: i32, outChannel: *mut NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAPickArrangement`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAPickArrangement")] pub fn NAPickArrangement(na: NoteAllocator, filterProc: ModalFilterUPP, prompt: StringPtr, zero1: i32, zero2: i32, t: Track, songName: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAPickEditInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAPickEditInstrument")] pub fn NAPickEditInstrument(na: NoteAllocator, filterProc: ModalFilterUPP, prompt: StringPtr, refCon: i32, nc: NoteChannel, ai: AtomicInstrument, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAPickInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAPickInstrument")] pub fn NAPickInstrument(na: NoteAllocator, filterProc: ModalFilterUPP, prompt: StringPtr, sd: *mut ToneDescription, flags: u32, refCon: i32, reserved1: i32, reserved2: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAPlayNote`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAPlayNote")] pub fn NAPlayNote(na: NoteAllocator, noteChannel: NoteChannel, pitch: i32, velocity: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAPrerollNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAPrerollNoteChannel")] pub fn NAPrerollNoteChannel(na: NoteAllocator, noteChannel: NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NARegisterMusicDevice`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NARegisterMusicDevice")] pub fn NARegisterMusicDevice(na: NoteAllocator, synthType: OSType, name: *mut Byte, connections: *mut SynthesizerConnections) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAResetNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAResetNoteChannel")] pub fn NAResetNoteChannel(na: NoteAllocator, noteChannel: NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASaveMusicConfiguration`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASaveMusicConfiguration")] pub fn NASaveMusicConfiguration(na: NoteAllocator) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASendMIDI`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASendMIDI")] pub fn NASendMIDI(na: NoteAllocator, noteChannel: NoteChannel, mp: *mut MusicMIDIPacket) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetAtomicInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetAtomicInstrument")] pub fn NASetAtomicInstrument(na: NoteAllocator, noteChannel: NoteChannel, instrument: AtomicInstrumentPtr, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetController`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetController")] pub fn NASetController(na: NoteAllocator, noteChannel: NoteChannel, controllerNumber: i32, controllerValue: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetDefaultMIDIInput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetDefaultMIDIInput")] pub fn NASetDefaultMIDIInput(na: NoteAllocator, sc: *mut SynthesizerConnections) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetInstrumentNumber`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetInstrumentNumber")] pub fn NASetInstrumentNumber(na: NoteAllocator, noteChannel: NoteChannel, instrumentNumber: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetInstrumentNumberInterruptSafe`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetInstrumentNumberInterruptSafe")] pub fn NASetInstrumentNumberInterruptSafe(na: NoteAllocator, noteChannel: NoteChannel, instrumentNumber: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetKnob`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetKnob")] pub fn NASetKnob(na: NoteAllocator, noteChannel: NoteChannel, knobNumber: i32, knobValue: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetNoteChannelBalance`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetNoteChannelBalance")] pub fn NASetNoteChannelBalance(na: NoteAllocator, noteChannel: NoteChannel, balance: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetNoteChannelSoundLocalization`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetNoteChannelSoundLocalization")] pub fn NASetNoteChannelSoundLocalization(na: NoteAllocator, noteChannel: NoteChannel, data: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NASetNoteChannelVolume`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NASetNoteChannelVolume")] pub fn NASetNoteChannelVolume(na: NoteAllocator, noteChannel: NoteChannel, volume: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAStuffToneDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAStuffToneDescription")] pub fn NAStuffToneDescription(na: NoteAllocator, gmNumber: i32, td: *mut ToneDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NATask`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NATask")] pub fn NATask(na: NoteAllocator) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAUnregisterMusicDevice`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAUnregisterMusicDevice")] pub fn NAUnregisterMusicDevice(na: NoteAllocator, index: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAUnrollNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAUnrollNoteChannel")] pub fn NAUnrollNoteChannel(na: NoteAllocator, noteChannel: NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `NAUseDefaultMIDIInput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NAUseDefaultMIDIInput")] pub fn NAUseDefaultMIDIInput(na: NoteAllocator, readHook: MusicMIDIReadHookUPP, refCon: i32, flags: u32) -> ComponentResult;
}

/// `NewMovieFromDataRef`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewMovieFromDataRef(m: *mut Movie, flags: INTEGER, id: *mut INTEGER, dataRef: Handle, dataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromDataRef")] fn NewMovieFromDataRef(m: *mut Movie, flags: INTEGER, id: *mut INTEGER, dataRef: Handle, dataRefType: OSType) -> u32; }
    let __r = NewMovieFromDataRef(m, flags, id, dataRef, dataRefType);
    __r as OSErr
}

/// `NewMovieFromUserProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewMovieFromUserProc(m: *mut Movie, flags: INTEGER, dataRefWasChanged: *mut Boolean, getProc: GetMovieUPP, refCon: *mut c_void, defaultDataRef: Handle, dataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromUserProc")] fn NewMovieFromUserProc(m: *mut Movie, flags: INTEGER, dataRefWasChanged: *mut Boolean, getProc: GetMovieUPP, refCon: *mut c_void, defaultDataRef: Handle, dataRefType: OSType) -> u32; }
    let __r = NewMovieFromUserProc(m, flags, dataRefWasChanged, getProc, refCon, defaultDataRef, dataRefType);
    __r as OSErr
}

/// `NewSprite`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewSprite(newSprite: *mut Sprite, itsSpriteWorld: SpriteWorld, idh: ImageDescriptionHandle, imageDataPtr: Ptr, matrix: *mut MatrixRecord, visible: Boolean, layer: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewSprite")] fn NewSprite(newSprite: *mut Sprite, itsSpriteWorld: SpriteWorld, idh: ImageDescriptionHandle, imageDataPtr: Ptr, matrix: *mut MatrixRecord, visible: Boolean, layer: INTEGER) -> u32; }
    let __r = NewSprite(newSprite, itsSpriteWorld, idh, imageDataPtr, matrix, visible, layer);
    __r as OSErr
}

/// `NewSpriteWorld`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewSpriteWorld(newSpriteWorld: *mut SpriteWorld, destination: GWorldPtr, spriteLayer: GWorldPtr, backgroundColor: *mut RGBColor, background: GWorldPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewSpriteWorld")] fn NewSpriteWorld(newSpriteWorld: *mut SpriteWorld, destination: GWorldPtr, spriteLayer: GWorldPtr, backgroundColor: *mut RGBColor, background: GWorldPtr) -> u32; }
    let __r = NewSpriteWorld(newSpriteWorld, destination, spriteLayer, backgroundColor, background);
    __r as OSErr
}

/// `PtInDSequenceData`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PtInDSequenceData(seqID: ImageSequence, data: *mut c_void, dataSize: Size, where_: Point, hit: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PtInDSequenceData")] fn PtInDSequenceData(seqID: ImageSequence, data: *mut c_void, dataSize: Size, where_: Point, hit: *mut Boolean) -> u32; }
    let __r = PtInDSequenceData(seqID, data, dataSize, where_, hit);
    __r as OSErr
}

/// `QTBandwidthRelease`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTBandwidthRelease(bwRef: QTBandwidthReference, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTBandwidthRelease")] fn QTBandwidthRelease(bwRef: QTBandwidthReference, flags: i32) -> u32; }
    let __r = QTBandwidthRelease(bwRef, flags);
    __r as OSErr
}

/// `QTBandwidthRequest`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTBandwidthRequest(priority: i32, callback: QTBandwidthNotificationUPP, refcon: *const c_void, bwRef: *mut QTBandwidthReference, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTBandwidthRequest")] fn QTBandwidthRequest(priority: i32, callback: QTBandwidthNotificationUPP, refcon: *const c_void, bwRef: *mut QTBandwidthReference, flags: i32) -> u32; }
    let __r = QTBandwidthRequest(priority, callback, refcon, bwRef, flags);
    __r as OSErr
}

/// `QTCopyAtom`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTCopyAtom(container: QTAtomContainer, atom: QTAtom, targetContainer: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTCopyAtom")] fn QTCopyAtom(container: QTAtomContainer, atom: QTAtom, targetContainer: *mut QTAtomContainer) -> u32; }
    let __r = QTCopyAtom(container, atom, targetContainer);
    __r as OSErr
}

/// `QTCopyAtomDataToHandle`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTCopyAtomDataToHandle(container: QTAtomContainer, atom: QTAtom, targetHandle: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTCopyAtomDataToHandle")] fn QTCopyAtomDataToHandle(container: QTAtomContainer, atom: QTAtom, targetHandle: Handle) -> u32; }
    let __r = QTCopyAtomDataToHandle(container, atom, targetHandle);
    __r as OSErr
}

/// `QTCopyAtomDataToPtr`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTCopyAtomDataToPtr(container: QTAtomContainer, atom: QTAtom, sizeOrLessOK: Boolean, size: i32, targetPtr: *mut c_void, actualSize: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTCopyAtomDataToPtr")] fn QTCopyAtomDataToPtr(container: QTAtomContainer, atom: QTAtom, sizeOrLessOK: Boolean, size: i32, targetPtr: *mut c_void, actualSize: *mut i32) -> u32; }
    let __r = QTCopyAtomDataToPtr(container, atom, sizeOrLessOK, size, targetPtr, actualSize);
    __r as OSErr
}

/// `QTCountChildrenOfType`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTCountChildrenOfType(container: QTAtomContainer, parentAtom: QTAtom, childType: QTAtomType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTCountChildrenOfType")] fn QTCountChildrenOfType(container: QTAtomContainer, parentAtom: QTAtom, childType: QTAtomType) -> u32; }
    let __r = QTCountChildrenOfType(container, parentAtom, childType);
    __r as INTEGER
}

/// `QTCreateStandardParameterDialog`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTCreateStandardParameterDialog(effectList: QTAtomContainer, parameters: QTAtomContainer, dialogOptions: QTParameterDialogOptions, createdDialog: *mut QTParameterDialog) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTCreateStandardParameterDialog")] fn QTCreateStandardParameterDialog(effectList: QTAtomContainer, parameters: QTAtomContainer, dialogOptions: QTParameterDialogOptions, createdDialog: *mut QTParameterDialog) -> u32; }
    let __r = QTCreateStandardParameterDialog(effectList, parameters, dialogOptions, createdDialog);
    __r as OSErr
}

/// `QTDismissStandardParameterDialog`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTDismissStandardParameterDialog(createdDialog: QTParameterDialog) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTDismissStandardParameterDialog")] fn QTDismissStandardParameterDialog(createdDialog: QTParameterDialog) -> u32; }
    let __r = QTDismissStandardParameterDialog(createdDialog);
    __r as OSErr
}

/// `QTDisposeAtomContainer`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTDisposeAtomContainer(atomData: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTDisposeAtomContainer")] fn QTDisposeAtomContainer(atomData: QTAtomContainer) -> u32; }
    let __r = QTDisposeAtomContainer(atomData);
    __r as OSErr
}

/// `QTDisposeTween`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTDisposeTween(tween: QTTweener) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTDisposeTween")] fn QTDisposeTween(tween: QTTweener) -> u32; }
    let __r = QTDisposeTween(tween);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTFindChildByID`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTFindChildByID")] pub fn QTFindChildByID(container: QTAtomContainer, parentAtom: QTAtom, atomType: QTAtomType, id: QTAtomID, index: *mut INTEGER) -> QTAtom;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTFindChildByIndex`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTFindChildByIndex")] pub fn QTFindChildByIndex(container: QTAtomContainer, parentAtom: QTAtom, atomType: QTAtomType, index: INTEGER, id: *mut QTAtomID) -> QTAtom;
}

/// `QTGetAccessKeys`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetAccessKeys(accessKeyType: *mut Byte, flags: i32, keys: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetAccessKeys")] fn QTGetAccessKeys(accessKeyType: *mut Byte, flags: i32, keys: *mut QTAtomContainer) -> u32; }
    let __r = QTGetAccessKeys(accessKeyType, flags, keys);
    __r as OSErr
}

/// `QTGetAtomDataPtr`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetAtomDataPtr(container: QTAtomContainer, atom: QTAtom, dataSize: *mut i32, atomData: *mut Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetAtomDataPtr")] fn QTGetAtomDataPtr(container: QTAtomContainer, atom: QTAtom, dataSize: *mut i32, atomData: *mut Ptr) -> u32; }
    let __r = QTGetAtomDataPtr(container, atom, dataSize, atomData);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetAtomParent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetAtomParent")] pub fn QTGetAtomParent(container: QTAtomContainer, childAtom: QTAtom) -> QTAtom;
}

/// `QTGetAtomTypeAndID`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetAtomTypeAndID(container: QTAtomContainer, atom: QTAtom, atomType: *mut QTAtomType, id: *mut QTAtomID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetAtomTypeAndID")] fn QTGetAtomTypeAndID(container: QTAtomContainer, atom: QTAtom, atomType: *mut QTAtomType, id: *mut QTAtomID) -> u32; }
    let __r = QTGetAtomTypeAndID(container, atom, atomType, id);
    __r as OSErr
}

/// `QTGetEffectSpeed`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetEffectSpeed(parameters: QTAtomContainer, pFPS: *mut Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetEffectSpeed")] fn QTGetEffectSpeed(parameters: QTAtomContainer, pFPS: *mut Fixed) -> u32; }
    let __r = QTGetEffectSpeed(parameters, pFPS);
    __r as OSErr
}

/// `QTGetEffectsList`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetEffectsList(returnedList: *mut QTAtomContainer, minSources: i32, maxSources: i32, getOptions: QTEffectListOptions) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetEffectsList")] fn QTGetEffectsList(returnedList: *mut QTAtomContainer, minSources: i32, maxSources: i32, getOptions: QTEffectListOptions) -> u32; }
    let __r = QTGetEffectsList(returnedList, minSources, maxSources, getOptions);
    __r as OSErr
}

/// `QTGetFileNameExtension`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetFileNameExtension(fileName: ConstStrFileNameParam, fileType: OSType, extension: *mut OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetFileNameExtension")] fn QTGetFileNameExtension(fileName: ConstStrFileNameParam, fileType: OSType, extension: *mut OSType) -> u32; }
    let __r = QTGetFileNameExtension(fileName, fileType, extension);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetNextChildType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetNextChildType")] pub fn QTGetNextChildType(container: QTAtomContainer, parentAtom: QTAtom, currentChildType: QTAtomType) -> QTAtomType;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetPixMapHandleRowBytes`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixMapHandleRowBytes")] pub fn QTGetPixMapHandleRowBytes(pm: PixMapHandle) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetPixMapPtrRowBytes`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixMapPtrRowBytes")] pub fn QTGetPixMapPtrRowBytes(pm: PixMapPtr) -> i32;
}

/// `QTGetPixelSize`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetPixelSize(PixelFormat: OSType) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixelSize")] fn QTGetPixelSize(PixelFormat: OSType) -> u32; }
    let __r = QTGetPixelSize(PixelFormat);
    __r as INTEGER
}

/// `QTInsertChild`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTInsertChild(container: QTAtomContainer, parentAtom: QTAtom, atomType: QTAtomType, id: QTAtomID, index: INTEGER, dataSize: i32, data: *mut c_void, newAtom: *mut QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTInsertChild")] fn QTInsertChild(container: QTAtomContainer, parentAtom: QTAtom, atomType: QTAtomType, id: QTAtomID, index: INTEGER, dataSize: i32, data: *mut c_void, newAtom: *mut QTAtom) -> u32; }
    let __r = QTInsertChild(container, parentAtom, atomType, id, index, dataSize, data, newAtom);
    __r as OSErr
}

/// `QTInsertChildren`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTInsertChildren(container: QTAtomContainer, parentAtom: QTAtom, childrenContainer: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTInsertChildren")] fn QTInsertChildren(container: QTAtomContainer, parentAtom: QTAtom, childrenContainer: QTAtomContainer) -> u32; }
    let __r = QTInsertChildren(container, parentAtom, childrenContainer);
    __r as OSErr
}

/// `QTIsStandardParameterDialogEvent`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTIsStandardParameterDialogEvent(pEvent: *mut EventRecord, createdDialog: QTParameterDialog) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTIsStandardParameterDialogEvent")] fn QTIsStandardParameterDialogEvent(pEvent: *mut EventRecord, createdDialog: QTParameterDialog) -> u32; }
    let __r = QTIsStandardParameterDialogEvent(pEvent, createdDialog);
    __r as OSErr
}

/// `QTLockContainer`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTLockContainer(container: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTLockContainer")] fn QTLockContainer(container: QTAtomContainer) -> u32; }
    let __r = QTLockContainer(container);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTMIDIGetMIDIPorts`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTMIDIGetMIDIPorts")] pub fn QTMIDIGetMIDIPorts(ci: QTMIDIComponent, inputPorts: *mut QTMIDIPortListHandle, outputPorts: *mut QTMIDIPortListHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTMIDISendMIDI`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTMIDISendMIDI")] pub fn QTMIDISendMIDI(ci: QTMIDIComponent, portIndex: i32, mp: *mut MusicMIDIPacket) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTMIDIUseReceivePort`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTMIDIUseReceivePort")] pub fn QTMIDIUseReceivePort(ci: QTMIDIComponent, portIndex: i32, readHook: MusicMIDIReadHookUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTMIDIUseSendPort`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTMIDIUseSendPort")] pub fn QTMIDIUseSendPort(ci: QTMIDIComponent, portIndex: i32, inUse: i32) -> ComponentResult;
}

/// `QTMovieNeedsTimeTable`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTMovieNeedsTimeTable(theMovie: Movie, needsTimeTable: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTMovieNeedsTimeTable")] fn QTMovieNeedsTimeTable(theMovie: Movie, needsTimeTable: *mut Boolean) -> u32; }
    let __r = QTMovieNeedsTimeTable(theMovie, needsTimeTable);
    __r as OSErr
}

/// `QTNewAlias`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTNewAlias(fss: *const FSSpec, alias: *mut AliasHandle, minimal: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTNewAlias")] fn QTNewAlias(fss: *const FSSpec, alias: *mut AliasHandle, minimal: Boolean) -> u32; }
    let __r = QTNewAlias(fss, alias, minimal);
    __r as OSErr
}

/// `QTNewAtomContainer`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTNewAtomContainer(atomData: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTNewAtomContainer")] fn QTNewAtomContainer(atomData: *mut QTAtomContainer) -> u32; }
    let __r = QTNewAtomContainer(atomData);
    __r as OSErr
}

/// `QTNewGWorld`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTNewGWorld(offscreenGWorld: *mut GWorldPtr, PixelFormat: OSType, boundsRect: *const Rect, cTable: CTabHandle, aGDevice: GDHandle, flags: GWorldFlags) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTNewGWorld")] fn QTNewGWorld(offscreenGWorld: *mut GWorldPtr, PixelFormat: OSType, boundsRect: *const Rect, cTable: CTabHandle, aGDevice: GDHandle, flags: GWorldFlags) -> u32; }
    let __r = QTNewGWorld(offscreenGWorld, PixelFormat, boundsRect, cTable, aGDevice, flags);
    __r as OSErr
}

/// `QTNewGWorldFromPtr`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTNewGWorldFromPtr(gw: *mut GWorldPtr, pixelFormat: OSType, boundsRect: *const Rect, cTable: CTabHandle, aGDevice: GDHandle, flags: GWorldFlags, baseAddr: *mut c_void, rowBytes: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTNewGWorldFromPtr")] fn QTNewGWorldFromPtr(gw: *mut GWorldPtr, pixelFormat: OSType, boundsRect: *const Rect, cTable: CTabHandle, aGDevice: GDHandle, flags: GWorldFlags, baseAddr: *mut c_void, rowBytes: i32) -> u32; }
    let __r = QTNewGWorldFromPtr(gw, pixelFormat, boundsRect, cTable, aGDevice, flags, baseAddr, rowBytes);
    __r as OSErr
}

/// `QTNewTween`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTNewTween(tween: *mut QTTweener, container: QTAtomContainer, tweenAtom: QTAtom, maxTime: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTNewTween")] fn QTNewTween(tween: *mut QTTweener, container: QTAtomContainer, tweenAtom: QTAtom, maxTime: TimeValue) -> u32; }
    let __r = QTNewTween(tween, container, tweenAtom, maxTime);
    __r as OSErr
}

/// `QTNextChildAnyType`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTNextChildAnyType(container: QTAtomContainer, parentAtom: QTAtom, currentChild: QTAtom, nextChild: *mut QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTNextChildAnyType")] fn QTNextChildAnyType(container: QTAtomContainer, parentAtom: QTAtom, currentChild: QTAtom, nextChild: *mut QTAtom) -> u32; }
    let __r = QTNextChildAnyType(container, parentAtom, currentChild, nextChild);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTPhotoDefineHuffmanTable`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTPhotoDefineHuffmanTable")] pub fn QTPhotoDefineHuffmanTable(codec: ComponentInstance, componentNumber: INTEGER, isDC: Boolean, lengthCounts: *mut u8, values: *mut u8) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTPhotoDefineQuantizationTable`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTPhotoDefineQuantizationTable")] pub fn QTPhotoDefineQuantizationTable(codec: ComponentInstance, componentNumber: INTEGER, table: *mut u8) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTPhotoSetRestartInterval`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTPhotoSetRestartInterval")] pub fn QTPhotoSetRestartInterval(codec: ComponentInstance, restartInterval: u16) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTPhotoSetSampling`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTPhotoSetSampling")] pub fn QTPhotoSetSampling(codec: ComponentInstance, yH: INTEGER, yV: INTEGER, cbH: INTEGER, cbV: INTEGER, crH: INTEGER, crV: INTEGER) -> ComponentResult;
}

/// `QTRegisterAccessKey`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTRegisterAccessKey(accessKeyType: *mut Byte, flags: i32, accessKey: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTRegisterAccessKey")] fn QTRegisterAccessKey(accessKeyType: *mut Byte, flags: i32, accessKey: Handle) -> u32; }
    let __r = QTRegisterAccessKey(accessKeyType, flags, accessKey);
    __r as OSErr
}

/// `QTRemoveAtom`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTRemoveAtom(container: QTAtomContainer, atom: QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTRemoveAtom")] fn QTRemoveAtom(container: QTAtomContainer, atom: QTAtom) -> u32; }
    let __r = QTRemoveAtom(container, atom);
    __r as OSErr
}

/// `QTRemoveChildren`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTRemoveChildren(container: QTAtomContainer, atom: QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTRemoveChildren")] fn QTRemoveChildren(container: QTAtomContainer, atom: QTAtom) -> u32; }
    let __r = QTRemoveChildren(container, atom);
    __r as OSErr
}

/// `QTReplaceAtom`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTReplaceAtom(targetContainer: QTAtomContainer, targetAtom: QTAtom, replacementContainer: QTAtomContainer, replacementAtom: QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTReplaceAtom")] fn QTReplaceAtom(targetContainer: QTAtomContainer, targetAtom: QTAtom, replacementContainer: QTAtomContainer, replacementAtom: QTAtom) -> u32; }
    let __r = QTReplaceAtom(targetContainer, targetAtom, replacementContainer, replacementAtom);
    __r as OSErr
}

/// `QTSetAtomData`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetAtomData(container: QTAtomContainer, atom: QTAtom, dataSize: i32, atomData: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetAtomData")] fn QTSetAtomData(container: QTAtomContainer, atom: QTAtom, dataSize: i32, atomData: *mut c_void) -> u32; }
    let __r = QTSetAtomData(container, atom, dataSize, atomData);
    __r as OSErr
}

/// `QTSetAtomID`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetAtomID(container: QTAtomContainer, atom: QTAtom, newID: QTAtomID) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetAtomID")] fn QTSetAtomID(container: QTAtomContainer, atom: QTAtom, newID: QTAtomID) -> u32; }
    let __r = QTSetAtomID(container, atom, newID);
    __r as OSErr
}

/// `QTSetPixMapHandleRowBytes`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetPixMapHandleRowBytes(pm: PixMapHandle, rowBytes: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetPixMapHandleRowBytes")] fn QTSetPixMapHandleRowBytes(pm: PixMapHandle, rowBytes: i32) -> u32; }
    let __r = QTSetPixMapHandleRowBytes(pm, rowBytes);
    __r as OSErr
}

/// `QTSetPixMapPtrRowBytes`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetPixMapPtrRowBytes(pm: PixMapPtr, rowBytes: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetPixMapPtrRowBytes")] fn QTSetPixMapPtrRowBytes(pm: PixMapPtr, rowBytes: i32) -> u32; }
    let __r = QTSetPixMapPtrRowBytes(pm, rowBytes);
    __r as OSErr
}

/// `QTStandardParameterDialogDoAction`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTStandardParameterDialogDoAction(createdDialog: QTParameterDialog, action: i32, params: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTStandardParameterDialogDoAction")] fn QTStandardParameterDialogDoAction(createdDialog: QTParameterDialog, action: i32, params: *mut c_void) -> u32; }
    let __r = QTStandardParameterDialogDoAction(createdDialog, action, params);
    __r as OSErr
}

/// `QTSwapAtoms`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSwapAtoms(container: QTAtomContainer, atom1: QTAtom, atom2: QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSwapAtoms")] fn QTSwapAtoms(container: QTAtomContainer, atom1: QTAtom, atom2: QTAtom) -> u32; }
    let __r = QTSwapAtoms(container, atom1, atom2);
    __r as OSErr
}

/// `QTTextToNativeText`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTTextToNativeText(theText: Handle, encoding: i32, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTTextToNativeText")] fn QTTextToNativeText(theText: Handle, encoding: i32, flags: i32) -> u32; }
    let __r = QTTextToNativeText(theText, encoding, flags);
    __r as OSErr
}

/// `QTUnlockContainer`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTUnlockContainer(container: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTUnlockContainer")] fn QTUnlockContainer(container: QTAtomContainer) -> u32; }
    let __r = QTUnlockContainer(container);
    __r as OSErr
}

/// `QTUnregisterAccessKey`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTUnregisterAccessKey(accessKeyType: *mut Byte, flags: i32, accessKey: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTUnregisterAccessKey")] fn QTUnregisterAccessKey(accessKeyType: *mut Byte, flags: i32, accessKey: Handle) -> u32; }
    let __r = QTUnregisterAccessKey(accessKeyType, flags, accessKey);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTUpdateGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTUpdateGWorld")] pub fn QTUpdateGWorld(offscreenGWorld: *mut GWorldPtr, PixelFormat: OSType, boundsRect: *const Rect, cTable: CTabHandle, aGDevice: GDHandle, flags: GWorldFlags) -> GWorldFlags;
}

/// `QTVRAnglesToCoord`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRAnglesToCoord(qtvr: QTVRInstance, panAngle: f32, tiltAngle: f32, coord: *mut QTVRFloatPoint) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRAnglesToCoord")] fn QTVRAnglesToCoord(qtvr: QTVRInstance, panAngle: f32, tiltAngle: f32, coord: *mut QTVRFloatPoint) -> u32; }
    let __r = QTVRAnglesToCoord(qtvr, panAngle, tiltAngle, coord);
    __r as OSErr
}

/// `QTVRBeginUpdateStream`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRBeginUpdateStream(qtvr: QTVRInstance, imagingMode: QTVRImagingMode) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRBeginUpdateStream")] fn QTVRBeginUpdateStream(qtvr: QTVRInstance, imagingMode: QTVRImagingMode) -> u32; }
    let __r = QTVRBeginUpdateStream(qtvr, imagingMode);
    __r as OSErr
}

/// `QTVRCallInterceptedProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRCallInterceptedProc(qtvr: QTVRInstance, qtvrMsg: *mut QTVRInterceptRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRCallInterceptedProc")] fn QTVRCallInterceptedProc(qtvr: QTVRInstance, qtvrMsg: *mut QTVRInterceptRecord) -> u32; }
    let __r = QTVRCallInterceptedProc(qtvr, qtvrMsg);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRColumnToPan`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRColumnToPan")] pub fn QTVRColumnToPan(qtvr: QTVRInstance, column: INTEGER) -> f32;
}

/// `QTVRCoordToAngles`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRCoordToAngles(qtvr: QTVRInstance, coord: *mut QTVRFloatPoint, panAngle: *mut f32, tiltAngle: *mut f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRCoordToAngles")] fn QTVRCoordToAngles(qtvr: QTVRInstance, coord: *mut QTVRFloatPoint, panAngle: *mut f32, tiltAngle: *mut f32) -> u32; }
    let __r = QTVRCoordToAngles(qtvr, coord, panAngle, tiltAngle);
    __r as OSErr
}

/// `QTVREnableFrameAnimation`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVREnableFrameAnimation(qtvr: QTVRInstance, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVREnableFrameAnimation")] fn QTVREnableFrameAnimation(qtvr: QTVRInstance, enable: Boolean) -> u32; }
    let __r = QTVREnableFrameAnimation(qtvr, enable);
    __r as OSErr
}

/// `QTVREnableHotSpot`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVREnableHotSpot(qtvr: QTVRInstance, enableFlag: UInt32, hotSpotValue: UInt32, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVREnableHotSpot")] fn QTVREnableHotSpot(qtvr: QTVRInstance, enableFlag: UInt32, hotSpotValue: UInt32, enable: Boolean) -> u32; }
    let __r = QTVREnableHotSpot(qtvr, enableFlag, hotSpotValue, enable);
    __r as OSErr
}

/// `QTVREnableTransition`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVREnableTransition(qtvr: QTVRInstance, transitionType: UInt32, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVREnableTransition")] fn QTVREnableTransition(qtvr: QTVRInstance, transitionType: UInt32, enable: Boolean) -> u32; }
    let __r = QTVREnableTransition(qtvr, transitionType, enable);
    __r as OSErr
}

/// `QTVREnableViewAnimation`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVREnableViewAnimation(qtvr: QTVRInstance, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVREnableViewAnimation")] fn QTVREnableViewAnimation(qtvr: QTVRInstance, enable: Boolean) -> u32; }
    let __r = QTVREnableViewAnimation(qtvr, enable);
    __r as OSErr
}

/// `QTVREndUpdateStream`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVREndUpdateStream(qtvr: QTVRInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVREndUpdateStream")] fn QTVREndUpdateStream(qtvr: QTVRInstance) -> u32; }
    let __r = QTVREndUpdateStream(qtvr);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetAngularUnits`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetAngularUnits")] pub fn QTVRGetAngularUnits(qtvr: QTVRInstance) -> QTVRAngularUnits;
}

/// `QTVRGetAnimationSetting`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetAnimationSetting(qtvr: QTVRInstance, setting: QTVRObjectAnimationSetting, enable: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetAnimationSetting")] fn QTVRGetAnimationSetting(qtvr: QTVRInstance, setting: QTVRObjectAnimationSetting, enable: *mut Boolean) -> u32; }
    let __r = QTVRGetAnimationSetting(qtvr, setting, enable);
    __r as OSErr
}

/// `QTVRGetAvailableResolutions`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetAvailableResolutions(qtvr: QTVRInstance, resolutionsMask: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetAvailableResolutions")] fn QTVRGetAvailableResolutions(qtvr: QTVRInstance, resolutionsMask: *mut UInt16) -> u32; }
    let __r = QTVRGetAvailableResolutions(qtvr, resolutionsMask);
    __r as OSErr
}

/// `QTVRGetBackBufferMemInfo`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetBackBufferMemInfo(qtvr: QTVRInstance, geometry: UInt32, resolution: UInt16, cachePixelFormat: UInt32, minCacheBytes: *mut SInt32, suggestedCacheBytes: *mut SInt32, fullCacheBytes: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetBackBufferMemInfo")] fn QTVRGetBackBufferMemInfo(qtvr: QTVRInstance, geometry: UInt32, resolution: UInt16, cachePixelFormat: UInt32, minCacheBytes: *mut SInt32, suggestedCacheBytes: *mut SInt32, fullCacheBytes: *mut SInt32) -> u32; }
    let __r = QTVRGetBackBufferMemInfo(qtvr, geometry, resolution, cachePixelFormat, minCacheBytes, suggestedCacheBytes, fullCacheBytes);
    __r as OSErr
}

/// `QTVRGetBackBufferSettings`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetBackBufferSettings(qtvr: QTVRInstance, geometry: *mut UInt32, resolution: *mut UInt16, cachePixelFormat: *mut UInt32, cacheSize: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetBackBufferSettings")] fn QTVRGetBackBufferSettings(qtvr: QTVRInstance, geometry: *mut UInt32, resolution: *mut UInt16, cachePixelFormat: *mut UInt32, cacheSize: *mut SInt16) -> u32; }
    let __r = QTVRGetBackBufferSettings(qtvr, geometry, resolution, cachePixelFormat, cacheSize);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetConstraintStatus`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetConstraintStatus")] pub fn QTVRGetConstraintStatus(qtvr: QTVRInstance) -> UInt32;
}

/// `QTVRGetConstraints`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetConstraints(qtvr: QTVRInstance, kind: UInt16, minValue: *mut f32, maxValue: *mut f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetConstraints")] fn QTVRGetConstraints(qtvr: QTVRInstance, kind: UInt16, minValue: *mut f32, maxValue: *mut f32) -> u32; }
    let __r = QTVRGetConstraints(qtvr, kind, minValue, maxValue);
    __r as OSErr
}

/// `QTVRGetControlSetting`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetControlSetting(qtvr: QTVRInstance, setting: QTVRControlSetting, enable: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetControlSetting")] fn QTVRGetControlSetting(qtvr: QTVRInstance, setting: QTVRControlSetting, enable: *mut Boolean) -> u32; }
    let __r = QTVRGetControlSetting(qtvr, setting, enable);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetCurrentNodeID`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetCurrentNodeID")] pub fn QTVRGetCurrentNodeID(qtvr: QTVRInstance) -> UInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetCurrentViewDuration`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetCurrentViewDuration")] pub fn QTVRGetCurrentViewDuration(qtvr: QTVRInstance) -> TimeValue;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetFieldOfView`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetFieldOfView")] pub fn QTVRGetFieldOfView(qtvr: QTVRInstance) -> f32;
}

/// `QTVRGetFrameAnimation`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetFrameAnimation(qtvr: QTVRInstance) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetFrameAnimation")] fn QTVRGetFrameAnimation(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRGetFrameAnimation(qtvr);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetFrameRate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetFrameRate")] pub fn QTVRGetFrameRate(qtvr: QTVRInstance) -> f32;
}

/// `QTVRGetHotSpotRegion`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetHotSpotRegion(qtvr: QTVRInstance, hotSpotID: UInt32, hotSpotRegion: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetHotSpotRegion")] fn QTVRGetHotSpotRegion(qtvr: QTVRInstance, hotSpotID: UInt32, hotSpotRegion: RgnHandle) -> u32; }
    let __r = QTVRGetHotSpotRegion(qtvr, hotSpotID, hotSpotRegion);
    __r as OSErr
}

/// `QTVRGetHotSpotType`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetHotSpotType(qtvr: QTVRInstance, hotSpotID: UInt32, hotSpotType: *mut OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetHotSpotType")] fn QTVRGetHotSpotType(qtvr: QTVRInstance, hotSpotID: UInt32, hotSpotType: *mut OSType) -> u32; }
    let __r = QTVRGetHotSpotType(qtvr, hotSpotID, hotSpotType);
    __r as OSErr
}

/// `QTVRGetImagingProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetImagingProperty(qtvr: QTVRInstance, imagingMode: QTVRImagingMode, imagingProperty: UInt32, propertyValue: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetImagingProperty")] fn QTVRGetImagingProperty(qtvr: QTVRInstance, imagingMode: QTVRImagingMode, imagingProperty: UInt32, propertyValue: *mut SInt32) -> u32; }
    let __r = QTVRGetImagingProperty(qtvr, imagingMode, imagingProperty, propertyValue);
    __r as OSErr
}

/// `QTVRGetInteractionProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetInteractionProperty(qtvr: QTVRInstance, property: UInt32, value: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetInteractionProperty")] fn QTVRGetInteractionProperty(qtvr: QTVRInstance, property: UInt32, value: *mut c_void) -> u32; }
    let __r = QTVRGetInteractionProperty(qtvr, property, value);
    __r as OSErr
}

/// `QTVRGetMouseDownTracking`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetMouseDownTracking(qtvr: QTVRInstance) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetMouseDownTracking")] fn QTVRGetMouseDownTracking(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRGetMouseDownTracking(qtvr);
    __r as Boolean
}

/// `QTVRGetMouseOverTracking`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetMouseOverTracking(qtvr: QTVRInstance) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetMouseOverTracking")] fn QTVRGetMouseOverTracking(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRGetMouseOverTracking(qtvr);
    __r as Boolean
}

/// `QTVRGetNodeInfo`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetNodeInfo(qtvr: QTVRInstance, nodeID: UInt32, nodeInfo: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetNodeInfo")] fn QTVRGetNodeInfo(qtvr: QTVRInstance, nodeID: UInt32, nodeInfo: *mut QTAtomContainer) -> u32; }
    let __r = QTVRGetNodeInfo(qtvr, nodeID, nodeInfo);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetNodeType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetNodeType")] pub fn QTVRGetNodeType(qtvr: QTVRInstance, nodeID: UInt32) -> OSType;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetPanAngle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetPanAngle")] pub fn QTVRGetPanAngle(qtvr: QTVRInstance) -> f32;
}

/// `QTVRGetQTVRInstance`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetQTVRInstance(qtvr: *mut QTVRInstance, qtvrTrack: Track, mc: MovieController) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetQTVRInstance")] fn QTVRGetQTVRInstance(qtvr: *mut QTVRInstance, qtvrTrack: Track, mc: MovieController) -> u32; }
    let __r = QTVRGetQTVRInstance(qtvr, qtvrTrack, mc);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetQTVRTrack`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetQTVRTrack")] pub fn QTVRGetQTVRTrack(theMovie: Movie, index: SInt32) -> Track;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetTiltAngle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetTiltAngle")] pub fn QTVRGetTiltAngle(qtvr: QTVRInstance) -> f32;
}

/// `QTVRGetVRWorld`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetVRWorld(qtvr: QTVRInstance, vrWorld: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetVRWorld")] fn QTVRGetVRWorld(qtvr: QTVRInstance, vrWorld: *mut QTAtomContainer) -> u32; }
    let __r = QTVRGetVRWorld(qtvr, vrWorld);
    __r as OSErr
}

/// `QTVRGetViewAnimation`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetViewAnimation(qtvr: QTVRInstance) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewAnimation")] fn QTVRGetViewAnimation(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRGetViewAnimation(qtvr);
    __r as Boolean
}

/// `QTVRGetViewCenter`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetViewCenter(qtvr: QTVRInstance, viewCenter: *mut QTVRFloatPoint) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewCenter")] fn QTVRGetViewCenter(qtvr: QTVRInstance, viewCenter: *mut QTVRFloatPoint) -> u32; }
    let __r = QTVRGetViewCenter(qtvr, viewCenter);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetViewCurrentTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewCurrentTime")] pub fn QTVRGetViewCurrentTime(qtvr: QTVRInstance) -> TimeValue;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetViewRate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewRate")] pub fn QTVRGetViewRate(qtvr: QTVRInstance) -> f32;
}

/// `QTVRGetViewState`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetViewState(qtvr: QTVRInstance, viewStateType: QTVRViewStateType, state: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewState")] fn QTVRGetViewState(qtvr: QTVRInstance, viewStateType: QTVRViewStateType, state: *mut UInt16) -> u32; }
    let __r = QTVRGetViewState(qtvr, viewStateType, state);
    __r as OSErr
}

/// `QTVRGetViewStateCount`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetViewStateCount(qtvr: QTVRInstance) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewStateCount")] fn QTVRGetViewStateCount(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRGetViewStateCount(qtvr);
    __r as UInt16
}

/// `QTVRGetViewingLimits`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetViewingLimits(qtvr: QTVRInstance, kind: UInt16, minValue: *mut f32, maxValue: *mut f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetViewingLimits")] fn QTVRGetViewingLimits(qtvr: QTVRInstance, kind: UInt16, minValue: *mut f32, maxValue: *mut f32) -> u32; }
    let __r = QTVRGetViewingLimits(qtvr, kind, minValue, maxValue);
    __r as OSErr
}

/// `QTVRGetVisible`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetVisible(qtvr: QTVRInstance) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetVisible")] fn QTVRGetVisible(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRGetVisible(qtvr);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetVisibleHotSpots`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetVisibleHotSpots")] pub fn QTVRGetVisibleHotSpots(qtvr: QTVRInstance, hotSpots: Handle) -> UInt32;
}

/// `QTVRGoToNodeID`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGoToNodeID(qtvr: QTVRInstance, nodeID: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGoToNodeID")] fn QTVRGoToNodeID(qtvr: QTVRInstance, nodeID: UInt32) -> u32; }
    let __r = QTVRGoToNodeID(qtvr, nodeID);
    __r as OSErr
}

/// `QTVRInstallInterceptProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRInstallInterceptProc(qtvr: QTVRInstance, selector: QTVRProcSelector, interceptProc: QTVRInterceptUPP, refCon: SInt32, flags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRInstallInterceptProc")] fn QTVRInstallInterceptProc(qtvr: QTVRInstance, selector: QTVRProcSelector, interceptProc: QTVRInterceptUPP, refCon: SInt32, flags: UInt32) -> u32; }
    let __r = QTVRInstallInterceptProc(qtvr, selector, interceptProc, refCon, flags);
    __r as OSErr
}

/// `QTVRMouseDown`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseDown(qtvr: QTVRInstance, pt: Point, when: UInt32, modifiers: UInt16, hotSpotID: *mut UInt32, w: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseDown")] fn QTVRMouseDown(qtvr: QTVRInstance, pt: Point, when: UInt32, modifiers: UInt16, hotSpotID: *mut UInt32, w: WindowPtr) -> u32; }
    let __r = QTVRMouseDown(qtvr, pt, when, modifiers, hotSpotID, w);
    __r as OSErr
}

/// `QTVRMouseEnter`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseEnter(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseEnter")] fn QTVRMouseEnter(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> u32; }
    let __r = QTVRMouseEnter(qtvr, pt, hotSpotID, w);
    __r as OSErr
}

/// `QTVRMouseLeave`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseLeave(qtvr: QTVRInstance, pt: Point, w: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseLeave")] fn QTVRMouseLeave(qtvr: QTVRInstance, pt: Point, w: WindowPtr) -> u32; }
    let __r = QTVRMouseLeave(qtvr, pt, w);
    __r as OSErr
}

/// `QTVRMouseStillDown`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseStillDown(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseStillDown")] fn QTVRMouseStillDown(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> u32; }
    let __r = QTVRMouseStillDown(qtvr, pt, hotSpotID, w);
    __r as OSErr
}

/// `QTVRMouseStillDownExtended`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseStillDownExtended(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr, when: UInt32, modifiers: UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseStillDownExtended")] fn QTVRMouseStillDownExtended(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr, when: UInt32, modifiers: UInt16) -> u32; }
    let __r = QTVRMouseStillDownExtended(qtvr, pt, hotSpotID, w, when, modifiers);
    __r as OSErr
}

/// `QTVRMouseUp`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseUp(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseUp")] fn QTVRMouseUp(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> u32; }
    let __r = QTVRMouseUp(qtvr, pt, hotSpotID, w);
    __r as OSErr
}

/// `QTVRMouseUpExtended`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseUpExtended(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr, when: UInt32, modifiers: UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseUpExtended")] fn QTVRMouseUpExtended(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr, when: UInt32, modifiers: UInt16) -> u32; }
    let __r = QTVRMouseUpExtended(qtvr, pt, hotSpotID, w, when, modifiers);
    __r as OSErr
}

/// `QTVRMouseWithin`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRMouseWithin(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRMouseWithin")] fn QTVRMouseWithin(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32, w: WindowPtr) -> u32; }
    let __r = QTVRMouseWithin(qtvr, pt, hotSpotID, w);
    __r as OSErr
}

/// `QTVRNudge`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRNudge(qtvr: QTVRInstance, direction: QTVRNudgeControl) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRNudge")] fn QTVRNudge(qtvr: QTVRInstance, direction: QTVRNudgeControl) -> u32; }
    let __r = QTVRNudge(qtvr, direction);
    __r as OSErr
}

/// `QTVRPanToColumn`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRPanToColumn(qtvr: QTVRInstance, panAngle: f32) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRPanToColumn")] fn QTVRPanToColumn(qtvr: QTVRInstance, panAngle: f32) -> u32; }
    let __r = QTVRPanToColumn(qtvr, panAngle);
    __r as INTEGER
}

/// `QTVRPtToAngles`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRPtToAngles(qtvr: QTVRInstance, pt: Point, panAngle: *mut f32, tiltAngle: *mut f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRPtToAngles")] fn QTVRPtToAngles(qtvr: QTVRInstance, pt: Point, panAngle: *mut f32, tiltAngle: *mut f32) -> u32; }
    let __r = QTVRPtToAngles(qtvr, pt, panAngle, tiltAngle);
    __r as OSErr
}

/// `QTVRPtToHotSpotID`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRPtToHotSpotID(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRPtToHotSpotID")] fn QTVRPtToHotSpotID(qtvr: QTVRInstance, pt: Point, hotSpotID: *mut UInt32) -> u32; }
    let __r = QTVRPtToHotSpotID(qtvr, pt, hotSpotID);
    __r as OSErr
}

/// `QTVRRefreshBackBuffer`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRRefreshBackBuffer(qtvr: QTVRInstance, flags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRRefreshBackBuffer")] fn QTVRRefreshBackBuffer(qtvr: QTVRInstance, flags: UInt32) -> u32; }
    let __r = QTVRRefreshBackBuffer(qtvr, flags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRRowToTilt`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRRowToTilt")] pub fn QTVRRowToTilt(qtvr: QTVRInstance, row: INTEGER) -> f32;
}

/// `QTVRSetAngularUnits`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetAngularUnits(qtvr: QTVRInstance, units: QTVRAngularUnits) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetAngularUnits")] fn QTVRSetAngularUnits(qtvr: QTVRInstance, units: QTVRAngularUnits) -> u32; }
    let __r = QTVRSetAngularUnits(qtvr, units);
    __r as OSErr
}

/// `QTVRSetAnimationSetting`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetAnimationSetting(qtvr: QTVRInstance, setting: QTVRObjectAnimationSetting, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetAnimationSetting")] fn QTVRSetAnimationSetting(qtvr: QTVRInstance, setting: QTVRObjectAnimationSetting, enable: Boolean) -> u32; }
    let __r = QTVRSetAnimationSetting(qtvr, setting, enable);
    __r as OSErr
}

/// `QTVRSetBackBufferPrefs`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetBackBufferPrefs(qtvr: QTVRInstance, geometry: UInt32, resolution: UInt16, cachePixelFormat: UInt32, cacheSize: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetBackBufferPrefs")] fn QTVRSetBackBufferPrefs(qtvr: QTVRInstance, geometry: UInt32, resolution: UInt16, cachePixelFormat: UInt32, cacheSize: SInt16) -> u32; }
    let __r = QTVRSetBackBufferPrefs(qtvr, geometry, resolution, cachePixelFormat, cacheSize);
    __r as OSErr
}

/// `QTVRSetConstraints`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetConstraints(qtvr: QTVRInstance, kind: UInt16, minValue: f32, maxValue: f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetConstraints")] fn QTVRSetConstraints(qtvr: QTVRInstance, kind: UInt16, minValue: f32, maxValue: f32) -> u32; }
    let __r = QTVRSetConstraints(qtvr, kind, minValue, maxValue);
    __r as OSErr
}

/// `QTVRSetControlSetting`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetControlSetting(qtvr: QTVRInstance, setting: QTVRControlSetting, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetControlSetting")] fn QTVRSetControlSetting(qtvr: QTVRInstance, setting: QTVRControlSetting, enable: Boolean) -> u32; }
    let __r = QTVRSetControlSetting(qtvr, setting, enable);
    __r as OSErr
}

/// `QTVRSetEnteringNodeProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetEnteringNodeProc(qtvr: QTVRInstance, enteringNodeProc: QTVREnteringNodeUPP, refCon: SInt32, flags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetEnteringNodeProc")] fn QTVRSetEnteringNodeProc(qtvr: QTVRInstance, enteringNodeProc: QTVREnteringNodeUPP, refCon: SInt32, flags: UInt32) -> u32; }
    let __r = QTVRSetEnteringNodeProc(qtvr, enteringNodeProc, refCon, flags);
    __r as OSErr
}

/// `QTVRSetFieldOfView`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetFieldOfView(qtvr: QTVRInstance, fieldOfView: f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetFieldOfView")] fn QTVRSetFieldOfView(qtvr: QTVRInstance, fieldOfView: f32) -> u32; }
    let __r = QTVRSetFieldOfView(qtvr, fieldOfView);
    __r as OSErr
}

/// `QTVRSetFrameRate`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetFrameRate(qtvr: QTVRInstance, rate: f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetFrameRate")] fn QTVRSetFrameRate(qtvr: QTVRInstance, rate: f32) -> u32; }
    let __r = QTVRSetFrameRate(qtvr, rate);
    __r as OSErr
}

/// `QTVRSetImagingProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetImagingProperty(qtvr: QTVRInstance, imagingMode: QTVRImagingMode, imagingProperty: UInt32, propertyValue: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetImagingProperty")] fn QTVRSetImagingProperty(qtvr: QTVRInstance, imagingMode: QTVRImagingMode, imagingProperty: UInt32, propertyValue: SInt32) -> u32; }
    let __r = QTVRSetImagingProperty(qtvr, imagingMode, imagingProperty, propertyValue);
    __r as OSErr
}

/// `QTVRSetInteractionProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetInteractionProperty(qtvr: QTVRInstance, property: UInt32, value: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetInteractionProperty")] fn QTVRSetInteractionProperty(qtvr: QTVRInstance, property: UInt32, value: *mut c_void) -> u32; }
    let __r = QTVRSetInteractionProperty(qtvr, property, value);
    __r as OSErr
}

/// `QTVRSetLeavingNodeProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetLeavingNodeProc(qtvr: QTVRInstance, leavingNodeProc: QTVRLeavingNodeUPP, refCon: SInt32, flags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetLeavingNodeProc")] fn QTVRSetLeavingNodeProc(qtvr: QTVRInstance, leavingNodeProc: QTVRLeavingNodeUPP, refCon: SInt32, flags: UInt32) -> u32; }
    let __r = QTVRSetLeavingNodeProc(qtvr, leavingNodeProc, refCon, flags);
    __r as OSErr
}

/// `QTVRSetMouseDownTracking`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetMouseDownTracking(qtvr: QTVRInstance, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetMouseDownTracking")] fn QTVRSetMouseDownTracking(qtvr: QTVRInstance, enable: Boolean) -> u32; }
    let __r = QTVRSetMouseDownTracking(qtvr, enable);
    __r as OSErr
}

/// `QTVRSetMouseOverHotSpotProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetMouseOverHotSpotProc(qtvr: QTVRInstance, mouseOverHotSpotProc: QTVRMouseOverHotSpotUPP, refCon: SInt32, flags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetMouseOverHotSpotProc")] fn QTVRSetMouseOverHotSpotProc(qtvr: QTVRInstance, mouseOverHotSpotProc: QTVRMouseOverHotSpotUPP, refCon: SInt32, flags: UInt32) -> u32; }
    let __r = QTVRSetMouseOverHotSpotProc(qtvr, mouseOverHotSpotProc, refCon, flags);
    __r as OSErr
}

/// `QTVRSetMouseOverTracking`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetMouseOverTracking(qtvr: QTVRInstance, enable: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetMouseOverTracking")] fn QTVRSetMouseOverTracking(qtvr: QTVRInstance, enable: Boolean) -> u32; }
    let __r = QTVRSetMouseOverTracking(qtvr, enable);
    __r as OSErr
}

/// `QTVRSetPanAngle`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetPanAngle(qtvr: QTVRInstance, panAngle: f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetPanAngle")] fn QTVRSetPanAngle(qtvr: QTVRInstance, panAngle: f32) -> u32; }
    let __r = QTVRSetPanAngle(qtvr, panAngle);
    __r as OSErr
}

/// `QTVRSetPrescreenImagingCompleteProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetPrescreenImagingCompleteProc(qtvr: QTVRInstance, imagingCompleteProc: ImagingCompleteUPP, refCon: SInt32, flags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetPrescreenImagingCompleteProc")] fn QTVRSetPrescreenImagingCompleteProc(qtvr: QTVRInstance, imagingCompleteProc: ImagingCompleteUPP, refCon: SInt32, flags: UInt32) -> u32; }
    let __r = QTVRSetPrescreenImagingCompleteProc(qtvr, imagingCompleteProc, refCon, flags);
    __r as OSErr
}

/// `QTVRSetTiltAngle`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetTiltAngle(qtvr: QTVRInstance, tiltAngle: f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetTiltAngle")] fn QTVRSetTiltAngle(qtvr: QTVRInstance, tiltAngle: f32) -> u32; }
    let __r = QTVRSetTiltAngle(qtvr, tiltAngle);
    __r as OSErr
}

/// `QTVRSetTransitionProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetTransitionProperty(qtvr: QTVRInstance, transitionType: UInt32, transitionProperty: UInt32, transitionValue: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetTransitionProperty")] fn QTVRSetTransitionProperty(qtvr: QTVRInstance, transitionType: UInt32, transitionProperty: UInt32, transitionValue: SInt32) -> u32; }
    let __r = QTVRSetTransitionProperty(qtvr, transitionType, transitionProperty, transitionValue);
    __r as OSErr
}

/// `QTVRSetViewCenter`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetViewCenter(qtvr: QTVRInstance, viewCenter: *const QTVRFloatPoint) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetViewCenter")] fn QTVRSetViewCenter(qtvr: QTVRInstance, viewCenter: *const QTVRFloatPoint) -> u32; }
    let __r = QTVRSetViewCenter(qtvr, viewCenter);
    __r as OSErr
}

/// `QTVRSetViewCurrentTime`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetViewCurrentTime(qtvr: QTVRInstance, time: TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetViewCurrentTime")] fn QTVRSetViewCurrentTime(qtvr: QTVRInstance, time: TimeValue) -> u32; }
    let __r = QTVRSetViewCurrentTime(qtvr, time);
    __r as OSErr
}

/// `QTVRSetViewRate`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetViewRate(qtvr: QTVRInstance, rate: f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetViewRate")] fn QTVRSetViewRate(qtvr: QTVRInstance, rate: f32) -> u32; }
    let __r = QTVRSetViewRate(qtvr, rate);
    __r as OSErr
}

/// `QTVRSetViewState`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetViewState(qtvr: QTVRInstance, viewStateType: QTVRViewStateType, state: UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetViewState")] fn QTVRSetViewState(qtvr: QTVRInstance, viewStateType: QTVRViewStateType, state: UInt16) -> u32; }
    let __r = QTVRSetViewState(qtvr, viewStateType, state);
    __r as OSErr
}

/// `QTVRSetVisible`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetVisible(qtvr: QTVRInstance, visible: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetVisible")] fn QTVRSetVisible(qtvr: QTVRInstance, visible: Boolean) -> u32; }
    let __r = QTVRSetVisible(qtvr, visible);
    __r as OSErr
}

/// `QTVRShowDefaultView`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRShowDefaultView(qtvr: QTVRInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRShowDefaultView")] fn QTVRShowDefaultView(qtvr: QTVRInstance) -> u32; }
    let __r = QTVRShowDefaultView(qtvr);
    __r as OSErr
}

/// `QTVRTiltToRow`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRTiltToRow(qtvr: QTVRInstance, tiltAngle: f32) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRTiltToRow")] fn QTVRTiltToRow(qtvr: QTVRInstance, tiltAngle: f32) -> u32; }
    let __r = QTVRTiltToRow(qtvr, tiltAngle);
    __r as INTEGER
}

/// `QTVRTriggerHotSpot`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRTriggerHotSpot(qtvr: QTVRInstance, hotSpotID: UInt32, nodeInfo: QTAtomContainer, selectedAtom: QTAtom) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRTriggerHotSpot")] fn QTVRTriggerHotSpot(qtvr: QTVRInstance, hotSpotID: UInt32, nodeInfo: QTAtomContainer, selectedAtom: QTAtom) -> u32; }
    let __r = QTVRTriggerHotSpot(qtvr, hotSpotID, nodeInfo, selectedAtom);
    __r as OSErr
}

/// `QTVRUpdate`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRUpdate(qtvr: QTVRInstance, imagingMode: QTVRImagingMode) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRUpdate")] fn QTVRUpdate(qtvr: QTVRInstance, imagingMode: QTVRImagingMode) -> u32; }
    let __r = QTVRUpdate(qtvr, imagingMode);
    __r as OSErr
}

/// `QTVRWrapAndConstrain`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRWrapAndConstrain(qtvr: QTVRInstance, kind: INTEGER, value: f32, result: *mut f32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRWrapAndConstrain")] fn QTVRWrapAndConstrain(qtvr: QTVRInstance, kind: INTEGER, value: f32, result: *mut f32) -> u32; }
    let __r = QTVRWrapAndConstrain(qtvr, kind, value, result);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputBegin`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputBegin")] pub fn QTVideoOutputBegin(vo: QTVideoOutputComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputCustomConfigureDisplay`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputCustomConfigureDisplay")] pub fn QTVideoOutputCustomConfigureDisplay(vo: QTVideoOutputComponent, filter: ModalFilterUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputEnd`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputEnd")] pub fn QTVideoOutputEnd(vo: QTVideoOutputComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetClientName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetClientName")] pub fn QTVideoOutputGetClientName(vo: QTVideoOutputComponent, str: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetClock`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetClock")] pub fn QTVideoOutputGetClock(vo: QTVideoOutputComponent, clock: *mut ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetCurrentClientName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetCurrentClientName")] pub fn QTVideoOutputGetCurrentClientName(vo: QTVideoOutputComponent, str: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetDisplayMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetDisplayMode")] pub fn QTVideoOutputGetDisplayMode(vo: QTVideoOutputComponent, displayModeID: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetDisplayModeList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetDisplayModeList")] pub fn QTVideoOutputGetDisplayModeList(vo: QTVideoOutputComponent, outputs: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetGWorld")] pub fn QTVideoOutputGetGWorld(vo: QTVideoOutputComponent, gw: *mut GWorldPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetGWorldParameters`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetGWorldParameters")] pub fn QTVideoOutputGetGWorldParameters(vo: QTVideoOutputComponent, baseAddr: *mut Ptr, rowBytes: *mut i32, colorTable: *mut CTabHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetIndSoundOutput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetIndSoundOutput")] pub fn QTVideoOutputGetIndSoundOutput(vo: QTVideoOutputComponent, index: i32, outputComponent: *mut Component) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputRestoreState`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputRestoreState")] pub fn QTVideoOutputRestoreState(vo: QTVideoOutputComponent, state: QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputSaveState`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputSaveState")] pub fn QTVideoOutputSaveState(vo: QTVideoOutputComponent, state: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputSetClientName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputSetClientName")] pub fn QTVideoOutputSetClientName(vo: QTVideoOutputComponent, str: ConstStr255Param) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputSetDisplayMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputSetDisplayMode")] pub fn QTVideoOutputSetDisplayMode(vo: QTVideoOutputComponent, displayModeID: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputSetEchoPort`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputSetEchoPort")] pub fn QTVideoOutputSetEchoPort(vo: QTVideoOutputComponent, echoPort: CGrafPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPDoUserDialog`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPDoUserDialog")] pub fn RTPMPDoUserDialog(rtpm: RTPMediaPacketizer, inFilterUPP: ModalFilterUPP, canceled: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPFlush`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPFlush")] pub fn RTPMPFlush(rtpm: RTPMediaPacketizer, inFlags: SInt32, outFlags: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetInfo")] pub fn RTPMPGetInfo(rtpm: RTPMediaPacketizer, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetMaxPacketDuration`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetMaxPacketDuration")] pub fn RTPMPGetMaxPacketDuration(rtpm: RTPMediaPacketizer, outMaxPacketDuration: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetMaxPacketSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetMaxPacketSize")] pub fn RTPMPGetMaxPacketSize(rtpm: RTPMediaPacketizer, outMaxPacketSize: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetMediaType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetMediaType")] pub fn RTPMPGetMediaType(rtpm: RTPMediaPacketizer, outMediaType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetPacketBuilder`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetPacketBuilder")] pub fn RTPMPGetPacketBuilder(rtpm: RTPMediaPacketizer, outPacketBuilder: *mut ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetSettingsAsText`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetSettingsAsText")] pub fn RTPMPGetSettingsAsText(rtpm: RTPMediaPacketizer, text: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetSettingsIntoAtomContainerAtAtom`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetSettingsIntoAtomContainerAtAtom")] pub fn RTPMPGetSettingsIntoAtomContainerAtAtom(rtpm: RTPMediaPacketizer, inOutContainer: QTAtomContainer, inParentAtom: QTAtom) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetTimeBase`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetTimeBase")] pub fn RTPMPGetTimeBase(rtpm: RTPMediaPacketizer, outTimeBase: *mut TimeBase) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPGetTimeScale`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPGetTimeScale")] pub fn RTPMPGetTimeScale(rtpm: RTPMediaPacketizer, outTimeScale: *mut TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPHasCharacteristic`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPHasCharacteristic")] pub fn RTPMPHasCharacteristic(rtpm: RTPMediaPacketizer, inSelector: OSType, outHasIt: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPIdle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPIdle")] pub fn RTPMPIdle(rtpm: RTPMediaPacketizer, inFlags: SInt32, outFlags: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPInitialize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPInitialize")] pub fn RTPMPInitialize(rtpm: RTPMediaPacketizer, inFlags: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPPreflightMedia`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPPreflightMedia")] pub fn RTPMPPreflightMedia(rtpm: RTPMediaPacketizer, inMediaType: OSType, inSampleDescription: SampleDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPReset`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPReset")] pub fn RTPMPReset(rtpm: RTPMediaPacketizer, inFlags: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetInfo")] pub fn RTPMPSetInfo(rtpm: RTPMediaPacketizer, inSelector: OSType, ioParams: *const c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetMaxPacketDuration`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetMaxPacketDuration")] pub fn RTPMPSetMaxPacketDuration(rtpm: RTPMediaPacketizer, inMaxPacketDuration: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetMaxPacketSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetMaxPacketSize")] pub fn RTPMPSetMaxPacketSize(rtpm: RTPMediaPacketizer, inMaxPacketSize: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetMediaType`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetMediaType")] pub fn RTPMPSetMediaType(rtpm: RTPMediaPacketizer, inMediaType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetPacketBuilder`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetPacketBuilder")] pub fn RTPMPSetPacketBuilder(rtpm: RTPMediaPacketizer, inPacketBuilder: ComponentInstance) -> ComponentResult;
}
