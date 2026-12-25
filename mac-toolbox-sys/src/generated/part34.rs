#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetSampleData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetSampleData")] pub fn RTPMPSetSampleData(rtpm: RTPMediaPacketizer, inSampleData: *const RTPMPSampleDataParams, outFlags: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetSettingsFromAtomContainerAtAtom`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetSettingsFromAtomContainerAtAtom")] pub fn RTPMPSetSettingsFromAtomContainerAtAtom(rtpm: RTPMediaPacketizer, inContainer: QTAtomContainer, inParentAtom: QTAtom) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetTimeBase`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetTimeBase")] pub fn RTPMPSetTimeBase(rtpm: RTPMediaPacketizer, inTimeBase: TimeBase) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPMPSetTimeScale`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPMPSetTimeScale")] pub fn RTPMPSetTimeScale(rtpm: RTPMediaPacketizer, inTimeScale: TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBAddPacketLiteralData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBAddPacketLiteralData")] pub fn RTPPBAddPacketLiteralData(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inData: *mut UInt8, inDataLength: UInt32, outDataRef: *mut RTPPacketRepeatedDataRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBAddPacketRepeatedData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBAddPacketRepeatedData")] pub fn RTPPBAddPacketRepeatedData(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inDataRef: RTPPacketRepeatedDataRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBAddPacketSampleData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBAddPacketSampleData")] pub fn RTPPBAddPacketSampleData(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inSampleDataParams: *mut RTPMPSampleDataParams, inSampleOffset: UInt32, inSampleDataLength: UInt32, outDataRef: *mut RTPPacketRepeatedDataRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBBeginPacket`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBBeginPacket")] pub fn RTPPBBeginPacket(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacketMediaDataLength: UInt32, outPacket: *mut RTPPacketRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBBeginPacketGroup`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBBeginPacketGroup")] pub fn RTPPBBeginPacketGroup(rtpb: RTPPacketBuilder, inFlags: SInt32, inTimeStamp: UInt32, outPacketGroup: *mut RTPPacketGroupRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBEndPacket`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBEndPacket")] pub fn RTPPBEndPacket(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef, inPacket: RTPPacketRef, inTimeOffset: UInt32, inDuration: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBEndPacketGroup`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBEndPacketGroup")] pub fn RTPPBEndPacketGroup(rtpb: RTPPacketBuilder, inFlags: SInt32, inPacketGroup: RTPPacketGroupRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPPBReleaseRepeatedData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPPBReleaseRepeatedData")] pub fn RTPPBReleaseRepeatedData(rtpb: RTPPacketBuilder, inDataRef: RTPPacketRepeatedDataRef) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmGetCapabilities`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmGetCapabilities")] pub fn RTPRssmGetCapabilities(rtpr: RTPReassembler, outFlags: *mut SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmGetInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmGetInfo")] pub fn RTPRssmGetInfo(rtpr: RTPReassembler, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmGetPayloadHeaderLength`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmGetPayloadHeaderLength")] pub fn RTPRssmGetPayloadHeaderLength(rtpr: RTPReassembler, outPayloadHeaderLength: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmGetTimeScale`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmGetTimeScale")] pub fn RTPRssmGetTimeScale(rtpr: RTPReassembler, outSHTimeScale: *mut TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmHasCharacteristic`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmHasCharacteristic")] pub fn RTPRssmHasCharacteristic(rtpr: RTPReassembler, inCharacteristic: OSType, outHasIt: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmInitialize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmInitialize")] pub fn RTPRssmInitialize(rtpr: RTPReassembler, inInitParams: *mut RTPRssmInitParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmNewStreamHandler`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmNewStreamHandler")] pub fn RTPRssmNewStreamHandler(rtpr: RTPReassembler, inSHType: OSType, inSampleDescription: SampleDescriptionHandle, inSHTimeScale: TimeScale, outHandler: *mut ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmReset`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmReset")] pub fn RTPRssmReset(rtpr: RTPReassembler, inFlags: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSendLostChunk`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSendLostChunk")] pub fn RTPRssmSendLostChunk(rtpr: RTPReassembler, inChunkPresentationTime: *const TimeValue64) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSendStreamHandlerChanged`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSendStreamHandlerChanged")] pub fn RTPRssmSendStreamHandlerChanged(rtpr: RTPReassembler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSetCapabilities`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSetCapabilities")] pub fn RTPRssmSetCapabilities(rtpr: RTPReassembler, inFlags: SInt32, inFlagsMask: SInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSetInfo`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSetInfo")] pub fn RTPRssmSetInfo(rtpr: RTPReassembler, inSelector: OSType, ioParams: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSetPayloadHeaderLength`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSetPayloadHeaderLength")] pub fn RTPRssmSetPayloadHeaderLength(rtpr: RTPReassembler, inPayloadHeaderLength: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSetSampleDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSetSampleDescription")] pub fn RTPRssmSetSampleDescription(rtpr: RTPReassembler, inSampleDescription: SampleDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RTPRssmSetTimeScale`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RTPRssmSetTimeScale")] pub fn RTPRssmSetTimeScale(rtpr: RTPReassembler, inSHTimeScale: TimeScale) -> ComponentResult;
}

/// `RemoveMovieExecuteWiredActionsProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveMovieExecuteWiredActionsProc(theMovie: Movie, proc: MovieExecuteWiredActionsUPP, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveMovieExecuteWiredActionsProc")] fn RemoveMovieExecuteWiredActionsProc(theMovie: Movie, proc: MovieExecuteWiredActionsUPP, refCon: *mut c_void) -> u32; }
    let __r = RemoveMovieExecuteWiredActionsProc(theMovie, proc, refCon);
    __r as OSErr
}

