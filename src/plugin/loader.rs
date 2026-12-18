//! VST Plugin Loader

use super::super::core::types::*;
use super::super::core::aeffect::AEffect;
use core::ffi::c_void;

/// Plugin entry point function type
pub type PluginEntryProc = unsafe extern "C" fn(audioMaster: audioMasterCallback) -> *mut AEffect;

/// Platform-specific library handle
#[cfg(target_os = "windows")]
type LibraryHandle = *mut c_void;

#[cfg(target_os = "macos")]
type LibraryHandle = *mut c_void;

#[cfg(target_os = "linux")]
type LibraryHandle = *mut c_void;

/// Plugin loader for dynamic libraries
pub struct PluginLoader {
    handle: Option<LibraryHandle>,
    entry_point: Option<PluginEntryProc>,
}

impl PluginLoader {
    pub fn new() -> Self {
        Self {
            handle: None,
            entry_point: None,
        }
    }
    
    /// Load a VST plugin from a file path
    pub fn load(&mut self, path: &str) -> Result<(), PluginLoadError> {
        #[cfg(target_os = "windows")]
        {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            
            let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
            let handle = unsafe { windows::Win32::System::LibraryLoader::LoadLibraryW(windows::Win32::Foundation::HINSTANCE(wide.as_ptr() as _)) };
            
            if handle.0.is_null() {
                return Err(PluginLoadError::LibraryLoadFailed);
            }
            
            self.handle = Some(handle.0 as _);
            
            // Try VSTPluginMain first, then main
            let entry_name = b"VSTPluginMain\0";
            let proc = unsafe { windows::Win32::System::LibraryLoader::GetProcAddress(handle, windows::Win32::Foundation::PSTR(entry_name.as_ptr() as _)) };
            
            if proc.is_none() {
                let entry_name = b"main\0";
                let proc = unsafe { windows::Win32::System::LibraryLoader::GetProcAddress(handle, windows::Win32::Foundation::PSTR(entry_name.as_ptr() as _)) };
                if proc.is_none() {
                    return Err(PluginLoadError::EntryPointNotFound);
                }
                self.entry_point = Some(unsafe { core::mem::transmute(proc.unwrap()) });
            } else {
                self.entry_point = Some(unsafe { core::mem::transmute(proc.unwrap()) });
            }
        }
        
        #[cfg(target_os = "macos")]
        {
            use core_foundation::base::TCFType;
            use core_foundation::bundle::CFBundle;
            use core_foundation::string::CFString;
            use core_foundation::url::CFURL;
            use core_foundation_sys::bundle::{
                CFBundleLoadExecutable, CFBundleGetFunctionPointerForName, CFBundleUnloadExecutable
            };
            use core_foundation_sys::base::CFRelease;
            
            let path_str = CFString::new(path);
            let url = CFURL::from_file_system_path(path_str, core_foundation::url::kCFURLPOSIXPathStyle, false);
            
            let bundle = CFBundle::new(url);
            let bundle = match bundle {
                Some(b) => b,
                None => return Err(PluginLoadError::LibraryLoadFailed),
            };
            
            // Load executable using CFBundleLoadExecutable
            let bundle_ref = bundle.as_concrete_TypeRef();
            unsafe {
                if CFBundleLoadExecutable(bundle_ref) == 0 {
                    return Err(PluginLoadError::LibraryLoadFailed);
                }
            }
            
            self.handle = Some(bundle_ref as _);
            
            // Try VSTPluginMain first, then main_macho
            let symbol_name = CFString::new("VSTPluginMain");
            let mut entry_point = unsafe {
                CFBundleGetFunctionPointerForName(bundle_ref, symbol_name.as_concrete_TypeRef())
            };
            
            if entry_point.is_null() {
                let symbol_name = CFString::new("main_macho");
                entry_point = unsafe {
                    CFBundleGetFunctionPointerForName(bundle_ref, symbol_name.as_concrete_TypeRef())
                };
                if entry_point.is_null() {
                    return Err(PluginLoadError::EntryPointNotFound);
                }
            }
            
            self.entry_point = Some(unsafe { core::mem::transmute(entry_point) });
        }
        
        #[cfg(target_os = "linux")]
        {
            use libloading::Library;
            
            let lib = Library::new(path).map_err(|_| PluginLoadError::LibraryLoadFailed)?;
            let entry_point: libloading::Symbol<PluginEntryProc> = lib.get(b"VSTPluginMain")
                .or_else(|_| lib.get(b"main"))
                .map_err(|_| PluginLoadError::EntryPointNotFound)?;
            
            self.handle = Some(Box::into_raw(Box::new(lib)) as _);
            self.entry_point = Some(*entry_point);
            // Keep the library alive by leaking the box
            core::mem::forget(entry_point);
        }
        
        Ok(())
    }
    
