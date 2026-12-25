/// `GetVoiceDescription`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetVoiceDescription(voice: *const VoiceSpec, info: *mut VoiceDescription, infoLength: LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0610, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) voice as usize as u32,
        a1 = in(reg) info as usize as u32,
        a2 = in(reg) infoLength as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetVoiceInfo`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetVoiceInfo(voice: *const VoiceSpec, selector: OSType, voiceInfo: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVoiceInfo")] fn GetVoiceInfo(voice: *const VoiceSpec, selector: OSType, voiceInfo: *mut c_void) -> u32; }
    let __r = GetVoiceInfo(voice, selector, voiceInfo);
    __r as OSErr
}
/// `GetVoiceInfo`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetVoiceInfo(voice: *const VoiceSpec, selector: OSType, voiceInfo: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0614, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) voice as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) voiceInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SpeakText`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpeakText(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpeakText")] fn SpeakText(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT) -> u32; }
    let __r = SpeakText(chan, textBuf, textBytes);
    __r as OSErr
}
/// `SpeakText`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpeakText(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0624, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) textBuf as usize as u32,
        a2 = in(reg) textBytes as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetSpeechInfo`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSpeechInfo(chan: SpeechChannel, selector: OSType, speechInfo: *const c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpeechInfo")] fn SetSpeechInfo(chan: SpeechChannel, selector: OSType, speechInfo: *const c_void) -> u32; }
    let __r = SetSpeechInfo(chan, selector, speechInfo);
    __r as OSErr
}
/// `SetSpeechInfo`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSpeechInfo(chan: SpeechChannel, selector: OSType, speechInfo: *const c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0654, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) speechInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetSpeechInfo`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSpeechInfo(chan: SpeechChannel, selector: OSType, speechInfo: *mut c_void) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSpeechInfo")] fn GetSpeechInfo(chan: SpeechChannel, selector: OSType, speechInfo: *mut c_void) -> u32; }
    let __r = GetSpeechInfo(chan, selector, speechInfo);
    __r as OSErr
}
/// `GetSpeechInfo`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSpeechInfo(chan: SpeechChannel, selector: OSType, speechInfo: *mut c_void) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x203C, 0x0658, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) selector as u32,
        a2 = in(reg) speechInfo as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SpeakBuffer`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SpeakBuffer(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT, controlFlags: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpeakBuffer")] fn SpeakBuffer(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT, controlFlags: i32) -> u32; }
    let __r = SpeakBuffer(chan, textBuf, textBytes, controlFlags);
    __r as OSErr
}
/// `SpeakBuffer`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpeakBuffer(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT, controlFlags: i32) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x203C, 0x0828, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) textBuf as usize as u32,
        a2 = in(reg) textBytes as u32,
        a3 = in(reg) controlFlags as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `TextToPhonemes`, from the SDK's `SpeechManager`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TextToPhonemes(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT, phonemeBuf: Handle, phonemeBytes: *mut LONGINT) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TextToPhonemes")] fn TextToPhonemes(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT, phonemeBuf: Handle, phonemeBytes: *mut LONGINT) -> u32; }
    let __r = TextToPhonemes(chan, textBuf, textBytes, phonemeBuf, phonemeBytes);
    __r as OSErr
}
/// `TextToPhonemes`, from the SDK's `SpeechManager`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TextToPhonemes(chan: SpeechChannel, textBuf: *const c_void, textBytes: ULONGINT, phonemeBuf: Handle, phonemeBytes: *mut LONGINT) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x203C, 0x0A5C, 0x000C, 0xA800",
        "move.w (%sp)+, %d0",
        a0 = in(reg) chan as usize as u32,
        a1 = in(reg) textBuf as usize as u32,
        a2 = in(reg) textBytes as u32,
        a3 = in(reg) phonemeBuf as usize as u32,
        a4 = in(reg) phonemeBytes as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SROpenRecognitionSystem`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SROpenRecognitionSystem(system: *mut SRRecognitionSystem, systemID: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SROpenRecognitionSystem")] fn SROpenRecognitionSystem(system: *mut SRRecognitionSystem, systemID: OSType) -> u32; }
    let __r = SROpenRecognitionSystem(system, systemID);
    __r as OSErr
}

/// `SRCloseRecognitionSystem`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRCloseRecognitionSystem(system: SRRecognitionSystem) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRCloseRecognitionSystem")] fn SRCloseRecognitionSystem(system: SRRecognitionSystem) -> u32; }
    let __r = SRCloseRecognitionSystem(system);
    __r as OSErr
}

/// `SRSetProperty`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRSetProperty(srObject: SRObject, selector: OSType, property: *const c_void, propertyLen: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRSetProperty")] fn SRSetProperty(srObject: SRObject, selector: OSType, property: *const c_void, propertyLen: Size) -> u32; }
    let __r = SRSetProperty(srObject, selector, property, propertyLen);
    __r as OSErr
}

/// `SRGetProperty`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRGetProperty(srObject: SRObject, selector: OSType, property: *mut c_void, propertyLen: *mut Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRGetProperty")] fn SRGetProperty(srObject: SRObject, selector: OSType, property: *mut c_void, propertyLen: *mut Size) -> u32; }
    let __r = SRGetProperty(srObject, selector, property, propertyLen);
    __r as OSErr
}

/// `SRReleaseObject`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRReleaseObject(srObject: SRObject) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRReleaseObject")] fn SRReleaseObject(srObject: SRObject) -> u32; }
    let __r = SRReleaseObject(srObject);
    __r as OSErr
}

/// `SRGetReference`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRGetReference(srObject: SRObject, newObjectRef: *mut SRObject) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRGetReference")] fn SRGetReference(srObject: SRObject, newObjectRef: *mut SRObject) -> u32; }
    let __r = SRGetReference(srObject, newObjectRef);
    __r as OSErr
}

/// `SRNewRecognizer`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewRecognizer(system: SRRecognitionSystem, recognizer: *mut SRRecognizer, sourceID: OSType) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewRecognizer")] fn SRNewRecognizer(system: SRRecognitionSystem, recognizer: *mut SRRecognizer, sourceID: OSType) -> u32; }
    let __r = SRNewRecognizer(system, recognizer, sourceID);
    __r as OSErr
}

/// `SRStartListening`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRStartListening(recognizer: SRRecognizer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRStartListening")] fn SRStartListening(recognizer: SRRecognizer) -> u32; }
    let __r = SRStartListening(recognizer);
    __r as OSErr
}

/// `SRStopListening`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRStopListening(recognizer: SRRecognizer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRStopListening")] fn SRStopListening(recognizer: SRRecognizer) -> u32; }
    let __r = SRStopListening(recognizer);
    __r as OSErr
}

/// `SRSetLanguageModel`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRSetLanguageModel(recognizer: SRRecognizer, languageModel: SRLanguageModel) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRSetLanguageModel")] fn SRSetLanguageModel(recognizer: SRRecognizer, languageModel: SRLanguageModel) -> u32; }
    let __r = SRSetLanguageModel(recognizer, languageModel);
    __r as OSErr
}

/// `SRGetLanguageModel`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRGetLanguageModel(recognizer: SRRecognizer, languageModel: *mut SRLanguageModel) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRGetLanguageModel")] fn SRGetLanguageModel(recognizer: SRRecognizer, languageModel: *mut SRLanguageModel) -> u32; }
    let __r = SRGetLanguageModel(recognizer, languageModel);
    __r as OSErr
}

/// `SRContinueRecognition`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRContinueRecognition(recognizer: SRRecognizer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRContinueRecognition")] fn SRContinueRecognition(recognizer: SRRecognizer) -> u32; }
    let __r = SRContinueRecognition(recognizer);
    __r as OSErr
}

/// `SRCancelRecognition`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRCancelRecognition(recognizer: SRRecognizer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRCancelRecognition")] fn SRCancelRecognition(recognizer: SRRecognizer) -> u32; }
    let __r = SRCancelRecognition(recognizer);
    __r as OSErr
}

/// `SRIdle`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRIdle() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRIdle")] fn SRIdle() -> u32; }
    let __r = SRIdle();
    __r as OSErr
}

/// `SRNewLanguageModel`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewLanguageModel(system: SRRecognitionSystem, model: *mut SRLanguageModel, name: *const c_void, nameLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewLanguageModel")] fn SRNewLanguageModel(system: SRRecognitionSystem, model: *mut SRLanguageModel, name: *const c_void, nameLength: Size) -> u32; }
    let __r = SRNewLanguageModel(system, model, name, nameLength);
    __r as OSErr
}

/// `SRNewPath`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewPath(system: SRRecognitionSystem, path: *mut SRPath) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewPath")] fn SRNewPath(system: SRRecognitionSystem, path: *mut SRPath) -> u32; }
    let __r = SRNewPath(system, path);
    __r as OSErr
}

/// `SRNewPhrase`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewPhrase(system: SRRecognitionSystem, phrase: *mut SRPhrase, text: *const c_void, textLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewPhrase")] fn SRNewPhrase(system: SRRecognitionSystem, phrase: *mut SRPhrase, text: *const c_void, textLength: Size) -> u32; }
    let __r = SRNewPhrase(system, phrase, text, textLength);
    __r as OSErr
}

/// `SRNewWord`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewWord(system: SRRecognitionSystem, word: *mut SRWord, text: *const c_void, textLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewWord")] fn SRNewWord(system: SRRecognitionSystem, word: *mut SRWord, text: *const c_void, textLength: Size) -> u32; }
    let __r = SRNewWord(system, word, text, textLength);
    __r as OSErr
}

/// `SRPutLanguageObjectIntoHandle`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRPutLanguageObjectIntoHandle(languageObject: SRLanguageObject, lobjHandle: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRPutLanguageObjectIntoHandle")] fn SRPutLanguageObjectIntoHandle(languageObject: SRLanguageObject, lobjHandle: Handle) -> u32; }
    let __r = SRPutLanguageObjectIntoHandle(languageObject, lobjHandle);
    __r as OSErr
}

