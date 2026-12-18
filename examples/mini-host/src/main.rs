//! Mini Host Example
//!
//! Demonstrates loading and using a VST plugin with Old Boy SDK

use old_boy_sdk::prelude::*;
use std::env;
use std::ffi::CString;

struct MiniHost {
    sample_rate: f32,
    block_size: i32,
}

impl MiniHost {
    fn new() -> Self {
        Self {
            sample_rate: 48000.0,
            block_size: 512,
        }
    }
}

impl HostCallback for MiniHost {
    fn automate(&mut self, _effect: *mut AEffect, index: VstInt32, value: f32) -> VstIntPtr {
        println!("Parameter {} automated to {}", index, value);
        1
    }
    
    fn version(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        kVstVersion as VstIntPtr
    }
    
    fn current_id(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        0
    }
    
    fn idle(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        0
    }
    
    fn pin_connected(&mut self, _effect: *mut AEffect, index: VstInt32, is_output: VstInt32) -> VstIntPtr {
        // All pins connected
        0
    }
    
    fn get_time(&mut self, _effect: *mut AEffect, _filter: VstInt32) -> *mut VstTimeInfo {
        core::ptr::null_mut()
    }
    
    fn process_events(&mut self, _effect: *mut AEffect, _events: *mut VstEvents) -> VstIntPtr {
        0
    }
    
    fn io_changed(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        0
    }
    
    fn size_window(&mut self, _effect: *mut AEffect, width: VstInt32, height: VstInt32) -> VstIntPtr {
        println!("Resize window to {}x{}", width, height);
        1
    }
    
    fn get_sample_rate(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        self.sample_rate as VstIntPtr
    }
    
    fn get_block_size(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        self.block_size as VstIntPtr
    }
    
    fn get_input_latency(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        0
    }
    
    fn get_output_latency(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        0
    }
    
    fn get_current_process_level(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        VstProcessLevels::kVstProcessLevelUser as VstIntPtr
    }
    
    fn get_automation_state(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        VstAutomationStates::kVstAutomationOff as VstIntPtr
    }
    
    fn offline_start(&mut self, _effect: *mut AEffect, _audio_files: *mut VstAudioFile, _num_files: VstInt32, _num_new_files: VstInt32) -> VstIntPtr {
        0
    }
    
    fn offline_read(&mut self, _effect: *mut AEffect, _task: *mut VstOfflineTask, _option: VstInt32, _read_source: bool) -> VstIntPtr {
        0
    }
    
    fn offline_write(&mut self, _effect: *mut AEffect, _task: *mut VstOfflineTask, _option: VstInt32) -> VstIntPtr {
        0
    }
    
    fn get_vendor_string(&mut self, _effect: *mut AEffect, text: *mut u8) -> VstIntPtr {
        unsafe {
            vst_strncpy(&mut *core::slice::from_raw_parts_mut(text, 64), b"Mini Host");
        }
        1
    }
    
    fn get_product_string(&mut self, _effect: *mut AEffect, text: *mut u8) -> VstIntPtr {
        unsafe {
            vst_strncpy(&mut *core::slice::from_raw_parts_mut(text, 64), b"Mini Host Example");
        }
        1
    }
    
    fn get_vendor_version(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        1000
    }
    
    fn vendor_specific(&mut self, _effect: *mut AEffect, _l_arg1: VstInt32, _l_arg2: VstIntPtr, _ptr_arg: *mut c_void, _float_arg: f32) -> VstIntPtr {
        0
    }
    
    fn can_do(&mut self, _effect: *mut AEffect, text: *mut u8) -> VstIntPtr {
        let text = unsafe { CStr::from_ptr(text as *const i8).to_bytes() };
        if text == b"sendVstEvents" || text == b"sendVstMidiEvent" || text == b"sendVstTimeInfo" {
            1
        } else {
            0
        }
    }
    
    fn get_language(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        VstHostLanguage::kVstLangEnglish as VstIntPtr
    }
    
    fn get_directory(&mut self, _effect: *mut AEffect) -> *mut c_void {
        core::ptr::null_mut()
    }
    
    fn update_display(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        1
    }
    
