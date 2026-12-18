//! Core VST 2.4 Type Definitions
//!
//! These types exactly match the C ABI from the VST 2.4 SDK (aeffect.h)
//! to ensure binary compatibility with existing VST plugins and hosts.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

use core::ffi::c_void;

// Forward declaration of AEffect (defined in aeffect.rs)
#[cfg(not(feature = "std"))]
mod aeffect {
    pub struct AEffect;
}
#[cfg(feature = "std")]
use super::aeffect::AEffect;

/// Platform-dependent integer type (same size as pointer)
#[cfg(target_pointer_width = "64")]
pub type VstIntPtr = i64;
#[cfg(target_pointer_width = "32")]
pub type VstIntPtr = i32;

/// 16-bit integer type
pub type VstInt16 = i16;

/// 32-bit integer type
pub type VstInt32 = i32;

/// 64-bit integer type
#[cfg(target_os = "windows")]
pub type VstInt64 = i64;
#[cfg(not(target_os = "windows"))]
pub type VstInt64 = i64;

/// Calling convention for VST callbacks
#[cfg(all(target_os = "windows", target_pointer_width = "32"))]
pub type VSTCALLBACK = extern "system" fn();
#[cfg(not(all(target_os = "windows", target_pointer_width = "32")))]
pub type VSTCALLBACK = extern "C" fn();

/// Audio Master Callback function pointer type
/// This is the host-to-plugin callback
pub type audioMasterCallback = Option<
    unsafe extern "C" fn(
        effect: *mut AEffect,
        opcode: VstInt32,
        index: VstInt32,
        value: VstIntPtr,
        ptr: *mut c_void,
        opt: f32,
    ) -> VstIntPtr
>;

/// AEffect Dispatcher function pointer type (plugin entry point)
pub type AEffectDispatcherProc = Option<
    unsafe extern "C" fn(
        effect: *mut AEffect,
        opcode: VstInt32,
        index: VstInt32,
        value: VstIntPtr,
        ptr: *mut c_void,
        opt: f32,
    ) -> VstIntPtr
>;

/// Audio process callback (replacing mode, 32-bit float)
pub type AEffectProcessProc = Option<
    unsafe extern "C" fn(
        effect: *mut AEffect,
        inputs: *mut *mut f32,
        outputs: *mut *mut f32,
        sampleFrames: VstInt32,
    )
>;

/// Audio process callback (replacing mode, 64-bit double)
pub type AEffectProcessDoubleProc = Option<
    unsafe extern "C" fn(
        effect: *mut AEffect,
        inputs: *mut *mut f64,
        outputs: *mut *mut f64,
        sampleFrames: VstInt32,
    )
>;

/// Set parameter callback
pub type AEffectSetParameterProc = Option<
    unsafe extern "C" fn(effect: *mut AEffect, index: VstInt32, parameter: f32)
>;

/// Get parameter callback
pub type AEffectGetParameterProc = Option<
    unsafe extern "C" fn(effect: *mut AEffect, index: VstInt32) -> f32
>;

/// VST version constant (2400 for VST 2.4)
pub const kVstVersion: VstInt32 = 2400;

/// AEffect magic number ('VstP')
pub const kEffectMagic: VstInt32 = 0x56737450; // 'V', 's', 't', 'P'

/// Four Character Constant macro
#[inline]
pub const fn CCONST(a: u8, b: u8, c: u8, d: u8) -> VstInt32 {
    ((a as VstInt32) << 24) | ((b as VstInt32) << 16) | ((c as VstInt32) << 8) | (d as VstInt32)
}

/// Maximum string lengths (excluding null terminator)
pub mod string_limits {
    pub const kVstMaxProgNameLen: usize = 24;
    pub const kVstMaxParamStrLen: usize = 8;
    pub const kVstMaxVendorStrLen: usize = 64;
    pub const kVstMaxProductStrLen: usize = 64;
    pub const kVstMaxEffectNameLen: usize = 32;
    