/// `SRPutLanguageObjectIntoDataFile`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRPutLanguageObjectIntoDataFile(languageObject: SRLanguageObject, fRefNum: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRPutLanguageObjectIntoDataFile")] fn SRPutLanguageObjectIntoDataFile(languageObject: SRLanguageObject, fRefNum: i16) -> u32; }
    let __r = SRPutLanguageObjectIntoDataFile(languageObject, fRefNum);
    __r as OSErr
}

/// `SRNewLanguageObjectFromHandle`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewLanguageObjectFromHandle(system: SRRecognitionSystem, languageObject: *mut SRLanguageObject, lObjHandle: Handle) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewLanguageObjectFromHandle")] fn SRNewLanguageObjectFromHandle(system: SRRecognitionSystem, languageObject: *mut SRLanguageObject, lObjHandle: Handle) -> u32; }
    let __r = SRNewLanguageObjectFromHandle(system, languageObject, lObjHandle);
    __r as OSErr
}

/// `SRNewLanguageObjectFromDataFile`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRNewLanguageObjectFromDataFile(system: SRRecognitionSystem, languageObject: *mut SRLanguageObject, fRefNum: i16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRNewLanguageObjectFromDataFile")] fn SRNewLanguageObjectFromDataFile(system: SRRecognitionSystem, languageObject: *mut SRLanguageObject, fRefNum: i16) -> u32; }
    let __r = SRNewLanguageObjectFromDataFile(system, languageObject, fRefNum);
    __r as OSErr
}

/// `SREmptyLanguageObject`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SREmptyLanguageObject(languageObject: SRLanguageObject) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SREmptyLanguageObject")] fn SREmptyLanguageObject(languageObject: SRLanguageObject) -> u32; }
    let __r = SREmptyLanguageObject(languageObject);
    __r as OSErr
}

/// `SRChangeLanguageObject`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRChangeLanguageObject(languageObject: SRLanguageObject, text: *const c_void, textLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRChangeLanguageObject")] fn SRChangeLanguageObject(languageObject: SRLanguageObject, text: *const c_void, textLength: Size) -> u32; }
    let __r = SRChangeLanguageObject(languageObject, text, textLength);
    __r as OSErr
}

/// `SRAddLanguageObject`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRAddLanguageObject(base: SRLanguageObject, addon: SRLanguageObject) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRAddLanguageObject")] fn SRAddLanguageObject(base: SRLanguageObject, addon: SRLanguageObject) -> u32; }
    let __r = SRAddLanguageObject(base, addon);
    __r as OSErr
}

/// `SRAddText`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRAddText(base: SRLanguageObject, text: *const c_void, textLength: Size, refCon: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRAddText")] fn SRAddText(base: SRLanguageObject, text: *const c_void, textLength: Size, refCon: i32) -> u32; }
    let __r = SRAddText(base, text, textLength, refCon);
    __r as OSErr
}

/// `SRRemoveLanguageObject`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRRemoveLanguageObject(base: SRLanguageObject, toRemove: SRLanguageObject) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRRemoveLanguageObject")] fn SRRemoveLanguageObject(base: SRLanguageObject, toRemove: SRLanguageObject) -> u32; }
    let __r = SRRemoveLanguageObject(base, toRemove);
    __r as OSErr
}

/// `SRCountItems`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRCountItems(container: SRSpeechObject, count: *mut i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRCountItems")] fn SRCountItems(container: SRSpeechObject, count: *mut i32) -> u32; }
    let __r = SRCountItems(container, count);
    __r as OSErr
}

/// `SRGetIndexedItem`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRGetIndexedItem(container: SRSpeechObject, item: *mut SRSpeechObject, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRGetIndexedItem")] fn SRGetIndexedItem(container: SRSpeechObject, item: *mut SRSpeechObject, index: i32) -> u32; }
    let __r = SRGetIndexedItem(container, item, index);
    __r as OSErr
}

/// `SRSetIndexedItem`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRSetIndexedItem(container: SRSpeechObject, item: SRSpeechObject, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRSetIndexedItem")] fn SRSetIndexedItem(container: SRSpeechObject, item: SRSpeechObject, index: i32) -> u32; }
    let __r = SRSetIndexedItem(container, item, index);
    __r as OSErr
}

/// `SRRemoveIndexedItem`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRRemoveIndexedItem(container: SRSpeechObject, index: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRRemoveIndexedItem")] fn SRRemoveIndexedItem(container: SRSpeechObject, index: i32) -> u32; }
    let __r = SRRemoveIndexedItem(container, index);
    __r as OSErr
}

/// `SRDrawText`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRDrawText(recognizer: SRRecognizer, dispText: *const c_void, dispLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRDrawText")] fn SRDrawText(recognizer: SRRecognizer, dispText: *const c_void, dispLength: Size) -> u32; }
    let __r = SRDrawText(recognizer, dispText, dispLength);
    __r as OSErr
}

/// `SRDrawRecognizedText`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRDrawRecognizedText(recognizer: SRRecognizer, dispText: *const c_void, dispLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRDrawRecognizedText")] fn SRDrawRecognizedText(recognizer: SRRecognizer, dispText: *const c_void, dispLength: Size) -> u32; }
    let __r = SRDrawRecognizedText(recognizer, dispText, dispLength);
    __r as OSErr
}

/// `SRSpeakText`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRSpeakText(recognizer: SRRecognizer, speakText: *const c_void, speakLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRSpeakText")] fn SRSpeakText(recognizer: SRRecognizer, speakText: *const c_void, speakLength: Size) -> u32; }
    let __r = SRSpeakText(recognizer, speakText, speakLength);
    __r as OSErr
}

/// `SRSpeakAndDrawText`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRSpeakAndDrawText(recognizer: SRRecognizer, text: *const c_void, textLength: Size) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRSpeakAndDrawText")] fn SRSpeakAndDrawText(recognizer: SRRecognizer, text: *const c_void, textLength: Size) -> u32; }
    let __r = SRSpeakAndDrawText(recognizer, text, textLength);
    __r as OSErr
}

/// `SRStopSpeech`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRStopSpeech(recognizer: SRRecognizer) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRStopSpeech")] fn SRStopSpeech(recognizer: SRRecognizer) -> u32; }
    let __r = SRStopSpeech(recognizer);
    __r as OSErr
}

/// `SRSpeechBusy`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRSpeechBusy(recognizer: SRRecognizer) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRSpeechBusy")] fn SRSpeechBusy(recognizer: SRRecognizer) -> u32; }
    let __r = SRSpeechBusy(recognizer);
    __r as Boolean
}

/// `SRProcessBegin`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRProcessBegin(recognizer: SRRecognizer, failed: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRProcessBegin")] fn SRProcessBegin(recognizer: SRRecognizer, failed: Boolean) -> u32; }
    let __r = SRProcessBegin(recognizer, failed);
    __r as OSErr
}

