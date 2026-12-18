//! VST Time Info Structures

use super::super::core::types::*;

/// Time information structure (returned by audioMasterGetTime)
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VstTimeInfo {
    pub sample_pos: f64,              // Current position in audio samples (always valid)
    pub sample_rate: f64,             // Current sample rate in Hz (always valid)
    pub nano_seconds: f64,            // System time in nanoseconds
    pub ppq_pos: f64,                 // Musical position in quarter notes
    pub tempo: f64,                   // Current tempo in BPM
    pub bar_start_pos: f64,           // Last bar start position in quarter notes
    pub cycle_start_pos: f64,         // Cycle start (left locator) in quarter notes
    pub cycle_end_pos: f64,           // Cycle end (right locator) in quarter notes
    pub time_sig_numerator: VstInt32, // Time signature numerator
    pub time_sig_denominator: VstInt32, // Time signature denominator
    pub smpte_offset: VstInt32,       // SMPTE offset in subframes (1/80 frame)
    pub smpte_frame_rate: VstInt32,   // SMPTE frame rate (VstSmpteFrameRate)
    pub samples_to_next_clock: VstInt32, // MIDI clock resolution (24 ppq), can be negative
    pub flags: VstInt32,              // VstTimeInfoFlags
}

impl VstTimeInfo {
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Check if transport is playing
    pub fn is_playing(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstTransportPlaying.bits()) != 0
    }
    
    /// Check if transport state changed
    pub fn transport_changed(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstTransportChanged.bits()) != 0
    }
    
    /// Check if cycle is active
    pub fn cycle_active(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstTransportCycleActive.bits()) != 0
    }
    
    /// Check if recording
    pub fn is_recording(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstTransportRecording.bits()) != 0
    }
    
    /// Check if automation writing
    pub fn automation_writing(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstAutomationWriting.bits()) != 0
    }
    
    /// Check if automation reading
    pub fn automation_reading(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstAutomationReading.bits()) != 0
    }
    
    /// Check if sample position is valid
    pub fn sample_pos_valid(&self) -> bool {
        true // Always valid per spec
    }
    
    /// Check if PPQ position is valid
    pub fn ppq_pos_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstPpqPosValid.bits()) != 0
    }
    
    /// Check if tempo is valid
    pub fn tempo_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstTempoValid.bits()) != 0
    }
    
    /// Check if bar position is valid
    pub fn bars_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstBarsValid.bits()) != 0
    }
    
    /// Check if cycle positions are valid
    pub fn cycle_pos_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstCyclePosValid.bits()) != 0
    }
    
    /// Check if time signature is valid
    pub fn time_sig_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstTimeSigValid.bits()) != 0
    }
    
    /// Check if SMPTE is valid
    pub fn smpte_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstSmpteValid.bits()) != 0
    }
    
    /// Check if MIDI clock is valid
    pub fn clock_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstClockValid.bits()) != 0
    }
    
    /// Check if nanoseconds is valid
    pub fn nanos_valid(&self) -> bool {
        (self.flags & VstTimeInfoFlags::kVstNanosValid.bits()) != 0
    }
    
    /// Get time signature as tuple (numerator, denominator)
    pub fn time_signature(&self) -> Option<(VstInt32, VstInt32)> {
        if self.time_sig_valid() {
            Some((self.time_sig_numerator, self.time_sig_denominator))
        } else {
            None
        }
    }
    
    /// Calculate samples per quarter note at current tempo
    pub fn samples_per_quarter(&self) -> f64 {
        if self.sample_rate > 0.0 && self.tempo > 0.0 {
            (60.0 / self.tempo) * self.sample_rate
        } else {
            0.0
        }
    }
    
    /// Convert PPQ position to sample position
    pub fn ppq_to_samples(&self, ppq: f64) -> f64 {
        if let Some(bar_start) = self.bar_start_pos_valid() {
            let samples_per_quarter = self.samples_per_quarter();
            (ppq - bar_start) * samples_per_quarter + self.sample_pos
        } else {
            0.0
        }
    }
    
    fn bar_start_pos_valid(&self) -> Option<f64> {
        if self.bars_valid() {
            Some(self.bar_start_pos)
        } else {
            None
        }
    }
}