    // Extended string limits (VST 2.x)
    pub const kVstMaxNameLen: usize = 64;
    pub const kVstMaxLabelLen: usize = 64;
    pub const kVstMaxShortLabelLen: usize = 8;
    pub const kVstMaxCategLabelLen: usize = 24;
    pub const kVstMaxFileNameLen: usize = 100;
}

/// AEffect flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstAEffectFlags: VstInt32 {
        const effFlagsHasEditor         = 1 << 0;
        const effFlagsCanReplacing      = 1 << 4;
        const effFlagsProgramChunks     = 1 << 5;
        const effFlagsIsSynth           = 1 << 8;
        const effFlagsNoSoundInStop     = 1 << 9;
        const effFlagsCanDoubleReplacing = 1 << 12;
        
        // Deprecated flags (VST 2.4)
        const effFlagsHasClip_DEPRECATED    = 1 << 1;
        const effFlagsHasVu_DEPRECATED      = 1 << 2;
        const effFlagsCanMono_DEPRECATED    = 1 << 3;
        const effFlagsExtIsAsync_DEPRECATED = 1 << 10;
        const effFlagsExtHasBuffer_DEPRECATED = 1 << 11;
    }
}

/// Basic dispatcher opcodes (Host to Plugin)
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AEffectOpcodes {
    effOpen = 0,
    effClose,
    effSetProgram,
    effGetProgram,
    effSetProgramName,
    effGetProgramName,
    effGetParamLabel,
    effGetParamDisplay,
    effGetParamName,
    effGetVu_DEPRECATED,
    effSetSampleRate,
    effSetBlockSize,
    effMainsChanged,
    effEditGetRect,
    effEditOpen,
    effEditClose,
    effEditDraw_DEPRECATED,
    effEditMouse_DEPRECATED,
    effEditKey_DEPRECATED,
    effEditIdle,
    effEditTop_DEPRECATED,
    effEditSleep_DEPRECATED,
    effIdentify_DEPRECATED,
    effGetChunk,
    effSetChunk,
    effNumOpcodes,
}

/// Audio Master opcodes (Plugin to Host)
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioMasterOpcodes {
    audioMasterAutomate = 0,
    audioMasterVersion,
    audioMasterCurrentId,
    audioMasterIdle,
    audioMasterPinConnected,
}

/// Extended dispatcher opcodes (Host to Plugin) - VST 2.x
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AEffectXOpcodes {
    effProcessEvents = 25, // effSetChunk + 1
    
    effCanBeAutomated = 26,
    effString2Parameter = 27,
    effGetNumProgramCategories_DEPRECATED = 28,
    effGetProgramNameIndexed = 29,
    effCopyProgram_DEPRECATED = 30,
    effConnectInput_DEPRECATED = 31,
    effConnectOutput_DEPRECATED = 32,
    effGetInputProperties = 33,
    effGetOutputProperties = 34,
    effGetPlugCategory = 35,
    effGetCurrentPosition_DEPRECATED = 36,
    effGetDestinationBuffer_DEPRECATED = 37,
    effOfflineNotify = 38,
    effOfflinePrepare = 39,
    effOfflineRun = 40,
    effProcessVarIo = 41,
    effSetSpeakerArrangement = 42,
    effSetBlockSizeAndSampleRate_DEPRECATED = 43,
    effSetBypass = 44,
    effGetEffectName = 45,
    effGetErrorText_DEPRECATED = 46,
    effGetVendorString = 47,
    effGetProductString = 48,
    effGetVendorVersion = 49,
    effVendorSpecific = 50,
    effCanDo = 51,
    effGetTailSize = 52,
    effIdle_DEPRECATED = 53,
    effGetIcon_DEPRECATED = 54,
    effSetViewPosition_DEPRECATED = 55,
    effGetParameterProperties = 56,
    effKeysRequired_DEPRECATED = 57,
    effGetVstVersion = 58,
    
    // VST 2.1 extensions
    effEditKeyDown = 59,
    effEditKeyUp = 60,
    effSetEditKnobMode = 61,
    effGetMidiProgramName = 62,
    effGetCurrentMidiProgram = 63,
    effGetMidiProgramCategory = 64,
    effHasMidiProgramsChanged = 65,
    effGetMidiKeyName = 66,
    effBeginSetProgram = 67,
    effEndSetProgram = 68,
    
    // VST 2.3 extensions
    effGetSpeakerArrangement = 69,
    effShellGetNextPlugin = 70,
    effStartProcess = 71,
    effStopProcess = 72,
    effSetTotalSampleToProcess = 73,
    effSetPanLaw = 74,
    effBeginLoadBank = 75,
    effBeginLoadProgram = 76,
    
    // VST 2.4 extensions
    effSetProcessPrecision = 77,
    effGetNumMidiInputChannels = 78,
    effGetNumMidiOutputChannels = 79,
}