/// `SRProcessEnd`, from the SDK's `SpeechRecognition`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SRProcessEnd(recognizer: SRRecognizer, failed: Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SRProcessEnd")] fn SRProcessEnd(recognizer: SRRecognizer, failed: Boolean) -> u32; }
    let __r = SRProcessEnd(recognizer, failed);
    __r as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDefaultStartup` (trap `0xA07D`), from the SDK's `StartMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDefaultStartup")] pub fn GetDefaultStartup(paramBlock: DefStartPtr);
}
/// `GetDefaultStartup` (trap `0xA07D`), from the SDK's `StartMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDefaultStartup(paramBlock: DefStartPtr) {
    ::core::arch::asm!(
        ".short 0xA07D",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDefaultStartup` (trap `0xA07E`), from the SDK's `StartMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDefaultStartup")] pub fn SetDefaultStartup(paramBlock: DefStartPtr);
}
/// `SetDefaultStartup` (trap `0xA07E`), from the SDK's `StartMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDefaultStartup(paramBlock: DefStartPtr) {
    ::core::arch::asm!(
        ".short 0xA07E",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetVideoDefault` (trap `0xA080`), from the SDK's `StartMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetVideoDefault")] pub fn GetVideoDefault(paramBlock: DefVideoPtr);
}
/// `GetVideoDefault` (trap `0xA080`), from the SDK's `StartMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetVideoDefault(paramBlock: DefVideoPtr) {
    ::core::arch::asm!(
        ".short 0xA080",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetVideoDefault` (trap `0xA081`), from the SDK's `StartMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetVideoDefault")] pub fn SetVideoDefault(paramBlock: DefVideoPtr);
}
/// `SetVideoDefault` (trap `0xA081`), from the SDK's `StartMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetVideoDefault(paramBlock: DefVideoPtr) {
    ::core::arch::asm!(
        ".short 0xA081",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetOSDefault` (trap `0xA084`), from the SDK's `StartMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetOSDefault")] pub fn GetOSDefault(paramBlock: DefOSPtr);
}
/// `GetOSDefault` (trap `0xA084`), from the SDK's `StartMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetOSDefault(paramBlock: DefOSPtr) {
    ::core::arch::asm!(
        ".short 0xA084",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetOSDefault` (trap `0xA083`), from the SDK's `StartMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetOSDefault")] pub fn SetOSDefault(paramBlock: DefOSPtr);
}
/// `SetOSDefault` (trap `0xA083`), from the SDK's `StartMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetOSDefault(paramBlock: DefOSPtr) {
    ::core::arch::asm!(
        ".short 0xA083",
        inout("a0") paramBlock as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SFPPutFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFPPutFile")] pub fn SFPPutFile(p: Point, prompt: ConstStringPtr, name: ConstStringPtr, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP);
}
/// `SFPPutFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFPPutFile(p: Point, prompt: ConstStringPtr, name: ConstStringPtr, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP) {
    let __a: [u32; 7] = [p as u32, prompt as usize as u32, name as usize as u32, dh as usize as u32, rep as usize as u32, dig as i32 as u32, fp as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.w (22,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x3F3C, 0x0003, 0xA9EA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SFPutFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFPutFile")] pub fn SFPutFile(p: Point, prompt: ConstStringPtr, name: ConstStringPtr, dh: DlgHookUPP, rep: *mut SFReply);
}
/// `SFPutFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFPutFile(p: Point, prompt: ConstStringPtr, name: ConstStringPtr, dh: DlgHookUPP, rep: *mut SFReply) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x3F3C, 0x0001, 0xA9EA",
        a0 = in(reg) p as u32,
        a1 = in(reg) prompt as usize as u32,
        a2 = in(reg) name as usize as u32,
        a3 = in(reg) dh as usize as u32,
        a4 = in(reg) rep as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SFPGetFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFPGetFile")] pub fn SFPGetFile(p: Point, prompt: ConstStringPtr, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP);
}
/// `SFPGetFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFPGetFile(p: Point, prompt: ConstStringPtr, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply, dig: INTEGER, fp: ModalFilterUPP) {
    let __a: [u32; 9] = [p as u32, prompt as usize as u32, filef as usize as u32, numt as i32 as u32, tl as usize as u32, dh as usize as u32, rep as usize as u32, dig as i32 as u32, fp as usize as u32];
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
        ".short 0x3F3C, 0x0004, 0xA9EA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SFGetFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SFGetFile")] pub fn SFGetFile(p: Point, prompt: ConstStringPtr, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply);
}
/// `SFGetFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SFGetFile(p: Point, prompt: ConstStringPtr, filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, dh: DlgHookUPP, rep: *mut SFReply) {
    let __a: [u32; 7] = [p as u32, prompt as usize as u32, filef as usize as u32, numt as i32 as u32, tl as usize as u32, dh as usize as u32, rep as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x3F3C, 0x0002, 0xA9EA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StandardGetFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StandardGetFile")] pub fn StandardGetFile(filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, replyp: *mut StandardFileReply);
}
/// `StandardGetFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StandardGetFile(filef: FileFilterUPP, numt: INTEGER, tl: *mut OSType, replyp: *mut StandardFileReply) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.w {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x3F3C, 0x0006, 0xA9EA",
        a0 = in(reg) filef as usize as u32,
        a1 = in(reg) numt as u16,
        a2 = in(reg) tl as usize as u32,
        a3 = in(reg) replyp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `StandardPutFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StandardPutFile")] pub fn StandardPutFile(prompt: ConstStringPtr, defaultname: ConstStringPtr, replyp: *mut StandardFileReply);
}
/// `StandardPutFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn StandardPutFile(prompt: ConstStringPtr, defaultname: ConstStringPtr, replyp: *mut StandardFileReply) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x0005, 0xA9EA",
        a0 = in(reg) prompt as usize as u32,
        a1 = in(reg) defaultname as usize as u32,
        a2 = in(reg) replyp as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CustomPutFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CustomPutFile")] pub fn CustomPutFile(prompt: ConstStringPtr, defaultName: ConstStringPtr, replyp: *mut StandardFileReply, dlgid: INTEGER, where_: Point, dlghook: DlgHookYDUPP, filterproc: ModalFilterYDUPP, activeList: Ptr, activateproc: ActivateYDUPP, yourdatap: *mut c_void);
}
/// `CustomPutFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CustomPutFile(prompt: ConstStringPtr, defaultName: ConstStringPtr, replyp: *mut StandardFileReply, dlgid: INTEGER, where_: Point, dlghook: DlgHookYDUPP, filterproc: ModalFilterYDUPP, activeList: Ptr, activateproc: ActivateYDUPP, yourdatap: *mut c_void) {
    let __a: [u32; 10] = [prompt as usize as u32, defaultName as usize as u32, replyp as usize as u32, dlgid as i32 as u32, where_ as u32, dlghook as usize as u32, filterproc as usize as u32, activeList as usize as u32, activateproc as usize as u32, yourdatap as usize as u32];
    ::core::arch::asm!(
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.l (8,%a0), -(%sp)",
        "move.w (14,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        "move.l (28,%a0), -(%sp)",
        "move.l (32,%a0), -(%sp)",
        "move.l (36,%a0), -(%sp)",
        ".short 0x3F3C, 0x0007, 0xA9EA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `CustomGetFile`, from the SDK's `StdFilePkg`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CustomGetFile")] pub fn CustomGetFile(filefilter: FileFilterYDUPP, numtypes: INTEGER, typelist: *mut OSType, replyp: *mut StandardFileReply, dlgid: INTEGER, where_: Point, dlghook: DlgHookYDUPP, filterproc: ModalFilterYDUPP, activeList: Ptr, activateproc: ActivateYDUPP, yourdatap: *mut c_void);
}
/// `CustomGetFile`, from the SDK's `StdFilePkg`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CustomGetFile(filefilter: FileFilterYDUPP, numtypes: INTEGER, typelist: *mut OSType, replyp: *mut StandardFileReply, dlgid: INTEGER, where_: Point, dlghook: DlgHookYDUPP, filterproc: ModalFilterYDUPP, activeList: Ptr, activateproc: ActivateYDUPP, yourdatap: *mut c_void) {
    let __a: [u32; 11] = [filefilter as usize as u32, numtypes as i32 as u32, typelist as usize as u32, replyp as usize as u32, dlgid as i32 as u32, where_ as u32, dlghook as usize as u32, filterproc as usize as u32, activeList as usize as u32, activateproc as usize as u32, yourdatap as usize as u32];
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
        ".short 0x3F3C, 0x0008, 0xA9EA",
        lateout("d0") _,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SysError` (trap `0xA9C9`), from the SDK's `SysErr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SysError")] pub fn SysError(errorcode: i16);
}
/// `SysError` (trap `0xA9C9`), from the SDK's `SysErr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SysError(errorcode: i16) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA9C9",
        a0 = in(reg) errorcode as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `InitTEL`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitTEL() -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitTEL")] fn InitTEL() -> u32; }
    let __r = InitTEL();
    __r as TELErr
}

/// `TELAcceptCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELAcceptCall(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELAcceptCall")] fn TELAcceptCall(hTELCA: TELCAHandle) -> u32; }
    let __r = TELAcceptCall(hTELCA);
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELActivate`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELActivate")] pub fn TELActivate(hTEL: TELHandle, activate: Boolean);
}

/// `TELAlert`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELAlert(hTEL: TELHandle, level: *mut INTEGER, alertPattern: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELAlert")] fn TELAlert(hTEL: TELHandle, level: *mut INTEGER, alertPattern: INTEGER) -> u32; }
    let __r = TELAlert(hTEL, level, alertPattern);
    __r as TELErr
}

/// `TELAnswerCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELAnswerCall(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELAnswerCall")] fn TELAnswerCall(hTELCA: TELCAHandle) -> u32; }
    let __r = TELAnswerCall(hTELCA);
    __r as TELErr
}

/// `TELCADispose`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCADispose(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCADispose")] fn TELCADispose(hTELCA: TELCAHandle) -> u32; }
    let __r = TELCADispose(hTELCA);
    __r as TELErr
}

/// `TELCAEventsSupp`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCAEventsSupp(hTELDN: TELDNHandle, eventMask: *mut i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCAEventsSupp")] fn TELCAEventsSupp(hTELDN: TELDNHandle, eventMask: *mut i32) -> u32; }
    let __r = TELCAEventsSupp(hTELDN, eventMask);
    __r as TELErr
}

/// `TELCALookup`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCALookup(hTELDN: TELDNHandle, internalExternal: INTEGER, index: INTEGER, hTELCA: *mut TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCALookup")] fn TELCALookup(hTELDN: TELDNHandle, internalExternal: INTEGER, index: INTEGER, hTELCA: *mut TELCAHandle) -> u32; }
    let __r = TELCALookup(hTELDN, internalExternal, index, hTELCA);
    __r as TELErr
}

/// `TELCAMsgHand`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCAMsgHand(hTELDN: TELDNHandle, eventMask: i32, msgProc: TelephoneCAMsgUPP, globals: i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCAMsgHand")] fn TELCAMsgHand(hTELDN: TELDNHandle, eventMask: i32, msgProc: TelephoneCAMsgUPP, globals: i32) -> u32; }
    let __r = TELCAMsgHand(hTELDN, eventMask, msgProc, globals);
    __r as TELErr
}

/// `TELCASilenceDetect`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCASilenceDetect(hTELCA: TELCAHandle, DetectOn: Boolean, Period: i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCASilenceDetect")] fn TELCASilenceDetect(hTELCA: TELCAHandle, DetectOn: Boolean, Period: i32) -> u32; }
    let __r = TELCASilenceDetect(hTELCA, DetectOn, Period);
    __r as TELErr
}

/// `TELCAVoiceDetect`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCAVoiceDetect(hTELCA: TELCAHandle, VoiceDetectOn: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCAVoiceDetect")] fn TELCAVoiceDetect(hTELCA: TELCAHandle, VoiceDetectOn: Boolean) -> u32; }
    let __r = TELCAVoiceDetect(hTELCA, VoiceDetectOn);
    __r as TELErr
}

/// `TELCallPickup`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCallPickup(hTELCA: TELCAHandle, pickupDN: ConstStr255Param, pickupGroupID: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCallPickup")] fn TELCallPickup(hTELCA: TELCAHandle, pickupDN: ConstStr255Param, pickupGroupID: INTEGER) -> u32; }
    let __r = TELCallPickup(hTELCA, pickupDN, pickupGroupID);
    __r as TELErr
}

/// `TELCallbackClear`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCallbackClear(hTEL: TELHandle, callbackRef: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCallbackClear")] fn TELCallbackClear(hTEL: TELHandle, callbackRef: INTEGER) -> u32; }
    let __r = TELCallbackClear(hTEL, callbackRef);
    __r as TELErr
}

