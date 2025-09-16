# Error Handling Reference

RetroView uses a comprehensive error handling system based on `anyhow::Error` for propagation and custom error types for specific domains.

## Error Handling Philosophy

RetroView follows Rust best practices for error handling:

- **Fail fast**: Detect and report errors early
- **Contextual information**: Provide helpful error messages
- **Graceful degradation**: Continue operation when possible
- **User-friendly**: Present errors in understandable terms
- **Recoverable**: Enable recovery from non-fatal errors

## Core Error Types

### `anyhow::Error`

Primary error type for most public APIs, providing rich context and chaining.

```rust
use anyhow::{Context, Result};

// Basic usage
pub fn load_audio_file(path: &str) -> Result<AudioData> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("Failed to open audio file: {}", path))?;

    decode_audio_file(file)
        .context("Audio decoding failed")?
}
```

### `RetroViewError`

Application-specific error enumeration for typed error handling.

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RetroViewError {
    #[error("Audio system initialization failed: {reason}")]
    AudioInitialization { reason: String },

    #[error("Graphics system initialization failed: {reason}")]
    GraphicsInitialization { reason: String },

    #[error("Configuration validation failed: {field} = {value}")]
    ConfigurationValidation { field: String, value: String },

    #[error("Unsupported audio format: {format} (supported: {supported:?})")]
    UnsupportedAudioFormat { format: String, supported: Vec<String> },

    #[error("Audio device '{device}' not available")]
    AudioDeviceUnavailable { device: String },

    #[error("File operation failed: {operation} on {path}")]
    FileOperation { operation: String, path: String },

    #[error("Invalid parameter: {parameter} must be {constraint}")]
    InvalidParameter { parameter: String, constraint: String },

    #[error("Resource not found: {resource_type} '{name}'")]
    ResourceNotFound { resource_type: String, name: String },

    #[error("Permission denied: {action} requires {permission}")]
    PermissionDenied { action: String, permission: String },

    #[error("Feature not available: {feature} (requires compilation with --features {required_features})")]
    FeatureNotAvailable { feature: String, required_features: String },

    #[error("Internal error: {details}")]
    Internal { details: String },
}
```

## Error Categories

### Audio Errors

#### Initialization Errors

```rust
// Audio device not available
AudioProcessor::new(2048, Some("nonexistent_device".to_string()))
    .context("Failed to initialize audio processor")?;

// Common causes:
// - Audio system not running (PulseAudio, ALSA)
// - Device permissions
// - Driver issues
// - Hardware not connected
```

#### Runtime Audio Errors

```rust
// Device disconnection during operation
impl AudioProcessor {
    pub async fn handle_device_error(&mut self, error: AudioError) -> Result<()> {
        match error {
            AudioError::DeviceDisconnected => {
                log::warn!("Audio device disconnected, switching to demo mode");
                self.fallback_to_demo_mode().await?;
                Ok(())
            }
            AudioError::BufferOverrun => {
                log::warn!("Audio buffer overrun, increasing buffer size");
                self.increase_buffer_size()?;
                Ok(())
            }
            AudioError::SampleRateChanged(new_rate) => {
                log::info!("Sample rate changed to {} Hz", new_rate);
                self.update_sample_rate(new_rate)?;
                Ok(())
            }
            _ => Err(error.into()),
        }
    }
}
```

#### File Loading Errors

```rust
#[derive(Debug, Error)]
pub enum AudioFileError {
    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("Unsupported format: {format}")]
    UnsupportedFormat { format: String },

    #[error("Corrupted file: {reason}")]
    CorruptedFile { reason: String },

    #[error("Insufficient memory for file size {size_mb} MB")]
    InsufficientMemory { size_mb: usize },

    #[error("Decoding error: {details}")]
    DecodingError { details: String },
}

// Usage example
fn load_audio_with_fallback(primary: &str, fallback: &str) -> Result<AudioData> {
    match load_audio_file(primary) {
        Ok(data) => Ok(data),
        Err(e) => {
            log::warn!("Failed to load {}: {}", primary, e);
            log::info!("Attempting fallback: {}", fallback);
            load_audio_file(fallback)
                .with_context(|| format!("Both primary ({}) and fallback ({}) failed", primary, fallback))
        }
    }
}
```

### Graphics Errors

#### Window Creation Errors

```rust
#[derive(Debug, Error)]
pub enum GraphicsError {
    #[error("Window creation failed: {reason}")]
    WindowCreationFailed { reason: String },

