# RetroView Architecture Guide

This document provides a comprehensive overview of RetroView's system architecture, design decisions, and module interactions.

## High-Level Architecture

RetroView follows a modular, pipeline-based architecture designed for real-time audio visualization with maximum performance and flexibility.

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────────┐
│   Audio Input   │───▶│ Audio Processing │───▶│    Visualization    │
│                 │    │                  │    │                     │
│ • Device        │    │ • FFT Analysis   │    │ • GPU Rendering     │
│ • File          │    │ • Frequency      │    │ • Console Output    │
│ • Demo Mode     │    │   Band Extraction│    │ • Interactive       │
└─────────────────┘    └──────────────────┘    └─────────────────────┘
                                │
                                ▼
                       ┌─────────────────┐
                       │ Configuration   │
                       │ & State Mgmt    │
                       └─────────────────┘
```

## Core Components

### 1. Audio Processing System

The audio subsystem handles real-time audio input, analysis, and frequency domain processing.

#### Audio Pipeline Flow

```
Audio Source → Buffer → FFT → Frequency Analysis → Visualization Data
     │            │      │           │                    │
     │            │      │           │                    ▼
     │            │      │           │            ┌──────────────┐
     │            │      │           │            │ Thread-Safe  │
     │            │      │           │            │ Data Sharing │
     │            │      │           │            └──────────────┘
     │            │      │           │
     │            │      │           ▼
     │            │      │    ┌────────────────┐
     │            │      │    │ Frequency Bands│
     │            │      │    │ • Bass         │
     │            │      │    │ • Mid          │
     │            │      │    │ • High         │
     │            │      │    └────────────────┘
     │            │      │
     │            │      ▼
     │            │ ┌─────────────┐
     │            │ │ FFT Engine  │
     │            │ │ (RustFFT)   │
     │            │ └─────────────┘
     │            │
     │            ▼
     │     ┌──────────────┐
     │     │ Circular     │
     │     │ Buffer       │
     │     └──────────────┘
     │
     ▼
┌──────────────────┐
│ Input Sources:   │
│ • CPAL (Device)  │
│ • Symphonia      │
│   (File)         │
│ • Generated      │
│   (Demo)         │
└──────────────────┘
```

#### Key Design Decisions

**Asynchronous Processing**: Uses Tokio for non-blocking audio I/O and processing.

```rust
pub struct AudioProcessor {
    // Thread-safe data sharing
    frequency_data: Arc<Mutex<Vec<f32>>>,
    time_data: Arc<Mutex<Vec<f32>>>,

    // Audio streams (feature-gated)
    #[cfg(feature = "audio")]
    input_stream: Option<Stream>,

    // Configuration
    fft_size: usize,
    source: AudioSource,
}
```

**Memory Efficiency**: Pre-allocated buffers and circular buffer design minimize garbage collection pressure.

**Feature Gating**: Audio dependencies are optional, enabling builds without complex audio libraries.

### 2. Graphics Rendering System

The graphics subsystem provides real-time visual effects with mathematical precision and audio reactivity.

#### Rendering Pipeline

```
Effect Parameters → Mathematical Functions → Pixel Buffer → Display
       │                    │                   │           │
       │                    │                   │           ▼
       │                    │                   │     ┌──────────┐
       │                    │                   │     │ minifb   │
       │                    │                   │     │ Window   │
       │                    │                   │     └──────────┘
       │                    │                   │
       │                    │                   ▼
       │                    │            ┌─────────────┐
       │                    │            │ RGB Buffer  │
       │                    │            │ 800x600x4   │
       │                    │            └─────────────┘
       │                    │
       │                    ▼
       │            ┌─────────────────────┐
       │            │ Visual Effects:     │
       │            │ • Kaleidoscope      │
       │            │ • Tunnel            │
       │            │ • Plasma            │
       │            │ • Text              │
       │            └─────────────────────┘
       │
       ▼
┌────────────────────┐
│ Audio-Reactive     │
│ Parameters:        │
│ • Rotation         │
│ • Zoom             │
│ • Segments         │
│ • Color Cycling    │
└────────────────────┘
```

#### Mathematical Foundation

Each visual effect is based on mathematical transformations:

**Kaleidoscope**: Polar coordinate folding for N-fold symmetry
```rust
// Convert to polar coordinates
let angle = uv.y.atan2(uv.x);
let radius = uv.length();