/// `TELCallbackNow`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCallbackNow(hTELCA: TELCAHandle, callbackRef: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCallbackNow")] fn TELCallbackNow(hTELCA: TELCAHandle, callbackRef: INTEGER) -> u32; }
    let __r = TELCallbackNow(hTELCA, callbackRef);
    __r as TELErr
}

/// `TELCallbackSet`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCallbackSet(hTELCA: TELCAHandle, callbackRef: *mut INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCallbackSet")] fn TELCallbackSet(hTELCA: TELCAHandle, callbackRef: *mut INTEGER) -> u32; }
    let __r = TELCallbackSet(hTELCA, callbackRef);
    __r as TELErr
}

/// `TELChoose`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELChoose(hTEL: *mut TELHandle, where_: Point, idleProc: TelephoneChooseIdleUPP) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELChoose")] fn TELChoose(hTEL: *mut TELHandle, where_: Point, idleProc: TelephoneChooseIdleUPP) -> u32; }
    let __r = TELChoose(hTEL, where_, idleProc);
    __r as TELErr
}

/// `TELCloseTerm`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCloseTerm(hTEL: TELHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCloseTerm")] fn TELCloseTerm(hTEL: TELHandle) -> u32; }
    let __r = TELCloseTerm(hTEL);
    __r as TELErr
}

/// `TELClrCAMsgHand`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELClrCAMsgHand(hTELDN: TELDNHandle, msgProc: TelephoneCAMsgUPP) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELClrCAMsgHand")] fn TELClrCAMsgHand(hTELDN: TELDNHandle, msgProc: TelephoneCAMsgUPP) -> u32; }
    let __r = TELClrCAMsgHand(hTELDN, msgProc);
    __r as TELErr
}

/// `TELClrDNMsgHand`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELClrDNMsgHand(hTELDN: TELDNHandle, msgProc: TelephoneDNMsgUPP) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELClrDNMsgHand")] fn TELClrDNMsgHand(hTELDN: TELDNHandle, msgProc: TelephoneDNMsgUPP) -> u32; }
    let __r = TELClrDNMsgHand(hTELDN, msgProc);
    __r as TELErr
}

/// `TELClrTermMsgHand`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELClrTermMsgHand(hTEL: TELHandle, msgProc: TelephoneTermMsgUPP) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELClrTermMsgHand")] fn TELClrTermMsgHand(hTEL: TELHandle, msgProc: TelephoneTermMsgUPP) -> u32; }
    let __r = TELClrTermMsgHand(hTEL, msgProc);
    __r as TELErr
}

/// `TELConferenceEstablish`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELConferenceEstablish(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELConferenceEstablish")] fn TELConferenceEstablish(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle) -> u32; }
    let __r = TELConferenceEstablish(hTELCA1, hTELCA2);
    __r as TELErr
}

/// `TELConferencePrep`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELConferencePrep(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle, numToConference: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELConferencePrep")] fn TELConferencePrep(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle, numToConference: INTEGER) -> u32; }
    let __r = TELConferencePrep(hTELCA1, hTELCA2, numToConference);
    __r as TELErr
}

/// `TELConferenceSplit`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELConferenceSplit(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELConferenceSplit")] fn TELConferenceSplit(hTELCA: TELCAHandle) -> u32; }
    let __r = TELConferenceSplit(hTELCA);
    __r as TELErr
}

/// `TELConnect`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELConnect(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELConnect")] fn TELConnect(hTELCA: TELCAHandle) -> u32; }
    let __r = TELConnect(hTELCA);
    __r as TELErr
}

/// `TELCountCAs`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCountCAs(hTELDN: TELDNHandle, internalExternal: INTEGER) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCountCAs")] fn TELCountCAs(hTELDN: TELDNHandle, internalExternal: INTEGER) -> u32; }
    let __r = TELCountCAs(hTELDN, internalExternal);
    __r as INTEGER
}

/// `TELCountDNs`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELCountDNs(hTEL: TELHandle, dnType: INTEGER, physical: Boolean) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELCountDNs")] fn TELCountDNs(hTEL: TELHandle, dnType: INTEGER, physical: Boolean) -> u32; }
    let __r = TELCountDNs(hTEL, dnType, physical);
    __r as INTEGER
}

/// `TELDNDClear`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNDClear(hTELDN: TELDNHandle, dndType: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNDClear")] fn TELDNDClear(hTELDN: TELDNHandle, dndType: INTEGER) -> u32; }
    let __r = TELDNDClear(hTELDN, dndType);
    __r as TELErr
}

/// `TELDNDSet`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNDSet(hTELDN: TELDNHandle, dndType: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNDSet")] fn TELDNDSet(hTELDN: TELDNHandle, dndType: INTEGER) -> u32; }
    let __r = TELDNDSet(hTELDN, dndType);
    __r as TELErr
}

/// `TELDNDispose`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNDispose(hTELDN: TELDNHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNDispose")] fn TELDNDispose(hTELDN: TELDNHandle) -> u32; }
    let __r = TELDNDispose(hTELDN);
    __r as TELErr
}

/// `TELDNEventsSupp`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNEventsSupp(hTELDN: TELDNHandle, eventMask: *mut i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNEventsSupp")] fn TELDNEventsSupp(hTELDN: TELDNHandle, eventMask: *mut i32) -> u32; }
    let __r = TELDNEventsSupp(hTELDN, eventMask);
    __r as TELErr
}

/// `TELDNGetDTMF`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNGetDTMF(hTELDN: TELDNHandle, dtmfOn: *mut Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNGetDTMF")] fn TELDNGetDTMF(hTELDN: TELDNHandle, dtmfOn: *mut Boolean) -> u32; }
    let __r = TELDNGetDTMF(hTELDN, dtmfOn);
    __r as TELErr
}

/// `TELDNLookupByIndex`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNLookupByIndex(hTEL: TELHandle, dnType: INTEGER, physical: Boolean, index: INTEGER, hTELDN: *mut TELDNHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNLookupByIndex")] fn TELDNLookupByIndex(hTEL: TELHandle, dnType: INTEGER, physical: Boolean, index: INTEGER, hTELDN: *mut TELDNHandle) -> u32; }
    let __r = TELDNLookupByIndex(hTEL, dnType, physical, index, hTELDN);
    __r as TELErr
}

/// `TELDNLookupByName`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNLookupByName(hTEL: TELHandle, DN: ConstStr255Param, hTELDN: *mut TELDNHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNLookupByName")] fn TELDNLookupByName(hTEL: TELHandle, DN: ConstStr255Param, hTELDN: *mut TELDNHandle) -> u32; }
    let __r = TELDNLookupByName(hTEL, DN, hTELDN);
    __r as TELErr
}

/// `TELDNMsgHand`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNMsgHand(hTELDN: TELDNHandle, allDNs: Boolean, eventMask: i32, msgProc: TelephoneDNMsgUPP, globals: i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNMsgHand")] fn TELDNMsgHand(hTELDN: TELDNHandle, allDNs: Boolean, eventMask: i32, msgProc: TelephoneDNMsgUPP, globals: i32) -> u32; }
    let __r = TELDNMsgHand(hTELDN, allDNs, eventMask, msgProc, globals);
    __r as TELErr
}

/// `TELDNSelect`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNSelect(hTELDN: TELDNHandle, select: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNSelect")] fn TELDNSelect(hTELDN: TELDNHandle, select: Boolean) -> u32; }
    let __r = TELDNSelect(hTELDN, select);
    __r as TELErr
}

/// `TELDNSetAutoAnswer`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNSetAutoAnswer(hTELDN: TELDNHandle, AutoAnswerOn: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNSetAutoAnswer")] fn TELDNSetAutoAnswer(hTELDN: TELDNHandle, AutoAnswerOn: Boolean) -> u32; }
    let __r = TELDNSetAutoAnswer(hTELDN, AutoAnswerOn);
    __r as TELErr
}

/// `TELDNSetDTMF`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNSetDTMF(hTELDN: TELDNHandle, dtmfOn: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNSetDTMF")] fn TELDNSetDTMF(hTELDN: TELDNHandle, dtmfOn: Boolean) -> u32; }
    let __r = TELDNSetDTMF(hTELDN, dtmfOn);
    __r as TELErr
}

/// `TELDNTollSaverControl`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDNTollSaverControl(hTELDN: TELDNHandle, QuickAnswer: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDNTollSaverControl")] fn TELDNTollSaverControl(hTELDN: TELDNHandle, QuickAnswer: Boolean) -> u32; }
    let __r = TELDNTollSaverControl(hTELDN, QuickAnswer);
    __r as TELErr
}

/// `TELDefault`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDefault")] fn TELDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean) -> u32; }
    let __r = TELDefault(theConfig, procID, allocate);
    __r as TELErr
}

/// `TELDeflectCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDeflectCall(hTELCA: TELCAHandle, rmtDN: ConstStr255Param, rmtName: ConstStr255Param, rmtSubaddress: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDeflectCall")] fn TELDeflectCall(hTELCA: TELCAHandle, rmtDN: ConstStr255Param, rmtName: ConstStr255Param, rmtSubaddress: ConstStr255Param) -> u32; }
    let __r = TELDeflectCall(hTELCA, rmtDN, rmtName, rmtSubaddress);
    __r as TELErr
}

/// `TELDialDigits`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDialDigits(hTELCA: TELCAHandle, digits: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDialDigits")] fn TELDialDigits(hTELCA: TELCAHandle, digits: ConstStr255Param) -> u32; }
    let __r = TELDialDigits(hTELCA, digits);
    __r as TELErr
}

/// `TELDispose`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDispose(hTEL: TELHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDispose")] fn TELDispose(hTEL: TELHandle) -> u32; }
    let __r = TELDispose(hTEL);
    __r as TELErr
}

