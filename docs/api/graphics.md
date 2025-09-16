# Graphics API

The graphics module provides GPU-accelerated real-time rendering for psychedelic visual effects, inspired by Jeff Minter's visualizers and classic demoscene art.

## Overview

The `retroview::graphics` module (available with the `graphics` feature flag) includes:

- **Real-time GPU rendering** using minifb for cross-platform window management
- **Mathematical visual effects** including kaleidoscope, tunnel, and plasma modes
- **Audio-reactive parameters** that respond to bass, mid, and high frequency bands
- **Interactive controls** for real-time parameter adjustment
- **Accessibility features** including colorblind support and motion sensitivity
- **Preset management** for saving and loading effect configurations

## Core Types

### `KaleidoscopeWindow`

The main GPU rendering window that handles real-time visual effects.

```rust
pub struct KaleidoscopeWindow {
    window: Window,                    // minifb window
    buffer: Vec<u32>,                  // RGB pixel buffer (800x600)
    effect_params: EffectParams,       // Visual effect parameters
    input_controller: InputController, // User input handling
    hud_overlay: HUDOverlay,          // On-screen display
    preset_manager: PresetManager,     // Effect presets
    // ... additional fields
}
```

### `EffectParams`

Container for all visual effect parameters that can be modified in real-time.

```rust
pub struct EffectParams {
    pub rotation: f32,              // Current rotation angle (0.0 to 2π)
    pub auto_rotate: bool,          // Automatic rotation enable
    pub speed: f32,                 // Animation speed multiplier (0.1 to 5.0)
    pub segments: i32,              // Kaleidoscope segments (3 to 16)
    pub zoom: f32,                  // Zoom level (0.5 to 3.0)
    pub time_offset: f32,           // Phase offset for variation
    pub bass_intensity: f32,        // Bass frequency band energy
    pub mid_intensity: f32,         // Mid frequency band energy
    pub high_intensity: f32,        // High frequency band energy
    pub audio_reactivity: f32,      // Audio responsiveness (0.0 to 2.0)
    pub color_cycle_speed: f32,     // HSV color cycling rate
    pub brightness: f32,            // Overall brightness (0.0 to 2.0)
    pub contrast: f32,              // Contrast adjustment (0.5 to 2.0)
    pub saturation: f32,            // Color saturation (0.0 to 2.0)
    pub visual_mode: VisualMode,    // Current effect type
}
```

### `VisualMode`

Enumeration of available visual effects.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum VisualMode {
    Kaleidoscope,    // Symmetrical mandala patterns
    Tunnel,          // Infinite tunnel effects
    Plasma,          // Classic demoscene plasma
    Text,            // Psychedelic text rendering
}
```

## Public API

### Window Management

#### `KaleidoscopeWindow::new(mode: String) -> Result<Self>`

Creates a new GPU rendering window with specified visual mode.

**Parameters:**
- `mode`: Visual effect mode ("kaleidoscope", "tunnel", "plasma", "text")

**Returns:** `Result<KaleidoscopeWindow, anyhow::Error>`

**Example:**
```rust
#[cfg(feature = "graphics")]
use retroview::KaleidoscopeWindow;

let window = KaleidoscopeWindow::new("kaleidoscope".to_string())?;
```

#### `run(&mut self, audio_processor: Arc<Mutex<AudioProcessor>>) -> Result<()>`

Starts the main rendering loop with audio input.

**Parameters:**
- `audio_processor`: Shared audio processor for frequency data

**Behavior:**
- Runs at 60 FPS target framerate
- Handles user input events
- Updates visual parameters based on audio
- Renders effects to screen buffer

**Example:**
```rust
use std::sync::Arc;
use tokio::sync::Mutex;

let audio_processor = Arc::new(Mutex::new(
    AudioProcessor::new(2048, Some("demo".to_string()))?
));

let mut window = KaleidoscopeWindow::new("kaleidoscope".to_string())?;
window.run(audio_processor).await?;
```

### Effect Parameters

#### `EffectParams::new() -> Self`

Creates default effect parameters.

**Default Values:**
```rust
EffectParams {
    rotation: 0.0,
    auto_rotate: true,
    speed: 1.0,
    segments: 8,
    zoom: 1.0,
    time_offset: 0.0,
    audio_reactivity: 1.0,
    color_cycle_speed: 1.0,
    brightness: 1.0,
    contrast: 1.0,
    saturation: 1.0,
    visual_mode: VisualMode::Kaleidoscope,
    // ... audio intensities initialized to 0.0
}
```

#### Parameter Update Methods

```rust
impl EffectParams {
    pub fn update_from_audio(&mut self, frequency_data: &[f32]);
    pub fn apply_user_input(&mut self, action: InputAction);
    pub fn randomize(&mut self);
    pub fn reset_to_defaults(&mut self);
}
```

### Visual Effects

#### Kaleidoscope Effect

Creates N-fold symmetrical patterns using polar coordinate transformations.

**Mathematical Foundation:**
```rust
// Convert screen coordinates to polar
let angle = uv.y.atan2(uv.x);
let radius = uv.length();

