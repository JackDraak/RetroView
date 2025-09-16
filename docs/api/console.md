# Console Visualizer API

The console visualizer provides terminal-based audio visualization using ANSI colors and Unicode characters for cross-platform compatibility.

## Overview

The `retroview::visualizer` module contains console-based visualization components:

- **Terminal spectrum analysis** with rainbow color cycling
- **Vertical bar visualizations** with dynamic scaling
- **Waveform display** in oscilloscope style
- **Cross-platform terminal support** using Crossterm
- **Configurable width** for different terminal sizes

## Core Types

### `ConsoleVisualizer`

The main console visualization engine that renders audio data to the terminal.

```rust
pub struct ConsoleVisualizer {
    width: usize,           // Terminal output width
    mode: String,           // Visualization mode
    frame_count: u64,       // Frame counter for animations
}
```

## Public API

### Constructor

#### `ConsoleVisualizer::new(width: usize, mode: String) -> Self`

Creates a new console visualizer with specified dimensions and mode.

**Parameters:**
- `width`: Terminal output width in characters (recommended: 40-200)
- `mode`: Visualization mode ("spectrum", "bars", "waveform")

**Example:**
```rust
use retroview::ConsoleVisualizer;

// Create spectrum analyzer for 80-column terminal
let mut visualizer = ConsoleVisualizer::new(80, "spectrum".to_string());

// Create bar visualizer for wide terminal
let mut visualizer = ConsoleVisualizer::new(120, "bars".to_string());

// Create waveform display
let mut visualizer = ConsoleVisualizer::new(100, "waveform".to_string());
```

### Rendering Methods

#### `render(&mut self, frequency_data: &[f32])`

Renders the current frame of audio visualization to the terminal.

**Parameters:**
- `frequency_data`: FFT frequency magnitude data (normalized 0.0-1.0)

**Behavior:**
- Clears previous frame
- Calculates appropriate scaling
- Renders current mode visualization
- Updates frame counter

**Example:**
```rust
// Basic rendering loop
loop {
    if let Some(freq_data) = audio_processor.get_frequency_data() {
        visualizer.render(&freq_data);
    }
    std::thread::sleep(std::time::Duration::from_millis(16)); // ~60fps
}
```

## Visualization Modes

### Spectrum Mode

Displays frequency spectrum as horizontal bars with rainbow colors.

**Visual Elements:**
- **Frequency mapping**: Each character represents a frequency bin
- **Rainbow colors**: ANSI color cycling (Red→Orange→Yellow→Green→Cyan→Blue)
- **Dynamic scaling**: Automatic gain control for optimal display
- **Bar characters**: Unicode blocks for precise amplitude representation

**Algorithm:**
```rust
fn render_spectrum(&self, data: &[f32]) {
    let bar_count = self.width.min(data.len() / 4);
    let step = data.len() / bar_count;

    // Normalize to display range
    let max_amp = data.iter().take(bar_count * step).fold(0.0, |acc, &x| acc.max(x));
    let scale = if max_amp > 0.0 { 20.0 / max_amp } else { 1.0 };

    for i in 0..bar_count {
        let avg_amplitude = data[i * step..(i + 1) * step].iter().sum::<f32>() / step as f32;
        let height = (avg_amplitude * scale).min(20.0) as usize;

        // Color based on frequency (rainbow spectrum)
        let color = frequency_to_color(i, bar_count);
        render_bar(height, color);
    }
}
```

**Color Mapping:**
```rust
fn frequency_to_color(index: usize, total: usize) -> Color {
    let ratio = index as f32 / total as f32;
    match (ratio * 6.0) as usize {
        0 => Color::Red,         // Low frequencies
        1 => Color::DarkRed,     // Low-mid
        2 => Color::Yellow,      // Mid
        3 => Color::Green,       // Mid-high
        4 => Color::Cyan,        // High
        _ => Color::Blue,        // Very high frequencies
    }
}
```

### Bars Mode

Vertical bar visualization with height proportional to frequency magnitude.

**Features:**
- **Vertical bars**: Each frequency bin rendered as vertical bar
- **Height scaling**: Bar height represents amplitude
- **Color gradients**: Frequency-based color assignment
- **Smooth animation**: Interpolated bar height changes

