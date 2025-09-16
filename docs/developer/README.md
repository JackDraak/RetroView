# Developer Documentation

This directory contains comprehensive documentation for developers working on or extending the RetroView audio visualizer.

## Documentation Structure

- **[Architecture Guide](./architecture.md)** - System design, module organization, and data flow
- **[Code Organization](./code-organization.md)** - Directory structure and module responsibilities
- **[Design Patterns](./design-patterns.md)** - Architectural patterns and coding conventions
- **[Contributing Guide](./contributing.md)** - How to contribute to the project
- **[Build System](./build-system.md)** - Cargo features, compilation options, and CI/CD
- **[Testing Strategy](./testing.md)** - Test organization, coverage, and best practices
- **[Performance](./performance.md)** - Optimization techniques and profiling
- **[Extension Points](./extension-points.md)** - How to add new features and effects

## Quick Start for Developers

### Development Environment Setup

```bash
# Clone the repository
git clone https://github.com/your-username/RetroView.git
cd RetroView

# Install Rust development tools
rustup component add clippy rustfmt

# Install development dependencies (Ubuntu/Debian)
sudo apt update
sudo apt install libasound2-dev pkg-config build-essential

# Build and test
cargo build
cargo test
cargo clippy
```

### Project Structure Overview

```
RetroView/
├── src/                    # Source code
│   ├── audio/             # Audio processing and FFT analysis
│   ├── graphics/          # GPU rendering and visual effects
│   ├── visualizer/        # Console-based visualization
│   ├── utils/             # Configuration and utilities
│   ├── lib.rs             # Library interface
│   └── main.rs            # Application entry point
├── tests/                 # Integration tests
├── benches/               # Performance benchmarks
├── docs/                  # Documentation
└── examples/              # Usage examples
```

### Core Concepts

#### Audio Processing Pipeline
1. **Input Sources**: Device capture, file playback, demo mode
2. **FFT Analysis**: Real-time spectral analysis using RustFFT
3. **Frequency Bands**: Bass/mid/high separation for visual reactivity
4. **Data Distribution**: Thread-safe sharing with visualizers

#### Graphics Architecture
1. **Effect System**: Modular visual effects with shared parameters
2. **Rendering Pipeline**: Pixel-based software rendering
3. **Input Handling**: Real-time parameter adjustment
4. **Cross-Platform**: minifb for window management

#### Feature Flag System
- **`audio`**: Audio input capabilities (CPAL, Symphonia)
- **`graphics`**: GPU window rendering (minifb, glam)
- **`demo-only`**: Demo mode without audio dependencies

### Development Workflow

#### Feature Development
1. Create feature branch: `git checkout -b feature/new-effect`
2. Implement changes with tests
3. Run full test suite: `cargo test`
4. Check code quality: `cargo clippy`
5. Format code: `cargo fmt`
6. Submit pull request

#### Testing Approaches
- **Unit tests**: Individual component testing
- **Integration tests**: End-to-end functionality
- **Performance tests**: Benchmarks for critical paths
- **Cross-platform tests**: Linux, Windows, macOS validation

#### Code Quality Standards
- **Safety**: No unsafe code in normal operation
- **Performance**: 60 FPS target for smooth visualization
- **Error handling**: Comprehensive error coverage with context
- **Documentation**: All public APIs documented
- **Accessibility**: Support for colorblind users and motion sensitivity

## Architecture Principles

### Modularity
- Clear separation between audio, graphics, and console modules
- Feature flags for optional dependencies
- Plugin-like effect system for easy extension

### Performance
- Zero-allocation paths in render loops
- SIMD-friendly algorithms where possible
- Efficient memory layout for cache locality

### Reliability
- Graceful degradation on hardware limitations
- Comprehensive error handling with recovery
- Extensive test coverage including edge cases

### Extensibility
- Clear interfaces for adding new visual effects
- Configuration system for user customization
- Plugin architecture for future enhancements

## Getting Help

- **Issues**: Report bugs and request features on GitHub
- **Discussions**: Ask questions in GitHub Discussions
- **Documentation**: Check docs/ directory for detailed guides
- **Code Review**: All changes reviewed for quality and consistency

## Development Tools

### Recommended IDE Setup
- **VS Code** with rust-analyzer extension
- **IntelliJ IDEA** with Rust plugin
- **Vim/Neovim** with rust.vim and coc-rust-analyzer

### Useful Cargo Commands
```bash
# Development builds
cargo build                    # Debug build
cargo build --release          # Optimized build

# Testing
cargo test                     # All tests
cargo test audio               # Audio module tests
cargo bench                    # Performance benchmarks

# Code quality
cargo clippy                   # Linting
cargo fmt                      # Code formatting
cargo doc --open               # Generate and open documentation

# Feature-specific builds
cargo build --no-default-features --features demo-only    # Minimal build
cargo build --features "audio graphics"                   # Full features
```

### Debugging and Profiling
```bash
# Debug builds with symbols
cargo build --profile dev

# Profile performance
cargo build --release
perf record target/release/retroview --input demo
perf report

# Memory debugging with Valgrind
cargo build
valgrind --tool=memcheck target/debug/retroview --input demo
```

This developer documentation provides everything needed to understand, extend, and contribute to the RetroView project effectively.