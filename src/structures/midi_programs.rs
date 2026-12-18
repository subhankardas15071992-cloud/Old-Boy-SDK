//! VST MIDI Program Structures

use super::super::core::types::*;

/// MIDI Program Name
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MidiProgramName {
    pub this_program_index: VstInt32,    // 0 or greater: fill struct for this program index
    pub name: [u8; 64],                  // Program name
    pub midi_program: i8,                // -1: off, 0-127
    pub midi_bank_msb: i8,               // -1: off, 0-127
    pub midi_bank_lsb: i8,               // -1: off, 0-127
    pub reserved: u8,                    // Zero
    pub parent_category_index: VstInt32, // -1: no parent category
    pub flags: VstInt32,                 // VstMidiProgramNameFlags
}

impl Default for MidiProgramName {
    fn default() -> Self {
        Self {
            this_program_index: 0,
            name: [0; 64],
            midi_program: -1,
            midi_bank_msb: -1,
            midi_bank_lsb: -1,
            reserved: 0,
            parent_category_index: -1,
            flags: 0,
        }
    }
}

impl MidiProgramName {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_program(mut self, index: VstInt32, name: &str, program: i8, bank_msb: i8, bank_lsb: i8) -> Self {
        self.this_program_index = index;
        super::super::core::types::vst_strncpy(&mut self.name, name.as_bytes());
        self.midi_program = program;
        self.midi_bank_msb = bank_msb;
        self.midi_bank_lsb = bank_lsb;
        self
    }
    
    pub fn is_omni(&self) -> bool {
        (self.flags & VstMidiProgramNameFlags::kMidiIsOmni.bits()) != 0
    }
}

/// MIDI Program Category
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MidiProgramCategory {
    pub this_category_index: VstInt32,    // 0 or greater: fill struct for this category index
    pub name: [u8; 64],                   // Category name
    pub parent_category_index: VstInt32,  // -1: no parent category
    pub flags: VstInt32,                  // Reserved (0)
}

impl Default for MidiProgramCategory {
    fn default() -> Self {
        Self {
            this_category_index: 0,
            name: [0; 64],
            parent_category_index: -1,
            flags: 0,
        }
    }
}

impl MidiProgramCategory {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_category(mut self, index: VstInt32, name: &str) -> Self {
        self.this_category_index = index;
        super::super::core::types::vst_strncpy(&mut self.name, name.as_bytes());
        self
    }
}

/// MIDI Key Name
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MidiKeyName {
    pub this_program_index: VstInt32,    // 0 or greater: fill struct for this program index
    pub this_key_number: VstInt32,       // 0-127: fill struct for this key number
    pub key_name: [u8; 64],              // Key name (empty = standard name)
    pub reserved: VstInt32,              // Zero
    pub flags: VstInt32,                 // Reserved (0)
}

impl Default for MidiKeyName {
    fn default() -> Self {
        Self {
            this_program_index: 0,
            this_key_number: 0,
            key_name: [0; 64],
            reserved: 0,
            flags: 0,
        }
    }
}

impl MidiKeyName {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_key(mut self, program_index: VstInt32, key_number: VstInt32, name: &str) -> Self {
        self.this_program_index = program_index;
        self.this_key_number = key_number;
        super::super::core::types::vst_strncpy(&mut self.key_name, name.as_bytes());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_midi_program_name() {
        let prog = MidiProgramName::new()
            .with_program(0, "Grand Piano", 0, 0, 0);
        
        assert_eq!(prog.this_program_index, 0);
        assert_eq!(prog.midi_program, 0);
        assert_eq!(prog.midi_bank_msb, 0);
        assert_eq!(prog.midi_bank_lsb, 0);
    }
    
    #[test]
    fn test_midi_program_category() {
        let cat = MidiProgramCategory::new()
            .with_category(0, "Pianos");
        
        assert_eq!(cat.this_category_index, 0);
        assert_eq!(cat.parent_category_index, -1);
    }
    
    #[test]
    fn test_midi_key_name() {
        let key = MidiKeyName::new()
            .with_key(0, 60, "Middle C");
        
        assert_eq!(key.this_program_index, 0);
        assert_eq!(key.this_key_number, 60);
    }
}