    #[error("Unsupported resolution: {width}x{height}")]
    UnsupportedResolution { width: usize, height: usize },

    #[error("Graphics memory allocation failed: requested {size_mb} MB")]
    MemoryAllocationFailed { size_mb: usize },

    #[error("Render target creation failed: {details}")]
    RenderTargetFailed { details: String },
}

// Graceful graphics fallback
impl KaleidoscopeWindow {
    pub fn new_with_fallback(mode: String) -> Result<Self> {
        // Try high resolution first
        if let Ok(window) = Self::new_with_resolution(mode.clone(), 1920, 1080) {
            return Ok(window);
        }

        // Fall back to standard resolution
        if let Ok(window) = Self::new_with_resolution(mode.clone(), 800, 600) {
            log::warn!("Falling back to 800x600 resolution");
            return Ok(window);
        }

        // Last resort: minimal resolution
        Self::new_with_resolution(mode, 640, 480)
            .context("Failed to create graphics window with any supported resolution")
    }
}
```

#### Rendering Errors

```rust
// Non-fatal rendering errors
pub fn safe_render_frame(buffer: &mut [u32], params: &EffectParams) -> Result<()> {
    match render_effect(buffer, params) {
        Ok(()) => Ok(()),
        Err(RenderError::OutOfBounds { x, y }) => {
            log::debug!("Clipping pixel at ({}, {})", x, y);
            Ok(()) // Continue rendering
        }
        Err(RenderError::InvalidColor { value }) => {
            log::debug!("Invalid color value: {}, using fallback", value);
            Ok(()) // Continue with fallback color
        }
        Err(RenderError::MemoryCorruption) => {
            log::error!("Memory corruption detected, reinitializing buffer");
            Err(RenderError::MemoryCorruption.into())
        }
    }
}
```

### Configuration Errors

#### Validation Errors

```rust
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Invalid FFT size: {size} (must be power of 2 between 512 and 8192)")]
    InvalidFftSize { size: usize },

    #[error("Invalid sample rate: {rate} Hz (must be between 8000 and 192000)")]
    InvalidSampleRate { rate: f32 },

    #[error("Invalid window size: {width}x{height} (minimum 320x240)")]
    InvalidWindowSize { width: usize, height: usize },

    #[error("Invalid parameter range: {param} = {value} (valid range: {min} to {max})")]
    InvalidParameterRange { param: String, value: f32, min: f32, max: f32 },

    #[error("Configuration file error: {path} - {reason}")]
    FileError { path: String, reason: String },
}

impl Config {
    pub fn validate(&self) -> Result<(), ConfigError> {
        // Validate FFT size
        if !self.audio.fft_size.is_power_of_two() ||
           self.audio.fft_size < 512 ||
           self.audio.fft_size > 8192 {
            return Err(ConfigError::InvalidFftSize { size: self.audio.fft_size });
        }

        // Validate sample rate
        if self.audio.sample_rate < 8000.0 || self.audio.sample_rate > 192000.0 {
            return Err(ConfigError::InvalidSampleRate { rate: self.audio.sample_rate });
        }

        // Validate window size
        if self.graphics.window_width < 320 || self.graphics.window_height < 240 {
            return Err(ConfigError::InvalidWindowSize {
                width: self.graphics.window_width,
                height: self.graphics.window_height
            });
        }

        Ok(())
    }
}
```

#### File System Errors

```rust
fn load_config_with_recovery(path: &Path) -> Result<Config> {
    match Config::load_from_file(path) {
        Ok(config) => {
            // Validate loaded configuration
            if let Err(e) = config.validate() {
                log::warn!("Configuration validation failed: {}", e);
                log::info!("Using default configuration with user overrides");
                Ok(merge_with_defaults(config))
            } else {
                Ok(config)
            }
        }
        Err(e) if e.downcast_ref::<std::io::Error>().map(|io| io.kind()) == Some(std::io::ErrorKind::NotFound) => {
            log::info!("Configuration file not found, creating default");
            let default_config = Config::default();
            default_config.save_to_file(path)?;
            Ok(default_config)
        }
        Err(e) => {
            log::error!("Failed to load configuration: {}", e);
            log::info!("Using default configuration");
            Ok(Config::default())
        }
    }
}
```

## Error Recovery Strategies

### Graceful Degradation

```rust
pub struct ErrorRecoveryManager {
    fallback_audio: bool,
    fallback_graphics: bool,
    retry_count: HashMap<String, usize>,
    max_retries: usize,
}