/// `TELDisposeDNSoundInput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDisposeDNSoundInput(hTELDN: TELDNHandle, deviceName: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDisposeDNSoundInput")] fn TELDisposeDNSoundInput(hTELDN: TELDNHandle, deviceName: ConstStr255Param) -> u32; }
    let __r = TELDisposeDNSoundInput(hTELDN, deviceName);
    __r as TELErr
}

/// `TELDisposeDNSoundOutput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDisposeDNSoundOutput(hTELDN: TELDNHandle, SndOut: Component) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDisposeDNSoundOutput")] fn TELDisposeDNSoundOutput(hTELDN: TELDNHandle, SndOut: Component) -> u32; }
    let __r = TELDisposeDNSoundOutput(hTELDN, SndOut);
    __r as TELErr
}

/// `TELDisposeHSSoundInput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDisposeHSSoundInput(termHand: TELHandle, deviceName: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDisposeHSSoundInput")] fn TELDisposeHSSoundInput(termHand: TELHandle, deviceName: ConstStr255Param) -> u32; }
    let __r = TELDisposeHSSoundInput(termHand, deviceName);
    __r as TELErr
}

/// `TELDisposeHSSoundOutput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDisposeHSSoundOutput(termHand: TELHandle, SndOut: Component) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDisposeHSSoundOutput")] fn TELDisposeHSSoundOutput(termHand: TELHandle, SndOut: Component) -> u32; }
    let __r = TELDisposeHSSoundOutput(termHand, SndOut);
    __r as TELErr
}

/// `TELDrop`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELDrop(hTELCA: TELCAHandle, userUserInfo: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELDrop")] fn TELDrop(hTELCA: TELCAHandle, userUserInfo: ConstStr255Param) -> u32; }
    let __r = TELDrop(hTELCA, userUserInfo);
    __r as TELErr
}

/// `TELEnglishToIntl`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELEnglishToIntl(hTEL: TELHandle, inputPtr: Ptr, outputPtr: *mut Ptr, language: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELEnglishToIntl")] fn TELEnglishToIntl(hTEL: TELHandle, inputPtr: Ptr, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = TELEnglishToIntl(hTEL, inputPtr, outputPtr, language);
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELEvent`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELEvent")] pub fn TELEvent(hTEL: TELHandle, theEvent: *const EventRecord);
}

/// `TELForwardClear`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELForwardClear(hTELDN: TELDNHandle, forwardType: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELForwardClear")] fn TELForwardClear(hTELDN: TELDNHandle, forwardType: INTEGER) -> u32; }
    let __r = TELForwardClear(hTELDN, forwardType);
    __r as TELErr
}

/// `TELForwardSet`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELForwardSet(hTELDN: TELDNHandle, forwardDN: ConstStr255Param, forwardName: ConstStr255Param, forwardSubaddress: ConstStr255Param, forwardType: INTEGER, numrings: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELForwardSet")] fn TELForwardSet(hTELDN: TELDNHandle, forwardDN: ConstStr255Param, forwardName: ConstStr255Param, forwardSubaddress: ConstStr255Param, forwardType: INTEGER, numrings: INTEGER) -> u32; }
    let __r = TELForwardSet(hTELDN, forwardDN, forwardName, forwardSubaddress, forwardType, numrings);
    __r as TELErr
}

/// `TELGetCAFlags`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetCAFlags(hTELCA: TELCAHandle, caFeatureFlags: *mut i32, caOtherFeatures: *mut i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetCAFlags")] fn TELGetCAFlags(hTELCA: TELCAHandle, caFeatureFlags: *mut i32, caOtherFeatures: *mut i32) -> u32; }
    let __r = TELGetCAFlags(hTELCA, caFeatureFlags, caOtherFeatures);
    __r as TELErr
}

/// `TELGetCAInfo`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetCAInfo(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetCAInfo")] fn TELGetCAInfo(hTELCA: TELCAHandle) -> u32; }
    let __r = TELGetCAInfo(hTELCA);
    __r as TELErr
}

/// `TELGetCAState`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetCAState(hTELCA: TELCAHandle, state: *mut INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetCAState")] fn TELGetCAState(hTELCA: TELCAHandle, state: *mut INTEGER) -> u32; }
    let __r = TELGetCAState(hTELCA, state);
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELGetConfig`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetConfig")] pub fn TELGetConfig(hTEL: TELHandle) -> Ptr;
}

/// `TELGetDNFlags`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDNFlags(hTELDN: TELDNHandle, dnFeatureFlags: *mut i32, dnForwardFlags: *mut i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDNFlags")] fn TELGetDNFlags(hTELDN: TELDNHandle, dnFeatureFlags: *mut i32, dnForwardFlags: *mut i32) -> u32; }
    let __r = TELGetDNFlags(hTELDN, dnFeatureFlags, dnForwardFlags);
    __r as TELErr
}

/// `TELGetDNInfo`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDNInfo(hTELDN: TELDNHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDNInfo")] fn TELGetDNInfo(hTELDN: TELDNHandle) -> u32; }
    let __r = TELGetDNInfo(hTELDN);
    __r as TELErr
}

/// `TELGetDNProgressDet`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDNProgressDet(hTELDN: TELDNHandle, selector: i32, prgDetOn: *mut Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDNProgressDet")] fn TELGetDNProgressDet(hTELDN: TELDNHandle, selector: i32, prgDetOn: *mut Boolean) -> u32; }
    let __r = TELGetDNProgressDet(hTELDN, selector, prgDetOn);
    __r as TELErr
}

/// `TELGetDNSoundInput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDNSoundInput(hTELDN: TELDNHandle, deviceName: *mut Byte) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDNSoundInput")] fn TELGetDNSoundInput(hTELDN: TELDNHandle, deviceName: *mut Byte) -> u32; }
    let __r = TELGetDNSoundInput(hTELDN, deviceName);
    __r as TELErr
}

/// `TELGetDNSoundOutput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDNSoundOutput(hTELDN: TELDNHandle, SndOut: *mut Component) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDNSoundOutput")] fn TELGetDNSoundOutput(hTELDN: TELDNHandle, SndOut: *mut Component) -> u32; }
    let __r = TELGetDNSoundOutput(hTELDN, SndOut);
    __r as TELErr
}

/// `TELGetDNStatus`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDNStatus(hTELDN: TELDNHandle, inUse: *mut i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDNStatus")] fn TELGetDNStatus(hTELDN: TELDNHandle, inUse: *mut i32) -> u32; }
    let __r = TELGetDNStatus(hTELDN, inUse);
    __r as TELErr
}

/// `TELGetDisplay`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetDisplay(hTEL: TELHandle, index: INTEGER, displayMode: *mut INTEGER, text: *mut StringPtr) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetDisplay")] fn TELGetDisplay(hTEL: TELHandle, index: INTEGER, displayMode: *mut INTEGER, text: *mut StringPtr) -> u32; }
    let __r = TELGetDisplay(hTEL, index, displayMode, text);
    __r as TELErr
}

/// `TELGetHSSoundInput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetHSSoundInput(termHand: TELHandle, deviceName: *mut Byte) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetHSSoundInput")] fn TELGetHSSoundInput(termHand: TELHandle, deviceName: *mut Byte) -> u32; }
    let __r = TELGetHSSoundInput(termHand, deviceName);
    __r as TELErr
}

/// `TELGetHSSoundOutput`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetHSSoundOutput(termHand: TELHandle, SndOut: *mut Component) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetHSSoundOutput")] fn TELGetHSSoundOutput(termHand: TELHandle, SndOut: *mut Component) -> u32; }
    let __r = TELGetHSSoundOutput(termHand, SndOut);
    __r as TELErr
}

/// `TELGetHooksw`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetHooksw(hTEL: TELHandle, hookType: INTEGER, offHook: *mut Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetHooksw")] fn TELGetHooksw(hTEL: TELHandle, hookType: INTEGER, offHook: *mut Boolean) -> u32; }
    let __r = TELGetHooksw(hTEL, hookType, offHook);
    __r as TELErr
}

/// `TELGetIndHSConnect`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetIndHSConnect(termHand: TELHandle, Connect: *mut Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetIndHSConnect")] fn TELGetIndHSConnect(termHand: TELHandle, Connect: *mut Boolean) -> u32; }
    let __r = TELGetIndHSConnect(termHand, Connect);
    __r as TELErr
}

/// `TELGetInfo`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetInfo(hTEL: TELHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetInfo")] fn TELGetInfo(hTEL: TELHandle) -> u32; }
    let __r = TELGetInfo(hTEL);
    __r as TELErr
}

/// `TELGetProcID`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetProcID(name: *mut Byte) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetProcID")] fn TELGetProcID(name: *mut Byte) -> u32; }
    let __r = TELGetProcID(name);
    __r as INTEGER
}

/// `TELGetTELVersion`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetTELVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetTELVersion")] fn TELGetTELVersion() -> u32; }
    let __r = TELGetTELVersion();
    __r as INTEGER
}

/// `TELGetTelNewErr`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetTelNewErr() -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetTelNewErr")] fn TELGetTelNewErr() -> u32; }
    let __r = TELGetTelNewErr();
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELGetToolName`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetToolName")] pub fn TELGetToolName(procID: INTEGER, name: *mut Byte);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELGetVersion`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetVersion")] pub fn TELGetVersion(hTEL: TELHandle) -> Handle;
}

/// `TELGetVolume`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELGetVolume(hTEL: TELHandle, volType: INTEGER, level: *mut INTEGER, volState: *mut INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELGetVolume")] fn TELGetVolume(hTEL: TELHandle, volType: INTEGER, level: *mut INTEGER, volState: *mut INTEGER) -> u32; }
    let __r = TELGetVolume(hTEL, volType, level, volState);
    __r as TELErr
}

