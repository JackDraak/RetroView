# RetroView Features Documentation

A comprehensive guide to RetroView's professional audio visualization features, including advanced user interface, accessibility support, and preset management systems.

## Visual Effects Overview

### Kaleidoscope Mode 🎆
The kaleidoscope effect creates symmetrical, mandala-like patterns using mathematical transformations inspired by Jeff Minter's psychedelic visualizers.

**Mathematical Foundation:**
- **Polar Coordinates**: Converts screen coordinates to angle/radius for symmetry
- **Folding Algorithm**: Creates N-fold symmetry by folding angles within segments
- **Audio Reactivity**: Bass frequencies modulate segment count and zoom levels

**Interactive Parameters:**
- **Segments** (←/→): 3-16 symmetrical sections (bass-reactive +0-4)
- **Rotation** (auto/manual): Continuous rotation with mid-frequency modulation
- **Zoom**: Bass-driven zoom effects for dynamic scaling
- **Pattern Layers**: Multiple sine wave patterns for complexity

**Audio Mapping:**
- **Bass (0-8 bins)**: Drives zoom and segment count
- **Mid (16-32 bins)**: Controls rotation speed and pattern flow
- **High (40-56 bins)**: Modulates color cycling and brightness

### Tunnel Mode 🌀
Creates infinite tunnel effects with spiraling patterns, inspired by classic demoscene visuals.

**Technical Implementation:**
- **Depth Calculation**: `1.0 / (radius + 0.1)` creates perspective depth
- **Spiral Mathematics**: Combines radial depth with angular rotation
- **Ring Patterns**: Sine waves create concentric rings moving through time

**Audio Reactivity:**
- **Bass**: Controls tunnel depth and movement speed
- **Mid**: Drives spiral rotation and twist effects
- **High**: Modulates ring frequency and brightness pulses

**Visual Elements:**
- **Center Glow**: Exponential falloff creates bright tunnel entrance
- **Moving Rings**: Concentric circles travel toward viewer
- **Color Cycling**: HSV color space for smooth transitions

### Plasma Mode ⚡
Classic demoscene plasma effects with flowing, organic patterns.

**Algorithm Details:**
- **Multi-layer Sine Waves**: 4 overlapping sine patterns
- **Spatial Frequency**: Different X/Y frequencies create interference
- **Temporal Evolution**: Time-based animation for flowing motion

**Audio Integration:**
- **Bass**: Modulates primary wave frequencies
- **Mid**: Controls distortion and warping effects
- **High**: Drives color cycling speed
- **Overall Level**: Creates pulsing intensity effects

**Pattern Components:**
1. **Horizontal Waves**: `sin(x * 10.0 + time + bass * 5.0)`
2. **Radial Waves**: `sin((x² + y²) * 50.0 + time * 2.0 + mid * 10.0)`
3. **Vertical Waves**: `sin(y * 8.0 + time * 1.5 + high * 3.0)`
4. **Distorted Waves**: Audio-reactive spatial distortion

### Text Mode 📝
Psychedelic text effects with real-time editing capabilities.

**Technical Implementation:**
- **Real-time Editing**: Live text input with cursor navigation
- **Character Rendering**: Custom font rendering with audio reactivity
- **Text Warping**: Audio-driven spatial distortion effects
- **Color Cycling**: HSV-based text coloring with frequency mapping

**Interactive Features:**
- **Text Entry**: Type any text for instant visualization
- **Cursor Navigation**: Left/right arrow key navigation
- **Character Effects**: Individual character audio reactivity
- **Backspace Support**: Real-time text deletion

**Audio Integration:**
- **Bass**: Controls text warping and spatial effects
- **Mid**: Drives color cycling and brightness
- **High**: Modulates individual character animations
- **Overall Level**: Creates pulsing intensity effects

### Console Modes 📟

#### Spectrum Analyzer
- **FFT Visualization**: Real-time frequency domain display
- **Rainbow Colors**: ANSI color cycling (Red→Orange→Yellow→Green→Cyan→Blue)
- **Logarithmic Scaling**: Perceptually linear frequency response
- **Dynamic Range**: Automatic gain control for optimal display

