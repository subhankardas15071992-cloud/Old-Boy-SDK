//! Integration Tests for Old Boy SDK

#[cfg(test)]
mod tests {
    use super::super::*;
    use core::ffi::c_void;
    
    #[test]
    fn test_aeffect_basic() {
        let mut effect = AEffect::new();
        assert!(effect.is_valid());
        assert_eq!(effect.magic, kEffectMagic);
        assert_eq!(effect.numInputs, 1);
        assert_eq!(effect.numOutputs, 2);
        assert_eq!(effect.uniqueID, CCONST(b'N', b'o', b'E', b'f'));
        assert_eq!(effect.version, 1);
    }
    
    #[test]
    fn test_aeffect_flags() {
        let mut effect = AEffect::new();
        effect.add_flags(VstAEffectFlags::effFlagsHasEditor);
        effect.add_flags(VstAEffectFlags::effFlagsCanReplacing);
        effect.add_flags(VstAEffectFlags::effFlagsIsSynth);
        
        assert!(effect.has_flag(VstAEffectFlags::effFlagsHasEditor));
        assert!(effect.has_flag(VstAEffectFlags::effFlagsCanReplacing));
        assert!(effect.has_flag(VstAEffectFlags::effFlagsIsSynth));
        assert!(!effect.has_flag(VstAEffectFlags::effFlagsProgramChunks));
    }
    
    #[test]
    fn test_midi_events() {
        let note_on = VstMidiEvent::note_on(100, 0, 60, 100);
        assert!(note_on.is_note_on());
        assert!(!note_on.is_note_off());
        assert_eq!(note_on.channel(), 0);
        assert_eq!(note_on.data1(), 60);
        assert_eq!(note_on.data2(), 100);
        
        let note_off = VstMidiEvent::note_off(200, 0, 60, 64);
        assert!(note_off.is_note_off());
        assert!(!note_off.is_note_on());
        
        let cc = VstMidiEvent::control_change(50, 1, 7, 100);
        assert!(cc.is_control_change());
        assert_eq!(cc.channel(), 1);
        assert_eq!(cc.data1(), 7);
        assert_eq!(cc.data2(), 100);
        
        let pb = VstMidiEvent::pitch_bend(0, 0, 0x00, 0x40);
        assert!(pb.is_pitch_bend());
        assert_eq!(pb.pitch_bend_value(), 0);
    }
    
    #[test]
    fn test_time_info() {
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
        assert_eq!(info.samples_per_quarter(), 24000.0);
    }
    
    #[test]
    fn test_speaker_arrangements() {
        let mono = VstSpeakerArrangement::mono();
        assert_eq!(mono.num_channels, 1);
        assert_eq!(mono.channel_name(0), Some("M"));
        
        let stereo = VstSpeakerArrangement::stereo();
        assert_eq!(stereo.num_channels, 2);
        assert_eq!(stereo.channel_name(0), Some("L"));
        assert_eq!(stereo.channel_name(1), Some("R"));
        
        let surround51 = VstSpeakerArrangement::_5_1();
        assert_eq!(surround51.num_channels, 6);
        assert_eq!(surround51.get_channel_index(VstSpeakerType::kSpeakerL), Some(0));
        assert_eq!(surround51.get_channel_index(VstSpeakerType::kSpeakerC), Some(2));
        assert_eq!(surround51.get_channel_index(VstSpeakerType::kSpeakerLfe), Some(3));
    }
    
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
    fn test_chunk_serialization() {
        let mut prog = OwnedFxProgram::new(CCONST(b'T', b'e', b's', b't'), 1000, 3);
        prog.name = "Test Program".to_string();
        prog.params = vec![0.5, 0.75, 1.0];
        
        let bytes = prog.to_bytes();
        let decoded = OwnedFxProgram::from_bytes(&bytes).unwrap();
        
        assert_eq!(decoded.fx_id, prog.fx_id);
        assert_eq!(decoded.fx_version, prog.fx_version);
        assert_eq!(decoded.name, prog.name);
        assert_eq!(decoded.params, prog.params);
    }
    