/// `RemoveSoundDescriptionExtension`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn RemoveSoundDescriptionExtension(desc: SoundDescriptionHandle, idType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveSoundDescriptionExtension")] fn RemoveSoundDescriptionExtension(desc: SoundDescriptionHandle, idType: OSType) -> u32; }
    let __r = RemoveSoundDescriptionExtension(desc, idType);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCGetCompressFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCGetCompressFlags")] pub fn SCGetCompressFlags(ci: ComponentInstance, flags: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCGetCompressionExtended`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCGetCompressionExtended")] pub fn SCGetCompressionExtended(ci: ComponentInstance, params: *mut SCParams, where_: Point, filterProc: SCModalFilterUPP, hookProc: SCModalHookUPP, refcon: i32, customName: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCGetSettingsAsAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCGetSettingsAsAtomContainer")] pub fn SCGetSettingsAsAtomContainer(ci: ComponentInstance, settings: *mut QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCGetSettingsAsText`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCGetSettingsAsText")] pub fn SCGetSettingsAsText(ci: ComponentInstance, text: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCSetCompressFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSetCompressFlags")] pub fn SCSetCompressFlags(ci: ComponentInstance, flags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCSetSettingsFromAtomContainer`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCSetSettingsFromAtomContainer")] pub fn SCSetSettingsFromAtomContainer(ci: ComponentInstance, settings: QTAtomContainer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAddExtendedFrameReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAddExtendedFrameReference")] pub fn SGAddExtendedFrameReference(s: SeqGrabComponent, frameInfo: SeqGrabExtendedFrameInfoPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAddExtendedMovieData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAddExtendedMovieData")] pub fn SGAddExtendedMovieData(s: SeqGrabComponent, c: SGChannel, p: Ptr, len: i32, offset: *mut wide, chRefCon: i32, time: TimeValue, writeType: INTEGER, whichOutput: *mut SGOutput) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGAddOutputDataRefToMedia`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGAddOutputDataRefToMedia")] pub fn SGAddOutputDataRefToMedia(s: SeqGrabComponent, sgOut: SGOutput, theMedia: Media, desc: SampleDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelGetCodecSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelGetCodecSettings")] pub fn SGChannelGetCodecSettings(c: SGChannel, settings: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelGetDataSourceName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelGetDataSourceName")] pub fn SGChannelGetDataSourceName(c: SGChannel, name: *mut Byte, scriptTag: *mut ScriptCode) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelGetRequestedDataRate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelGetRequestedDataRate")] pub fn SGChannelGetRequestedDataRate(c: SGChannel, bytesPerSecond: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelPutPicture`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelPutPicture")] pub fn SGChannelPutPicture(c: SGChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelSetCodecSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelSetCodecSettings")] pub fn SGChannelSetCodecSettings(c: SGChannel, settings: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelSetDataSourceName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelSetDataSourceName")] pub fn SGChannelSetDataSourceName(c: SGChannel, name: ConstStr255Param, scriptTag: ScriptCode) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGChannelSetRequestedDataRate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGChannelSetRequestedDataRate")] pub fn SGChannelSetRequestedDataRate(c: SGChannel, bytesPerSecond: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGDisposeOutput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGDisposeOutput")] pub fn SGDisposeOutput(s: SeqGrabComponent, sgOut: SGOutput) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetAdditionalSoundRates`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetAdditionalSoundRates")] pub fn SGGetAdditionalSoundRates(c: SGChannel, rates: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetChannelTimeBase`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetChannelTimeBase")] pub fn SGGetChannelTimeBase(c: SGChannel, tb: *mut TimeBase) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetDataOutputStorageSpaceRemaining`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetDataOutputStorageSpaceRemaining")] pub fn SGGetDataOutputStorageSpaceRemaining(s: SeqGrabComponent, sgOut: SGOutput, space: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetDataRef")] pub fn SGGetDataRef(s: SeqGrabComponent, dataRef: *mut Handle, dataRefType: *mut OSType, whereFlags: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetInstrument")] pub fn SGGetInstrument(c: SGChannel, td: *mut ToneDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetMode")] pub fn SGGetMode(s: SeqGrabComponent, previewMode: *mut Boolean, recordMode: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetNextExtendedFrameReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetNextExtendedFrameReference")] pub fn SGGetNextExtendedFrameReference(s: SeqGrabComponent, frameInfo: SeqGrabExtendedFrameInfoPtr, frameDuration: *mut TimeValue, frameNumber: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetOutputDataReference`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetOutputDataReference")] pub fn SGGetOutputDataReference(s: SeqGrabComponent, sgOut: SGOutput, dataRef: *mut Handle, dataRefType: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetOutputMaximumOffset`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetOutputMaximumOffset")] pub fn SGGetOutputMaximumOffset(s: SeqGrabComponent, sgOut: SGOutput, maxOffset: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetOutputNextOutput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetOutputNextOutput")] pub fn SGGetOutputNextOutput(s: SeqGrabComponent, sgOut: SGOutput, nextOut: *mut SGOutput) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetPreferredPacketSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetPreferredPacketSize")] pub fn SGGetPreferredPacketSize(c: SGChannel, preferredPacketSizeInBytes: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetTextReturnToSpaceValue`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetTextReturnToSpaceValue")] pub fn SGGetTextReturnToSpaceValue(c: SGChannel, rettospace: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetUserVideoCompressorList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetUserVideoCompressorList")] pub fn SGGetUserVideoCompressorList(c: SGChannel, compressorTypes: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGHandleUpdateEvent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGHandleUpdateEvent")] pub fn SGHandleUpdateEvent(s: SeqGrabComponent, event: *const EventRecord, handled: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGNewOutput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGNewOutput")] pub fn SGNewOutput(s: SeqGrabComponent, dataRef: Handle, dataRefType: OSType, whereFlags: i32, sgOut: *mut SGOutput) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelGetTitle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelGetTitle")] pub fn SGPanelGetTitle(s: SeqGrabComponent, title: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelSetEventFilter`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelSetEventFilter")] pub fn SGPanelSetEventFilter(s: SeqGrabComponent, proc: SGModalFilterUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetAdditionalSoundRates`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetAdditionalSoundRates")] pub fn SGSetAdditionalSoundRates(c: SGChannel, rates: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetChannelOutput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetChannelOutput")] pub fn SGSetChannelOutput(s: SeqGrabComponent, c: SGChannel, sgOut: SGOutput) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetDataRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetDataRef")] pub fn SGSetDataRef(s: SeqGrabComponent, dataRef: Handle, dataRefType: OSType, whereFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetFontName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetFontName")] pub fn SGSetFontName(c: SGChannel, pstr: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetFontSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetFontSize")] pub fn SGSetFontSize(c: SGChannel, fontSize: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetInstrument`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetInstrument")] pub fn SGSetInstrument(c: SGChannel, td: *mut ToneDescription) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetJustification`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetJustification")] pub fn SGSetJustification(c: SGChannel, just: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetOutputFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetOutputFlags")] pub fn SGSetOutputFlags(s: SeqGrabComponent, sgOut: SGOutput, whereFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetOutputMaximumOffset`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetOutputMaximumOffset")] pub fn SGSetOutputMaximumOffset(s: SeqGrabComponent, sgOut: SGOutput, maxOffset: *const wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetOutputNextOutput`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetOutputNextOutput")] pub fn SGSetOutputNextOutput(s: SeqGrabComponent, sgOut: SGOutput, nextOut: SGOutput) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetPreferredPacketSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetPreferredPacketSize")] pub fn SGSetPreferredPacketSize(c: SGChannel, preferredPacketSizeInBytes: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetTextBackColor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetTextBackColor")] pub fn SGSetTextBackColor(c: SGChannel, theColor: *mut RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetTextForeColor`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetTextForeColor")] pub fn SGSetTextForeColor(c: SGChannel, theColor: *mut RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetTextReturnToSpaceValue`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetTextReturnToSpaceValue")] pub fn SGSetTextReturnToSpaceValue(c: SGChannel, rettospace: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGSetUserVideoCompressorList`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGSetUserVideoCompressorList")] pub fn SGSetUserVideoCompressorList(c: SGChannel, compressorTypes: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGWriteExtendedMovieData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGWriteExtendedMovieData")] pub fn SGWriteExtendedMovieData(s: SeqGrabComponent, c: SGChannel, p: Ptr, len: i32, offset: *mut wide, sgOut: *mut SGOutput) -> ComponentResult;
}

/// `SetCSequencePreferredPacketSize`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetCSequencePreferredPacketSize(seqID: ImageSequence, preferredPacketSizeInBytes: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetCSequencePreferredPacketSize")] fn SetCSequencePreferredPacketSize(seqID: ImageSequence, preferredPacketSizeInBytes: i32) -> u32; }
    let __r = SetCSequencePreferredPacketSize(seqID, preferredPacketSizeInBytes);
    __r as OSErr
}

/// `SetDSequenceTimeCode`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceTimeCode(seqID: ImageSequence, timeCodeFormat: *mut TimeCodeDef, timeCodeTime: *mut TimeCodeTime) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceTimeCode")] fn SetDSequenceTimeCode(seqID: ImageSequence, timeCodeFormat: *mut TimeCodeDef, timeCodeTime: *mut TimeCodeTime) -> u32; }
    let __r = SetDSequenceTimeCode(seqID, timeCodeFormat, timeCodeTime);
    __r as OSErr
}

/// `SetMediaDataRefAttributes`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaDataRefAttributes(theMedia: Media, index: INTEGER, dataRefAttributes: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaDataRefAttributes")] fn SetMediaDataRefAttributes(theMedia: Media, index: INTEGER, dataRefAttributes: i32) -> u32; }
    let __r = SetMediaDataRefAttributes(theMedia, index, dataRefAttributes);
    __r as OSErr
}

/// `SetMediaDefaultDataRefIndex`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaDefaultDataRefIndex(theMedia: Media, index: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaDefaultDataRefIndex")] fn SetMediaDefaultDataRefIndex(theMedia: Media, index: INTEGER) -> u32; }
    let __r = SetMediaDefaultDataRefIndex(theMedia, index);
    __r as OSErr
}

/// `SetMediaInputMap`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaInputMap(theMedia: Media, inputMap: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaInputMap")] fn SetMediaInputMap(theMedia: Media, inputMap: QTAtomContainer) -> u32; }
    let __r = SetMediaInputMap(theMedia, inputMap);
    __r as OSErr
}

/// `SetMediaPreferredChunkSize`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaPreferredChunkSize(theMedia: Media, maxChunkSize: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaPreferredChunkSize")] fn SetMediaPreferredChunkSize(theMedia: Media, maxChunkSize: i32) -> u32; }
    let __r = SetMediaPreferredChunkSize(theMedia, maxChunkSize);
    __r as OSErr
}

/// `SetMediaPropertyAtom`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMediaPropertyAtom(theMedia: Media, propertyAtom: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMediaPropertyAtom")] fn SetMediaPropertyAtom(theMedia: Media, propertyAtom: QTAtomContainer) -> u32; }
    let __r = SetMediaPropertyAtom(theMedia, propertyAtom);
    __r as OSErr
}

/// `SetMovieColorTable`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMovieColorTable(theMovie: Movie, ctab: CTabHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieColorTable")] fn SetMovieColorTable(theMovie: Movie, ctab: CTabHandle) -> u32; }
    let __r = SetMovieColorTable(theMovie, ctab);
    __r as OSErr
}

/// `SetMovieDefaultDataRef`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMovieDefaultDataRef(theMovie: Movie, dataRef: Handle, dataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieDefaultDataRef")] fn SetMovieDefaultDataRef(theMovie: Movie, dataRef: Handle, dataRefType: OSType) -> u32; }
    let __r = SetMovieDefaultDataRef(theMovie, dataRef, dataRefType);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieDrawingCompleteProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieDrawingCompleteProc")] pub fn SetMovieDrawingCompleteProc(theMovie: Movie, flags: i32, proc: MovieDrawingCompleteUPP, refCon: i32);
}

/// `SetSequenceProgressProc`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSequenceProgressProc(seqID: ImageSequence, progressProc: *mut ICMProgressProcRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSequenceProgressProc")] fn SetSequenceProgressProc(seqID: ImageSequence, progressProc: *mut ICMProgressProcRecord) -> u32; }
    let __r = SetSequenceProgressProc(seqID, progressProc);
    __r as OSErr
}

/// `SetSpriteProperty`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpriteProperty(theSprite: Sprite, propertyType: i32, propertyValue: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpriteProperty")] fn SetSpriteProperty(theSprite: Sprite, propertyType: i32, propertyValue: *mut c_void) -> u32; }
    let __r = SetSpriteProperty(theSprite, propertyType, propertyValue);
    __r as OSErr
}

/// `SetSpriteWorldClip`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpriteWorldClip(theSpriteWorld: SpriteWorld, clipRgn: RgnHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpriteWorldClip")] fn SetSpriteWorldClip(theSpriteWorld: SpriteWorld, clipRgn: RgnHandle) -> u32; }
    let __r = SetSpriteWorldClip(theSpriteWorld, clipRgn);
    __r as OSErr
}

/// `SetSpriteWorldFlags`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpriteWorldFlags(spriteWorld: SpriteWorld, flags: i32, flagsMask: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpriteWorldFlags")] fn SetSpriteWorldFlags(spriteWorld: SpriteWorld, flags: i32, flagsMask: i32) -> u32; }
    let __r = SetSpriteWorldFlags(spriteWorld, flags, flagsMask);
    __r as OSErr
}

/// `SetSpriteWorldGraphicsMode`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpriteWorldGraphicsMode(theSpriteWorld: SpriteWorld, mode: i32, opColor: *const RGBColor) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpriteWorldGraphicsMode")] fn SetSpriteWorldGraphicsMode(theSpriteWorld: SpriteWorld, mode: i32, opColor: *const RGBColor) -> u32; }
    let __r = SetSpriteWorldGraphicsMode(theSpriteWorld, mode, opColor);
    __r as OSErr
}

/// `SetSpriteWorldMatrix`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpriteWorldMatrix(theSpriteWorld: SpriteWorld, matrix: *const MatrixRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpriteWorldMatrix")] fn SetSpriteWorldMatrix(theSpriteWorld: SpriteWorld, matrix: *const MatrixRecord) -> u32; }
    let __r = SetSpriteWorldMatrix(theSpriteWorld, matrix);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackGWorld`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackGWorld")] pub fn SetTrackGWorld(theTrack: Track, port: CGrafPtr, gdh: GDHandle, proc: TrackTransferUPP, refCon: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTrackLoadSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackLoadSettings")] pub fn SetTrackLoadSettings(theTrack: Track, preloadTime: TimeValue, preloadDuration: TimeValue, preloadFlags: i32, defaultHints: i32);
}

/// `SetTrackReference`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTrackReference(theTrack: Track, refTrack: Track, refType: OSType, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackReference")] fn SetTrackReference(theTrack: Track, refTrack: Track, refType: OSType, index: i32) -> u32; }
    let __r = SetTrackReference(theTrack, refTrack, refType, index);
    __r as OSErr
}

