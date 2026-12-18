//! Gain Plugin Example
//!
//! A simple stereo gain plugin [-∞, 0 dB]

use old_boy_sdk::prelude::*;

struct GainPlugin {
    gain: f32,
    program_name: [u8; 28],
}

impl GainPlugin {
    fn new(_audio_master: AudioMasterCallback) -> Self {
        Self {
            gain: 1.0,
            program_name: *b"Default\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        }
    }
}

impl AudioEffect for GainPlugin {
    fn new(audio_master: AudioMasterCallback) -> Self {
        Self::new(audio_master)
    }
    
    fn get_aeffect(&mut self) -> &mut AEffect {
        // This would be set by the plugin entry point
        // For now, return a static mutable reference
        static mut EFFECT: Option<AEffect> = None;
        unsafe {
            if EFFECT.is_none() {
                EFFECT = Some(AEffect::new());
            }
            EFFECT.as_mut().unwrap()
        }
    }
    
    fn set_sample_rate(&mut self, _sample_rate: f32) {}
    
    fn set_block_size(&mut self, _block_size: VstInt32) {}
    
    fn process_replacing(&mut self, inputs: *mut *mut f32, outputs: *mut *mut f32, sample_frames: VstInt32) {
        unsafe {
            let in1 = *inputs.add(0);
            let in2 = *inputs.add(1);
            let out1 = *outputs.add(0);
            let out2 = *outputs.add(1);
            
            for i in 0..sample_frames as usize {
                *out1.add(i) = *in1.add(i) * self.gain;
                *out2.add(i) = *in2.add(i) * self.gain;
            }
        }
    }
    
    #[cfg(feature = "vst2_4")]
    fn process_double_replacing(&mut self, inputs: *mut *mut f64, outputs: *mut *mut f64, sample_frames: VstInt32) {
        unsafe {
            let in1 = *inputs.add(0);
            let in2 = *inputs.add(1);
            let out1 = *outputs.add(0);
            let out2 = *outputs.add(1);
            let d_gain = self.gain as f64;
            
            for i in 0..sample_frames as usize {
                *out1.add(i) = *in1.add(i) * d_gain;
                *out2.add(i) = *in2.add(i) * d_gain;
            }
        }
    }
    
    fn set_parameter(&mut self, index: VstInt32, value: f32) {
        if index == 0 {
            self.gain = value;
        }
    }
    
    fn get_parameter(&mut self, index: VstInt32) -> f32 {
        if index == 0 { self.gain } else { 0.0 }
    }
    
    fn set_parameter_automated(&mut self, index: VstInt32, value: f32) {
        self.set_parameter(index, value);
        // Host notification would happen here via audioMaster
    }
    
    fn set_program_name(&mut self, name: &[u8]) {
        vst_strncpy(&mut self.program_name, name);
    }
    
    fn get_program_name(&mut self, name: &mut [u8]) {
        vst_strncpy(name, &self.program_name);
    }
    
    fn get_parameter_label(&mut self, index: VstInt32, label: &mut [u8]) {
        if index == 0 {
            vst_strncpy(label, b"dB");
        }
    }
    
    fn get_parameter_display(&mut self, index: VstInt32, text: &mut [u8]) {
        if index == 0 {
            dB2string(self.gain, text, 8);
        }
    }
    
    fn get_parameter_name(&mut self, index: VstInt32, text: &mut [u8]) {
        if index == 0 {
            vst_strncpy(text, b"Gain");
        }
    }
}

impl AudioEffectX for GainPlugin {
    fn get_effect_name(&mut self, name: &mut [u8]) -> bool {
        vst_strncpy(name, b"Gain");
        true
    }
    
    fn get_vendor_string(&mut self, text: &mut [u8]) -> bool {
        vst_strncpy(text, b"Old Boy SDK");
        true
    }
    
    fn get_product_string(&mut self, text: &mut [u8]) -> bool {
        vst_strncpy(text, b"Gain Example");
        true
    }
    
    fn get_vendor_version(&mut self) -> VstInt32 {
        1000
    }
    
    fn can_do(&mut self, text: &[u8]) -> VstInt32 {
        if text.starts_with(b"receiveVstEvents") ||
           text.starts_with(b"receiveVstMidiEvent") {
            return 1;
        }
        -1
    }
    
    fn get_plug_category(&mut self) -> VstPlugCategory {
        VstPlugCategory::kPlugCategEffect
    }
}

impl Plugin for GainPlugin {
    const DESCRIPTOR: &'static PluginDescriptor = &PluginDescriptor {
        unique_id: CCONST(b'G', b'a', b'i', b'n'),
        version: 1000,
        name: "Gain",
        vendor: "Old Boy SDK",
        category: VstPlugCategory::kPlugCategEffect,
        num_inputs: 2,
        num_outputs: 2,
        num_params: 1,
        num_programs: 1,
        flags: VstAEffectFlags::effFlagsCanReplacing | VstAEffectFlags::effFlagsCanDoubleReplacing,
        initial_delay: 0,
    };
}

vst_plugin!(GainPlugin, PluginDescriptor {
    unique_id: CCONST(b'G', b'a', b'i', b'n'),
    version: 1000,
    name: "Gain",
    vendor: "Old Boy SDK",
    category: VstPlugCategory::kPlugCategEffect,
    num_inputs: 2,
    num_outputs: 2,
    num_params: 1,
    num_programs: 1,
    flags: VstAEffectFlags::effFlagsCanReplacing | VstAEffectFlags::effFlagsCanDoubleReplacing,
    initial_delay: 0,
});