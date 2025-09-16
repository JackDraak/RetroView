# Types Reference

This document provides a comprehensive reference for all data structures, enums, and type definitions used in the RetroView API.

## Audio Types

### `AudioSource`

Represents different types of audio input sources.

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum AudioSource {
    /// Simulated multi-frequency audio for testing
    Demo,
    /// System audio device by name
    Device(String),
    /// Audio file path for playback
    File(String),
}
```

**Usage Examples:**
```rust
let demo_source = AudioSource::Demo;
let device_source = AudioSource::Device("default".to_string());
let file_source = AudioSource::File("music.mp3".to_string());
```

### `AudioData`

Container for processed audio information.

```rust
#[derive(Clone, Debug)]
pub struct AudioData {
    /// Frequency domain data (FFT output)
    pub frequency_data: Vec<f32>,
    /// Time domain data (raw samples)
    pub time_data: Vec<f32>,
    /// Sample rate in Hz
    pub sample_rate: f32,
    /// FFT window size
    pub fft_size: usize,
    /// Timestamp of capture
    pub timestamp: std::time::Instant,
}
```

**Frequency Data Format:**
- Length: `fft_size / 2` (Nyquist frequency limit)
- Values: Linear magnitude spectrum, normalized to [0.0, 1.0]
- Index 0: DC component (0 Hz)
- Index `fft_size/2 - 1`: Nyquist frequency

### `FrequencyBands`

Analyzed frequency band energies for audio reactivity.

```rust
#[derive(Clone, Debug, Default)]
pub struct FrequencyBands {
    /// Bass energy (0-250 Hz)
    pub bass: f32,
    /// Low-mid energy (250-500 Hz)
    pub low_mid: f32,
    /// Mid energy (500-2000 Hz)
    pub mid: f32,
    /// High-mid energy (2000-4000 Hz)
    pub high_mid: f32,
    /// High energy (4000+ Hz)
    pub high: f32,
    /// Overall RMS level
    pub overall: f32,
}
```

**Value Range:** All fields are normalized to [0.0, 1.0]

## Graphics Types

### `VisualMode`

Enumeration of available visual effects.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisualMode {
    /// Symmetrical mandala patterns with N-fold symmetry
    Kaleidoscope,
    /// Infinite tunnel effects with perspective depth
    Tunnel,
    /// Classic demoscene plasma with sine wave interference
    Plasma,
    /// Psychedelic text rendering with effects
    Text,
}
```

**Mode Characteristics:**
- **Kaleidoscope**: CPU-intensive, highly audio-reactive
- **Tunnel**: Moderate CPU usage, smooth animations
- **Plasma**: Low CPU usage, organic flowing patterns
- **Text**: Variable CPU usage, customizable content

### `EffectParams`

Comprehensive visual effect parameters.

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EffectParams {
    // Core animation parameters
    pub rotation: f32,              // Current rotation angle [0.0, 2π]
    pub auto_rotate: bool,          // Automatic rotation enable
    pub speed: f32,                 // Animation speed multiplier [0.1, 5.0]
    pub time_offset: f32,           // Phase offset for variation

    // Kaleidoscope-specific
    pub segments: i32,              // Symmetry segments [3, 16]
    pub zoom: f32,                  // Zoom level [0.5, 3.0]

    // Color parameters
    pub color_cycle_speed: f32,     // HSV hue cycling rate [0.1, 5.0]
    pub brightness: f32,            // Overall brightness [0.0, 2.0]
    pub contrast: f32,              // Contrast adjustment [0.5, 2.0]
    pub saturation: f32,            // Color saturation [0.0, 2.0]

    // Audio reactivity
    pub bass_intensity: f32,        // Bass band energy [0.0, 1.0]
    pub mid_intensity: f32,         // Mid band energy [0.0, 1.0]
    pub high_intensity: f32,        // High band energy [0.0, 1.0]
    pub audio_reactivity: f32,      // Audio response sensitivity [0.0, 2.0]

    // Current visual mode
    pub visual_mode: VisualMode,
}
```

### `RenderBuffer`

Pixel buffer for GPU rendering.

```rust
#[derive(Debug)]
pub struct RenderBuffer {
    /// RGBA pixel data
    pub pixels: Vec<u32>,
    /// Buffer width in pixels
    pub width: usize,
    /// Buffer height in pixels
    pub height: usize,
    /// Bytes per pixel (always 4 for RGBA)
    pub bytes_per_pixel: usize,
}