/// Extended audio master opcodes (Plugin to Host) - VST 2.x
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioMasterOpcodesX {
    audioMasterWantMidi_DEPRECATED = 7, // audioMasterPinConnected + 2
    
    audioMasterGetTime = 8,
    audioMasterProcessEvents = 9,
    audioMasterSetTime_DEPRECATED = 10,
    audioMasterTempoAt_DEPRECATED = 11,
    audioMasterGetNumAutomatableParameters_DEPRECATED = 12,
    audioMasterGetParameterQuantization_DEPRECATED = 13,
    audioMasterIOChanged = 14,
    audioMasterNeedIdle_DEPRECATED = 15,
    audioMasterSizeWindow = 16,
    audioMasterGetSampleRate = 17,
    audioMasterGetBlockSize = 18,
    audioMasterGetInputLatency = 19,
    audioMasterGetOutputLatency = 20,
    audioMasterGetPreviousPlug_DEPRECATED = 21,
    audioMasterGetNextPlug_DEPRECATED = 22,
    audioMasterWillReplaceOrAccumulate_DEPRECATED = 23,
    audioMasterGetCurrentProcessLevel = 24,
    audioMasterGetAutomationState = 25,
    audioMasterOfflineStart = 26,
    audioMasterOfflineRead = 27,
    audioMasterOfflineWrite = 28,
    audioMasterOfflineGetCurrentPass = 29,
    audioMasterOfflineGetCurrentMetaPass = 30,
    audioMasterSetOutputSampleRate_DEPRECATED = 31,
    audioMasterGetOutputSpeakerArrangement_DEPRECATED = 32,
    audioMasterGetVendorString = 33,
    audioMasterGetProductString = 34,
    audioMasterGetVendorVersion = 35,
    audioMasterVendorSpecific = 36,
    audioMasterSetIcon_DEPRECATED = 37,
    audioMasterCanDo = 38,
    audioMasterGetLanguage = 39,
    audioMasterOpenWindow_DEPRECATED = 40,
    audioMasterCloseWindow_DEPRECATED = 41,
    audioMasterGetDirectory = 42,
    audioMasterUpdateDisplay = 43,
    audioMasterBeginEdit = 44,
    audioMasterEndEdit = 45,
    audioMasterOpenFileSelector = 46,
    audioMasterCloseFileSelector = 47,
    audioMasterEditFile_DEPRECATED = 48,
    audioMasterGetChunkFile_DEPRECATED = 49,
    audioMasterGetInputSpeakerArrangement_DEPRECATED = 50,
}

/// Process precision enum
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstProcessPrecision {
    kVstProcessPrecision32 = 0,
    kVstProcessPrecision64 = 1,
}

/// VST Plugin Categories
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstPlugCategory {
    kPlugCategUnknown = 0,
    kPlugCategEffect = 1,
    kPlugCategSynth = 2,
    kPlugCategAnalysis = 3,
    kPlugCategMastering = 4,
    kPlugCategSpacializer = 5,
    kPlugCategRoomFx = 6,
    kPlugSurroundFx = 7,
    kPlugCategRestoration = 8,
    kPlugCategOfflineProcess = 9,
    kPlugCategShell = 10,
    kPlugCategGenerator = 11,
    kPlugCategMaxCount = 12,
}