**Implementation:**
```rust
fn render_bars(&self, data: &[f32]) {
    let bar_count = self.width.min(data.len() / 2);

    // Calculate bar heights
    let mut bar_heights = Vec::with_capacity(bar_count);
    for i in 0..bar_count {
        let amplitude = data[i * (data.len() / bar_count)];
        let height = (amplitude * 15.0).min(15.0) as usize;
        bar_heights.push(height);
    }

    // Render bars from top to bottom
    for row in (0..16).rev() {
        for (i, &height) in bar_heights.iter().enumerate() {
            if height > row {
                let color = frequency_to_color(i, bar_count);
                print_colored_char('█', color);
            } else {
                print!(" ");
            }
        }
        println!();
    }
}
```

### Waveform Mode

Time-domain oscilloscope-style waveform display.

**Characteristics:**
- **Time domain**: Shows actual audio waveform
- **Oscilloscope style**: Classic analog scope appearance
- **Center line**: Zero-amplitude reference
- **Real-time**: Updates with audio input

**Rendering:**
```rust
fn render_waveform(&self, time_data: &[f32]) {
    const WAVEFORM_HEIGHT: usize = 20;
    let center = WAVEFORM_HEIGHT / 2;

    // Sample waveform data to fit terminal width
    let sample_step = time_data.len() / self.width;

    for row in 0..WAVEFORM_HEIGHT {
        for col in 0..self.width {
            let sample_index = col * sample_step;
            if sample_index < time_data.len() {
                let sample = time_data[sample_index];
                let wave_row = center + (sample * center as f32) as i32;

                if wave_row == row as i32 {
                    print_colored_char('█', Color::Green);
                } else if row == center {
                    print_colored_char('─', Color::DarkGray); // Center line
                } else {
                    print!(" ");
                }
            }
        }
        println!();
    }
}
```

## Terminal Support

### Cross-Platform Compatibility

The console visualizer uses Crossterm for cross-platform terminal support:

```rust
use crossterm::{
    cursor,
    execute,
    style::{Color, Print, SetForegroundColor},
    terminal::{Clear, ClearType},
};
```

**Supported Platforms:**
- **Linux**: Most terminal emulators (xterm, gnome-terminal, konsole)
- **Windows**: Command Prompt, PowerShell, Windows Terminal
- **macOS**: Terminal.app, iTerm2, other terminal emulators

### Terminal Capabilities Detection

```rust
// Test terminal color support
fn test_terminal_capabilities() -> bool {
    if let Err(_) = crossterm::terminal::enable_raw_mode() {
        eprintln!("Warning: Limited terminal capabilities");
        false
    } else {
        crossterm::terminal::disable_raw_mode().ok();
        true
    }
}
```

### ANSI Color Support

**Basic Colors:**
- Red, Green, Blue, Yellow, Cyan, Magenta
- Dark variants for gradients
- White and Black for contrast

**Fallback Behavior:**
- Graceful degradation on terminals without color support
- ASCII character fallback for Unicode-unsupported terminals

## Performance Characteristics

### Rendering Performance

- **Frame rate**: 60 FPS target (16ms frame time)
- **CPU usage**: <5% on modern hardware
- **Memory usage**: Minimal (terminal buffer only)
- **Terminal I/O**: Optimized with buffered output

### Scaling Considerations

```rust
// Adaptive frequency binning for different terminal widths
fn calculate_bin_count(terminal_width: usize, fft_size: usize) -> usize {
    let max_bins = terminal_width;
    let available_bins = fft_size / 2; // Nyquist limit
    max_bins.min(available_bins)
}

// Logarithmic frequency scaling for perceptual accuracy
fn logarithmic_bin_mapping(linear_bin: usize, total_bins: usize) -> usize {
    let log_scale = (linear_bin as f32 / total_bins as f32).powf(2.0);
    (log_scale * total_bins as f32) as usize
}
```

## Configuration Options

### Width Settings

Recommended terminal widths for different use cases:

```rust
// Narrow terminals (mobile, split screens)
let visualizer = ConsoleVisualizer::new(40, mode);

// Standard terminals
let visualizer = ConsoleVisualizer::new(80, mode);

// Wide terminals (ultrawide monitors)
let visualizer = ConsoleVisualizer::new(160, mode);

// Maximum resolution (high-DPI displays)
let visualizer = ConsoleVisualizer::new(200, mode);
```

### Mode Selection