/// `TELHSGetDTMF`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELHSGetDTMF(termHand: TELHandle, dtmfOn: *mut Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELHSGetDTMF")] fn TELHSGetDTMF(termHand: TELHandle, dtmfOn: *mut Boolean) -> u32; }
    let __r = TELHSGetDTMF(termHand, dtmfOn);
    __r as TELErr
}

/// `TELHSSetDTMF`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELHSSetDTMF(termHand: TELHandle, dtmfOn: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELHSSetDTMF")] fn TELHSSetDTMF(termHand: TELHandle, dtmfOn: Boolean) -> u32; }
    let __r = TELHSSetDTMF(termHand, dtmfOn);
    __r as TELErr
}

/// `TELHold`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELHold(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELHold")] fn TELHold(hTELCA: TELCAHandle) -> u32; }
    let __r = TELHold(hTELCA);
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELIdle`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELIdle")] pub fn TELIdle(hTEL: TELHandle);
}

/// `TELIntercom`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELIntercom(hTELCA: TELCAHandle, intercomID: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELIntercom")] fn TELIntercom(hTELCA: TELCAHandle, intercomID: INTEGER) -> u32; }
    let __r = TELIntercom(hTELCA, intercomID);
    __r as TELErr
}

/// `TELIntlToEnglish`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELIntlToEnglish(hTEL: TELHandle, inputPtr: Ptr, outputPtr: *mut Ptr, language: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELIntlToEnglish")] fn TELIntlToEnglish(hTEL: TELHandle, inputPtr: Ptr, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = TELIntlToEnglish(hTEL, inputPtr, outputPtr, language);
    __r as TELErr
}

/// `TELMenu`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELMenu(hTEL: TELHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELMenu")] fn TELMenu(hTEL: TELHandle, menuID: INTEGER, item: INTEGER) -> u32; }
    let __r = TELMenu(hTEL, menuID, item);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELNew`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELNew")] pub fn TELNew(procID: INTEGER, flags: TELFlags, refCon: i32, userData: i32) -> TELHandle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELNewWithResult`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELNewWithResult")] pub fn TELNewWithResult(procID: INTEGER, flags: TELFlags, refCon: i32, userData: i32, error: *mut TELErr) -> TELHandle;
}

/// `TELOpenTerm`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELOpenTerm(hTEL: TELHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELOpenTerm")] fn TELOpenTerm(hTEL: TELHandle) -> u32; }
    let __r = TELOpenTerm(hTEL);
    __r as TELErr
}

/// `TELOtherFeatureImplement`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELOtherFeatureImplement(hTEL: TELHandle, theHandle: Handle, featureID: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELOtherFeatureImplement")] fn TELOtherFeatureImplement(hTEL: TELHandle, theHandle: Handle, featureID: INTEGER) -> u32; }
    let __r = TELOtherFeatureImplement(hTEL, theHandle, featureID);
    __r as TELErr
}

/// `TELOtherFeatureList`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELOtherFeatureList(hTEL: TELHandle, fList: *mut FeatureListPtr) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELOtherFeatureList")] fn TELOtherFeatureList(hTEL: TELHandle, fList: *mut FeatureListPtr) -> u32; }
    let __r = TELOtherFeatureList(hTEL, fList);
    __r as TELErr
}

/// `TELOtherFunction`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELOtherFunction(hTEL: TELHandle, paramblock: Ptr, size: i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELOtherFunction")] fn TELOtherFunction(hTEL: TELHandle, paramblock: Ptr, size: i32) -> u32; }
    let __r = TELOtherFunction(hTEL, paramblock, size);
    __r as TELErr
}

/// `TELPaging`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELPaging(hTELCA: TELCAHandle, pageID: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELPaging")] fn TELPaging(hTELCA: TELCAHandle, pageID: INTEGER) -> u32; }
    let __r = TELPaging(hTELCA, pageID);
    __r as TELErr
}

/// `TELParkCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELParkCall(hTELCA: TELCAHandle, parkRetrieveID: *mut StringPtr, parkID: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELParkCall")] fn TELParkCall(hTELCA: TELCAHandle, parkRetrieveID: *mut StringPtr, parkID: ConstStr255Param) -> u32; }
    let __r = TELParkCall(hTELCA, parkRetrieveID, parkID);
    __r as TELErr
}

/// `TELRejectCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELRejectCall(hTELCA: TELCAHandle, reason: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELRejectCall")] fn TELRejectCall(hTELCA: TELCAHandle, reason: INTEGER) -> u32; }
    let __r = TELRejectCall(hTELCA, reason);
    __r as TELErr
}

/// `TELResetTerm`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELResetTerm(hTEL: TELHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELResetTerm")] fn TELResetTerm(hTEL: TELHandle) -> u32; }
    let __r = TELResetTerm(hTEL);
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELResume`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELResume")] pub fn TELResume(hTEL: TELHandle, resume: Boolean);
}

/// `TELRetrieve`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELRetrieve(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELRetrieve")] fn TELRetrieve(hTELCA: TELCAHandle) -> u32; }
    let __r = TELRetrieve(hTELCA);
    __r as TELErr
}

/// `TELRetrieveParkedCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELRetrieveParkedCall(hTELCA: TELCAHandle, parkRetrieveID: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELRetrieveParkedCall")] fn TELRetrieveParkedCall(hTELCA: TELCAHandle, parkRetrieveID: ConstStr255Param) -> u32; }
    let __r = TELRetrieveParkedCall(hTELCA, parkRetrieveID);
    __r as TELErr
}

/// `TELSetConfig`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetConfig(hTEL: TELHandle, thePtr: Ptr) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetConfig")] fn TELSetConfig(hTEL: TELHandle, thePtr: Ptr) -> u32; }
    let __r = TELSetConfig(hTEL, thePtr);
    __r as INTEGER
}

/// `TELSetDNProgressDet`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetDNProgressDet(hTELDN: TELDNHandle, selector: i32, prgDetOn: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetDNProgressDet")] fn TELSetDNProgressDet(hTELDN: TELDNHandle, selector: i32, prgDetOn: Boolean) -> u32; }
    let __r = TELSetDNProgressDet(hTELDN, selector, prgDetOn);
    __r as TELErr
}

/// `TELSetDisplay`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetDisplay(hTEL: TELHandle, index: INTEGER, displayMode: INTEGER, text: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetDisplay")] fn TELSetDisplay(hTEL: TELHandle, index: INTEGER, displayMode: INTEGER, text: ConstStr255Param) -> u32; }
    let __r = TELSetDisplay(hTEL, index, displayMode, text);
    __r as TELErr
}

/// `TELSetHooksw`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetHooksw(hTEL: TELHandle, hookType: INTEGER, offHook: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetHooksw")] fn TELSetHooksw(hTEL: TELHandle, hookType: INTEGER, offHook: Boolean) -> u32; }
    let __r = TELSetHooksw(hTEL, hookType, offHook);
    __r as TELErr
}

/// `TELSetIndHSConnect`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetIndHSConnect(termHand: TELHandle, Connect: Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetIndHSConnect")] fn TELSetIndHSConnect(termHand: TELHandle, Connect: Boolean) -> u32; }
    let __r = TELSetIndHSConnect(termHand, Connect);
    __r as TELErr
}

/// `TELSetVolume`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetVolume(hTEL: TELHandle, volType: INTEGER, level: *mut INTEGER, volState: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetVolume")] fn TELSetVolume(hTEL: TELHandle, volType: INTEGER, level: *mut INTEGER, volState: INTEGER) -> u32; }
    let __r = TELSetVolume(hTEL, volType, level, volState);
    __r as TELErr
}

/// `TELSetupCall`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetupCall(hTELDN: TELDNHandle, hTELCA: *mut TELCAHandle, destDN: ConstStr255Param, destName: ConstStr255Param, destSubaddress: ConstStr255Param, userUserInfo: ConstStr255Param, bearerType: INTEGER, rate: INTEGER) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupCall")] fn TELSetupCall(hTELDN: TELDNHandle, hTELCA: *mut TELCAHandle, destDN: ConstStr255Param, destName: ConstStr255Param, destSubaddress: ConstStr255Param, userUserInfo: ConstStr255Param, bearerType: INTEGER, rate: INTEGER) -> u32; }
    let __r = TELSetupCall(hTELDN, hTELCA, destDN, destName, destSubaddress, userUserInfo, bearerType, rate);
    __r as TELErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELSetupCleanup`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupCleanup")] pub fn TELSetupCleanup(procID: INTEGER, theConfig: Ptr, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32);
}

/// `TELSetupFilter`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELSetupFilter(procID: INTEGER, theConfig: Ptr, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupFilter")] fn TELSetupFilter(procID: INTEGER, theConfig: Ptr, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> u32; }
    let __r = TELSetupFilter(procID, theConfig, count, theDialog, theEvent, theItem, magicCookie);
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELSetupItem`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupItem")] pub fn TELSetupItem(procID: INTEGER, theConfig: Ptr, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELSetupPostflight`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupPostflight")] pub fn TELSetupPostflight(procID: INTEGER);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELSetupPreflight`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupPreflight")] pub fn TELSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELSetupSetup`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupSetup")] pub fn TELSetupSetup(procID: INTEGER, theConfig: Ptr, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TELSetupXCleanup`, from the SDK's `Telephones`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELSetupXCleanup")] pub fn TELSetupXCleanup(procID: INTEGER, theConfig: Ptr, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32);
}

/// `TELTermEventsSupp`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELTermEventsSupp(hTEL: TELHandle, eventMask: *mut i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELTermEventsSupp")] fn TELTermEventsSupp(hTEL: TELHandle, eventMask: *mut i32) -> u32; }
    let __r = TELTermEventsSupp(hTEL, eventMask);
    __r as TELErr
}