#### Vertical Bars
- **Bar Height**: Proportional to frequency magnitude
- **Color Mapping**: Frequency-based color assignment
- **Smooth Animation**: Interpolated transitions between frames
- **Customizable Width**: Adjustable terminal width (40-200 chars)

#### Waveform Display
- **Time Domain**: Raw audio signal visualization
- **Oscilloscope Style**: Classic analog scope appearance
- **Trigger System**: Stable waveform display
- **Amplitude Scaling**: Automatic level adjustment

## Audio Processing Pipeline

### FFT Analysis
```rust
// Configurable FFT sizes: 512, 1024, 2048, 4096, 8192
let mut planner = FftPlanner::new();
let fft = planner.plan_fft_forward(fft_size);

// Windowing function (Hann window)
for (i, sample) in buffer.iter_mut().enumerate() {
    let window = 0.5 * (1.0 - (2.0 * PI * i as f32 / (fft_size - 1) as f32).cos());
    *sample *= window;
}
```

### Frequency Band Analysis
The audio spectrum is divided into perceptually meaningful bands:

- **Bass** (0-8 bins): 0-344 Hz @ 44.1kHz sample rate
- **Mid** (16-32 bins): 688-1378 Hz
- **High** (40-56 bins): 1722-2410 Hz

Each band is averaged and scaled to drive different visual parameters.

### Audio Sources

#### Demo Mode
```rust
// Simulated multi-frequency audio for testing
let bass_freq = 60.0;      // Deep bass
let mid_freq = 440.0;      // Musical A4
let high_freq = 2000.0;    // Presence range

// Combined waveform with time-based modulation
let sample = bass_amp * (bass_freq * t).sin() +
             mid_amp * (mid_freq * t).sin() +
             high_amp * (high_freq * t).sin();
```

#### Device Capture
- **CPAL Integration**: Cross-platform audio input
- **Real-time Buffering**: Low-latency circular buffers
- **Format Conversion**: Automatic sample rate/format handling
- **Error Recovery**: Graceful fallback to demo mode

#### File Playback
- **Symphonia Support**: MP3, FLAC, WAV, OGG formats
- **Streaming Decode**: Memory-efficient large file handling
- **Metadata Extraction**: Song info and duration
- **Playback Control**: Seek, pause, loop capabilities

## Interactive Controls

### Real-time Parameter Adjustment

#### Kaleidoscope Controls
- **SPACE**: Toggle auto-rotation (manual vs. automated)
- **↑/↓**: Speed multiplier (0.1x to 5.0x)
- **←/→**: Segment count (3 to 16 segments)
- **R**: Randomize all parameters

#### Effect Parameters
```rust
pub struct EffectParams {
    rotation: f32,           // Current rotation angle
    auto_rotate: bool,       // Automatic rotation enable
    speed: f32,             // Animation speed multiplier
    segments: i32,          // Kaleidoscope segments
    zoom: f32,              // Zoom level
    time_offset: f32,       // Phase offset for variation
}
```

### Parameter Ranges
- **Rotation**: 0.0 to 2π radians (continuous)
- **Speed**: 0.1 to 5.0 (logarithmic scaling)
- **Segments**: 3 to 16 (integer steps)
- **Zoom**: 0.5 to 3.0 (exponential scaling)

## Performance Characteristics

### Rendering Performance
- **Target**: 60 FPS (16.67ms frame time)
- **Resolution**: 800x600 (480,000 pixels)
- **Color Depth**: 32-bit RGBA (4 bytes per pixel)
- **Memory Usage**: ~1.8MB frame buffer

### CPU Utilization
- **FFT Processing**: ~5-10% CPU (2048 samples)
- **Pixel Rendering**: ~15-25% CPU (kaleidoscope mode)
- **Audio I/O**: ~1-2% CPU
- **Total**: ~20-35% CPU on modern hardware

### Memory Profile
- **Audio Buffers**: ~64KB (circular buffers)
- **FFT Workspace**: ~32KB (complex numbers)
- **Frame Buffer**: ~1.8MB (RGB pixel data)
- **Total Runtime**: ~2-3MB

