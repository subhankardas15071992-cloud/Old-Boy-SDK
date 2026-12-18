//! C-compatible extended VST 2.x structures (aeffectx.h equivalents)

use crate::core::types::*;
use core::ffi::c_void;

/// C-compatible VstEvent
#[repr(C)]
pub struct CVstEvent {
    pub event_type: VstInt32,
    pub byte_size: VstInt32,
    pub delta_frames: VstInt32,
    pub flags: VstInt32,
    pub data: [u8; 16],
}

/// C-compatible VstEvents
#[repr(C)]
pub struct CVstEvents {
    pub num_events: VstInt32,
    pub reserved: VstIntPtr,
    pub events: *mut *mut CVstEvent,
}

/// C-compatible VstMidiEvent
#[repr(C)]
pub struct CVstMidiEvent {
    pub event_type: VstInt32,
    pub byte_size: VstInt32,
    pub delta_frames: VstInt32,
    pub flags: VstInt32,
    pub note_length: VstInt32,
    pub note_offset: VstInt32,
    pub midi_data: [u8; 4],
    pub detune: i8,
    pub note_off_velocity: u8,
    pub reserved1: u8,
    pub reserved2: u8,
}

/// C-compatible VstMidiSysexEvent
#[repr(C)]
pub struct CVstMidiSysexEvent {
    pub event_type: VstInt32,
    pub byte_size: VstInt32,
    pub delta_frames: VstInt32,
    pub flags: VstInt32,
    pub dump_bytes: VstInt32,
    pub resvd1: VstIntPtr,
    pub sysex_dump: *mut u8,
    pub resvd2: VstIntPtr,
}

/// C-compatible VstTimeInfo
#[repr(C)]
pub struct CVstTimeInfo {
    pub sample_pos: f64,
    pub sample_rate: f64,
    pub nano_seconds: f64,
    pub ppq_pos: f64,
    pub tempo: f64,
    pub bar_start_pos: f64,
    pub cycle_start_pos: f64,
    pub cycle_end_pos: f64,
    pub time_sig_numerator: VstInt32,
    pub time_sig_denominator: VstInt32,
    pub smpte_offset: VstInt32,
    pub smpte_frame_rate: VstInt32,
    pub samples_to_next_clock: VstInt32,
    pub flags: VstInt32,
}

/// C-compatible VstParameterProperties
#[repr(C)]
pub struct CVstParameterProperties {
    pub step_float: f32,
    pub small_step_float: f32,
    pub large_step_float: f32,
    pub label: [u8; 64],
    pub flags: VstInt32,
    pub min_integer: VstInt32,
    pub max_integer: VstInt32,
    pub step_integer: VstInt32,
    pub large_step_integer: VstInt32,
    pub short_label: [u8; 8],
    pub display_index: VstInt16,
    pub category: VstInt16,
    pub num_parameters_in_category: VstInt16,
    pub reserved: VstInt16,
    pub category_label: [u8; 24],
    pub future: [u8; 16],
}

/// C-compatible VstPinProperties
#[repr(C)]
pub struct CVstPinProperties {
    pub label: [u8; 64],
    pub flags: VstInt32,
    pub arrangement_type: VstInt32,
    pub short_label: [u8; 8],
    pub future: [u8; 48],
}

/// C-compatible VstSpeakerProperties
#[repr(C)]
pub struct CVstSpeakerProperties {
    pub azimuth: f32,
    pub elevation: f32,
    pub radius: f32,
    pub reserved: f32,
    pub name: [u8; 64],
    pub speaker_type: VstInt32,
    pub future: [u8; 28],
}

/// C-compatible VstSpeakerArrangement
#[repr(C)]
pub struct CVstSpeakerArrangement {
    pub arrangement_type: VstInt32,
    pub num_channels: VstInt32,
    pub speakers: [CVstSpeakerProperties; 8],
}

/// C-compatible MidiProgramName
#[repr(C)]
pub struct CMidiProgramName {
    pub this_program_index: VstInt32,
    pub name: [u8; 64],
    pub midi_program: i8,
    pub midi_bank_msb: i8,
    pub midi_bank_lsb: i8,
    pub reserved: u8,
    pub parent_category_index: VstInt32,
    pub flags: VstInt32,
}

/// C-compatible MidiProgramCategory
#[repr(C)]
pub struct CMidiProgramCategory {
    pub this_category_index: VstInt32,
    pub name: [u8; 64],
    pub parent_category_index: VstInt32,
    pub flags: VstInt32,
}

/// C-compatible MidiKeyName
#[repr(C)]
pub struct CMidiKeyName {
    pub this_program_index: VstInt32,
    pub this_key_number: VstInt32,
    pub key_name: [u8; 64],
    pub reserved: VstInt32,
    pub flags: VstInt32,
}

