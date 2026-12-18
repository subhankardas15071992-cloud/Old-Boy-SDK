//! VST Offline Processing Structures

use super::super::core::types::*;
use core::ffi::c_void;

/// Offline Task Description
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstOfflineTask {
    pub process_name: [u8; 96],           // Set by plugin
    
    // Audio access
    pub read_position: f64,               // Set by plugin/Host
    pub write_position: f64,              // Set by plugin/Host
    pub read_count: VstInt32,             // Set by plugin/Host
    pub write_count: VstInt32,            // Set by plugin
    pub size_input_buffer: VstInt32,      // Set by Host
    pub size_output_buffer: VstInt32,     // Set by Host
    pub input_buffer: *mut c_void,        // Set by Host
    pub output_buffer: *mut c_void,       // Set by Host
    pub position_to_process_from: f64,    // Set by Host
    pub num_frames_to_process: f64,       // Set by Host
    pub max_frames_to_write: f64,         // Set by plugin
    
    // Other data access
    pub extra_buffer: *mut c_void,        // Set by plugin
    pub value: VstInt32,                  // Set by Host or plugin
    pub index: VstInt32,                  // Set by Host or plugin
    
    // File attributes
    pub num_frames_in_source_file: f64,   // Set by Host
    pub source_sample_rate: f64,          // Set by Host or plugin
    pub destination_sample_rate: f64,     // Set by Host or plugin
    pub num_source_channels: VstInt32,    // Set by Host or plugin
    pub num_destination_channels: VstInt32, // Set by Host or plugin
    pub source_format: VstInt32,          // Set by Host
    pub destination_format: VstInt32,     // Set by plugin
    pub output_text: [u8; 512],           // Set by plugin or Host
    
    // Progress notification
    pub progress: f64,                    // Set by plugin
    pub progress_mode: VstInt32,          // Reserved for future use
    pub progress_text: [u8; 100],         // Set by plugin
    
    pub flags: VstInt32,                  // VstOfflineTaskFlags
    pub return_value: VstInt32,           // Reserved for future use
    pub host_owned: *mut c_void,          // Set by Host
    pub plug_owned: *mut c_void,          // Set by plugin
    
    pub future: [u8; 1024],               // Reserved for future use
}

impl VstOfflineTask {
    pub fn new() -> Self {
        unsafe { core::mem::zeroed() }
    }
    
    pub fn is_new_file(&self) -> bool {
        (self.flags & VstOfflineTaskFlags::kVstOfflineNewFile.bits()) != 0
    }
    
    pub fn has_invalid_parameter(&self) -> bool {
        (self.flags & VstOfflineTaskFlags::kVstOfflineUnvalidParameter.bits()) != 0
    }
    
    pub fn set_plugin_error(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflinePlugError.bits();
    }
    
    pub fn set_interleaved(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflineInterleavedAudio.bits();
    }
    
    pub fn set_temp_output(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflineTempOutputFile.bits();
    }
    
    pub fn set_float_output(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflineFloatOutputFile.bits();
    }
    
    pub fn set_random_write(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflineRandomWrite.bits();
    }
    
    pub fn set_stretch(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflineStretch.bits();
    }
    
    pub fn set_no_thread(&mut self) {
        self.flags |= VstOfflineTaskFlags::kVstOfflineNoThread.bits();
    }
}

/// Offline Option (passed to offlineRead/offlineWrite)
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

/// Audio File Structure (passed to offlineNotify and offlineStart)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstAudioFile {
    pub flags: VstInt32,                  // VstAudioFileFlags
    pub host_owned: *mut c_void,          // Host private data
    pub plug_owned: *mut c_void,          // Plugin private data
    pub name: [u8; 100],                  // File title (kVstMaxFileNameLen)
    pub unique_id: VstInt32,              // Uniquely identify file during session
    pub sample_rate: f64,                 // File sample rate
    pub num_channels: VstInt32,           // Number of channels
    pub num_frames: f64,                  // Number of frames in file
    pub format: VstInt32,                 // Reserved for future use
    pub edit_cursor_position: f64,        // -1 if no cursor
    pub selection_start: f64,             // First selected frame, or -1
    pub selection_size: f64,              // Number of frames in selection, or 0
    pub selected_channels_mask: VstInt32, // 1 bit per channel
    pub num_markers: VstInt32,            // Number of markers
    pub time_ruler_unit: VstInt32,        // Time ruler unit
    pub time_ruler_offset: f64,           // Time ruler offset
    pub tempo: f64,                       // BPM
    pub time_sig_numerator: VstInt32,     // Time signature numerator
    pub time_sig_denominator: VstInt32,   // Time signature denominator
    pub ticks_per_black_note: VstInt32,   // Resolution
    pub smpte_frame_rate: VstInt32,       // SMPTE rate
    pub future: [u8; 64],                 // Reserved for future use
}

impl VstAudioFile {
    pub fn new() -> Self {
        unsafe { core::mem::zeroed() }
    }
    
    pub fn is_read_only(&self) -> bool {
        (self.flags & VstAudioFileFlags::kVstOfflineReadOnly.bits()) != 0
    }
    
    pub fn no_rate_conversion(&self) -> bool {
        (self.flags & VstAudioFileFlags::kVstOfflineNoRateConversion.bits()) != 0
    }
    
    pub fn no_channel_change(&self) -> bool {
        (self.flags & VstAudioFileFlags::kVstOfflineNoChannelChange.bits()) != 0
    }
    
    pub fn can_process_selection(&self) -> bool {
        (self.flags & VstAudioFileFlags::kVstOfflineCanProcessSelection.bits()) != 0
    }
    
    pub fn no_crossfade(&self) -> bool {
        (self.flags & VstAudioFileFlags::kVstOfflineNoCrossfade.bits()) != 0
    }
    
    pub fn want_read(&self) -> bool {
        (self.flags & VstAudioFileFlags::kVstOfflineWantRead.bits()) != 0
    }
}

/// Variable I/O for Offline Processing
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstVariableIo {
    pub inputs: *mut *mut f32,                    // Input audio buffers
    pub outputs: *mut *mut f32,                   // Output audio buffers
    pub num_samples_input: VstInt32,              // Number of incoming samples
    pub num_samples_output: VstInt32,             // Number of outgoing samples
    pub num_samples_input_processed: *mut VstInt32,  // Samples actually processed of input
    pub num_samples_output_processed: *mut VstInt32, // Samples actually processed of output
}

impl VstVariableIo {
    pub fn new() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_offline_task() {
        let mut task = VstOfflineTask::new();
        task.set_plugin_error();
        task.set_interleaved();
        
        assert!((task.flags & VstOfflineTaskFlags::kVstOfflinePlugError.bits()) != 0);
        assert!((task.flags & VstOfflineTaskFlags::kVstOfflineInterleavedAudio.bits()) != 0);
    }
    
    #[test]
    fn test_audio_file() {
        let file = VstAudioFile::new();
        assert!(!file.is_read_only());
        assert!(!file.can_process_selection());
    }
    
    #[test]
    fn test_variable_io() {
        let io = VstVariableIo::new();
        assert!(io.inputs.is_null());
        assert!(io.outputs.is_null());
    }
}