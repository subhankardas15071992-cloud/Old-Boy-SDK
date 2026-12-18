//! VST Speaker Arrangement Structures

use super::super::core::types::*;

/// Speaker Properties
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstSpeakerProperties {
    pub azimuth: f32,           // Unit: rad, range: -PI...PI, 10.0 for LFE
    pub elevation: f32,         // Unit: rad, range: -PI/2...PI/2, 10.0 for LFE
    pub radius: f32,            // Unit: meter, 0.0 for LFE
    pub reserved: f32,          // Reserved (0)
    pub name: [u8; 64],         // Speaker name
    pub speaker_type: VstInt32, // VstSpeakerType
    pub future: [u8; 28],       // Reserved for future use
}

impl Default for VstSpeakerProperties {
    fn default() -> Self {
        Self {
            azimuth: 0.0,
            elevation: 0.0,
            radius: 0.0,
            reserved: 0.0,
            name: [0; 64],
            speaker_type: 0,
            future: [0; 28],
        }
    }
}

impl VstSpeakerProperties {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_type(speaker_type: VstSpeakerType, name: &str) -> Self {
        let mut props = Self::default();
        props.speaker_type = speaker_type as VstInt32;
        super::super::core::types::vst_strncpy(&mut props.name, name.as_bytes());
        props
    }
    
    pub fn set_position(&mut self, azimuth: f32, elevation: f32, radius: f32) {
        self.azimuth = azimuth;
        self.elevation = elevation;
        self.radius = radius;
    }
    
    pub fn is_lfe(&self) -> bool {
        self.speaker_type == VstSpeakerType::kSpeakerLfe as VstInt32 ||
        self.speaker_type == VstSpeakerType::kSpeakerLfe2 as VstInt32
    }
}

/// Speaker Arrangement
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstSpeakerArrangement {
    pub arrangement_type: VstInt32,           // VstSpeakerArrangementType
    pub num_channels: VstInt32,               // Number of channels
    pub speakers: [VstSpeakerProperties; 8],  // Variable sized (up to 8)
}

impl VstSpeakerArrangement {
    pub fn new() -> Self {
        Self {
            arrangement_type: VstSpeakerArrangementType::kSpeakerArrEmpty as VstInt32,
            num_channels: 0,
            speakers: [VstSpeakerProperties::new(); 8],
        }
    }
    
    pub fn empty() -> Self {
        Self::new()
    }
    