/// `SetTrackSoundLocalizationSettings`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetTrackSoundLocalizationSettings(theTrack: Track, settings: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTrackSoundLocalizationSettings")] fn SetTrackSoundLocalizationSettings(theTrack: Track, settings: Handle) -> u32; }
    let __r = SetTrackSoundLocalizationSettings(theTrack, settings);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ShowMovieInformation`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ShowMovieInformation")] pub fn ShowMovieInformation(theMovie: Movie, filterProc: ModalFilterUPP, refCon: i32);
}

/// `SpriteHitTest`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpriteHitTest(theSprite: Sprite, flags: i32, loc: Point, wasHit: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteHitTest")] fn SpriteHitTest(theSprite: Sprite, flags: i32, loc: Point, wasHit: *mut Boolean) -> u32; }
    let __r = SpriteHitTest(theSprite, flags, loc, wasHit);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaCountImages`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaCountImages")] pub fn SpriteMediaCountImages(mh: MediaHandler, numImages: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaCountSprites`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaCountSprites")] pub fn SpriteMediaCountSprites(mh: MediaHandler, numSprites: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaDisposeSprite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaDisposeSprite")] pub fn SpriteMediaDisposeSprite(mh: MediaHandler, spriteID: QTAtomID) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetActionVariable`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetActionVariable")] pub fn SpriteMediaGetActionVariable(mh: MediaHandler, variableID: QTAtomID, value: *mut f32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetActionVariableAsString`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetActionVariableAsString")] pub fn SpriteMediaGetActionVariableAsString(mh: MediaHandler, variableID: QTAtomID, theCString: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetDisplayedSampleNumber`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetDisplayedSampleNumber")] pub fn SpriteMediaGetDisplayedSampleNumber(mh: MediaHandler, sampleNum: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetImageName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetImageName")] pub fn SpriteMediaGetImageName(mh: MediaHandler, imageIndex: INTEGER, imageName: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetIndImageDescription`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetIndImageDescription")] pub fn SpriteMediaGetIndImageDescription(mh: MediaHandler, imageIndex: INTEGER, imageDescription: ImageDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetIndImageProperty`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetIndImageProperty")] pub fn SpriteMediaGetIndImageProperty(mh: MediaHandler, imageIndex: INTEGER, imagePropertyType: i32, imagePropertyValue: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetSpriteActionsForQTEvent`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetSpriteActionsForQTEvent")] pub fn SpriteMediaGetSpriteActionsForQTEvent(mh: MediaHandler, event: QTEventRecordPtr, spriteID: QTAtomID, container: *mut QTAtomContainer, atom: *mut QTAtom) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetSpriteName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetSpriteName")] pub fn SpriteMediaGetSpriteName(mh: MediaHandler, spriteID: QTAtomID, spriteName: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetSpriteProperty`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetSpriteProperty")] pub fn SpriteMediaGetSpriteProperty(mh: MediaHandler, spriteID: QTAtomID, propertyType: i32, propertyValue: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaHitTestAllSprites`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaHitTestAllSprites")] pub fn SpriteMediaHitTestAllSprites(mh: MediaHandler, flags: i32, loc: Point, spriteHitID: *mut QTAtomID) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaHitTestOneSprite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaHitTestOneSprite")] pub fn SpriteMediaHitTestOneSprite(mh: MediaHandler, spriteID: QTAtomID, flags: i32, loc: Point, wasHit: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaNewSprite`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaNewSprite")] pub fn SpriteMediaNewSprite(mh: MediaHandler, newSpriteDesc: QTRuntimeSpriteDescPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaSetActionVariable`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaSetActionVariable")] pub fn SpriteMediaSetActionVariable(mh: MediaHandler, variableID: QTAtomID, value: *const f32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaSetActionVariableToString`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaSetActionVariableToString")] pub fn SpriteMediaSetActionVariableToString(mh: MediaHandler, variableID: QTAtomID, theCString: Ptr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaSetSpriteProperty`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaSetSpriteProperty")] pub fn SpriteMediaSetSpriteProperty(mh: MediaHandler, spriteID: QTAtomID, propertyType: i32, propertyValue: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaSpriteIDToIndex`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaSpriteIDToIndex")] pub fn SpriteMediaSpriteIDToIndex(mh: MediaHandler, spriteID: QTAtomID, spriteIndex: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaSpriteIndexToID`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaSpriteIndexToID")] pub fn SpriteMediaSpriteIndexToID(mh: MediaHandler, spriteIndex: INTEGER, spriteID: *mut QTAtomID) -> ComponentResult;
}

/// `SpriteWorldHitTest`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpriteWorldHitTest(theSpriteWorld: SpriteWorld, flags: i32, loc: Point, spriteHit: *mut Sprite) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteWorldHitTest")] fn SpriteWorldHitTest(theSpriteWorld: SpriteWorld, flags: i32, loc: Point, spriteHit: *mut Sprite) -> u32; }
    let __r = SpriteWorldHitTest(theSpriteWorld, flags, loc, spriteHit);
    __r as OSErr
}

/// `SpriteWorldIdle`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpriteWorldIdle(theSpriteWorld: SpriteWorld, flagsIn: i32, flagsOut: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteWorldIdle")] fn SpriteWorldIdle(theSpriteWorld: SpriteWorld, flagsIn: i32, flagsOut: *mut i32) -> u32; }
    let __r = SpriteWorldIdle(theSpriteWorld, flagsIn, flagsOut);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCFrameNumberToTimeCode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCFrameNumberToTimeCode")] pub fn TCFrameNumberToTimeCode(mh: MediaHandler, frameNumber: i32, tcdef: *mut TimeCodeDef, tcrec: *mut TimeCodeRecord) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCGetCurrentTimeCode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCGetCurrentTimeCode")] pub fn TCGetCurrentTimeCode(mh: MediaHandler, frameNum: *mut i32, tcdef: *mut TimeCodeDef, tcrec: *mut TimeCodeRecord, srcRefH: *mut UserData) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCGetSourceRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCGetSourceRef")] pub fn TCGetSourceRef(mh: MediaHandler, tcdH: TimeCodeDescriptionHandle, srefH: *mut UserData) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCGetTimeCodeAtTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCGetTimeCodeAtTime")] pub fn TCGetTimeCodeAtTime(mh: MediaHandler, mediaTime: TimeValue, frameNum: *mut i32, tcdef: *mut TimeCodeDef, tcdata: *mut TimeCodeRecord, srcRefH: *mut UserData) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCGetTimeCodeFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCGetTimeCodeFlags")] pub fn TCGetTimeCodeFlags(mh: MediaHandler, flags: *mut i32) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCSetSourceRef`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCSetSourceRef")] pub fn TCSetSourceRef(mh: MediaHandler, tcdH: TimeCodeDescriptionHandle, srefH: UserData) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCSetTimeCodeFlags`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCSetTimeCodeFlags")] pub fn TCSetTimeCodeFlags(mh: MediaHandler, flags: i32, flagsMask: i32) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCTimeCodeToFrameNumber`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCTimeCodeToFrameNumber")] pub fn TCTimeCodeToFrameNumber(mh: MediaHandler, tcdef: *mut TimeCodeDef, tcrec: *mut TimeCodeRecord, frameNumber: *mut i32) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TCTimeCodeToString`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TCTimeCodeToString")] pub fn TCTimeCodeToString(mh: MediaHandler, tcdef: *mut TimeCodeDef, tcrec: *mut TimeCodeRecord, tcStr: StringPtr) -> HandlerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextExportGetDisplayData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextExportGetDisplayData")] pub fn TextExportGetDisplayData(ci: TextExportComponent, textDisplay: *mut TextDisplayData) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextExportGetSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextExportGetSettings")] pub fn TextExportGetSettings(ci: TextExportComponent, setting: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextExportGetTimeFraction`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextExportGetTimeFraction")] pub fn TextExportGetTimeFraction(ci: TextExportComponent, movieTimeFraction: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextExportSetSettings`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextExportSetSettings")] pub fn TextExportSetSettings(ci: TextExportComponent, setting: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextExportSetTimeFraction`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextExportSetTimeFraction")] pub fn TextExportSetTimeFraction(ci: TextExportComponent, movieTimeFraction: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaAddHiliteSample`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaAddHiliteSample")] pub fn TextMediaAddHiliteSample(mh: MediaHandler, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor, duration: TimeValue, sampleTime: *mut TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaAddTESample`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaAddTESample")] pub fn TextMediaAddTESample(mh: MediaHandler, hTE: TEHandle, backColor: *mut RGBColor, textJustification: INTEGER, textBox: *mut Rect, displayFlags: i32, scrollDelay: TimeValue, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor, duration: TimeValue, sampleTime: *mut TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaAddTextSample`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaAddTextSample")] pub fn TextMediaAddTextSample(mh: MediaHandler, text: Ptr, size: u32, fontNumber: INTEGER, fontSize: INTEGER, textFace: Style, textColor: *mut RGBColor, backColor: *mut RGBColor, textJustification: INTEGER, textBox: *mut Rect, displayFlags: i32, scrollDelay: TimeValue, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor, duration: TimeValue, sampleTime: *mut TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaDrawRaw`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaDrawRaw")] pub fn TextMediaDrawRaw(mh: MediaHandler, gw: GWorldPtr, gd: GDHandle, data: *mut c_void, dataSize: i32, tdh: TextDescriptionHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaFindNextText`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaFindNextText")] pub fn TextMediaFindNextText(mh: MediaHandler, text: Ptr, size: i32, findFlags: INTEGER, startTime: TimeValue, foundTime: *mut TimeValue, foundDuration: *mut TimeValue, offset: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaHiliteTextSample`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaHiliteTextSample")] pub fn TextMediaHiliteTextSample(mh: MediaHandler, sampleTime: TimeValue, hiliteStart: INTEGER, hiliteEnd: INTEGER, rgbHiliteColor: *mut RGBColor) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaRawIdle`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaRawIdle")] pub fn TextMediaRawIdle(mh: MediaHandler, gw: GWorldPtr, gd: GDHandle, sampleTime: TimeValue, flagsIn: i32, flagsOut: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaRawSetup`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaRawSetup")] pub fn TextMediaRawSetup(mh: MediaHandler, gw: GWorldPtr, gd: GDHandle, data: *mut c_void, dataSize: i32, tdh: TextDescriptionHandle, sampleDuration: TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaSetTextProc`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaSetTextProc")] pub fn TextMediaSetTextProc(mh: MediaHandler, TextProc: TextMediaProcPtr, refcon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaSetTextProperty`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaSetTextProperty")] pub fn TextMediaSetTextProperty(mh: MediaHandler, atMediaTime: TimeValue, propertyType: i32, data: *mut c_void, dataSize: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaSetTextSampleData`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaSetTextSampleData")] pub fn TextMediaSetTextSampleData(mh: MediaHandler, data: *mut c_void, dataType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetIndexedNoteChannel`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetIndexedNoteChannel")] pub fn TuneGetIndexedNoteChannel(tp: TunePlayer, i: i32, nc: *mut NoteChannel) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetNoteAllocator`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetNoteAllocator")] pub fn TuneGetNoteAllocator(tp: TunePlayer) -> NoteAllocator;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetPartMix`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetPartMix")] pub fn TuneGetPartMix(tp: TunePlayer, partNumber: u32, volumeOut: *mut i32, balanceOut: *mut i32, mixFlagsOut: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetStatus`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetStatus")] pub fn TuneGetStatus(tp: TunePlayer, status: *mut TuneStatus) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetTimeBase`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetTimeBase")] pub fn TuneGetTimeBase(tp: TunePlayer, tb: *mut TimeBase) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetTimeScale`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetTimeScale")] pub fn TuneGetTimeScale(tp: TunePlayer, scale: *mut TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneGetVolume`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneGetVolume")] pub fn TuneGetVolume(tp: TunePlayer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneInstant`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneInstant")] pub fn TuneInstant(tp: TunePlayer, tune: *mut u32, tunePosition: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TunePreroll`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TunePreroll")] pub fn TunePreroll(tp: TunePlayer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneQueue`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneQueue")] pub fn TuneQueue(tp: TunePlayer, tune: *mut u32, tuneRate: Fixed, tuneStartPosition: u32, tuneStopPosition: u32, queueFlags: u32, callBackProc: TuneCallBackUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetBalance`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetBalance")] pub fn TuneSetBalance(tp: TunePlayer, balance: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetHeader`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetHeader")] pub fn TuneSetHeader(tp: TunePlayer, header: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetHeaderWithSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetHeaderWithSize")] pub fn TuneSetHeaderWithSize(tp: TunePlayer, header: *mut u32, size: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetNoteChannels`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetNoteChannels")] pub fn TuneSetNoteChannels(tp: TunePlayer, count: u32, noteChannelList: *mut NoteChannel, playCallBackProc: TunePlayCallBackUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetPartMix`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetPartMix")] pub fn TuneSetPartMix(tp: TunePlayer, partNumber: u32, volume: i32, balance: i32, mixFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetPartTranspose`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetPartTranspose")] pub fn TuneSetPartTranspose(tp: TunePlayer, part: u32, transpose: i32, velocityShift: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetSofter`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetSofter")] pub fn TuneSetSofter(tp: TunePlayer, softer: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetSoundLocalization`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetSoundLocalization")] pub fn TuneSetSoundLocalization(tp: TunePlayer, data: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetTimeScale`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetTimeScale")] pub fn TuneSetTimeScale(tp: TunePlayer, scale: TimeScale) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneSetVolume`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneSetVolume")] pub fn TuneSetVolume(tp: TunePlayer, volume: Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneStop`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneStop")] pub fn TuneStop(tp: TunePlayer, stopFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneTask`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneTask")] pub fn TuneTask(tp: TunePlayer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TuneUnroll`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TuneUnroll")] pub fn TuneUnroll(tp: TunePlayer) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TweenerDoTween`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TweenerDoTween")] pub fn TweenerDoTween(tc: TweenerComponent, tr: *mut TweenRecord) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TweenerInitialize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TweenerInitialize")] pub fn TweenerInitialize(tc: TweenerComponent, container: QTAtomContainer, tweenAtom: QTAtom, dataAtom: QTAtom) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TweenerReset`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TweenerReset")] pub fn TweenerReset(tc: TweenerComponent) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetCompressionTime`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetCompressionTime")] pub fn VDGetCompressionTime(ci: VideoDigitizerComponent, compressionType: OSType, depth: INTEGER, srcRect: *mut Rect, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, compressTime: *mut u32) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetInputName`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetInputName")] pub fn VDGetInputName(ci: VideoDigitizerComponent, videoInput: i32, name: *mut Byte) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetPreferredImageDimensions`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetPreferredImageDimensions")] pub fn VDGetPreferredImageDimensions(ci: VideoDigitizerComponent, width: *mut i32, height: *mut i32) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetSoundInputSource`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetSoundInputSource")] pub fn VDGetSoundInputSource(ci: VideoDigitizerComponent, videoInput: i32, soundInput: *mut i32) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDGetTimeCode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDGetTimeCode")] pub fn VDGetTimeCode(ci: VideoDigitizerComponent, atTime: *mut TimeRecord, timeCodeFormat: *mut c_void, timeCodeTime: *mut c_void) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetDataRate`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetDataRate")] pub fn VDSetDataRate(ci: VideoDigitizerComponent, bytesPerSecond: i32) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetDestinationPort`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetDestinationPort")] pub fn VDSetDestinationPort(ci: VideoDigitizerComponent, destPort: CGrafPtr) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetPreferredImageDimensions`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetPreferredImageDimensions")] pub fn VDSetPreferredImageDimensions(ci: VideoDigitizerComponent, width: i32, height: i32) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDSetPreferredPacketSize`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDSetPreferredPacketSize")] pub fn VDSetPreferredPacketSize(ci: VideoDigitizerComponent, preferredPacketSizeInBytes: i32) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VDUseSafeBuffers`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VDUseSafeBuffers")] pub fn VDUseSafeBuffers(ci: VideoDigitizerComponent, useSafeBuffers: Boolean) -> VideoDigitizerError;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VideoMediaGetStallCount`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VideoMediaGetStallCount")] pub fn VideoMediaGetStallCount(mh: MediaHandler, stalls: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VideoMediaGetStatistics`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VideoMediaGetStatistics")] pub fn VideoMediaGetStatistics(mh: MediaHandler) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VideoMediaResetStatistics`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VideoMediaResetStatistics")] pub fn VideoMediaResetStatistics(mh: MediaHandler) -> ComponentResult;
}

