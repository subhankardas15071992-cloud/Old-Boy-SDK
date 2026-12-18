//! C-compatible AEffect FFI definitions

use crate::core::types::*;
use crate::core::aeffect::ERect;
use core::ffi::c_void;

/// C-compatible AEffect structure (matches aeffect.h exactly)
#[repr(C)]
pub struct CAEffect {
    pub magic: VstInt32,
    pub dispatcher: AEffectDispatcherProc,
    pub process: AEffectProcessProc,
    pub setParameter: AEffectSetParameterProc,
    pub getParameter: AEffectGetParameterProc,
    pub numPrograms: VstInt32,
    pub numParams: VstInt32,
    pub numInputs: VstInt32,
    pub numOutputs: VstInt32,
    pub flags: VstInt32,
    pub resvd1: VstIntPtr,
    pub resvd2: VstIntPtr,
    pub initialDelay: VstInt32,
    pub realQualities: VstInt32,
    pub offQualities: VstInt32,
    pub ioRatio: f32,
    pub object: *mut c_void,
    pub user: *mut c_void,
    pub uniqueID: VstInt32,
    pub version: VstInt32,
    pub processReplacing: AEffectProcessProc,
    
    #[cfg(feature = "vst2_4")]
    pub processDoubleReplacing: AEffectProcessDoubleProc,
    #[cfg(feature = "vst2_4")]
    pub future: [u8; 56],
    
    #[cfg(not(feature = "vst2_4"))]
    pub future: [u8; 60],
}

/// C-compatible ERect
#[repr(C)]
pub struct CERect {
    pub top: VstInt16,
    pub left: VstInt16,
    pub bottom: VstInt16,
    pub right: VstInt16,
}

impl From<ERect> for CERect {
    fn from(rect: ERect) -> Self {
        Self {
            top: rect.top,
            left: rect.left,
            bottom: rect.bottom,
            right: rect.right,
        }
    }
}

impl From<CERect> for ERect {
    fn from(rect: CERect) -> Self {
        Self {
            top: rect.top,
            left: rect.left,
            bottom: rect.bottom,
            right: rect.right,
        }
    }
}

/// Convert Rust AEffect to C AEffect
pub fn aeffect_to_c(effect: &super::super::core::aeffect::AEffect) -> CAEffect {
    CAEffect {
        magic: effect.magic,
        dispatcher: effect.dispatcher,
        process: effect.process,
        setParameter: effect.setParameter,
        getParameter: effect.getParameter,
        numPrograms: effect.numPrograms,
        numParams: effect.numParams,
        numInputs: effect.numInputs,
        numOutputs: effect.numOutputs,
        flags: effect.flags,
        resvd1: effect.resvd1,
        resvd2: effect.resvd2,
        initialDelay: effect.initialDelay,
        #[cfg(feature = "vst2_4")]
        realQualities: effect.realQualities,
        #[cfg(feature = "vst2_4")]
        offQualities: effect.offQualities,
        #[cfg(feature = "vst2_4")]
        ioRatio: effect.ioRatio,
        #[cfg(not(feature = "vst2_4"))]
        realQualities: 0,
        #[cfg(not(feature = "vst2_4"))]
        offQualities: 0,
        #[cfg(not(feature = "vst2_4"))]
        ioRatio: 1.0,
        object: effect.object,
        user: effect.user,
        uniqueID: effect.uniqueID,
        version: effect.version,
        processReplacing: effect.processReplacing,
        #[cfg(feature = "vst2_4")]
        processDoubleReplacing: effect.processDoubleReplacing,
        #[cfg(feature = "vst2_4")]
        future: effect.future,
        #[cfg(not(feature = "vst2_4"))]
        future: {
            let mut arr = [0u8; 60];
            arr[..56].copy_from_slice(&effect.future);
            arr
        },
    }
}

/// Convert C AEffect to Rust AEffect
pub fn aeffect_from_c(c_effect: &CAEffect) -> super::super::core::aeffect::AEffect {
    super::super::core::aeffect::AEffect {
        magic: c_effect.magic,
        dispatcher: c_effect.dispatcher,
        process: c_effect.process,
        setParameter: c_effect.setParameter,
        getParameter: c_effect.getParameter,
        numPrograms: c_effect.numPrograms,
        numParams: c_effect.numParams,
        numInputs: c_effect.numInputs,
        numOutputs: c_effect.numOutputs,
        flags: c_effect.flags,
        resvd1: c_effect.resvd1,
        resvd2: c_effect.resvd2,
        initialDelay: c_effect.initialDelay,
        #[cfg(feature = "vst2_4")]
        realQualities: c_effect.realQualities,
        #[cfg(feature = "vst2_4")]
        offQualities: c_effect.offQualities,
        #[cfg(feature = "vst2_4")]
        ioRatio: c_effect.ioRatio,
        #[cfg(not(feature = "vst2_4"))]
        realQualities_DEPRECATED: c_effect.realQualities,
        #[cfg(not(feature = "vst2_4"))]
        offQualities_DEPRECATED: c_effect.offQualities,
        #[cfg(not(feature = "vst2_4"))]
        ioRatio_DEPRECATED: c_effect.ioRatio,
        object: c_effect.object,
        user: c_effect.user,
        uniqueID: c_effect.uniqueID,
        version: c_effect.version,
        processReplacing: c_effect.processReplacing,
        #[cfg(feature = "vst2_4")]
        processDoubleReplacing: c_effect.processDoubleReplacing,
        #[cfg(feature = "vst2_4")]
        future: c_effect.future,
        #[cfg(not(feature = "vst2_4"))]
        future: {
            let mut arr = [0u8; 60];
            arr[..56].copy_from_slice(&c_effect.future[..56]);
            arr
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::aeffect::AEffect;
    
    #[test]
    fn test_aeffect_conversion() {
        let rust_effect = AEffect::new();
        let c_effect = aeffect_to_c(&rust_effect);
        let rust_effect2 = aeffect_from_c(&c_effect);
        
        assert_eq!(rust_effect.magic, rust_effect2.magic);
        assert_eq!(rust_effect.numInputs, rust_effect2.numInputs);
        assert_eq!(rust_effect.numOutputs, rust_effect2.numOutputs);
        assert_eq!(rust_effect.uniqueID, rust_effect2.uniqueID);
    }
}