    /// Create a plugin instance
    pub fn create_instance(&self, audio_master: audioMasterCallback) -> Result<*mut AEffect, PluginLoadError> {
        let entry = self.entry_point.ok_or(PluginLoadError::EntryPointNotFound)?;
        let effect = unsafe { entry(audio_master) };
        
        if effect.is_null() {
            return Err(PluginLoadError::InstanceCreationFailed);
        }
        
        // Verify magic number
        unsafe {
            if (*effect).magic != kEffectMagic {
                return Err(PluginLoadError::InvalidMagic);
            }
        }
        
        Ok(effect)
    }
    
    /// Get the entry point (for manual instantiation)
    pub fn entry_point(&self) -> Option<PluginEntryProc> {
        self.entry_point
    }
}

impl Drop for PluginLoader {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            #[cfg(target_os = "windows")]
            {
                unsafe { windows::Win32::System::LibraryLoader::FreeLibrary(windows::Win32::Foundation::HINSTANCE(handle as _)) };
            }
            
            #[cfg(target_os = "macos")]
            {
                use core_foundation_sys::bundle::CFBundleUnloadExecutable;
                let bundle_ref = handle as core_foundation_sys::bundle::CFBundleRef;
                unsafe {
                    CFBundleUnloadExecutable(bundle_ref);
                    // Note: CFRelease would be needed if we retained the bundle, but we don't
                }
            }
            
            #[cfg(target_os = "linux")]
            {
                unsafe { drop(Box::from_raw(handle as *mut libloading::Library)) };
            }
        }
    }
}

/// Plugin load errors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginLoadError {
    LibraryLoadFailed,
    EntryPointNotFound,
    InstanceCreationFailed,
    InvalidMagic,
}