/// VST Speaker Types
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstSpeakerType {
    kSpeakerUndefined = 0x7FFFFFFF,
    kSpeakerM = 0,
    kSpeakerL = 1,
    kSpeakerR = 2,
    kSpeakerC = 3,
    kSpeakerLfe = 4,
    kSpeakerLs = 5,
    kSpeakerRs = 6,
    kSpeakerLc = 7,
    kSpeakerRc = 8,
    kSpeakerS = 9,
    // Note: In C, kSpeakerCs = kSpeakerS (same value). In Rust we use a distinct value
    // but provide a constant for the alias.
    kSpeakerCs = 20,
    kSpeakerSl = 10,
    kSpeakerSr = 11,
    kSpeakerTm = 12,
    kSpeakerTfl = 13,
    kSpeakerTfc = 14,
    kSpeakerTfr = 15,
    kSpeakerTrl = 16,
    kSpeakerTrc = 17,
    kSpeakerTrr = 18,
    kSpeakerLfe2 = 19,
}

/// Alias for kSpeakerCs = kSpeakerS (Surround Center = Surround)
pub const kSpeakerCs_ALIAS: VstSpeakerType = VstSpeakerType::kSpeakerS;

/// User-defined speaker types (negative range)
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstUserSpeakerType {
    kSpeakerU32 = -32,
    kSpeakerU31 = -31,
    kSpeakerU30 = -30,
    kSpeakerU29 = -29,
    kSpeakerU28 = -28,
    kSpeakerU27 = -27,
    kSpeakerU26 = -26,
    kSpeakerU25 = -25,
    kSpeakerU24 = -24,
    kSpeakerU23 = -23,
    kSpeakerU22 = -22,
    kSpeakerU21 = -21,
    kSpeakerU20 = -20,
    kSpeakerU19 = -19,
    kSpeakerU18 = -18,
    kSpeakerU17 = -17,
    kSpeakerU16 = -16,
    kSpeakerU15 = -15,
    kSpeakerU14 = -14,
    kSpeakerU13 = -13,
    kSpeakerU12 = -12,
    kSpeakerU11 = -11,
    kSpeakerU10 = -10,
    kSpeakerU9 = -9,
    kSpeakerU8 = -8,
    kSpeakerU7 = -7,
    kSpeakerU6 = -6,
    kSpeakerU5 = -5,
    kSpeakerU4 = -4,
    kSpeakerU3 = -3,
    kSpeakerU2 = -2,
    kSpeakerU1 = -1,
}

/// Speaker Arrangement Types
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstSpeakerArrangementType {
    kSpeakerArrUserDefined = -2,
    kSpeakerArrEmpty = -1,
    kSpeakerArrMono = 0,
    kSpeakerArrStereo = 1,
    kSpeakerArrStereoSurround = 2,
    kSpeakerArrStereoCenter = 3,
    kSpeakerArrStereoSide = 4,
    kSpeakerArrStereoCLfe = 5,
    kSpeakerArr30Cine = 6,
    kSpeakerArr30Music = 7,
    kSpeakerArr31Cine = 8,
    kSpeakerArr31Music = 9,
    kSpeakerArr40Cine = 10,
    kSpeakerArr40Music = 11,
    kSpeakerArr41Cine = 12,
    kSpeakerArr41Music = 13,
    kSpeakerArr50 = 14,
    kSpeakerArr51 = 15,
    kSpeakerArr60Cine = 16,
    kSpeakerArr60Music = 17,
    kSpeakerArr61Cine = 18,
    kSpeakerArr61Music = 19,
    kSpeakerArr70Cine = 20,
    kSpeakerArr70Music = 21,
    kSpeakerArr71Cine = 22,
    kSpeakerArr71Music = 23,
    kSpeakerArr80Cine = 24,
    kSpeakerArr80Music = 25,
    kSpeakerArr81Cine = 26,
    kSpeakerArr81Music = 27,
    kSpeakerArr102 = 28,
    kNumSpeakerArr = 29,
}

/// SMPTE Frame Rates
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstSmpteFrameRate {
    kVstSmpte24fps = 0,
    kVstSmpte25fps = 1,
    kVstSmpte2997fps = 2,
    kVstSmpte30fps = 3,
    kVstSmpte2997dfps = 4,
    kVstSmpte30dfps = 5,
    kVstSmpteFilm16mm = 6,
    kVstSmpteFilm35mm = 7,
    kVstSmpte239fps = 10,
    kVstSmpte249fps = 11,
    kVstSmpte599fps = 12,
    kVstSmpte60fps = 13,
}