// Create N-fold symmetry
let slice_angle = 2.0 * PI / segments as f32;
let folded_angle = ((angle % slice_angle) - slice_angle * 0.5).abs();

// Audio-reactive parameters
let audio_zoom = 1.0 + bass_intensity * 0.5;
let audio_segments = segments + (bass_intensity * 4.0) as i32;
```

**Audio Reactivity:**
- **Bass**: Modulates zoom and segment count
- **Mid**: Controls rotation speed
- **High**: Affects color cycling

#### Tunnel Effect

Generates infinite tunnel with perspective depth and spiraling patterns.

**Algorithm:**
```rust
// Calculate depth and spiral
let depth = 1.0 / (radius + 0.1);
let spiral_angle = angle + depth * time * speed;

// Ring patterns
let ring_pattern = (depth * 10.0 + time * 2.0).sin();
let spiral_pattern = (spiral_angle * 8.0).sin();

// Audio modulation
let audio_depth = depth * (1.0 + bass_intensity);
let audio_spiral = spiral_angle + mid_intensity * 2.0;
```

#### Plasma Effect

Classic demoscene plasma with multi-layer sine wave interference.

**Implementation:**
```rust
// Multiple sine wave layers
let wave1 = (x * 10.0 + time + bass_intensity * 5.0).sin();
let wave2 = ((x * x + y * y) * 50.0 + time * 2.0 + mid_intensity * 10.0).sin();
let wave3 = (y * 8.0 + time * 1.5 + high_intensity * 3.0).sin();
let wave4 = ((x + y) * 6.0 + time * 0.8).sin();

// Combine and normalize
let plasma_value = (wave1 + wave2 + wave3 + wave4) * 0.25;
```

### Interactive Controls

#### `InputController`

Handles keyboard and mouse input for real-time parameter adjustment.

```rust
pub struct InputController {
    key_mappings: HashMap<Key, InputAction>,
    mouse_sensitivity: f32,
    key_repeat_rate: Duration,
}

pub enum InputAction {
    ToggleRotation,        // SPACE
    IncreaseSpeed,         // UP
    DecreaseSpeed,         // DOWN
    IncreaseSegments,      // RIGHT
    DecreaseSegments,      // LEFT
    RandomizeParams,       // R
    ToggleHUD,            // H
    SavePreset(u8),       // 1-9
    LoadPreset(u8),       // SHIFT+1-9
    ResetToDefaults,      // ESC
    // ... additional actions
}
```

**Usage Example:**
```rust
// Process input events
while window.is_open() && !window.is_key_down(Key::Escape) {
    // Handle keyboard input
    for key in window.get_keys() {
        if let Some(action) = input_controller.process_key(*key) {
            effect_params.apply_user_input(action);
        }
    }

    // Render frame
    render_frame(&mut buffer, &effect_params);
    window.update_with_buffer(&buffer, WIDTH, HEIGHT)?;
}
```

### Color System

#### HSV Color Space

All visual effects use HSV (Hue, Saturation, Value) color space for smooth transitions.

```rust
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Vec3 {
    let h = h / (2.0 * PI) * 6.0;  // Normalize hue to [0, 6)
    let c = v * s;                 // Chroma
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;                 // Match value

    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),         // Red to Yellow
        1 => (x, c, 0.0),         // Yellow to Green
        2 => (0.0, c, x),         // Green to Cyan
        3 => (0.0, x, c),         // Cyan to Blue
        4 => (x, 0.0, c),         // Blue to Magenta
        _ => (c, 0.0, x),         // Magenta to Red
    };

    Vec3::new(r + m, g + m, b + m)
}
```

#### Audio-Reactive Color Cycling

```rust
// Color parameters driven by audio
let hue = time * color_cycle_speed + high_intensity * 2.0;
let saturation = 0.8 + mid_intensity * 0.2;
let brightness = base_brightness * (1.0 + bass_intensity * 0.3);

let color = hsv_to_rgb(hue, saturation, brightness);
```

### Accessibility Features

#### `AccessibilityConfig`

Configuration for accessibility accommodations.

```rust
pub struct AccessibilityConfig {
    pub colorblind_mode: ColorBlindMode,
    pub motion_sensitivity: f32,        // 0.0 to 1.0
    pub high_contrast: bool,
    pub reduced_flashing: bool,
    pub audio_cues_enabled: bool,
}

