# Ubuntu Setup Guide for RetroView

## Prerequisites

### Rust Installation
```bash
# Install Rust via rustup (recommended)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Verify installation
rustc --version
cargo --version
```

### Audio System Setup
```bash
# Install ALSA and PulseAudio development packages
sudo apt update
sudo apt install libasound2-dev libpulse-dev build-essential

# Install PulseAudio tools for system audio capture
sudo apt install pulseaudio pulseaudio-utils pavucontrol

# For advanced audio routing (system audio capture)
sudo apt install pulseaudio-module-loopback

# Ensure user is in audio group
sudo usermod -a -G audio $USER

# Log out and back in for group changes to take effect
```

## System Audio Capture Setup

### Method 1: PulseAudio Loopback (Recommended)
```bash
# Create a virtual loopback device
pactl load-module module-loopback latency_msec=1

# List audio sources to verify
pactl list sources short
```

### Method 2: Monitor Device Setup
```bash
# List all audio sources to find monitor devices
pactl list sources short

# Use monitor device with RetroView
cargo run -- --device "monitor"
```

### Audio Permissions
```bash
# Check audio permissions
ls -la /dev/snd/
groups $USER  # Should include 'audio'

# If needed, restart audio service
systemctl --user restart pulseaudio
```

## Development Setup
```bash
# Clone and setup project
cd /path/to/RetroView

# Build and run
cargo run

# Or build optimized release
cargo build --release
./target/release/retroview
```

## Troubleshooting

### Audio Not Working
```bash
# Check PulseAudio status
pulseaudio --check -vvv

# Restart PulseAudio
pulseaudio -k
pulseaudio --start

# Check browser audio permissions in browser settings
```

### Performance Issues
```bash
# Increase audio buffer size if needed
echo "default-sample-rate = 44100" >> ~/.pulse/daemon.conf
echo "default-sample-format = s16le" >> ~/.pulse/daemon.conf

# Restart PulseAudio
pulseaudio -k && pulseaudio --start
```

### Rust Compilation Errors
```bash
# Update Rust toolchain
rustup update

# Install missing system dependencies
sudo apt install pkg-config libasound2-dev

# Clean and rebuild
cargo clean
cargo build
```

## Testing
```bash
# Test with audio file playback
paplay /usr/share/sounds/alsa/Front_Left.wav

# Monitor audio levels
pavucontrol  # Use GUI to check levels
```