// Create N-fold symmetry
let slice_angle = 2.0 * PI / segments as f32;
let folded_angle = ((angle % slice_angle) - slice_angle * 0.5).abs();
```

**Tunnel**: Perspective depth mapping with spiral distortion
```rust
// Depth calculation
let depth = 1.0 / (radius + 0.1);
let spiral_angle = angle + depth * time * speed;
```

**Plasma**: Multi-layer sine wave interference
```rust
// Four wave layers
let wave1 = (x * 10.0 + time).sin();
let wave2 = ((x*x + y*y) * 50.0 + time * 2.0).sin();
let wave3 = (y * 8.0 + time * 1.5).sin();
let wave4 = ((x + y) * 6.0 + time * 0.8).sin();
```

#### Performance Architecture

**Software Rendering**: No GPU dependencies, cross-platform compatibility
**SIMD Optimization**: Vectorized operations where possible
**Cache-Friendly**: Linear memory access patterns
**Zero-Allocation**: No heap allocations in render loops

### 3. Console Visualization System

Provides terminal-based visualization using ANSI colors and Unicode characters.

#### Console Architecture

```
Terminal Interface ← ANSI Sequences ← Color Mapping ← Frequency Data
       │                    │              │              │
       │                    │              │              ▼
       │                    │              │      ┌──────────────┐
       │                    │              │      │ Frequency    │
       │                    │              │      │ Binning      │
       │                    │              │      └──────────────┘
       │                    │              │
       │                    │              ▼
       │                    │      ┌──────────────────┐
       │                    │      │ Rainbow Color    │
       │                    │      │ Mapping          │
       │                    │      └──────────────────┘
       │                    │
       │                    ▼
       │            ┌────────────────────┐
       │            │ Terminal Output:   │
       │            │ • Crossterm        │
       │            │ • ANSI Colors      │
       │            │ • Unicode Blocks   │
       │            └────────────────────┘
       │
       ▼
┌──────────────────────┐
│ Visualization Modes: │
│ • Spectrum           │
│ • Bars               │
│ • Waveform           │
└──────────────────────┘
```

### 4. Configuration and State Management

Centralized configuration system with TOML file support and runtime validation.

#### Configuration Architecture

```rust
pub struct Config {
    pub audio: AudioConfig,
    pub graphics: GraphicsConfig,
    pub console: ConsoleConfig,
    pub effects: EffectsConfig,
    pub accessibility: AccessibilityConfig,
    pub performance: PerformanceConfig,
}
```

**Hierarchical Structure**: Logical grouping of related settings
**Validation**: Comprehensive validation with helpful error messages
**Defaults**: Sensible defaults for all platforms
**Persistence**: TOML serialization for human-readable configuration files

## Data Flow Architecture

### Real-Time Processing Pipeline

```
┌─────────────┐    ┌──────────────┐    ┌─────────────────┐    ┌─────────────┐
│Audio Thread │───▶│Shared Memory │───▶│Rendering Thread │───▶│ Display     │
│             │    │              │    │                 │    │             │
│• Capture    │    │• Arc<Mutex>  │    │• Effect Calc    │    │• minifb     │
│• FFT        │    │• Frequency   │    │• Pixel Gen      │    │• Terminal   │
│• Analysis   │    │  Data        │    │• Color Map      │    │             │
└─────────────┘    └──────────────┘    └─────────────────┘    └─────────────┘
       │                   ▲                      │
       │                   │                      │
       ▼                   │                      ▼
┌─────────────┐    ┌──────────────┐    ┌─────────────────┐
│Input Thread │    │Control Thread│    │UI Thread        │
│             │    │              │    │                 │
│• Device I/O │    │• Input       │    │• HUD            │
│• File Read  │    │• Config      │    │• Presets        │
│• Demo Gen   │    │• State Mgmt  │    │• Accessibility  │
└─────────────┘    └──────────────┘    └─────────────────┘
```

### Thread Safety and Synchronization

**Audio Data Sharing**: `Arc<Mutex<Vec<f32>>>` for thread-safe frequency data access

```rust
// Audio processor shares data with visualizers
let frequency_data = Arc::new(Mutex::new(Vec::new()));
let shared_data = frequency_data.clone();

// Visualizer accesses data safely
if let Ok(data) = shared_data.lock() {
    render_visualization(&data);
}
```

**Lock-Free Where Possible**: Atomic operations for simple state
**Message Passing**: Channels for complex state updates

## Module Interactions

### Dependency Graph

```
main.rs
├── audio/
│   └── processor.rs (AudioProcessor)
│       ├── [cpal] (optional)
│       ├── [symphonia] (optional)
│       └── rustfft
│
├── graphics/ (feature gated)
│   ├── kaleidoscope_window.rs (KaleidoscopeWindow)
│   ├── effects.rs (EffectParams, VisualMode)
│   ├── input_controller.rs (InputController)
│   ├── hud_overlay.rs (HUDOverlay)
│   ├── preset_manager.rs (PresetManager)
│   └── accessibility.rs (AccessibilityManager)
│       ├── minifb
│       └── glam
│
├── visualizer/
│   └── console.rs (ConsoleVisualizer)
│       └── crossterm
│
└── utils/
    └── config.rs (Config, TOML support)
        ├── serde
        └── toml