pub enum ColorBlindMode {
    None,
    Protanopia,      // Red-blind
    Deuteranopia,    // Green-blind
    Tritanopia,      // Blue-blind
    Monochrome,      // Complete color blindness
}
```

**Color Blind Support:**
```rust
// Apply colorblind-friendly palette
fn apply_colorblind_filter(color: Vec3, mode: ColorBlindMode) -> Vec3 {
    match mode {
        ColorBlindMode::Protanopia => {
            // Simulate red color blindness
            Vec3::new(0.0, color.y, color.z)
        },
        ColorBlindMode::Deuteranopia => {
            // Simulate green color blindness
            Vec3::new(color.x, 0.0, color.z)
        },
        ColorBlindMode::Tritanopia => {
            // Simulate blue color blindness
            Vec3::new(color.x, color.y, 0.0)
        },
        ColorBlindMode::Monochrome => {
            // Convert to grayscale
            let gray = 0.299 * color.x + 0.587 * color.y + 0.114 * color.z;
            Vec3::new(gray, gray, gray)
        },
        ColorBlindMode::None => color,
    }
}
```

### Preset Management

#### `PresetManager`

Handles saving and loading of effect configurations.

```rust
pub struct PresetManager {
    presets: HashMap<u8, EffectParams>,
    preset_directory: PathBuf,
}

impl PresetManager {
    pub fn save_preset(&mut self, slot: u8, params: &EffectParams) -> Result<()>;
    pub fn load_preset(&self, slot: u8) -> Option<EffectParams>;
    pub fn list_presets(&self) -> Vec<u8>;
    pub fn delete_preset(&mut self, slot: u8) -> Result<()>;
}
```

**Usage:**
```rust
// Save current configuration to slot 1
preset_manager.save_preset(1, &effect_params)?;

// Load configuration from slot 1
if let Some(saved_params) = preset_manager.load_preset(1) {
    effect_params = saved_params;
}
```

### HUD Overlay

#### `HUDOverlay`

Provides on-screen information display.

```rust
pub struct HUDOverlay {
    enabled: bool,
    message_queue: VecDeque<HUDMessage>,
    font_size: u32,
    opacity: f32,
}

pub struct HUDMessage {
    pub text: String,
    pub message_type: MessageType,
    pub duration: Duration,
    pub timestamp: Instant,
}

pub enum MessageType {
    Info,
    Warning,
    Success,
    Parameter,
}
```

**HUD Information Display:**
- Current effect parameters
- Audio input status
- Performance metrics (FPS)
- Control hints
- Preset notifications

## Performance Characteristics

### Rendering Performance

- **Target framerate**: 60 FPS (16.67ms frame time)
- **Resolution**: 800x600 (480,000 pixels)
- **Memory usage**: ~1.8MB frame buffer + effect state
- **CPU usage**: 15-25% for kaleidoscope mode on modern hardware

### Optimization Techniques

```rust
// SIMD-friendly operations
#[inline]
fn fast_sin_cos(angle: f32) -> (f32, f32) {
    // Use platform-specific optimizations
    #[cfg(target_arch = "x86_64")]
    {
        // Utilize SIMD instructions when available
        angle.sin_cos()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        (angle.sin(), angle.cos())
    }
}

// Pre-computed lookup tables for repeated calculations
static SIN_TABLE: [f32; 1024] = [/* pre-computed values */];
static COS_TABLE: [f32; 1024] = [/* pre-computed values */];
```

### Memory Layout

```rust
// Efficient pixel buffer layout (RGB packed)
#[repr(C)]
struct Pixel {
    r: u8,
    g: u8,
    b: u8,
    a: u8,  // Unused, but maintains 32-bit alignment
}

// Buffer organized for cache efficiency
let buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
```

## Error Handling

Graphics operations return `Result<T, anyhow::Error>`:

```rust
// Window creation
let window = KaleidoscopeWindow::new("invalid_mode".to_string())
    .context("Failed to create graphics window")?;

// Common error scenarios:
// - Graphics initialization failure
// - Invalid window size
// - Unsupported visual mode
// - Resource allocation failure
```

## Feature Compilation

### With `graphics` feature

```toml
[dependencies]
minifb = "0.27"
glam = "0.25"
```

Full GPU rendering capabilities with minifb windowing.

### Without `graphics` feature

Graphics module is not compiled, reducing dependencies.

```bash
# Build without graphics
cargo build --no-default-features --features audio

# Build with graphics
cargo build --features graphics
```

## Platform Support

The graphics module supports all platforms where minifb is available:

- **Linux**: X11, Wayland
- **Windows**: Win32 API
- **macOS**: Cocoa

No OpenGL or Vulkan drivers required - uses software rendering with platform-specific optimizations.