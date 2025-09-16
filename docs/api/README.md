# RetroView API Reference

This directory contains comprehensive API documentation for all public modules, functions, and types in the RetroView audio visualizer.

## Documentation Structure

- **[Core API](./core.md)** - Main application interfaces and entry points
- **[Audio Processing API](./audio.md)** - Audio input, FFT analysis, and frequency processing
- **[Graphics API](./graphics.md)** - GPU rendering, visual effects, and window management
- **[Console Visualizer API](./console.md)** - Terminal-based visualization modes
- **[Utilities API](./utils.md)** - Configuration, helpers, and utility functions
- **[Types Reference](./types.md)** - Data structures, enums, and type definitions
- **[Error Handling](./errors.md)** - Error types and error handling patterns

## Getting Started with the API

### Basic Usage

```rust
use retroview::{AudioProcessor, ConsoleVisualizer};

// Create audio processor with default settings
let mut processor = AudioProcessor::new(2048, Some("demo".to_string()))?;
processor.start().await?;

// Create console visualizer
let mut visualizer = ConsoleVisualizer::new(80, "spectrum".to_string());

// Render loop
loop {
    if let Some(frequency_data) = processor.get_frequency_data() {
        visualizer.render(&frequency_data);
    }
    tokio::time::sleep(tokio::time::Duration::from_millis(16)).await;
}
```

### GPU Graphics (when enabled)

```rust
#[cfg(feature = "graphics")]
use retroview::{KaleidoscopeWindow, EffectParams};

// Create GPU window with kaleidoscope effect
let mut window = KaleidoscopeWindow::new("kaleidoscope".to_string())?;
let audio_processor = Arc::new(Mutex::new(
    AudioProcessor::new(2048, Some("demo".to_string()))?
));

// Run interactive visualization
window.run(audio_processor).await?;
```

## Feature Flags

RetroView uses Cargo feature flags to control compilation:

```toml
[features]
default = ["audio", "graphics"]
audio = ["cpal", "symphonia"]      # Audio input capabilities
graphics = ["minifb", "glam"]      # GPU window rendering
demo-only = []                     # Demo mode without audio dependencies
```

## Module Organization

- **`retroview::audio`** - Audio processing and analysis
- **`retroview::graphics`** - GPU rendering and visual effects (feature-gated)
- **`retroview::visualizer`** - Console-based visualization
- **`retroview::utils`** - Configuration and utilities

## Thread Safety

All main APIs are designed for async/concurrent usage:

- `AudioProcessor` uses `tokio::sync::Mutex` for thread-safe access
- Graphics components handle their own synchronization
- Console visualizers are single-threaded by design

## Performance Considerations

- Use appropriate FFT sizes (powers of 2, typically 1024-4096)
- Target 60 FPS for smooth visualization
- Consider feature flags to reduce dependencies
- Use release builds for optimal performance

## Error Handling

All public APIs return `Result<T, anyhow::Error>` for consistent error handling. See the [Error Handling](./errors.md) documentation for details on error types and recovery strategies.