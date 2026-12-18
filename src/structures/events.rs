//! VST Events Structures

use super::super::core::types::*;
use core::ffi::c_void;

/// Generic timestamped event
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstEvent {
    pub event_type: VstInt32,      // VstEventTypes
    pub byte_size: VstInt32,       // Size of this event, excl. type and byteSize
    pub delta_frames: VstInt32,    // Sample frames related to current block start
    pub flags: VstInt32,           // Generic flags
    pub data: [u8; 16],            // Data size varies by event type
}

impl VstEvent {
    pub fn new(event_type: VstInt32, delta_frames: VstInt32) -> Self {
        Self {
            event_type,
            byte_size: core::mem::size_of::<Self>() as VstInt32 - 8,
            delta_frames,
            flags: 0,
            data: [0; 16],
        }
    }
    
    pub fn as_midi_event(&self) -> Option<&VstMidiEvent> {
        if self.event_type == VstEventTypes::kVstMidiType as VstInt32 {
            Some(unsafe { &*(self as *const VstEvent as *const VstMidiEvent) })
        } else {
            None
        }
    }
    
    pub fn as_sysex_event(&self) -> Option<&VstMidiSysexEvent> {
        if self.event_type == VstEventTypes::kVstSysExType as VstInt32 {
            Some(unsafe { &*(self as *const VstEvent as *const VstMidiSysexEvent) })
        } else {
            None
        }
    }
}

/// Block of events for current processed audio block
#[repr(C)]
#[derive(Debug)]
pub struct VstEvents {
    pub num_events: VstInt32,
    pub reserved: VstIntPtr,
    pub events: *mut *mut VstEvent,  // Variable size array
}

impl VstEvents {
    pub fn new() -> Self {
        Self {
            num_events: 0,
            reserved: 0,
            events: core::ptr::null_mut(),
        }
    }
    
    /// Get event at index (unsafe - caller must ensure bounds)
    pub unsafe fn get(&self, index: usize) -> Option<&VstEvent> {
        if index < self.num_events as usize && !self.events.is_null() {
            let event_ptr = *self.events.add(index);
            if !event_ptr.is_null() {
                Some(&*event_ptr)
            } else {
                None
            }
        } else {
            None
        }
    }
}

/// MIDI Event (cast from VstEvent)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstMidiEvent {
    pub event_type: VstInt32,       // kVstMidiType
    pub byte_size: VstInt32,        // sizeof(VstMidiEvent)
    pub delta_frames: VstInt32,     // Sample frames from block start
    pub flags: VstInt32,            // VstMidiEventFlags
    pub note_length: VstInt32,      // Note length in samples (0 if unavailable)
    pub note_offset: VstInt32,      // Offset into note (0 if unavailable)
    pub midi_data: [u8; 4],         // 1-3 MIDI bytes, midi_data[3] reserved (0)
    pub detune: i8,                 // -64 to +63 cents
    pub note_off_velocity: u8,      // Note Off Velocity [0, 127]
    pub reserved1: u8,              // Reserved (0)
    pub reserved2: u8,              // Reserved (0)
}

impl VstMidiEvent {
    pub fn new(delta_frames: VstInt32) -> Self {
        Self {
            event_type: VstEventTypes::kVstMidiType as VstInt32,
            byte_size: core::mem::size_of::<Self>() as VstInt32 - 8,
            delta_frames,
            flags: 0,
            note_length: 0,
            note_offset: 0,
            midi_data: [0, 0, 0, 0],
            detune: 0,
            note_off_velocity: 0,
            reserved1: 0,
            reserved2: 0,
        }
    }
    
    /// Create a Note On event
    pub fn note_on(delta_frames: VstInt32, channel: u8, note: u8, velocity: u8) -> Self {
        let mut event = Self::new(delta_frames);
        event.midi_data[0] = 0x90 | (channel & 0x0F);
        event.midi_data[1] = note & 0x7F;
        event.midi_data[2] = velocity & 0x7F;
        event
    }
    
    /// Create a Note Off event
    pub fn note_off(delta_frames: VstInt32, channel: u8, note: u8, velocity: u8) -> Self {
        let mut event = Self::new(delta_frames);
        event.midi_data[0] = 0x80 | (channel & 0x0F);
        event.midi_data[1] = note & 0x7F;
        event.midi_data[2] = velocity & 0x7F;
        event
    }
    
    /// Create a Control Change event
    pub fn control_change(delta_frames: VstInt32, channel: u8, controller: u8, value: u8) -> Self {
        let mut event = Self::new(delta_frames);
        event.midi_data[0] = 0xB0 | (channel & 0x0F);
        event.midi_data[1] = controller & 0x7F;
        event.midi_data[2] = value & 0x7F;
        event
    }
    
    /// Create a Program Change event
    pub fn program_change(delta_frames: VstInt32, channel: u8, program: u8) -> Self {
        let mut event = Self::new(delta_frames);
        event.midi_data[0] = 0xC0 | (channel & 0x0F);
        event.midi_data[1] = program & 0x7F;
        event
    }
    
    /// Create a Pitch Bend event
    pub fn pitch_bend(delta_frames: VstInt32, channel: u8, lsb: u8, msb: u8) -> Self {
        let mut event = Self::new(delta_frames);
        event.midi_data[0] = 0xE0 | (channel & 0x0F);
        event.midi_data[1] = lsb & 0x7F;
        event.midi_data[2] = msb & 0x7F;
        event
    }
    
