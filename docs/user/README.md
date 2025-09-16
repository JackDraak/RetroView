# User Documentation

This directory contains comprehensive user guides for installing, configuring, and using RetroView.

## Documentation Structure

- **[Installation Guide](./installation.md)** - Platform-specific installation instructions
- **[Getting Started](./getting-started.md)** - First-time setup and basic usage
- **[Configuration Guide](./configuration.md)** - Detailed configuration options
- **[User Interface Guide](./interface.md)** - Interactive controls and navigation
- **[Audio Sources](./audio-sources.md)** - Setting up audio input and file playback
- **[Visual Effects](./visual-effects.md)** - Understanding and customizing effects
- **[Presets and Customization](./presets.md)** - Saving and managing custom configurations
- **[Accessibility Features](./accessibility.md)** - Features for users with disabilities

## Quick Start

### Installation (Ubuntu/Linux)

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Install audio dependencies (optional)
sudo apt update
sudo apt install libasound2-dev pkg-config

# Install RetroView
git clone https://github.com/your-username/RetroView.git
cd RetroView
cargo build --release
```

### First Run

```bash
# Basic demo mode (no audio hardware required)
cargo run --release -- --input demo --graphics gpu --mode kaleidoscope

# Terminal visualization
cargo run --release -- --input demo --graphics console --mode spectrum

# With audio file
cargo run --release -- --input music.mp3 --graphics gpu --mode tunnel
```

## Key Features

### Visual Modes
- **Kaleidoscope**: Symmetrical mandala patterns inspired by Jeff Minter
- **Tunnel**: Infinite perspective tunnel effects
- **Plasma**: Classic demoscene plasma with flowing patterns
- **Console Modes**: Spectrum, bars, and waveform in your terminal

### Audio Sources
- **System Audio**: Capture from your default audio device
- **File Playback**: Support for MP3, FLAC, WAV, OGG, M4A
- **Demo Mode**: Built-in simulated audio for testing

### Interactive Controls
- **Real-time Adjustment**: Modify parameters while visualizing
- **Preset System**: Save and load your favorite configurations
- **Accessibility Options**: Color blind support and motion sensitivity

### Cross-Platform Support
- **Linux**: Full support with ALSA/PulseAudio
- **Windows**: WASAPI and DirectSound support
- **macOS**: CoreAudio integration

## Compilation Options

### Full Features (default)
```bash
cargo build --release
# Includes audio input and GPU graphics
```

### Demo Mode Only (minimal dependencies)
```bash
cargo build --no-default-features --features demo-only
# No audio libraries required
```

### Graphics Without Audio
```bash
cargo build --no-default-features --features "demo-only,graphics"
# GPU rendering with simulated audio
```

## Getting Help

- **Documentation**: Check the relevant guide in this directory
- **Troubleshooting**: See [Troubleshooting Guide](../troubleshooting/README.md)
- **Performance Issues**: Refer to [Performance Guide](../performance/README.md)
- **Accessibility**: See [Accessibility Guide](./accessibility.md)

## Example Configurations

### Music Visualization
```bash
# High-quality kaleidoscope for music
cargo run --release -- \
  --input "your-song.mp3" \
  --graphics gpu \
  --mode kaleidoscope \
  --fft-size 4096
```

### Live Audio Performance
```bash
# Real-time system audio capture
cargo run --release -- \
  --input "default" \
  --graphics gpu \
  --mode tunnel \
  --fft-size 2048
```

### Terminal Usage
```bash
# Spectrum analyzer in terminal
cargo run --release -- \
  --input demo \
  --graphics console \
  --mode spectrum \
  --width 120
```

This user documentation covers everything needed to install, configure, and enjoy the RetroView audio visualizer experience.