    fn begin_edit(&mut self, _effect: *mut AEffect, index: VstInt32) -> VstIntPtr {
        println!("Begin edit parameter {}", index);
        1
    }
    
    fn end_edit(&mut self, _effect: *mut AEffect, index: VstInt32) -> VstIntPtr {
        println!("End edit parameter {}", index);
        1
    }
    
    fn open_file_selector(&mut self, _effect: *mut AEffect, _file_select: *mut VstFileSelect) -> VstIntPtr {
        0
    }
    
    fn close_file_selector(&mut self, _effect: *mut AEffect, _file_select: *mut VstFileSelect) -> VstIntPtr {
        0
    }
}

use std::ffi::CStr;

fn main() -> anyhow::Result<()> {
    // Set up host callback
    let host = Box::new(MiniHost::new());
    set_host_callback(host);
    
    // Get plugin path from command line
    let args: Vec<String> = env::args().collect();
    let plugin_path = args.get(1).expect("Usage: mini-host <plugin-path>");
    
    println!("Loading plugin: {}", plugin_path);
    
    // Load plugin
    let mut plugin = Plugin::load(plugin_path, audio_master_callback)?;
    
    println!("Plugin loaded successfully!");
    println!("Name: {}", plugin.effect_name());
    println!("Vendor: {}", plugin.vendor_string());
    println!("Product: {}", plugin.product_string());
    println!("Version: {}", plugin.vendor_version());
    println!("Unique ID: 0x{:08X}", plugin.info().unique_id);
    println!("Inputs: {}", plugin.info().num_inputs);
    println!("Outputs: {}", plugin.info().num_outputs);
    println!("Programs: {}", plugin.info().num_programs);
    println!("Parameters: {}", plugin.info().num_params);
    println!("Flags: 0x{:08X}", plugin.info().flags);
    println!("Initial Delay: {}", plugin.info().initial_delay);
    
    // Initialize plugin
    plugin.open();
    plugin.set_sample_rate(48000.0);
    plugin.set_block_size(512);
    
    // List programs
    println!("\nPrograms:");
    for i in 0..plugin.info().num_programs {
        println!("  {}: {}", i, plugin.program_name(i));
    }
    
    // List parameters
    println!("\nParameters:");
    for i in 0..plugin.info().num_params {
        println!("  {}: {} [{}] = {}",
            i,
            plugin.param_name(i),
            plugin.param_label(i),
            plugin.param_display(i)
        );
    }
    
    // Check can-do
    println!("\nCan-do:");
    for feature in ["receiveVstEvents", "receiveVstMidiEvent", "midiProgramNames", "sendVstEvents"] {
        let result = plugin.can_do(feature);
        match result {
            1 => println!("  {}: YES", feature),
            0 => println!("  {}: Don't know", feature),
            -1 => println!("  {}: NO", feature),
            _ => println!("  {}: {}", feature, result),
        }
    }
    
    // Process some audio
    println!("\nProcessing audio...");
    let mut inputs = vec![vec![0.0f32; 512]; 2];
    let mut outputs = vec![vec![0.0f32; 512]; 2];
    
    // Generate test signal (sine wave)
    for i in 0..512 {
        inputs[0][i] = (i as f32 * 0.1).sin() * 0.5;
        inputs[1][i] = (i as f32 * 0.1).sin() * 0.5;
    }
    
    plugin.resume();
    
    unsafe {
        let in_ptrs: Vec<*mut f32> = inputs.iter_mut().map(|v| v.as_mut_ptr()).collect();
        let out_ptrs: Vec<*mut f32> = outputs.iter_mut().map(|v| v.as_mut_ptr()).collect();
        
        plugin.process_replacing(in_ptrs.as_ptr() as *mut *mut f32, out_ptrs.as_ptr() as *mut *mut f32, 512);
    }
    
    plugin.suspend();
    
    // Print first few output samples
    println!("Output samples (first 10):");
    for i in 0..10 {
        println!("  [{}] L={:.6} R={:.6}", i, outputs[0][i], outputs[1][i]);
    }
    
    // Close plugin
    plugin.close();
    
    println!("\nDone!");
    Ok(())
}