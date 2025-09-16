# Configuration Guide

RetroView provides extensive configuration options through command-line arguments, configuration files, and interactive controls. This guide covers all available configuration methods and options.

## Configuration Methods

### 1. Command-Line Arguments (Primary)

The main way to configure RetroView is through command-line arguments:

```bash
retroview [OPTIONS]
```

**Complete Command-Line Reference:**

```
OPTIONS:
    -i, --input <INPUT>        Audio input source [default: demo]
    -f, --fft-size <SIZE>      FFT window size [default: 2048]
    -m, --mode <MODE>          Visualization mode [default: spectrum]
    -g, --graphics <BACKEND>   Graphics backend [default: console]
    -w, --width <WIDTH>        Console output width [default: 80]
    -s, --sample               Use sample folder (./sample/)
    -t, --text <TEXT>          Text for psychedelic text mode
    -h, --help                 Print help information
    -V, --version              Print version information
```

### 2. Configuration File (Optional)

RetroView can use a TOML configuration file for persistent settings:

**Default Config Locations:**
- **Linux**: `~/.config/retroview/config.toml`
- **Windows**: `%APPDATA%\retroview\config.toml`
- **macOS**: `~/Library/Application Support/retroview/config.toml`

### 3. Interactive Controls (Runtime)

Real-time parameter adjustment through keyboard and mouse input when using GPU graphics mode.

## Command-Line Configuration

### Audio Input Configuration

#### Input Source Options

**Demo Mode (default):**
```bash
retroview --input demo
# or
retroview --input "demo"
# or simply
retroview
```

**System Audio Device:**
```bash
# Use default system audio device
retroview --input "default"

# Use specific device (Linux ALSA)
retroview --input "hw:0,0"

# Use PulseAudio source (Linux)
retroview --input "alsa_output.pci-0000_00_1b.0.analog-stereo.monitor"
```

**Audio File Playback:**
```bash
# Support for MP3, FLAC, WAV, OGG, M4A
retroview --input "music.mp3"
retroview --input "/path/to/song.flac"
retroview --input "C:\Music\song.wav"  # Windows
```

**Sample Folder Scanning:**
```bash
# Scan ./sample/ directory for audio files
retroview --sample
# Uses first found audio file automatically
```

#### FFT Configuration

**FFT Window Size:**
```bash
# Small window (low latency, less frequency resolution)
retroview --fft-size 512

# Medium window (balanced)
retroview --fft-size 1024

# Default window (good balance)
retroview --fft-size 2048

# Large window (high frequency resolution, more CPU)
retroview --fft-size 4096

# Maximum window (highest resolution, most CPU)
retroview --fft-size 8192
```

**FFT Size Guidelines:**
- **512**: Real-time response, music mixing
- **1024**: Low-latency visualization
- **2048**: Recommended for most use cases
- **4096**: High-quality analysis, detailed spectrum
- **8192**: Maximum detail, research/analysis

### Graphics Configuration

#### Graphics Backend Selection

**Console Mode (default):**
```bash
retroview --graphics console
# Terminal-based visualization using ANSI colors
```

**GPU Mode:**
```bash
retroview --graphics gpu
# Real-time window rendering (requires graphics feature)
```

#### Console Configuration

**Terminal Width:**
```bash
# Narrow terminal
retroview --graphics console --width 40

# Standard terminal
retroview --graphics console --width 80

# Wide terminal
retroview --graphics console --width 120

# Ultra-wide terminal
retroview --graphics console --width 160
```

### Visualization Mode Configuration

#### Available Modes

**Console Modes:**
```bash
# Frequency spectrum (default)
retroview --mode spectrum

# Vertical bars
retroview --mode bars

# Waveform display
retroview --mode waveform
```

**GPU Modes:**
```bash
# Kaleidoscope patterns (default for GPU)
retroview --mode kaleidoscope

# Infinite tunnel effects
retroview --mode tunnel

# Classic plasma effects
retroview --mode plasma

# Psychedelic text effects
retroview --mode text --text "RETROVIEW"
```

#### Text Mode Configuration

