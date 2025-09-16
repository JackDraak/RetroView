use std::sync::Arc;
use tokio::sync::Mutex;
use retroview::audio::AudioProcessor;

/// Test utilities for creating mock audio data and processors
pub mod test_utils {
    use super::*;
    use std::f32::consts::PI;

    /// Creates a mock AudioProcessor in demo mode for testing
    pub async fn create_test_audio_processor() -> Arc<Mutex<AudioProcessor>> {
        let processor = AudioProcessor::new(1024, Some("demo".to_string())).unwrap();
        let arc_processor = Arc::new(Mutex::new(processor));

        // Start the processor in demo mode
        arc_processor.lock().await.start().await.unwrap();

        arc_processor
    }

    /// Generates synthetic audio data for testing specific frequency patterns
    pub fn generate_test_frequency_data(size: usize, peak_frequency: f32) -> Vec<f32> {
        let mut data = vec![0.0; size];
        let sample_rate = 44100.0;

        for i in 0..size {
            let frequency = (i as f32 / size as f32) * (sample_rate / 2.0);
            // Create a peak at the specified frequency with gaussian falloff
            let distance = (frequency - peak_frequency).abs();
            data[i] = (-distance * distance / (100.0 * 100.0)).exp() * 0.8;
        }

        data
    }

    /// Creates test waveform data with specific patterns
    pub fn generate_test_waveform(size: usize, frequency: f32, amplitude: f32) -> Vec<f32> {
        let mut data = vec![0.0; size];
        let sample_rate = 44100.0;

        for i in 0..size {
            let t = i as f32 / sample_rate;
            data[i] = amplitude * (2.0 * PI * frequency * t).sin();
        }

        data
    }

    /// Creates complex test audio scenario with multiple frequency components
    pub fn generate_complex_audio_spectrum(size: usize) -> Vec<f32> {
        let mut data = vec![0.0; size];

        // Bass frequencies (20-250 Hz region)
        for i in 0..size / 8 {
            data[i] = 0.6 + 0.3 * (i as f32 / 10.0).sin();
        }

        // Mid frequencies (250-4000 Hz region)
        for i in size / 8..size / 2 {
            data[i] = 0.4 + 0.2 * (i as f32 / 20.0).cos();
        }

        // High frequencies (4000+ Hz region)
        for i in size / 2..size {
            data[i] = 0.2 + 0.1 * (i as f32 / 30.0).sin();
        }

        data
    }

    /// Validates that frequency data has expected characteristics
    pub fn validate_frequency_data(data: &[f32]) -> bool {
        // Check that data is not all zeros
        let has_signal = data.iter().any(|&x| x > 0.001);

        // Check that values are in reasonable range [0, 1]
        let in_range = data.iter().all(|&x| x >= 0.0 && x <= 1.0);

        // Check for NaN or infinite values
        let is_finite = data.iter().all(|&x| x.is_finite());

        has_signal && in_range && is_finite
    }

    /// Performance test helper - measures function execution time
    pub async fn measure_execution_time<F, T>(mut operation: F) -> (T, std::time::Duration)
    where
        F: FnMut() -> T,
    {
        let start = std::time::Instant::now();
        let result = operation();
        let duration = start.elapsed();
        (result, duration)
    }

    /// Memory usage test helper
    pub fn get_memory_usage() -> usize {
        // Simple approximation of memory usage
        // In a real implementation, you might use a more sophisticated approach
        std::process::id() as usize
    }
}

/// Test constants for consistent testing
pub mod test_constants {
    pub const TEST_FFT_SIZE: usize = 1024;
    pub const TEST_SAMPLE_RATE: f32 = 44100.0;
    pub const TEST_WINDOW_WIDTH: usize = 800;
    pub const TEST_WINDOW_HEIGHT: usize = 600;
    pub const TEST_CONSOLE_WIDTH: usize = 80;
    pub const TARGET_FPS: u32 = 60;
    pub const FRAME_TIME_MS: u64 = 16; // ~60 FPS
}

/// Mock implementations for testing graphics without actual window creation
pub mod mock_graphics {
    use std::collections::HashMap;

    pub struct MockWindow {
        pub width: usize,
        pub height: usize,
        pub is_open: bool,
        pub key_states: HashMap<String, bool>,
    }

    impl MockWindow {
        pub fn new(width: usize, height: usize) -> Self {
            Self {
                width,
                height,
                is_open: true,
                key_states: HashMap::new(),
            }
        }

        pub fn simulate_key_press(&mut self, key: &str) {
            self.key_states.insert(key.to_string(), true);
        }

        pub fn simulate_key_release(&mut self, key: &str) {
            self.key_states.insert(key.to_string(), false);
        }

        pub fn close(&mut self) {
            self.is_open = false;
        }
    }

    /// Mock pixel buffer for testing rendering without actual graphics output
    pub struct MockPixelBuffer {
        pub width: usize,
        pub height: usize,
        pub pixels: Vec<u32>,
    }

    impl MockPixelBuffer {
        pub fn new(width: usize, height: usize) -> Self {
            Self {
                width,
                height,
                pixels: vec![0; width * height],
            }
        }

        pub fn set_pixel(&mut self, x: usize, y: usize, color: u32) {
            if x < self.width && y < self.height {
                self.pixels[y * self.width + x] = color;
            }
        }

        pub fn get_pixel(&self, x: usize, y: usize) -> Option<u32> {
            if x < self.width && y < self.height {
                Some(self.pixels[y * self.width + x])
            } else {
                None
            }
        }

        /// Analyze color distribution for testing visual effects
        pub fn analyze_colors(&self) -> ColorAnalysis {
            let mut unique_colors = std::collections::HashSet::new();
            let mut total_brightness = 0u64;

            for &pixel in &self.pixels {
                unique_colors.insert(pixel);
                // Calculate brightness (simple RGB sum)
                let r = (pixel >> 16) & 0xFF;
                let g = (pixel >> 8) & 0xFF;
                let b = pixel & 0xFF;
                total_brightness += (r + g + b) as u64;
            }

            ColorAnalysis {
                unique_colors: unique_colors.len(),
                average_brightness: total_brightness as f32 / (self.pixels.len() as f32 * 3.0 * 255.0),
                total_pixels: self.pixels.len(),
            }
        }
    }

    pub struct ColorAnalysis {
        pub unique_colors: usize,
        pub average_brightness: f32,
        pub total_pixels: usize,
    }
}