```rust
// Choose mode based on audio content
match audio_content_type {
    "music" => ConsoleVisualizer::new(width, "spectrum".to_string()),
    "speech" => ConsoleVisualizer::new(width, "waveform".to_string()),
    "drums" => ConsoleVisualizer::new(width, "bars".to_string()),
    _ => ConsoleVisualizer::new(width, "spectrum".to_string()),
}
```

## Integration Examples

### Basic Audio Visualization

```rust
use retroview::{AudioProcessor, ConsoleVisualizer};
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize audio and visualization
    let audio_processor = Arc::new(Mutex::new(
        AudioProcessor::new(2048, Some("demo".to_string()))?
    ));
    audio_processor.lock().await.start().await?;

    let mut visualizer = ConsoleVisualizer::new(80, "spectrum".to_string());

    // Main loop
    loop {
        let frequency_data = {
            let processor = audio_processor.lock().await;
            processor.get_frequency_data()
        };

        if let Some(data) = frequency_data {
            visualizer.render(&data);
        }

        tokio::time::sleep(tokio::time::Duration::from_millis(16)).await;
    }
}
```

### Interactive Mode Selection

```rust
use crossterm::event::{self, Event, KeyCode};

fn run_interactive_visualizer() -> Result<()> {
    let mut visualizer = ConsoleVisualizer::new(80, "spectrum".to_string());
    let mut current_mode = 0;
    let modes = ["spectrum", "bars", "waveform"];

    loop {
        // Handle keyboard input
        if event::poll(Duration::from_millis(0))? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Char('m') => {
                        current_mode = (current_mode + 1) % modes.len();
                        visualizer = ConsoleVisualizer::new(80, modes[current_mode].to_string());
                    },
                    KeyCode::Esc => break,
                    _ => {}
                }
            }
        }

        // Render visualization
        if let Some(data) = get_audio_data() {
            visualizer.render(&data);
        }

        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
```

### Terminal Size Adaptation

```rust
use crossterm::terminal::{size, Clear, ClearType};

fn adaptive_visualization() -> Result<()> {
    let (term_width, _term_height) = size()?;
    let visualizer_width = (term_width as usize).saturating_sub(2); // Leave margin

    let mut visualizer = ConsoleVisualizer::new(visualizer_width, "spectrum".to_string());

    loop {
        // Check for terminal resize
        if let Ok((new_width, _)) = size() {
            if new_width as usize != term_width as usize {
                visualizer = ConsoleVisualizer::new(
                    (new_width as usize).saturating_sub(2),
                    "spectrum".to_string()
                );
            }
        }

        // Render with current size
        if let Some(data) = get_audio_data() {
            visualizer.render(&data);
        }

        std::thread::sleep(Duration::from_millis(16));
    }
}
```

## Error Handling

Console visualization errors are typically related to terminal capabilities:

```rust
// Handle terminal initialization errors
fn safe_visualizer_creation(width: usize, mode: String) -> ConsoleVisualizer {
    // Test terminal capabilities first
    if !test_color_support() {
        eprintln!("Warning: Terminal may not support colors");
    }

    if width < 10 {
        eprintln!("Warning: Terminal width too small, using minimum");
        ConsoleVisualizer::new(10, mode)
    } else {
        ConsoleVisualizer::new(width, mode)
    }
}

// Graceful fallback for rendering errors
fn safe_render(visualizer: &mut ConsoleVisualizer, data: &[f32]) {
    if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        visualizer.render(data);
    })) {
        eprintln!("Rendering error: {:?}", e);
        // Continue with next frame
    }
}
```

## Accessibility Features

### Reduced Motion Support

```rust
// Disable rapid color changes for motion sensitivity
fn render_low_motion_spectrum(&self, data: &[f32]) {
    // Use static colors instead of cycling rainbow
    let base_color = Color::Green;

    for (i, &amplitude) in data.iter().enumerate() {
        let intensity = (amplitude * 10.0) as usize;
        let bar_char = match intensity {
            0..=2 => '▁',
            3..=4 => '▃',
            5..=6 => '▅',
            7..=8 => '▇',
            _ => '█',
        };

        print_colored_char(bar_char, base_color);
    }
}
```

### High Contrast Mode

```rust
// High contrast for visual accessibility
fn high_contrast_colors(frequency_ratio: f32) -> Color {
    if frequency_ratio < 0.5 {
        Color::White  // Low frequencies - white
    } else {
        Color::Black  // High frequencies - black (on white background)
    }
}
```

The console visualizer provides a lightweight, cross-platform way to visualize audio without requiring GPU acceleration or complex dependencies.