**Custom Text:**
```bash
# Default text
retroview --mode text

# Custom text
retroview --mode text --text "YOUR TEXT"

# Special characters and Unicode
retroview --mode text --text "♪ MUSIC ♫"

# Multiple words
retroview --mode text --text "RETRO VIBES"
```

## Configuration File Format

### TOML Configuration

Create a configuration file to set default values:

**Example `config.toml`:**
```toml
# RetroView Configuration File
# This file sets default values for command-line options

[audio]
# Audio input configuration
default_input = "demo"              # Default audio source
fft_size = 2048                     # FFT window size
sample_rate = 44100                 # Preferred sample rate
auto_gain = true                    # Automatic gain control
noise_gate = 0.01                   # Noise gate threshold

[graphics]
# Graphics rendering configuration
default_backend = "console"         # Default graphics backend
window_width = 800                  # GPU window width
window_height = 600                 # GPU window height
target_fps = 60                     # Target frame rate
vsync = true                       # Vertical synchronization
fullscreen = false                 # Start in fullscreen

[console]
# Console visualization configuration
default_width = 80                  # Terminal width
color_enabled = true               # Enable ANSI colors
unicode_enabled = true             # Enable Unicode characters

[effects]
# Visual effects configuration
default_mode = "spectrum"          # Default visualization mode
auto_rotate = true                 # Auto-rotation for kaleidoscope
default_speed = 1.0               # Animation speed
default_brightness = 1.0          # Default brightness
default_segments = 8              # Kaleidoscope segments
audio_reactivity = 1.0            # Audio response sensitivity

[accessibility]
# Accessibility options
colorblind_mode = "none"          # Color blindness support
motion_sensitivity = 1.0          # Motion sensitivity (0.0-1.0)
high_contrast = false             # High contrast mode
reduced_flashing = false          # Reduce flashing effects

[performance]
# Performance tuning
cpu_optimization = true           # Enable CPU optimizations
memory_limit_mb = 512            # Memory usage limit
thread_count = 0                 # Thread count (0 = auto)
```

### Configuration File Usage

**Automatic Loading:**
```bash
# RetroView automatically loads config from default location
retroview
```

**Custom Config File:**
```bash
# Specify custom config file location
retroview --config /path/to/custom-config.toml
```

**Override Config with Command Line:**
```bash
# Config file sets defaults, command line overrides
retroview --input "music.mp3" --mode kaleidoscope
# Uses config file defaults except for input and mode
```

### Configuration File Management

**Generate Default Config:**
```bash
# Create default configuration file
retroview --generate-config

# Create config in specific location
retroview --generate-config --config /path/to/config.toml
```

**Validate Configuration:**
```bash
# Check configuration file for errors
retroview --validate-config

# Validate specific file
retroview --validate-config --config /path/to/config.toml
```

## Interactive Controls (GPU Mode)

### Real-Time Parameter Adjustment

When using `--graphics gpu`, RetroView provides interactive controls:

#### Basic Controls
- **SPACE**: Toggle auto-rotation
- **↑/↓**: Increase/decrease animation speed
- **←/→**: Decrease/increase kaleidoscope segments
- **R**: Randomize all parameters
- **ESC**: Exit application

#### Advanced Controls
- **H**: Toggle HUD (heads-up display)
- **F**: Toggle fullscreen mode
- **P**: Pause/unpause visualization
- **M**: Cycle through visual modes

#### Preset Management
- **1-9**: Save current settings to preset slot
- **Shift+1-9**: Load settings from preset slot
- **Ctrl+R**: Reset to default parameters

#### Audio Controls
- **A**: Toggle audio reactivity
- **+/-**: Increase/decrease audio sensitivity
- **Ctrl+↑/↓**: Adjust bass response
- **Alt+↑/↓**: Adjust treble response

#### Visual Adjustments
- **B**: Adjust brightness
- **C**: Adjust contrast
- **S**: Adjust saturation
- **Ctrl+C**: Cycle color modes

### Mouse Controls (GPU Mode)

