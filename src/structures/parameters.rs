//! VST Parameter Properties Structures

use super::super::core::types::*;

/// Parameter Properties (used with effGetParameterProperties)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstParameterProperties {
    pub step_float: f32,                    // Float step
    pub small_step_float: f32,              // Small float step
    pub large_step_float: f32,              // Large float step
    pub label: [u8; 64],                    // Parameter label (kVstMaxLabelLen)
    pub flags: VstInt32,                    // VstParameterFlags
    pub min_integer: VstInt32,              // Integer minimum
    pub max_integer: VstInt32,              // Integer maximum
    pub step_integer: VstInt32,             // Integer step
    pub large_step_integer: VstInt32,       // Large integer step
    pub short_label: [u8; 8],               // Short label (kVstMaxShortLabelLen)
    pub display_index: VstInt16,            // Display index (0-based)
    pub category: VstInt16,                 // Category (0 = none, else group index + 1)
    pub num_parameters_in_category: VstInt16, // Number of parameters in category
    pub reserved: VstInt16,                 // Reserved (0)
    pub category_label: [u8; 24],           // Category label (kVstMaxCategLabelLen)
    pub future: [u8; 16],                   // Reserved for future use
}

impl Default for VstParameterProperties {
    fn default() -> Self {
        Self {
            step_float: 0.0,
            small_step_float: 0.0,
            large_step_float: 0.0,
            label: [0; 64],
            flags: 0,
            min_integer: 0,
            max_integer: 0,
            step_integer: 0,
            large_step_integer: 0,
            short_label: [0; 8],
            display_index: 0,
            category: 0,
            num_parameters_in_category: 0,
            reserved: 0,
            category_label: [0; 24],
            future: [0; 16],
        }
    }
}

impl VstParameterProperties {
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
    
    pub fn with_category(mut self, category: VstInt16, label: &str, num_params: VstInt16) -> Self {
        self.category = category;
        self.num_parameters_in_category = num_params;
        super::super::core::types::vst_strncpy(&mut self.category_label, label.as_bytes());
        self.flags |= VstParameterFlags::kVstParameterSupportsDisplayCategory.bits();
        self
    }
    
    pub fn with_display_index(mut self, index: VstInt16) -> Self {
        self.display_index = index;
        self.flags |= VstParameterFlags::kVstParameterSupportsDisplayIndex.bits();
        self
    }
    
    pub fn with_integer_range(mut self, min: VstInt32, max: VstInt32, step: VstInt32, large_step: VstInt32) -> Self {
        self.min_integer = min;
        self.max_integer = max;
        self.step_integer = step;
        self.large_step_integer = large_step;
        self.flags |= VstParameterFlags::kVstParameterUsesIntegerMinMax.bits() | VstParameterFlags::kVstParameterUsesIntStep.bits();
        self
    }
    
    pub fn with_float_step(mut self, step: f32, small_step: f32, large_step: f32) -> Self {
        self.step_float = step;
        self.small_step_float = small_step;
        self.large_step_float = large_step;
        self.flags |= VstParameterFlags::kVstParameterUsesFloatStep.bits();
        self
    }
    
    pub fn as_switch(mut self) -> Self {
        self.flags |= VstParameterFlags::kVstParameterIsSwitch.bits();
        self
    }
    
    pub fn can_ramp(mut self) -> Self {
        self.flags |= VstParameterFlags::kVstParameterCanRamp.bits();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parameter_properties() {
        let props = VstParameterProperties::new()
            .with_label("Gain")
            .with_short_label("Gain")
            .with_float_step(0.01, 0.001, 0.1)
            .with_display_index(0)
            .can_ramp();
        
        assert!(props.flags & VstParameterFlags::kVstParameterUsesFloatStep.bits() != 0);
        assert!(props.flags & VstParameterFlags::kVstParameterSupportsDisplayIndex.bits() != 0);
        assert!(props.flags & VstParameterFlags::kVstParameterCanRamp.bits() != 0);
    }
    
    #[test]
    fn test_switch_parameter() {
        let props = VstParameterProperties::new()
            .with_label("Bypass")
            .as_switch();
        
        assert!(props.flags & VstParameterFlags::kVstParameterIsSwitch.bits() != 0);
    }
    
    #[test]
    fn test_integer_parameter() {
        let props = VstParameterProperties::new()
            .with_integer_range(0, 127, 1, 12);
        
        assert!(props.flags & VstParameterFlags::kVstParameterUsesIntegerMinMax.bits() != 0);
        assert!(props.flags & VstParameterFlags::kVstParameterUsesIntStep.bits() != 0);
        assert_eq!(props.min_integer, 0);
        assert_eq!(props.max_integer, 127);
    }
}