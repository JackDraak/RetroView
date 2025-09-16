#!/bin/bash
# Post-installation script for RetroView
# Sets up system integration and configuration

set -euo pipefail

# Create application directories
mkdir -p /usr/share/applications
mkdir -p /usr/share/pixmaps
mkdir -p /usr/share/doc/retroview

# Create desktop entry for GUI mode
cat > /usr/share/applications/retroview.desktop << 'EOF'
[Desktop Entry]
Name=RetroView Audio Visualizer
GenericName=Audio Visualizer
Comment=Jeff Minter-style audio visualizer with FFT analysis
Exec=retroview --graphics gpu --mode kaleidoscope
Icon=retroview
Terminal=false
Type=Application
Categories=AudioVideo;Audio;Graphics;
Keywords=audio;visualizer;music;fft;kaleidoscope;
StartupNotify=true
EOF

# Set up audio group membership for better audio access
if command -v usermod >/dev/null 2>&1; then
    # Add users to audio group if not already members
    for user in $(ls /home); do
        if id "$user" >/dev/null 2>&1; then
            usermod -a -G audio "$user" 2>/dev/null || true
        fi
    done
fi

# Create default configuration directory template
mkdir -p /etc/retroview
cat > /etc/retroview/default.toml << 'EOF'
# RetroView Default Configuration
# Users can copy this to ~/.config/retroview/config.toml and customize

[audio]
# Default FFT size for analysis
fft_size = 2048

# Audio input buffer size
buffer_size = 1024

[graphics]
# Default graphics mode: console or gpu
mode = "console"

# Default visualization effect
effect = "spectrum"

# Window dimensions for GUI mode
window_width = 800
window_height = 600

[colors]
# Color cycling speed (0.0 - 1.0)
cycle_speed = 0.1

# Use rainbow color scheme
rainbow = true
EOF

# Set up system audio configuration hints
if [ -d /etc/pulse/system.pa.d ]; then
    cat > /etc/pulse/system.pa.d/retroview.pa << 'EOF'
# RetroView audio configuration
# Enable low-latency audio for better visualization

# Load loopback module for system audio monitoring
load-module module-loopback
EOF
fi

# Configure udev rules for audio device access
if [ -d /etc/udev/rules.d ]; then
    cat > /etc/udev/rules.d/99-retroview-audio.rules << 'EOF'
# RetroView audio device permissions
# Allow members of audio group to access audio interfaces
SUBSYSTEM=="sound", GROUP="audio", MODE="0664"
KERNEL=="controlC[0-9]*", GROUP="audio", MODE="0664"
EOF
fi

# Update desktop database
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications/ 2>/dev/null || true
fi

# Update icon cache if available
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t /usr/share/pixmaps/ 2>/dev/null || true
fi

echo "RetroView post-installation complete."
echo "Users may need to log out and back in to access audio devices."