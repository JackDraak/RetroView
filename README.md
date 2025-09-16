# RetroView 🌈

A Jeff Minter-inspired audio visualizer with real-time FFT analysis and kaleidoscopic displays, built in Rust.

![RetroView Demo](https://img.shields.io/badge/Rust-Audio%20Visualizer-orange?style=for-the-badge&logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)

## Features

### 🎆 Visual Modes
- **Kaleidoscope**: Symmetrical mandala-like patterns with audio-reactive segments
- **Tunnel**: Infinite tunnel effects with spiraling patterns
- **Plasma**: Classic demoscene plasma effects with audio modulation
- **Text Mode**: Psychedelic text effects with real-time editing
- **Spectrum**: Console-based frequency spectrum with rainbow colors
- **Bars**: Vertical bar visualization with color cycling
- **Waveform**: Real-time waveform display

### 🎨 User Experience Features
- **Preset Management**: Save, load, and organize visual presets
- **Advanced Input System**: Customizable key bindings with repeat support
- **Professional HUD**: Parameter display, help system, and status indicators
- **Text Editing**: Real-time text input with cursor navigation
- **Accessibility**: Enterprise-grade support for various accessibility needs
- **Visual Feedback**: Animated UI elements with constructivist design principles

### 🎵 Audio Processing
- **Real-time FFT analysis** using RustFFT
- **Multiple audio sources**: System audio, file playback, demo mode
- **Audio output**: Built-in audio synthesis and playback
- **Frequency band separation**: Bass, mid, and treble reactive parameters
- **Demo mode**: Built-in simulated audio for testing without audio hardware
- **Volume control**: Real-time audio level adjustment
- **Playback controls**: Play/pause functionality for enhanced user experience

### 🖥️ Display Options
- **GPU-accelerated window**: 800x600 real-time rendering using minifb
- **Console visualization**: ANSI color terminal output
- **Cross-platform**: Windows, macOS, Linux support
- **HUD Overlay**: Professional UI with parameter display and help system
- **Accessibility Features**: High contrast mode, color blindness support, screen reader compatibility
- **Text Input System**: Real-time text editing with cursor support

### 🎮 Interactive Controls
- **SPACE**: Toggle auto-rotation
- **↑/↓**: Adjust speed/sensitivity
- **←/→**: Change segment count / Navigate UI
- **R**: Randomize parameters
- **T**: Enter text editing mode
- **S**: Switch visual modes
- **P**: Play/Pause audio
- **H**: Toggle help display
- **TAB**: Next preset
- **SHIFT+TAB**: Previous preset
- **SHIFT+S**: Save current settings as preset
- **+/-**: Volume control
- **ESC**: Exit / Cancel text editing

## Quick Start

### Prerequisites
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Ubuntu/Debian: Install audio dependencies (optional)
sudo apt update
sudo apt install libasound2-dev pkg-config
```

### Installation Methods

#### Option 1: Automated Installation (Recommended)
```bash
# Linux/macOS
curl -sSL https://raw.githubusercontent.com/JackDraak/RetroView/main/scripts/install.sh | bash

# Windows (PowerShell as Administrator)
iwr -useb https://raw.githubusercontent.com/JackDraak/RetroView/main/scripts/install.ps1 | iex
```

#### Option 2: Docker Installation
```bash
# Console mode
docker run --rm -it retroview:latest

# Development environment
docker-compose up retroview-dev
```

#### Option 3: Package Managers (Coming Soon)
```bash
# Ubuntu/Debian
sudo apt install retroview

# Fedora/RHEL
sudo dnf install retroview

# macOS
brew install retroview

# Cargo
cargo install retroview
```

#### Option 4: Manual Installation
```bash
git clone https://github.com/JackDraak/RetroView.git
cd RetroView
cargo build --release
```

### Usage

**GUI Mode (Recommended)**:
```bash
# Kaleidoscope mode with demo audio
cargo run --release -- --graphics gpu --mode kaleidoscope

# Tunnel effect with demo audio
cargo run --release -- --graphics gpu --mode tunnel

# Without audio dependencies (demo mode only)
cargo run --no-default-features --features "demo-only,graphics" -- --graphics gpu --mode kaleidoscope
```

**Console Mode**:
```bash
# Spectrum analyzer in terminal
cargo run --release -- --graphics console --mode spectrum --width 80

# Demo mode without audio hardware
cargo run --no-default-features --features demo-only -- --graphics console --mode spectrum --width 60
```

**Audio Sources**:
```bash
# Load audio file
cargo run --release -- --input song.mp3 --graphics gpu --mode kaleidoscope

# Specify audio device
cargo run --release -- --input "default" --graphics gpu --mode tunnel

# Demo mode (no audio input required)
cargo run --release -- --input demo --graphics gpu --mode plasma
```

## Command Line Options

```
retroview [OPTIONS]

OPTIONS:
    -i, --input <INPUT>        Audio input: device name, file path, or 'demo'
    -f, --fft-size <FFT_SIZE>  FFT size (power of 2) [default: 2048]
    -m, --mode <MODE>          Visualization mode [default: spectrum]
                               Options: spectrum, bars, waveform, kaleidoscope, tunnel, plasma
    -g, --graphics <GRAPHICS>  Graphics backend [default: console]
                               Options: console, gpu
    -w, --width <WIDTH>        Console output width [default: 80]
    -h, --help                 Print help information
```

## Technical Details

### Architecture
- **Audio Processing**: Multi-threaded with `tokio` async runtime
- **FFT Analysis**: High-performance spectral analysis with configurable window sizes
- **Graphics Pipeline**: Real-time pixel buffer rendering with HSV color space
- **Cross-platform**: Uses `cpal` for audio I/O and `minifb` for windowing
- **Input Management**: Advanced action-based input system with modifier support
- **Accessibility Engine**: Color adjustment, contrast enhancement, and audio cues
- **Preset System**: JSON-based configuration management with categories
- **HUD Rendering**: Constructivist UI design with animation support

### Feature Flags
```toml
default = ["audio", "graphics"]
audio = ["cpal", "symphonia"]      # Audio input capabilities
graphics = ["minifb", "glam"]      # GPU window rendering
demo-only = []                     # Demo mode without audio dependencies
```

### Performance
- **60 FPS** real-time rendering
- **Low latency** audio processing
- **Efficient FFT** with configurable buffer sizes (512-8192 samples)
- **Memory efficient** with pre-allocated buffers

## Development Commands

RetroView provides a comprehensive development workflow through a Makefile:

### Quick Development
```bash
make help          # Show all available commands
make build         # Build debug version
make release       # Build optimized release
make test          # Run comprehensive test suite
make dev-all       # Run full development workflow (format, lint, test)
```

### Package Building
```bash
make package-deb   # Generate Debian package
make package-rpm   # Generate RPM package
make package-all   # Generate all distribution packages
make docker-build  # Build Docker images
```

### Release Management
```bash
make release-patch # Create patch release (0.0.x)
make release-minor # Create minor release (0.x.0)
make release-major # Create major release (x.0.0)
```

### CI/CD Integration
```bash
make ci-local      # Run CI checks locally before pushing
make security-audit # Run security dependency audit
make clean-all     # Clean all build artifacts
```

## Compilation Options

**Full Features** (requires audio libraries):
```bash
cargo build --release
```

**Demo Mode Only** (no audio dependencies):
```bash
cargo build --no-default-features --features demo-only
```

**Graphics Only** (no audio, GPU rendering):
```bash
cargo build --no-default-features --features "demo-only,graphics"
```

## Inspiration

RetroView draws inspiration from:
- **Jeff Minter's** psychedelic visualizers (Winamp AVS, Neon)
- **Demoscene** plasma and tunnel effects
- **Classic audio visualizers** like MilkDrop and ProjectM
- **Retro computing** aesthetics and mathematical art

## Project Structure

```
RetroView/
├── src/
│   ├── audio/                    # Audio processing and FFT analysis
│   ├── graphics/                 # GPU rendering and visual effects
│   │   ├── accessibility.rs      # Accessibility features and color adjustments
│   │   ├── input_controller.rs   # Advanced input handling system
│   │   ├── preset_manager.rs     # Preset management and serialization
│   │   ├── hud_overlay.rs        # Professional UI overlay system
│   │   └── effects.rs            # Visual effects and parameters
│   ├── visualizer/               # Console-based visualization
│   ├── utils/                    # Configuration and utilities
│   └── main.rs                   # CLI interface and application entry
├── docs/                         # Comprehensive documentation
├── tests/                        # Enterprise-grade test suite
├── benches/                      # Performance benchmarks
├── .github/workflows/            # CI/CD pipeline
├── presets/                      # User and factory presets
├── Cargo.toml                    # Rust dependencies and features
└── README.md                     # This file
```

## Documentation

RetroView features comprehensive professional documentation:

### 📚 User Documentation
- **[User Guide](docs/USER_GUIDE.md)** - Complete feature guide and usage examples
- **[Installation Guide](docs/INSTALLATION_GUIDE.md)** - Cross-platform installation instructions
- **[Troubleshooting Guide](docs/TROUBLESHOOTING_GUIDE.md)** - Comprehensive problem resolution

### 🔧 Technical Documentation
- **[Developer Guide](docs/DEVELOPER_GUIDE.md)** - Architecture overview and API reference
- **[Performance Guide](docs/PERFORMANCE_GUIDE.md)** - Optimization and benchmarking
- **[Features Documentation](FEATURES.md)** - Detailed technical implementation

### 📋 Project Information
- **[Testing Report](TEST_COVERAGE_REPORT.md)** - Comprehensive testing infrastructure
- **[Ubuntu Setup](UBUNTU_SETUP.md)** - Ubuntu-specific instructions
- **[Documentation Index](docs/README.md)** - Complete documentation overview

## Contributing

RetroView welcomes contributions! Please refer to the [Developer Guide](docs/DEVELOPER_GUIDE.md) for:
- Architecture overview and design principles
- API reference and extension points
- Contributing guidelines and code standards
- Testing framework and performance requirements

Areas for contribution:
- Additional visual effects and modes
- Enhanced accessibility features
- Performance optimizations
- Platform-specific enhancements
- Documentation improvements

## License

MIT License - see [LICENSE](LICENSE) for details.

## Project Status

RetroView is a **production-ready** audio visualizer featuring:

✅ **Complete Core Features**: All visual modes and audio processing implemented
✅ **Enterprise-Grade UI**: Professional HUD, accessibility, and preset management
✅ **Comprehensive Testing**: 48+ test cases with performance benchmarks
✅ **Cross-Platform Support**: Linux, Windows, macOS with consistent performance
✅ **Professional Documentation**: Complete user and developer documentation suite
✅ **Performance Optimized**: 60 FPS target with efficient algorithms
✅ **Accessibility Ready**: Color blindness support, high contrast, screen reader compatibility

## Acknowledgments

- **Jeff Minter** for pioneering psychedelic visualization and inspiration
- **The Rust Community** for excellent audio and math libraries
- **Demoscene Artists** for mathematical and visual inspiration
- **Classic Visualizers** (AcidWarp, MilkDrop, ProjectM, Winamp AVS) for legacy reference
- **Accessibility Community** for guidance on inclusive design
- **Testing Specialists** who contributed to the comprehensive test suite
- **UX Designers** who enhanced the professional user experience