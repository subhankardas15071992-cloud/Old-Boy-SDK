//! Plugin Traits (AudioEffect/AudioEffectX equivalents)

use super::super::core::types::*;
use super::super::core::aeffect::AEffect;
use super::super::structures::{
    VstEvents, VstParameterProperties, VstPinProperties, 
    VstSpeakerArrangement, VstSpeakerProperties,
    MidiProgramName, MidiProgramCategory, MidiKeyName,
    VstVariableIo, VstOfflineTask, VstAudioFile, VstFileSelect,
    VstPatchChunkInfo, VstOfflineOption, VstTimeInfo,
    VstProcessLevels, VstAutomationStates, VstPlugCategory, VstAEffectFlags
};
use core::ffi::c_void;

/// Audio master callback type
pub type AudioMasterCallback = audioMasterCallback;

/// Base plugin trait (equivalent to AudioEffect)
pub trait AudioEffect {
    /// Create a new plugin instance
    fn new(audio_master: AudioMasterCallback) -> Self where Self: Sized;
    
    /// Get the AEffect structure
    fn get_aeffect(&mut self) -> &mut AEffect;
    
    // State transitions
    fn open(&mut self) {}
    fn close(&mut self) {}
    fn suspend(&mut self) {}
    fn resume(&mut self) {}
    
    // Processing
    fn set_sample_rate(&mut self, sample_rate: f32);
    fn set_block_size(&mut self, block_size: VstInt32);
    fn process_replacing(&mut self, inputs: *mut *mut f32, outputs: *mut *mut f32, sample_frames: VstInt32);
    
    #[cfg(feature = "vst2_4")]
    fn process_double_replacing(&mut self, inputs: *mut *mut f64, outputs: *mut *mut f64, sample_frames: VstInt32) {}
    
    // Parameters
    fn set_parameter(&mut self, index: VstInt32, value: f32);
    fn get_parameter(&mut self, index: VstInt32) -> f32;
    fn set_parameter_automated(&mut self, index: VstInt32, value: f32);
    
    // Programs
    fn get_program(&mut self) -> VstInt32 { 0 }
    fn set_program(&mut self, program: VstInt32) {}
    fn set_program_name(&mut self, name: &[u8]) {}
    fn get_program_name(&mut self, name: &mut [u8]) {}
    
    fn get_parameter_label(&mut self, index: VstInt32, label: &mut [u8]) {}
    fn get_parameter_display(&mut self, index: VstInt32, text: &mut [u8]) {}
    fn get_parameter_name(&mut self, index: VstInt32, text: &mut [u8]) {}
    
    // Persistence
    fn get_chunk(&mut self, data: &mut *mut c_void, is_preset: bool) -> VstInt32 { 0 }
    fn set_chunk(&mut self, data: *mut c_void, byte_size: VstInt32, is_preset: bool) -> VstInt32 { 0 }
    
    // Editor
    fn get_editor(&mut self) -> *mut c_void { core::ptr::null_mut() }
    
    // Inquiry
    fn get_sample_rate(&self) -> f32 { 44100.0 }
    fn get_block_size(&self) -> VstInt32 { 1024 }
    
    // Host communication
    fn get_master_version(&mut self) -> VstInt32 { 0 }
    fn get_current_unique_id(&mut self) -> VstInt32 { 0 }
    fn master_idle(&mut self) {}
    fn is_input_connected(&mut self, input: VstInt32) -> bool { false }
    fn is_output_connected(&mut self, output: VstInt32) -> bool { false }
    
    // Tools
    fn dB2string(&self, value: f32, text: &mut [u8], max_len: VstInt32) {
        super::super::utils::dB2string(value, text, max_len);
    }
    fn Hz2string(&self, samples: f32, text: &mut [u8], max_len: VstInt32) {
        super::super::utils::Hz2string(samples, text, max_len, self.get_sample_rate());
    }
    fn ms2string(&self, samples: f32, text: &mut [u8], max_len: VstInt32) {
        super::super::utils::ms2string(samples, text, max_len, self.get_sample_rate());
    }
    fn float2string(&self, value: f32, text: &mut [u8], max_len: VstInt32) {
        super::super::utils::float2string(value, text, max_len);
    }
    fn int2string(&self, value: VstInt32, text: &mut [u8], max_len: VstInt32) {
        super::super::utils::int2string(value, text, max_len);
    }
}