/// `TELTermMsgHand`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELTermMsgHand(hTEL: TELHandle, eventMask: i32, msgProc: TelephoneTermMsgUPP, globals: i32) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELTermMsgHand")] fn TELTermMsgHand(hTEL: TELHandle, eventMask: i32, msgProc: TelephoneTermMsgUPP, globals: i32) -> u32; }
    let __r = TELTermMsgHand(hTEL, eventMask, msgProc, globals);
    __r as TELErr
}

/// `TELToolFunctions`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELToolFunctions(hTEL: TELHandle, msgcode: INTEGER, supportsIt: *mut Boolean) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELToolFunctions")] fn TELToolFunctions(hTEL: TELHandle, msgcode: INTEGER, supportsIt: *mut Boolean) -> u32; }
    let __r = TELToolFunctions(hTEL, msgcode, supportsIt);
    __r as TELErr
}

/// `TELTransferBlind`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELTransferBlind(hTELCA: TELCAHandle, rmtDN: ConstStr255Param, rmtName: ConstStr255Param, rmtSubaddress: ConstStr255Param) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELTransferBlind")] fn TELTransferBlind(hTELCA: TELCAHandle, rmtDN: ConstStr255Param, rmtName: ConstStr255Param, rmtSubaddress: ConstStr255Param) -> u32; }
    let __r = TELTransferBlind(hTELCA, rmtDN, rmtName, rmtSubaddress);
    __r as TELErr
}

/// `TELTransferEstablish`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELTransferEstablish(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELTransferEstablish")] fn TELTransferEstablish(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle) -> u32; }
    let __r = TELTransferEstablish(hTELCA1, hTELCA2);
    __r as TELErr
}

/// `TELTransferPrep`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELTransferPrep(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELTransferPrep")] fn TELTransferPrep(hTELCA1: TELCAHandle, hTELCA2: TELCAHandle) -> u32; }
    let __r = TELTransferPrep(hTELCA1, hTELCA2);
    __r as TELErr
}

/// `TELValidate`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELValidate(hTEL: TELHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELValidate")] fn TELValidate(hTEL: TELHandle) -> u32; }
    let __r = TELValidate(hTEL);
    __r as Boolean
}

/// `TELVoiceMailAccess`, from the SDK's `Telephones`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TELVoiceMailAccess(hTELCA: TELCAHandle) -> TELErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TELVoiceMailAccess")] fn TELVoiceMailAccess(hTELCA: TELCAHandle) -> u32; }
    let __r = TELVoiceMailAccess(hTELCA);
    __r as TELErr
}

/// `InitTM`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn InitTM() -> TMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitTM")] fn InitTM() -> u32; }
    let __r = InitTM();
    __r as TMErr
}
/// `InitTM`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitTM() -> TMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0301 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as TMErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetRefCon`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetRefCon")] pub fn TMGetRefCon(hTerm: TermHandle) -> i32;
}
/// `TMGetRefCon`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetRefCon(hTerm: TermHandle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0322, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetRefCon`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetRefCon")] pub fn TMSetRefCon(hTerm: TermHandle, refCon: i32);
}
/// `TMSetRefCon`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetRefCon(hTerm: TermHandle, refCon: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0321, a1: refCon as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetUserData`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetUserData")] pub fn TMGetUserData(hTerm: TermHandle) -> i32;
}
/// `TMGetUserData`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetUserData(hTerm: TermHandle) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0324, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetUserData`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetUserData")] pub fn TMSetUserData(hTerm: TermHandle, userData: i32);
}
/// `TMSetUserData`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetUserData(hTerm: TermHandle, userData: i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0323, a1: userData as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetToolName`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetToolName")] pub fn TMGetToolName(id: INTEGER, name: *mut Byte);
}
/// `TMGetToolName`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetToolName(id: INTEGER, name: *mut Byte) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0320, a1: name as usize as u32, a0: id as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `TMGetProcID`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMGetProcID(name: ConstStr255Param) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetProcID")] fn TMGetProcID(name: ConstStr255Param) -> u32; }
    let __r = TMGetProcID(name);
    __r as INTEGER
}
/// `TMGetProcID`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetProcID(name: ConstStr255Param) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x031F, a0: name as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMNew`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMNew")] pub fn TMNew(termRect: *const Rect, viewRect: *const Rect, flags: TMFlags, procID: INTEGER, owner: WindowPtr, sendProc: TerminalSendProcUPP, cacheProc: TerminalCacheProcUPP, breakProc: TerminalBreakProcUPP, clikLoop: TerminalClikLoopUPP, environsProc: TerminalEnvironsProcUPP, refCon: i32, userData: i32) -> TermHandle;
}
/// `TMNew`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMNew(termRect: *const Rect, viewRect: *const Rect, flags: TMFlags, procID: INTEGER, owner: WindowPtr, sendProc: TerminalSendProcUPP, cacheProc: TerminalCacheProcUPP, breakProc: TerminalBreakProcUPP, clikLoop: TerminalClikLoopUPP, environsProc: TerminalEnvironsProcUPP, refCon: i32, userData: i32) -> TermHandle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a11: u32, a10: u32, a9: u32, a8: u32, a7: u32, a6: u32, a5: u32, a4: u32, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0302, a11: userData as u32, a10: refCon as u32, a9: environsProc as usize as u32, a8: clikLoop as usize as u32, a7: breakProc as usize as u32, a6: cacheProc as usize as u32, a5: sendProc as usize as u32, a4: owner as usize as u32, a3: procID as u16, a2: flags as u32, a1: viewRect as usize as u32, a0: termRect as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TermHandle
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMDispose`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMDispose")] pub fn TMDispose(hTerm: TermHandle);
}
/// `TMDispose`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMDispose(hTerm: TermHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0303, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMKey`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMKey")] pub fn TMKey(hTerm: TermHandle, theEvent: *const EventRecord);
}
/// `TMKey`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMKey(hTerm: TermHandle, theEvent: *const EventRecord) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0304, a1: theEvent as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMUpdate`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMUpdate")] pub fn TMUpdate(hTerm: TermHandle, visRgn: RgnHandle);
}
/// `TMUpdate`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMUpdate(hTerm: TermHandle, visRgn: RgnHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0305, a1: visRgn as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMPaint`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMPaint")] pub fn TMPaint(hTerm: TermHandle, theTermData: *const TermDataBlock, theRect: *const Rect);
}
/// `TMPaint`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMPaint(hTerm: TermHandle, theTermData: *const TermDataBlock, theRect: *const Rect) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0306, a2: theRect as usize as u32, a1: theTermData as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMActivate`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMActivate")] pub fn TMActivate(hTerm: TermHandle, activate: Boolean);
}
/// `TMActivate`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMActivate(hTerm: TermHandle, activate: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x0307, a1: activate as u8, p1: 0, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMResume`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMResume")] pub fn TMResume(hTerm: TermHandle, resume: Boolean);
}
/// `TMResume`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMResume(hTerm: TermHandle, resume: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u8, p1: u8, a0: u32 }
    let mut __pb = __Pb { sel: 0x0308, a1: resume as u8, p1: 0, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMClick`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMClick")] pub fn TMClick(hTerm: TermHandle, theEvent: *const EventRecord);
}
/// `TMClick`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMClick(hTerm: TermHandle, theEvent: *const EventRecord) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0309, a1: theEvent as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMIdle`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMIdle")] pub fn TMIdle(hTerm: TermHandle);
}
/// `TMIdle`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMIdle(hTerm: TermHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0313, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMStream`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMStream")] pub fn TMStream(hTerm: TermHandle, theBuffer: *mut c_void, theLength: i32, flags: CMFlags) -> i32;
}
/// `TMStream`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMStream(hTerm: TermHandle, theBuffer: *mut c_void, theLength: i32, flags: CMFlags) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x030A, a3: flags as u16, a2: theLength as u32, a1: theBuffer as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

