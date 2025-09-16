# Audio Processing API

The audio processing module provides real-time audio input, FFT analysis, and frequency domain processing for driving visual effects.

## Overview

The `retroview::audio` module contains the core audio processing functionality:

- **Real-time audio capture** from system devices or file playback
- **FFT spectral analysis** using high-performance RustFFT
- **Frequency band separation** for bass, mid, and treble reactive parameters
- **Demo mode** with simulated audio for testing without audio hardware

## Core Types

### `AudioProcessor`

The main audio processing engine that handles input, analysis, and provides frequency data to visualizers.

```rust
pub struct AudioProcessor {
    // Configuration
    fft_size: usize,
    source: AudioSource,

    // Processed data
    frequency_data: Arc<Mutex<Vec<f32>>>,
    time_data: Arc<Mutex<Vec<f32>>>,

    // Audio streams (when audio feature enabled)
    #[cfg(feature = "audio")]
    input_stream: Option<Stream>,
    #[cfg(feature = "audio")]
    output_stream: Option<Stream>,

    // Playback state
    start_time: Option<Instant>,
    playback_position: Arc<Mutex<usize>>,
    is_playing: Arc<Mutex<bool>>,
}
```

### `AudioSource`

Represents different types of audio input sources.

```rust
#[derive(Clone)]
pub enum AudioSource {
    Demo,                    // Simulated multi-frequency audio
    Device(String),          // System audio device
    File(String),           // Audio file path
}
```

## Public API

### Constructor

#### `AudioProcessor::new(fft_size: usize, input: Option<String>) -> Result<Self>`

Creates a new audio processor with specified FFT size and input source.

**Parameters:**
- `fft_size`: FFT window size (must be power of 2, typically 512-8192)
- `input`: Optional input specifier:
  - `None` or `"demo"` - Use demo mode
  - `"default"` - Use default system audio device
  - File path - Load and play audio file

**Returns:** `Result<AudioProcessor, anyhow::Error>`

**Example:**
```rust
// Demo mode (no audio hardware required)
let processor = AudioProcessor::new(2048, Some("demo".to_string()))?;

// System audio capture
let processor = AudioProcessor::new(2048, Some("default".to_string()))?;

// File playback
let processor = AudioProcessor::new(2048, Some("song.mp3".to_string()))?;
```

### Control Methods

#### `start(&mut self) -> Result<()>`

Initializes and starts the audio processing pipeline.

**Behavior:**
- Initializes audio streams (if audio feature enabled)
- Starts FFT processing thread
- Begins demo mode generation (if applicable)

**Example:**
```rust
let mut processor = AudioProcessor::new(2048, None)?;
processor.start().await?;
```

#### `stop(&mut self) -> Result<()>`

Stops audio processing and cleans up resources.

**Example:**
```rust
processor.stop().await?;
```

### Data Access Methods

#### `get_frequency_data(&self) -> Option<Vec<f32>>`

Returns the latest FFT frequency domain data.

**Returns:**
- `Some(Vec<f32>)` - Frequency magnitudes (0.0 to 1.0 normalized)
- `None` - No data available yet

**Data Format:**
- Length: `fft_size / 2` (Nyquist frequency limit)
- Values: Linear magnitude spectrum, normalized to [0.0, 1.0]
- Index 0: DC component (0 Hz)
- Index `fft_size/2 - 1`: Nyquist frequency

**Example:**
```rust
if let Some(freq_data) = processor.get_frequency_data() {
    println!("Bass energy: {:.2}", freq_data[0..8].iter().sum::<f32>() / 8.0);
    println!("Mid energy: {:.2}", freq_data[16..32].iter().sum::<f32>() / 16.0);
    println!("High energy: {:.2}", freq_data[40..56].iter().sum::<f32>() / 16.0);
}
```

#### `get_time_data(&self) -> Option<Vec<f32>>`

Returns the latest time domain audio samples.

**Returns:**
- `Some(Vec<f32>)` - Raw audio samples (-1.0 to 1.0)
- `None` - No data available

**Example:**
```rust
if let Some(time_data) = processor.get_time_data() {
    let rms = (time_data.iter().map(|x| x * x).sum::<f32>() / time_data.len() as f32).sqrt();
    println!("RMS level: {:.3}", rms);
}
```

### Query Methods

#### `get_sample_rate(&self) -> f32`

Returns the current audio sample rate in Hz.

**Example:**
```rust
let sample_rate = processor.get_sample_rate();
println!("Sample rate: {} Hz", sample_rate);
```

#### `get_fft_size(&self) -> usize`

Returns the configured FFT window size.

#### `is_active(&self) -> bool`

Returns true if audio processing is currently active.

## Frequency Band Analysis

The audio spectrum is divided into perceptually meaningful frequency bands:

### Band Definitions (at 44.1 kHz sample rate)