/// Extended plugin trait (equivalent to AudioEffectX)
pub trait AudioEffectX: AudioEffect {
    // Parameters
    fn can_parameter_be_automated(&mut self, index: VstInt32) -> bool { true }
    fn string2parameter(&mut self, index: VstInt32, text: &[u8]) -> bool { false }
    fn get_parameter_properties(&mut self, index: VstInt32, props: &mut VstParameterProperties) -> bool { false }
    
    #[cfg(feature = "vst2_1")]
    fn begin_edit(&mut self, index: VstInt32) -> bool { false }
    #[cfg(feature = "vst2_1")]
    fn end_edit(&mut self, index: VstInt32) -> bool { false }
    
    // Programs
    fn get_program_name_indexed(&mut self, category: VstInt32, index: VstInt32, text: &mut [u8]) -> bool { false }
    
    #[cfg(feature = "vst2_1")]
    fn begin_set_program(&mut self) -> bool { false }
    #[cfg(feature = "vst2_1")]
    fn end_set_program(&mut self) -> bool { false }
    
    #[cfg(feature = "vst2_3")]
    fn begin_load_bank(&mut self, info: &VstPatchChunkInfo) -> VstInt32 { 0 }
    #[cfg(feature = "vst2_3")]
    fn begin_load_program(&mut self, info: &VstPatchChunkInfo) -> VstInt32 { 0 }
    
    // Connections and Configuration
    fn io_changed(&mut self) -> bool { false }
    fn update_sample_rate(&mut self) -> f64 { self.get_sample_rate() as f64 }
    fn update_block_size(&mut self) -> VstInt32 { self.get_block_size() }
    fn get_input_latency(&mut self) -> VstInt32 { 0 }
    fn get_output_latency(&mut self) -> VstInt32 { 0 }
    fn get_input_properties(&mut self, index: VstInt32, props: &mut VstPinProperties) -> bool { false }
    fn get_output_properties(&mut self, index: VstInt32, props: &mut VstPinProperties) -> bool { false }
    fn set_speaker_arrangement(&mut self, input: *mut VstSpeakerArrangement, output: *mut VstSpeakerArrangement) -> bool { false }
    fn get_speaker_arrangement(&mut self, input: &mut *mut VstSpeakerArrangement, output: &mut *mut VstSpeakerArrangement) -> bool { false }
    fn set_bypass(&mut self, on_off: bool) -> bool { false }
    
    #[cfg(feature = "vst2_3")]
    fn set_pan_law(&mut self, pan_law_type: VstInt32, gain: f32) -> bool { false }
    
    #[cfg(feature = "vst2_4")]
    fn set_process_precision(&mut self, precision: VstInt32) -> bool { false }
    
    #[cfg(feature = "vst2_4")]
    fn get_num_midi_input_channels(&mut self) -> VstInt32 { 0 }
    #[cfg(feature = "vst2_4")]
    fn get_num_midi_output_channels(&mut self) -> VstInt32 { 0 }
    
    // Realtime
    fn get_time_info(&mut self, filter: VstInt32) -> *mut VstTimeInfo { core::ptr::null_mut() }
    fn get_current_process_level(&mut self) -> VstInt32 { 0 }
    fn get_automation_state(&mut self) -> VstInt32 { 0 }
    fn process_events(&mut self, events: &VstEvents) -> VstInt32 { 0 }
    fn send_vst_events_to_host(&mut self, events: &VstEvents) -> bool { false }
    
    #[cfg(feature = "vst2_3")]
    fn start_process(&mut self) -> VstInt32 { 0 }
    #[cfg(feature = "vst2_3")]
    fn stop_process(&mut self) -> VstInt32 { 0 }
    