### Optimization Techniques
- **SIMD Instructions**: Vectorized trigonometric functions
- **Pre-computed Tables**: Sine/cosine lookup tables
- **Buffer Reuse**: Minimize allocations in hot paths
- **Async Processing**: Audio and rendering on separate threads

## Configuration System

### Feature Flags
```toml
[features]
default = ["audio", "graphics"]
audio = ["cpal", "symphonia"]
graphics = ["minifb", "glam"]
demo-only = []
```

### Runtime Configuration
```rust
pub struct Config {
    fft_size: usize,        // 512, 1024, 2048, 4096, 8192
    sample_rate: f32,       // 44100, 48000 Hz
    buffer_size: usize,     // Audio buffer frames
    window_width: usize,    // GPU window width
    window_height: usize,   // GPU window height
    console_width: usize,   // Terminal columns
}
```

### Command Line Interface
```bash
# All supported arguments
retroview [OPTIONS]
  -i, --input <INPUT>           # Audio source
  -f, --fft-size <FFT_SIZE>     # FFT window size
  -m, --mode <MODE>             # Visualization mode
  -g, --graphics <GRAPHICS>     # Rendering backend
  -w, --width <WIDTH>           # Console width
```

## Platform Support

### Operating Systems
- **Linux**: Full support (ALSA, PulseAudio, JACK)
- **Windows**: Full support (WASAPI, DirectSound)
- **macOS**: Full support (CoreAudio)

### Dependencies
- **Required**: Rust 1.70+, minimal system libraries
- **Optional**: Audio development libraries for device capture
- **Graphics**: Software rendering (no GPU drivers required)

### Build Configurations
1. **Full Features**: All audio and graphics capabilities
2. **Demo Only**: No audio dependencies, demo mode only
3. **Console Only**: Terminal output, no GPU rendering
4. **Graphics Only**: GPU rendering with simulated audio

## Mathematical Foundations

### Color Space Transformations
```rust
// HSV to RGB conversion for smooth color cycling
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Vec3 {
    let h = h / (2.0 * PI) * 6.0;  // Normalize hue
    let c = v * s;                 // Chroma
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;                 // Lightness adjustment

    // RGB values based on hue sector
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

### Kaleidoscope Mathematics
```rust
// Polar coordinate transformation
let angle = uv.y.atan2(uv.x);
let radius = uv.length();

// N-fold symmetry folding
let slice_angle = 2.0 * PI / segments as f32;
let folded_angle = ((angle % slice_angle) - slice_angle * 0.5).abs();

// Convert back to Cartesian for pattern generation
let kaleid_uv = Vec2::new(
    folded_angle.cos() * radius,
    folded_angle.sin() * radius,
);
```

## Advanced User Interface Features

### Professional HUD Overlay System
RetroView features a sophisticated HUD (Heads-Up Display) overlay with constructivist design principles.

**Design Philosophy:**
- **Constructivist Aesthetics**: Clean geometric elements with strategic color usage
- **Strategic Red Accents**: Important actions highlighted with signature red color
- **Information Hierarchy**: Clear visual organization of UI elements
- **Non-intrusive Display**: Overlay doesn't interfere with visual effects

**HUD Components:**
- **Parameter Display**: Real-time parameter values with visual bars
- **Help Panel**: Context-sensitive help with slide-in animations
- **Feedback Messages**: Status updates with color-coded priority
- **Action Indicators**: Visual confirmation of user inputs

### Advanced Input Controller
Enterprise-grade input handling with customizable key bindings.

**Key Features:**
- **Action-based System**: Abstract input actions mapped to keys
- **Modifier Support**: Shift, Ctrl combinations for extended functionality
- **Key Repeat**: Smooth parameter adjustment with held keys
- **Text Input Mode**: Full character input with cursor navigation
- **Feedback Integration**: Visual and audio confirmation of actions

**Input Mapping Categories:**
```rust
// Primary navigation actions (red accent category)
SPACE -> ToggleAutoRotate
S -> SwitchMode
T -> ToggleTextEdit
R -> Randomize

// Parameter adjustment actions
Up/Down -> Speed control
Left/Right -> Segment/Navigation control
+/- -> Volume control

