# Utilities API

The utilities module provides configuration management, helper functions, and common utilities used throughout the RetroView application.

## Overview

The `retroview::utils` module contains supporting functionality:

- **Configuration management** with TOML file support
- **File system utilities** for audio file handling
- **Mathematical helpers** for visual effects
- **Performance utilities** for timing and profiling
- **Logging and debugging** support

## Core Types

### `Config`

Main configuration structure for RetroView settings.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    // Audio settings
    pub fft_size: usize,
    pub sample_rate: f32,
    pub buffer_size: usize,
    pub input_device: Option<String>,

    // Graphics settings
    pub window_width: usize,
    pub window_height: usize,
    pub target_fps: u32,
    pub vsync_enabled: bool,

    // Console settings
    pub console_width: usize,
    pub default_mode: String,

    // Visual effect settings
    pub default_segments: i32,
    pub default_speed: f32,
    pub default_brightness: f32,
    pub auto_rotate: bool,

    // Accessibility settings
    pub colorblind_mode: String,
    pub motion_sensitivity: f32,
    pub high_contrast: bool,
    pub reduced_flashing: bool,

    // Performance settings
    pub cpu_optimization: bool,
    pub memory_limit_mb: usize,
    pub thread_pool_size: usize,
}
```

## Public API

### Configuration Management

#### `Config::default() -> Self`

Creates a configuration with sensible default values.

**Default Values:**
```rust
impl Default for Config {
    fn default() -> Self {
        Self {
            // Audio defaults
            fft_size: 2048,
            sample_rate: 44100.0,
            buffer_size: 1024,
            input_device: None,

            // Graphics defaults
            window_width: 800,
            window_height: 600,
            target_fps: 60,
            vsync_enabled: true,

            // Console defaults
            console_width: 80,
            default_mode: "spectrum".to_string(),

            // Effect defaults
            default_segments: 8,
            default_speed: 1.0,
            default_brightness: 1.0,
            auto_rotate: true,

            // Accessibility defaults
            colorblind_mode: "none".to_string(),
            motion_sensitivity: 1.0,
            high_contrast: false,
            reduced_flashing: false,

            // Performance defaults
            cpu_optimization: true,
            memory_limit_mb: 512,
            thread_pool_size: 4,
        }
    }
}
```

#### `Config::load_from_file<P: AsRef<Path>>(path: P) -> Result<Self>`

Loads configuration from a TOML file.

**Parameters:**
- `path`: Path to configuration file

**Returns:** `Result<Config, anyhow::Error>`

**Example:**
```rust
use retroview::utils::Config;

// Load from default location
let config = Config::load_from_file("retroview.toml")?;

// Load from custom path
let config = Config::load_from_file("/home/user/.config/retroview/config.toml")?;
```

**TOML Format Example:**
```toml
# RetroView Configuration File

[audio]
fft_size = 2048
sample_rate = 44100.0
buffer_size = 1024
input_device = "default"

[graphics]
window_width = 1280
window_height = 720
target_fps = 60
vsync_enabled = true

[console]
console_width = 120
default_mode = "kaleidoscope"

[effects]
default_segments = 12
default_speed = 1.5
default_brightness = 1.2
auto_rotate = true

[accessibility]
colorblind_mode = "none"
motion_sensitivity = 0.8
high_contrast = false
reduced_flashing = false

[performance]
cpu_optimization = true
memory_limit_mb = 1024
thread_pool_size = 8
```

#### `Config::save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()>`

Saves current configuration to a TOML file.

**Example:**
```rust
let mut config = Config::default();
config.window_width = 1920;
config.window_height = 1080;

config.save_to_file("custom_config.toml")?;
```

#### `Config::validate(&self) -> Result<()>`

Validates configuration values and returns errors for invalid settings.

**Validation Rules:**
- FFT size must be power of 2 (512-8192)
- Sample rate must be positive (8000-192000 Hz)
- Window dimensions must be positive
- Thread pool size must be 1-32
- Memory limit must be at least 64MB

**Example:**
```rust
let mut config = Config::default();
config.fft_size = 1000; // Invalid - not power of 2

match config.validate() {
    Ok(()) => println!("Configuration valid"),
    Err(e) => eprintln!("Configuration error: {}", e),
}
```

### File System Utilities

#### `scan_audio_files<P: AsRef<Path>>(directory: P) -> Result<Vec<PathBuf>>`

Scans a directory for supported audio files.

**Supported Extensions:**
- `.mp3` - MPEG Audio Layer III
- `.wav` - Waveform Audio File Format
- `.flac` - Free Lossless Audio Codec
- `.ogg` - Ogg Vorbis
- `.m4a` - MPEG-4 Audio

**Example:**
```rust
use retroview::utils::scan_audio_files;