impl RenderBuffer {
    pub fn new(width: usize, height: usize) -> Self;
    pub fn clear(&mut self, color: u32);
    pub fn set_pixel(&mut self, x: usize, y: usize, color: u32);
    pub fn get_pixel(&self, x: usize, y: usize) -> u32;
    pub fn resize(&mut self, width: usize, height: usize);
}
```

**Color Format:** 32-bit RGBA (0xAABBGGRR on little-endian)

### `ColorRGB`

RGB color representation.

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorRGB {
    pub r: f32,  // Red component [0.0, 1.0]
    pub g: f32,  // Green component [0.0, 1.0]
    pub b: f32,  // Blue component [0.0, 1.0]
}

impl ColorRGB {
    pub fn new(r: f32, g: f32, b: f32) -> Self;
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self;
    pub fn to_u32(&self) -> u32;
    pub fn lerp(&self, other: &Self, t: f32) -> Self;
    pub fn gamma_correct(&self, gamma: f32) -> Self;
}
```

### `ColorHSV`

HSV color representation for smooth color cycling.

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorHSV {
    pub h: f32,  // Hue [0.0, 2π]
    pub s: f32,  // Saturation [0.0, 1.0]
    pub v: f32,  // Value/Brightness [0.0, 1.0]
}

impl ColorHSV {
    pub fn new(h: f32, s: f32, v: f32) -> Self;
    pub fn to_rgb(&self) -> ColorRGB;
    pub fn rotate_hue(&mut self, delta: f32);
    pub fn adjust_saturation(&mut self, factor: f32);
    pub fn adjust_brightness(&mut self, factor: f32);
}
```

## Input and Control Types

### `InputAction`

User input actions for interactive control.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    // Navigation
    ToggleRotation,        // SPACE - Toggle auto-rotation
    IncreaseSpeed,         // UP - Increase animation speed
    DecreaseSpeed,         // DOWN - Decrease animation speed
    IncreaseSegments,      // RIGHT - More kaleidoscope segments
    DecreaseSegments,      // LEFT - Fewer kaleidoscope segments

    // Visual adjustments
    IncreaseBrightness,    // + - Brighter colors
    DecreaseBrightness,    // - - Dimmer colors
    IncreaseContrast,      // SHIFT + UP
    DecreaseContrast,      // SHIFT + DOWN
    IncreaseSaturation,    // CTRL + UP
    DecreaseSaturation,    // CTRL + DOWN

    // Modes and presets
    NextMode,              // TAB - Cycle visual modes
    PreviousMode,          // SHIFT + TAB
    RandomizeParams,       // R - Randomize all parameters
    ResetToDefaults,       // ESC - Reset to default values

    // Preset management
    SavePreset(u8),        // 1-9 - Save to preset slot
    LoadPreset(u8),        // SHIFT + 1-9 - Load from preset slot

    // Interface
    ToggleHUD,             // H - Show/hide HUD overlay
    ToggleFullscreen,      // F11 - Fullscreen toggle
    TakeScreenshot,        // F12 - Capture screenshot

    // Audio
    ToggleAudioReactivity, // A - Enable/disable audio response
    IncreaseAudioSensitivity, // CTRL + UP
    DecreaseAudioSensitivity, // CTRL + DOWN

    // Exit
    Exit,                  // ALT + F4, CMD + Q
}
```

### `InputMapping`

Keyboard and mouse input mapping configuration.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputMapping {
    /// Key mappings to actions
    pub key_mappings: HashMap<Key, InputAction>,
    /// Mouse sensitivity for rotation control
    pub mouse_sensitivity: f32,
    /// Key repeat rate for continuous actions
    pub key_repeat_rate: Duration,
    /// Enable mouse control
    pub mouse_enabled: bool,
}
```

### `InputState`

Current state of user input.

```rust
#[derive(Debug, Default)]
pub struct InputState {
    /// Currently pressed keys
    pub pressed_keys: HashSet<Key>,
    /// Mouse position (normalized [0.0, 1.0])
    pub mouse_position: (f32, f32),
    /// Mouse button states
    pub mouse_buttons: HashMap<MouseButton, bool>,
    /// Mouse wheel delta
    pub wheel_delta: f32,
    /// Time of last input event
    pub last_input_time: Instant,
}
```

## Configuration Types

### `Config`

Main application configuration.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Audio processing configuration
    pub audio: AudioConfig,
    /// Graphics rendering configuration
    pub graphics: GraphicsConfig,
    /// Console output configuration
    pub console: ConsoleConfig,
    /// Visual effects configuration
    pub effects: EffectsConfig,
    /// Accessibility configuration
    pub accessibility: AccessibilityConfig,
    /// Performance tuning configuration
    pub performance: PerformanceConfig,
}
```