    pub fn mono() -> Self {
        let mut arr = Self::new();
        arr.arrangement_type = VstSpeakerArrangementType::kSpeakerArrMono as VstInt32;
        arr.num_channels = 1;
        arr.speakers[0] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerM, "M");
        arr
    }
    
    pub fn stereo() -> Self {
        let mut arr = Self::new();
        arr.arrangement_type = VstSpeakerArrangementType::kSpeakerArrStereo as VstInt32;
        arr.num_channels = 2;
        arr.speakers[0] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerL, "L");
        arr.speakers[1] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerR, "R");
        // Standard stereo positions
        arr.speakers[0].set_position(-0.5 * core::f32::consts::PI, 0.0, 1.0);  // Left
        arr.speakers[1].set_position(0.5 * core::f32::consts::PI, 0.0, 1.0);   // Right
        arr
    }
    
    pub fn stereo_surround() -> Self {
        let mut arr = Self::new();
        arr.arrangement_type = VstSpeakerArrangementType::kSpeakerArrStereoSurround as VstInt32;
        arr.num_channels = 2;
        arr.speakers[0] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerLs, "Ls");
        arr.speakers[1] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerRs, "Rs");
        arr
    }
    
    pub fn _5_1() -> Self {
        let mut arr = Self::new();
        arr.arrangement_type = VstSpeakerArrangementType::kSpeakerArr51 as VstInt32;
        arr.num_channels = 6;
        arr.speakers[0] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerL, "L");
        arr.speakers[1] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerR, "R");
        arr.speakers[2] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerC, "C");
        arr.speakers[3] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerLfe, "Lfe");
        arr.speakers[4] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerLs, "Ls");
        arr.speakers[5] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerRs, "Rs");
        
        // Standard 5.1 positions (ITU-R BS.775-1)
        arr.speakers[0].set_position(-30.0_f32.to_radians(), 0.0, 1.0);    // L
        arr.speakers[1].set_position(30.0_f32.to_radians(), 0.0, 1.0);     // R
        arr.speakers[2].set_position(0.0, 0.0, 1.0);                        // C
        arr.speakers[3].set_position(0.0, 0.0, 0.0);                        // LFE
        arr.speakers[4].set_position(-110.0_f32.to_radians(), 0.0, 1.0);   // Ls
        arr.speakers[5].set_position(110.0_f32.to_radians(), 0.0, 1.0);    // Rs
        arr
    }
    
    pub fn _7_1() -> Self {
        let mut arr = Self::new();
        arr.arrangement_type = VstSpeakerArrangementType::kSpeakerArr71Cine as VstInt32;
        arr.num_channels = 8;
        arr.speakers[0] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerL, "L");
        arr.speakers[1] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerR, "R");
        arr.speakers[2] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerC, "C");
        arr.speakers[3] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerLfe, "Lfe");
        arr.speakers[4] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerLs, "Ls");
        arr.speakers[5] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerRs, "Rs");
        arr.speakers[6] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerLc, "Lc");
        arr.speakers[7] = VstSpeakerProperties::with_type(VstSpeakerType::kSpeakerRc, "Rc");
        
        // Standard 7.1 positions
        arr.speakers[0].set_position(-30.0_f32.to_radians(), 0.0, 1.0);    // L
        arr.speakers[1].set_position(30.0_f32.to_radians(), 0.0, 1.0);     // R
        arr.speakers[2].set_position(0.0, 0.0, 1.0);                        // C
        arr.speakers[3].set_position(0.0, 0.0, 0.0);                        // LFE
        arr.speakers[4].set_position(-110.0_f32.to_radians(), 0.0, 1.0);   // Ls
        arr.speakers[5].set_position(110.0_f32.to_radians(), 0.0, 1.0);    // Rs
        arr.speakers[6].set_position(-60.0_f32.to_radians(), 0.0, 1.0);    // Lc
        arr.speakers[7].set_position(60.0_f32.to_radians(), 0.0, 1.0);     // Rc
        arr
    }
    
    pub fn is_valid(&self) -> bool {
        self.num_channels > 0 && self.num_channels <= 8
    }
    
    pub fn get_channel_index(&self, speaker_type: VstSpeakerType) -> Option<usize> {
        for i in 0..self.num_channels as usize {
            if self.speakers[i].speaker_type == speaker_type as VstInt32 {
                return Some(i);
            }
        }
        None
    }
    
    pub fn channel_name(&self, index: usize) -> Option<&str> {
        if index < self.num_channels as usize {
            let name_bytes = &self.speakers[index].name;
            let end = name_bytes.iter().position(|&b| b == 0).unwrap_or(name_bytes.len());
            core::str::from_utf8(&name_bytes[..end]).ok()
        } else {
            None
        }
    }
}

/// Standard speaker arrangement factory
pub struct SpeakerArrangements;

impl SpeakerArrangements {
    pub fn get(arrangement_type: VstSpeakerArrangementType) -> VstSpeakerArrangement {
        match arrangement_type {
            VstSpeakerArrangementType::kSpeakerArrMono => VstSpeakerArrangement::mono(),
            VstSpeakerArrangementType::kSpeakerArrStereo => VstSpeakerArrangement::stereo(),
            VstSpeakerArrangementType::kSpeakerArrStereoSurround => VstSpeakerArrangement::stereo_surround(),
            VstSpeakerArrangementType::kSpeakerArr51 => VstSpeakerArrangement::_5_1(),
            VstSpeakerArrangementType::kSpeakerArr71Cine => VstSpeakerArrangement::_7_1(),
            _ => VstSpeakerArrangement::empty(),
        }
    }
    