impl ErrorRecoveryManager {
    pub fn handle_audio_error(&mut self, error: &AudioError) -> RecoveryAction {
        match error {
            AudioError::DeviceNotFound(_) | AudioError::DeviceUnavailable(_) => {
                if !self.fallback_audio {
                    self.fallback_audio = true;
                    RecoveryAction::FallbackToDemo
                } else {
                    RecoveryAction::Continue
                }
            }
            AudioError::BufferOverrun => {
                let retry_key = "buffer_overrun".to_string();
                let count = self.retry_count.entry(retry_key).or_insert(0);
                *count += 1;

                if *count < self.max_retries {
                    RecoveryAction::IncreaseBufferSize
                } else {
                    RecoveryAction::FallbackToDemo
                }
            }
            AudioError::PermissionDenied => RecoveryAction::RequestPermission,
            _ => RecoveryAction::Retry,
        }
    }
}

pub enum RecoveryAction {
    Retry,
    FallbackToDemo,
    IncreaseBufferSize,
    RequestPermission,
    Continue,
    Abort,
}
```

### User-Friendly Error Messages

```rust
pub fn format_user_error(error: &RetroViewError) -> String {
    match error {
        RetroViewError::AudioDeviceUnavailable { device } => {
            format!(
                "Audio device '{}' is not available.\n\
                 Possible solutions:\n\
                 • Check if the device is connected\n\
                 • Try running with --input demo for testing\n\
                 • Check audio permissions",
                device
            )
        }
        RetroViewError::UnsupportedAudioFormat { format, supported } => {
            format!(
                "Audio format '{}' is not supported.\n\
                 Supported formats: {}\n\
                 Consider converting your file to MP3, WAV, or FLAC.",
                format,
                supported.join(", ")
            )
        }
        RetroViewError::FeatureNotAvailable { feature, required_features } => {
            format!(
                "Feature '{}' is not available in this build.\n\
                 To enable this feature, compile with: cargo build --features {}",
                feature,
                required_features
            )
        }
        RetroViewError::ConfigurationValidation { field, value } => {
            format!(
                "Configuration error: {} = {}\n\
                 Check your configuration file for valid values.",
                field,
                value
            )
        }
        _ => error.to_string(),
    }
}
```

### Error Context Enhancement

```rust
// Add context to errors for better debugging
pub trait ErrorContext<T> {
    fn with_operation_context(self, operation: &str) -> anyhow::Result<T>;
    fn with_file_context(self, path: &Path) -> anyhow::Result<T>;
    fn with_audio_context(self, device: &str) -> anyhow::Result<T>;
}

impl<T, E> ErrorContext<T> for Result<T, E>
where
    E: std::error::Error + Send + Sync + 'static,
{
    fn with_operation_context(self, operation: &str) -> anyhow::Result<T> {
        self.with_context(|| format!("Operation '{}' failed", operation))
    }

    fn with_file_context(self, path: &Path) -> anyhow::Result<T> {
        self.with_context(|| format!("File operation failed: {}", path.display()))
    }

    fn with_audio_context(self, device: &str) -> anyhow::Result<T> {
        self.with_context(|| format!("Audio operation failed for device '{}'", device))
    }
}

// Usage
AudioProcessor::new(2048, Some("default".to_string()))
    .with_operation_context("audio initialization")
    .with_audio_context("default")?;
```

## Error Reporting and Logging

### Structured Logging

```rust
use log::{error, warn, info, debug};

// Error logging with context
pub fn log_error_with_context(error: &anyhow::Error, context: &str) {
    error!("{}: {}", context, error);

    // Log the full error chain
    let mut source = error.source();
    while let Some(err) = source {
        error!("  Caused by: {}", err);
        source = err.source();
    }

    // Log backtrace in debug builds
    #[cfg(debug_assertions)]
    if let Some(backtrace) = error.backtrace() {
        debug!("Backtrace:\n{}", backtrace);
    }
}

// Warning for recoverable errors
pub fn log_recoverable_error(error: &RetroViewError, recovery: &str) {
    warn!("Recoverable error: {} (recovery: {})", error, recovery);
}

