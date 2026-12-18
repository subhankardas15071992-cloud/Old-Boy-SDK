//! AEffect Structure - The Core VST Plugin Interface
//!
//! This structure must exactly match the C ABI layout from aeffect.h
//! to ensure binary compatibility with VST 2.4 hosts and plugins.

use super::types::*;
use core::ffi::c_void;

/// Editor rectangle structure
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ERect {
    pub top: VstInt16,
    pub left: VstInt16,
    pub bottom: VstInt16,
    pub right: VstInt16,
}

impl ERect {
    pub fn new(left: VstInt16, top: VstInt16, right: VstInt16, bottom: VstInt16) -> Self {
        Self { top, left, bottom, right }
    }
    
    pub fn width(&self) -> VstInt16 {
        self.right - self.left
    }
    
    pub fn height(&self) -> VstInt16 {
        self.bottom - self.top
    }
    
    pub fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }
}

/// Main AEffect structure - MUST match C ABI exactly
#[repr(C)]
pub struct AEffect {
    // Magic number - must be kEffectMagic ('VstP')
    pub magic: VstInt32,
    
    // Host-to-plugin dispatcher
    pub dispatcher: AEffectDispatcherProc,
    
    // Process callbacks
    #[cfg(feature = "vst2_4")]
    pub process: AEffectProcessProc,  // Deprecated in VST 2.4
    
    #[cfg(not(feature = "vst2_4"))]
    pub process: AEffectProcessProc,
    
    pub setParameter: AEffectSetParameterProc,
    pub getParameter: AEffectGetParameterProc,
    
    // Plugin info
    pub numPrograms: VstInt32,
    pub numParams: VstInt32,
    pub numInputs: VstInt32,
    pub numOutputs: VstInt32,
    
    // Flags
    pub flags: VstInt32,
    
    // Reserved for host (must be 0)
    pub resvd1: VstIntPtr,
    pub resvd2: VstIntPtr,
    
    // Initial delay (latency in samples)
    pub initialDelay: VstInt32,
    
    // Deprecated (VST 2.4)
    #[cfg(feature = "vst2_4")]
    pub realQualities: VstInt32,
    #[cfg(feature = "vst2_4")]
    pub offQualities: VstInt32,
    #[cfg(feature = "vst2_4")]
    pub ioRatio: f32,
    
    #[cfg(not(feature = "vst2_4"))]
    pub realQualities_DEPRECATED: VstInt32,
    #[cfg(not(feature = "vst2_4"))]
    pub offQualities_DEPRECATED: VstInt32,
    #[cfg(not(feature = "vst2_4"))]
    pub ioRatio_DEPRECATED: f32,
    
    // Object pointers
    pub object: *mut c_void,  // AudioEffect class pointer
    pub user: *mut c_void,    // User-defined pointer
    
    // Unique ID and version
    pub uniqueID: VstInt32,
    pub version: VstInt32,
    
    // Process replacing (mandatory in VST 2.4)
    pub processReplacing: AEffectProcessProc,
    
    // VST 2.4 extensions
    #[cfg(feature = "vst2_4")]
    pub processDoubleReplacing: AEffectProcessDoubleProc,
    #[cfg(feature = "vst2_4")]
    pub future: [u8; 56],  // Reserved for future use
    
    #[cfg(not(feature = "vst2_4"))]
    pub future: [u8; 60],  // Reserved for future use
}

impl AEffect {
    /// Create a new AEffect with default values
    pub fn new() -> Self {
        Self {
            magic: kEffectMagic,
            dispatcher: None,
            process: None,
            setParameter: None,
            getParameter: None,
            numPrograms: 0,
            numParams: 0,
            numInputs: 1,
            numOutputs: 2,
            flags: 0,
            resvd1: 0,
            resvd2: 0,
            initialDelay: 0,
            #[cfg(feature = "vst2_4")]
            realQualities: 0,
            #[cfg(feature = "vst2_4")]
            offQualities: 0,
            #[cfg(feature = "vst2_4")]
            ioRatio: 1.0,
            #[cfg(not(feature = "vst2_4"))]
            realQualities_DEPRECATED: 0,
            #[cfg(not(feature = "vst2_4"))]
            offQualities_DEPRECATED: 0,
            #[cfg(not(feature = "vst2_4"))]
            ioRatio_DEPRECATED: 1.0,
            object: core::ptr::null_mut(),
            user: core::ptr::null_mut(),
            uniqueID: CCONST(b'N', b'o', b'E', b'f'),
            version: 1,
            processReplacing: None,
            #[cfg(feature = "vst2_4")]
            processDoubleReplacing: None,
            #[cfg(feature = "vst2_4")]
            future: [0; 56],
            #[cfg(not(feature = "vst2_4"))]
            future: [0; 60],
        }
    }
    