    pub fn num_channels(arrangement_type: VstSpeakerArrangementType) -> VstInt32 {
        match arrangement_type {
            VstSpeakerArrangementType::kSpeakerArrMono => 1,
            VstSpeakerArrangementType::kSpeakerArrStereo => 2,
            VstSpeakerArrangementType::kSpeakerArrStereoSurround => 2,
            VstSpeakerArrangementType::kSpeakerArrStereoCenter => 2,
            VstSpeakerArrangementType::kSpeakerArrStereoSide => 2,
            VstSpeakerArrangementType::kSpeakerArrStereoCLfe => 2,
            VstSpeakerArrangementType::kSpeakerArr30Cine => 3,
            VstSpeakerArrangementType::kSpeakerArr30Music => 3,
            VstSpeakerArrangementType::kSpeakerArr31Cine => 4,
            VstSpeakerArrangementType::kSpeakerArr31Music => 4,
            VstSpeakerArrangementType::kSpeakerArr40Cine => 4,
            VstSpeakerArrangementType::kSpeakerArr40Music => 4,
            VstSpeakerArrangementType::kSpeakerArr41Cine => 5,
            VstSpeakerArrangementType::kSpeakerArr41Music => 5,
            VstSpeakerArrangementType::kSpeakerArr50 => 5,
            VstSpeakerArrangementType::kSpeakerArr51 => 6,
            VstSpeakerArrangementType::kSpeakerArr60Cine => 6,
            VstSpeakerArrangementType::kSpeakerArr60Music => 6,
            VstSpeakerArrangementType::kSpeakerArr61Cine => 7,
            VstSpeakerArrangementType::kSpeakerArr61Music => 7,
            VstSpeakerArrangementType::kSpeakerArr70Cine => 7,
            VstSpeakerArrangementType::kSpeakerArr70Music => 7,
            VstSpeakerArrangementType::kSpeakerArr71Cine => 8,
            VstSpeakerArrangementType::kSpeakerArr71Music => 8,
            VstSpeakerArrangementType::kSpeakerArr80Cine => 8,
            VstSpeakerArrangementType::kSpeakerArr80Music => 8,
            VstSpeakerArrangementType::kSpeakerArr81Cine => 9,
            VstSpeakerArrangementType::kSpeakerArr81Music => 9,
            VstSpeakerArrangementType::kSpeakerArr102 => 11,
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mono_arrangement() {
        let arr = VstSpeakerArrangement::mono();
        assert_eq!(arr.num_channels, 1);
        assert_eq!(arr.arrangement_type, VstSpeakerArrangementType::kSpeakerArrMono as VstInt32);
        assert_eq!(arr.channel_name(0), Some("M"));
    }
    
    #[test]
    fn test_stereo_arrangement() {
        let arr = VstSpeakerArrangement::stereo();
        assert_eq!(arr.num_channels, 2);
        assert_eq!(arr.channel_name(0), Some("L"));
        assert_eq!(arr.channel_name(1), Some("R"));
    }
    
    #[test]
    fn test_5_1_arrangement() {
        let arr = VstSpeakerArrangement::_5_1();
        assert_eq!(arr.num_channels, 6);
        assert_eq!(arr.arrangement_type, VstSpeakerArrangementType::kSpeakerArr51 as VstInt32);
        assert_eq!(arr.channel_name(0), Some("L"));
        assert_eq!(arr.channel_name(1), Some("R"));
        assert_eq!(arr.channel_name(2), Some("C"));
        assert_eq!(arr.channel_name(3), Some("Lfe"));
        assert_eq!(arr.channel_name(4), Some("Ls"));
        assert_eq!(arr.channel_name(5), Some("Rs"));
    }
    
    #[test]
    fn test_channel_index() {
        let arr = VstSpeakerArrangement::_5_1();
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerL), Some(0));
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerR), Some(1));
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerC), Some(2));
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerLfe), Some(3));
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerLs), Some(4));
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerRs), Some(5));
        assert_eq!(arr.get_channel_index(VstSpeakerType::kSpeakerM), None);
    }
    
    #[test]
    fn test_speaker_arrangements_factory() {
        let arr = SpeakerArrangements::get(VstSpeakerArrangementType::kSpeakerArrStereo);
        assert_eq!(arr.num_channels, 2);
        
        let channels = SpeakerArrangements::num_channels(VstSpeakerArrangementType::kSpeakerArr51);
        assert_eq!(channels, 6);
    }
}