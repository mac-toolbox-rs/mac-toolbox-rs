/// How a `DataProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDataProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `DataProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDataUPP(userRoutine: DataProcPtr) -> DataUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DataProcPtr, DataUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DataProcPtr, ProcPtr>(userRoutine), uppDataProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDataUPP(userUPP: DataUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type FlushUPP = UniversalProcPtr;
/// How a `FlushProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppFlushProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `FlushProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewFlushUPP(userRoutine: FlushProcPtr) -> FlushUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<FlushProcPtr, FlushUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<FlushProcPtr, ProcPtr>(userRoutine), uppFlushProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeFlushUPP(userUPP: FlushUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CompletionUPP = UniversalProcPtr;
/// How a `CompletionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCompletionProcInfo: ProcInfoType = 0x00000E80;
/// What the Toolbox takes for a `CompletionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCompletionUPP(userRoutine: CompletionProcPtr) -> CompletionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CompletionProcPtr, CompletionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CompletionProcPtr, ProcPtr>(userRoutine), uppCompletionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCompletionUPP(userUPP: CompletionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ProgressUPP = UniversalProcPtr;
/// How a `ProgressProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppProgressProcInfo: ProcInfoType = 0x00000FA0;
/// What the Toolbox takes for a `ProgressProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewProgressUPP(userRoutine: ProgressProcPtr) -> ProgressUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ProgressProcPtr, ProgressUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ProgressProcPtr, ProcPtr>(userRoutine), uppProgressProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeProgressUPP(userUPP: ProgressUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type StdPixUPP = UniversalProcPtr;
/// How a `StdPixProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppStdPixProcInfo: ProcInfoType = 0x002FEFC0;
/// What the Toolbox takes for a `StdPixProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewStdPixUPP(userRoutine: StdPixProcPtr) -> StdPixUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<StdPixProcPtr, StdPixUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<StdPixProcPtr, ProcPtr>(userRoutine), uppStdPixProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeStdPixUPP(userUPP: StdPixUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AlignmentUPP = UniversalProcPtr;
/// How a `AlignmentProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAlignmentProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `AlignmentProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAlignmentUPP(userRoutine: AlignmentProcPtr) -> AlignmentUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AlignmentProcPtr, AlignmentUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AlignmentProcPtr, ProcPtr>(userRoutine), uppAlignmentProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAlignmentUPP(userUPP: AlignmentUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MovieRgnCoverUPP = UniversalProcPtr;
/// How a `MovieRgnCoverProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMovieRgnCoverProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `MovieRgnCoverProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMovieRgnCoverUPP(userRoutine: MovieRgnCoverProcPtr) -> MovieRgnCoverUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MovieRgnCoverProcPtr, MovieRgnCoverUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MovieRgnCoverProcPtr, ProcPtr>(userRoutine), uppMovieRgnCoverProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMovieRgnCoverUPP(userUPP: MovieRgnCoverUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MovieProgressUPP = UniversalProcPtr;
/// How a `MovieProgressProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMovieProgressProcInfo: ProcInfoType = 0x0000FAE0;
/// What the Toolbox takes for a `MovieProgressProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMovieProgressUPP(userRoutine: MovieProgressProcPtr) -> MovieProgressUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MovieProgressProcPtr, MovieProgressUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MovieProgressProcPtr, ProcPtr>(userRoutine), uppMovieProgressProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMovieProgressUPP(userUPP: MovieProgressUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QTCallBackUPP = UniversalProcPtr;
/// How a `QTCallBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQTCallBackProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `QTCallBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQTCallBackUPP(userRoutine: QTCallBackProcPtr) -> QTCallBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QTCallBackProcPtr, QTCallBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QTCallBackProcPtr, ProcPtr>(userRoutine), uppQTCallBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQTCallBackUPP(userUPP: QTCallBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MoviePreviewCallOutUPP = UniversalProcPtr;
/// How a `MoviePreviewCallOutProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMoviePreviewCallOutProcInfo: ProcInfoType = 0x000000D0;
/// What the Toolbox takes for a `MoviePreviewCallOutProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMoviePreviewCallOutUPP(userRoutine: MoviePreviewCallOutProcPtr) -> MoviePreviewCallOutUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MoviePreviewCallOutProcPtr, MoviePreviewCallOutUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MoviePreviewCallOutProcPtr, ProcPtr>(userRoutine), uppMoviePreviewCallOutProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMoviePreviewCallOutUPP(userUPP: MoviePreviewCallOutUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ErrorUPP = UniversalProcPtr;
/// How a `ErrorProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppErrorProcInfo: ProcInfoType = 0x00000380;
/// What the Toolbox takes for a `ErrorProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewErrorUPP(userRoutine: ErrorProcPtr) -> ErrorUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ErrorProcPtr, ErrorUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ErrorProcPtr, ProcPtr>(userRoutine), uppErrorProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeErrorUPP(userUPP: ErrorUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TextMediaUPP = UniversalProcPtr;
/// How a `TextMediaProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTextMediaProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `TextMediaProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTextMediaUPP(userRoutine: TextMediaProcPtr) -> TextMediaUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TextMediaProcPtr, TextMediaUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TextMediaProcPtr, ProcPtr>(userRoutine), uppTextMediaProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTextMediaUPP(userUPP: TextMediaUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MCActionFilterUPP = UniversalProcPtr;
/// How a `MCActionFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMCActionFilterProcInfo: ProcInfoType = 0x00000FD0;
/// What the Toolbox takes for a `MCActionFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMCActionFilterUPP(userRoutine: MCActionFilterProcPtr) -> MCActionFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MCActionFilterProcPtr, MCActionFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MCActionFilterProcPtr, ProcPtr>(userRoutine), uppMCActionFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMCActionFilterUPP(userUPP: MCActionFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MCActionFilterWithRefConUPP = UniversalProcPtr;
/// How a `MCActionFilterWithRefConProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMCActionFilterWithRefConProcInfo: ProcInfoType = 0x00003ED0;
/// What the Toolbox takes for a `MCActionFilterWithRefConProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMCActionFilterWithRefConUPP(userRoutine: MCActionFilterWithRefConProcPtr) -> MCActionFilterWithRefConUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MCActionFilterWithRefConProcPtr, MCActionFilterWithRefConUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MCActionFilterWithRefConProcPtr, ProcPtr>(userRoutine), uppMCActionFilterWithRefConProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMCActionFilterWithRefConUPP(userUPP: MCActionFilterWithRefConUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SGDataUPP = UniversalProcPtr;
/// How a `SGDataProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSGDataProcInfo: ProcInfoType = 0x003BFFE0;
/// What the Toolbox takes for a `SGDataProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSGDataUPP(userRoutine: SGDataProcPtr) -> SGDataUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SGDataProcPtr, SGDataUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SGDataProcPtr, ProcPtr>(userRoutine), uppSGDataProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSGDataUPP(userUPP: SGDataUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SGModalFilterUPP = UniversalProcPtr;
/// How a `SGModalFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSGModalFilterProcInfo: ProcInfoType = 0x00003FD0;
/// What the Toolbox takes for a `SGModalFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSGModalFilterUPP(userRoutine: SGModalFilterProcPtr) -> SGModalFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SGModalFilterProcPtr, SGModalFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SGModalFilterProcPtr, ProcPtr>(userRoutine), uppSGModalFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSGModalFilterUPP(userUPP: SGModalFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type GrabUPP = UniversalProcPtr;
/// How a `GrabProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGrabProcInfo: ProcInfoType = 0x00000EF0;
/// What the Toolbox takes for a `GrabProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGrabUPP(userRoutine: GrabProcPtr) -> GrabUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GrabProcPtr, GrabUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GrabProcPtr, ProcPtr>(userRoutine), uppGrabProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGrabUPP(userUPP: GrabUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type GrabCompleteUPP = UniversalProcPtr;
/// How a `GrabCompleteProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGrabCompleteProcInfo: ProcInfoType = 0x00003EF0;
/// What the Toolbox takes for a `GrabCompleteProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGrabCompleteUPP(userRoutine: GrabCompleteProcPtr) -> GrabCompleteUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GrabCompleteProcPtr, GrabCompleteUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GrabCompleteProcPtr, ProcPtr>(userRoutine), uppGrabCompleteProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGrabCompleteUPP(userUPP: GrabCompleteUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DisplayUPP = UniversalProcPtr;
/// How a `DisplayProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDisplayProcInfo: ProcInfoType = 0x0000FEF0;
/// What the Toolbox takes for a `DisplayProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDisplayUPP(userRoutine: DisplayProcPtr) -> DisplayUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DisplayProcPtr, DisplayUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DisplayProcPtr, ProcPtr>(userRoutine), uppDisplayProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDisplayUPP(userUPP: DisplayUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CompressUPP = UniversalProcPtr;
/// How a `CompressProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCompressProcInfo: ProcInfoType = 0x00000EF0;
/// What the Toolbox takes for a `CompressProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCompressUPP(userRoutine: CompressProcPtr) -> CompressUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CompressProcPtr, CompressUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CompressProcPtr, ProcPtr>(userRoutine), uppCompressProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCompressUPP(userUPP: CompressUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type CompressCompleteUPP = UniversalProcPtr;
/// How a `CompressCompleteProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppCompressCompleteProcInfo: ProcInfoType = 0x0000FEF0;
/// What the Toolbox takes for a `CompressCompleteProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewCompressCompleteUPP(userRoutine: CompressCompleteProcPtr) -> CompressCompleteUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<CompressCompleteProcPtr, CompressCompleteUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<CompressCompleteProcPtr, ProcPtr>(userRoutine), uppCompressCompleteProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeCompressCompleteUPP(userUPP: CompressCompleteUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type AddFrameUPP = UniversalProcPtr;
/// How a `AddFrameProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppAddFrameProcInfo: ProcInfoType = 0x0003FEF0;
/// What the Toolbox takes for a `AddFrameProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewAddFrameUPP(userRoutine: AddFrameProcPtr) -> AddFrameUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<AddFrameProcPtr, AddFrameUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<AddFrameProcPtr, ProcPtr>(userRoutine), uppAddFrameProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeAddFrameUPP(userUPP: AddFrameUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TransferFrameUPP = UniversalProcPtr;
/// How a `TransferFrameProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTransferFrameProcInfo: ProcInfoType = 0x0000FEF0;
/// What the Toolbox takes for a `TransferFrameProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTransferFrameUPP(userRoutine: TransferFrameProcPtr) -> TransferFrameUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TransferFrameProcPtr, TransferFrameUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TransferFrameProcPtr, ProcPtr>(userRoutine), uppTransferFrameProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTransferFrameUPP(userUPP: TransferFrameUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type GrabCompressCompleteUPP = UniversalProcPtr;
/// How a `GrabCompressCompleteProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGrabCompressCompleteProcInfo: ProcInfoType = 0x0000FFF0;
/// What the Toolbox takes for a `GrabCompressCompleteProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGrabCompressCompleteUPP(userRoutine: GrabCompressCompleteProcPtr) -> GrabCompressCompleteUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GrabCompressCompleteProcPtr, GrabCompressCompleteUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GrabCompressCompleteProcPtr, ProcPtr>(userRoutine), uppGrabCompressCompleteProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGrabCompressCompleteUPP(userUPP: GrabCompressCompleteUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type DisplayCompressUPP = UniversalProcPtr;
/// How a `DisplayCompressProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppDisplayCompressProcInfo: ProcInfoType = 0x0003FFF0;
/// What the Toolbox takes for a `DisplayCompressProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewDisplayCompressUPP(userRoutine: DisplayCompressProcPtr) -> DisplayCompressUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<DisplayCompressProcPtr, DisplayCompressUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<DisplayCompressProcPtr, ProcPtr>(userRoutine), uppDisplayCompressProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeDisplayCompressUPP(userUPP: DisplayCompressUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type VdigIntUPP = UniversalProcPtr;
/// How a `VdigIntProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppVdigIntProcInfo: ProcInfoType = 0x000003C0;
/// What the Toolbox takes for a `VdigIntProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewVdigIntUPP(userRoutine: VdigIntProcPtr) -> VdigIntUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<VdigIntProcPtr, VdigIntUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<VdigIntProcPtr, ProcPtr>(userRoutine), uppVdigIntProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeVdigIntUPP(userUPP: VdigIntUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SCModalFilterUPP = UniversalProcPtr;
/// How a `SCModalFilterProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSCModalFilterProcInfo: ProcInfoType = 0x00003FD0;
/// What the Toolbox takes for a `SCModalFilterProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSCModalFilterUPP(userRoutine: SCModalFilterProcPtr) -> SCModalFilterUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SCModalFilterProcPtr, SCModalFilterUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SCModalFilterProcPtr, ProcPtr>(userRoutine), uppSCModalFilterProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSCModalFilterUPP(userUPP: SCModalFilterUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SCModalHookUPP = UniversalProcPtr;
/// How a `SCModalHookProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSCModalHookProcInfo: ProcInfoType = 0x00003EE0;
/// What the Toolbox takes for a `SCModalHookProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSCModalHookUPP(userRoutine: SCModalHookProcPtr) -> SCModalHookUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SCModalHookProcPtr, SCModalHookUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SCModalHookProcPtr, ProcPtr>(userRoutine), uppSCModalHookProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSCModalHookUPP(userUPP: SCModalHookUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ICMProgressUPP = UniversalProcPtr;
/// How a `ICMProgressProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppICMProgressProcInfo: ProcInfoType = 0x00000FA0;
/// What the Toolbox takes for a `ICMProgressProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewICMProgressUPP(userRoutine: ICMProgressProcPtr) -> ICMProgressUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ICMProgressProcPtr, ICMProgressUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ICMProgressProcPtr, ProcPtr>(userRoutine), uppICMProgressProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeICMProgressUPP(userUPP: ICMProgressUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ICMCompletionUPP = UniversalProcPtr;
/// How a `ICMCompletionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppICMCompletionProcInfo: ProcInfoType = 0x00000E80;
/// What the Toolbox takes for a `ICMCompletionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewICMCompletionUPP(userRoutine: ICMCompletionProcPtr) -> ICMCompletionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ICMCompletionProcPtr, ICMCompletionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ICMCompletionProcPtr, ProcPtr>(userRoutine), uppICMCompletionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeICMCompletionUPP(userUPP: ICMCompletionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type GetMovieUPP = UniversalProcPtr;
/// How a `GetMovieProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppGetMovieProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `GetMovieProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewGetMovieUPP(userRoutine: GetMovieProcPtr) -> GetMovieUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<GetMovieProcPtr, GetMovieUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<GetMovieProcPtr, ProcPtr>(userRoutine), uppGetMovieProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeGetMovieUPP(userUPP: GetMovieUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MovieDrawingCompleteUPP = UniversalProcPtr;
/// How a `MovieDrawingCompleteProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMovieDrawingCompleteProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `MovieDrawingCompleteProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMovieDrawingCompleteUPP(userRoutine: MovieDrawingCompleteProcPtr) -> MovieDrawingCompleteUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MovieDrawingCompleteProcPtr, MovieDrawingCompleteUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MovieDrawingCompleteProcPtr, ProcPtr>(userRoutine), uppMovieDrawingCompleteProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMovieDrawingCompleteUPP(userUPP: MovieDrawingCompleteUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MovieExportGetDataUPP = UniversalProcPtr;
/// How a `MovieExportGetDataProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMovieExportGetDataProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `MovieExportGetDataProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMovieExportGetDataUPP(userRoutine: MovieExportGetDataProcPtr) -> MovieExportGetDataUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MovieExportGetDataProcPtr, MovieExportGetDataUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MovieExportGetDataProcPtr, ProcPtr>(userRoutine), uppMovieExportGetDataProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMovieExportGetDataUPP(userUPP: MovieExportGetDataUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type MovieExportGetPropertyUPP = UniversalProcPtr;
/// How a `MovieExportGetPropertyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppMovieExportGetPropertyProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `MovieExportGetPropertyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewMovieExportGetPropertyUPP(userRoutine: MovieExportGetPropertyProcPtr) -> MovieExportGetPropertyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<MovieExportGetPropertyProcPtr, MovieExportGetPropertyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<MovieExportGetPropertyProcPtr, ProcPtr>(userRoutine), uppMovieExportGetPropertyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeMovieExportGetPropertyUPP(userUPP: MovieExportGetPropertyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TunePlayCallBackUPP = UniversalProcPtr;
/// How a `TunePlayCallBackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTunePlayCallBackProcInfo: ProcInfoType = 0x00000FC0;
/// What the Toolbox takes for a `TunePlayCallBackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTunePlayCallBackUPP(userRoutine: TunePlayCallBackProcPtr) -> TunePlayCallBackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TunePlayCallBackProcPtr, TunePlayCallBackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TunePlayCallBackProcPtr, ProcPtr>(userRoutine), uppTunePlayCallBackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTunePlayCallBackUPP(userUPP: TunePlayCallBackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type BackBufferImagingUPP = UniversalProcPtr;
/// How a `BackBufferImagingProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppBackBufferImagingProcInfo: ProcInfoType = 0x0003FBE0;
/// What the Toolbox takes for a `BackBufferImagingProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewBackBufferImagingUPP(userRoutine: BackBufferImagingProcPtr) -> BackBufferImagingUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<BackBufferImagingProcPtr, BackBufferImagingUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<BackBufferImagingProcPtr, ProcPtr>(userRoutine), uppBackBufferImagingProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeBackBufferImagingUPP(userUPP: BackBufferImagingUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QTVRMouseOverHotSpotUPP = UniversalProcPtr;
/// How a `QTVRMouseOverHotSpotProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQTVRMouseOverHotSpotProcInfo: ProcInfoType = 0x00003FE0;
/// What the Toolbox takes for a `QTVRMouseOverHotSpotProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQTVRMouseOverHotSpotUPP(userRoutine: QTVRMouseOverHotSpotProcPtr) -> QTVRMouseOverHotSpotUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QTVRMouseOverHotSpotProcPtr, QTVRMouseOverHotSpotUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QTVRMouseOverHotSpotProcPtr, ProcPtr>(userRoutine), uppQTVRMouseOverHotSpotProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQTVRMouseOverHotSpotUPP(userUPP: QTVRMouseOverHotSpotUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QTVREnteringNodeUPP = UniversalProcPtr;
/// How a `QTVREnteringNodeProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQTVREnteringNodeProcInfo: ProcInfoType = 0x00000FE0;
/// What the Toolbox takes for a `QTVREnteringNodeProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQTVREnteringNodeUPP(userRoutine: QTVREnteringNodeProcPtr) -> QTVREnteringNodeUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QTVREnteringNodeProcPtr, QTVREnteringNodeUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QTVREnteringNodeProcPtr, ProcPtr>(userRoutine), uppQTVREnteringNodeProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQTVREnteringNodeUPP(userUPP: QTVREnteringNodeUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QTVRLeavingNodeUPP = UniversalProcPtr;
/// How a `QTVRLeavingNodeProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQTVRLeavingNodeProcInfo: ProcInfoType = 0x0000FFE0;
/// What the Toolbox takes for a `QTVRLeavingNodeProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQTVRLeavingNodeUPP(userRoutine: QTVRLeavingNodeProcPtr) -> QTVRLeavingNodeUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QTVRLeavingNodeProcPtr, QTVRLeavingNodeUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QTVRLeavingNodeProcPtr, ProcPtr>(userRoutine), uppQTVRLeavingNodeProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQTVRLeavingNodeUPP(userUPP: QTVRLeavingNodeUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type ImagingCompleteUPP = UniversalProcPtr;
/// How a `ImagingCompleteProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppImagingCompleteProcInfo: ProcInfoType = 0x000003E0;
/// What the Toolbox takes for a `ImagingCompleteProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewImagingCompleteUPP(userRoutine: ImagingCompleteProcPtr) -> ImagingCompleteUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<ImagingCompleteProcPtr, ImagingCompleteUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<ImagingCompleteProcPtr, ProcPtr>(userRoutine), uppImagingCompleteProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeImagingCompleteUPP(userUPP: ImagingCompleteUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type QTVRInterceptUPP = UniversalProcPtr;
/// How a `QTVRInterceptProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppQTVRInterceptProcInfo: ProcInfoType = 0x00003FC0;
/// What the Toolbox takes for a `QTVRInterceptProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewQTVRInterceptUPP(userRoutine: QTVRInterceptProcPtr) -> QTVRInterceptUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<QTVRInterceptProcPtr, QTVRInterceptUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<QTVRInterceptProcPtr, ProcPtr>(userRoutine), uppQTVRInterceptProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeQTVRInterceptUPP(userUPP: QTVRInterceptUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TQAStandardNoticeMethodProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *mut c_void)>;

pub type TQAStandardNoticeMethodUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *mut c_void)>;

pub type TQABufferNoticeMethodProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQADevice, *const TQARect, *mut c_void)>;

pub type TQABufferNoticeMethodUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQADevice, *const TQARect, *mut c_void)>;

pub type TQAGetFloatProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagFloat) -> f32>;

pub type TQAGetFloatUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagFloat) -> f32>;

pub type TQASetFloatProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagFloat, f32)>;

pub type TQASetFloatUPP = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagFloat, f32)>;

pub type TQAGetIntProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagInt) -> u32>;

pub type TQAGetIntUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagInt) -> u32>;

pub type TQASetIntProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagInt, u32)>;

pub type TQASetIntUPP = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagInt, u32)>;

pub type TQAGetPtrProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagPtr) -> *mut c_void>;

pub type TQAGetPtrUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQATagPtr) -> *mut c_void>;

pub type TQASetPtrProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagPtr, *const c_void)>;

pub type TQASetPtrUPP = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, TQATagPtr, *const c_void)>;

pub type TQADrawPointProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud)>;

pub type TQADrawPointUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud)>;

pub type TQADrawLineProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud, *const TQAVGouraud)>;

pub type TQADrawLineUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud, *const TQAVGouraud)>;

