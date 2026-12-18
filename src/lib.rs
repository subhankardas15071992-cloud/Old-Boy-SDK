//! Old Boy SDK - Cleanroom Rust Implementation of VST 2.4 SDK
//!
//! This crate provides a complete, binary-compatible implementation of the
//! VST 2.4 plugin interface in safe Rust. It supports both 32-bit and 64-bit
//! plugins and hosts, with full support for all VST 2.4 features including:
//!
//! - Audio processing (32-bit float and 64-bit double)
//! - Parameter automation
//! - Program/preset management (chunks)
//! - MIDI event processing
//! - Time info and synchronization
//! - Speaker arrangements (surround)
//! - Offline processing
//! - Editor/GUI support
//! - File selectors
//! - Shell plugins
//!
//! # Features
//!
//! - `std` - Enable standard library support (default)
//! - `vst2_4` - Enable VST 2.4 extensions (default)
//! - `host` - Host-side functionality
//! - `plugin` - Plugin-side functionality
//! - `alloc` - Use alloc without std
//!
//! # Example: Simple Gain Plugin
//!
//! ```rust,ignore
//! use old_boy_sdk::prelude::*;
//!
//! struct GainPlugin {
//!     gain: f32,
//! }
//!
//! impl Plugin for GainPlugin {
//!     fn new(_audio_master: AudioMasterCallback) -> Self {
//!         Self { gain: 1.0 }
//!     }
//!
//!     fn process_replacing(&mut self, inputs: &[&[f32]], outputs: &mut [&mut [f32]], _frames: i32) {
//!         for (in_ch, out_ch) in inputs.iter().zip(outputs.iter_mut()) {
//!             for (in_samp, out_samp) in in_ch.iter().zip(out_ch.iter_mut()) {
//!                 *out_samp = *in_samp * self.gain;
//!             }
//!         }
//!     }
//!
//!     fn set_parameter(&mut self, index: i32, value: f32) {
//!         if index == 0 {
//!             self.gain = value;
//!         }
//!     }
//!
//!     fn get_parameter(&self, index: i32) -> f32 {
//!         if index == 0 { self.gain } else { 0.0 }
//!     }
//!
//!     fn get_param_name(&self, index: i32, name: &mut [u8]) {
//!         if index == 0 { vst_strncpy(name, b"Gain"); }
//!     }
//!
//!     fn get_param_label(&self, index: i32, label: &mut [u8]) {
//!         if index == 0 { vst_strncpy(label, b"dB"); }
//!     }
//!
//!     fn get_param_display(&self, index: i32, display: &mut [u8]) {
//!         if index == 0 { dB2string(self.gain, display, 8); }
//!     }
//! }
//!
//! vst_plugin!(
//!     GainPlugin,
//!     PluginDescriptor {
//!         unique_id: CCONST(b'G', b'a', b'i', b'n'),
//!         version: 1000,
//!         name: "Gain",
//!         vendor: "Old Boy SDK",
//!         category: VstPlugCategory::kPlugCategEffect,
//!         num_inputs: 2,
//!         num_outputs: 2,
//!         num_params: 1,
//!         num_programs: 1,
//!         flags: VstAEffectFlags::effFlagsCanReplacing,
//!         initial_delay: 0,
//!     }
//! );
//! ```

#![cfg_attr(not(feature = "std"), no_std)]

// Core modules
pub mod core;
pub mod structures;
pub mod host;
pub mod plugin;
pub mod ffi;
pub mod utils;

// Re-export commonly used types
pub use core::types::*;
pub use core::aeffect::{AEffect, ERect};
pub use structures::*;
pub use host::callback::{HostCallback, DefaultHostCallback, audio_master_callback, set_host_callback};
pub use plugin::loader::{PluginLoader, Plugin, PluginLoadError, PluginInfo};
pub use ffi::vstplugmain::{PluginDescriptor, VSTPluginMain, set_plugin_entry};
pub use utils::{dB2string, Hz2string, ms2string, float2string, int2string, vst_strncpy, vst_strncat};

/// Prelude for convenient imports
pub mod prelude {
    pub use crate::core::types::*;
    pub use crate::core::aeffect::{AEffect, ERect};
    pub use crate::structures::*;
    pub use crate::host::callback::{HostCallback, DefaultHostCallback, audio_master_callback, set_host_callback};
    pub use crate::plugin::loader::{PluginLoader, Plugin, PluginLoadError, PluginInfo};
    pub use crate::ffi::vstplugmain::{PluginDescriptor, VSTPluginMain, set_plugin_entry};
    pub use crate::utils::{dB2string, Hz2string, ms2string, float2string, int2string, vst_strncpy, vst_strncat};
    
    // Plugin trait
    pub use crate::plugin::traits::*;
}

// Version info
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const VST_VERSION: i32 = 2400;

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_version() {
        assert_eq!(VST_VERSION, 2400);
    }
}