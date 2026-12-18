//! VST Chunk/Preset/Bank Structures (vstfxstore.h equivalents)

use super::super::core::types::*;
use core::fmt;

/// Structure used for effBeginLoadBank/effBeginLoadProgram (VST 2.3+)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VstPatchChunkInfo {
    pub version: VstInt32,          // Format Version (should be 1)
    pub plugin_unique_id: VstInt32, // UniqueID of the plug-in
    pub plugin_version: VstInt32,   // Plug-in Version
    pub num_elements: VstInt32,     // Number of Programs (Bank) or Parameters (Program)
    pub future: [u8; 48],           // Reserved for future use
}

impl Default for VstPatchChunkInfo {
    fn default() -> Self {
        Self {
            version: 0,
            plugin_unique_id: 0,
            plugin_version: 0,
            num_elements: 0,
            future: [0; 48],
        }
    }
}

impl VstPatchChunkInfo {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Chunk Magic Numbers
pub mod chunk_magic {
    pub const cMagic: u32 = 0x43636E4B;       // 'CcnK'
    pub const fMagic: u32 = 0x4678436B;       // 'FxCk'
    pub const bankMagic: u32 = 0x4678426B;    // 'FxBk'
    pub const chunkGlobalMagic: u32 = 0x46784368; // 'FxCh'
    pub const chunkPresetMagic: u32 = 0x46504368; // 'FPCh'
    pub const chunkBankMagic: u32 = 0x46424368;   // 'FBCh'
}

/// Program (fxp) structure
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FxProgram {
    pub chunk_magic: VstInt32,    // 'CcnK'
    pub byte_size: VstInt32,      // Size of chunk, excl. magic + byteSize
    
    pub fx_magic: VstInt32,       // 'FxCk'
    pub version: VstInt32,        // Format version
    pub fx_id: VstInt32,          // Plugin unique ID
    pub fx_version: VstInt32,     // Plugin version
    
    pub num_params: VstInt32,     // Number of parameters
    pub prg_name: [u8; 28],       // Program name
    pub params: [f32; 1],         // Variable sized array (num_params elements)
}

impl FxProgram {
    pub fn new(fx_id: VstInt32, fx_version: VstInt32, num_params: VstInt32) -> Self {
        Self {
            chunk_magic: chunk_magic::cMagic as VstInt32,
            byte_size: 0, // Will be calculated
            fx_magic: chunk_magic::fMagic as VstInt32,
            version: 1,
            fx_id,
            fx_version,
            num_params,
            prg_name: [0; 28],
            params: [0.0; 1],
        }
    }
    
    pub fn set_name(&mut self, name: &str) {
        super::super::core::types::vst_strncpy(&mut self.prg_name, name.as_bytes());
    }
    
    pub fn name(&self) -> &str {
        let end = self.prg_name.iter().position(|&b| b == 0).unwrap_or(self.prg_name.len());
        core::str::from_utf8(&self.prg_name[..end]).unwrap_or("")
    }
    
    pub fn total_size(&self) -> usize {
        core::mem::size_of::<Self>() + (self.num_params as usize - 1) * core::mem::size_of::<f32>()
    }
}

/// Bank (fxb) structure
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FxSet {
    pub chunk_magic: VstInt32,        // 'CcnK'
    pub byte_size: VstInt32,          // Size of chunk, excl. magic + byteSize
    
    pub fx_magic: VstInt32,           // 'FxBk'
    pub version: VstInt32,            // Format version
    pub fx_id: VstInt32,              // Plugin unique ID
    pub fx_version: VstInt32,         // Plugin version
    
    pub num_programs: VstInt32,       // Number of programs
    
    #[cfg(feature = "vst2_4")]
    pub current_program: VstInt32,    // Current program number (VST 2.4)
    #[cfg(feature = "vst2_4")]
    pub future: [u8; 124],            // Reserved
    
    #[cfg(not(feature = "vst2_4"))]
    pub future: [u8; 128],            // Reserved
    
    pub programs: [FxProgram; 1],     // Variable number of programs
}

impl FxSet {
    pub fn new(fx_id: VstInt32, fx_version: VstInt32, num_programs: VstInt32) -> Self {
        Self {
            chunk_magic: chunk_magic::cMagic as VstInt32,
            byte_size: 0,
            fx_magic: chunk_magic::bankMagic as VstInt32,
            version: 1,
            fx_id,
            fx_version,
            num_programs,
            #[cfg(feature = "vst2_4")]
            current_program: 0,
            #[cfg(feature = "vst2_4")]
            future: [0; 124],
            #[cfg(not(feature = "vst2_4"))]
            future: [0; 128],
            programs: [FxProgram::new(fx_id, fx_version, 0); 1],
        }
    }
}

/// Chunk structure (used for both fxp and fxb)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FxChunkSet {
    pub chunk_magic: VstInt32,    // 'CcnK'
    pub byte_size: VstInt32,      // Size of chunk, excl. magic + byteSize
    
    pub fx_magic: VstInt32,       // 'FxCh', 'FPCh', or 'FBCh'
    pub version: VstInt32,        // Format version
    pub fx_id: VstInt32,          // Plugin unique ID
    pub fx_version: VstInt32,     // Plugin version
    