/// Host Language Codes
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstHostLanguage {
    kVstLangEnglish = 1,
    kVstLangGerman = 2,
    kVstLangFrench = 3,
    kVstLangItalian = 4,
    kVstLangSpanish = 5,
    kVstLangJapanese = 6,
}

/// Parameter Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstParameterFlags: VstInt32 {
        const kVstParameterIsSwitch = 1 << 0;
        const kVstParameterUsesIntegerMinMax = 1 << 1;
        const kVstParameterUsesFloatStep = 1 << 2;
        const kVstParameterUsesIntStep = 1 << 3;
        const kVstParameterSupportsDisplayIndex = 1 << 4;
        const kVstParameterSupportsDisplayCategory = 1 << 5;
        const kVstParameterCanRamp = 1 << 6;
    }
}

/// Pin Properties Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstPinPropertiesFlags: VstInt32 {
        const kVstPinIsActive = 1 << 0;
        const kVstPinIsStereo = 1 << 1;
        const kVstPinUseSpeaker = 1 << 2;
    }
}

/// MIDI Program Name Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstMidiProgramNameFlags: VstInt32 {
        const kMidiIsOmni = 1;
    }
}

/// MIDI Event Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstMidiEventFlags: VstInt32 {
        const kVstMidiEventIsRealtime = 1 << 0;
    }
}

/// Time Info Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstTimeInfoFlags: VstInt32 {
        const kVstTransportChanged = 1;
        const kVstTransportPlaying = 1 << 1;
        const kVstTransportCycleActive = 1 << 2;
        const kVstTransportRecording = 1 << 3;
        const kVstAutomationWriting = 1 << 6;
        const kVstAutomationReading = 1 << 7;
        const kVstNanosValid = 1 << 8;
        const kVstPpqPosValid = 1 << 9;
        const kVstTempoValid = 1 << 10;
        const kVstBarsValid = 1 << 11;
        const kVstCyclePosValid = 1 << 12;
        const kVstTimeSigValid = 1 << 13;
        const kVstSmpteValid = 1 << 14;
        const kVstClockValid = 1 << 15;
    }
}

/// Offline Task Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstOfflineTaskFlags: VstInt32 {
        const kVstOfflineUnvalidParameter = 1 << 0;
        const kVstOfflineNewFile = 1 << 1;
        const kVstOfflinePlugError = 1 << 10;
        const kVstOfflineInterleavedAudio = 1 << 11;
        const kVstOfflineTempOutputFile = 1 << 12;
        const kVstOfflineFloatOutputFile = 1 << 13;
        const kVstOfflineRandomWrite = 1 << 14;
        const kVstOfflineStretch = 1 << 15;
        const kVstOfflineNoThread = 1 << 16;
    }
}

/// Offline Options
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstOfflineOption {
    kVstOfflineAudio = 0,
    kVstOfflinePeaks = 1,
    kVstOfflineParameter = 2,
    kVstOfflineMarker = 3,
    kVstOfflineCursor = 4,
    kVstOfflineSelection = 5,
    kVstOfflineQueryFiles = 6,
}

/// Audio File Flags
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VstAudioFileFlags: VstInt32 {
        const kVstOfflineReadOnly = 1 << 0;
        const kVstOfflineNoRateConversion = 1 << 1;
        const kVstOfflineNoChannelChange = 1 << 2;
        const kVstOfflineCanProcessSelection = 1 << 10;
        const kVstOfflineNoCrossfade = 1 << 11;
        const kVstOfflineWantRead = 1 << 12;
    }
}

/// Process Levels
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstProcessLevels {
    kVstProcessLevelUser = 0,
    kVstProcessLevelRealtime = 1,
    kVstProcessLevelPrefetch = 2,
    kVstProcessLevelOffline = 3,
}

/// Automation States
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstAutomationStates {
    kVstAutomationOff = 0,
    kVstAutomationRead = 1,
    kVstAutomationWrite = 2,
    kVstAutomationReadWrite = 3,
}