pub type TQADrawTriGouraudProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud, *const TQAVGouraud, *const TQAVGouraud, u32)>;

pub type TQADrawTriGouraudUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVGouraud, *const TQAVGouraud, *const TQAVGouraud, u32)>;

pub type TQADrawTriTextureProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVTexture, *const TQAVTexture, *const TQAVTexture, u32)>;

pub type TQADrawTriTextureUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQAVTexture, *const TQAVTexture, *const TQAVTexture, u32)>;

pub type TQASubmitVerticesGouraudProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAVGouraud)>;

pub type TQASubmitVerticesGouraudUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAVGouraud)>;

pub type TQASubmitVerticesTextureProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAVTexture)>;

pub type TQASubmitVerticesTextureUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAVTexture)>;

pub type TQADrawTriMeshGouraudProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAIndexedTriangle)>;

pub type TQADrawTriMeshGouraudUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAIndexedTriangle)>;

pub type TQADrawTriMeshTextureProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAIndexedTriangle)>;

pub type TQADrawTriMeshTextureUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, *const TQAIndexedTriangle)>;

pub type TQADrawVGouraudProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, TQAVertexMode, *const TQAVGouraud, *const u32)>;

pub type TQADrawVGouraudUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, TQAVertexMode, *const TQAVGouraud, *const u32)>;

pub type TQADrawVTextureProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, TQAVertexMode, *const TQAVTexture, *const u32)>;

pub type TQADrawVTextureUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, u32, TQAVertexMode, *const TQAVTexture, *const u32)>;

pub type TQADrawBitmapProcPtr = ProcPtr;

pub type TQADrawBitmapUPP = ProcPtr;

pub type TQARenderStartProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQARect, *const TQADrawContext)>;

pub type TQARenderStartUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQARect, *const TQADrawContext)>;

pub type TQARenderEndProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQARect) -> TQAError>;

pub type TQARenderEndUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, *const TQARect) -> TQAError>;

pub type TQARenderAbortProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQARenderAbortUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQAFlushProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQAFlushUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQASyncProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQASyncUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext) -> TQAError>;

pub type TQAGetNoticeMethodProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQAMethodSelector, *mut TQANoticeMethod, *mut *mut c_void) -> TQAError>;

pub type TQAGetNoticeMethodUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQAMethodSelector, *mut TQANoticeMethod, *mut *mut c_void) -> TQAError>;

pub type TQASetNoticeMethodProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQAMethodSelector, TQANoticeMethod, *mut c_void) -> TQAError>;

pub type TQASetNoticeMethodUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADrawContext, TQAMethodSelector, TQANoticeMethod, *mut c_void) -> TQAError>;

pub type TQADrawPrivateNewProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, *const TQADevice, *const TQARect, *const TQAClip, u32) -> TQAError>;

pub type TQADrawPrivateNewUPP = ::core::option::Option<unsafe extern "C" fn(*mut TQADrawContext, *const TQADevice, *const TQARect, *const TQAClip, u32) -> TQAError>;

pub type TQADrawPrivateDeleteProcPtr = ProcPtr;

pub type TQADrawPrivateDeleteUPP = ProcPtr;

pub type TQAEngineCheckDeviceProcPtr = ::core::option::Option<unsafe extern "C" fn(*const TQADevice) -> TQAError>;

pub type TQAEngineCheckDeviceUPP = ::core::option::Option<unsafe extern "C" fn(*const TQADevice) -> TQAError>;

pub type TQAEngineGestaltProcPtr = ::core::option::Option<unsafe extern "C" fn(TQAGestaltSelector, *mut c_void) -> TQAError>;

pub type TQAEngineGestaltUPP = ::core::option::Option<unsafe extern "C" fn(TQAGestaltSelector, *mut c_void) -> TQAError>;

pub type TQAColorTableNewProcPtr = ProcPtr;

pub type TQAColorTableNewUPP = ProcPtr;

pub type TQAColorTableDeleteProcPtr = ProcPtr;

pub type TQAColorTableDeleteUPP = ProcPtr;

pub type TQATextureNewProcPtr = ProcPtr;

pub type TQATextureNewUPP = ProcPtr;

pub type TQATextureDetachProcPtr = ProcPtr;

pub type TQATextureDetachUPP = ProcPtr;

pub type TQATextureBindColorTableProcPtr = ProcPtr;

pub type TQATextureBindColorTableUPP = ProcPtr;

pub type TQATextureDeleteProcPtr = ProcPtr;

pub type TQATextureDeleteUPP = ProcPtr;

pub type TQABitmapNewProcPtr = ProcPtr;

pub type TQABitmapNewUPP = ProcPtr;

pub type TQABitmapDetachProcPtr = ProcPtr;

pub type TQABitmapDetachUPP = ProcPtr;

pub type TQABitmapBindColorTableProcPtr = ProcPtr;

pub type TQABitmapBindColorTableUPP = ProcPtr;

pub type TQABitmapDeleteProcPtr = ProcPtr;

pub type TQABitmapDeleteUPP = ProcPtr;

pub type TQAEngineGetMethodProcPtr = ::core::option::Option<unsafe extern "C" fn(TQAEngineMethodTag, *mut TQAEngineMethod) -> TQAError>;

pub type TQAEngineGetMethodUPP = ::core::option::Option<unsafe extern "C" fn(TQAEngineMethodTag, *mut TQAEngineMethod) -> TQAError>;

pub type StyleRunDirectionUPP = UniversalProcPtr;
/// How a `StyleRunDirectionProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppStyleRunDirectionProcInfo: ProcInfoType = 0x00000390;
/// What the Toolbox takes for a `StyleRunDirectionProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewStyleRunDirectionUPP(userRoutine: StyleRunDirectionProcPtr) -> StyleRunDirectionUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<StyleRunDirectionProcPtr, StyleRunDirectionUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<StyleRunDirectionProcPtr, ProcPtr>(userRoutine), uppStyleRunDirectionProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeStyleRunDirectionUPP(userUPP: StyleRunDirectionUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SndCallbackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(*mut SndChannel, *mut SndCommand)>;

pub type SndDoubleBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(SndChannelPtr, SndDoubleBufferPtr)>;

pub type SoundConverterFillBufferDataUPP = UniversalProcPtr;
/// How a `SoundConverterFillBufferDataProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSoundConverterFillBufferDataProcInfo: ProcInfoType = 0x000003D0;
/// What the Toolbox takes for a `SoundConverterFillBufferDataProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSoundConverterFillBufferDataUPP(userRoutine: SoundConverterFillBufferDataProcPtr) -> SoundConverterFillBufferDataUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SoundConverterFillBufferDataProcPtr, SoundConverterFillBufferDataUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SoundConverterFillBufferDataProcPtr, ProcPtr>(userRoutine), uppSoundConverterFillBufferDataProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSoundConverterFillBufferDataUPP(userUPP: SoundConverterFillBufferDataUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SoundParamUPP = UniversalProcPtr;
/// How a `SoundParamProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppSoundParamProcInfo: ProcInfoType = 0x000000D0;
/// What the Toolbox takes for a `SoundParamProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewSoundParamUPP(userRoutine: SoundParamProcPtr) -> SoundParamUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<SoundParamProcPtr, SoundParamUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<SoundParamProcPtr, ProcPtr>(userRoutine), uppSoundParamProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeSoundParamUPP(userUPP: SoundParamUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type SSpEventUPP = ::core::option::Option<unsafe extern "C" fn(*mut EventRecord) -> Boolean>;

pub type DlgHookProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, DialogPtr) -> INTEGER>;

pub type FileFilterProcPtr = ::core::option::Option<unsafe extern "pascal" fn(CInfoPBPtr) -> Boolean>;

pub type DlgHookYDProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, DialogPtr, *mut c_void) -> INTEGER>;

pub type FileFilterYDProcPtr = ::core::option::Option<unsafe extern "pascal" fn(CInfoPBPtr, *mut c_void) -> Boolean>;

pub type ActivateYDProcPtr = ::core::option::Option<unsafe extern "pascal" fn(DialogPtr, INTEGER, Boolean, *mut c_void)>;

pub type TelephoneTermMsgUPP = UniversalProcPtr;
/// How a `TelephoneTermMsgProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTelephoneTermMsgProcInfo: ProcInfoType = 0x0000EBC0;
/// What the Toolbox takes for a `TelephoneTermMsgProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTelephoneTermMsgUPP(userRoutine: TelephoneTermMsgProcPtr) -> TelephoneTermMsgUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TelephoneTermMsgProcPtr, TelephoneTermMsgUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TelephoneTermMsgProcPtr, ProcPtr>(userRoutine), uppTelephoneTermMsgProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTelephoneTermMsgUPP(userUPP: TelephoneTermMsgUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TelephoneDNMsgUPP = UniversalProcPtr;
/// How a `TelephoneDNMsgProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTelephoneDNMsgProcInfo: ProcInfoType = 0x003FEBC0;
/// What the Toolbox takes for a `TelephoneDNMsgProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTelephoneDNMsgUPP(userRoutine: TelephoneDNMsgProcPtr) -> TelephoneDNMsgUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TelephoneDNMsgProcPtr, TelephoneDNMsgUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TelephoneDNMsgProcPtr, ProcPtr>(userRoutine), uppTelephoneDNMsgProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTelephoneDNMsgUPP(userUPP: TelephoneDNMsgUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TelephoneCAMsgUPP = UniversalProcPtr;
/// How a `TelephoneCAMsgProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTelephoneCAMsgProcInfo: ProcInfoType = 0x0003EBC0;
/// What the Toolbox takes for a `TelephoneCAMsgProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTelephoneCAMsgUPP(userRoutine: TelephoneCAMsgProcPtr) -> TelephoneCAMsgUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TelephoneCAMsgProcPtr, TelephoneCAMsgUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TelephoneCAMsgProcPtr, ProcPtr>(userRoutine), uppTelephoneCAMsgProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTelephoneCAMsgUPP(userUPP: TelephoneCAMsgUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TelephoneChooseIdleUPP = UniversalProcPtr;
/// How a `TelephoneChooseIdleProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppTelephoneChooseIdleProcInfo: ProcInfoType = 0x00000000;
/// What the Toolbox takes for a `TelephoneChooseIdleProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewTelephoneChooseIdleUPP(userRoutine: TelephoneChooseIdleProcPtr) -> TelephoneChooseIdleUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<TelephoneChooseIdleProcPtr, TelephoneChooseIdleUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<TelephoneChooseIdleProcPtr, ProcPtr>(userRoutine), uppTelephoneChooseIdleProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeTelephoneChooseIdleUPP(userUPP: TelephoneChooseIdleUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type TerminalSendProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(Ptr, i32, i32, CMFlags) -> i32>;