```rust
// Standard frequency band separation
const BASS_BINS: std::ops::Range<usize> = 0..8;      // 0-344 Hz
const MID_BINS: std::ops::Range<usize> = 16..32;     // 688-1378 Hz
const HIGH_BINS: std::ops::Range<usize> = 40..56;    // 1722-2410 Hz

// Usage example
fn analyze_frequency_bands(freq_data: &[f32]) -> (f32, f32, f32) {
    let bass = freq_data[BASS_BINS].iter().sum::<f32>() / BASS_BINS.len() as f32;
    let mid = freq_data[MID_BINS].iter().sum::<f32>() / MID_BINS.len() as f32;
    let high = freq_data[HIGH_BINS].iter().sum::<f32>() / HIGH_BINS.len() as f32;
    (bass, mid, high)
}
```

### Frequency Calculation

Convert FFT bin index to frequency:

```rust
fn bin_to_frequency(bin: usize, sample_rate: f32, fft_size: usize) -> f32 {
    bin as f32 * sample_rate / fft_size as f32
}
```

## Demo Mode Audio Generation

When using demo mode, the processor generates simulated multi-frequency audio:

```rust
// Demo audio consists of three frequency components
const DEMO_BASS_FREQ: f32 = 60.0;      // Deep bass
const DEMO_MID_FREQ: f32 = 440.0;      // Musical A4
const DEMO_HIGH_FREQ: f32 = 2000.0;    // Presence range

// Amplitudes modulated over time for dynamic effects
let bass_amp = 0.3 + 0.2 * (time * 0.5).sin();
let mid_amp = 0.4 + 0.3 * (time * 1.2).sin();
let high_amp = 0.2 + 0.15 * (time * 2.1).sin();

// Combined waveform
let sample = bass_amp * (DEMO_BASS_FREQ * 2.0 * PI * time).sin() +
             mid_amp * (DEMO_MID_FREQ * 2.0 * PI * time).sin() +
             high_amp * (DEMO_HIGH_FREQ * 2.0 * PI * time).sin();
```

## Audio File Support

When compiled with the `audio` feature, RetroView supports multiple audio formats via Symphonia:

### Supported Formats
- **MP3** - MPEG Audio Layer III
- **FLAC** - Free Lossless Audio Codec
- **WAV** - Waveform Audio File Format
- **OGG** - Ogg Vorbis
- **M4A** - MPEG-4 Audio (AAC)

### File Loading Example

```rust
// Load and play audio file
let processor = AudioProcessor::new(2048, Some("music.mp3".to_string()))?;
processor.start().await?;

// File playback includes metadata extraction and seeking capabilities
```

## Error Handling

The audio module uses `anyhow::Error` for error handling:

```rust
use anyhow::{Context, Result};

// Audio initialization with context
let processor = AudioProcessor::new(2048, Some("invalid_file.mp3".to_string()))
    .context("Failed to initialize audio processor")?;

// Common error scenarios:
// - Invalid FFT size (not power of 2)
// - Audio device unavailable
// - Unsupported file format
// - File not found
// - Audio system permission denied
```

## Performance Notes

### FFT Size Selection

Choose FFT size based on requirements:
- **512**: Low latency, reduced frequency resolution
- **1024**: Balanced performance and resolution
- **2048**: Good resolution, moderate CPU usage (recommended)
- **4096**: High resolution, increased CPU usage
- **8192**: Maximum resolution, high CPU usage

### Memory Usage

Approximate memory usage per AudioProcessor:
- **Audio buffers**: ~64 KB (circular buffers)
- **FFT workspace**: ~32 KB (complex numbers)
- **Frequency data**: `fft_size * 4` bytes
- **Time data**: `fft_size * 4` bytes

### CPU Usage

Typical CPU usage (2048 FFT size):
- **FFT processing**: 5-10% CPU
- **Audio I/O**: 1-2% CPU
- **Demo generation**: <1% CPU

## Thread Safety

The AudioProcessor is designed for concurrent access:

```rust
use std::sync::{Arc, Mutex};

// Thread-safe shared access
let processor = Arc::new(Mutex::new(AudioProcessor::new(2048, None)?));

// Clone for use in async contexts
let processor_clone = processor.clone();
tokio::spawn(async move {
    loop {
        if let Some(data) = processor_clone.lock().await.get_frequency_data() {
            // Process audio data
        }
        tokio::time::sleep(Duration::from_millis(16)).await;
    }
});
```

## Feature Compilation

The audio module behavior depends on feature flags:

### With `audio` feature (default)
- Full device capture support via CPAL
- File playback via Symphonia
- Demo mode available

### With `demo-only` feature
- Demo mode only
- No audio dependencies
- Reduced binary size

### Build Examples

```bash
# Full audio capabilities
cargo build --features audio

# Demo mode only (no audio libs required)
cargo build --no-default-features --features demo-only

# Check compilation without audio dependencies
cargo check --no-default-features --features demo-only
```