    #[test]
    fn test_string_utils() {
        let mut text = [0u8; 32];
        
        dB2string(1.0, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "0");
        
        dB2string(0.5, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap().trim_end_matches('\0');
        assert!(s.starts_with("-6"));
        
        float2string(123.456, &mut text, 32);
        let s = core::str::from_utf8(&text).unwrap().trim_end_matches('\0');
        assert!(s.starts_with("123.45"));
        
        int2string(12345, &mut text, 32);
        assert_eq!(core::str::from_utf8(&text).unwrap().trim_end_matches('\0'), "12345");
    }
    
    #[test]
    fn test_vst_strncpy() {
        let mut dst = [0u8; 32];
        vst_strncpy(&mut dst, b"Hello");
        assert_eq!(&dst[..6], b"Hello\0");
        
        vst_strncpy(&mut dst, b"World");
        assert_eq!(&dst[..6], b"World\0");
    }
    
    #[test]
    fn test_vst_strncat() {
        let mut dst = [0u8; 32];
        vst_strncpy(&mut dst, b"Hello");
        vst_strncat(&mut dst, b" World");
        assert_eq!(&dst[..12], b"Hello World\0");
    }
    
    #[test]
    fn test_ccconst() {
        assert_eq!(CCONST(b'V', b's', b't', b'P'), 0x56737450);
        assert_eq!(CCONST(b'G', b'a', b'i', b'n'), 0x4761696E);
        assert_eq!(CCONST(b'T', b'e', b's', b't'), 0x54657374);
    }
    
    #[test]
    fn test_vst_int_ptr_size() {
        assert_eq!(core::mem::size_of::<VstIntPtr>(), core::mem::size_of::<*mut c_void>());
    }
    
    #[test]
    fn test_erect() {
        let rect = ERect::new(0, 0, 400, 300);
        assert_eq!(rect.width(), 400);
        assert_eq!(rect.height(), 300);
        assert!(!rect.is_empty());
        
        let empty = ERect::new(100, 100, 50, 50);
        assert!(empty.is_empty());
    }
    
    #[test]
    fn test_host_callback() {
        let mut callback = DefaultHostCallback;
        let effect = core::ptr::null_mut();
        
        assert_eq!(callback.version(effect), kVstVersion as VstIntPtr);
        assert_eq!(callback.get_language(effect), VstHostLanguage::kVstLangEnglish as VstIntPtr);
        assert_eq!(callback.pin_connected(effect, 0, 0), 1);
    }
    
    #[test]
    fn test_time_info_filter() {
        let filter = TimeInfoFilter::all();
        let flags: VstInt32 = filter.into();
        assert!(flags & VstTimeInfoFlags::kVstTransportPlaying.bits() != 0);
        assert!(flags & VstTimeInfoFlags::kVstTempoValid.bits() != 0);
        assert!(flags & VstTimeInfoFlags::kVstPpqPosValid.bits() != 0);
    }
    
    #[test]
    fn test_offline_structures() {
        let mut task = VstOfflineTask::new();
        task.set_plugin_error();
        task.set_interleaved();
        
        assert!((task.flags & VstOfflineTaskFlags::kVstOfflinePlugError.bits()) != 0);
        assert!((task.flags & VstOfflineTaskFlags::kVstOfflineInterleavedAudio.bits()) != 0);
        
        let file = VstAudioFile::new();
        assert!(!file.is_read_only());
        assert!(!file.can_process_selection());
    }
    
    #[test]
    fn test_midi_program_structures() {
        let prog = MidiProgramName::new()
            .with_program(0, "Grand Piano", 0, 0, 0);
        
        assert_eq!(prog.this_program_index, 0);
        assert_eq!(prog.midi_program, 0);
        assert_eq!(prog.midi_bank_msb, 0);
        assert_eq!(prog.midi_bank_lsb, 0);
        
        let cat = MidiProgramCategory::new()
            .with_category(0, "Pianos");
        
        assert_eq!(cat.this_category_index, 0);
        assert_eq!(cat.parent_category_index, -1);
        
        let key = MidiKeyName::new()
            .with_key(0, 60, "Middle C");
        
        assert_eq!(key.this_program_index, 0);
        assert_eq!(key.this_key_number, 60);
    }
    
    #[test]
    fn test_pin_properties() {
        let props = VstPinProperties::new()
            .with_label("Main Output")
            .with_short_label("Main")
            .set_active(true)
            .set_stereo(true);
        
        assert!(props.is_active());
        assert!(props.is_stereo());
        assert!(!props.uses_speaker());
        
        let props2 = VstPinProperties::new()
            .with_label("Surround Out")
            .with_arrangement(VstSpeakerArrangementType::kSpeakerArr51);
        
        assert!(props2.uses_speaker());
        assert_eq!(props2.arrangement_type, VstSpeakerArrangementType::kSpeakerArr51 as VstInt32);
    }
    
    #[test]
    fn test_file_select() {
        let select = VstFileSelect::new();
        assert_eq!(select.command, 0);
        assert!(select.file_paths.is_null());
    }
}

// Property-based tests
#[cfg(all(test, feature = "std"))]
mod proptests {
    use super::super::*;
    use proptest::prelude::*;
    
    proptest! {
        #[test]
        fn test_ccconst_roundtrip(a in any::<u8>(), b in any::<u8>(), c in any::<u8>(), d in any::<u8>()) {
            let val = CCONST(a, b, c, d);
            assert_eq!((val >> 24) & 0xFF, a as VstInt32);
            assert_eq!((val >> 16) & 0xFF, b as VstInt32);
            assert_eq!((val >> 8) & 0xFF, c as VstInt32);
            assert_eq!(val & 0xFF, d as VstInt32);
        }
        
        #[test]
        fn test_dB2string_no_panic(value in -100.0f32..100.0) {
            let mut text = [0u8; 32];
            dB2string(value, &mut text, 32);
            let s = core::str::from_utf8(&text).unwrap();
            assert!(s.len() <= 32);
        }
        
        #[test]
        fn test_float2string_no_panic(value in -1e10f32..1e10) {
            let mut text = [0u8; 32];
            float2string(value, &mut text, 32);
            let s = core::str::from_utf8(&text).unwrap();
            assert!(s.len() <= 32);
        }
        
        #[test]
        fn test_int2string_no_panic(value in i32::MIN..i32::MAX) {
            let mut text = [0u8; 32];
            int2string(value, &mut text, 32);
            let s = core::str::from_utf8(&text).unwrap();
            assert!(s.len() <= 32);
        }
        
        #[test]
        fn test_vst_strncpy_no_panic(
            src in prop::collection::vec(any::<u8>(), 0..100),
            dst_size in 1..100usize
        ) {
            let mut dst = vec![0u8; dst_size];
            vst_strncpy(&mut dst, &src);
            // Should be null terminated
            assert!(dst.iter().any(|&b| b == 0) || dst[dst_size - 1] == 0);
        }
    }
}