```

### Interface Contracts

**AudioProcessor Contract**:
```rust
pub trait AudioSource {
    fn get_frequency_data(&self) -> Option<Vec<f32>>;
    fn get_time_data(&self) -> Option<Vec<f32>>;
    fn is_active(&self) -> bool;
}
```

**Visualizer Contract**:
```rust
pub trait Visualizer {
    fn render(&mut self, frequency_data: &[f32]);
    fn handle_input(&mut self, input: InputEvent);
    fn update_parameters(&mut self, params: &EffectParams);
}
```

## Error Handling Architecture

### Error Propagation Strategy

```rust
// Hierarchical error handling with context
pub enum RetroViewError {
    Audio(AudioError),
    Graphics(GraphicsError),
    Config(ConfigError),
    // ... other error types
}

// Error context preservation
fn initialize_audio() -> Result<AudioProcessor> {
    AudioProcessor::new(2048, None)
        .context("Failed to initialize audio processor")
        .map_err(RetroViewError::Audio)
}
```

### Graceful Degradation

**Audio Fallback Chain**:
1. Requested device/file
2. Default system device
3. Demo mode (always available)

**Graphics Fallback Chain**:
1. GPU rendering (if feature enabled)
2. Console visualization
3. Minimal text output

## Performance Architecture

### Critical Path Optimization

**Audio Processing**: < 5ms latency for real-time response
**Rendering**: 16.67ms target (60 FPS) with headroom
**Memory**: Pre-allocated buffers, minimal allocations

### Bottleneck Identification

1. **FFT Computation**: Use RustFFT optimizations
2. **Pixel Generation**: SIMD-friendly algorithms
3. **Memory Bandwidth**: Cache-conscious data layout
4. **I/O Operations**: Async where possible

### Profiling Integration

```rust
#[cfg(feature = "profiling")]
mod profiling {
    use std::time::Instant;

    pub struct ProfileBlock {
        name: &'static str,
        start: Instant,
    }

    impl ProfileBlock {
        pub fn new(name: &'static str) -> Self {
            Self { name, start: Instant::now() }
        }
    }

    impl Drop for ProfileBlock {
        fn drop(&mut self) {
            let elapsed = self.start.elapsed();
            println!("{}: {:.2}ms", self.name, elapsed.as_millis());
        }
    }
}
```

## Extensibility Architecture

### Plugin Interface Design

**Effect Plugin System**:
```rust
pub trait VisualEffect {
    fn name(&self) -> &str;
    fn render(&self, params: &EffectParams, buffer: &mut [u32]);
    fn update(&mut self, audio_data: &[f32]);
    fn parameters(&self) -> Vec<ParameterDefinition>;
}
```

**Audio Source Plugin System**:
```rust
pub trait AudioSourcePlugin {
    fn name(&self) -> &str;
    fn initialize(&mut self, config: &AudioConfig) -> Result<()>;
    fn read_samples(&mut self, buffer: &mut [f32]) -> Result<usize>;
    fn is_active(&self) -> bool;
}
```

### Configuration Extension Points

```rust
// Custom effect configurations
#[derive(Serialize, Deserialize)]
pub struct CustomEffectConfig {
    pub name: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub audio_mapping: AudioMapping,
}
```

## Build System Architecture

### Feature Flag System

```toml
[features]
default = ["audio", "graphics"]

# Core features
audio = ["cpal", "symphonia"]
graphics = ["minifb", "glam"]

# Optional features
demo-only = []
profiling = ["criterion"]
plugin-system = ["libloading"]
```

### Conditional Compilation Strategy

```rust
// Audio features
#[cfg(feature = "audio")]
use cpal::{Device, Stream};

#[cfg(not(feature = "audio"))]
type Device = ();

// Graphics features
#[cfg(feature = "graphics")]
pub mod graphics;

#[cfg(not(feature = "graphics"))]
pub mod graphics {
    // Stub implementations
}
```

## Platform-Specific Considerations

### Cross-Platform Audio

- **Linux**: ALSA, PulseAudio, JACK support
- **Windows**: WASAPI, DirectSound
- **macOS**: CoreAudio

### Cross-Platform Graphics

- **Software Rendering**: No GPU driver dependencies
- **Window Management**: minifb handles platform differences
- **Terminal Support**: Crossterm for consistent ANSI handling

### Build Targets

```bash
# Platform-specific optimizations
cargo build --target x86_64-unknown-linux-gnu
cargo build --target x86_64-pc-windows-msvc
cargo build --target x86_64-apple-darwin
```

This architecture provides a solid foundation for high-performance, cross-platform audio visualization while maintaining extensibility and reliability.