impl core::fmt::Display for PluginLoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PluginLoadError::LibraryLoadFailed => write!(f, "Failed to load plugin library"),
            PluginLoadError::EntryPointNotFound => write!(f, "VSTPluginMain entry point not found"),
            PluginLoadError::InstanceCreationFailed => write!(f, "Failed to create plugin instance"),
            PluginLoadError::InvalidMagic => write!(f, "Invalid plugin magic number"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for PluginLoadError {}

/// High-level plugin wrapper
pub struct Plugin {
    effect: *mut AEffect,
    _loader: PluginLoader, // Keep loader alive
}

impl Plugin {
    /// Load and create a plugin instance
    pub fn load(path: &str, audio_master: audioMasterCallback) -> Result<Self, PluginLoadError> {
        let mut loader = PluginLoader::new();
        loader.load(path)?;
        let effect = loader.create_instance(audio_master)?;
        
        Ok(Self {
            effect,
            _loader: loader,
        })
    }
    
    /// Get the raw AEffect pointer
    pub fn as_raw(&self) -> *mut AEffect {
        self.effect
    }
    
    /// Initialize the plugin (call effOpen)
    pub fn open(&mut self) -> VstIntPtr {
        unsafe { (*self.effect).dispatch(AEffectOpcodes::effOpen as VstInt32, 0, 0, core::ptr::null_mut(), 0.0) }
    }
    
    /// Close the plugin (call effClose)
    pub fn close(&mut self) -> VstIntPtr {
        unsafe { (*self.effect).dispatch(AEffectOpcodes::effClose as VstInt32, 0, 0, core::ptr::null_mut(), 0.0) }
    }
    
    /// Set sample rate
    pub fn set_sample_rate(&mut self, sample_rate: f32) -> VstIntPtr {
        unsafe { (*self.effect).dispatch(AEffectOpcodes::effSetSampleRate as VstInt32, 0, 0, core::ptr::null_mut(), sample_rate) }
    }
    
    /// Set block size
    pub fn set_block_size(&mut self, block_size: VstInt32) -> VstIntPtr {
        unsafe { (*self.effect).dispatch(AEffectOpcodes::effSetBlockSize as VstInt32, 0, block_size as VstIntPtr, core::ptr::null_mut(), 0.0) }
    }
    
    /// Resume processing (effMainsChanged with value=1)
    pub fn resume(&mut self) -> VstIntPtr {
        unsafe { (*self.effect).dispatch(AEffectOpcodes::effMainsChanged as VstInt32, 0, 1, core::ptr::null_mut(), 0.0) }
    }
    
    /// Suspend processing (effMainsChanged with value=0)
    pub fn suspend(&mut self) -> VstIntPtr {
        unsafe { (*self.effect).dispatch(AEffectOpcodes::effMainsChanged as VstInt32, 0, 0, core::ptr::null_mut(), 0.0) }
    }
    
    /// Process audio (replacing mode)
    pub unsafe fn process_replacing(&mut self, inputs: *mut *mut f32, outputs: *mut *mut f32, sample_frames: VstInt32) {
        if let Some(proc) = (*self.effect).processReplacing {
            proc(self.effect, inputs, outputs, sample_frames);
        }
    }
    
    /// Process audio (double precision replacing mode)
    #[cfg(feature = "vst2_4")]
    pub unsafe fn process_double_replacing(&mut self, inputs: *mut *mut f64, outputs: *mut *mut f64, sample_frames: VstInt32) {
        if let Some(proc) = (*self.effect).processDoubleReplacing {
            proc(self.effect, inputs, outputs, sample_frames);
        }
    }
    
    /// Set parameter
    pub unsafe fn set_parameter(&mut self, index: VstInt32, value: f32) {
        if let Some(set_param) = (*self.effect).setParameter {
            set_param(self.effect, index, value);
        }
    }
    
    /// Get parameter
    pub unsafe fn get_parameter(&mut self, index: VstInt32) -> f32 {
        if let Some(get_param) = (*self.effect).getParameter {
            get_param(self.effect, index)
        } else {
            0.0
        }
    }
    
    /// Get plugin info
    pub fn info(&self) -> PluginInfo {
        unsafe {
            PluginInfo {
                num_inputs: (*self.effect).numInputs,
                num_outputs: (*self.effect).numOutputs,
                num_programs: (*self.effect).numPrograms,
                num_params: (*self.effect).numParams,
                unique_id: (*self.effect).uniqueID,
                version: (*self.effect).version,
                flags: (*self.effect).flags,
                initial_delay: (*self.effect).initialDelay,
            }
        }
    }
    
    /// Get effect name
    pub fn effect_name(&self) -> String {
        let mut name = [0u8; 64];
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetEffectName as VstInt32, 0, 0, name.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        String::from_utf8_lossy(&name[..end]).to_string()
    }
    
    /// Get vendor string
    pub fn vendor_string(&self) -> String {
        let mut text = [0u8; 64];
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetVendorString as VstInt32, 0, 0, text.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
        String::from_utf8_lossy(&text[..end]).to_string()
    }
    
    /// Get product string
    pub fn product_string(&self) -> String {
        let mut text = [0u8; 64];
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetProductString as VstInt32, 0, 0, text.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
        String::from_utf8_lossy(&text[..end]).to_string()
    }
    
    /// Get vendor version
    pub fn vendor_version(&self) -> VstInt32 {
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetVendorVersion as VstInt32, 0, 0, core::ptr::null_mut(), 0.0) as VstInt32
        }
    }
    
    /// Get program name
    pub fn program_name(&self, index: VstInt32) -> String {
        let mut name = [0u8; 28];
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetProgramNameIndexed as VstInt32, 0, index as VstIntPtr, name.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        String::from_utf8_lossy(&name[..end]).to_string()
    }
    
    /// Get parameter name
    pub fn param_name(&self, index: VstInt32) -> String {
        let mut name = [0u8; 32];
        unsafe {
            (*self.effect).dispatch(AEffectOpcodes::effGetParamName as VstInt32, index, 0, name.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        String::from_utf8_lossy(&name[..end]).to_string()
    }
    
    /// Get parameter label
    pub fn param_label(&self, index: VstInt32) -> String {
        let mut label = [0u8; 32];
        unsafe {
            (*self.effect).dispatch(AEffectOpcodes::effGetParamLabel as VstInt32, index, 0, label.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = label.iter().position(|&b| b == 0).unwrap_or(label.len());
        String::from_utf8_lossy(&label[..end]).to_string()
    }
    
    /// Get parameter display
    pub fn param_display(&self, index: VstInt32) -> String {
        let mut display = [0u8; 32];
        unsafe {
            (*self.effect).dispatch(AEffectOpcodes::effGetParamDisplay as VstInt32, index, 0, display.as_mut_ptr() as *mut c_void, 0.0);
        }
        let end = display.iter().position(|&b| b == 0).unwrap_or(display.len());
        String::from_utf8_lossy(&display[..end]).to_string()
    }
    
    /// Check if plugin can do something
    pub fn can_do(&self, feature: &str) -> VstInt32 {
        let mut text = [0u8; 64];
        super::super::core::types::vst_strncpy(&mut text, feature.as_bytes());
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effCanDo as VstInt32, 0, 0, text.as_mut_ptr() as *mut c_void, 0.0) as VstInt32
        }
    }
    
    /// Get tail size
    pub fn tail_size(&self) -> VstInt32 {
        unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetTailSize as VstInt32, 0, 0, core::ptr::null_mut(), 0.0) as VstInt32
        }
    }
    
    /// Get plug category
    pub fn category(&self) -> super::super::core::types::VstPlugCategory {
        let cat = unsafe {
            (*self.effect).dispatch(AEffectXOpcodes::effGetPlugCategory as VstInt32, 0, 0, core::ptr::null_mut(), 0.0) as VstInt32
        };
        // Safe cast since VstPlugCategory is repr(VstInt32)
        match cat {
            0 => super::super::core::types::VstPlugCategory::kPlugCategUnknown,
            1 => super::super::core::types::VstPlugCategory::kPlugCategEffect,
            2 => super::super::core::types::VstPlugCategory::kPlugCategSynth,
            3 => super::super::core::types::VstPlugCategory::kPlugCategAnalysis,
            4 => super::super::core::types::VstPlugCategory::kPlugCategMastering,
            5 => super::super::core::types::VstPlugCategory::kPlugCategSpacializer,
            6 => super::super::core::types::VstPlugCategory::kPlugCategRoomFx,
            7 => super::super::core::types::VstPlugCategory::kPlugSurroundFx,
            8 => super::super::core::types::VstPlugCategory::kPlugCategRestoration,
            9 => super::super::core::types::VstPlugCategory::kPlugCategOfflineProcess,
            10 => super::super::core::types::VstPlugCategory::kPlugCategShell,
            11 => super::super::core::types::VstPlugCategory::kPlugCategGenerator,
            _ => super::super::core::types::VstPlugCategory::kPlugCategUnknown,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PluginInfo {
    pub num_inputs: VstInt32,
    pub num_outputs: VstInt32,
    pub num_programs: VstInt32,
    pub num_params: VstInt32,
    pub unique_id: VstInt32,
    pub version: VstInt32,
    pub flags: VstInt32,
    pub initial_delay: VstInt32,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_plugin_loader_creation() {
        let loader = PluginLoader::new();
        assert!(loader.entry_point.is_none());
        assert!(loader.handle.is_none());
    }
}