/// Request filter for getTimeInfo
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeInfoFilter {
    pub transport_changed: bool,
    pub transport_playing: bool,
    pub transport_cycle: bool,
    pub transport_recording: bool,
    pub automation_writing: bool,
    pub automation_reading: bool,
    pub nanos: bool,
    pub ppq_pos: bool,
    pub tempo: bool,
    pub bars: bool,
    pub cycle_pos: bool,
    pub time_sig: bool,
    pub smpte: bool,
    pub clock: bool,
}

impl TimeInfoFilter {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn all() -> Self {
        Self {
            transport_changed: true,
            transport_playing: true,
            transport_cycle: true,
            transport_recording: true,
            automation_writing: true,
            automation_reading: true,
            nanos: true,
            ppq_pos: true,
            tempo: true,
            bars: true,
            cycle_pos: true,
            time_sig: true,
            smpte: true,
            clock: true,
        }
    }
    
    pub fn to_flags(&self) -> VstInt32 {
        let mut flags = 0;
        if self.transport_changed { flags |= VstTimeInfoFlags::kVstTransportChanged.bits(); }
        if self.transport_playing { flags |= VstTimeInfoFlags::kVstTransportPlaying.bits(); }
        if self.transport_cycle { flags |= VstTimeInfoFlags::kVstTransportCycleActive.bits(); }
        if self.transport_recording { flags |= VstTimeInfoFlags::kVstTransportRecording.bits(); }
        if self.automation_writing { flags |= VstTimeInfoFlags::kVstAutomationWriting.bits(); }
        if self.automation_reading { flags |= VstTimeInfoFlags::kVstAutomationReading.bits(); }
        if self.nanos { flags |= VstTimeInfoFlags::kVstNanosValid.bits(); }
        if self.ppq_pos { flags |= VstTimeInfoFlags::kVstPpqPosValid.bits(); }
        if self.tempo { flags |= VstTimeInfoFlags::kVstTempoValid.bits(); }
        if self.bars { flags |= VstTimeInfoFlags::kVstBarsValid.bits(); }
        if self.cycle_pos { flags |= VstTimeInfoFlags::kVstCyclePosValid.bits(); }
        if self.time_sig { flags |= VstTimeInfoFlags::kVstTimeSigValid.bits(); }
        if self.smpte { flags |= VstTimeInfoFlags::kVstSmpteValid.bits(); }
        if self.clock { flags |= VstTimeInfoFlags::kVstClockValid.bits(); }
        flags
    }
}

impl From<TimeInfoFilter> for VstInt32 {
    fn from(filter: TimeInfoFilter) -> Self {
        filter.to_flags()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_time_info_default() {
        let info = VstTimeInfo::new();
        assert_eq!(info.sample_pos, 0.0);
        assert_eq!(info.sample_rate, 0.0);
        assert!(!info.is_playing());
        assert!(!info.tempo_valid());
    }
    
    #[test]
    fn test_time_info_flags() {
        let mut info = VstTimeInfo::new();
        info.flags = VstTimeInfoFlags::kVstTransportPlaying.bits() 
            | VstTimeInfoFlags::kVstTempoValid.bits()
            | VstTimeInfoFlags::kVstPpqPosValid.bits();
        info.tempo = 120.0;
        info.ppq_pos = 48.0;
        info.sample_rate = 48000.0;
        
        assert!(info.is_playing());
        assert!(info.tempo_valid());
        assert!(info.ppq_pos_valid());
        assert_eq!(info.tempo, 120.0);
        assert_eq!(info.samples_per_quarter(), 24000.0);
    }
    
    #[test]
    fn test_time_info_filter() {
        let filter = TimeInfoFilter::all();
        let flags: VstInt32 = filter.into();
        assert!(flags & VstTimeInfoFlags::kVstTransportPlaying.bits() != 0);
        assert!(flags & VstTimeInfoFlags::kVstTempoValid.bits() != 0);
    }
}