    // Variable I/O
    fn process_variable_io(&mut self, var_io: &mut VstVariableIo) -> bool { false }
    
    #[cfg(feature = "vst2_3")]
    fn set_total_sample_to_process(&mut self, value: VstInt32) -> VstInt32 { value }
    
    // Host Properties
    fn get_host_vendor_string(&mut self, text: &mut [u8]) -> bool { false }
    fn get_host_product_string(&mut self, text: &mut [u8]) -> bool { false }
    fn get_host_vendor_version(&mut self) -> VstInt32 { 0 }
    fn host_vendor_specific(&mut self, l_arg1: VstInt32, l_arg2: VstIntPtr, ptr_arg: *mut c_void, float_arg: f32) -> VstIntPtr { 0 }
    fn can_host_do(&mut self, text: &[u8]) -> VstInt32 { 0 }
    fn get_host_language(&mut self) -> VstInt32 { 0 }
    
    // Plugin Properties
    fn is_synth(&mut self, state: bool) {
        let effect = self.get_aeffect();
        if state {
            effect.flags |= VstAEffectFlags::effFlagsIsSynth.bits();
        } else {
            effect.flags &= !VstAEffectFlags::effFlagsIsSynth.bits();
        }
    }
    
    fn no_tail(&mut self, state: bool) {
        let effect = self.get_aeffect();
        if state {
            effect.flags |= VstAEffectFlags::effFlagsNoSoundInStop.bits();
        } else {
            effect.flags &= !VstAEffectFlags::effFlagsNoSoundInStop.bits();
        }
    }
    
    fn get_tail_size(&mut self) -> VstInt32 { 0 }
    fn get_directory(&mut self) -> *mut c_void { core::ptr::null_mut() }
    fn get_effect_name(&mut self, name: &mut [u8]) -> bool { false }
    fn get_vendor_string(&mut self, text: &mut [u8]) -> bool { false }
    fn get_product_string(&mut self, text: &mut [u8]) -> bool { false }
    fn get_vendor_version(&mut self) -> VstInt32 { 0 }
    fn vendor_specific(&mut self, l_arg: VstInt32, l_arg2: VstIntPtr, ptr_arg: *mut c_void, float_arg: f32) -> VstIntPtr { 0 }
    fn can_do(&mut self, text: &[u8]) -> VstInt32 { 0 }
    fn get_vst_version(&mut self) -> VstInt32 { kVstVersion }
    fn get_plug_category(&mut self) -> VstPlugCategory { VstPlugCategory::kPlugCategUnknown }
    
    // MIDI Channel Programs
    #[cfg(feature = "vst2_1")]
    fn get_midi_program_name(&mut self, channel: VstInt32, mpn: &mut MidiProgramName) -> VstInt32 { 0 }
    #[cfg(feature = "vst2_1")]
    fn get_current_midi_program(&mut self, channel: VstInt32, mpn: &mut MidiProgramName) -> VstInt32 { -1 }
    #[cfg(feature = "vst2_1")]
    fn get_midi_program_category(&mut self, channel: VstInt32, cat: &mut MidiProgramCategory) -> VstInt32 { 0 }
    #[cfg(feature = "vst2_1")]
    fn has_midi_programs_changed(&mut self, channel: VstInt32) -> bool { false }
    #[cfg(feature = "vst2_1")]
    fn get_midi_key_name(&mut self, channel: VstInt32, key: &mut MidiKeyName) -> bool { false }
    
    // Others
    fn update_display(&mut self) -> bool { false }
    fn size_window(&mut self, width: VstInt32, height: VstInt32) -> bool { false }
    
    #[cfg(feature = "vst2_1")]
    fn open_file_selector(&mut self, ptr: &mut VstFileSelect) -> bool { false }
    
    #[cfg(feature = "vst2_2")]
    fn close_file_selector(&mut self, ptr: &mut VstFileSelect) -> bool { false }
    
    #[cfg(feature = "vst2_3")]
    fn get_next_shell_plugin(&mut self, name: &mut [u8]) -> VstInt32 { 0 }
    