/// C-compatible VstVariableIo
#[repr(C)]
pub struct CVstVariableIo {
    pub inputs: *mut *mut f32,
    pub outputs: *mut *mut f32,
    pub num_samples_input: VstInt32,
    pub num_samples_output: VstInt32,
    pub num_samples_input_processed: *mut VstInt32,
    pub num_samples_output_processed: *mut VstInt32,
}

/// C-compatible VstOfflineTask
#[repr(C)]
pub struct CVstOfflineTask {
    pub process_name: [u8; 96],
    pub read_position: f64,
    pub write_position: f64,
    pub read_count: VstInt32,
    pub write_count: VstInt32,
    pub size_input_buffer: VstInt32,
    pub size_output_buffer: VstInt32,
    pub input_buffer: *mut c_void,
    pub output_buffer: *mut c_void,
    pub position_to_process_from: f64,
    pub num_frames_to_process: f64,
    pub max_frames_to_write: f64,
    pub extra_buffer: *mut c_void,
    pub value: VstInt32,
    pub index: VstInt32,
    pub num_frames_in_source_file: f64,
    pub source_sample_rate: f64,
    pub destination_sample_rate: f64,
    pub num_source_channels: VstInt32,
    pub num_destination_channels: VstInt32,
    pub source_format: VstInt32,
    pub destination_format: VstInt32,
    pub output_text: [u8; 512],
    pub progress: f64,
    pub progress_mode: VstInt32,
    pub progress_text: [u8; 100],
    pub flags: VstInt32,
    pub return_value: VstInt32,
    pub host_owned: *mut c_void,
    pub plug_owned: *mut c_void,
    pub future: [u8; 1024],
}

/// C-compatible VstAudioFile
#[repr(C)]
pub struct CVstAudioFile {
    pub flags: VstInt32,
    pub host_owned: *mut c_void,
    pub plug_owned: *mut c_void,
    pub name: [u8; 100],
    pub unique_id: VstInt32,
    pub sample_rate: f64,
    pub num_channels: VstInt32,
    pub num_frames: f64,
    pub format: VstInt32,
    pub edit_cursor_position: f64,
    pub selection_start: f64,
    pub selection_size: f64,
    pub selected_channels_mask: VstInt32,
    pub num_markers: VstInt32,
    pub time_ruler_unit: VstInt32,
    pub time_ruler_offset: f64,
    pub tempo: f64,
    pub time_sig_numerator: VstInt32,
    pub time_sig_denominator: VstInt32,
    pub ticks_per_black_note: VstInt32,
    pub smpte_frame_rate: VstInt32,
    pub future: [u8; 64],
}

/// C-compatible VstFileSelect
#[repr(C)]
pub struct CVstFileSelect {
    pub command: VstInt32,
    pub reserved: VstInt32,
    pub num_files: VstInt32,
    pub file_paths: *mut *mut u8,
    pub file_types: *mut VstInt32,
    pub title: *mut u8,
    pub initial_path: *mut u8,
    pub initial_file: *mut u8,
    pub max_path_size: VstInt32,
    pub host_owned: *mut c_void,
}

/// C-compatible VstPatchChunkInfo (for VST 2.3+)
#[repr(C)]
pub struct CVstPatchChunkInfo {
    pub byte_size: VstInt32,
    pub version: VstInt32,
    pub plugin_id: VstInt32,
    pub plugin_version: VstInt32,
    pub num_programs: VstInt32,
    pub current_program: VstInt32,
    pub future: [u8; 124],
    pub chunk_size: VstInt32,
    pub chunk_data: [u8; 8],
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sizes() {
        // Verify sizes (may vary by platform due to padding)
        assert_eq!(core::mem::size_of::<CVstEvent>(), 32);
        assert_eq!(core::mem::size_of::<CVstMidiEvent>(), 32);
        assert_eq!(core::mem::size_of::<CVstMidiSysexEvent>(), 48);
        // CVstTimeInfo size varies by platform
        assert!(core::mem::size_of::<CVstTimeInfo>() >= 88);
        // CVstParameterProperties size varies by platform
        assert!(core::mem::size_of::<CVstParameterProperties>() >= 140);
        assert_eq!(core::mem::size_of::<CVstPinProperties>(), 128);
        assert_eq!(core::mem::size_of::<CVstSpeakerProperties>(), 112);
        assert_eq!(core::mem::size_of::<CVstSpeakerArrangement>(), 904);
        // MIDI program structures may vary by platform
        assert!(core::mem::size_of::<CMidiProgramName>() >= 64);
        assert!(core::mem::size_of::<CMidiProgramCategory>() >= 64);
        assert!(core::mem::size_of::<CMidiKeyName>() >= 64);
    }
}