pub type TerminalBreakProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, i32)>;

pub type TerminalCacheProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, TermDataBlockPtr) -> i32>;

pub type TerminalSearchCallBackProcPtr = ::core::option::Option<unsafe extern "pascal" fn(TermHandle, INTEGER, *mut Rect)>;

pub type TerminalClikLoopProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32) -> Boolean>;

pub type TerminalEnvironsProcProcPtr = ::core::option::Option<unsafe extern "pascal" fn(i32, *mut ConnEnvironRec) -> CMErr>;

pub type TerminalChooseIdleProcPtr = ::core::option::Option<unsafe extern "pascal" fn()>;

pub type TerminalToolDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(TermHandle, INTEGER, i32, i32, i32) -> i32>;

pub type ThreadEntryUPP = ::core::option::Option<unsafe extern "pascal" fn(*mut c_void) -> voidPtr>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewThreadEntryUPP(userRoutine: ThreadEntryProcPtr) -> ThreadEntryUPP { userRoutine }
#[inline]
pub unsafe fn DisposeThreadEntryUPP(userUPP: ThreadEntryUPP) { let _ = userUPP; }

pub type ThreadSchedulerUPP = ::core::option::Option<unsafe extern "pascal" fn(SchedulerInfoRecPtr) -> ThreadID>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewThreadSchedulerUPP(userRoutine: ThreadSchedulerProcPtr) -> ThreadSchedulerUPP { userRoutine }
#[inline]
pub unsafe fn DisposeThreadSchedulerUPP(userUPP: ThreadSchedulerUPP) { let _ = userUPP; }

pub type ThreadSwitchUPP = ::core::option::Option<unsafe extern "pascal" fn(ThreadID, *mut c_void)>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewThreadSwitchUPP(userRoutine: ThreadSwitchProcPtr) -> ThreadSwitchUPP { userRoutine }
#[inline]
pub unsafe fn DisposeThreadSwitchUPP(userUPP: ThreadSwitchUPP) { let _ = userUPP; }

pub type ThreadTerminationUPP = ::core::option::Option<unsafe extern "pascal" fn(ThreadID, *mut c_void)>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewThreadTerminationUPP(userRoutine: ThreadTerminationProcPtr) -> ThreadTerminationUPP { userRoutine }
#[inline]
pub unsafe fn DisposeThreadTerminationUPP(userUPP: ThreadTerminationUPP) { let _ = userUPP; }

pub type DebuggerNewThreadUPP = ::core::option::Option<unsafe extern "pascal" fn(ThreadID)>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewDebuggerNewThreadUPP(userRoutine: DebuggerNewThreadProcPtr) -> DebuggerNewThreadUPP { userRoutine }
#[inline]
pub unsafe fn DisposeDebuggerNewThreadUPP(userUPP: DebuggerNewThreadUPP) { let _ = userUPP; }

pub type DebuggerDisposeThreadUPP = ::core::option::Option<unsafe extern "pascal" fn(ThreadID)>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewDebuggerDisposeThreadUPP(userRoutine: DebuggerDisposeThreadProcPtr) -> DebuggerDisposeThreadUPP { userRoutine }
#[inline]
pub unsafe fn DisposeDebuggerDisposeThreadUPP(userUPP: DebuggerDisposeThreadUPP) { let _ = userUPP; }

pub type DebuggerThreadSchedulerUPP = ::core::option::Option<unsafe extern "pascal" fn(SchedulerInfoRecPtr) -> ThreadID>;
/// Called directly on both CPUs: the function itself.
#[inline]
pub unsafe fn NewDebuggerThreadSchedulerUPP(userRoutine: DebuggerThreadSchedulerProcPtr) -> DebuggerThreadSchedulerUPP { userRoutine }
#[inline]
pub unsafe fn DisposeDebuggerThreadSchedulerUPP(userUPP: DebuggerThreadSchedulerUPP) { let _ = userUPP; }

pub type URLNotifyUPP = UniversalProcPtr;
/// How a `URLNotifyProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppURLNotifyProcInfo: ProcInfoType = 0x00000FF0;
/// What the Toolbox takes for a `URLNotifyProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewURLNotifyUPP(userRoutine: URLNotifyProcPtr) -> URLNotifyUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<URLNotifyProcPtr, URLNotifyUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<URLNotifyProcPtr, ProcPtr>(userRoutine), uppURLNotifyProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeURLNotifyUPP(userUPP: URLNotifyUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type URLSystemEventUPP = UniversalProcPtr;
/// How a `URLSystemEventProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppURLSystemEventProcInfo: ProcInfoType = 0x000003F0;
/// What the Toolbox takes for a `URLSystemEventProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewURLSystemEventUPP(userRoutine: URLSystemEventProcPtr) -> URLSystemEventUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<URLSystemEventProcPtr, URLSystemEventUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<URLSystemEventProcPtr, ProcPtr>(userRoutine), uppURLSystemEventProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeURLSystemEventUPP(userUPP: URLSystemEventUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type USBCompletionProcPtr = ::core::option::Option<unsafe extern "C" fn(*mut USBPB)>;

pub type USBCompletionUPP = ::core::option::Option<unsafe extern "C" fn(*mut USBPB)>;

pub type USBDValidateHWUPP = ::core::option::Option<unsafe extern "C" fn(USBDeviceRef, USBDeviceDescriptorPtr) -> OSStatus>;

pub type USBDInitializeDeviceUPP = ::core::option::Option<unsafe extern "C" fn(USBDeviceRef, USBDeviceDescriptorPtr, UInt32) -> OSStatus>;

pub type USBDInitializeInterfaceUPP = ::core::option::Option<unsafe extern "C" fn(UInt32, USBInterfaceDescriptorPtr, USBDeviceDescriptorPtr, USBInterfaceRef) -> OSStatus>;

pub type USBDFinalizeUPP = ::core::option::Option<unsafe extern "C" fn(USBDeviceRef, USBDeviceDescriptorPtr) -> OSStatus>;

pub type USBDDriverNotifyUPP = ::core::option::Option<unsafe extern "C" fn(USBDriverNotification, *mut c_void, UInt32) -> OSStatus>;

pub type USBDeviceNotificationCallbackUPP = ::core::option::Option<unsafe extern "C" fn(USBDeviceNotificationParameterBlockPtr)>;

pub type UnicodeToTextFallbackUPP = UniversalProcPtr;
/// How a `UnicodeToTextFallbackProcPtr` is called, for `NewRoutineDescriptor`.
pub const uppUnicodeToTextFallbackProcInfo: ProcInfoType = 0x003FFFF0;
/// What the Toolbox takes for a `UnicodeToTextFallbackProcPtr`: a routine descriptor on
/// PowerPC (dispose of it with the function below), the function itself on 68k.
#[inline]
pub unsafe fn NewUnicodeToTextFallbackUPP(userRoutine: UnicodeToTextFallbackProcPtr) -> UnicodeToTextFallbackUPP {
    #[cfg(target_arch = "m68k")]
    { ::core::mem::transmute::<UnicodeToTextFallbackProcPtr, UnicodeToTextFallbackUPP>(userRoutine) }
    #[cfg(not(target_arch = "m68k"))]
    { NewRoutineDescriptor(::core::mem::transmute::<UnicodeToTextFallbackProcPtr, ProcPtr>(userRoutine), uppUnicodeToTextFallbackProcInfo, 1) }
}
#[inline]
pub unsafe fn DisposeUnicodeToTextFallbackUPP(userUPP: UnicodeToTextFallbackUPP) {
    #[cfg(not(target_arch = "m68k"))]
    DisposeRoutineDescriptor(userUPP);
    #[cfg(target_arch = "m68k")]
    let _ = userUPP;
}

pub type WindowDefProcPtr = ::core::option::Option<unsafe extern "pascal" fn(INTEGER, WindowPtr, INTEGER, LONGINT) -> LONGINT>;

pub type BLASParamErrorProcProcPtr = ::core::option::Option<unsafe extern "C" fn(*const c_char, *const c_char, *const i32, *const i32)>;

