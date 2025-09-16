# Installation Guide

This guide provides step-by-step installation instructions for RetroView on different operating systems.

## System Requirements

### Minimum Requirements
- **CPU**: 1 GHz dual-core processor
- **RAM**: 512 MB available memory
- **Storage**: 100 MB free disk space
- **OS**: Linux, Windows 10+, macOS 10.14+

### Recommended Requirements
- **CPU**: 2+ GHz quad-core processor
- **RAM**: 2 GB available memory
- **Storage**: 500 MB free disk space
- **Audio**: Dedicated audio interface (for best quality)

### Optional Dependencies
- **Audio Libraries**: For system audio capture
- **Development Tools**: For building from source

## Installation Methods

### Method 1: Pre-built Binaries (Recommended)

#### Download Latest Release

1. Visit the [RetroView Releases](https://github.com/your-username/RetroView/releases) page
2. Download the appropriate binary for your platform:
   - `retroview-linux-x86_64.tar.gz` (Linux)
   - `retroview-windows-x86_64.zip` (Windows)
   - `retroview-macos-x86_64.tar.gz` (macOS Intel)
   - `retroview-macos-arm64.tar.gz` (macOS Apple Silicon)

#### Installation Steps

**Linux:**
```bash
# Download and extract
wget https://github.com/your-username/RetroView/releases/latest/download/retroview-linux-x86_64.tar.gz
tar -xzf retroview-linux-x86_64.tar.gz
cd retroview-linux-x86_64

# Install to system (optional)
sudo cp retroview /usr/local/bin/
sudo chmod +x /usr/local/bin/retroview

# Or run from current directory
./retroview --help
```

**Windows:**
1. Extract the ZIP file to a folder (e.g., `C:\Program Files\RetroView\`)
2. Add the folder to your PATH environment variable (optional)
3. Run `retroview.exe` from Command Prompt or PowerShell

**macOS:**
```bash
# Download and extract
curl -L https://github.com/your-username/RetroView/releases/latest/download/retroview-macos-x86_64.tar.gz | tar -xz
cd retroview-macos-x86_64

# Install to system (optional)
sudo cp retroview /usr/local/bin/
sudo chmod +x /usr/local/bin/retroview

# Or run from current directory
./retroview --help
```

### Method 2: Build from Source

#### Prerequisites

**Install Rust:**
```bash
# Install rustup (Rust installer)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Verify installation
rustc --version
cargo --version
```

**Platform-Specific Dependencies:**

**Ubuntu/Debian:**
```bash
# Update package list
sudo apt update

# Install build essentials
sudo apt install build-essential pkg-config

# Audio dependencies (optional, for full audio support)
sudo apt install libasound2-dev libpulse-dev

# Additional audio tools (optional)
sudo apt install pulseaudio pulseaudio-utils pavucontrol
```

**Fedora/RHEL/CentOS:**
```bash
# Install development tools
sudo dnf groupinstall "Development Tools"
sudo dnf install pkg-config

# Audio dependencies (optional)
sudo dnf install alsa-lib-devel pulseaudio-libs-devel

# Additional audio tools (optional)
sudo dnf install pulseaudio pulseaudio-utils pavucontrol
```

**Arch Linux:**
```bash
# Install build tools
sudo pacman -S base-devel

# Audio dependencies (optional)
sudo pacman -S alsa-lib pulseaudio

# Additional audio tools (optional)
sudo pacman -S pulseaudio-alsa pavucontrol
```

**Windows:**
```powershell
# Install Visual Studio Build Tools
# Download from: https://visualstudio.microsoft.com/visual-cpp-build-tools/

# No additional dependencies required for basic build
# Full audio support works out of the box on Windows
```

**macOS:**
```bash
# Install Xcode Command Line Tools
xcode-select --install

# Install Homebrew (optional, for additional tools)
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

# No additional dependencies required for basic build
# Full audio support works out of the box on macOS
```

#### Build Instructions

1. **Clone the Repository:**
```bash
git clone https://github.com/your-username/RetroView.git
cd RetroView
```

2. **Choose Build Configuration:**

**Full Build (default - includes all features):**
```bash
cargo build --release
```

**Minimal Build (demo mode only, no audio dependencies):**
```bash
cargo build --release --no-default-features --features demo-only
```

**Graphics Only (GPU rendering with demo audio):**
```bash
cargo build --release --no-default-features --features "demo-only,graphics"
```

**Console Only (terminal visualization):**
```bash
cargo build --release --no-default-features
```

3. **Install (optional):**
```bash
# Install to ~/.cargo/bin (automatically in PATH)
cargo install --path .

# Or copy to system location
sudo cp target/release/retroview /usr/local/bin/
```

4. **Verify Installation:**
```bash
retroview --help
```

## Platform-Specific Setup

### Linux Audio Setup

#### PulseAudio Configuration

**Check PulseAudio Status:**
```bash
# Check if PulseAudio is running
pulseaudio --check -v

# If not running, start it
pulseaudio --start
```

**System Audio Capture Setup:**
```bash
# Load loopback module for system audio capture
pactl load-module module-loopback latency_msec=1

# List audio sources
pactl list sources short

# Test audio capture
retroview --input "default" --graphics console --mode spectrum
```

#### ALSA Configuration

**Check ALSA Devices:**
```bash
# List audio devices
arecord -l

# Test with specific device
retroview --input "hw:0,0" --graphics console --mode spectrum
```

#### Audio Permissions

**Add User to Audio Group:**
```bash
# Add current user to audio group
sudo usermod -a -G audio $USER

# Log out and back in for changes to take effect
```

**Check Device Permissions:**
```bash
# Check audio device permissions
ls -la /dev/snd/

# Should show devices accessible to audio group
```

### Windows Audio Setup

**Windows Audio Service:**
- Windows Audio service runs automatically
- No additional configuration typically required
- RetroView uses WASAPI for audio capture

**Audio Device Selection:**
```powershell
# List available audio devices (PowerShell)
Get-WmiObject -Class Win32_SoundDevice | Select-Object Name, DeviceID

# Test with RetroView
retroview.exe --input "default" --graphics gpu --mode kaleidoscope
```

**Permissions and Security:**
- Windows may prompt for microphone permissions
- Allow RetroView access to use audio input
- Some antivirus software may flag real-time audio processing

### macOS Audio Setup

**Audio Permissions:**
1. System Preferences → Security & Privacy → Privacy
2. Select "Microphone" from the left sidebar
3. Check the box next to Terminal (or your terminal app)
4. Check the box next to RetroView if it appears

**Core Audio Configuration:**
```bash
# List audio devices
system_profiler SPAudioDataType

# Test with RetroView
./retroview --input "default" --graphics gpu --mode kaleidoscope
```

## Troubleshooting Installation

### Common Build Errors

**Missing Audio Dependencies (Linux):**
```
error: failed to run custom build command for `alsa-sys`
```
**Solution:**
```bash
sudo apt install libasound2-dev pkg-config
```

**Rust Not Found:**
```
cargo: command not found
```
**Solution:**
```bash
# Re-run Rust installer
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

**Build Tools Missing (Windows):**
```
error: Microsoft C++ Build Tools not found
```
**Solution:**
- Install Visual Studio Build Tools
- Or install Visual Studio Community Edition

**Permission Denied (Linux/macOS):**
```bash
# If cargo install fails with permission errors
cargo install --path . --root ~/.local
export PATH="$PATH:~/.local/bin"
```

### Runtime Issues

**Audio Device Not Found:**
```
Error: Audio device 'default' not available
```
**Solutions:**
1. Check audio system is running
2. Try demo mode: `--input demo`
3. List available devices with system tools
4. Check audio permissions

**Graphics Window Fails to Open:**
```
Error: Graphics initialization failed
```
**Solutions:**
1. Try console mode: `--graphics console`
2. Check display server is running (Linux)
3. Update graphics drivers
4. Use minimal build if graphics not needed

**File Permission Errors:**
```bash
# Fix executable permissions
chmod +x retroview

# Fix config directory permissions
mkdir -p ~/.config/retroview
chmod 755 ~/.config/retroview
```

## Performance Optimization

### Build Optimizations

**Release Build with Target CPU:**
```bash
# Build optimized for your CPU
RUSTFLAGS="-C target-cpu=native" cargo build --release

# Build with link-time optimization
cargo build --release --config profile.release.lto=true
```

**Feature Selection for Performance:**
```bash
# Minimal build for best performance
cargo build --release --no-default-features --features demo-only

# Console only for minimal resource usage
cargo build --release --no-default-features
```

### Runtime Optimizations

**Audio Buffer Configuration:**
```bash
# Smaller FFT size for lower latency
retroview --fft-size 1024

# Larger FFT size for better frequency resolution
retroview --fft-size 4096
```

**Graphics Performance:**
```bash
# Lower resolution for better performance (modify source)
# Or use console mode for minimal GPU usage
retroview --graphics console
```

## Uninstallation

### Remove Installed Binary

**System Installation:**
```bash
# Remove from system location
sudo rm /usr/local/bin/retroview

# Remove config directory (optional)
rm -rf ~/.config/retroview
```

**Cargo Installation:**
```bash
# Uninstall via Cargo
cargo uninstall retroview

# Remove config directory (optional)
rm -rf ~/.config/retroview
```

### Remove Build Dependencies

**Rust (if no longer needed):**
```bash
# Uninstall Rust and Cargo
rustup self uninstall
```

**Audio Dependencies (Linux, if no longer needed):**
```bash
# Ubuntu/Debian
sudo apt remove libasound2-dev libpulse-dev

# Fedora
sudo dnf remove alsa-lib-devel pulseaudio-libs-devel
```

This installation guide covers all common scenarios and platforms, providing users with multiple installation options and comprehensive troubleshooting information.