# RetroView Installation Guide

Comprehensive installation instructions for all supported platforms.

## Table of Contents
1. [Quick Start](#quick-start)
2. [System Requirements](#system-requirements)
3. [Package Manager Installation](#package-manager-installation)
4. [Docker Installation](#docker-installation)
5. [Platform-Specific Instructions](#platform-specific-instructions)
6. [Feature Configuration](#feature-configuration)
7. [Development Setup](#development-setup)
8. [Verification](#verification)
9. [Troubleshooting](#troubleshooting)

## Quick Start

### Option 1: Automated Installation (Recommended)
The fastest way to get RetroView up and running:

```bash
# Linux/macOS - One-command installation
curl -sSL https://raw.githubusercontent.com/JackDraak/RetroView/main/scripts/install.sh | bash

# Windows (PowerShell as Administrator)
iwr -useb https://raw.githubusercontent.com/JackDraak/RetroView/main/scripts/install.ps1 | iex
```

### Option 2: Docker Installation
Perfect for containerized environments:

```bash
# Console mode demo
docker run --rm -it retroview:latest

# Development environment with volume mounting
docker-compose up retroview-dev

# Custom configuration
docker run --rm -it -v $(pwd)/presets:/app/presets retroview:latest --graphics gpu --mode kaleidoscope
```

### Option 3: Demo Mode (No Dependencies)
Perfect for trying RetroView without installing audio libraries:

```bash
# Install Rust if needed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Clone and run
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo run --no-default-features --features "demo-only,graphics" -- --graphics gpu
```

### Option 4: Full Manual Installation
For complete audio visualization experience:

```bash
# Install Rust and audio dependencies (see platform sections below)
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release
cargo run --release -- --graphics gpu --mode kaleidoscope
```

## Package Manager Installation

### Using Package Managers (Coming Soon)
RetroView will be available through major package managers:

#### Linux Package Managers
```bash
# Ubuntu/Debian (APT)
sudo apt update
sudo apt install retroview

# Fedora/RHEL (DNF/YUM)
sudo dnf install retroview
# or
sudo yum install retroview

# Arch Linux (Pacman)
sudo pacman -S retroview

# openSUSE (Zypper)
sudo zypper install retroview
```

#### Cross-Platform Package Managers
```bash
# Cargo (Rust package manager)
cargo install retroview

# Homebrew (macOS/Linux)
brew install retroview

# Scoop (Windows)
scoop install retroview

# Chocolatey (Windows)
choco install retroview
```

## Docker Installation

### Pre-built Images
RetroView provides optimized Docker images for different use cases:

```bash
# Pull the latest image
docker pull retroview:latest

# Console mode (no GUI required)
docker run --rm -it retroview:latest --graphics console --mode spectrum

# Development image with full toolchain
docker pull retroview:dev
docker run --rm -it -v $(pwd):/workspace retroview:dev
```

### Docker Compose
For development environments:

```yaml
# docker-compose.yml
version: '3.8'
services:
  retroview:
    image: retroview:latest
    container_name: retroview
    volumes:
      - ./presets:/app/presets
      - ./config:/app/config
    environment:
      - RUST_LOG=info
    command: ["--graphics", "console", "--mode", "kaleidoscope"]

  retroview-dev:
    image: retroview:dev
    container_name: retroview-dev
    volumes:
      - .:/workspace
    working_dir: /workspace
    command: tail -f /dev/null  # Keep container running
```

```bash
# Run with docker-compose
docker-compose up retroview

# Development environment
docker-compose up -d retroview-dev
docker-compose exec retroview-dev bash
```

### Building Custom Images
```bash
# Build from source
git clone https://github.com/JackDraak/RetroView.git
cd RetroView

# Build production image
docker build -t retroview:custom .

# Build development image
docker build --target development -t retroview:dev-custom .

# Multi-platform build
docker buildx build --platform linux/amd64,linux/arm64 -t retroview:multiarch .
```

## System Requirements

### Minimum Requirements
- **CPU**: Any modern 64-bit processor
- **RAM**: 256 MB available memory
- **Display**: Any graphics display capable of showing text or graphics
- **OS**: Linux, Windows 10+, macOS 10.12+

### Recommended Requirements
- **CPU**: Multi-core processor for optimal audio processing
- **RAM**: 512 MB available memory for smooth operation
- **Display**: 800x600 or higher resolution for GUI mode
- **Audio**: Audio input device (microphone, line-in) for live visualization

### Software Requirements
- **Rust**: Version 1.70.0 or newer
- **Git**: For cloning the repository
- **Audio Libraries** (optional): For system audio input

## Platform-Specific Instructions

### Linux (Ubuntu/Debian)

#### Method 1: Demo Mode Only (Recommended for beginners)
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Clone and build
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo run --no-default-features --features "demo-only,graphics"
```

#### Method 2: Full Audio Features
```bash
# Install system dependencies
sudo apt update
sudo apt install -y git build-essential pkg-config libasound2-dev

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Clone and build
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release

# Run with full features
cargo run --release -- --graphics gpu --mode kaleidoscope
```

#### CentOS/RHEL/Fedora
```bash
# Fedora/RHEL 8+
sudo dnf install -y git gcc pkg-config alsa-lib-devel

# CentOS 7/RHEL 7
sudo yum install -y git gcc pkg-config alsa-lib-devel

# Then follow the same Rust installation steps as Ubuntu
```

#### Arch Linux
```bash
# Install dependencies
sudo pacman -S git base-devel pkg-config alsa-lib

# Install Rust and build (same as Ubuntu)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release
```

### Windows

#### Method 1: Demo Mode (Easiest)
1. Install Rust from [rustup.rs](https://rustup.rs/)
2. Install Git from [git-scm.com](https://git-scm.com/)
3. Open Command Prompt or PowerShell:

```powershell
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo run --no-default-features --features "demo-only,graphics"
```

#### Method 2: Full Audio Features
1. Install Visual Studio Build Tools or Visual Studio Community
2. Install Rust from [rustup.rs](https://rustup.rs/)
3. Install Git from [git-scm.com](https://git-scm.com/)
4. Open Command Prompt or PowerShell:

```powershell
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release
cargo run --release -- --graphics gpu --mode kaleidoscope
```

#### Windows Subsystem for Linux (WSL)
Follow the Linux instructions within your WSL environment:

```bash
# Inside WSL
sudo apt update
sudo apt install -y build-essential pkg-config libasound2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release
```

Note: Audio input may require additional configuration in WSL.

### macOS

#### Method 1: Demo Mode
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Install Xcode Command Line Tools (if not already installed)
xcode-select --install

# Clone and build
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo run --no-default-features --features "demo-only,graphics"
```

#### Method 2: Full Audio Features
```bash
# Install Homebrew (if not already installed)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# Install dependencies
brew install pkg-config

# Install Rust and Xcode tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
xcode-select --install

# Clone and build
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release
cargo run --release -- --graphics gpu --mode kaleidoscope
```

#### Using MacPorts (Alternative to Homebrew)
```bash
# Install MacPorts dependencies
sudo port install pkgconfig

# Then follow the same Rust installation steps
```

## Feature Configuration

### Build Feature Flags
RetroView supports flexible compilation with different feature combinations:

#### Available Features
- `audio`: Enable audio input capabilities (CPAL, Symphonia)
- `graphics`: Enable GPU window rendering (minifb, glam)
- `demo-only`: Demo mode without external audio dependencies

#### Common Build Configurations

**1. Demo Mode Only (No External Dependencies)**
```bash
cargo build --no-default-features --features demo-only
cargo run --no-default-features --features demo-only -- --graphics console
```

**2. Graphics Demo Mode (No Audio Dependencies)**
```bash
cargo build --no-default-features --features "demo-only,graphics"
cargo run --no-default-features --features "demo-only,graphics" -- --graphics gpu
```

**3. Full Features (Default)**
```bash
cargo build --release
cargo run --release
```

**4. Console Mode Only**
```bash
cargo build --no-default-features --features audio
cargo run --no-default-features --features audio -- --graphics console
```

### Runtime Configuration

#### Command Line Options
```bash
# Audio sources
--input demo              # Built-in demo audio
--input default          # System default audio device
--input "Device Name"    # Specific audio device
--input song.mp3         # Audio file playback

# Visual modes
--mode kaleidoscope      # Kaleidoscope effect (default)
--mode tunnel           # Tunnel effect
--mode plasma           # Plasma effect
--mode spectrum         # Console spectrum analyzer

# Graphics backends
--graphics gpu          # GPU window mode (default for GUI)
--graphics console      # Console/terminal mode

# FFT configuration
--fft-size 1024        # FFT window size (512-8192)

# Console settings
--width 80             # Console output width
```

#### Configuration Examples

**Live Audio Visualization:**
```bash
cargo run --release -- --input default --graphics gpu --mode kaleidoscope
```

**Audio File Visualization:**
```bash
cargo run --release -- --input music.mp3 --graphics gpu --mode tunnel
```

**Console Spectrum Analyzer:**
```bash
cargo run --release -- --graphics console --mode spectrum --width 120
```

**High-Resolution FFT:**
```bash
cargo run --release -- --fft-size 4096 --graphics gpu --mode plasma
```

## Verification

### Testing Your Installation

#### 1. Basic Functionality Test
```bash
# Test demo mode (should work on all platforms)
cargo run --no-default-features --features demo-only -- --graphics console --mode spectrum

# Expected output: Animated spectrum display in terminal
```

#### 2. Graphics Test
```bash
# Test GPU graphics mode
cargo run --no-default-features --features "demo-only,graphics" -- --graphics gpu --mode kaleidoscope

# Expected output: 800x600 window with kaleidoscope animation
```

#### 3. Full Feature Test
```bash
# Test all features (requires audio dependencies)
cargo run --release -- --graphics gpu --mode kaleidoscope

# Expected output: Full GUI with audio-reactive kaleidoscope
```

#### 4. Performance Test
```bash
# Run benchmarks to verify performance
cargo bench

# Expected output: Performance measurements for all components
```

#### 5. Audio Test
```bash
# Test with audio file (requires full audio features)
# Place a test audio file in the project directory
cargo run --release -- --input test.mp3 --graphics gpu --mode tunnel

# Expected output: Tunnel effect synchronized to audio file
```

### Verification Checklist
- [ ] Rust compiler version 1.70.0 or newer
- [ ] Project clones successfully from Git
- [ ] Demo mode builds and runs (`cargo run --no-default-features --features demo-only`)
- [ ] Graphics mode displays 800x600 window (`--features "demo-only,graphics"`)
- [ ] Full build completes without errors (`cargo build --release`)
- [ ] Audio input works (if audio dependencies installed)
- [ ] Console mode displays spectrum (`--graphics console --mode spectrum`)
- [ ] All tests pass (`cargo test`)
- [ ] Benchmarks complete (`cargo bench`)

## Troubleshooting

### Common Issues and Solutions

#### Build Issues

**Error: "Could not find `cargo`"**
```
Solution: Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

**Error: "linker `cc` not found"**
```
Solution: Install build tools
# Linux
sudo apt install build-essential
# macOS
xcode-select --install
# Windows
Install Visual Studio Build Tools
```

**Error: "failed to run custom build command for `alsa-sys`"**
```
Solution: Install ALSA development libraries
# Ubuntu/Debian
sudo apt install libasound2-dev pkg-config
# CentOS/RHEL/Fedora
sudo yum install alsa-lib-devel pkg-config
```

**Error: "Could not find directory of OpenSSL installation"**
```
Solution: Install OpenSSL development libraries
# Ubuntu/Debian
sudo apt install libssl-dev
# macOS
brew install openssl
```

#### Runtime Issues

**"No suitable audio device found"**
```
Solution 1: Use demo mode
cargo run --no-default-features --features demo-only

Solution 2: Check audio permissions
# Linux: Add user to audio group
sudo usermod -a -G audio $USER
# Then log out and back in

Solution 3: List available devices
cargo run --release -- --input list
```

**"Window creation failed"**
```
Solution 1: Check display environment
# Linux: Ensure X11 or Wayland is running
echo $DISPLAY  # Should show display value
# If using SSH, enable X11 forwarding
ssh -X user@hostname

Solution 2: Use console mode
cargo run --release -- --graphics console
```

**"Permission denied" errors**
```
Solution: Check file permissions
chmod +x target/release/retroview
# Or run with cargo
cargo run --release
```

**Poor performance / Low FPS**
```
Solution 1: Use release build
cargo build --release
cargo run --release

Solution 2: Reduce FFT size
cargo run --release -- --fft-size 1024

Solution 3: Use console mode for better performance
cargo run --release -- --graphics console
```

#### Audio Issues

**"No audio input detected"**
```
Solution 1: Check microphone permissions
# macOS: System Preferences > Security & Privacy > Microphone
# Linux: Check PulseAudio/ALSA configuration

Solution 2: Verify audio input
# Test with system tools
arecord -l  # Linux
# macOS: System Preferences > Sound > Input

Solution 3: Use demo mode for testing
cargo run --release -- --input demo
```

**"Audio file not supported"**
```
Solution: Check supported formats
Supported: MP3, FLAC, WAV, OGG
Convert file: ffmpeg -i input.m4a output.mp3
```

### Platform-Specific Troubleshooting

#### Linux
- **PulseAudio issues**: `pulseaudio --kill && pulseaudio --start`
- **ALSA permission**: Add user to `audio` group
- **Display issues**: Check `$DISPLAY` variable
- **Wayland**: Some features may require X11 mode

#### Windows
- **Visual Studio**: Ensure C++ build tools are installed
- **Audio permissions**: Check Windows audio device permissions
- **Path issues**: Use full paths or add to PATH environment variable

#### macOS
- **Xcode tools**: Run `xcode-select --install` if build fails
- **Audio permissions**: Grant microphone access in System Preferences
- **Homebrew**: Ensure Homebrew is properly installed and in PATH

### Performance Optimization

#### For Lower-End Systems
```bash
# Reduce FFT size for better performance
cargo run --release -- --fft-size 512

# Use console mode
cargo run --release -- --graphics console --mode spectrum

# Reduce console width
cargo run --release -- --graphics console --width 60
```

#### For High-End Systems
```bash
# Increase FFT size for better frequency resolution
cargo run --release -- --fft-size 8192

# All effects should run smoothly at 60 FPS
```

### Getting Help

#### Built-in Help
- Press `H` in the application for context-sensitive help
- Use `--help` flag: `cargo run -- --help`

#### Log Files
Enable detailed logging:
```bash
RUST_LOG=debug cargo run --release
```

#### Community Resources
- Check existing GitHub issues
- Review the comprehensive test suite documentation
- Consult the Developer Guide for technical details

---

*RetroView Installation Guide v2.0*
*Cross-Platform Audio Visualizer - Complete Installation Documentation*