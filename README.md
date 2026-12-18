# Old Boy SDK

A cleanroom, open-source Rust implementation of the VST 2.4 SDK, supporting both 32-bit and 64-bit VST plugins. Licensed under MIT.

## Nebula Re-Animator Project

Old Boy SDK is a part of the Nebula Re-Animator Project, if you want to donate to the project please use the Gumroad link:

**https://subhankar42.gumroad.com/l/xdmspy**

## Features

- **Complete VST 2.4 Implementation**: All opcodes, structures, and callbacks from the original Steinberg VST 2.4 SDK
- **Binary Compatible**: Exact C ABI compatibility with existing VST 2.x plugins and hosts
- **Dual Architecture**: Supports both 32-bit and 64-bit plugins and hosts
- **Safe Rust**: Memory-safe implementation with zero-cost abstractions
- **No Dependencies**: Core library works with `no_std` (optional `std` feature)
- **MIT Licensed**: Free for commercial and non-commercial use

## Supported VST Features

| Feature | Status |
|---------|--------|
| Audio Processing (32-bit float) | ✅ |
| Audio Processing (64-bit double) | ✅ |
| Parameter Automation | ✅ |
| Program/Preset Management | ✅ |
| Chunk-based State (fxp/fxb) | ✅ |
| MIDI Event Processing | ✅ |
| SysEx Support | ✅ |
| Time Info & Sync | ✅ |
| Speaker Arrangements (Surround) | ✅ |
| Offline Processing | ✅ |
| Editor/GUI Support | ✅ |
| File Selectors | ✅ |
| Shell Plugins | ✅ |
| Bypass Support | ✅ |
| Variable I/O | ✅ |

## Quick Start

### Building the SDK

```bash
cd old-boy-sdk
cargo build --release
```

### Building Examples

```bash
# Build the gain plugin example
cd examples/gain
cargo build --release

# Build the mini-host example
cd examples/mini-host
cargo build --release
```

### Using as a Dependency

Add to your `Cargo.toml`:

```toml
[dependencies]
old-boy-sdk = { path = "../old-boy-sdk", features = ["vst2_4", "plugin"] }
```

## Creating a Plugin

```rust
use old_boy_sdk::prelude::*;

struct MyPlugin {
    // Plugin state
    param: f32,
}

impl MyPlugin {
    fn new(_audio_master: AudioMasterCallback) -> Self {
        Self { param: 0.5 }
    }
}

impl AudioEffect for MyPlugin {
    fn new(audio_master: AudioMasterCallback) -> Self {
        Self::new(audio_master)
    }
    
    fn get_aeffect(&mut self) -> &mut AEffect {
        // Return mutable reference to AEffect
        // (typically stored in plugin struct)
        unimplemented!()
    }
    
    fn process_replacing(&mut self, inputs: *mut *mut f32, outputs: *mut *mut f32, sample_frames: VstInt32) {
        // Process audio
    }
    
    fn set_parameter(&mut self, index: VstInt32, value: f32) {
        if index == 0 { self.param = value; }
    }
    
    fn get_parameter(&mut self, index: VstInt32) -> f32 {
        if index == 0 { self.param } else { 0.0 }
    }
    
    fn get_parameter_name(&mut self, index: VstInt32, name: &mut [u8]) {
        if index == 0 { vst_strncpy(name, b"Param"); }
    }
    
    fn get_parameter_label(&mut self, index: VstInt32, label: &mut [u8]) {
        if index == 0 { vst_strncpy(label, b"dB"); }
    }
    
    fn get_parameter_display(&mut self, index: VstInt32, display: &mut [u8]) {
        if index == 0 { dB2string(self.param, display, 8); }
    }
}

impl AudioEffectX for MyPlugin {
    fn get_effect_name(&mut self, name: &mut [u8]) -> bool {
        vst_strncpy(name, b"MyPlugin");
        true
    }
    
    fn get_vendor_string(&mut self, text: &mut [u8]) -> bool {
        vst_strncpy(text, b"My Company");
        true
    }
    
    fn get_product_string(&mut self, text: &mut [u8]) -> bool {
        vst_strncpy(text, b"MyPlugin");
        true
    }
    
    fn get_vendor_version(&mut self) -> VstInt32 {
        1000
    }
}

impl Plugin for MyPlugin {
    const DESCRIPTOR: &'static PluginDescriptor = &PluginDescriptor {
        unique_id: CCONST(b'M', b'y', b'P', b'l'),
        version: 1000,
        name: "MyPlugin",
        vendor: "My Company",
        category: VstPlugCategory::kPlugCategEffect,
        num_inputs: 2,
        num_outputs: 2,
        num_params: 1,
        num_programs: 1,
        flags: VstAEffectFlags::effFlagsCanReplacing,
        initial_delay: 0,
    };
}

vst_plugin!(MyPlugin, PluginDescriptor {
    unique_id: CCONST(b'M', b'y', b'P', b'l'),
    version: 1000,
    name: "MyPlugin",
    vendor: "My Company",
    category: VstPlugCategory::kPlugCategEffect,
    num_inputs: 2,
    num_outputs: 2,
    num_params: 1,
    num_programs: 1,
    flags: VstAEffectFlags::effFlagsCanReplacing,
    initial_delay: 0,
});
```