    /// Get the MIDI status byte
    pub fn status(&self) -> u8 {
        self.midi_data[0]
    }
    
    /// Get the MIDI channel (0-15)
    pub fn channel(&self) -> u8 {
        self.midi_data[0] & 0x0F
    }
    
    /// Get the first data byte
    pub fn data1(&self) -> u8 {
        self.midi_data[1]
    }
    
    /// Get the second data byte
    pub fn data2(&self) -> u8 {
        self.midi_data[2]
    }
    
    /// Check if this is a Note On event
    pub fn is_note_on(&self) -> bool {
        (self.midi_data[0] & 0xF0) == 0x90 && self.midi_data[2] > 0
    }
    
    /// Check if this is a Note Off event
    pub fn is_note_off(&self) -> bool {
        (self.midi_data[0] & 0xF0) == 0x80 || 
        ((self.midi_data[0] & 0xF0) == 0x90 && self.midi_data[2] == 0)
    }
    
    /// Check if this is a Control Change event
    pub fn is_control_change(&self) -> bool {
        (self.midi_data[0] & 0xF0) == 0xB0
    }
    
    /// Check if this is a Program Change event
    pub fn is_program_change(&self) -> bool {
        (self.midi_data[0] & 0xF0) == 0xC0
    }
    
    /// Check if this is a Pitch Bend event
    pub fn is_pitch_bend(&self) -> bool {
        (self.midi_data[0] & 0xF0) == 0xE0
    }
    
    /// Get pitch bend value (-8192 to +8191)
    pub fn pitch_bend_value(&self) -> i16 {
        if self.is_pitch_bend() {
            (((self.midi_data[2] as i16) << 7) | (self.midi_data[1] as i16)) - 8192
        } else {
            0
        }
    }
}

/// MIDI System Exclusive Event
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstMidiSysexEvent {
    pub event_type: VstInt32,       // kVstSysExType
    pub byte_size: VstInt32,        // sizeof(VstMidiSysexEvent)
    pub delta_frames: VstInt32,     // Sample frames from block start
    pub flags: VstInt32,            // Reserved (0)
    pub dump_bytes: VstInt32,       // Byte size of sysexDump
    pub resvd1: VstIntPtr,          // Reserved (0)
    pub sysex_dump: *mut u8,        // Sysex dump data
    pub resvd2: VstIntPtr,          // Reserved (0)
}

impl VstMidiSysexEvent {
    pub fn new(delta_frames: VstInt32, data: &[u8]) -> Self {
        Self {
            event_type: VstEventTypes::kVstSysExType as VstInt32,
            byte_size: core::mem::size_of::<Self>() as VstInt32 - 8,
            delta_frames,
            flags: 0,
            dump_bytes: data.len() as VstInt32,
            resvd1: 0,
            sysex_dump: data.as_ptr() as *mut u8,
            resvd2: 0,
        }
    }
}

/// Safe owned version of VstMidiSysexEvent
#[derive(Debug, Clone)]
pub struct OwnedMidiSysexEvent {
    pub delta_frames: VstInt32,
    pub data: Vec<u8>,
}

impl OwnedMidiSysexEvent {
    pub fn new(delta_frames: VstInt32, data: Vec<u8>) -> Self {
        Self { delta_frames, data }
    }
    
    pub fn as_vst_event(&self) -> VstMidiSysexEvent {
        VstMidiSysexEvent::new(self.delta_frames, &self.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_midi_event_creation() {
        let event = VstMidiEvent::note_on(100, 0, 60, 100);
        assert_eq!(event.delta_frames, 100);
        assert_eq!(event.midi_data[0], 0x90);
        assert_eq!(event.midi_data[1], 60);
        assert_eq!(event.midi_data[2], 100);
        assert!(event.is_note_on());
        assert!(!event.is_note_off());
    }
    
    #[test]
    fn test_note_off_velocity_zero() {
        let event = VstMidiEvent::note_on(100, 0, 60, 0);
        assert!(event.is_note_off());  // Velocity 0 = Note Off
    }
    
    #[test]
    fn test_control_change() {
        let event = VstMidiEvent::control_change(50, 1, 7, 100);
        assert!(event.is_control_change());
        assert_eq!(event.channel(), 1);
        assert_eq!(event.data1(), 7);
        assert_eq!(event.data2(), 100);
    }
    
    #[test]
    fn test_pitch_bend() {
        let event = VstMidiEvent::pitch_bend(0, 0, 0x00, 0x40);  // Center = 0
        assert!(event.is_pitch_bend());
        assert_eq!(event.pitch_bend_value(), 0);
        
        let event = VstMidiEvent::pitch_bend(0, 0, 0x00, 0x00);  // Min
        assert_eq!(event.pitch_bend_value(), -8192);
        
        let event = VstMidiEvent::pitch_bend(0, 0, 0x7F, 0x7F);  // Max
        assert_eq!(event.pitch_bend_value(), 8191);
    }
    
    #[test]
    fn test_vst_events() {
        let events = VstEvents::new();
        assert_eq!(events.num_events, 0);
    }
}