pub type BLASParamErrorProcUPP = ::core::option::Option<unsafe extern "C" fn(*const c_char, *const c_char, *const i32, *const i32)>;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union DSPParamBlock_u {
    pub initParams: TRinitParams,
    pub openParams: TRopenParams,
    pub closeParams: TRcloseParams,
    pub ioParams: TRioParams,
    pub attnParams: TRattnParams,
    pub statusParams: TRstatusParams,
    pub optionParams: TRoptionParams,
    pub newCIDParams: TRnewcidParams,
}
impl Default for DSPParamBlock_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct ATSUMemoryCallbacks_callbacks {
    pub Alloc: ATSUCustomAllocFunc,
    pub Free: ATSUCustomFreeFunc,
    pub Grow: ATSUCustomGrowFunc,
    pub memoryRefCon: *mut c_void,
}
impl Default for ATSUMemoryCallbacks_callbacks {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union LAPparms_LAPptrs {
    pub wdsPointer: Ptr,
    pub handler: Ptr,
}
impl Default for LAPparms_LAPptrs {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union DDPparms_DDPptrs {
    pub wdsPointer: Ptr,
    pub listener: Ptr,
}
impl Default for DDPparms_DDPptrs {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union NBPparms_NBPPtrs {
    pub ntQElPtr: Ptr,
    pub entityPtr: Ptr,
}
impl Default for NBPparms_NBPPtrs {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct NBPparms_parm_Lookup {
    pub retBuffPtr: Ptr,
    pub retBuffSize: INTEGER,
    pub maxToGet: INTEGER,
    pub numGotten: INTEGER,
}
impl Default for NBPparms_parm_Lookup {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NBPparms_parm_Confirm {
    pub confirmAddr: AddrBlock,
    pub newSocket: u8,
}
impl Default for NBPparms_parm_Confirm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union NBPparms_parm {
    pub verifyFlag: u8,
    pub Lookup: NBPparms_parm_Lookup,
    pub Confirm: NBPparms_parm_Confirm,
}
impl Default for NBPparms_parm {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATPParamBlock_anon16_anon0 {
    pub numOfBuffs: u8,
    pub timeOutVal: u8,
    pub numOfResps: u8,
    pub retryCount: u8,
    pub _align: [u16; 0],
}
impl Default for ATPParamBlock_anon16_anon0 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATPParamBlock_anon16_anon1 {
    pub bitMap: u8,
    pub bdsSize: u8,
    pub transID: INTEGER,
}
impl Default for ATPParamBlock_anon16_anon1 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ATPParamBlock_anon16_anon2 {
    pub rspNum: u8,
    pub _align: [u16; 0],
}
impl Default for ATPParamBlock_anon16_anon2 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union ATPParamBlock_anon16 {
    pub anon0: ATPParamBlock_anon16_anon0,
    pub anon1: ATPParamBlock_anon16_anon1,
    pub anon2: ATPParamBlock_anon16_anon2,
    pub aKillQEl: Ptr,
}
impl Default for ATPParamBlock_anon16 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union CMVideoCardGamma_u {
    pub table: CMVideoCardGammaTable,
    pub formula: CMVideoCardGammaFormula,
}
impl Default for CMVideoCardGamma_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union FragmentLocator_u {
    pub inMem: MemFragment,
    pub onDisk: DiskFragment,
    pub inSegs: SegmentedFragment,
}
impl Default for FragmentLocator_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union IOPreparationTable_rangeInfo {
    pub range: AddressRange,
    pub multipleRanges: MultipleAddressRange,
}
impl Default for IOPreparationTable_rangeInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct EParamBlock_u_EParms1 {
    pub eProtType: INTEGER,
    pub ePointer: Ptr,
    pub eBuffSize: INTEGER,
    pub eDataSize: INTEGER,
}
impl Default for EParamBlock_u_EParms1 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EParamBlock_u_EParms2 {
    pub eMultiAddr: [u8; 6],
    pub _align: [u16; 0],
}
impl Default for EParamBlock_u_EParms2 {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union EParamBlock_u {
    pub EParms1: EParamBlock_u_EParms1,
    pub EParms2: EParamBlock_u_EParms2,
}
impl Default for EParamBlock_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union FMFilter_filter {
    pub fontTechnologyFilter: FourCharCode,
    pub fontContainerFilter: FSSpec,
    pub generationFilter: FMGeneration,
    pub fontFamilyCallbackFilter: FMFontFamilyCallbackFilterUPP,
    pub fontCallbackFilter: FMFontCallbackFilterUPP,
}
impl Default for FMFilter_filter {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDButtonCaps_u_range {
    pub usageMin: HIDUsage,
    pub usageMax: HIDUsage,
    pub stringMin: UInt32,
    pub stringMax: UInt32,
    pub designatorMin: UInt32,
    pub designatorMax: UInt32,
}
impl Default for HIDButtonCaps_u_range {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDButtonCaps_u_notRange {
    pub usage: HIDUsage,
    pub reserved1: HIDUsage,
    pub stringIndex: UInt32,
    pub reserved2: UInt32,
    pub designatorIndex: UInt32,
    pub reserved3: UInt32,
}
impl Default for HIDButtonCaps_u_notRange {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union HIDButtonCaps_u {
    pub range: HIDButtonCaps_u_range,
    pub notRange: HIDButtonCaps_u_notRange,
}
impl Default for HIDButtonCaps_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDValueCaps_u_range {
    pub usageMin: HIDUsage,
    pub usageMax: HIDUsage,
    pub stringMin: UInt32,
    pub stringMax: UInt32,
    pub designatorMin: UInt32,
    pub designatorMax: UInt32,
}
impl Default for HIDValueCaps_u_range {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HIDValueCaps_u_notRange {
    pub usage: HIDUsage,
    pub reserved1: HIDUsage,
    pub stringIndex: UInt32,
    pub reserved2: UInt32,
    pub designatorIndex: UInt32,
    pub reserved3: UInt32,
}
impl Default for HIDValueCaps_u_notRange {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union HIDValueCaps_u {
    pub range: HIDValueCaps_u_range,
    pub notRange: HIDValueCaps_u_notRange,
}
impl Default for HIDValueCaps_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union HMMessageRecord_u {
    pub hmmString: Str255,
    pub hmmPict: INTEGER,
    pub hmmStringRes: HMStringResType,
    pub hmmTEHandle: TEHandle,
    pub hmmPictHandle: PicHandle,
    pub hmmTERes: INTEGER,
    pub hmmSTRRes: INTEGER,
}
impl Default for HMMessageRecord_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavFileOrFolderInfo_fileAndFolder_fileInfo {
    pub locked: Boolean,
    pub resourceOpen: Boolean,
    pub dataOpen: Boolean,
    pub reserved1: Boolean,
    pub dataSize: u32,
    pub resourceSize: u32,
    pub finderInfo: FInfo,
    pub finderXInfo: FXInfo,
}
impl Default for NavFileOrFolderInfo_fileAndFolder_fileInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavFileOrFolderInfo_fileAndFolder_folderInfo {
    pub shareable: Boolean,
    pub sharePoint: Boolean,
    pub mounted: Boolean,
    pub readable: Boolean,
    pub writeable: Boolean,
    pub reserved2: Boolean,
    pub numberOfFiles: u32,
    pub finderDInfo: DInfo,
    pub finderDXInfo: DXInfo,
    pub folderType: OSType,
    pub folderCreator: OSType,
    pub reserved3: [c_char; 206],
}
impl Default for NavFileOrFolderInfo_fileAndFolder_folderInfo {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union NavFileOrFolderInfo_fileAndFolder {
    pub fileInfo: NavFileOrFolderInfo_fileAndFolder_fileInfo,
    pub folderInfo: NavFileOrFolderInfo_fileAndFolder_folderInfo,
}
impl Default for NavFileOrFolderInfo_fileAndFolder {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union LocationNameRec_u {
    pub npbEntity: EntityName,
    pub npbType: Str32,
    pub xtiType: PPCAddrRec,
}
impl Default for LocationNameRec_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PPCPortRec_u_port {
    pub creator: OSType,
    pub type_: OSType,
}
impl Default for PPCPortRec_u_port {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union PPCPortRec_u {
    pub portTypeStr: Str32,
    pub port: PPCPortRec_u_port,
}
impl Default for PPCPortRec_u {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefStartRec_slotDev {
    pub sdExtDevID: SignedByte,
    pub sdPartition: SignedByte,
    pub sdSlotNum: SignedByte,
    pub sdSRsrcID: SignedByte,
    pub _align: [u16; 0],
}
impl Default for DefStartRec_slotDev {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefStartRec_scsiDev {
    pub sdReserved1: SignedByte,
    pub sdReserved2: SignedByte,
    pub sdRefNum: INTEGER,
}
impl Default for DefStartRec_scsiDev {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}
#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub union USBPB_usb {
    pub cntl: usbControlBits,
    pub isoc: usbIsocBits,
    pub hub: usbHubBits,
}
impl Default for USBPB_usb {
    #[inline]
    fn default() -> Self { unsafe { ::core::mem::zeroed() } }
}

// ---- calls ----

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ADBReInit` (trap `0xA07B`), from the SDK's `ADB`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ADBReInit")] pub fn ADBReInit();
}
/// `ADBReInit` (trap `0xA07B`), from the SDK's `ADB`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn ADBReInit() {
    ::core::arch::asm!(
        ".short 0xA07B",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `ADBOp`, from the SDK's `ADB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ADBOp(data: Ptr, procp: ProcPtr, buffer: Ptr, command: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ADBOp")] fn ADBOp(data: Ptr, procp: ProcPtr, buffer: Ptr, command: INTEGER) -> u32; }
    let __r = ADBOp(data, procp, buffer, command);
    __r as OSErr
}
/// `ADBOp`, from the SDK's `ADB`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ADBOp(data: Ptr, procp: ProcPtr, buffer: Ptr, command: INTEGER) -> OSErr {
    extern "C" { fn __mtb_ADBOp(_a0: u32, _a1: u32, _a2: u32, _a3: u32) -> u32; }
    let __r = __mtb_ADBOp(data as usize as u32, ::core::mem::transmute::<ProcPtr, u32>(procp), buffer as usize as u32, command as i32 as u32);
    (__r as u16) as OSErr
}

/// `CountADBs` (trap `0xA077`), from the SDK's `ADB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CountADBs() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CountADBs")] fn CountADBs() -> u32; }
    let __r = CountADBs();
    __r as INTEGER
}
/// `CountADBs` (trap `0xA077`), from the SDK's `ADB`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CountADBs() -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA077",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

/// `GetIndADB` (trap `0xA078`), from the SDK's `ADB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetIndADB(adbp: *mut ADBDataBlock, index: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIndADB")] fn GetIndADB(adbp: *mut ADBDataBlock, index: INTEGER) -> u32; }
    let __r = GetIndADB(adbp, index);
    __r as OSErr
}
/// `GetIndADB` (trap `0xA078`), from the SDK's `ADB`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIndADB(adbp: *mut ADBDataBlock, index: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA078",
        inout("a0") adbp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") index as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `GetADBInfo` (trap `0xA079`), from the SDK's `ADB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetADBInfo(adbp: *mut ADBDataBlock, address: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetADBInfo")] fn GetADBInfo(adbp: *mut ADBDataBlock, address: INTEGER) -> u32; }
    let __r = GetADBInfo(adbp, address);
    __r as OSErr
}
/// `GetADBInfo` (trap `0xA079`), from the SDK's `ADB`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetADBInfo(adbp: *mut ADBDataBlock, address: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA079",
        inout("a0") adbp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") address as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SetADBInfo` (trap `0xA07A`), from the SDK's `ADB`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetADBInfo(adbp: *mut ADBSetInfoBlock, address: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetADBInfo")] fn SetADBInfo(adbp: *mut ADBSetInfoBlock, address: INTEGER) -> u32; }
    let __r = SetADBInfo(adbp, address);
    __r as OSErr
}
/// `SetADBInfo` (trap `0xA07A`), from the SDK's `ADB`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetADBInfo(adbp: *mut ADBSetInfoBlock, address: INTEGER) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA07A",
        inout("a0") adbp as usize as u32 => _,
        lateout("a1") _,
        inout("d0") address as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUBreakLine`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUBreakLine")] pub fn ATSUBreakLine(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, iLineWidth: ATSUTextMeasurement, iUseAsSoftLineBreak: Boolean, oLineBreak: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCalculateBaselineDeltas`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCalculateBaselineDeltas")] pub fn ATSUCalculateBaselineDeltas(iStyle: ATSUStyle, iBaselineClass: BslnBaselineClass, oBaselineDeltas: *mut Fixed) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearAttributes")] pub fn ATSUClearAttributes(iStyle: ATSUStyle, iTagCount: ItemCount, iTag: *mut ATSUAttributeTag) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearFontFeatures`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearFontFeatures")] pub fn ATSUClearFontFeatures(iStyle: ATSUStyle, iFeatureCount: ItemCount, iType: *mut ATSUFontFeatureType, iSelector: *mut ATSUFontFeatureSelector) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearFontVariations`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearFontVariations")] pub fn ATSUClearFontVariations(iStyle: ATSUStyle, iAxisCount: ItemCount, iAxes: *mut ATSUFontVariationAxis) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearLayoutCache`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearLayoutCache")] pub fn ATSUClearLayoutCache(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearLayoutControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearLayoutControls")] pub fn ATSUClearLayoutControls(iTextLayout: ATSUTextLayout, iTagCount: ItemCount, iTag: *mut ATSUAttributeTag) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearSoftLineBreaks`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearSoftLineBreaks")] pub fn ATSUClearSoftLineBreaks(iTextLayout: ATSUTextLayout, iRangeStart: UniCharArrayOffset, iRangeLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearStyle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearStyle")] pub fn ATSUClearStyle(iStyle: ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCompareStyles`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCompareStyles")] pub fn ATSUCompareStyles(iFirstStyle: ATSUStyle, iSecondStyle: ATSUStyle, oComparison: *mut ATSUStyleComparison) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCopyAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCopyAttributes")] pub fn ATSUCopyAttributes(iSourceStyle: ATSUStyle, iDestinationStyle: ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCopyLayoutControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCopyLayoutControls")] pub fn ATSUCopyLayoutControls(iSource: ATSUTextLayout, iDest: ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCopyLineControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCopyLineControls")] pub fn ATSUCopyLineControls(iSourceTextLayout: ATSUTextLayout, iSourceLineStart: UniCharArrayOffset, iDestTextLayout: ATSUTextLayout, iDestLineStart: UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCopyToHandle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCopyToHandle")] pub fn ATSUCopyToHandle(iStyle: ATSUStyle, oStyleHandle: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCountFontFeatureSelectors`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCountFontFeatureSelectors")] pub fn ATSUCountFontFeatureSelectors(iFont: ATSUFontID, iType: ATSUFontFeatureType, oSelectorCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCountFontFeatureTypes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCountFontFeatureTypes")] pub fn ATSUCountFontFeatureTypes(iFont: ATSUFontID, oTypeCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCountFontInstances`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCountFontInstances")] pub fn ATSUCountFontInstances(iFont: ATSUFontID, oInstances: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCountFontNames`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCountFontNames")] pub fn ATSUCountFontNames(iFontID: ATSUFontID, oFontNameCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCountFontTracking`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCountFontTracking")] pub fn ATSUCountFontTracking(iFontID: ATSUFontID, iCharacterOrientation: ATSUVerticalCharacterType, oTrackingCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCountFontVariations`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCountFontVariations")] pub fn ATSUCountFontVariations(iFont: ATSUFontID, oVariationCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateAndCopyStyle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateAndCopyStyle")] pub fn ATSUCreateAndCopyStyle(iStyle: ATSUStyle, oStyle: *mut ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateAndCopyTextLayout`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateAndCopyTextLayout")] pub fn ATSUCreateAndCopyTextLayout(iTextLayout: ATSUTextLayout, oTextLayout: *mut ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateMemorySetting`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateMemorySetting")] pub fn ATSUCreateMemorySetting(iHeapSpec: ATSUHeapSpec, iMemoryCallbacks: *mut ATSUMemoryCallbacks, oMemorySetting: *mut ATSUMemorySetting) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateStyle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateStyle")] pub fn ATSUCreateStyle(oStyle: *mut ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateTextLayout`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateTextLayout")] pub fn ATSUCreateTextLayout(oTextlLayout: *mut ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateTextLayoutWithTextHandle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateTextLayoutWithTextHandle")] pub fn ATSUCreateTextLayoutWithTextHandle(iText: UniCharArrayHandle, iTextOffset: UniCharArrayOffset, iTextLength: UniCharCount, iTextTotalLength: UniCharCount, iNumberOfRuns: ItemCount, iRunLengths: *mut UniCharCount, iStyles: *mut ATSUStyle, oTextLayout: *mut ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUCreateTextLayoutWithTextPtr`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUCreateTextLayoutWithTextPtr")] pub fn ATSUCreateTextLayoutWithTextPtr(iText: ConstUniCharArrayPtr, iTextOffset: UniCharArrayOffset, iTextLength: UniCharCount, iTotalTextLength: UniCharCount, iNumberOfRuns: ItemCount, iRunLengths: *mut UniCharCount, iStyles: *mut ATSUStyle, oTextLayout: *mut ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUDisposeMemorySetting`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUDisposeMemorySetting")] pub fn ATSUDisposeMemorySetting(iMemorySetting: ATSUMemorySetting) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUDisposeStyle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUDisposeStyle")] pub fn ATSUDisposeStyle(iStyle: ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUDisposeTextLayout`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUDisposeTextLayout")] pub fn ATSUDisposeTextLayout(iTextLayout: ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUDrawText`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUDrawText")] pub fn ATSUDrawText(iTextLayout: ATSUTextLayout, iLineOffset: UniCharArrayOffset, iLineLength: UniCharCount, iLocationX: ATSUTextMeasurement, iLocationY: ATSUTextMeasurement) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUFONDtoFontID`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUFONDtoFontID")] pub fn ATSUFONDtoFontID(iFONDNumber: INTEGER, iFONDStyle: Style, oFontID: *mut ATSUFontID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUFindFontFromName`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUFindFontFromName")] pub fn ATSUFindFontFromName(iName: Ptr, iNameLength: ByteCount, iFontNameCode: FontNameCode, iFontNamePlatform: FontPlatformCode, iFontNameScript: FontScriptCode, iFontNameLanguage: FontLanguageCode, oFontID: *mut ATSUFontID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUFindFontName`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUFindFontName")] pub fn ATSUFindFontName(iFontID: ATSUFontID, iFontNameCode: FontNameCode, iFontNamePlatform: FontPlatformCode, iFontNameScript: FontScriptCode, iFontNameLanguage: FontLanguageCode, iMaximumNameLength: ByteCount, oName: Ptr, oActualNameLength: *mut ByteCount, oFontNameIndex: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUFontCount`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUFontCount")] pub fn ATSUFontCount(oFontCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUFontIDtoFOND`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUFontIDtoFOND")] pub fn ATSUFontIDtoFOND(iFontID: ATSUFontID, oFONDNumber: *mut INTEGER, oFONDStyle: *mut Style) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetAllAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetAllAttributes")] pub fn ATSUGetAllAttributes(iStyle: ATSUStyle, oAttributeInfoArray: *mut ATSUAttributeInfo, iTagValuePairArraySize: ItemCount, oTagValuePairCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetAllFontFeatures`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetAllFontFeatures")] pub fn ATSUGetAllFontFeatures(iStyle: ATSUStyle, iMaximumFeatureCount: ItemCount, oFeatureType: *mut ATSUFontFeatureType, oFeatureSelector: *mut ATSUFontFeatureSelector, oActualFeatureCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetAllFontVariations`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetAllFontVariations")] pub fn ATSUGetAllFontVariations(iStyle: ATSUStyle, iVariationCount: ItemCount, oVariationAxes: *mut ATSUFontVariationAxis, oATSUFontVariationValues: *mut ATSUFontVariationValue, oActualVariationCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetAllLayoutControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetAllLayoutControls")] pub fn ATSUGetAllLayoutControls(iTextLayout: ATSUTextLayout, oAttributeInfoArray: *mut ATSUAttributeInfo, iTagValuePairArraySize: ItemCount, oTagValuePairCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetAllLineControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetAllLineControls")] pub fn ATSUGetAllLineControls(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, oAttributeInfoArray: *mut ATSUAttributeInfo, iTagValuePairArraySize: ItemCount, oTagValuePairCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetAttribute`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetAttribute")] pub fn ATSUGetAttribute(iStyle: ATSUStyle, iTag: ATSUAttributeTag, iMaximumValueSize: ByteCount, oValue: ATSUAttributeValuePtr, oActualValueSize: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetContinuousAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetContinuousAttributes")] pub fn ATSUGetContinuousAttributes(iTextLayout: ATSUTextLayout, iOffset: UniCharArrayOffset, iLength: UniCharCount, oStyle: ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetCurrentMemorySetting`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetCurrentMemorySetting")] pub fn ATSUGetCurrentMemorySetting() -> ATSUMemorySetting;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontFallbacks`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontFallbacks")] pub fn ATSUGetFontFallbacks(iMaxFontFallbacksCount: ItemCount, oFontIDs: *mut ATSUFontID, oFontFallbackMethod: *mut ATSUFontFallbackMethod, oActualFallbacksCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontFeature`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontFeature")] pub fn ATSUGetFontFeature(iStyle: ATSUStyle, iFeatureIndex: ItemCount, oFeatureType: *mut ATSUFontFeatureType, oFeatureSelector: *mut ATSUFontFeatureSelector) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontFeatureNameCode`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontFeatureNameCode")] pub fn ATSUGetFontFeatureNameCode(iFont: ATSUFontID, iType: ATSUFontFeatureType, iSelector: ATSUFontFeatureSelector, oNameCode: *mut FontNameCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontFeatureSelectors`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontFeatureSelectors")] pub fn ATSUGetFontFeatureSelectors(iFont: ATSUFontID, iType: ATSUFontFeatureType, iMaximumSelectors: ItemCount, oSelectors: *mut ATSUFontFeatureSelector, oSelectorIsOnByDefault: *mut Boolean, oActualSelectorCount: *mut ItemCount, oIsMutuallyExclusive: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontFeatureTypes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontFeatureTypes")] pub fn ATSUGetFontFeatureTypes(iFont: ATSUFontID, iMaximumTypes: ItemCount, oTypes: *mut ATSUFontFeatureType, oActualTypeCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontIDs`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontIDs")] pub fn ATSUGetFontIDs(oFontIDs: *mut ATSUFontID, iArraySize: ItemCount, oFontCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontInstance`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontInstance")] pub fn ATSUGetFontInstance(iFont: ATSUFontID, iFontInstanceIndex: ItemCount, iMaximumVariations: ItemCount, oAxes: *mut ATSUFontVariationAxis, oValues: *mut ATSUFontVariationValue, oActualVariationCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontInstanceNameCode`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontInstanceNameCode")] pub fn ATSUGetFontInstanceNameCode(iFont: ATSUFontID, iInstanceIndex: ItemCount, oNameCode: *mut FontNameCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontVariationNameCode`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontVariationNameCode")] pub fn ATSUGetFontVariationNameCode(iFont: ATSUFontID, iAxis: ATSUFontVariationAxis, oNameCode: *mut FontNameCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetFontVariationValue`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetFontVariationValue")] pub fn ATSUGetFontVariationValue(iStyle: ATSUStyle, iATSUFontVariationAxis: ATSUFontVariationAxis, oATSUFontVariationValue: *mut ATSUFontVariationValue) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetGlyphBounds`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetGlyphBounds")] pub fn ATSUGetGlyphBounds(iTextLayout: ATSUTextLayout, iTextBasePointX: ATSUTextMeasurement, iTextBasePointY: ATSUTextMeasurement, iBoundsCharStart: UniCharArrayOffset, iBoundsCharLength: UniCharCount, iTypeOfBounds: UInt16, iMaxNumberOfBounds: ItemCount, oGlyphBounds: *mut ATSTrapezoid, oActualNumberOfBounds: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetIndFontName`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetIndFontName")] pub fn ATSUGetIndFontName(iFontID: ATSUFontID, iFontNameIndex: ItemCount, iMaximumNameLength: ByteCount, oName: Ptr, oActualNameLength: *mut ByteCount, oFontNameCode: *mut FontNameCode, oFontNamePlatform: *mut FontPlatformCode, oFontNameScript: *mut FontScriptCode, oFontNameLanguage: *mut FontLanguageCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetIndFontTracking`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetIndFontTracking")] pub fn ATSUGetIndFontTracking(iFontID: ATSUFontID, iCharacterOrientation: ATSUVerticalCharacterType, iTrackIndex: ItemCount, oFontTrackingValue: *mut Fixed, oNameCode: *mut FontNameCode) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetIndFontVariation`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetIndFontVariation")] pub fn ATSUGetIndFontVariation(iFont: ATSUFontID, iVariationIndex: ItemCount, oATSUFontVariationAxis: *mut ATSUFontVariationAxis, oMinimumValue: *mut ATSUFontVariationValue, oMaximumValue: *mut ATSUFontVariationValue, oDefaultValue: *mut ATSUFontVariationValue) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetLayoutControl`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetLayoutControl")] pub fn ATSUGetLayoutControl(iTextLayout: ATSUTextLayout, iTag: ATSUAttributeTag, iMaximumValueSize: ByteCount, oValue: ATSUAttributeValuePtr, oActualValueSize: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetLineControl`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetLineControl")] pub fn ATSUGetLineControl(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, iTag: ATSUAttributeTag, iExpectedValueSize: ByteCount, oValue: ATSUAttributeValuePtr, oActualValueSize: *mut ByteCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetRunStyle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetRunStyle")] pub fn ATSUGetRunStyle(iTextLayout: ATSUTextLayout, iOffset: UniCharArrayOffset, oStyle: *mut ATSUStyle, oRunStart: *mut UniCharArrayOffset, oRunLength: *mut UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetSoftLineBreaks`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetSoftLineBreaks")] pub fn ATSUGetSoftLineBreaks(iTextLayout: ATSUTextLayout, iRangeStart: UniCharArrayOffset, iRangeLength: UniCharCount, iMaximumBreaks: ItemCount, oBreaks: *mut UniCharArrayOffset, oBreakCount: *mut ItemCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetStyleRefCon`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetStyleRefCon")] pub fn ATSUGetStyleRefCon(iStyle: ATSUStyle, oRefCon: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetTextHighlight`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetTextHighlight")] pub fn ATSUGetTextHighlight(iTextLayout: ATSUTextLayout, iTextBasePointX: ATSUTextMeasurement, iTextBasePointY: ATSUTextMeasurement, iHighlightStart: UniCharArrayOffset, iHighlightLength: UniCharCount, oHighlightRegion: RgnHandle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetTextLayoutRefCon`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetTextLayoutRefCon")] pub fn ATSUGetTextLayoutRefCon(iTextLayout: ATSUTextLayout, oRefCon: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetTextLocation`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetTextLocation")] pub fn ATSUGetTextLocation(iTextLayout: ATSUTextLayout, oText: *mut *mut c_void, oTextIsStoredInHandle: *mut Boolean, oOffset: *mut UniCharArrayOffset, oTextLength: *mut UniCharCount, oTextTotalLength: *mut UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetTransientFontMatching`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetTransientFontMatching")] pub fn ATSUGetTransientFontMatching(iTextLayout: ATSUTextLayout, oTransientFontMatching: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUHighlightText`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUHighlightText")] pub fn ATSUHighlightText(iTextLayout: ATSUTextLayout, iTextBasePointX: ATSUTextMeasurement, iTextBasePointY: ATSUTextMeasurement, iHighlightStart: UniCharArrayOffset, iHighlightLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUIdle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUIdle")] pub fn ATSUIdle(iTextLayout: ATSUTextLayout) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSULeftwardCursorPosition`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSULeftwardCursorPosition")] pub fn ATSULeftwardCursorPosition(iTextLayout: ATSUTextLayout, iOldOffset: UniCharArrayOffset, iMovementType: ATSUCursorMovementType, oNewOffset: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUMatchFontsToText`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUMatchFontsToText")] pub fn ATSUMatchFontsToText(iTextLayout: ATSUTextLayout, iTextStart: UniCharArrayOffset, iTextLength: UniCharCount, oFont: *mut ATSUFontID, oChangedOffset: *mut UniCharArrayOffset, oChangedLength: *mut UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUMeasureText`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUMeasureText")] pub fn ATSUMeasureText(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, iLineLength: UniCharCount, oTextBefore: *mut ATSUTextMeasurement, oTextAfter: *mut ATSUTextMeasurement, oAscent: *mut ATSUTextMeasurement, oDescent: *mut ATSUTextMeasurement) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUMeasureTextImage`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUMeasureTextImage")] pub fn ATSUMeasureTextImage(iTextLayout: ATSUTextLayout, iLineOffset: UniCharArrayOffset, iLineLength: UniCharCount, iLocationX: ATSUTextMeasurement, iLocationY: ATSUTextMeasurement, oTextImageRect: *mut Rect) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUNextCursorPosition`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUNextCursorPosition")] pub fn ATSUNextCursorPosition(iTextLayout: ATSUTextLayout, iOldOffset: UniCharArrayOffset, iMovementType: ATSUCursorMovementType, oNewOffset: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUOffsetToPosition`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUOffsetToPosition")] pub fn ATSUOffsetToPosition(iTextLayout: ATSUTextLayout, iOffset: UniCharArrayOffset, iIsLeading: Boolean, oMainCaret: *mut ATSUCaret, oSecondCaret: *mut ATSUCaret, oCaretIsSplit: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUOverwriteAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUOverwriteAttributes")] pub fn ATSUOverwriteAttributes(iSourceStyle: ATSUStyle, iDestinationStyle: ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUPasteFromHandle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUPasteFromHandle")] pub fn ATSUPasteFromHandle(iStyle: ATSUStyle, iStyleHandle: Handle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUPositionToOffset`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUPositionToOffset")] pub fn ATSUPositionToOffset(iTextLayout: ATSUTextLayout, iLocationX: ATSUTextMeasurement, iLocationY: ATSUTextMeasurement, ioPrimaryOffset: *mut UniCharArrayOffset, oIsLeading: *mut Boolean, oSecondaryOffset: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUPreviousCursorPosition`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUPreviousCursorPosition")] pub fn ATSUPreviousCursorPosition(iTextLayout: ATSUTextLayout, iOldOffset: UniCharArrayOffset, iMovementType: ATSUCursorMovementType, oNewOffset: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSURightwardCursorPosition`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSURightwardCursorPosition")] pub fn ATSURightwardCursorPosition(iTextLayout: ATSUTextLayout, iOldOffset: UniCharArrayOffset, iMovementType: ATSUCursorMovementType, oNewOffset: *mut UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetAttributes")] pub fn ATSUSetAttributes(iStyle: ATSUStyle, iAttributeCount: ItemCount, iTag: *mut ATSUAttributeTag, iValueSize: *mut ByteCount, iValue: *mut ATSUAttributeValuePtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetCurrentMemorySetting`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetCurrentMemorySetting")] pub fn ATSUSetCurrentMemorySetting(iMemorySetting: ATSUMemorySetting) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetFontFallbacks`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetFontFallbacks")] pub fn ATSUSetFontFallbacks(iFontFallbacksCount: ItemCount, iFontIDs: *mut ATSUFontID, iFontFallbackMethod: ATSUFontFallbackMethod) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetFontFeatures`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetFontFeatures")] pub fn ATSUSetFontFeatures(iStyle: ATSUStyle, iFeatureCount: ItemCount, iType: *mut ATSUFontFeatureType, iSelector: *mut ATSUFontFeatureSelector) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetLayoutControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetLayoutControls")] pub fn ATSUSetLayoutControls(iTextLayout: ATSUTextLayout, iAttributeCount: ItemCount, iTag: *mut ATSUAttributeTag, iValueSize: *mut ByteCount, iValue: *mut ATSUAttributeValuePtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetLineControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetLineControls")] pub fn ATSUSetLineControls(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, iAttributeCount: ItemCount, iTag: *mut ATSUAttributeTag, iValueSize: *mut ByteCount, iValue: *mut ATSUAttributeValuePtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetRunStyle`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetRunStyle")] pub fn ATSUSetRunStyle(iTextLayout: ATSUTextLayout, iStyle: ATSUStyle, iRunStart: UniCharArrayOffset, iRunLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetSoftLineBreak`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetSoftLineBreak")] pub fn ATSUSetSoftLineBreak(iTextLayout: ATSUTextLayout, iLineBreak: UniCharArrayOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetStyleRefCon`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetStyleRefCon")] pub fn ATSUSetStyleRefCon(iStyle: ATSUStyle, iRefCon: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetTextHandleLocation`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetTextHandleLocation")] pub fn ATSUSetTextHandleLocation(iTextLayout: ATSUTextLayout, iText: UniCharArrayHandle, iTextOffset: UniCharArrayOffset, iTextLength: UniCharCount, iTextTotalLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetTextLayoutRefCon`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetTextLayoutRefCon")] pub fn ATSUSetTextLayoutRefCon(iTextLayout: ATSUTextLayout, iRefCon: UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetTextPointerLocation`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetTextPointerLocation")] pub fn ATSUSetTextPointerLocation(iTextLayout: ATSUTextLayout, iText: ConstUniCharArrayPtr, iTextOffset: UniCharArrayOffset, iTextLength: UniCharCount, iTextTotalLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetTransientFontMatching`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetTransientFontMatching")] pub fn ATSUSetTransientFontMatching(iTextLayout: ATSUTextLayout, iTransientFontMatching: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUSetVariations`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUSetVariations")] pub fn ATSUSetVariations(iStyle: ATSUStyle, iVariationCount: ItemCount, iAxes: *mut ATSUFontVariationAxis, iValue: *mut ATSUFontVariationValue) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUStyleIsEmpty`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUStyleIsEmpty")] pub fn ATSUStyleIsEmpty(iStyle: ATSUStyle, oIsClear: *mut Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUTextDeleted`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUTextDeleted")] pub fn ATSUTextDeleted(iTextLayout: ATSUTextLayout, iDeletedRangeStart: UniCharArrayOffset, iDeletedRangeLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUTextInserted`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUTextInserted")] pub fn ATSUTextInserted(iTextLayout: ATSUTextLayout, iInsertionLocation: UniCharArrayOffset, iInsertionLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUTextMoved`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUTextMoved")] pub fn ATSUTextMoved(iTextLayout: ATSUTextLayout, iNewLocation: ConstUniCharArrayPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUUnderwriteAttributes`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUUnderwriteAttributes")] pub fn ATSUUnderwriteAttributes(iSourceStyle: ATSUStyle, iDestinationStyle: ATSUStyle) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUUnhighlightText`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUUnhighlightText")] pub fn ATSUUnhighlightText(iTextLayout: ATSUTextLayout, iTextBasePointX: ATSUTextMeasurement, iTextBasePointY: ATSUTextMeasurement, iHighlightStart: UniCharArrayOffset, iHighlightLength: UniCharCount) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUClearLineControls`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUClearLineControls")] pub fn ATSUClearLineControls(iLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, iTagCount: ItemCount, iTag: *mut ATSUAttributeTag) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUDrawGlyphInfo`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUDrawGlyphInfo")] pub fn ATSUDrawGlyphInfo(iGlyphInfoArray: *mut ATSUGlyphInfoArray, iLocation: Float32Point) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetGlyphInfo`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetGlyphInfo")] pub fn ATSUGetGlyphInfo(iTextLayout: ATSUTextLayout, iLineStart: UniCharArrayOffset, iLineLength: UniCharCount, ioBufferSize: *mut ByteCount, oGlyphInfoPtr: *mut ATSUGlyphInfoArray) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGetNativeCurveType`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGetNativeCurveType")] pub fn ATSUGetNativeCurveType(iATSUStyle: ATSUStyle, oCurveType: *mut ATSCurveType) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGlyphGetCubicPaths`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGlyphGetCubicPaths")] pub fn ATSUGlyphGetCubicPaths(iATSUStyle: ATSUStyle, iGlyphID: GlyphID, iMoveToProc: ATSCubicMoveToUPP, iLineToProc: ATSCubicLineToUPP, iCurveToProc: ATSCubicCurveToUPP, iClosePathProc: ATSCubicClosePathUPP, iCallbackDataPtr: *mut c_void, oCallbackResult: *mut OSStatus) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGlyphGetCurvePaths`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGlyphGetCurvePaths")] pub fn ATSUGlyphGetCurvePaths(iATSUStyle: ATSUStyle, iGlyphID: GlyphID, ioBufferSize: *mut ByteCount, oPaths: *mut ATSUCurvePaths) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGlyphGetIdealMetrics`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGlyphGetIdealMetrics")] pub fn ATSUGlyphGetIdealMetrics(iATSUStyle: ATSUStyle, iNumOfGlyphs: ItemCount, iGlyphIDs: *mut GlyphID, iInputOffset: ByteOffset, oIdealMetrics: *mut ATSGlyphIdealMetrics) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGlyphGetQuadraticPaths`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGlyphGetQuadraticPaths")] pub fn ATSUGlyphGetQuadraticPaths(iATSUStyle: ATSUStyle, iGlyphID: GlyphID, iNewPathProc: ATSQuadraticNewPathUPP, iLineProc: ATSQuadraticLineUPP, iCurveProc: ATSQuadraticCurveUPP, iClosePathProc: ATSQuadraticClosePathUPP, iCallbackDataPtr: *mut c_void, oCallbackResult: *mut OSStatus) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `ATSUGlyphGetScreenMetrics`, from the SDK's `ATSUnicode`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ATSUGlyphGetScreenMetrics")] pub fn ATSUGlyphGetScreenMetrics(iATSUStyle: ATSUStyle, iNumOfGlyphs: ItemCount, iGlyphIDs: *mut GlyphID, iInputOffset: ByteOffset, iForcingAntiAlias: Boolean, iAntiAliasSwitch: Boolean, oScreenMetrics: *mut ATSGlyphScreenMetrics) -> OSStatus;
}

