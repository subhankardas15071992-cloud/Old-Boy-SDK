//! Host Callback Implementation (audioMasterCallback)

use super::super::core::types::*;
use super::super::core::aeffect::AEffect;
use super::super::structures::*;
use core::ffi::c_void;

/// Host callback trait - implement this for your host
pub trait HostCallback {
    /// Called when plugin automates a parameter
    fn automate(&mut self, effect: *mut AEffect, index: VstInt32, value: f32) -> VstIntPtr;
    
    /// Get host VST version
    fn version(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get current unique ID (for shell plugins)
    fn current_id(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Idle call
    fn idle(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Check if pin is connected
    fn pin_connected(&mut self, effect: *mut AEffect, index: VstInt32, is_output: VstInt32) -> VstIntPtr;
    
    // VST 2.x extensions
    
    /// Get time info
    fn get_time(&mut self, effect: *mut AEffect, filter: VstInt32) -> *mut VstTimeInfo;
    
    /// Process events from plugin
    fn process_events(&mut self, effect: *mut AEffect, events: *mut VstEvents) -> VstIntPtr;
    
    /// IO configuration changed
    fn io_changed(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Size editor window
    fn size_window(&mut self, effect: *mut AEffect, width: VstInt32, height: VstInt32) -> VstIntPtr;
    
    /// Get sample rate
    fn get_sample_rate(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get block size
    fn get_block_size(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get input latency
    fn get_input_latency(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get output latency
    fn get_output_latency(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get current process level
    fn get_current_process_level(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get automation state
    fn get_automation_state(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Offline processing start
    fn offline_start(&mut self, effect: *mut AEffect, audio_files: *mut VstAudioFile, num_files: VstInt32, num_new_files: VstInt32) -> VstIntPtr;
    
    /// Offline read
    fn offline_read(&mut self, effect: *mut AEffect, task: *mut VstOfflineTask, option: VstInt32, read_source: bool) -> VstIntPtr;
    
    /// Offline write
    fn offline_write(&mut self, effect: *mut AEffect, task: *mut VstOfflineTask, option: VstInt32) -> VstIntPtr;
    
    /// Get vendor string
    fn get_vendor_string(&mut self, effect: *mut AEffect, text: *mut u8) -> VstIntPtr;
    
    /// Get product string
    fn get_product_string(&mut self, effect: *mut AEffect, text: *mut u8) -> VstIntPtr;
    
    /// Get vendor version
    fn get_vendor_version(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Vendor specific
    fn vendor_specific(&mut self, effect: *mut AEffect, lArg1: VstInt32, lArg2: VstIntPtr, ptrArg: *mut c_void, floatArg: f32) -> VstIntPtr;
    
    /// Can host do
    fn can_do(&mut self, effect: *mut AEffect, text: *mut u8) -> VstIntPtr;
    
    /// Get host language
    fn get_language(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Get directory
    fn get_directory(&mut self, effect: *mut AEffect) -> *mut c_void;
    
    /// Update display
    fn update_display(&mut self, effect: *mut AEffect) -> VstIntPtr;
    
    /// Begin edit
    fn begin_edit(&mut self, effect: *mut AEffect, index: VstInt32) -> VstIntPtr;
    
    /// End edit
    fn end_edit(&mut self, effect: *mut AEffect, index: VstInt32) -> VstIntPtr;
    
    /// Open file selector
    fn open_file_selector(&mut self, effect: *mut AEffect, file_select: *mut VstFileSelect) -> VstIntPtr;
    
    /// Close file selector
    fn close_file_selector(&mut self, effect: *mut AEffect, file_select: *mut VstFileSelect) -> VstIntPtr;
}

/// Default host callback implementation (returns 0/false for everything)
pub struct DefaultHostCallback;

impl HostCallback for DefaultHostCallback {
    fn automate(&mut self, _effect: *mut AEffect, _index: VstInt32, _value: f32) -> VstIntPtr { 0 }
    fn version(&mut self, _effect: *mut AEffect) -> VstIntPtr { kVstVersion as VstIntPtr }
    fn current_id(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn idle(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn pin_connected(&mut self, _effect: *mut AEffect, _index: VstInt32, _is_output: VstInt32) -> VstIntPtr { 1 } // 1 = not connected
    fn get_time(&mut self, _effect: *mut AEffect, _filter: VstInt32) -> *mut VstTimeInfo { core::ptr::null_mut() }
    fn process_events(&mut self, _effect: *mut AEffect, _events: *mut VstEvents) -> VstIntPtr { 0 }
    fn io_changed(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn size_window(&mut self, _effect: *mut AEffect, _width: VstInt32, _height: VstInt32) -> VstIntPtr { 0 }
    fn get_sample_rate(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn get_block_size(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn get_input_latency(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn get_output_latency(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn get_current_process_level(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn get_automation_state(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn offline_start(&mut self, _effect: *mut AEffect, _audio_files: *mut VstAudioFile, _num_files: VstInt32, _num_new_files: VstInt32) -> VstIntPtr { 0 }
    fn offline_read(&mut self, _effect: *mut AEffect, _task: *mut VstOfflineTask, _option: VstInt32, _read_source: bool) -> VstIntPtr { 0 }
    fn offline_write(&mut self, _effect: *mut AEffect, _task: *mut VstOfflineTask, _option: VstInt32) -> VstIntPtr { 0 }
    fn get_vendor_string(&mut self, _effect: *mut AEffect, _text: *mut u8) -> VstIntPtr { 0 }
    fn get_product_string(&mut self, _effect: *mut AEffect, _text: *mut u8) -> VstIntPtr { 0 }
    fn get_vendor_version(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn vendor_specific(&mut self, _effect: *mut AEffect, _lArg1: VstInt32, _lArg2: VstIntPtr, _ptrArg: *mut c_void, _floatArg: f32) -> VstIntPtr { 0 }
    fn can_do(&mut self, _effect: *mut AEffect, _text: *mut u8) -> VstIntPtr { 0 }
    fn get_language(&mut self, _effect: *mut AEffect) -> VstIntPtr { VstHostLanguage::kVstLangEnglish as VstIntPtr }
    fn get_directory(&mut self, _effect: *mut AEffect) -> *mut c_void { core::ptr::null_mut() }
    fn update_display(&mut self, _effect: *mut AEffect) -> VstIntPtr { 0 }
    fn begin_edit(&mut self, _effect: *mut AEffect, _index: VstInt32) -> VstIntPtr { 0 }
    fn end_edit(&mut self, _effect: *mut AEffect, _index: VstInt32) -> VstIntPtr { 0 }
    fn open_file_selector(&mut self, _effect: *mut AEffect, _file_select: *mut VstFileSelect) -> VstIntPtr { 0 }
    fn close_file_selector(&mut self, _effect: *mut AEffect, _file_select: *mut VstFileSelect) -> VstIntPtr { 0 }
}

/// Global host callback instance
static mut HOST_CALLBACK: Option<Box<dyn HostCallback + Send>> = None;

/// Set the global host callback
pub fn set_host_callback(callback: Box<dyn HostCallback + Send>) {
    unsafe {
        HOST_CALLBACK = Some(callback);
    }
}

/// Get the global host callback
pub fn get_host_callback() -> Option<&'static mut (dyn HostCallback + Send)> {
    unsafe {
        HOST_CALLBACK.as_mut().map(|b| &mut **b)
    }
}

/// The main audioMasterCallback entry point
/// This is called by plugins to communicate with the host
pub unsafe extern "C" fn audio_master_callback(
    effect: *mut AEffect,
    opcode: VstInt32,
    index: VstInt32,
    value: VstIntPtr,
    ptr: *mut c_void,
    opt: f32,
) -> VstIntPtr {
    let callback = match get_host_callback() {
        Some(cb) => cb,
        None => return 0,
    };
    
    match opcode {
        // Base opcodes
        x if x == AudioMasterOpcodes::audioMasterAutomate as VstInt32 => {
            callback.automate(effect, index, opt)
        }
        x if x == AudioMasterOpcodes::audioMasterVersion as VstInt32 => {
            callback.version(effect)
        }
        x if x == AudioMasterOpcodes::audioMasterCurrentId as VstInt32 => {
            callback.current_id(effect)
        }
        x if x == AudioMasterOpcodes::audioMasterIdle as VstInt32 => {
            callback.idle(effect)
        }
        x if x == AudioMasterOpcodes::audioMasterPinConnected as VstInt32 => {
            callback.pin_connected(effect, index, value as VstInt32)
        }
        
        // Extended opcodes
        x if x == AudioMasterOpcodesX::audioMasterGetTime as VstInt32 => {
            callback.get_time(effect, index) as VstIntPtr
        }
        x if x == AudioMasterOpcodesX::audioMasterProcessEvents as VstInt32 => {
            callback.process_events(effect, ptr as *mut VstEvents)
        }
        x if x == AudioMasterOpcodesX::audioMasterIOChanged as VstInt32 => {
            callback.io_changed(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterSizeWindow as VstInt32 => {
            callback.size_window(effect, index, value as VstInt32)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetSampleRate as VstInt32 => {
            callback.get_sample_rate(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetBlockSize as VstInt32 => {
            callback.get_block_size(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetInputLatency as VstInt32 => {
            callback.get_input_latency(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetOutputLatency as VstInt32 => {
            callback.get_output_latency(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetCurrentProcessLevel as VstInt32 => {
            callback.get_current_process_level(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetAutomationState as VstInt32 => {
            callback.get_automation_state(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterOfflineStart as VstInt32 => {
            callback.offline_start(effect, ptr as *mut VstAudioFile, index, value as VstInt32)
        }
        x if x == AudioMasterOpcodesX::audioMasterOfflineRead as VstInt32 => {
            callback.offline_read(effect, ptr as *mut VstOfflineTask, index, value != 0)
        }
        x if x == AudioMasterOpcodesX::audioMasterOfflineWrite as VstInt32 => {
            callback.offline_write(effect, ptr as *mut VstOfflineTask, index)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetVendorString as VstInt32 => {
            callback.get_vendor_string(effect, ptr as *mut u8)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetProductString as VstInt32 => {
            callback.get_product_string(effect, ptr as *mut u8)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetVendorVersion as VstInt32 => {
            callback.get_vendor_version(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterVendorSpecific as VstInt32 => {
            callback.vendor_specific(effect, index, value, ptr, opt)
        }
        x if x == AudioMasterOpcodesX::audioMasterCanDo as VstInt32 => {
            callback.can_do(effect, ptr as *mut u8)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetLanguage as VstInt32 => {
            callback.get_language(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterGetDirectory as VstInt32 => {
            callback.get_directory(effect) as VstIntPtr
        }
        x if x == AudioMasterOpcodesX::audioMasterUpdateDisplay as VstInt32 => {
            callback.update_display(effect)
        }
        x if x == AudioMasterOpcodesX::audioMasterBeginEdit as VstInt32 => {
            callback.begin_edit(effect, index)
        }
        x if x == AudioMasterOpcodesX::audioMasterEndEdit as VstInt32 => {
            callback.end_edit(effect, index)
        }
        x if x == AudioMasterOpcodesX::audioMasterOpenFileSelector as VstInt32 => {
            callback.open_file_selector(effect, ptr as *mut VstFileSelect)
        }
        x if x == AudioMasterOpcodesX::audioMasterCloseFileSelector as VstInt32 => {
            callback.close_file_selector(effect, ptr as *mut VstFileSelect)
        }
        
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_callback() {
        let mut callback = DefaultHostCallback;
        let effect = core::ptr::null_mut();
        
        assert_eq!(callback.version(effect), kVstVersion as VstIntPtr);
        assert_eq!(callback.get_language(effect), VstHostLanguage::kVstLangEnglish as VstIntPtr);
        assert_eq!(callback.pin_connected(effect, 0, 0), 1);
    }
}