let audio_files = scan_audio_files("./music")?;
for file in audio_files {
    println!("Found: {}", file.display());
}
```

#### `get_config_directory() -> Result<PathBuf>`

Returns the platform-appropriate configuration directory.

**Platform Behavior:**
- **Linux**: `$XDG_CONFIG_HOME/retroview` or `$HOME/.config/retroview`
- **Windows**: `%APPDATA%\retroview`
- **macOS**: `$HOME/Library/Application Support/retroview`

**Example:**
```rust
let config_dir = get_config_directory()?;
let config_file = config_dir.join("config.toml");
```

#### `ensure_directory_exists<P: AsRef<Path>>(path: P) -> Result<()>`

Creates directory and parent directories if they don't exist.

### Mathematical Utilities

#### `clamp<T: PartialOrd>(value: T, min: T, max: T) -> T`

Clamps a value to a specified range.

```rust
use retroview::utils::clamp;

let normalized = clamp(raw_value, 0.0, 1.0);
let segment_count = clamp(user_segments, 3, 16);
```

#### `lerp(a: f32, b: f32, t: f32) -> f32`

Linear interpolation between two values.

```rust
// Smooth parameter transitions
let smooth_zoom = lerp(current_zoom, target_zoom, 0.1);
let fade_color = lerp(color_a, color_b, fade_amount);
```

#### `smooth_step(edge0: f32, edge1: f32, x: f32) -> f32`

Smooth step function for easing transitions.

```rust
// Smooth fade-in/fade-out effects
let fade = smooth_step(0.0, 1.0, time_ratio);
let audio_influence = smooth_step(0.1, 0.8, audio_level);
```

#### `normalize_angle(angle: f32) -> f32`

Normalizes angle to [0, 2π] range.

```rust
let normalized_rotation = normalize_angle(rotation + delta);
```

#### `db_to_linear(db: f32) -> f32` and `linear_to_db(linear: f32) -> f32`

Converts between decibel and linear scales.

```rust
// Audio level conversions
let linear_gain = db_to_linear(-6.0); // 0.5 linear gain
let db_level = linear_to_db(0.25);    // -12.04 dB
```

### Performance Utilities

#### `PerformanceTimer`

High-precision timing for performance measurement.

```rust
pub struct PerformanceTimer {
    start_time: Instant,
    lap_times: Vec<Duration>,
    total_frames: u64,
}

impl PerformanceTimer {
    pub fn new() -> Self;
    pub fn start(&mut self);
    pub fn lap(&mut self) -> Duration;
    pub fn average_frame_time(&self) -> Duration;
    pub fn fps(&self) -> f32;
}
```

**Usage Example:**
```rust
use retroview::utils::PerformanceTimer;

let mut timer = PerformanceTimer::new();

loop {
    timer.start();

    // Render frame
    render_visualization(&audio_data);

    let frame_time = timer.lap();
    println!("Frame time: {:.2}ms, FPS: {:.1}",
             frame_time.as_millis(), timer.fps());
}
```

#### `MemoryProfiler`

Memory usage tracking and profiling.

```rust
pub struct MemoryProfiler {
    initial_memory: usize,
    peak_memory: usize,
    current_memory: usize,
}

impl MemoryProfiler {
    pub fn new() -> Self;
    pub fn update(&mut self);
    pub fn peak_usage_mb(&self) -> f32;
    pub fn current_usage_mb(&self) -> f32;
    pub fn memory_growth_mb(&self) -> f32;
}
```

### Logging and Debugging

#### `setup_logging(level: log::LevelFilter) -> Result<()>`

Configures application logging with appropriate verbosity.

**Log Levels:**
- `Error`: Critical errors only
- `Warn`: Warnings and errors
- `Info`: General information (default)
- `Debug`: Detailed debugging information
- `Trace`: Very verbose tracing

**Example:**
```rust
use retroview::utils::setup_logging;
use log::{info, debug, error};

// Initialize logging
setup_logging(log::LevelFilter::Info)?;

info!("RetroView starting");
debug!("FFT size: {}", config.fft_size);
error!("Audio device unavailable: {}", device_name);
```

#### `debug_print_audio_stats(frequency_data: &[f32])`

Prints audio analysis statistics for debugging.

```rust
// Debug audio processing
debug_print_audio_stats(&frequency_data);
// Output:
// Audio Stats: Peak=0.85, RMS=0.23, Bass=0.45, Mid=0.32, High=0.18
```

#### `validate_fft_size(size: usize) -> Result<()>`

Validates that FFT size is a power of 2 within acceptable range.

```rust
validate_fft_size(2048)?; // Ok
validate_fft_size(1000)?; // Error: not power of 2
validate_fft_size(16)?;   // Error: too small
```

### Color Utilities

#### `ColorSpace`

Color space conversion utilities for visual effects.

```rust
pub struct ColorSpace;