/// `QTVRGetCacheMemInfo`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetCacheMemInfo(qtvr: QTVRInstance, resolution: UInt16, cacheDepth: SInt16, minCacheBytes: *mut SInt32, suggestedCacheBytes: *mut SInt32, fullCacheBytes: *mut SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetCacheMemInfo")] fn QTVRGetCacheMemInfo(qtvr: QTVRInstance, resolution: UInt16, cacheDepth: SInt16, minCacheBytes: *mut SInt32, suggestedCacheBytes: *mut SInt32, fullCacheBytes: *mut SInt32) -> u32; }
    let __r = QTVRGetCacheMemInfo(qtvr, resolution, cacheDepth, minCacheBytes, suggestedCacheBytes, fullCacheBytes);
    __r as OSErr
}

/// `QTVRGetCacheSettings`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRGetCacheSettings(qtvr: QTVRInstance, resolution: *mut UInt16, cacheDepth: *mut SInt16, cacheSize: *mut SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetCacheSettings")] fn QTVRGetCacheSettings(qtvr: QTVRInstance, resolution: *mut UInt16, cacheDepth: *mut SInt16, cacheSize: *mut SInt16) -> u32; }
    let __r = QTVRGetCacheSettings(qtvr, resolution, cacheDepth, cacheSize);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVRGetCurrentMouseMode`, from the SDK's `QuickTime4`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRGetCurrentMouseMode")] pub fn QTVRGetCurrentMouseMode(qtvr: QTVRInstance) -> UInt32;
}

/// `QTVRInteractionNudge`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRInteractionNudge(qtvr: QTVRInstance, direction: QTVRNudgeControl) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRInteractionNudge")] fn QTVRInteractionNudge(qtvr: QTVRInstance, direction: QTVRNudgeControl) -> u32; }
    let __r = QTVRInteractionNudge(qtvr, direction);
    __r as OSErr
}

/// `QTVRSetCachePrefs`, from the SDK's `QuickTime4`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTVRSetCachePrefs(qtvr: QTVRInstance, resolution: UInt16, cacheDepth: SInt16, cacheSize: SInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVRSetCachePrefs")] fn QTVRSetCachePrefs(qtvr: QTVRInstance, resolution: UInt16, cacheDepth: SInt16, cacheSize: SInt16) -> u32; }
    let __r = QTVRSetCachePrefs(qtvr, resolution, cacheDepth, cacheSize);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AbortPrePrerollMovie`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AbortPrePrerollMovie")] pub fn AbortPrePrerollMovie(m: Movie, err: OSErr);
}

/// `AddClonedTrackToMovie`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddClonedTrackToMovie(sourceTrack: Track, destinationMovie: Movie, flags: i32, newTrack: *mut Track) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddClonedTrackToMovie")] fn AddClonedTrackToMovie(sourceTrack: Track, destinationMovie: Movie, flags: i32, newTrack: *mut Track) -> u32; }
    let __r = AddClonedTrackToMovie(sourceTrack, destinationMovie, flags, newTrack);
    __r as OSErr
}

/// `AddMediaSampleReferences64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMediaSampleReferences64(theMedia: Media, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleRefs: SampleReference64Ptr, sampleTime: *mut TimeValue) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMediaSampleReferences64")] fn AddMediaSampleReferences64(theMedia: Media, sampleDescriptionH: SampleDescriptionHandle, numberOfSamples: i32, sampleRefs: SampleReference64Ptr, sampleTime: *mut TimeValue) -> u32; }
    let __r = AddMediaSampleReferences64(theMedia, sampleDescriptionH, numberOfSamples, sampleRefs, sampleTime);
    __r as OSErr
}

/// `AddMovieExecuteWiredActionsProc`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AddMovieExecuteWiredActionsProc(theMovie: Movie, proc: MovieExecuteWiredActionsUPP, refCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddMovieExecuteWiredActionsProc")] fn AddMovieExecuteWiredActionsProc(theMovie: Movie, proc: MovieExecuteWiredActionsUPP, refCon: *mut c_void) -> u32; }
    let __r = AddMovieExecuteWiredActionsProc(theMovie, proc, refCon);
    __r as OSErr
}

/// `CDSequenceEquivalentImageDescriptionS`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceEquivalentImageDescriptionS(seqID: ImageSequence, newDesc: ImageDescriptionHandle, equivalent: *mut Boolean, canSwitch: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceEquivalentImageDescriptionS")] fn CDSequenceEquivalentImageDescriptionS(seqID: ImageSequence, newDesc: ImageDescriptionHandle, equivalent: *mut Boolean, canSwitch: *mut Boolean) -> u32; }
    let __r = CDSequenceEquivalentImageDescriptionS(seqID, newDesc, equivalent, canSwitch);
    __r as OSErr
}