/// `TMMenu`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMMenu(hTerm: TermHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMMenu")] fn TMMenu(hTerm: TermHandle, menuID: INTEGER, item: INTEGER) -> u32; }
    let __r = TMMenu(hTerm, menuID, item);
    __r as Boolean
}
/// `TMMenu`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMMenu(hTerm: TermHandle, menuID: INTEGER, item: INTEGER) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x030B, a2: item as u16, a1: menuID as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMReset`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMReset")] pub fn TMReset(hTerm: TermHandle);
}
/// `TMReset`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMReset(hTerm: TermHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x030C, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMClear`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMClear")] pub fn TMClear(hTerm: TermHandle);
}
/// `TMClear`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMClear(hTerm: TermHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x030D, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMResize`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMResize")] pub fn TMResize(hTerm: TermHandle, newViewRect: *const Rect);
}
/// `TMResize`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMResize(hTerm: TermHandle, newViewRect: *const Rect) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x030E, a1: newViewRect as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetSelect`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetSelect")] pub fn TMGetSelect(hTerm: TermHandle, theData: Handle, theType: *mut ResType) -> i32;
}
/// `TMGetSelect`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetSelect(hTerm: TermHandle, theData: Handle, theType: *mut ResType) -> i32 {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x030F, a2: theType as usize as u32, a1: theData as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetLine`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetLine")] pub fn TMGetLine(hTerm: TermHandle, lineNo: INTEGER, theTermData: *mut TermDataBlock);
}
/// `TMGetLine`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetLine(hTerm: TermHandle, lineNo: INTEGER, theTermData: *mut TermDataBlock) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0310, a2: theTermData as usize as u32, a1: lineNo as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetSelection`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetSelection")] pub fn TMSetSelection(hTerm: TermHandle, theSelection: *const TMSelection, selType: TMSelTypes);
}
/// `TMSetSelection`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetSelection(hTerm: TermHandle, theSelection: *const TMSelection, selType: TMSelTypes) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0311, a2: selType as u16, a1: theSelection as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMScroll`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMScroll")] pub fn TMScroll(hTerm: TermHandle, dh: INTEGER, dv: INTEGER);
}
/// `TMScroll`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMScroll(hTerm: TermHandle, dh: INTEGER, dv: INTEGER) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0312, a2: dv as u16, a1: dh as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `TMValidate`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMValidate(hTerm: TermHandle) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMValidate")] fn TMValidate(hTerm: TermHandle) -> u32; }
    let __r = TMValidate(hTerm);
    __r as Boolean
}
/// `TMValidate`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMValidate(hTerm: TermHandle) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0314, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMDefault`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMDefault")] pub fn TMDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean);
}
/// `TMDefault`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMDefault(theConfig: *mut Ptr, procID: INTEGER, allocate: Boolean) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u8, p2: u8, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0315, a2: allocate as u8, p2: 0, a1: procID as u16, a0: theConfig as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetupPreflight`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetupPreflight")] pub fn TMSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle;
}
/// `TMSetupPreflight`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetupPreflight(procID: INTEGER, magicCookie: *mut i32) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0316, a1: magicCookie as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `TMSetupFilter`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetupFilter")] fn TMSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> u32; }
    let __r = TMSetupFilter(procID, theConfig, count, theDialog, theEvent, theItem, magicCookie);
    __r as Boolean
}
/// `TMSetupFilter`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetupFilter(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theEvent: *mut EventRecord, theItem: *mut INTEGER, magicCookie: *mut i32) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a6: u32, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0318, a6: magicCookie as usize as u32, a5: theItem as usize as u32, a4: theEvent as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetupSetup`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetupSetup")] pub fn TMSetupSetup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32);
}
/// `TMSetupSetup`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetupSetup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0317, a4: magicCookie as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetupItem`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetupItem")] pub fn TMSetupItem(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32);
}
/// `TMSetupItem`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetupItem(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, theItem: *mut INTEGER, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a5: u32, a4: u32, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0319, a5: magicCookie as usize as u32, a4: theItem as usize as u32, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetupXCleanup`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetupXCleanup")] pub fn TMSetupXCleanup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32);
}
/// `TMSetupXCleanup`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetupXCleanup(procID: INTEGER, theConfig: *const c_void, count: INTEGER, theDialog: DialogPtr, OKed: Boolean, magicCookie: *mut i32) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a5: u32, a4: u8, p4: u8, a3: u32, a2: u16, a1: u32, a0: u16 }
    let mut __pb = __Pb { sel: 0x0334, a5: magicCookie as usize as u32, a4: OKed as u8, p4: 0, a3: theDialog as usize as u32, a2: count as u16, a1: theConfig as usize as u32, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMSetupPostflight`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetupPostflight")] pub fn TMSetupPostflight(procID: INTEGER);
}
/// `TMSetupPostflight`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetupPostflight(procID: INTEGER) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u16 }
    let mut __pb = __Pb { sel: 0x0331, a0: procID as u16 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetConfig`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetConfig")] pub fn TMGetConfig(hTerm: TermHandle) -> Ptr;
}
/// `TMGetConfig`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetConfig(hTerm: TermHandle) -> Ptr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x031B, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Ptr
}

/// `TMSetConfig`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMSetConfig(hTerm: TermHandle, thePtr: *const c_void) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMSetConfig")] fn TMSetConfig(hTerm: TermHandle, thePtr: *const c_void) -> u32; }
    let __r = TMSetConfig(hTerm, thePtr);
    __r as INTEGER
}
/// `TMSetConfig`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMSetConfig(hTerm: TermHandle, thePtr: *const c_void) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x031C, a1: thePtr as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `TMIntlToEnglish`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMIntlToEnglish(hTerm: TermHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMIntlToEnglish")] fn TMIntlToEnglish(hTerm: TermHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = TMIntlToEnglish(hTerm, inputPtr, outputPtr, language);
    __r as OSErr
}
/// `TMIntlToEnglish`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMIntlToEnglish(hTerm: TermHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x031D, a3: language as u16, a2: outputPtr as usize as u32, a1: inputPtr as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

/// `TMEnglishToIntl`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMEnglishToIntl(hTerm: TermHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMEnglishToIntl")] fn TMEnglishToIntl(hTerm: TermHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> u32; }
    let __r = TMEnglishToIntl(hTerm, inputPtr, outputPtr, language);
    __r as OSErr
}
/// `TMEnglishToIntl`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMEnglishToIntl(hTerm: TermHandle, inputPtr: *const c_void, outputPtr: *mut Ptr, language: INTEGER) -> OSErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x031E, a3: language as u16, a2: outputPtr as usize as u32, a1: inputPtr as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMGetVersion`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetVersion")] pub fn TMGetVersion(hTerm: TermHandle) -> Handle;
}
/// `TMGetVersion`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetVersion(hTerm: TermHandle) -> Handle {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0325, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `TMGetTMVersion`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMGetTMVersion() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetTMVersion")] fn TMGetTMVersion() -> u32; }
    let __r = TMGetTMVersion();
    __r as INTEGER
}
/// `TMGetTMVersion`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetTMVersion() -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16 }
    let mut __pb = __Pb { sel: 0x0326 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

/// `TMAddSearch`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMAddSearch(hTerm: TermHandle, theString: ConstStr255Param, where_: *const Rect, searchType: TMSearchTypes, callBack: TerminalSearchCallBackUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMAddSearch")] fn TMAddSearch(hTerm: TermHandle, theString: ConstStr255Param, where_: *const Rect, searchType: TMSearchTypes, callBack: TerminalSearchCallBackUPP) -> u32; }
    let __r = TMAddSearch(hTerm, theString, where_, searchType, callBack);
    __r as INTEGER
}
/// `TMAddSearch`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMAddSearch(hTerm: TermHandle, theString: ConstStr255Param, where_: *const Rect, searchType: TMSearchTypes, callBack: TerminalSearchCallBackUPP) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a4: u32, a3: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x0327, a4: callBack as usize as u32, a3: searchType as u16, a2: where_ as usize as u32, a1: theString as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMRemoveSearch`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMRemoveSearch")] pub fn TMRemoveSearch(hTerm: TermHandle, refnum: INTEGER);
}
/// `TMRemoveSearch`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMRemoveSearch(hTerm: TermHandle, refnum: INTEGER) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0328, a1: refnum as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMClearSearch`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMClearSearch")] pub fn TMClearSearch(hTerm: TermHandle);
}
/// `TMClearSearch`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMClearSearch(hTerm: TermHandle) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x0329, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `TMGetCursor`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMGetCursor(hTerm: TermHandle, cursType: TMCursorTypes) -> Point {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetCursor")] fn TMGetCursor(__r: *mut Point, hTerm: TermHandle, cursType: TMCursorTypes); }
    let mut __r = ::core::mem::MaybeUninit::<Point>::uninit();
    TMGetCursor(__r.as_mut_ptr(), hTerm, cursType);
    __r.assume_init()
}
/// `TMGetCursor`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetCursor(hTerm: TermHandle, cursType: TMCursorTypes) -> Point {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x032A, a1: cursType as u16, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as Point
}

/// `TMGetTermEnvirons`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMGetTermEnvirons(hTerm: TermHandle, theEnvirons: *mut TermEnvironRec) -> TMErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMGetTermEnvirons")] fn TMGetTermEnvirons(hTerm: TermHandle, theEnvirons: *mut TermEnvironRec) -> u32; }
    let __r = TMGetTermEnvirons(hTerm, theEnvirons);
    __r as TMErr
}
/// `TMGetTermEnvirons`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMGetTermEnvirons(hTerm: TermHandle, theEnvirons: *mut TermEnvironRec) -> TMErr {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x032B, a1: theEnvirons as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as TMErr
}

/// `TMChoose`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMChoose(hTerm: *mut TermHandle, where_: Point, idle: TerminalChooseIdleUPP) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMChoose")] fn TMChoose(hTerm: *mut TermHandle, where_: Point, idle: TerminalChooseIdleUPP) -> u32; }
    let __r = TMChoose(hTerm, where_, idle);
    __r as INTEGER
}
/// `TMChoose`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMChoose(hTerm: *mut TermHandle, where_: Point, idle: TerminalChooseIdleUPP) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a2: u32, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x032C, a2: idle as usize as u32, a1: where_ as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `TMEvent`, from the SDK's `Terminals`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMEvent")] pub fn TMEvent(hTerm: TermHandle, theEvent: *const EventRecord);
}
/// `TMEvent`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMEvent(hTerm: TermHandle, theEvent: *const EventRecord) {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x032D, a1: theEvent as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    let _ = __r;
}

/// `TMDoTermKey`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMDoTermKey(hTerm: TermHandle, theKey: ConstStr255Param) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMDoTermKey")] fn TMDoTermKey(hTerm: TermHandle, theKey: ConstStr255Param) -> u32; }
    let __r = TMDoTermKey(hTerm, theKey);
    __r as Boolean
}
/// `TMDoTermKey`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMDoTermKey(hTerm: TermHandle, theKey: ConstStr255Param) -> Boolean {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a1: u32, a0: u32 }
    let mut __pb = __Pb { sel: 0x032E, a1: theKey as usize as u32, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u8) as Boolean
}

/// `TMCountTermKeys`, from the SDK's `Terminals`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn TMCountTermKeys(hTerm: TermHandle) -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_TMCountTermKeys")] fn TMCountTermKeys(hTerm: TermHandle) -> u32; }
    let __r = TMCountTermKeys(hTerm);
    __r as INTEGER
}
/// `TMCountTermKeys`, from the SDK's `Terminals`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn TMCountTermKeys(hTerm: TermHandle) -> INTEGER {
    #[repr(C, packed)]
    struct __Pb { sel: u16, a0: u32 }
    let mut __pb = __Pb { sel: 0x032F, a0: hTerm as usize as u32 };
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA08B",
        inout("a0") &mut __pb as *mut __Pb => _,
        lateout("d0") __r,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    (__r as u16) as INTEGER
}
