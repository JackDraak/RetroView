# RetroView Developer Guide

A comprehensive technical guide for developers working with RetroView's codebase.

## Table of Contents
1. [Architecture Overview](#architecture-overview)
2. [Module Structure](#module-structure)
3. [Core Systems](#core-systems)
4. [API Reference](#api-reference)
5. [Contributing Guidelines](#contributing-guidelines)
6. [Testing Framework](#testing-framework)
7. [Performance Considerations](#performance-considerations)
8. [Extension Points](#extension-points)

## Architecture Overview

### Design Philosophy
RetroView follows enterprise-grade software architecture principles:
- **Separation of Concerns**: Clear module boundaries with defined responsibilities
- **Constructivist Design**: Clean, geometric UI with strategic color usage
- **Real-time Performance**: 60 FPS target with efficient algorithms
- **Accessibility First**: Enterprise-grade accessibility features built-in
- **Testability**: Comprehensive test coverage with multiple testing strategies

### High-Level Architecture
```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   User Input    │    │  Audio Pipeline │    │ Visual Pipeline │
│                 │    │                 │    │                 │
│ • Keyboard      │    │ • FFT Analysis  │    │ • Effect Params │
│ • Text Input    │    │ • Frequency     │    │ • Rendering     │
│ • Actions       │    │   Bands         │    │ • HUD Overlay   │
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                       │                       │
         └───────────────────────┼───────────────────────┘
                                 │
                    ┌─────────────────┐
                    │  Central State  │
                    │                 │
                    │ • Effect Params │
                    │ • Accessibility │
                    │ • Presets       │
                    │ • Configuration │
                    └─────────────────┘
```

### Threading Model
- **Main Thread**: UI, input handling, rendering coordination
- **Audio Thread**: Real-time audio processing and FFT analysis
- **Background Thread**: Preset I/O, configuration management

### Memory Management
- **Pre-allocated Buffers**: Audio and rendering buffers allocated once
- **Object Pooling**: Reuse of temporary objects in hot paths
- **RAII Pattern**: Automatic resource cleanup with Rust's ownership system

## Module Structure

### `/src/audio/`
Audio processing and analysis subsystem.

**Key Components:**
- `processor.rs`: Core audio processing with FFT analysis
- Real-time frequency band separation (bass/mid/treble)
- Multi-source audio input (device, file, demo)
- Cross-platform audio I/O via CPAL

**Architecture:**
```rust
pub struct AudioProcessor {
    // FFT processing
    fft_planner: FftPlanner<f32>,
    fft_buffer: Vec<Complex<f32>>,

    // Audio sources
    audio_source: AudioSource,
    sample_rate: f32,

    // Frequency analysis
    frequency_bands: FrequencyBands,
}
```

### `/src/graphics/`
Visual effects and rendering subsystem.

**Key Components:**
- `effects.rs`: Effect parameters and visual mode management
- `accessibility.rs`: Color adjustments and accessibility features
- `input_controller.rs`: Advanced input handling with action mapping
- `preset_manager.rs`: Preset serialization and management
- `hud_overlay.rs`: Professional UI overlay system
- `kaleidoscope_window.rs`: Main rendering window implementation

**Rendering Pipeline:**
```rust
pub trait VisualEffect {
    fn render(&self, buffer: &mut [u32], width: usize, height: usize,
              params: &EffectParams, audio_data: &AudioData);
    fn update(&mut self, time: f32, audio_data: &AudioData);
}
```

### `/src/visualizer/`
Console-based visualization for terminal output.

**Key Components:**
- `console.rs`: ANSI color terminal rendering
- Spectrum analyzer, bar graph, and waveform displays
- Cross-platform terminal graphics via Crossterm

### `/src/utils/`
Configuration and utility functions.

**Key Components:**
- `config.rs`: TOML-based configuration management
- Logging setup and error handling utilities
- Platform-specific optimizations

## Core Systems

### Input Controller System
Advanced action-based input handling with enterprise-grade features.

**Key Classes:**
```rust
pub enum InputAction {
    // Primary actions
    ToggleAutoRotate,
    SwitchMode,
    ToggleTextEdit,
    Randomize,
    Exit,

    // Parameter adjustments
    IncreaseSpeed,
    DecreaseSpeed,
    IncreaseSegments,
    DecreaseSegments,

    // Text editing
    TextInput(char),
    TextMoveCursorLeft,
    TextMoveCursorRight,
    TextBackspace,
    TextConfirm,
}

pub struct InputController {
    pub mapping: InputMapping,
    pub state: InputState,
    pub repeat_delay: Duration,
    pub repeat_rate: Duration,
}
```

**Features:**
- Customizable key bindings with modifier support
- Key repeat for smooth parameter adjustment
- Text input with cursor navigation
- Action feedback and state tracking

### Accessibility System
Enterprise-grade accessibility features following WCAG guidelines.

**Key Classes:**
```rust
pub struct AccessibilityManager {
    pub config: AccessibilityConfig,
    pub feedback_history: Vec<AccessibilityFeedback>,
    pub navigation_state: NavigationState,
    pub audio_cues: AudioCueManager,
    pub color_adjustments: ColorAdjustmentManager,
}

pub enum ColorBlindMode {
    None,
    Protanopia,     // Red-weak
    Deuteranopia,   // Green-weak
    Tritanopia,     // Blue-weak
    Monochrome,     // Complete color blindness
}
```

**Color Adjustment Algorithm:**
```rust
fn apply_color_matrix(color: &Vec3, matrix: &[[f32; 3]; 3]) -> Vec3 {
    Vec3::new(
        color.x * matrix[0][0] + color.y * matrix[0][1] + color.z * matrix[0][2],
        color.x * matrix[1][0] + color.y * matrix[1][1] + color.z * matrix[1][2],
        color.x * matrix[2][0] + color.y * matrix[2][1] + color.z * matrix[2][2],
    ).clamp(Vec3::ZERO, Vec3::ONE)
}
```

### Preset Management System
Professional preset management with serialization and categories.

**Key Classes:**
```rust
pub struct PresetManager {
    pub presets: HashMap<String, Preset>,
    pub categories: HashMap<PresetCategory, Vec<String>>,
    pub current_preset: Option<String>,
    pub preset_directory: String,
}

pub struct Preset {
    pub name: String,
    pub description: String,
    pub visual_mode: PresetVisualMode,
    pub rotation_speed: f32,
    pub kaleidoscope_segments: f32,
    // ... other parameters
    pub tags: Vec<String>,
    pub usage_count: u32,
    pub favorite: bool,
}
```

**Serialization:**
- JSON format for human readability
- Automatic versioning for backward compatibility
- Import/export functionality for sharing presets

### HUD Overlay System
Professional UI overlay with constructivist design principles.

**Key Classes:**
```rust
pub struct HUDOverlay {
    pub elements: Vec<HUDElement>,
    pub feedback_messages: Vec<FeedbackMessage>,
    pub help_panel: HelpPanel,
    pub parameter_display: ParameterDisplay,
}

pub enum HUDElementType {
    ActionIndicator { action_name: String, active: bool },
    ParameterBar { name: String, value: f32, min: f32, max: f32 },
    StatusIcon { icon_type: StatusIconType, state: bool },
    TextLabel { text: String, font_size: f32 },
}
```

**Design Principles:**
- Strategic red accents for important actions
- Geometric elements with clean typography
- Animation system with easing functions
- Non-intrusive overlay that doesn't interfere with effects

## API Reference

### Audio Processing API

#### `AudioProcessor`
Core audio processing with FFT analysis.

```rust
impl AudioProcessor {
    pub fn new(sample_rate: f32, fft_size: usize) -> Result<Self, AudioError>;
    pub fn process_audio(&mut self, input: &[f32]) -> AudioData;
    pub fn get_frequency_bands(&self) -> &FrequencyBands;
    pub fn set_volume(&mut self, volume: f32);
}
```

#### `FrequencyBands`
Frequency band analysis results.

```rust
pub struct FrequencyBands {
    pub bass: f32,      // 0-344 Hz
    pub mid: f32,       // 688-1378 Hz
    pub treble: f32,    // 1722-2410 Hz
    pub overall: f32,   // Overall level
}
```

### Visual Effects API

#### `EffectParams`
Central parameter structure for all visual effects.

```rust
impl EffectParams {
    pub fn new() -> Self;
    pub fn update(&mut self, time: f32);
    pub fn toggle_auto_rotate(&mut self);
    pub fn increase_speed(&mut self);
    pub fn decrease_speed(&mut self);
    pub fn randomize(&mut self);
}
```

#### `VisualMode`
Enumeration of available visual effects.

```rust
pub enum VisualMode {
    Kaleidoscope,
    Tunnel,
    Plasma,
    Text(String),
}
```

### Input System API

#### `InputController`
Advanced input handling with action mapping.

```rust
impl InputController {
    pub fn new() -> Self;
    pub fn process_input(&mut self, window: &Window) -> Vec<InputAction>;
    pub fn set_text_editing_mode(&mut self, enabled: bool);
    pub fn customize_key_binding(&mut self, key: Key, action: InputAction);
}
```

### Accessibility API

#### `AccessibilityManager`
Enterprise-grade accessibility features.

```rust
impl AccessibilityManager {
    pub fn new() -> Self;
    pub fn adjust_color(&self, color: &mut Vec3);
    pub fn toggle_high_contrast(&mut self);
    pub fn cycle_color_blind_support(&mut self);
    pub fn add_feedback(&mut self, message: String,
                       feedback_type: FeedbackType,
                       priority: FeedbackPriority);
}
```

### Preset System API

#### `PresetManager`
Professional preset management.

```rust
impl PresetManager {
    pub fn new(preset_directory: Option<String>) -> Self;
    pub fn apply_preset(&mut self, preset_name: &str,
                       effect_params: &mut EffectParams) -> Result<()>;
    pub fn save_current_as_preset(&mut self, name: String,
                                 description: String,
                                 effect_params: &EffectParams,
                                 tags: Vec<String>) -> Result<()>;
    pub fn get_next_preset(&self) -> Option<String>;
    pub fn toggle_favorite(&mut self, preset_name: &str) -> Result<bool>;
}
```

## Contributing Guidelines

### Code Style
- Follow Rust standard formatting (`cargo fmt`)
- Use meaningful variable and function names
- Add comprehensive documentation comments
- Implement `Debug` trait for all public structures

### Performance Requirements
- Maintain 60 FPS target for all visual effects
- Keep audio processing latency under 16ms
- Minimize memory allocations in hot paths
- Use SIMD instructions where applicable

### Testing Requirements
- Unit tests for all public APIs
- Integration tests for cross-component functionality
- Performance benchmarks for critical paths
- Accessibility testing for UI components

### Documentation Standards
- Document all public APIs with examples
- Include performance characteristics in documentation
- Provide migration guides for breaking changes
- Update user guide for new features

## Testing Framework

### Test Structure
```
tests/
├── common/
│   └── mod.rs                     # Test utilities and mocks
├── audio_processor_tests.rs       # AudioProcessor unit tests
├── fft_analysis_tests.rs         # FFT processing tests
├── visual_effects_tests.rs       # Visual effects tests
├── input_accessibility_tests.rs  # Input and accessibility tests
├── integration_tests.rs          # Cross-component tests
├── cross_platform_tests.rs       # Platform compatibility tests
├── error_handling_tests.rs       # Error handling tests
└── basic_functionality_tests.rs  # Core functionality tests
```

### Running Tests
```bash
# Run all tests
cargo test

# Run specific test module
cargo test audio_processor_tests

# Run benchmarks
cargo bench

# Run with feature flags
cargo test --no-default-features --features demo-only
```

### Test Coverage
- **AudioProcessor**: 12 comprehensive test cases
- **FFT Analysis**: 8 test cases with frequency validation
- **Visual Effects**: 6 test cases with performance benchmarks
- **Input Controller**: 8 test cases with accessibility validation
- **Integration Tests**: Complete application lifecycle testing

## Performance Considerations

### Critical Performance Paths
1. **Audio Processing**: Real-time FFT analysis
2. **Pixel Rendering**: 60 FPS visual effect rendering
3. **Input Processing**: Low-latency user input handling
4. **Memory Management**: Minimal allocation in hot paths

### Optimization Strategies
- **Pre-allocation**: All buffers allocated at startup
- **SIMD Usage**: Vectorized mathematical operations
- **Loop Unrolling**: Critical loops manually optimized
- **Memory Layouts**: Cache-friendly data structures

### Performance Benchmarks
```bash
# Run performance benchmarks
cargo bench

# Profile with detailed output
cargo bench -- --verbose

# Benchmark specific components
cargo bench fft_processing
cargo bench visual_effects
```

## Extension Points

### Adding New Visual Effects
1. Implement the `VisualEffect` trait:
```rust
pub struct MyCustomEffect {
    // Effect state
}

impl VisualEffect for MyCustomEffect {
    fn render(&self, buffer: &mut [u32], width: usize, height: usize,
              params: &EffectParams, audio_data: &AudioData) {
        // Custom rendering implementation
    }

    fn update(&mut self, time: f32, audio_data: &AudioData) {
        // Update effect state
    }
}
```

2. Add to `VisualMode` enum
3. Update mode switching logic
4. Add factory preset examples

### Adding New Input Actions
1. Add to `InputAction` enum
2. Update `InputMapping::default()`
3. Implement action handling in main loop
4. Add to help text generation

### Adding New Audio Sources
1. Implement audio source trait
2. Add to command-line parsing
3. Update audio processor initialization
4. Add appropriate error handling

### Adding New Accessibility Features
1. Extend `AccessibilityConfig`
2. Implement feature in `AccessibilityManager`
3. Add configuration options
4. Update help documentation

## Development Workflow

### Local Development
```bash
# Set up development environment
git clone https://github.com/your-username/RetroView.git
cd RetroView

# Install dependencies (optional, for full features)
# Ubuntu/Debian:
sudo apt install libasound2-dev pkg-config

# Development builds
cargo build
cargo run

# Release builds
cargo build --release
cargo run --release
```

### Testing Workflow
```bash
# Quick development testing
cargo check
cargo test

# Comprehensive testing
cargo test --all-features
cargo bench
cargo clippy
cargo fmt

# Cross-platform testing
cargo test --no-default-features --features demo-only
cargo test --no-default-features --features "demo-only,graphics"
```

### Documentation Workflow
```bash
# Generate API documentation
cargo doc --open

# Check documentation examples
cargo test --doc

# Update user guide and developer docs as needed
```

## Architecture Decisions

### Why Rust?
- **Memory Safety**: Eliminates common audio/graphics bugs
- **Performance**: Zero-cost abstractions with C-like performance
- **Concurrency**: Safe multi-threading for audio/visual separation
- **Ecosystem**: Excellent audio (CPAL) and math (glam) libraries

### Why minifb for Graphics?
- **Simplicity**: Direct pixel buffer access for custom rendering
- **Cross-platform**: Works on Linux, Windows, macOS
- **Performance**: No GPU dependencies, software rendering
- **Control**: Full control over rendering pipeline

### Why Action-based Input?
- **Flexibility**: Easy to add new actions and key bindings
- **Accessibility**: Customizable key mappings for different needs
- **Testability**: Actions can be tested independently of input
- **Maintainability**: Clear separation between input and behavior

---

*RetroView Developer Guide v2.0*
*Professional Audio Visualizer - Enterprise Architecture Documentation*