/// `CDSequenceGetDataSource`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CDSequenceGetDataSource(seqID: ImageSequence, sourceID: *mut ImageSequenceDataSource, sourceType: OSType, sourceInputNumber: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CDSequenceGetDataSource")] fn CDSequenceGetDataSource(seqID: ImageSequence, sourceID: *mut ImageSequenceDataSource, sourceType: OSType, sourceInputNumber: i32) -> u32; }
    let __r = CDSequenceGetDataSource(seqID, sourceID, sourceType, sourceInputNumber);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CallComponentExecuteWiredAction`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CallComponentExecuteWiredAction")] pub fn CallComponentExecuteWiredAction(ci: ComponentInstance, actionContainer: QTAtomContainer, actionAtom: QTAtom, target: QTCustomActionTargetPtr, event: QTEventRecordPtr) -> ComponentResult;
}

/// `CanQuickTimeOpenDataRef`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CanQuickTimeOpenDataRef(dataRef: Handle, dataRefType: OSType, outCanOpenWithGraphicsImporter: *mut Boolean, outCanOpenAsMovie: *mut Boolean, outPreferGraphicsImporter: *mut Boolean, inFlags: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CanQuickTimeOpenDataRef")] fn CanQuickTimeOpenDataRef(dataRef: Handle, dataRefType: OSType, outCanOpenWithGraphicsImporter: *mut Boolean, outCanOpenAsMovie: *mut Boolean, outPreferGraphicsImporter: *mut Boolean, inFlags: UInt32) -> u32; }
    let __r = CanQuickTimeOpenDataRef(dataRef, dataRefType, outCanOpenWithGraphicsImporter, outCanOpenAsMovie, outPreferGraphicsImporter, inFlags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompAdd`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompAdd")] pub fn CompAdd(src: *mut wide, dst: *mut wide);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompCompare`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompCompare")] pub fn CompCompare(a: *const wide, minusb: *const wide) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompDiv`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompDiv")] pub fn CompDiv(numerator: *mut wide, denominator: i32, remainder: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompFixMul`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompFixMul")] pub fn CompFixMul(compSrc: *mut wide, fixSrc: Fixed, compDst: *mut wide);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompMul`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompMul")] pub fn CompMul(src1: i32, src2: i32, dst: *mut wide);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompMulDiv`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompMulDiv")] pub fn CompMulDiv(co: *mut wide, mul: i32, divisor: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompMulDivTrunc`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompMulDivTrunc")] pub fn CompMulDivTrunc(co: *mut wide, mul: i32, divisor: i32, remainder: *mut i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompNeg`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompNeg")] pub fn CompNeg(dst: *mut wide);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompShift`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompShift")] pub fn CompShift(src: *mut wide, shift: INTEGER);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompSquareRoot`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompSquareRoot")] pub fn CompSquareRoot(src: *const wide) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CompSub`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CompSub")] pub fn CompSub(src: *mut wide, dst: *mut wide);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataCodecGetCompressBufferSize`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataCodecGetCompressBufferSize")] pub fn DataCodecGetCompressBufferSize(dc: DataCodecComponent, srcSize: UInt32, dstSize: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHAppend64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHAppend64")] pub fn DataHAppend64(dh: DataHandler, data: *mut c_void, fileOffset: *mut wide, size: u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHCreateFileWithFlags`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHCreateFileWithFlags")] pub fn DataHCreateFileWithFlags(dh: DataHandler, creator: OSType, deleteExisting: Boolean, flags: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetAvailableFileSize`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetAvailableFileSize")] pub fn DataHGetAvailableFileSize(dh: DataHandler, fileSize: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataRate`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataRate")] pub fn DataHGetDataRate(dh: DataHandler, flags: i32, bytesPerSecond: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataRefAsType`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataRefAsType")] pub fn DataHGetDataRefAsType(dh: DataHandler, requestedType: OSType, dataRef: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetDataRefExtension`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetDataRefExtension")] pub fn DataHGetDataRefExtension(dh: DataHandler, extension: *mut Handle, idType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFileSize64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFileSize64")] pub fn DataHGetFileSize64(dh: DataHandler, fileSize: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFileSizeAsync`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFileSizeAsync")] pub fn DataHGetFileSizeAsync(dh: DataHandler, fileSize: *mut wide, completionRtn: DataHCompletionUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFileTypeOrdering`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFileTypeOrdering")] pub fn DataHGetFileTypeOrdering(dh: DataHandler, orderingListHandle: *mut DataHFileTypeOrderingHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetFreeSpace64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetFreeSpace64")] pub fn DataHGetFreeSpace64(dh: DataHandler, freeSize: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetMIMETypeAsync`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetMIMETypeAsync")] pub fn DataHGetMIMETypeAsync(dh: DataHandler, mimeType: *mut Byte, completionRtn: DataHCompletionUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHGetMovieWithFlags`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHGetMovieWithFlags")] pub fn DataHGetMovieWithFlags(dh: DataHandler, theMovie: *mut Movie, id: *mut INTEGER, flags: INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHPlaybackHints64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHPlaybackHints64")] pub fn DataHPlaybackHints64(dh: DataHandler, flags: i32, minFileOffset: *const wide, maxFileOffset: *const wide, bytesPerSecond: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHPreextend64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHPreextend64")] pub fn DataHPreextend64(dh: DataHandler, maxToAdd: *const wide, spaceAdded: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHScheduleData64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHScheduleData64")] pub fn DataHScheduleData64(dh: DataHandler, PlaceToPutDataPtr: Ptr, FileOffset: *const wide, DataSize: i32, RefCon: i32, scheduleRec: DataHSchedulePtr, CompletionRtn: DataHCompletionUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetDataRefExtension`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetDataRefExtension")] pub fn DataHSetDataRefExtension(dh: DataHandler, extension: Handle, idType: OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetFileSize64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetFileSize64")] pub fn DataHSetFileSize64(dh: DataHandler, fileSize: *const wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHSetTimeHints`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHSetTimeHints")] pub fn DataHSetTimeHints(dh: DataHandler, flags: i32, bandwidthPriority: i32, scale: TimeScale, minTime: TimeValue, maxTime: TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DataHWrite64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DataHWrite64")] pub fn DataHWrite64(dh: DataHandler, data: Ptr, offset: *const wide, size: i32, completion: DataHCompletionUPP, refCon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixExp2`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixExp2")] pub fn FixExp2(src: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixLog2`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixLog2")] pub fn FixLog2(src: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixMulDiv`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixMulDiv")] pub fn FixMulDiv(src: Fixed, mul: Fixed, divisor: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FixPow`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FixPow")] pub fn FixPow(base: Fixed, exp: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaDoButtonActions`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaDoButtonActions")] pub fn FlashMediaDoButtonActions(mh: MediaHandler, path: *mut c_char, buttonID: i32, transition: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaGetFlashVariable`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaGetFlashVariable")] pub fn FlashMediaGetFlashVariable(mh: MediaHandler, path: *mut c_char, name: *mut c_char, theVariableCStringOut: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaGetSupportedSwfVersion`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaGetSupportedSwfVersion")] pub fn FlashMediaGetSupportedSwfVersion(mh: MediaHandler, swfVersion: *mut u8) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FlashMediaSetFlashVariable`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FlashMediaSetFlashVariable")] pub fn FlashMediaSetFlashVariable(mh: MediaHandler, path: *mut c_char, name: *mut c_char, value: *mut c_char, updateFocus: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `FracSinCos`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FracSinCos")] pub fn FracSinCos(degree: Fixed, cosOut: *mut Fract) -> Fract;
}

/// `GetMediaDataSize64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaDataSize64(theMedia: Media, startTime: TimeValue, duration: TimeValue, dataSize: *mut wide) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaDataSize64")] fn GetMediaDataSize64(theMedia: Media, startTime: TimeValue, duration: TimeValue, dataSize: *mut wide) -> u32; }
    let __r = GetMediaDataSize64(theMedia, startTime, duration, dataSize);
    __r as OSErr
}

/// `GetMediaSampleReferences64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMediaSampleReferences64(theMedia: Media, time: TimeValue, sampleTime: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfEntries: i32, actualNumberofEntries: *mut i32, sampleRefs: SampleReference64Ptr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMediaSampleReferences64")] fn GetMediaSampleReferences64(theMedia: Media, time: TimeValue, sampleTime: *mut TimeValue, sampleDescriptionH: SampleDescriptionHandle, sampleDescriptionIndex: *mut i32, maxNumberOfEntries: i32, actualNumberofEntries: *mut i32, sampleRefs: SampleReference64Ptr) -> u32; }
    let __r = GetMediaSampleReferences64(theMedia, time, sampleTime, sampleDescriptionH, sampleDescriptionIndex, maxNumberOfEntries, actualNumberofEntries, sampleRefs);
    __r as OSErr
}