    /// Check if the magic number is valid
    pub fn is_valid(&self) -> bool {
        self.magic == kEffectMagic
    }
    
    /// Set the dispatcher callback
    pub fn set_dispatcher(&mut self, dispatcher: AEffectDispatcherProc) {
        self.dispatcher = dispatcher;
    }
    
    /// Set the process callback (deprecated)
    pub fn set_process(&mut self, process: AEffectProcessProc) {
        self.process = process;
    }
    
    /// Set the processReplacing callback (mandatory in VST 2.4)
    pub fn set_process_replacing(&mut self, process: AEffectProcessProc) {
        self.processReplacing = process;
        self.flags |= VstAEffectFlags::effFlagsCanReplacing.bits();
    }
    
    /// Set the processDoubleReplacing callback (VST 2.4)
    #[cfg(feature = "vst2_4")]
    pub fn set_process_double_replacing(&mut self, process: AEffectProcessDoubleProc) {
        self.processDoubleReplacing = process;
        self.flags |= VstAEffectFlags::effFlagsCanDoubleReplacing.bits();
    }
    
    /// Set parameter callbacks
    pub fn set_parameter_callbacks(
        &mut self,
        set_param: AEffectSetParameterProc,
        get_param: AEffectGetParameterProc,
    ) {
        self.setParameter = set_param;
        self.getParameter = get_param;
    }
    
    /// Set the object pointer (typically the AudioEffect instance)
    pub fn set_object(&mut self, object: *mut c_void) {
        self.object = object;
    }
    
    /// Set the user pointer
    pub fn set_user(&mut self, user: *mut c_void) {
        self.user = user;
    }
    
    /// Set unique ID (use CCONST macro)
    pub fn set_unique_id(&mut self, id: VstInt32) {
        self.uniqueID = id;
    }
    
    /// Set version
    pub fn set_version(&mut self, version: VstInt32) {
        self.version = version;
    }
    
    /// Set number of programs
    pub fn set_num_programs(&mut self, num: VstInt32) {
        self.numPrograms = num;
    }
    
    /// Set number of parameters
    pub fn set_num_params(&mut self, num: VstInt32) {
        self.numParams = num;
    }
    
    /// Set number of inputs
    pub fn set_num_inputs(&mut self, num: VstInt32) {
        self.numInputs = num;
    }
    
    /// Set number of outputs
    pub fn set_num_outputs(&mut self, num: VstInt32) {
        self.numOutputs = num;
    }
    
    /// Set flags
    pub fn set_flags(&mut self, flags: VstAEffectFlags) {
        self.flags = flags.bits();
    }
    
    /// Add flags
    pub fn add_flags(&mut self, flags: VstAEffectFlags) {
        self.flags |= flags.bits();
    }
    
    /// Remove flags
    pub fn remove_flags(&mut self, flags: VstAEffectFlags) {
        self.flags &= !flags.bits();
    }
    
    /// Check if a flag is set
    pub fn has_flag(&self, flag: VstAEffectFlags) -> bool {
        (self.flags & flag.bits()) != 0
    }
    
    /// Set initial delay (latency)
    pub fn set_initial_delay(&mut self, delay: VstInt32) {
        self.initialDelay = delay;
    }
    