// Advanced features
TAB -> NextPreset
SHIFT+TAB -> PreviousPreset
SHIFT+S -> SavePreset
H -> ShowHelp
```

### Preset Management System
Professional preset management with categories and persistent storage.

**Preset Categories:**
- **Factory**: Built-in presets demonstrating various effects
- **User**: Custom presets created by users
- **Favorites**: Starred presets for quick access
- **Recent**: Most recently used presets

**Factory Presets:**
1. **Classic Kaleidoscope**: Jeff Minter-style moderate rotation
2. **Hypnotic Spiral**: Fast tunnel with intense feedback
3. **Gentle Plasma**: Smooth plasma waves with soft reactivity
4. **Psychedelic Text**: Text mode with maximum effects
5. **Minimal Geometry**: Clean constructivist aesthetics

**Preset Features:**
- **JSON Serialization**: Human-readable preset files
- **Import/Export**: Share presets between users
- **Usage Tracking**: Automatically track most-used presets
- **Tagging System**: Organize presets with descriptive tags
- **Auto-save**: Automatic persistence of user presets

### Accessibility Support
Enterprise-grade accessibility features following WCAG guidelines.

**Visual Accessibility:**
- **High Contrast Mode**: Enhanced contrast for better visibility
- **Color Blind Support**: Protanopia, Deuteranopia, Tritanopia, and Monochrome modes
- **Brightness Adjustment**: Customizable brightness levels
- **Reduced Motion**: Option to minimize animations

**Color Blind Support Matrix:**
```rust
// Protanopia (red-weak)
matrix: [
    [0.567, 0.433, 0.000],
    [0.558, 0.442, 0.000],
    [0.000, 0.242, 0.758]
]

// Deuteranopia (green-weak)
matrix: [
    [0.625, 0.375, 0.000],
    [0.700, 0.300, 0.000],
    [0.000, 0.300, 0.700]
]

// Tritanopia (blue-weak)
matrix: [
    [0.950, 0.050, 0.000],
    [0.000, 0.433, 0.567],
    [0.000, 0.475, 0.525]
]
```

**Audio Accessibility:**
- **Audio Cues**: Optional sound feedback for actions
- **Screen Reader Mode**: Text output for screen readers
- **Keyboard Navigation**: Full keyboard accessibility
- **Audio Feedback**: Customizable volume levels

**Navigation Features:**
- **Tab Order**: Logical navigation sequence
- **Focus Indicators**: Clear visual focus indicators
- **Alternative Input**: Support for various input methods
- **Help Integration**: Context-sensitive accessibility help

## Audio Output System

### Built-in Audio Synthesis
RetroView includes comprehensive audio output capabilities.

**Audio Features:**
- **Real-time Synthesis**: Generate audio for visualization
- **Multi-frequency Generation**: Bass, mid, and treble components
- **Volume Control**: Real-time audio level adjustment
- **Playback Controls**: Play/pause functionality
- **Demo Mode Integration**: Seamless audio generation

**Synthesis Parameters:**
```rust
// Audio frequency components
let bass_freq = 60.0;      // Deep bass foundation
let mid_freq = 440.0;      // Musical A4 reference
let high_freq = 2000.0;    // Presence range

// Time-based modulation for dynamic audio
let sample = bass_amp * (bass_freq * t).sin() +
             mid_amp * (mid_freq * t).sin() +
             high_amp * (high_freq * t).sin();
```

## Real-time Parameter System

### Dynamic Parameter Updates
- **Live Adjustment**: All parameters adjustable in real-time
- **Visual Feedback**: Immediate parameter change confirmation
- **Range Constraints**: Proper min/max validation
- **Smooth Transitions**: Interpolated parameter changes

**Parameter Categories:**
- **Speed Control**: 0.1x to 5.0x multiplier with logarithmic scaling
- **Segment Count**: 3 to 16 kaleidoscope segments
- **Zoom Level**: 0.5x to 3.0x with exponential scaling
- **Volume**: 0.0 to 2.0 with real-time audio adjustment
- **Warp Intensity**: 0.0 to 1.0 for text and plasma effects
- **Pulse Frequency**: 0.5 to 2.0 Hz for rhythm sync

This comprehensive documentation covers all major features and technical aspects of RetroView, providing both user guidance and developer insights into the implementation.