### `AudioConfig`

Audio processing settings.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    /// FFT window size (power of 2)
    pub fft_size: usize,
    /// Audio sample rate in Hz
    pub sample_rate: f32,
    /// Audio buffer size in frames
    pub buffer_size: usize,
    /// Input device name (None for default)
    pub input_device: Option<String>,
    /// Enable automatic gain control
    pub auto_gain: bool,
    /// Noise gate threshold [0.0, 1.0]
    pub noise_gate: f32,
}
```

### `GraphicsConfig`

Graphics rendering settings.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    /// Window width in pixels
    pub window_width: usize,
    /// Window height in pixels
    pub window_height: usize,
    /// Target frames per second
    pub target_fps: u32,
    /// Enable vertical synchronization
    pub vsync_enabled: bool,
    /// Enable fullscreen mode
    pub fullscreen: bool,
    /// Window title
    pub window_title: String,
}
```

### `ConsoleConfig`

Console visualization settings.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsoleConfig {
    /// Terminal output width in characters
    pub console_width: usize,
    /// Default visualization mode
    pub default_mode: String,
    /// Enable color output
    pub color_enabled: bool,
    /// Enable Unicode characters
    pub unicode_enabled: bool,
}
```

### `EffectsConfig`

Visual effects default settings.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectsConfig {
    /// Default kaleidoscope segments
    pub default_segments: i32,
    /// Default animation speed
    pub default_speed: f32,
    /// Default brightness level
    pub default_brightness: f32,
    /// Default audio reactivity
    pub default_audio_reactivity: f32,
    /// Enable auto-rotation by default
    pub auto_rotate: bool,
    /// Default visual mode
    pub default_mode: VisualMode,
}
```

## Accessibility Types

### `AccessibilityConfig`

Accessibility accommodations configuration.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityConfig {
    /// Color blindness accommodation
    pub colorblind_mode: ColorBlindMode,
    /// Motion sensitivity reduction [0.0, 1.0]
    pub motion_sensitivity: f32,
    /// High contrast mode
    pub high_contrast: bool,
    /// Reduce flashing effects
    pub reduced_flashing: bool,
    /// Enable audio cues for interface
    pub audio_cues_enabled: bool,
    /// Screen reader compatibility
    pub screen_reader_mode: bool,
}
```

### `ColorBlindMode`

Color blindness accommodation modes.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorBlindMode {
    /// No color blindness accommodation
    None,
    /// Protanopia (red color blindness)
    Protanopia,
    /// Deuteranopia (green color blindness)
    Deuteranopia,
    /// Tritanopia (blue color blindness)
    Tritanopia,
    /// Complete color blindness (monochrome)
    Monochrome,
}
```

## Performance Types

### `PerformanceConfig`

Performance tuning settings.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    /// Enable CPU-specific optimizations
    pub cpu_optimization: bool,
    /// Memory limit in megabytes
    pub memory_limit_mb: usize,
    /// Thread pool size for parallel processing
    pub thread_pool_size: usize,
    /// Enable performance profiling
    pub profiling_enabled: bool,
    /// Frame time smoothing factor [0.0, 1.0]
    pub frame_smoothing: f32,
}
```

### `PerformanceMetrics`

Runtime performance measurements.

```rust
#[derive(Debug, Clone, Default)]
pub struct PerformanceMetrics {
    /// Current frames per second
    pub fps: f32,
    /// Average frame time in milliseconds
    pub frame_time_ms: f32,
    /// CPU usage percentage
    pub cpu_usage: f32,
    /// Memory usage in megabytes
    pub memory_usage_mb: f32,
    /// Audio processing latency in milliseconds
    pub audio_latency_ms: f32,
    /// GPU usage percentage (if available)
    pub gpu_usage: Option<f32>,
}
```

## Error Types

### `RetroViewError`

Application-specific error types.

```rust
#[derive(Debug, thiserror::Error)]
pub enum RetroViewError {
    #[error("Audio initialization failed: {0}")]
    AudioInit(String),