- **Mouse Movement**: Control rotation (when auto-rotate off)
- **Mouse Wheel**: Zoom in/out
- **Left Click**: Toggle parameter lock
- **Right Click**: Context menu (if available)

## Environment Variables

### Audio Configuration

**RETROVIEW_AUDIO_DEVICE:**
```bash
# Set default audio device
export RETROVIEW_AUDIO_DEVICE="default"
retroview  # Uses environment variable
```

**RETROVIEW_SAMPLE_RATE:**
```bash
# Set preferred sample rate
export RETROVIEW_SAMPLE_RATE=48000
retroview
```

### Graphics Configuration

**RETROVIEW_GRAPHICS:**
```bash
# Set default graphics backend
export RETROVIEW_GRAPHICS="gpu"
retroview
```

**RETROVIEW_RESOLUTION:**
```bash
# Set default resolution for GPU mode
export RETROVIEW_RESOLUTION="1280x720"
retroview --graphics gpu
```

### Performance Configuration

**RETROVIEW_THREADS:**
```bash
# Set thread count
export RETROVIEW_THREADS=4
retroview
```

**RETROVIEW_FFT_SIZE:**
```bash
# Set default FFT size
export RETROVIEW_FFT_SIZE=4096
retroview
```

## Platform-Specific Configuration

### Linux Configuration

**Audio System Selection:**
```bash
# Force ALSA
export RETROVIEW_AUDIO_BACKEND="alsa"

# Force PulseAudio
export RETROVIEW_AUDIO_BACKEND="pulse"

# Auto-detect (default)
unset RETROVIEW_AUDIO_BACKEND
```

**Display Configuration:**
```bash
# Set display for X11
export DISPLAY=:0.0

# Wayland configuration
export WAYLAND_DISPLAY=wayland-0
```

### Windows Configuration

**Audio Driver Selection:**
```bash
# Force WASAPI (default)
set RETROVIEW_AUDIO_BACKEND=wasapi

# Force DirectSound
set RETROVIEW_AUDIO_BACKEND=dsound
```

### macOS Configuration

**Audio Configuration:**
```bash
# Set preferred audio unit
export RETROVIEW_AUDIO_UNIT="default"

# High DPI support
export RETROVIEW_HIDPI=true
```

## Common Configuration Examples

### Music Production Setup

```bash
# High-quality analysis for music production
retroview \
  --input "default" \
  --graphics gpu \
  --mode spectrum \
  --fft-size 8192
```

### Live Performance Setup

```bash
# Real-time with low latency
retroview \
  --input "hw:1,0" \
  --graphics gpu \
  --mode kaleidoscope \
  --fft-size 1024
```

### Presentation Setup

```bash
# Fullscreen tunnel effect
retroview \
  --input "music.mp3" \
  --graphics gpu \
  --mode tunnel \
  --fft-size 2048
```

### Terminal Usage

```bash
# Terminal spectrum for SSH sessions
retroview \
  --input demo \
  --graphics console \
  --mode spectrum \
  --width 120
```

### Low-Resource Setup

```bash
# Minimal resource usage
retroview \
  --input demo \
  --graphics console \
  --mode bars \
  --width 40 \
  --fft-size 512
```

## Configuration Troubleshooting

### Common Issues

**Config File Not Loading:**
```bash
# Check config file location
retroview --show-config-path

# Validate config syntax
retroview --validate-config
```

**Audio Device Configuration:**
```bash
# List available devices
retroview --list-audio-devices

# Test device access
retroview --input "device_name" --test-audio
```

**Performance Issues:**
```bash
# Reduce FFT size
retroview --fft-size 1024

# Use console mode
retroview --graphics console

# Disable audio reactivity
retroview --audio-reactivity 0.0
```

### Debug Configuration

**Enable Debug Logging:**
```bash
# Set debug level
export RUST_LOG=debug
retroview

# Or use command line
retroview --log-level debug
```

**Configuration Debugging:**
```bash
# Show all current settings
retroview --show-config

# Test configuration without running
retroview --dry-run --input "test.mp3"
```

This comprehensive configuration guide covers all aspects of customizing RetroView for different use cases, from simple terminal visualization to complex live performance setups.