    // Speaker Arrangement Helpers
    #[cfg(feature = "vst2_3")]
    fn allocate_arrangement(&mut self, arrangement: &mut *mut VstSpeakerArrangement, nb_channels: VstInt32) -> bool { false }
    #[cfg(feature = "vst2_3")]
    fn deallocate_arrangement(&mut self, arrangement: &mut *mut VstSpeakerArrangement) -> bool { false }
    #[cfg(feature = "vst2_3")]
    fn copy_speaker(&mut self, to: &mut VstSpeakerProperties, from: &VstSpeakerProperties) -> bool { false }
    #[cfg(feature = "vst2_3")]
    fn match_arrangement(&mut self, to: &mut *mut VstSpeakerArrangement, from: &VstSpeakerArrangement) -> bool { false }
    
    // Offline
    fn offline_read(&mut self, offline: &mut VstOfflineTask, option: VstOfflineOption, read_source: bool) -> bool { false }
    fn offline_write(&mut self, offline: &mut VstOfflineTask, option: VstOfflineOption) -> bool { false }
    fn offline_start(&mut self, ptr: *mut VstAudioFile, num_audio_files: VstInt32, num_new_audio_files: VstInt32) -> bool { false }
    fn offline_get_current_pass(&mut self) -> VstInt32 { 0 }
    fn offline_get_current_meta_pass(&mut self) -> VstInt32 { 0 }
    fn offline_notify(&mut self, ptr: *mut VstAudioFile, num_audio_files: VstInt32, start: bool) -> bool { false }
    fn offline_prepare(&mut self, offline: *mut VstOfflineTask, count: VstInt32) -> bool { false }
    fn offline_run(&mut self, offline: *mut VstOfflineTask, count: VstInt32) -> bool { false }
    fn offline_get_num_passes(&mut self) -> VstInt32 { 0 }
    fn offline_get_num_meta_passes(&mut self) -> VstInt32 { 0 }
}

/// Trait for creating plugin instances (used by vst_plugin! macro)
pub trait Plugin: AudioEffectX + Sized {
    /// Plugin descriptor
    const DESCRIPTOR: &'static PluginDescriptor;
    
    /// Create plugin instance
    fn create(audio_master: AudioMasterCallback) -> Self {
        Self::new(audio_master)
    }
}

/// Plugin descriptor (must be provided by plugin)
pub struct PluginDescriptor {
    pub unique_id: VstInt32,
    pub version: VstInt32,
    pub name: &'static str,
    pub vendor: &'static str,
    pub category: VstPlugCategory,
    pub num_inputs: VstInt32,
    pub num_outputs: VstInt32,
    pub num_params: VstInt32,
    pub num_programs: VstInt32,
    pub flags: VstAEffectFlags,
    pub initial_delay: VstInt32,
}

/// Helper to create plugin entry point
pub fn create_plugin_entry<P: Plugin>() -> unsafe extern "C" fn(audioMasterCallback) -> *mut AEffect {
    unsafe extern "C" fn entry_wrapper<P: Plugin>(audio_master: audioMasterCallback) -> *mut AEffect {
        let mut plugin = P::create(audio_master);
        let effect_ptr = {
            let effect = plugin.get_aeffect();
            effect as *mut AEffect
        };
        // Set the object pointer after getting the effect
        unsafe {
            (*effect_ptr).set_object(&mut plugin as *mut P as *mut c_void);
        }
        effect_ptr
    }
    entry_wrapper::<P>
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_plugin_descriptor() {
        let desc = PluginDescriptor {
            unique_id: CCONST(b'T', b'e', b's', b't'),
            version: 1000,
            name: "Test",
            vendor: "Test",
            category: VstPlugCategory::kPlugCategEffect,
            num_inputs: 2,
            num_outputs: 2,
            num_params: 1,
            num_programs: 1,
            flags: VstAEffectFlags::effFlagsCanReplacing,
            initial_delay: 0,
        };
        
        assert_eq!(desc.unique_id, CCONST(b'T', b'e', b's', b't'));
    }
}