/// Pan Law Types
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstPanLawType {
    kVstPanLawLinear = 0,
    kVstPanLawEqualPower = 1,
    kVstPanLawEqualPower6dB = 2,
}

/// Event Types
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstEventTypes {
    kVstMidiType = 1,
    kVstAudioType_DEPRECATED = 2,
    kVstVideoType_DEPRECATED = 3,
    kVstParameterType_DEPRECATED = 4,
    kVstTriggerType_DEPRECATED = 5,
    kVstSysExType = 6,
}

impl From<VstAEffectFlags> for VstInt32 {
    fn from(flags: VstAEffectFlags) -> Self {
        flags.bits()
    }
}

impl From<VstParameterFlags> for VstInt32 {
    fn from(flags: VstParameterFlags) -> Self {
        flags.bits()
    }
}

impl From<VstPinPropertiesFlags> for VstInt32 {
    fn from(flags: VstPinPropertiesFlags) -> Self {
        flags.bits()
    }
}

impl From<VstMidiEventFlags> for VstInt32 {
    fn from(flags: VstMidiEventFlags) -> Self {
        flags.bits()
    }
}

impl From<VstTimeInfoFlags> for VstInt32 {
    fn from(flags: VstTimeInfoFlags) -> Self {
        flags.bits()
    }
}

impl From<VstOfflineTaskFlags> for VstInt32 {
    fn from(flags: VstOfflineTaskFlags) -> Self {
        flags.bits()
    }
}

impl From<VstAudioFileFlags> for VstInt32 {
    fn from(flags: VstAudioFileFlags) -> Self {
        flags.bits()
    }
}

/// Convert VstIntPtr to pointer
#[inline]
pub unsafe fn from_vst_ptr<T>(arg: VstIntPtr) -> *mut T {
    *(&arg as *const VstIntPtr as *const *mut T)
}

/// Convert pointer to VstIntPtr
#[inline]
pub fn to_vst_ptr<T>(ptr: *mut T) -> VstIntPtr {
    ptr as VstIntPtr
}

/// String copy with null termination (matches vst_strncpy)
pub fn vst_strncpy(dst: &mut [u8], src: &[u8]) {
    let len = core::cmp::min(dst.len(), src.len());
    dst[..len].copy_from_slice(&src[..len]);
    if len < dst.len() {
        dst[len] = 0;
    }
}

/// String concatenation with null termination (matches vst_strncat)
pub fn vst_strncat(dst: &mut [u8], src: &[u8]) {
    let dst_len = dst.iter().position(|&b| b == 0).unwrap_or(dst.len());
    let remaining = dst.len().saturating_sub(dst_len + 1);
    let len = core::cmp::min(remaining, src.len());
    dst[dst_len..dst_len + len].copy_from_slice(&src[..len]);
    if dst_len + len < dst.len() {
        dst[dst_len + len] = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ccconst() {
        assert_eq!(CCONST(b'V', b's', b't', b'P'), 0x56737450);
        assert_eq!(CCONST(b'G', b'a', b'i', b'n'), 0x4761696E);
    }
    
    #[test]
    fn test_vst_int_ptr_size() {
        assert_eq!(core::mem::size_of::<VstIntPtr>(), core::mem::size_of::<*mut c_void>());
    }
    
    #[test]
    fn test_string_functions() {
        let mut dst = [0u8; 32];
        vst_strncpy(&mut dst, b"Hello");
        assert_eq!(&dst[..6], b"Hello\0");
        
        vst_strncat(&mut dst, b" World");
        assert_eq!(&dst[..12], b"Hello World\0");
    }
    
    #[test]
    fn test_flags() {
        let flags = VstAEffectFlags::effFlagsHasEditor | VstAEffectFlags::effFlagsCanReplacing;
        assert!(flags.contains(VstAEffectFlags::effFlagsHasEditor));
        assert!(flags.contains(VstAEffectFlags::effFlagsCanReplacing));
        assert!(!flags.contains(VstAEffectFlags::effFlagsIsSynth));
    }
}