/// `AVLCount`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLCount(tree: AVLTreePtr, count: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLCount")] fn AVLCount(tree: AVLTreePtr, count: *mut UInt32) -> u32; }
    let __r = AVLCount(tree, count);
    __r as OSErr
}
/// `AVLCount`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLCount(tree: AVLTreePtr, count: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0804, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) count as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLDispose`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLDispose(tree: *mut AVLTreePtr, order: AVLOrder) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLDispose")] fn AVLDispose(tree: *mut AVLTreePtr, order: AVLOrder) -> u32; }
    let __r = AVLDispose(tree, order);
    __r as OSErr
}
/// `AVLDispose`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLDispose(tree: *mut AVLTreePtr, order: AVLOrder) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        ".short 0x303C, 0x0302, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) order as u16,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLFind`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLFind(tree: AVLTreePtr, key: *const c_void, dataPtr: *mut c_void, itemSize: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLFind")] fn AVLFind(tree: AVLTreePtr, key: *const c_void, dataPtr: *mut c_void, itemSize: *mut UInt32) -> u32; }
    let __r = AVLFind(tree, key, dataPtr, itemSize);
    __r as OSErr
}
/// `AVLFind`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLFind(tree: AVLTreePtr, key: *const c_void, dataPtr: *mut c_void, itemSize: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0808, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) dataPtr as usize as u32,
        a3 = in(reg) itemSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLGetIndItem`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLGetIndItem(tree: AVLTreePtr, index: UInt32, dataPtr: *mut c_void, itemSize: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLGetIndItem")] fn AVLGetIndItem(tree: AVLTreePtr, index: UInt32, dataPtr: *mut c_void, itemSize: *mut UInt32) -> u32; }
    let __r = AVLGetIndItem(tree, index, dataPtr, itemSize);
    __r as OSErr
}
/// `AVLGetIndItem`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLGetIndItem(tree: AVLTreePtr, index: UInt32, dataPtr: *mut c_void, itemSize: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0805, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) index as u32,
        a2 = in(reg) dataPtr as usize as u32,
        a3 = in(reg) itemSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLGetRefcon`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLGetRefcon(tree: AVLTreePtr, refCon: *mut *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLGetRefcon")] fn AVLGetRefcon(tree: AVLTreePtr, refCon: *mut *mut c_void) -> u32; }
    let __r = AVLGetRefcon(tree, refCon);
    __r as OSErr
}
/// `AVLGetRefcon`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLGetRefcon(tree: AVLTreePtr, refCon: *mut *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0409, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) refCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLInit`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLInit(flags: UInt32, compareItemsProc: AVLCompareItemsUPP, sizeItemProc: AVLItemSizeUPP, disposeItemProc: AVLDisposeItemUPP, refCon: *mut c_void, tree: *mut AVLTreePtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLInit")] fn AVLInit(flags: UInt32, compareItemsProc: AVLCompareItemsUPP, sizeItemProc: AVLItemSizeUPP, disposeItemProc: AVLDisposeItemUPP, refCon: *mut c_void, tree: *mut AVLTreePtr) -> u32; }
    let __r = AVLInit(flags, compareItemsProc, sizeItemProc, disposeItemProc, refCon, tree);
    __r as OSErr
}
/// `AVLInit`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLInit(flags: UInt32, compareItemsProc: AVLCompareItemsUPP, sizeItemProc: AVLItemSizeUPP, disposeItemProc: AVLDisposeItemUPP, refCon: *mut c_void, tree: *mut AVLTreePtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        "move.l {a5}, -(%sp)",
        ".short 0x303C, 0x0C01, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) flags as u32,
        a1 = in(reg) compareItemsProc as usize as u32,
        a2 = in(reg) sizeItemProc as usize as u32,
        a3 = in(reg) disposeItemProc as usize as u32,
        a4 = in(reg) refCon as usize as u32,
        a5 = in(reg) tree as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLInsert`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLInsert(tree: AVLTreePtr, data: *const c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLInsert")] fn AVLInsert(tree: AVLTreePtr, data: *const c_void) -> u32; }
    let __r = AVLInsert(tree, data);
    __r as OSErr
}
/// `AVLInsert`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLInsert(tree: AVLTreePtr, data: *const c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x303C, 0x0406, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) data as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLRemove`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLRemove(tree: AVLTreePtr, key: *const c_void, dataPtr: *mut c_void, itemSize: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLRemove")] fn AVLRemove(tree: AVLTreePtr, key: *const c_void, dataPtr: *mut c_void, itemSize: *mut UInt32) -> u32; }
    let __r = AVLRemove(tree, key, dataPtr, itemSize);
    __r as OSErr
}
/// `AVLRemove`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLRemove(tree: AVLTreePtr, key: *const c_void, dataPtr: *mut c_void, itemSize: *mut UInt32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0807, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) key as usize as u32,
        a2 = in(reg) dataPtr as usize as u32,
        a3 = in(reg) itemSize as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `AVLWalk`, from the SDK's `AVLTree`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn AVLWalk(tree: AVLTreePtr, walkProc: AVLWalkUPP, order: AVLOrder, walkRefCon: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AVLWalk")] fn AVLWalk(tree: AVLTreePtr, walkProc: AVLWalkUPP, order: AVLOrder, walkRefCon: *mut c_void) -> u32; }
    let __r = AVLWalk(tree, walkProc, order, walkRefCon);
    __r as OSErr
}
/// `AVLWalk`, from the SDK's `AVLTree`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AVLWalk(tree: AVLTreePtr, walkProc: AVLWalkUPP, order: AVLOrder, walkRefCon: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.w {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x303C, 0x0703, 0xAA80",
        "move.w (%sp)+, %d0",
        a0 = in(reg) tree as usize as u32,
        a1 = in(reg) walkProc as usize as u32,
        a2 = in(reg) order as u16,
        a3 = in(reg) walkRefCon as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `FindFolder`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FindFolder(vRefNum: i16, folderType: OSType, createFolder: Boolean, foundVRefNum: *mut i16, foundDirID: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FindFolder")] fn FindFolder(vRefNum: i16, folderType: OSType, createFolder: Boolean, foundVRefNum: *mut i16, foundDirID: *mut i32) -> u32; }
    let __r = FindFolder(vRefNum, folderType, createFolder, foundVRefNum, foundDirID);
    __r as OSErr
}
/// `FindFolder`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FindFolder(vRefNum: i16, folderType: OSType, createFolder: Boolean, foundVRefNum: *mut i16, foundDirID: *mut i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.b {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x7000, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) vRefNum as u16,
        a1 = in(reg) folderType as u32,
        a2 = in(reg_data) createFolder as u8,
        a3 = in(reg) foundVRefNum as usize as u32,
        a4 = in(reg) foundDirID as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewAlias`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewAlias(fromFile: FSSpecPtr, target: FSSpecPtr, alias: *mut AliasHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewAlias")] fn NewAlias(fromFile: FSSpecPtr, target: FSSpecPtr, alias: *mut AliasHandle) -> u32; }
    let __r = NewAlias(fromFile, target, alias);
    __r as OSErr
}
/// `NewAlias`, from the SDK's `AliasMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn NewAlias(fromFile: FSSpecPtr, target: FSSpecPtr, alias: *mut AliasHandle) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x7002, 0xA823",
        "move.w (%sp)+, %d0",
        a0 = in(reg) fromFile as usize as u32,
        a1 = in(reg) target as usize as u32,
        a2 = in(reg) alias as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `NewAliasMinimal`, from the SDK's `AliasMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn NewAliasMinimal(target: FSSpecPtr, alias: *mut AliasHandle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_NewAliasMinimal")] fn NewAliasMinimal(target: FSSpecPtr, alias: *mut AliasHandle) -> u32; }
    let __r = NewAliasMinimal(target, alias);
    __r as OSErr
}