## Creating a Host

```rust
use old_boy_sdk::prelude::*;

struct MyHost {
    sample_rate: f32,
    block_size: i32,
}

impl HostCallback for MyHost {
    fn automate(&mut self, effect: *mut AEffect, index: VstInt32, value: f32) -> VstIntPtr {
        // Handle parameter automation from plugin
        1
    }
    
    fn version(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        kVstVersion as VstIntPtr
    }
    
    fn pin_connected(&mut self, _effect: *mut AEffect, index: VstInt32, is_output: VstInt32) -> VstIntPtr {
        0 // All pins connected
    }
    
    fn get_sample_rate(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        self.sample_rate as VstIntPtr
    }
    
    fn get_block_size(&mut self, _effect: *mut AEffect) -> VstIntPtr {
        self.block_size as VstIntPtr
    }
    
    // ... implement other required methods
}

// Load and use a plugin
let mut plugin = Plugin::load("/path/to/plugin.vst", audio_master_callback)?;
plugin.open();
plugin.set_sample_rate(48000.0);
plugin.set_block_size(512);
plugin.resume();

// Process audio
unsafe {
    plugin.process_replacing(inputs, outputs, 512);
}

plugin.suspend();
plugin.close();
```

## Architecture

```
old-boy-sdk/
├── src/
│   ├── core/           # Core types (AEffect, VstIntPtr, etc.)
│   ├── structures/     # Extended structures (events, time, speakers, etc.)
│   ├── host/           # Host callback implementation
│   ├── plugin/         # Plugin traits and loader
│   ├── ffi/            # C FFI compatibility layer
│   ├── utils/          # String utilities (dB2string, etc.)
│   ├── tests/          # Integration tests
│   └── lib.rs          # Main library entry point
├── examples/
│   ├── gain/           # Simple gain plugin example
│   └── mini-host/      # Mini host example
└── Cargo.toml
```

## Testing

```bash
# Run all tests
cargo test

# Run with property-based tests
cargo test --features std

# Run specific test
cargo test test_aeffect_basic
```

## Platform Support

| Platform | 32-bit | 64-bit |
|----------|--------|--------|
| Windows  | ✅     | ✅     |
| macOS    | ✅     | ✅     |
| Linux    | ✅     | ✅     |

## License

MIT License - see LICENSE file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests: `cargo test`
5. Submit a pull request

## Acknowledgments

- Original VST 2.4 SDK by Steinberg Media Technologies
- VST is a trademark of Steinberg Media Technologies GmbH
- This is a cleanroom implementation with no Steinberg code