    pub num_programs: VstInt32,   // Number of programs
    
    #[cfg(feature = "vst2_4")]
    pub current_program: VstInt32, // Current program number (VST 2.4)
    #[cfg(feature = "vst2_4")]
    pub future: [u8; 124],         // Reserved
    
    #[cfg(not(feature = "vst2_4"))]
    pub future: [u8; 128],         // Reserved
    
    pub chunk_size: VstInt32,     // Size of chunk data
    pub chunk: [u8; 8],           // Variable chunk data
}

impl FxChunkSet {
    pub fn new(fx_magic: VstInt32, fx_id: VstInt32, fx_version: VstInt32) -> Self {
        Self {
            chunk_magic: chunk_magic::cMagic as VstInt32,
            byte_size: 0,
            fx_magic,
            version: 1,
            fx_id,
            fx_version,
            num_programs: 0,
            #[cfg(feature = "vst2_4")]
            current_program: 0,
            #[cfg(feature = "vst2_4")]
            future: [0; 124],
            #[cfg(not(feature = "vst2_4"))]
            future: [0; 128],
            chunk_size: 0,
            chunk: [0; 8],
        }
    }
    
    pub fn is_preset(&self) -> bool {
        self.fx_magic == chunk_magic::chunkPresetMagic as VstInt32
    }
    
    pub fn is_bank(&self) -> bool {
        self.fx_magic == chunk_magic::chunkBankMagic as VstInt32
    }
    
    pub fn is_global(&self) -> bool {
        self.fx_magic == chunk_magic::chunkGlobalMagic as VstInt32
    }
}

/// Safe owned version for serialization
#[derive(Debug, Clone)]
pub struct OwnedFxProgram {
    pub fx_id: VstInt32,
    pub fx_version: VstInt32,
    pub name: String,
    pub params: Vec<f32>,
}

impl OwnedFxProgram {
    pub fn new(fx_id: VstInt32, fx_version: VstInt32, num_params: usize) -> Self {
        Self {
            fx_id,
            fx_version,
            name: String::new(),
            params: vec![0.0; num_params],
        }
    }
    
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        
        // chunk_magic
        bytes.extend_from_slice(&chunk_magic::cMagic.to_be_bytes());
        
        // byte_size (placeholder, will be updated)
        let byte_size_pos = bytes.len();
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        
        // fx_magic
        bytes.extend_from_slice(&chunk_magic::fMagic.to_be_bytes());
        
        // version
        bytes.extend_from_slice(&1u32.to_be_bytes());
        
        // fx_id
        bytes.extend_from_slice(&(self.fx_id as u32).to_be_bytes());
        
        // fx_version
        bytes.extend_from_slice(&(self.fx_version as u32).to_be_bytes());
        
        // num_params
        bytes.extend_from_slice(&(self.params.len() as u32).to_be_bytes());
        
        // prg_name (28 bytes)
        let mut name_bytes = [0u8; 28];
        super::super::core::types::vst_strncpy(&mut name_bytes, self.name.as_bytes());
        bytes.extend_from_slice(&name_bytes);
        
        // params
        for &param in &self.params {
            bytes.extend_from_slice(&param.to_be_bytes());
        }
        
        // Update byte_size
        let byte_size = (bytes.len() - 8) as u32;
        bytes[byte_size_pos..byte_size_pos + 4].copy_from_slice(&byte_size.to_be_bytes());
        
        bytes
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < 8 + 4 + 4 + 4 + 4 + 4 + 28 {
            return Err("Data too short");
        }
        
        let mut offset = 0;
        
        let chunk_magic = u32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
        offset += 4;
        if chunk_magic != chunk_magic::cMagic {
            return Err("Invalid chunk magic");
        }
        
        let _byte_size = u32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
        offset += 4;
        
        let fx_magic = u32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
        offset += 4;
        if fx_magic != chunk_magic::fMagic {
            return Err("Invalid fx magic");
        }
        
        let _version = u32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
        offset += 4;
        
        let fx_id = i32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
        offset += 4;
        
        let fx_version = i32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
        offset += 4;
        
        let num_params = u32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]) as usize;
        offset += 4;
        
        let name_end = data[offset..offset+28].iter().position(|&b| b == 0).unwrap_or(28);
        let name = core::str::from_utf8(&data[offset..offset+name_end]).unwrap_or("").to_string();
        offset += 28;
        
        let mut params = Vec::with_capacity(num_params);
        for _ in 0..num_params {
            if offset + 4 > data.len() {
                return Err("Not enough data for params");
            }
            let param = f32::from_be_bytes([data[offset], data[offset+1], data[offset+2], data[offset+3]]);
            params.push(param);
            offset += 4;
        }
        
        Ok(Self {
            fx_id,
            fx_version,
            name,
            params,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fx_program_roundtrip() {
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
    fn test_fx_program_minimal() {
        let prog = OwnedFxProgram::new(CCONST(b'T', b'e', b's', b't'), 1000, 0);
        let bytes = prog.to_bytes();
        let decoded = OwnedFxProgram::from_bytes(&bytes).unwrap();
        
        assert_eq!(decoded.params.len(), 0);
    }
}