/// `GetMovieAnchorDataRef`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMovieAnchorDataRef(theMovie: Movie, dataRef: *mut Handle, dataRefType: *mut OSType, outFlags: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieAnchorDataRef")] fn GetMovieAnchorDataRef(theMovie: Movie, dataRef: *mut Handle, dataRefType: *mut OSType, outFlags: *mut i32) -> u32; }
    let __r = GetMovieAnchorDataRef(theMovie, dataRef, dataRefType, outFlags);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetMovieLoadState`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMovieLoadState")] pub fn GetMovieLoadState(theMovie: Movie) -> i32;
}

/// `GetMoviePropertyAtom`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetMoviePropertyAtom(theMovie: Movie, propertyAtom: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetMoviePropertyAtom")] fn GetMoviePropertyAtom(theMovie: Movie, propertyAtom: *mut QTAtomContainer) -> u32; }
    let __r = GetMoviePropertyAtom(theMovie, propertyAtom);
    __r as OSErr
}

/// `GetQuickTimePreference`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetQuickTimePreference(preferenceType: OSType, preferenceAtom: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetQuickTimePreference")] fn GetQuickTimePreference(preferenceType: OSType, preferenceAtom: *mut QTAtomContainer) -> u32; }
    let __r = GetQuickTimePreference(preferenceType, preferenceAtom);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsExportSetCompressionQuality`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsExportSetCompressionQuality")] pub fn GraphicsExportSetCompressionQuality(ci: GraphicsExportComponent, spatialQuality: CodecQ) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImageImportGetSequenceEnabled`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImageImportGetSequenceEnabled")] pub fn GraphicsImageImportGetSequenceEnabled(ci: GraphicImageMovieImportComponent, enable: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GraphicsImageImportSetSequenceEnabled`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GraphicsImageImportSetSequenceEnabled")] pub fn GraphicsImageImportSetSequenceEnabled(ci: GraphicImageMovieImportComponent, enable: Boolean) -> ComponentResult;
}

/// `ICMSequenceGetChainMember`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMSequenceGetChainMember(seqID: ImageSequence, retSeqID: *mut ImageSequence, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMSequenceGetChainMember")] fn ICMSequenceGetChainMember(seqID: ImageSequence, retSeqID: *mut ImageSequence, flags: i32) -> u32; }
    let __r = ICMSequenceGetChainMember(seqID, retSeqID, flags);
    __r as OSErr
}

/// `ICMSequenceGetInfo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMSequenceGetInfo(seqID: ImageSequence, which: OSType, data: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMSequenceGetInfo")] fn ICMSequenceGetInfo(seqID: ImageSequence, which: OSType, data: *mut c_void) -> u32; }
    let __r = ICMSequenceGetInfo(seqID, which, data);
    __r as OSErr
}

/// `ICMSequenceSetInfo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ICMSequenceSetInfo(seqID: ImageSequence, which: OSType, data: *mut c_void, dataSize: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ICMSequenceSetInfo")] fn ICMSequenceSetInfo(seqID: ImageSequence, which: OSType, data: *mut c_void, dataSize: Size) -> u32; }
    let __r = ICMSequenceSetInfo(seqID, which, data, dataSize);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecBandCompress`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecBandCompress")] pub fn ImageCodecBandCompress(ci: ComponentInstance, params: *mut CodecCompressParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecBandDecompress`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecBandDecompress")] pub fn ImageCodecBandDecompress(ci: ComponentInstance, params: *mut CodecDecompressParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecBusy`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecBusy")] pub fn ImageCodecBusy(ci: ComponentInstance, seq: ImageSequence) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetCodecInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetCodecInfo")] pub fn ImageCodecGetCodecInfo(ci: ComponentInstance, info: *mut CodecInfo) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetCompressionTime`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetCompressionTime")] pub fn ImageCodecGetCompressionTime(ci: ComponentInstance, src: PixMapHandle, srcRect: *const Rect, depth: INTEGER, spatialQuality: *mut CodecQ, temporalQuality: *mut CodecQ, time: *mut u32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetDecompressLatency`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetDecompressLatency")] pub fn ImageCodecGetDecompressLatency(ci: ComponentInstance, latency: *mut TimeRecord) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetMaxCompressionSize`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetMaxCompressionSize")] pub fn ImageCodecGetMaxCompressionSize(ci: ComponentInstance, src: PixMapHandle, srcRect: *const Rect, depth: INTEGER, quality: CodecQ, size: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetSimilarity`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetSimilarity")] pub fn ImageCodecGetSimilarity(ci: ComponentInstance, src: PixMapHandle, srcRect: *const Rect, desc: ImageDescriptionHandle, data: Ptr, similarity: *mut Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecGetSourceDataGammaLevel`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecGetSourceDataGammaLevel")] pub fn ImageCodecGetSourceDataGammaLevel(ci: ComponentInstance, sourceDataGammaLevel: *mut Fixed) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecPreCompress`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecPreCompress")] pub fn ImageCodecPreCompress(ci: ComponentInstance, params: *mut CodecCompressParams) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecTrimImage`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecTrimImage")] pub fn ImageCodecTrimImage(ci: ComponentInstance, Desc: ImageDescriptionHandle, inData: Ptr, inBufferSize: i32, dataProc: ICMDataProcRecordPtr, outData: Ptr, outBufferSize: i32, flushProc: ICMFlushProcRecordPtr, trimRect: *mut Rect, progressProc: ICMProgressProcRecordPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ImageCodecValidateParameters`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ImageCodecValidateParameters")] pub fn ImageCodecValidateParameters(ci: ComponentInstance, parameters: QTAtomContainer, validationFlags: QTParameterValidationOptions, errorString: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCAddMovieSegment`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCAddMovieSegment")] pub fn MCAddMovieSegment(mc: MovieController, srcMovie: Movie, scaled: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCSetActionFilter`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCSetActionFilter")] pub fn MCSetActionFilter(mc: MovieController, blob: MCActionFilterUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MCTrimMovieSegment`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MCTrimMovieSegment")] pub fn MCTrimMovieSegment(mc: MovieController) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `Media3DGetViewObject`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_Media3DGetViewObject")] pub fn Media3DGetViewObject(mh: MediaHandler, tq3viewObject: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaEmptySampleCache`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaEmptySampleCache")] pub fn MediaEmptySampleCache(mh: MediaHandler, sampleNum: i32, sampleCount: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetMediaLoadState`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetMediaLoadState")] pub fn MediaGetMediaLoadState(mh: MediaHandler, mediaLoadState: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetPublicInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetPublicInfo")] pub fn MediaGetPublicInfo(mh: MediaHandler, infoSelector: OSType, infoDataPtr: *mut c_void, ioDataSize: *mut Size) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetURLLink`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetURLLink")] pub fn MediaGetURLLink(mh: MediaHandler, displayWhere: Point, urlLink: *mut Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaGetUserPreferredCodecs`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaGetUserPreferredCodecs")] pub fn MediaGetUserPreferredCodecs(mh: MediaHandler, userPreferredCodecs: *mut CodecComponentHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaMCIsPlayerEvent`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaMCIsPlayerEvent")] pub fn MediaMCIsPlayerEvent(mh: MediaHandler, e: *const EventRecord, handledIt: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetPublicInfo`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetPublicInfo")] pub fn MediaSetPublicInfo(mh: MediaHandler, infoSelector: OSType, infoDataPtr: *mut c_void, dataSize: Size) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaSetUserPreferredCodecs`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaSetUserPreferredCodecs")] pub fn MediaSetUserPreferredCodecs(mh: MediaHandler, userPreferredCodecs: CodecComponentHandle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MediaVideoOutputChanged`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MediaVideoOutputChanged")] pub fn MediaVideoOutputChanged(mh: MediaHandler, vout: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportGetCreatorType`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportGetCreatorType")] pub fn MovieExportGetCreatorType(ci: MovieExportComponent, creator: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportGetFileNameExtension`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportGetFileNameExtension")] pub fn MovieExportGetFileNameExtension(ci: MovieExportComponent, extension: *mut OSType) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieExportGetShortFileTypeString`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieExportGetShortFileTypeString")] pub fn MovieExportGetShortFileTypeString(ci: MovieExportComponent, typeString: *mut Byte) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportDataRef`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportDataRef")] pub fn MovieImportDataRef(ci: MovieImportComponent, dataRef: Handle, dataRefType: OSType, theMovie: Movie, targetTrack: Track, usedTrack: *mut Track, atTime: TimeValue, addedDuration: *mut TimeValue, inFlags: i32, outFlags: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportEstimateCompletionTime`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportEstimateCompletionTime")] pub fn MovieImportEstimateCompletionTime(ci: MovieImportComponent, time: *mut TimeRecord) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetDontBlock`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetDontBlock")] pub fn MovieImportGetDontBlock(ci: MovieImportComponent, willBlock: *mut Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetLoadState`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetLoadState")] pub fn MovieImportGetLoadState(ci: MovieImportComponent, importerLoadState: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportGetMaxLoadedTime`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportGetMaxLoadedTime")] pub fn MovieImportGetMaxLoadedTime(ci: MovieImportComponent, time: *mut TimeValue) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetDontBlock`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetDontBlock")] pub fn MovieImportSetDontBlock(ci: MovieImportComponent, dontBlock: Boolean) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieImportSetOffsetAndLimit64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieImportSetOffsetAndLimit64")] pub fn MovieImportSetOffsetAndLimit64(ci: MovieImportComponent, offset: *const wide, limit: *const wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaGetChildDoMCActionCallback`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaGetChildDoMCActionCallback")] pub fn MovieMediaGetChildDoMCActionCallback(mh: MediaHandler, doMCActionCallbackProc: *mut DoMCActionUPP, refcon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaGetChildMovieDataReference`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaGetChildMovieDataReference")] pub fn MovieMediaGetChildMovieDataReference(mh: MediaHandler, dataRefID: QTAtomID, dataRefIndex: INTEGER, dataRefType: *mut OSType, dataRef: *mut Handle, dataRefIDOut: *mut QTAtomID, dataRefIndexOut: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaGetCurrentMovieProperty`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaGetCurrentMovieProperty")] pub fn MovieMediaGetCurrentMovieProperty(mh: MediaHandler, whichProperty: OSType, value: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaGetCurrentTrackProperty`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaGetCurrentTrackProperty")] pub fn MovieMediaGetCurrentTrackProperty(mh: MediaHandler, trackID: i32, whichProperty: OSType, value: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaGetDoMCActionCallback`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaGetDoMCActionCallback")] pub fn MovieMediaGetDoMCActionCallback(mh: MediaHandler, doMCActionCallbackProc: *mut DoMCActionUPP, refcon: *mut i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaLoadChildMovieFromDataReference`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaLoadChildMovieFromDataReference")] pub fn MovieMediaLoadChildMovieFromDataReference(mh: MediaHandler, dataRefID: QTAtomID) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MovieMediaSetChildMovieDataReference`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MovieMediaSetChildMovieDataReference")] pub fn MovieMediaSetChildMovieDataReference(mh: MediaHandler, dataRefID: QTAtomID, dataRefType: OSType, dataRef: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetDrumKnobDescriptionObsolete`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetDrumKnobDescriptionObsolete")] pub fn MusicGetDrumKnobDescriptionObsolete(mc: MusicComponent, knobIndex: i32, mkd: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetInstrumentKnobDescriptionObsolete`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetInstrumentKnobDescriptionObsolete")] pub fn MusicGetInstrumentKnobDescriptionObsolete(mc: MusicComponent, knobIndex: i32, mkd: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `MusicGetKnobDescriptionObsolete`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MusicGetKnobDescriptionObsolete")] pub fn MusicGetKnobDescriptionObsolete(mc: MusicComponent, knobIndex: i32, mkd: *mut c_void) -> ComponentResult;
}

/// `NewMovieFromDataFork64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewMovieFromDataFork64(theMovie: *mut Movie, fRefNum: i32, fileOffset: *const wide, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewMovieFromDataFork64")] fn NewMovieFromDataFork64(theMovie: *mut Movie, fRefNum: i32, fileOffset: *const wide, newMovieFlags: INTEGER, dataRefWasChanged: *mut Boolean) -> u32; }
    let __r = NewMovieFromDataFork64(theMovie, fRefNum, fileOffset, newMovieFlags, dataRefWasChanged);
    __r as OSErr
}