    #[error("Graphics initialization failed: {0}")]
    GraphicsInit(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("File operation failed: {0}")]
    FileOperation(String),

    #[error("Unsupported audio format: {0}")]
    UnsupportedFormat(String),

    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    #[error("Resource not found: {0}")]
    ResourceNotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Device not available: {0}")]
    DeviceUnavailable(String),

    #[error("Internal error: {0}")]
    Internal(String),
}
```

### `AudioError`

Audio-specific error types.

```rust
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("Device not found: {0}")]
    DeviceNotFound(String),

    #[error("Unsupported sample rate: {0}")]
    UnsupportedSampleRate(f32),

    #[error("Buffer overflow")]
    BufferOverflow,

    #[error("Stream error: {0}")]
    StreamError(String),

    #[error("Codec error: {0}")]
    CodecError(String),
}
```

## Utility Types

### `Rectangle`

2D rectangle for layout and collision detection.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rectangle {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self;
    pub fn contains_point(&self, x: f32, y: f32) -> bool;
    pub fn intersects(&self, other: &Rectangle) -> bool;
    pub fn center(&self) -> (f32, f32);
}
```

### `Vec2` and `Vec3`

2D and 3D vector types for mathematical operations.

```rust
// Re-exported from glam crate
pub use glam::{Vec2, Vec3, Vec4};

// Common vector operations used in effects:
// Vec2::new(x, y) - Create 2D vector
// Vec3::new(x, y, z) - Create 3D vector
// vec.length() - Vector magnitude
// vec.normalize() - Unit vector
// vec.dot(other) - Dot product
// vec.cross(other) - Cross product (Vec3 only)
```

### `Duration` and `Instant`

Time-related types for animations and timing.

```rust
// Re-exported from std::time
pub use std::time::{Duration, Instant};

// Common usage patterns:
let start_time = Instant::now();
let elapsed = start_time.elapsed();
let frame_duration = Duration::from_millis(16); // 60 FPS
```

## Serialization Support

Most configuration and state types support serialization via Serde:

```rust
use serde::{Serialize, Deserialize};

// Save configuration to JSON
let config = Config::default();
let json = serde_json::to_string_pretty(&config)?;

// Load configuration from TOML
let toml_content = std::fs::read_to_string("config.toml")?;
let config: Config = toml::from_str(&toml_content)?;

// Save effect parameters
let params = EffectParams::new();
let serialized = bincode::serialize(&params)?;
```

## Type Conversion Utilities

Conversion between related types:

```rust
// Audio source from string
impl From<String> for AudioSource {
    fn from(s: String) -> Self {
        match s.as_str() {
            "demo" => AudioSource::Demo,
            path if Path::new(path).exists() => AudioSource::File(path.to_string()),
            device => AudioSource::Device(device.to_string()),
        }
    }
}

// Visual mode from string
impl std::str::FromStr for VisualMode {
    type Err = RetroViewError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "kaleidoscope" => Ok(VisualMode::Kaleidoscope),
            "tunnel" => Ok(VisualMode::Tunnel),
            "plasma" => Ok(VisualMode::Plasma),
            "text" => Ok(VisualMode::Text),
            _ => Err(RetroViewError::InvalidParameter(format!("Unknown visual mode: {}", s))),
        }
    }
}

// Color RGB to u32
impl From<ColorRGB> for u32 {
    fn from(color: ColorRGB) -> Self {
        let r = (color.r.clamp(0.0, 1.0) * 255.0) as u32;
        let g = (color.g.clamp(0.0, 1.0) * 255.0) as u32;
        let b = (color.b.clamp(0.0, 1.0) * 255.0) as u32;
        0xFF000000 | (r << 16) | (g << 8) | b
    }
}
```

This comprehensive type reference covers all major data structures and types used throughout the RetroView API, providing clear documentation for their usage and relationships.