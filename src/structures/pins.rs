//! VST Pin Properties Structures

use super::super::core::types::*;

/// Pin Properties (used with effGetInputProperties and effGetOutputProperties)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstPinProperties {
    pub label: [u8; 64],           // Pin name (kVstMaxLabelLen)
    pub flags: VstInt32,           // VstPinPropertiesFlags
    pub arrangement_type: VstInt32, // VstSpeakerArrangementType
    pub short_label: [u8; 8],      // Short name (kVstMaxShortLabelLen)
    pub future: [u8; 48],          // Reserved for future use
}

impl Default for VstPinProperties {
    fn default() -> Self {
        Self {
            label: [0; 64],
            flags: 0,
            arrangement_type: 0,
            short_label: [0; 8],
            future: [0; 48],
        }
    }
}

impl VstPinProperties {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_label(mut self, label: &str) -> Self {
        super::super::core::types::vst_strncpy(&mut self.label, label.as_bytes());
        self
    }
    
    pub fn with_short_label(mut self, label: &str) -> Self {
        super::super::core::types::vst_strncpy(&mut self.short_label, label.as_bytes());
        self
    }
    
    pub fn with_arrangement(mut self, arrangement: VstSpeakerArrangementType) -> Self {
        self.arrangement_type = arrangement as VstInt32;
        self.flags |= VstPinPropertiesFlags::kVstPinUseSpeaker.bits();
        self
    }
    
    pub fn set_active(mut self, active: bool) -> Self {
        if active {
            self.flags |= VstPinPropertiesFlags::kVstPinIsActive.bits();
        } else {
            self.flags &= !VstPinPropertiesFlags::kVstPinIsActive.bits();
        }
        self
    }
    
    pub fn set_stereo(mut self, stereo: bool) -> Self {
        if stereo {
            self.flags |= VstPinPropertiesFlags::kVstPinIsStereo.bits();
        } else {
            self.flags &= !VstPinPropertiesFlags::kVstPinIsStereo.bits();
        }
        self
    }
    
    pub fn is_active(&self) -> bool {
        (self.flags & VstPinPropertiesFlags::kVstPinIsActive.bits()) != 0
    }
    
    pub fn is_stereo(&self) -> bool {
        (self.flags & VstPinPropertiesFlags::kVstPinIsStereo.bits()) != 0
    }
    
    pub fn uses_speaker(&self) -> bool {
        (self.flags & VstPinPropertiesFlags::kVstPinUseSpeaker.bits()) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_pin_properties() {
        let props = VstPinProperties::new()
            .with_label("Main Output")
            .with_short_label("Main")
            .set_active(true)
            .set_stereo(true);
        
        assert!(props.is_active());
        assert!(props.is_stereo());
        assert!(!props.uses_speaker());
    }
    
    #[test]
    fn test_pin_with_arrangement() {
        let props = VstPinProperties::new()
            .with_label("Surround Out")
            .with_arrangement(VstSpeakerArrangementType::kSpeakerArr51);
        
        assert!(props.uses_speaker());
        assert_eq!(props.arrangement_type, VstSpeakerArrangementType::kSpeakerArr51 as VstInt32);
    }
}