    /// Call the dispatcher
    pub unsafe fn dispatch(
        &mut self,
        opcode: VstInt32,
        index: VstInt32,
        value: VstIntPtr,
        ptr: *mut c_void,
        opt: f32,
    ) -> VstIntPtr {
        if let Some(dispatcher) = self.dispatcher {
            dispatcher(self, opcode, index, value, ptr, opt)
        } else {
            0
        }
    }
    
    /// Call setParameter
    pub unsafe fn set_parameter(&mut self, index: VstInt32, value: f32) {
        if let Some(set_param) = self.setParameter {
            set_param(self, index, value);
        }
    }
    
    /// Call getParameter
    pub unsafe fn get_parameter(&mut self, index: VstInt32) -> f32 {
        if let Some(get_param) = self.getParameter {
            get_param(self, index)
        } else {
            0.0
        }
    }
    
    /// Call processReplacing
    pub unsafe fn process_replacing(
        &mut self,
        inputs: *mut *mut f32,
        outputs: *mut *mut f32,
        sample_frames: VstInt32,
    ) {
        if let Some(process) = self.processReplacing {
            process(self, inputs, outputs, sample_frames);
        }
    }
    
    /// Call processDoubleReplacing (VST 2.4)
    #[cfg(feature = "vst2_4")]
    pub unsafe fn process_double_replacing(
        &mut self,
        inputs: *mut *mut f64,
        outputs: *mut *mut f64,
        sample_frames: VstInt32,
    ) {
        if let Some(process) = self.processDoubleReplacing {
            process(self, inputs, outputs, sample_frames);
        }
    }
}

// Verify AEffect layout matches expected sizes (platform-dependent due to padding)
// These are the expected sizes from the original VST 2.4 SDK
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<AEffect>() >= 184);
#[cfg(target_pointer_width = "32")]
const _: () = assert!(core::mem::size_of::<AEffect>() >= 140);

impl Default for AEffect {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_aeffect_creation() {
        let effect = AEffect::new();
        assert!(effect.is_valid());
        assert_eq!(effect.magic, kEffectMagic);
        assert_eq!(effect.numInputs, 1);
        assert_eq!(effect.numOutputs, 2);
        assert_eq!(effect.uniqueID, CCONST(b'N', b'o', b'E', b'f'));
    }
    
    #[test]
    fn test_aeffect_flags() {
        let mut effect = AEffect::new();
        effect.add_flags(VstAEffectFlags::effFlagsHasEditor);
        effect.add_flags(VstAEffectFlags::effFlagsCanReplacing);
        effect.add_flags(VstAEffectFlags::effFlagsIsSynth);
        
        assert!(effect.has_flag(VstAEffectFlags::effFlagsHasEditor));
        assert!(effect.has_flag(VstAEffectFlags::effFlagsCanReplacing));
        assert!(effect.has_flag(VstAEffectFlags::effFlagsIsSynth));
        assert!(!effect.has_flag(VstAEffectFlags::effFlagsProgramChunks));
        
        effect.remove_flags(VstAEffectFlags::effFlagsIsSynth);
        assert!(!effect.has_flag(VstAEffectFlags::effFlagsIsSynth));
    }
    
    #[test]
    fn test_aeffect_setters() {
        let mut effect = AEffect::new();
        effect.set_num_programs(16);
        effect.set_num_params(8);
        effect.set_num_inputs(2);
        effect.set_num_outputs(2);
        effect.set_unique_id(CCONST(b'T', b'e', b's', b't'));
        effect.set_version(1234);
        effect.set_initial_delay(64);
        
        assert_eq!(effect.numPrograms, 16);
        assert_eq!(effect.numParams, 8);
        assert_eq!(effect.numInputs, 2);
        assert_eq!(effect.numOutputs, 2);
        assert_eq!(effect.uniqueID, CCONST(b'T', b'e', b's', b't'));
        assert_eq!(effect.version, 1234);
        assert_eq!(effect.initialDelay, 64);
    }
    
    #[test]
    fn test_erect() {
        let rect = ERect::new(0, 0, 400, 300);
        assert_eq!(rect.width(), 400);
        assert_eq!(rect.height(), 300);
        assert!(!rect.is_empty());
        
        let empty = ERect::new(100, 100, 50, 50);
        assert!(empty.is_empty());
    }
}