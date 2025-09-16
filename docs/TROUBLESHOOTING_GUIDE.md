# RetroView Troubleshooting Guide

Comprehensive troubleshooting guide for common issues and their solutions.

## Table of Contents
1. [Quick Diagnostics](#quick-diagnostics)
2. [Installation Issues](#installation-issues)
3. [Runtime Problems](#runtime-problems)
4. [Performance Issues](#performance-issues)
5. [Audio Problems](#audio-problems)
6. [Graphics Issues](#graphics-issues)
7. [Feature-Specific Issues](#feature-specific-issues)
8. [Platform-Specific Issues](#platform-specific-issues)
9. [Advanced Diagnostics](#advanced-diagnostics)

## Quick Diagnostics

### First Steps for Any Issue
1. **Verify Installation**:
   ```bash
   cargo --version    # Should be 1.70.0+
   rustc --version   # Should be 1.70.0+
   ```

2. **Test Demo Mode**:
   ```bash
   cargo run --no-default-features --features demo-only -- --graphics console
   ```
   If this works, the core system is functional.

3. **Check Build Configuration**:
   ```bash
   cargo check
   cargo clippy
   ```

4. **Enable Detailed Logging**:
   ```bash
   RUST_LOG=debug cargo run --release
   ```

### Quick Fix Checklist
- [ ] Using release build (`--release`)
- [ ] Audio dependencies installed (if using audio features)
- [ ] Display environment properly configured
- [ ] File permissions correct
- [ ] Sufficient system resources available

## Installation Issues

### Rust Installation Problems

#### "cargo: command not found"
**Cause**: Rust toolchain not properly installed or not in PATH.

**Solutions**:
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Or add to your shell profile
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

#### "error: Microsoft Visual C++ 14.0 is required" (Windows)
**Cause**: Missing C++ build tools on Windows.

**Solutions**:
1. **Visual Studio Community** (Recommended):
   - Download from [visualstudio.microsoft.com](https://visualstudio.microsoft.com/)
   - Select "C++ build tools" during installation

2. **Visual Studio Build Tools**:
   - Download "Build Tools for Visual Studio"
   - Select "C++ build tools" workload

3. **Alternative**: Use MinGW-w64
   ```bash
   # Install via MSYS2
   pacman -S mingw-w64-x86_64-gcc
   ```

### Dependency Installation Problems

#### "failed to run custom build command for `alsa-sys`" (Linux)
**Cause**: Missing ALSA development libraries.

**Solutions**:
```bash
# Ubuntu/Debian
sudo apt update
sudo apt install libasound2-dev pkg-config build-essential

# CentOS/RHEL/Fedora
sudo yum install alsa-lib-devel pkg-config gcc

# Arch Linux
sudo pacman -S alsa-lib pkg-config base-devel
```

#### "Could not find directory of OpenSSL installation"
**Cause**: Missing OpenSSL development libraries.

**Solutions**:
```bash
# Ubuntu/Debian
sudo apt install libssl-dev

# macOS
brew install openssl
# May need to set environment variables:
export OPENSSL_ROOT_DIR=/usr/local/opt/openssl

# CentOS/RHEL
sudo yum install openssl-devel
```

#### "linker `cc` not found"
**Cause**: Missing C compiler.

**Solutions**:
```bash
# Ubuntu/Debian
sudo apt install build-essential

# macOS
xcode-select --install

# CentOS/RHEL
sudo yum groupinstall "Development Tools"
```

### Git Clone Issues

#### "Permission denied (publickey)"
**Cause**: SSH key not configured for GitHub.

**Solutions**:
```bash
# Use HTTPS instead
git clone https://github.com/your-username/RetroView.git

# Or configure SSH key
ssh-keygen -t rsa -b 4096 -C "your_email@example.com"
# Add public key to GitHub account
```

#### "fatal: unable to access 'https://github.com/...': SSL certificate problem"
**Cause**: SSL/TLS certificate issues.

**Solutions**:
```bash
# Update certificates
# Ubuntu/Debian
sudo apt update && sudo apt install ca-certificates

# Or temporarily bypass (not recommended for production)
git config --global http.sslverify false
```

## Runtime Problems

### Application Won't Start

#### "No suitable audio device found"
**Cause**: No audio input device available or accessible.

**Diagnosis**:
```bash
# Check available audio devices (Linux)
arecord -l
pacmd list-sources

# macOS
system_profiler SPAudioDataType
```

**Solutions**:
1. **Use Demo Mode**:
   ```bash
   cargo run --no-default-features --features demo-only
   ```

2. **Check Audio Permissions**:
   ```bash
   # Linux: Add user to audio group
   sudo usermod -a -G audio $USER
   # Log out and back in

   # macOS: System Preferences > Security & Privacy > Microphone
   ```

3. **Test Audio System**:
   ```bash
   # Linux
   arecord -d 5 test.wav  # Test recording
   aplay test.wav         # Test playback

   # macOS
   # Use QuickTime Player to test recording
   ```

#### "Window creation failed"
**Cause**: Display system not available or improperly configured.

**Diagnosis**:
```bash
# Check display environment
echo $DISPLAY  # Should show something like ":0" or "localhost:10.0"
echo $WAYLAND_DISPLAY  # For Wayland systems

# Check running display servers
ps aux | grep -E "(X|wayland|Xorg)"
```

**Solutions**:
1. **Use Console Mode**:
   ```bash
   cargo run --release -- --graphics console --mode spectrum
   ```

2. **Fix Display Environment**:
   ```bash
   # Start X11 session
   startx

   # Or for SSH with X11 forwarding
   ssh -X user@hostname
   export DISPLAY=localhost:10.0
   ```

3. **Check Display Permissions**:
   ```bash
   # Allow X11 connections
   xhost +local:
   ```

### Crash Issues

#### Segmentation Fault / Access Violation
**Cause**: Memory access error, often due to buffer overruns or threading issues.

**Diagnosis**:
```bash
# Run with debug symbols
cargo build
RUST_BACKTRACE=1 cargo run

# Or use GDB (Linux)
cargo build
gdb target/debug/retroview
(gdb) run
# When it crashes:
(gdb) bt  # Show backtrace
```

**Solutions**:
1. **Use Release Build**:
   ```bash
   cargo build --release
   cargo run --release
   ```

2. **Reduce Resource Usage**:
   ```bash
   cargo run --release -- --fft-size 512 --graphics console
   ```

3. **Check System Resources**:
   ```bash
   free -h    # Check available memory
   df -h      # Check disk space
   ```

#### "thread 'main' panicked at..."
**Cause**: Rust panic due to assertion failure or explicit panic.

**Diagnosis**:
```bash
# Enable full backtrace
RUST_BACKTRACE=full cargo run
```

**Common Panic Solutions**:
- **"index out of bounds"**: Buffer size mismatch, try different FFT size
- **"called `Result::unwrap()` on an `Err` value"**: Resource unavailable, use demo mode
- **Audio-related panics**: Use `--input demo` to bypass audio hardware

## Performance Issues

### Low Frame Rate / Stuttering

#### Frame Rate Below 60 FPS
**Diagnosis**:
```bash
# Monitor system resources
top    # Check CPU usage
htop   # More detailed view
iotop  # Check disk I/O

# Profile the application
cargo build --release
perf record ./target/release/retroview  # Linux
perf report
```

**Solutions**:
1. **Use Release Build**:
   ```bash
   cargo build --release  # Critical for performance
   ```

2. **Reduce FFT Size**:
   ```bash
   cargo run --release -- --fft-size 512  # From default 2048
   ```

3. **Console Mode**:
   ```bash
   cargo run --release -- --graphics console --mode spectrum
   ```

4. **Reduce Console Width**:
   ```bash
   cargo run --release -- --graphics console --width 40
   ```

5. **System Optimizations**:
   ```bash
   # Linux: Set CPU governor to performance
   echo performance | sudo tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor

   # Close other applications
   # Ensure sufficient RAM available
   ```

### High CPU Usage

#### Excessive CPU Consumption
**Cause**: Inefficient processing or resource contention.

**Solutions**:
1. **Lower Processing Load**:
   ```bash
   cargo run --release -- --fft-size 512 --graphics console
   ```

2. **Check Background Processes**:
   ```bash
   top -n 1 -b | head -20  # Show top CPU consumers
   ```

3. **Use Demo Mode**:
   ```bash
   cargo run --no-default-features --features demo-only
   ```

### Memory Issues

#### High Memory Usage
**Diagnosis**:
```bash
# Monitor memory usage
ps aux | grep retroview
valgrind --tool=memcheck ./target/debug/retroview  # Linux
```

**Solutions**:
1. **Use Release Build** (optimized memory layout):
   ```bash
   cargo build --release
   ```

2. **Reduce Buffer Sizes**:
   ```bash
   cargo run --release -- --fft-size 512
   ```

3. **Monitor for Memory Leaks**:
   ```bash
   # Linux
   valgrind --leak-check=full ./target/debug/retroview
   ```

## Audio Problems

### No Audio Input

#### "No audio detected" / Silent Visualization
**Diagnosis**:
```bash
# Test audio input
arecord -d 5 -f cd test.wav  # Linux
aplay test.wav

# Check microphone levels
alsamixer  # Linux
# Navigate to capture devices, ensure not muted
```

**Solutions**:
1. **Check Microphone Settings**:
   - Linux: `alsamixer`, unmute and adjust levels
   - macOS: System Preferences > Sound > Input
   - Windows: Sound settings, check microphone levels

2. **Grant Audio Permissions**:
   - macOS: System Preferences > Security & Privacy > Microphone
   - Linux: Add user to `audio` group

3. **Test with Demo Mode**:
   ```bash
   cargo run --release -- --input demo
   ```

4. **Specify Audio Device**:
   ```bash
   cargo run --release -- --input "USB Microphone"
   ```

### Audio File Issues

#### "Failed to load audio file"
**Diagnosis**:
```bash
# Check file format
file audio.mp3

# Check file permissions
ls -la audio.mp3
```

**Solutions**:
1. **Supported Formats**: MP3, FLAC, WAV, OGG
2. **Convert if Necessary**:
   ```bash
   ffmpeg -i input.m4a output.mp3
   ```

3. **Check File Path**:
   ```bash
   # Use absolute path
   cargo run --release -- --input /full/path/to/audio.mp3
   ```

### Audio Latency / Sync Issues

#### Visual Effects Not Synchronized with Audio
**Solutions**:
1. **Reduce Buffer Size**:
   ```bash
   cargo run --release -- --fft-size 1024  # Faster response
   ```

2. **Check System Audio Latency**:
   ```bash
   # Linux: Check PulseAudio configuration
   pacmd list-sinks | grep -A 5 "sample spec"
   ```

3. **Use Direct Audio Input**:
   ```bash
   # Bypass audio processing layers when possible
   cargo run --release -- --input "hw:0,0"  # Linux ALSA direct
   ```

## Graphics Issues

### Display Problems

#### Window Won't Open / Black Screen
**Diagnosis**:
```bash
# Check graphics capabilities
glxinfo | grep "direct rendering"  # Linux OpenGL
lshw -c display  # Hardware info
```

**Solutions**:
1. **Use Console Mode**:
   ```bash
   cargo run --release -- --graphics console
   ```

2. **Check Display Environment**:
   ```bash
   # Ensure X11/Wayland is running
   echo $DISPLAY
   ps aux | grep X
   ```

3. **Software Rendering**:
   RetroView uses software rendering, so GPU drivers aren't critical, but display system must be functional.

#### Colors Look Wrong / Distorted
**Solutions**:
1. **Check Color Depth**:
   ```bash
   xdpyinfo | grep depth  # Linux
   ```

2. **Terminal Color Support**:
   ```bash
   # Test terminal color support
   echo $COLORTERM
   echo $TERM
   ```

3. **Use Different Terminal**:
   - Try different terminal emulators
   - Ensure 256-color or truecolor support

### Text Mode Issues

#### Text Not Visible / Garbled
**Solutions**:
1. **Use Short Text**:
   ```bash
   # Keep text under 15 characters
   # Use ALL CAPS for better visibility
   ```

2. **Adjust Text Content**:
   - Avoid special characters that might not render well
   - Use letters and numbers primarily

3. **Check Font Rendering**:
   - Different terminals may render text effects differently
   - Try GUI mode for consistent text rendering

## Feature-Specific Issues

### Preset System Issues

#### "Failed to save preset"
**Diagnosis**:
```bash
# Check preset directory permissions
ls -la presets/
mkdir -p presets  # Create if doesn't exist
```

**Solutions**:
1. **Check Write Permissions**:
   ```bash
   chmod 755 presets/
   touch presets/test.json  # Test write access
   ```

2. **Manual Preset Directory**:
   ```bash
   mkdir -p ~/.config/retroview/presets
   ```

#### "Preset not found"
**Solutions**:
1. **List Available Presets**:
   ```bash
   ls presets/*.json  # Check what presets exist
   ```

2. **Reset to Factory Presets**:
   ```bash
   rm -rf presets/  # Remove corrupted presets
   # Factory presets will be recreated on next run
   ```

### Input System Issues

#### Keys Not Responding
**Solutions**:
1. **Check Window Focus**: Ensure RetroView window has focus
2. **Test Different Keys**: Try ESC to exit as a test
3. **Restart Application**: Input state might be corrupted

#### Text Input Not Working
**Solutions**:
1. **Enter Text Mode**: Press `T` to enter text editing mode
2. **Check Keyboard Layout**: Some special keyboards may have issues
3. **Use Simple Characters**: Stick to A-Z, 0-9 initially

### Accessibility Issues

#### High Contrast Mode Not Working
**Solutions**:
1. **Manual Configuration**: Edit accessibility settings directly
2. **Check Color Support**: Ensure display supports required color depth
3. **Use Console Mode**: May have better accessibility support

## Platform-Specific Issues

### Linux Issues

#### "Permission denied" for Audio
```bash
# Add user to audio group
sudo usermod -a -G audio $USER
# Log out and log back in

# Or check PulseAudio permissions
pulseaudio --check -v
```

#### X11 vs Wayland Issues
```bash
# Force X11 on systems with Wayland
export GDK_BACKEND=x11
export QT_QPA_PLATFORM=xcb

# Or use console mode for Wayland compatibility
cargo run --release -- --graphics console
```

#### AppArmor / SELinux Restrictions
```bash
# Check for security policy restrictions
dmesg | grep -i denied
journalctl | grep -i apparmor

# Temporarily disable for testing (not recommended for production)
sudo aa-complain /path/to/retroview  # AppArmor
```

### Windows Issues

#### "VCRUNTIME140.dll not found"
**Solution**: Install Visual C++ Redistributable
- Download from Microsoft's website
- Install appropriate version (x64)

#### Audio Device Access Issues
**Solutions**:
1. **Check Windows Audio Service**:
   ```powershell
   services.msc  # Ensure Windows Audio service is running
   ```

2. **Windows Audio Permissions**:
   - Settings > Privacy > Microphone
   - Ensure RetroView has microphone access

#### PowerShell Execution Policy
```powershell
# If scripts won't run
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

### macOS Issues

#### "Operation not permitted" Errors
**Solutions**:
1. **Grant Full Disk Access**:
   - System Preferences > Security & Privacy > Privacy
   - Full Disk Access, add Terminal or your terminal app

2. **Microphone Permissions**:
   - System Preferences > Security & Privacy > Privacy
   - Microphone, ensure RetroView or Terminal has access

#### Gatekeeper Issues
```bash
# If macOS blocks execution
sudo spctl --master-disable  # Disable Gatekeeper temporarily
# Or sign the binary for proper macOS distribution
```

#### Homebrew Issues
```bash
# Fix Homebrew permissions
brew doctor
brew update

# Reinstall if necessary
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/uninstall.sh)"
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

## Advanced Diagnostics

### Logging and Debugging

#### Enable Detailed Logging
```bash
# Different log levels
RUST_LOG=error cargo run --release    # Errors only
RUST_LOG=warn cargo run --release     # Warnings and errors
RUST_LOG=info cargo run --release     # Information, warnings, errors
RUST_LOG=debug cargo run --release    # All messages
RUST_LOG=trace cargo run --release    # Maximum verbosity
```

#### Component-Specific Logging
```bash
# Log specific modules only
RUST_LOG=retroview::audio=debug cargo run --release
RUST_LOG=retroview::graphics=debug cargo run --release
RUST_LOG=retroview::input=debug cargo run --release
```

### Performance Profiling

#### CPU Profiling (Linux)
```bash
# Install perf tools
sudo apt install linux-perf  # Ubuntu
sudo yum install perf        # CentOS/RHEL

# Profile application
sudo perf record -g ./target/release/retroview
sudo perf report
```

#### Memory Profiling
```bash
# Valgrind (Linux)
sudo apt install valgrind
valgrind --tool=memcheck --leak-check=full ./target/debug/retroview

# macOS Instruments
instruments -t Allocations ./target/release/retroview
```

### Network Diagnostics
RetroView doesn't use network, but if you suspect network issues:
```bash
# Check for any network dependencies
lsof -i  # List open network connections
netstat -tuln  # List listening ports
```

## Getting Additional Help

### Self-Help Resources
1. **Built-in Help**: Press `H` in the application
2. **Command Line Help**: `cargo run -- --help`
3. **Test Suite**: `cargo test` to verify system functionality
4. **Benchmarks**: `cargo bench` to check performance

### Reporting Issues
When reporting issues, include:
1. **System Information**:
   ```bash
   uname -a  # Operating system
   cargo --version  # Rust version
   rustc --version  # Compiler version
   ```

2. **Build Configuration**:
   ```bash
   cargo check  # Any build warnings
   ```

3. **Error Messages**:
   ```bash
   RUST_BACKTRACE=full cargo run  # Full error trace
   ```

4. **System Resources**:
   ```bash
   free -h  # Available memory
   df -h    # Disk space
   ```

### Community Resources
- Check existing GitHub issues for similar problems
- Review the comprehensive test suite documentation
- Consult the Developer Guide for technical implementation details

---

*RetroView Troubleshooting Guide v2.0*
*Comprehensive Problem Resolution for Professional Audio Visualizer*