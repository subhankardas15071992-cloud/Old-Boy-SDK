//! Extended VST 2.x Structures (aeffectx.h equivalents)

pub mod events;
pub mod time;
pub mod speakers;
pub mod parameters;
pub mod pins;
pub mod midi_programs;
pub mod offline;
pub mod file_select;
pub mod chunks;

// Re-export core types that are commonly used with structures
pub use super::core::types::{
    VstProcessLevels, VstAutomationStates, VstPlugCategory, VstAEffectFlags,
    VstOfflineOption,
};

pub use events::*;
pub use time::*;
pub use speakers::*;
pub use parameters::*;
pub use pins::*;
pub use midi_programs::*;
pub use offline::*;
pub use file_select::*;
pub use chunks::*;