/// `OpenADataHandler`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn OpenADataHandler(dataRef: Handle, dataHandlerSubType: OSType, anchorDataRef: Handle, anchorDataRefType: OSType, tb: TimeBase, flags: i32, dh: *mut ComponentInstance) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_OpenADataHandler")] fn OpenADataHandler(dataRef: Handle, dataHandlerSubType: OSType, anchorDataRef: Handle, anchorDataRefType: OSType, tb: TimeBase, flags: i32, dh: *mut ComponentInstance) -> u32; }
    let __r = OpenADataHandler(dataRef, dataHandlerSubType, anchorDataRef, anchorDataRefType, tb, flags, dh);
    __r as OSErr
}

/// `PutMovieIntoDataFork64`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PutMovieIntoDataFork64(theMovie: Movie, fRefNum: i32, offset: *const wide, maxSize: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PutMovieIntoDataFork64")] fn PutMovieIntoDataFork64(theMovie: Movie, fRefNum: i32, offset: *const wide, maxSize: u32) -> u32; }
    let __r = PutMovieIntoDataFork64(theMovie, fRefNum, offset, maxSize);
    __r as OSErr
}

/// `QTBandwidthRequestForTimeBase`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTBandwidthRequestForTimeBase(tb: TimeBase, priority: i32, callback: QTBandwidthNotificationUPP, refcon: *const c_void, bwRef: *mut QTBandwidthReference, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTBandwidthRequestForTimeBase")] fn QTBandwidthRequestForTimeBase(tb: TimeBase, priority: i32, callback: QTBandwidthNotificationUPP, refcon: *const c_void, bwRef: *mut QTBandwidthReference, flags: i32) -> u32; }
    let __r = QTBandwidthRequestForTimeBase(tb, priority, callback, refcon, bwRef, flags);
    __r as OSErr
}

/// `QTDoTween`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTDoTween(tween: QTTweener, atTime: TimeValue, result: Handle, resultSize: *mut i32, tweenDataProc: TweenerDataUPP, tweenDataRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTDoTween")] fn QTDoTween(tween: QTTweener, atTime: TimeValue, result: Handle, resultSize: *mut i32, tweenDataProc: TweenerDataUPP, tweenDataRefCon: *mut c_void) -> u32; }
    let __r = QTDoTween(tween, atTime, result, resultSize, tweenDataProc, tweenDataRefCon);
    __r as OSErr
}

/// `QTGetDataRefMaxFileOffset`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetDataRefMaxFileOffset(movieH: Movie, dataRefType: OSType, dataRef: Handle, offset: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetDataRefMaxFileOffset")] fn QTGetDataRefMaxFileOffset(movieH: Movie, dataRefType: OSType, dataRef: Handle, offset: *mut i32) -> u32; }
    let __r = QTGetDataRefMaxFileOffset(movieH, dataRefType, dataRef, offset);
    __r as OSErr
}

/// `QTGetMIMETypeInfo`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTGetMIMETypeInfo(mimeStringStart: *const c_char, mimeStringLength: INTEGER, infoSelector: OSType, infoDataPtr: *mut c_void, infoDataSize: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetMIMETypeInfo")] fn QTGetMIMETypeInfo(mimeStringStart: *const c_char, mimeStringLength: INTEGER, infoSelector: OSType, infoDataPtr: *mut c_void, infoDataSize: *mut i32) -> u32; }
    let __r = QTGetMIMETypeInfo(mimeStringStart, mimeStringLength, infoSelector, infoDataPtr, infoDataSize);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetPixMapHandleGammaLevel`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixMapHandleGammaLevel")] pub fn QTGetPixMapHandleGammaLevel(pm: PixMapHandle) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetPixMapHandleRequestedGammaLevel`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixMapHandleRequestedGammaLevel")] pub fn QTGetPixMapHandleRequestedGammaLevel(pm: PixMapHandle) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetPixMapPtrGammaLevel`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixMapPtrGammaLevel")] pub fn QTGetPixMapPtrGammaLevel(pm: PixMapPtr) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTGetPixMapPtrRequestedGammaLevel`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTGetPixMapPtrRequestedGammaLevel")] pub fn QTGetPixMapPtrRequestedGammaLevel(pm: PixMapPtr) -> Fixed;
}

/// `QTParseTextHREF`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTParseTextHREF(href: *mut c_char, hrefLen: SInt32, inContainer: QTAtomContainer, outContainer: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTParseTextHREF")] fn QTParseTextHREF(href: *mut c_char, hrefLen: SInt32, inContainer: QTAtomContainer, outContainer: *mut QTAtomContainer) -> u32; }
    let __r = QTParseTextHREF(href, hrefLen, inContainer, outContainer);
    __r as OSErr
}

/// `QTScheduledBandwidthRelease`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTScheduledBandwidthRelease(sbwRef: QTScheduledBandwidthReference, flags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTScheduledBandwidthRelease")] fn QTScheduledBandwidthRelease(sbwRef: QTScheduledBandwidthReference, flags: i32) -> u32; }
    let __r = QTScheduledBandwidthRelease(sbwRef, flags);
    __r as OSErr
}

/// `QTSetPixMapHandleGammaLevel`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetPixMapHandleGammaLevel(pm: PixMapHandle, gammaLevel: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetPixMapHandleGammaLevel")] fn QTSetPixMapHandleGammaLevel(pm: PixMapHandle, gammaLevel: Fixed) -> u32; }
    let __r = QTSetPixMapHandleGammaLevel(pm, gammaLevel);
    __r as OSErr
}

/// `QTSetPixMapHandleRequestedGammaLevel`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetPixMapHandleRequestedGammaLevel(pm: PixMapHandle, requestedGammaLevel: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetPixMapHandleRequestedGammaLevel")] fn QTSetPixMapHandleRequestedGammaLevel(pm: PixMapHandle, requestedGammaLevel: Fixed) -> u32; }
    let __r = QTSetPixMapHandleRequestedGammaLevel(pm, requestedGammaLevel);
    __r as OSErr
}

/// `QTSetPixMapPtrGammaLevel`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetPixMapPtrGammaLevel(pm: PixMapPtr, gammaLevel: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetPixMapPtrGammaLevel")] fn QTSetPixMapPtrGammaLevel(pm: PixMapPtr, gammaLevel: Fixed) -> u32; }
    let __r = QTSetPixMapPtrGammaLevel(pm, gammaLevel);
    __r as OSErr
}

/// `QTSetPixMapPtrRequestedGammaLevel`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSetPixMapPtrRequestedGammaLevel(pm: PixMapPtr, requestedGammaLevel: Fixed) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSetPixMapPtrRequestedGammaLevel")] fn QTSetPixMapPtrRequestedGammaLevel(pm: PixMapPtr, requestedGammaLevel: Fixed) -> u32; }
    let __r = QTSetPixMapPtrRequestedGammaLevel(pm, requestedGammaLevel);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTVideoOutputGetIndImageDecompressor`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTVideoOutputGetIndImageDecompressor")] pub fn QTVideoOutputGetIndImageDecompressor(vo: QTVideoOutputComponent, index: i32, codec: *mut Component) -> ComponentResult;
}

/// `QuadToQuadMatrix`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QuadToQuadMatrix(source: *const Fixed, dest: *const Fixed, map: *mut MatrixRecord) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QuadToQuadMatrix")] fn QuadToQuadMatrix(source: *const Fixed, dest: *const Fixed, map: *mut MatrixRecord) -> u32; }
    let __r = QuadToQuadMatrix(source, dest, map);
    __r as OSErr
}

/// `ReplaceDSequenceImageDescription`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ReplaceDSequenceImageDescription(seqID: ImageSequence, newDesc: ImageDescriptionHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ReplaceDSequenceImageDescription")] fn ReplaceDSequenceImageDescription(seqID: ImageSequence, newDesc: ImageDescriptionHandle) -> u32; }
    let __r = ReplaceDSequenceImageDescription(seqID, newDesc);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SCAsyncIdle`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SCAsyncIdle")] pub fn SCAsyncIdle(ci: ComponentInstance) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetDataOutputStorageSpaceRemaining64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetDataOutputStorageSpaceRemaining64")] pub fn SGGetDataOutputStorageSpaceRemaining64(s: SeqGrabComponent, sgOut: SGOutput, space: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGGetStorageSpaceRemaining64`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGGetStorageSpaceRemaining64")] pub fn SGGetStorageSpaceRemaining64(s: SeqGrabComponent, bytes: *mut wide) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SGPanelGetDitl`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SGPanelGetDitl")] pub fn SGPanelGetDitl(s: SeqGrabComponent, ditl: *mut Handle) -> ComponentResult;
}

/// `SetDSequenceFlags`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetDSequenceFlags(seqID: ImageSequence, flags: i32, flagsMask: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDSequenceFlags")] fn SetDSequenceFlags(seqID: ImageSequence, flags: i32, flagsMask: i32) -> u32; }
    let __r = SetDSequenceFlags(seqID, flags, flagsMask);
    __r as OSErr
}

/// `SetMovieAnchorDataRef`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMovieAnchorDataRef(theMovie: Movie, dataRef: Handle, dataRefType: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieAnchorDataRef")] fn SetMovieAnchorDataRef(theMovie: Movie, dataRef: Handle, dataRefType: OSType) -> u32; }
    let __r = SetMovieAnchorDataRef(theMovie, dataRef, dataRefType);
    __r as OSErr
}