impl ColorSpace {
    pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32);
    pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32);
    pub fn color_distance(c1: (f32, f32, f32), c2: (f32, f32, f32)) -> f32;
    pub fn gamma_correct(value: f32, gamma: f32) -> f32;
}
```

**Example:**
```rust
use retroview::utils::ColorSpace;

// Convert HSV to RGB for rendering
let (r, g, b) = ColorSpace::hsv_to_rgb(hue, 0.8, 1.0);

// Apply gamma correction
let corrected = ColorSpace::gamma_correct(linear_brightness, 2.2);
```

### Platform Utilities

#### `get_platform_info() -> PlatformInfo`

Returns information about the current platform.

```rust
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub cpu_count: usize,
    pub memory_total_mb: usize,
    pub supports_simd: bool,
}

// Usage
let platform = get_platform_info();
println!("Running on {} {} with {} cores",
         platform.os, platform.arch, platform.cpu_count);
```

#### `optimize_for_platform(config: &mut Config)`

Adjusts configuration for optimal performance on current platform.

```rust
let mut config = Config::default();
optimize_for_platform(&mut config);
// Automatically adjusts thread count, buffer sizes, etc.
```

## Error Handling

Utilities use consistent error handling patterns:

```rust
use anyhow::{Context, Result};

// Configuration loading with context
let config = Config::load_from_file("config.toml")
    .context("Failed to load configuration file")?;

// File operations with detailed errors
let audio_files = scan_audio_files("./music")
    .with_context(|| format!("Cannot scan audio directory: {}", "./music"))?;
```

**Common Error Types:**
- `ConfigError`: Invalid configuration values
- `IoError`: File system operations
- `ValidationError`: Parameter validation failures
- `PlatformError`: Platform-specific issues

## Performance Considerations

### Configuration Optimization

```rust
// Optimize configuration for different scenarios
impl Config {
    pub fn optimize_for_performance(&mut self) {
        self.fft_size = 1024;           // Smaller FFT for speed
        self.target_fps = 30;           // Lower FPS target
        self.cpu_optimization = true;    // Enable CPU optimizations
        self.thread_pool_size = num_cpus::get(); // Use all cores
    }

    pub fn optimize_for_quality(&mut self) {
        self.fft_size = 4096;           // Higher resolution
        self.target_fps = 60;           // Smooth animation
        self.window_width = 1920;       // High resolution
        self.window_height = 1080;
    }

    pub fn optimize_for_battery(&mut self) {
        self.fft_size = 512;            // Minimal processing
        self.target_fps = 15;           // Low frame rate
        self.cpu_optimization = true;    // Energy efficient
        self.thread_pool_size = 2;      // Fewer threads
    }
}
```

### Memory Management

```rust
// Efficient configuration handling
impl Config {
    // Reuse allocations where possible
    pub fn update_from_file(&mut self, path: &Path) -> Result<bool> {
        if let Ok(new_config) = Self::load_from_file(path) {
            *self = new_config;
            Ok(true)
        } else {
            Ok(false) // Keep existing configuration
        }
    }
}
```

## Integration Examples

### Application Initialization

```rust
use retroview::utils::{Config, setup_logging, get_config_directory};

#[tokio::main]
async fn main() -> Result<()> {
    // Setup logging
    setup_logging(log::LevelFilter::Info)?;

    // Load configuration
    let config_dir = get_config_directory()?;
    let config_file = config_dir.join("config.toml");

    let config = if config_file.exists() {
        Config::load_from_file(&config_file)?
    } else {
        let default_config = Config::default();
        default_config.save_to_file(&config_file)?;
        default_config
    };

    // Validate configuration
    config.validate()?;

    // Start application with configuration
    start_retroview(config).await
}
```

### Dynamic Configuration Updates

```rust
use std::sync::{Arc, RwLock};

pub struct ConfigManager {
    config: Arc<RwLock<Config>>,
    file_path: PathBuf,
}

impl ConfigManager {
    pub fn new(file_path: PathBuf) -> Result<Self> {
        let config = Config::load_from_file(&file_path)
            .unwrap_or_else(|_| Config::default());

        Ok(Self {
            config: Arc::new(RwLock::new(config)),
            file_path,
        })
    }

    pub fn update_setting<F>(&self, updater: F) -> Result<()>
    where
        F: FnOnce(&mut Config),
    {
        let mut config = self.config.write().unwrap();
        updater(&mut config);
        config.validate()?;
        config.save_to_file(&self.file_path)?;
        Ok(())
    }

    pub fn get_config(&self) -> Config {
        self.config.read().unwrap().clone()
    }
}
```

The utilities module provides the foundation for configuration management, performance optimization, and platform-specific adaptations throughout RetroView.