// Info for expected fallbacks
pub fn log_fallback(from: &str, to: &str, reason: &str) {
    info!("Falling back from {} to {} (reason: {})", from, to, reason);
}
```

### Error Metrics

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::collections::HashMap;

pub struct ErrorMetrics {
    error_counts: HashMap<String, AtomicUsize>,
    total_errors: AtomicUsize,
    last_error_time: std::sync::Mutex<Option<std::time::Instant>>,
}

impl ErrorMetrics {
    pub fn record_error(&self, error_type: &str) {
        self.error_counts
            .entry(error_type.to_string())
            .or_insert_with(|| AtomicUsize::new(0))
            .fetch_add(1, Ordering::Relaxed);

        self.total_errors.fetch_add(1, Ordering::Relaxed);

        if let Ok(mut last_time) = self.last_error_time.lock() {
            *last_time = Some(std::time::Instant::now());
        }
    }

    pub fn get_error_count(&self, error_type: &str) -> usize {
        self.error_counts
            .get(error_type)
            .map(|count| count.load(Ordering::Relaxed))
            .unwrap_or(0)
    }
}
```

## Testing Error Conditions

### Error Injection for Testing

```rust
#[cfg(test)]
pub struct ErrorInjector {
    inject_audio_failure: bool,
    inject_graphics_failure: bool,
    inject_file_failure: bool,
}

#[cfg(test)]
impl ErrorInjector {
    pub fn inject_audio_error(&mut self) {
        self.inject_audio_failure = true;
    }

    pub fn should_fail_audio(&self) -> bool {
        self.inject_audio_failure
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_audio_fallback_on_device_failure() {
        let mut injector = ErrorInjector::default();
        injector.inject_audio_error();

        let result = AudioProcessor::new_with_injector(2048, Some("test_device".to_string()), &injector);

        match result {
            Ok(processor) => {
                assert_eq!(processor.get_source(), AudioSource::Demo);
            }
            Err(e) => panic!("Expected fallback to demo mode, got error: {}", e),
        }
    }

    #[test]
    fn test_config_validation_errors() {
        let mut config = Config::default();
        config.audio.fft_size = 1000; // Invalid: not power of 2

        let result = config.validate();
        assert!(result.is_err());

        if let Err(ConfigError::InvalidFftSize { size }) = result {
            assert_eq!(size, 1000);
        } else {
            panic!("Expected InvalidFftSize error");
        }
    }
}
```

## Best Practices

### Error Handling Guidelines

1. **Use appropriate error types**:
   - `anyhow::Error` for error propagation
   - Custom error enums for typed error handling
   - `Result<T, E>` for all fallible operations

2. **Provide context**:
   - Use `.context()` for additional information
   - Include relevant values in error messages
   - Chain errors to preserve the full error path

3. **Handle errors gracefully**:
   - Implement fallback mechanisms
   - Continue operation when possible
   - Provide clear user guidance

4. **Log appropriately**:
   - Error level for unrecoverable errors
   - Warn level for recoverable errors
   - Info level for expected fallbacks

5. **Test error conditions**:
   - Test error paths explicitly
   - Verify error messages are helpful
   - Ensure graceful degradation works

### Example: Comprehensive Error Handling

```rust
pub async fn start_retroview(config: Config) -> Result<()> {
    // Initialize with comprehensive error handling
    let audio_processor = AudioProcessor::new(config.audio.fft_size, config.audio.input_device)
        .context("Failed to initialize audio processor")?;

    let visualizer = match config.graphics.enabled {
        true => {
            match KaleidoscopeWindow::new(config.effects.default_mode.to_string()) {
                Ok(window) => Visualizer::Graphics(window),
                Err(e) => {
                    log::warn!("Graphics initialization failed: {}, falling back to console", e);
                    Visualizer::Console(ConsoleVisualizer::new(
                        config.console.console_width,
                        config.effects.default_mode.to_string()
                    ))
                }
            }
        }
        false => {
            Visualizer::Console(ConsoleVisualizer::new(
                config.console.console_width,
                config.effects.default_mode.to_string()
            ))
        }
    };

    run_visualization_loop(audio_processor, visualizer).await
        .context("Visualization loop failed")
}
```

This comprehensive error handling system ensures RetroView can gracefully handle failures while providing useful feedback to users and developers.