/// `SetMoviePropertyAtom`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetMoviePropertyAtom(theMovie: Movie, propertyAtom: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMoviePropertyAtom")] fn SetMoviePropertyAtom(theMovie: Movie, propertyAtom: QTAtomContainer) -> u32; }
    let __r = SetMoviePropertyAtom(theMovie, propertyAtom);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetMovieVideoOutput`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetMovieVideoOutput")] pub fn SetMovieVideoOutput(theMovie: Movie, vout: ComponentInstance);
}

/// `SetQuickTimePreference`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetQuickTimePreference(preferenceType: OSType, preferenceAtom: QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetQuickTimePreference")] fn SetQuickTimePreference(preferenceType: OSType, preferenceAtom: QTAtomContainer) -> u32; }
    let __r = SetQuickTimePreference(preferenceType, preferenceAtom);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaGetProperty`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaGetProperty")] pub fn SpriteMediaGetProperty(mh: MediaHandler, spriteIndex: INTEGER, propertyType: i32, propertyValue: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaHitTestSprites`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaHitTestSprites")] pub fn SpriteMediaHitTestSprites(mh: MediaHandler, flags: i32, loc: Point, spriteHitIndex: *mut INTEGER) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpriteMediaSetProperty`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpriteMediaSetProperty")] pub fn SpriteMediaSetProperty(mh: MediaHandler, spriteIndex: INTEGER, propertyType: i32, propertyValue: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TextMediaGetTextProperty`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextMediaGetTextProperty")] pub fn TextMediaGetTextProperty(mh: MediaHandler, atMediaTime: TimeValue, propertyType: i32, data: *mut c_void, dataSize: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UnsignedFixMulDiv`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UnsignedFixMulDiv")] pub fn UnsignedFixMulDiv(src: Fixed, mul: Fixed, divisor: Fixed) -> Fixed;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VideoMediaGetCodecParameter`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VideoMediaGetCodecParameter")] pub fn VideoMediaGetCodecParameter(mh: MediaHandler, cType: CodecType, parameterID: OSType, outParameterData: Handle) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `VideoMediaSetCodecParameter`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_VideoMediaSetCodecParameter")] pub fn VideoMediaSetCodecParameter(mh: MediaHandler, cType: CodecType, parameterID: OSType, parameterChangeSeed: i32, dataPtr: *mut c_void, dataSize: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddAttribute`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddAttribute")] pub fn XMLParseAddAttribute(aParser: ComponentInstance, elementID: UInt32, nameSpaceID: UInt32, attributeName: *mut c_char, attributeID: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddAttributeAndValue`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddAttributeAndValue")] pub fn XMLParseAddAttributeAndValue(aParser: ComponentInstance, elementID: UInt32, nameSpaceID: UInt32, attributeName: *mut c_char, attributeID: *mut UInt32, attributeValueKind: UInt32, attributeValueKindInfo: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddAttributeValueKind`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddAttributeValueKind")] pub fn XMLParseAddAttributeValueKind(aParser: ComponentInstance, elementID: UInt32, attributeID: UInt32, attributeValueKind: UInt32, attributeValueKindInfo: *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddElement`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddElement")] pub fn XMLParseAddElement(aParser: ComponentInstance, elementName: *mut c_char, nameSpaceID: UInt32, elementID: *mut UInt32, elementFlags: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddMultipleAttributes`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddMultipleAttributes")] pub fn XMLParseAddMultipleAttributes(aParser: ComponentInstance, elementID: UInt32, nameSpaceIDs: *mut UInt32, attributeNames: *mut c_char, attributeIDs: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddMultipleAttributesAndValues`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddMultipleAttributesAndValues")] pub fn XMLParseAddMultipleAttributesAndValues(aParser: ComponentInstance, elementID: UInt32, nameSpaceIDs: *mut UInt32, attributeNames: *mut c_char, attributeIDs: *mut UInt32, attributeValueKinds: *mut UInt32, attributeValueKindInfos: *mut *mut c_void) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseAddNameSpace`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseAddNameSpace")] pub fn XMLParseAddNameSpace(aParser: ComponentInstance, nameSpaceURL: *mut c_char, nameSpaceID: *mut UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseDataRef`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseDataRef")] pub fn XMLParseDataRef(aParser: ComponentInstance, dataRef: Handle, dataRefType: OSType, parseFlags: i32, document: *mut XMLDoc) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseDisposeXMLDoc`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseDisposeXMLDoc")] pub fn XMLParseDisposeXMLDoc(aParser: ComponentInstance, document: XMLDoc) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseFile`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseFile")] pub fn XMLParseFile(aParser: ComponentInstance, fileSpec: ConstFSSpecPtr, parseFlags: i32, document: *mut XMLDoc) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseGetDetailedParseError`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseGetDetailedParseError")] pub fn XMLParseGetDetailedParseError(aParser: ComponentInstance, errorLine: *mut i32, errDesc: StringPtr) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetCharDataHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetCharDataHandler")] pub fn XMLParseSetCharDataHandler(aParser: ComponentInstance, charData: CharDataHandlerUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetCommentHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetCommentHandler")] pub fn XMLParseSetCommentHandler(aParser: ComponentInstance, comment: CommentHandlerUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetEndDocumentHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetEndDocumentHandler")] pub fn XMLParseSetEndDocumentHandler(aParser: ComponentInstance, endDocument: EndDocumentHandlerUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetEndElementHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetEndElementHandler")] pub fn XMLParseSetEndElementHandler(aParser: ComponentInstance, endElement: EndElementHandlerUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetEventParseRefCon`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetEventParseRefCon")] pub fn XMLParseSetEventParseRefCon(aParser: ComponentInstance, refcon: i32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetOffsetAndLimit`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetOffsetAndLimit")] pub fn XMLParseSetOffsetAndLimit(aParser: ComponentInstance, offset: UInt32, limit: UInt32) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetPreprocessInstructionHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetPreprocessInstructionHandler")] pub fn XMLParseSetPreprocessInstructionHandler(aParser: ComponentInstance, preprocessInstruction: PreprocessInstructionHandlerUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetStartDocumentHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetStartDocumentHandler")] pub fn XMLParseSetStartDocumentHandler(aParser: ComponentInstance, startDocument: StartDocumentHandlerUPP) -> ComponentResult;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `XMLParseSetStartElementHandler`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_XMLParseSetStartElementHandler")] pub fn XMLParseSetStartElementHandler(aParser: ComponentInstance, startElement: StartElementHandlerUPP) -> ComponentResult;
}

/// `InitializeQTS`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitializeQTS() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitializeQTS")] fn InitializeQTS() -> u32; }
    let __r = InitializeQTS();
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `QTSAllocMemPtr`, from the SDK's `QuickTime5`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSAllocMemPtr")] pub fn QTSAllocMemPtr(inByteCount: UInt32, inFlags: SInt32) -> QTSMemPtr;
}

/// `QTSDisposePresentation`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSDisposePresentation(inPresentation: QTSPresentation, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSDisposePresentation")] fn QTSDisposePresentation(inPresentation: QTSPresentation, inFlags: SInt32) -> u32; }
    let __r = QTSDisposePresentation(inPresentation, inFlags);
    __r as OSErr
}

/// `QTSDisposeStatHelper`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSDisposeStatHelper(inStatHelper: QTSStatHelper) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSDisposeStatHelper")] fn QTSDisposeStatHelper(inStatHelper: QTSStatHelper) -> u32; }
    let __r = QTSDisposeStatHelper(inStatHelper);
    __r as OSErr
}

/// `QTSDisposeStream`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSDisposeStream(inStream: QTSStream, inFlags: SInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSDisposeStream")] fn QTSDisposeStream(inStream: QTSStream, inFlags: SInt32) -> u32; }
    let __r = QTSDisposeStream(inStream, inFlags);
    __r as OSErr
}

/// `QTSFindMediaPacketizer`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSFindMediaPacketizer(inPacketizerinfo: MediaPacketizerRequirementsPtr, inSampleDescription: SampleDescriptionHandle, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSFindMediaPacketizer")] fn QTSFindMediaPacketizer(inPacketizerinfo: MediaPacketizerRequirementsPtr, inSampleDescription: SampleDescriptionHandle, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> u32; }
    let __r = QTSFindMediaPacketizer(inPacketizerinfo, inSampleDescription, inSortInfo, outPacketizerList);
    __r as OSErr
}

/// `QTSFindMediaPacketizerForPayloadID`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSFindMediaPacketizerForPayloadID(payloadID: i32, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSFindMediaPacketizerForPayloadID")] fn QTSFindMediaPacketizerForPayloadID(payloadID: i32, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> u32; }
    let __r = QTSFindMediaPacketizerForPayloadID(payloadID, inSortInfo, outPacketizerList);
    __r as OSErr
}

/// `QTSFindMediaPacketizerForPayloadName`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSFindMediaPacketizerForPayloadName(payloadName: *const c_char, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSFindMediaPacketizerForPayloadName")] fn QTSFindMediaPacketizerForPayloadName(payloadName: *const c_char, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> u32; }
    let __r = QTSFindMediaPacketizerForPayloadName(payloadName, inSortInfo, outPacketizerList);
    __r as OSErr
}

/// `QTSFindMediaPacketizerForTrack`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSFindMediaPacketizerForTrack(inTrack: Track, inSampleDescriptionIndex: i32, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSFindMediaPacketizerForTrack")] fn QTSFindMediaPacketizerForTrack(inTrack: Track, inSampleDescriptionIndex: i32, inSortInfo: RTPPayloadSortRequestPtr, outPacketizerList: *mut QTAtomContainer) -> u32; }
    let __r = QTSFindMediaPacketizerForTrack(inTrack, inSampleDescriptionIndex, inSortInfo, outPacketizerList);
    __r as OSErr
}

/// `QTSFindReassemblerForPayloadID`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSFindReassemblerForPayloadID(inPayloadID: UInt8, inSortInfo: *mut RTPPayloadSortRequest, outReassemblerList: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSFindReassemblerForPayloadID")] fn QTSFindReassemblerForPayloadID(inPayloadID: UInt8, inSortInfo: *mut RTPPayloadSortRequest, outReassemblerList: *mut QTAtomContainer) -> u32; }
    let __r = QTSFindReassemblerForPayloadID(inPayloadID, inSortInfo, outReassemblerList);
    __r as OSErr
}

/// `QTSFindReassemblerForPayloadName`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSFindReassemblerForPayloadName(inPayloadName: *const c_char, inSortInfo: *mut RTPPayloadSortRequest, outReassemblerList: *mut QTAtomContainer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSFindReassemblerForPayloadName")] fn QTSFindReassemblerForPayloadName(inPayloadName: *const c_char, inSortInfo: *mut RTPPayloadSortRequest, outReassemblerList: *mut QTAtomContainer) -> u32; }
    let __r = QTSFindReassemblerForPayloadName(inPayloadName, inSortInfo, outReassemblerList);
    __r as OSErr
}

/// `QTSGetErrorString`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSGetErrorString(inErrorCode: SInt32, inMaxErrorStringLength: UInt32, outErrorString: *mut c_char, inFlags: SInt32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSGetErrorString")] fn QTSGetErrorString(inErrorCode: SInt32, inMaxErrorStringLength: UInt32, outErrorString: *mut c_char, inFlags: SInt32) -> u32; }
    let __r = QTSGetErrorString(inErrorCode, inMaxErrorStringLength, outErrorString, inFlags);
    __r as Boolean
}

/// `QTSGetNetworkAppName`, from the SDK's `QuickTime5`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn QTSGetNetworkAppName(inFlags: SInt32, outCStringPtr: *mut *mut c_char) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_QTSGetNetworkAppName")] fn QTSGetNetworkAppName(inFlags: SInt32, outCStringPtr: *mut *mut c_char) -> u32; }
    let __r = QTSGetNetworkAppName(inFlags, outCStringPtr);
    __r as OSErr
}
