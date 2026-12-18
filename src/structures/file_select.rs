//! VST File Selector Structures

use super::super::core::types::*;
use core::ffi::c_void;

/// File Selector Command
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstFileSelectCommand {
    kVstFileLoad = 0,
    kVstFileSave = 1,
}

/// File Type
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstFileType {
    kVstFileTypeAudio = 0,
    kVstFileTypePreset = 1,
    kVstFileTypeBank = 2,
    kVstFileTypeMidi = 3,
    kVstFileTypeProject = 4,
    kVstFileTypeVideo = 5,
    kVstFileTypeOther = 6,
}

/// File Selector Structure
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstFileSelect {
    pub command: VstInt32,              // VstFileSelectCommand
    pub reserved: VstInt32,             // Reserved for future use
    pub num_files: VstInt32,            // Number of files to return
    pub file_paths: *mut *mut u8,       // Array of file paths (char*)
    pub file_types: *mut VstInt32,      // Array of file types (VstFileType)
    pub title: *mut u8,                 // Dialog title
    pub initial_path: *mut u8,          // Initial directory path
    pub initial_file: *mut u8,          // Initial file name
    pub max_path_size: VstInt32,        // Maximum path size
    pub host_owned: *mut c_void,        // Host private data
}

impl VstFileSelect {
    pub fn new() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_file_select() {
        let select = VstFileSelect::new();
        assert_eq!(select.command, 0);
        assert!(select.file_paths.is_null());
    }
}