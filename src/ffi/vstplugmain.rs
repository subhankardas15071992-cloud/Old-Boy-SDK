//! VST Plugin Main Entry Point (vstplugmain.cpp equivalent)
//!
//! This provides the standard VSTPluginMain entry point that hosts expect.

use crate::core::types::*;
use crate::core::aeffect::AEffect;
use super::aeffect::CAEffect;
use core::ffi::c_void;

/// Plugin entry point function type (must be implemented by plugin)
pub type PluginEntryProc = unsafe extern "C" fn(audioMaster: audioMasterCallback) -> *mut AEffect;

/// Global plugin entry point (set by plugin's main.rs)
static mut PLUGIN_ENTRY: Option<PluginEntryProc> = None;

/// Set the plugin entry point (called by plugin's init)
pub fn set_plugin_entry(entry: PluginEntryProc) {
    unsafe {
        PLUGIN_ENTRY = Some(entry);
    }
}

/// Get the plugin entry point
fn get_plugin_entry() -> Option<PluginEntryProc> {
    unsafe { PLUGIN_ENTRY }
}

/// VSTPluginMain - Standard VST 2.x entry point
/// 
/// This is the function that hosts call to create a plugin instance.
#[no_mangle]
pub unsafe extern "C" fn VSTPluginMain(audioMaster: audioMasterCallback) -> *mut CAEffect {
    // Check host version
    let audio_master_fn = match audioMaster {
        Some(f) => f,
        None => return core::ptr::null_mut(),
    };
    
    // Call audioMaster with audioMasterVersion to get host version
    let host_version = audio_master_fn(core::ptr::null_mut(), AudioMasterOpcodes::audioMasterVersion as VstInt32, 0, 0, core::ptr::null_mut(), 0.0);
    if host_version == 0 {
        return core::ptr::null_mut(); // Old version not supported
    }
    
    // Get plugin entry point
    let entry = match get_plugin_entry() {
        Some(e) => e,
        None => return core::ptr::null_mut(),
    };
    
    // Create the effect
    let effect = entry(audioMaster);
    if effect.is_null() {
        return core::ptr::null_mut();
    }
    
    // Convert to C-compatible AEffect
    let c_effect = super::aeffect::aeffect_to_c(&*effect);
    
    // Allocate and return C-compatible structure
    let boxed = Box::new(c_effect);
    Box::into_raw(boxed)
}

/// Legacy entry point for old Mac hosts (PPC)
#[cfg(all(target_os = "macos", target_arch = "powerpc"))]
#[no_mangle]
pub unsafe extern "C" fn main_macho(audioMaster: audioMasterCallback) -> *mut CAEffect {
    VSTPluginMain(audioMaster)
}

/// Legacy entry point for Windows (MAIN)
#[cfg(target_os = "windows")]
#[no_mangle]
pub unsafe extern "C" fn MAIN(audioMaster: audioMasterCallback) -> *mut CAEffect {
    VSTPluginMain(audioMaster)
}

/// Legacy entry point for BeOS
#[cfg(target_os = "beos")]
#[no_mangle]
pub unsafe extern "C" fn main_plugin(audioMaster: audioMasterCallback) -> *mut CAEffect {
    VSTPluginMain(audioMaster)
}

/// Windows DLL entry point
#[cfg(target_os = "windows")]
#[no_mangle]
pub extern "system" fn DllMain(_hinst: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    use windows::Win32::System::Threading::DLL_PROCESS_ATTACH;
    
    match reason {
        DLL_PROCESS_ATTACH => {
            // Process attach
            1
        }
        _ => 1,
    }
}

/// Plugin descriptor for registration
pub struct PluginDescriptor {
    pub unique_id: VstInt32,
    pub version: VstInt32,
    pub name: &'static str,
    pub vendor: &'static str,
    pub category: super::super::core::types::VstPlugCategory,
    pub num_inputs: VstInt32,
    pub num_outputs: VstInt32,
    pub num_params: VstInt32,
    pub num_programs: VstInt32,
    pub flags: super::super::core::types::VstAEffectFlags,
    pub initial_delay: VstInt32,
}

/// Macro to declare a VST plugin
#[macro_export]
macro_rules! vst_plugin {
    ($entry:expr, $descriptor:expr) => {
        #[no_mangle]
        pub static VST_PLUGIN_DESCRIPTOR: $crate::ffi::vstplugmain::PluginDescriptor = $descriptor;
        
        fn plugin_entry(audio_master: $crate::core::types::audioMasterCallback) -> *mut $crate::core::aeffect::AEffect {
            $entry(audio_master)
        }
        
        #[no_mangle]
        pub unsafe extern "C" fn _vst_plugin_init() {
            $crate::ffi::vstplugmain::set_plugin_entry(plugin_entry);
        }
        
        // Ensure init is called
        #[used]
        static _VST_PLUGIN_INIT: () = {
            _vst_plugin_init();
        };
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_plugin_descriptor() {
        let desc = PluginDescriptor {
            unique_id: CCONST(b'T', b'e', b's', b't'),
            version: 1000,
            name: "Test Plugin",
            vendor: "Test Vendor",
            category: crate::core::types::VstPlugCategory::kPlugCategEffect,
            num_inputs: 2,
            num_outputs: 2,
            num_params: 1,
            num_programs: 1,
            flags: crate::core::types::VstAEffectFlags::effFlagsCanReplacing,
            initial_delay: 0,
        };
        
        assert_eq!(desc.unique_id, CCONST(b'T', b'e', b's', b't'));
        assert_eq!(desc.num_inputs, 2);
    }
}