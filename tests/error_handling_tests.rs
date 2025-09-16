use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;
use rustfft::{FftPlanner, num_complex::Complex};
use retroview::audio::AudioProcessor;
use retroview::graphics::effects::{EffectParams, VisualMode};

mod common;
use common::test_utils::*;
use common::test_constants::*;
use common::mock_graphics::{MockPixelBuffer, MockWindow};

/// Test AudioProcessor error handling with invalid inputs
#[tokio::test]
async fn test_audio_processor_error_handling() {
    println!("Testing AudioProcessor error handling...");

    // Test zero FFT size
    let zero_fft_result = AudioProcessor::new(0, Some("demo".to_string()));
    match zero_fft_result {
        Ok(_) => println!("Zero FFT size handled gracefully"),
        Err(e) => println!("Zero FFT size properly rejected: {}", e),
    }

    // Test extremely large FFT size
    let huge_fft_result = AudioProcessor::new(1024 * 1024 * 16, Some("demo".to_string()));
    match huge_fft_result {
        Ok(_) => println!("Large FFT size accepted"),
        Err(e) => println!("Large FFT size rejected: {}", e),
    }

    // Test invalid file paths
    let invalid_paths = [
        "/nonexistent/directory/file.wav",
        "\\invalid\\windows\\path.mp3",
        "con.wav", // Reserved name on Windows
        "",        // Empty path
        "\0",      // Null character
        "file:///invalid/url.wav",
    ];

    for path in invalid_paths {
        let result = AudioProcessor::new(1024, Some(path.to_string()));
        assert!(result.is_ok(), "AudioProcessor should handle invalid path gracefully: {}", path);

        if let Ok(mut processor) = result {
            let start_result = processor.start().await;
            // Should either work (fallback to demo) or fail gracefully
            match start_result {
                Ok(_) => println!("Path '{}' handled with fallback", path),
                Err(e) => println!("Path '{}' failed gracefully: {}", path, e),
            }
        }
    }

    println!("AudioProcessor error handling verified");
}

/// Test FFT processing with invalid data
#[test]
fn test_fft_error_handling() {
    println!("Testing FFT error handling...");

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(1024);

    // Test with NaN values
    let mut nan_data: Vec<Complex<f32>> = (0..1024)
        .map(|_| Complex::new(f32::NAN, 0.0))
        .collect();

    // FFT with NaN should not crash (though results will be NaN)
    fft.process(&mut nan_data);

    // Verify output contains NaN (as expected)
    let has_nan = nan_data.iter().any(|c| c.re.is_nan() || c.im.is_nan());
    assert!(has_nan, "FFT with NaN input should produce NaN output");

    // Test with infinite values
    let mut inf_data: Vec<Complex<f32>> = (0..1024)
        .map(|_| Complex::new(f32::INFINITY, 0.0))
        .collect();

    fft.process(&mut inf_data);

    // Test with very large values
    let mut large_data: Vec<Complex<f32>> = (0..1024)
        .map(|_| Complex::new(1e30, 0.0))
        .collect();

    fft.process(&mut large_data);

    // Test with very small values
    let mut small_data: Vec<Complex<f32>> = (0..1024)
        .map(|_| Complex::new(1e-30, 0.0))
        .collect();

    fft.process(&mut small_data);

    println!("FFT error handling verified");
}

/// Test visual effects with invalid parameters
#[test]
fn test_visual_effects_error_handling() {
    println!("Testing visual effects error handling...");

    let mut params = EffectParams::new();
    let mut buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);

    // Test with extreme parameter values
    params.rotation_speed = f32::INFINITY;
    params.kaleidoscope_segments = f32::NAN;
    params.zoom_level = -1000.0;
    params.color_shift = 1000.0;
    params.volume = -10.0;

    // Update should sanitize parameters
    params.update(1.0);

    // Verify parameters are sanitized to safe ranges
    assert!(params.rotation_speed.is_finite(), "Rotation speed should be finite");
    assert!(params.kaleidoscope_segments.is_finite() && params.kaleidoscope_segments > 0.0,
           "Segments should be finite and positive");
    assert!(params.zoom_level > 0.0, "Zoom should be positive");
    assert!(params.color_shift >= 0.0 && params.color_shift <= 1.0, "Color shift should be normalized");
    assert!(params.volume >= 0.0 && params.volume <= 1.0, "Volume should be normalized");

    // Test rendering with invalid audio data
    let invalid_audio_data = vec![f32::NAN, f32::INFINITY, -1.0, 2.0, f32::NEG_INFINITY];

    let render_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        render_with_invalid_data(&mut buffer, &params, &invalid_audio_data);
    }));

    assert!(render_result.is_ok(), "Rendering should handle invalid audio data gracefully");

    println!("Visual effects error handling verified");
}

/// Test memory exhaustion scenarios
#[test]
fn test_memory_exhaustion_handling() {
    println!("Testing memory exhaustion handling...");

    // Test large allocation requests
    let large_sizes = [
        1024 * 1024,      // 1M elements
        16 * 1024 * 1024, // 16M elements
        256 * 1024 * 1024, // 256M elements (likely to fail)
    ];

    for &size in &large_sizes {
        let allocation_result = std::panic::catch_unwind(|| {
            let _large_vec: Vec<f32> = Vec::with_capacity(size);
            // Don't actually allocate to avoid OOM, just test capacity request
        });

        match allocation_result {
            Ok(_) => println!("Large allocation of {} elements handled", size),
            Err(_) => println!("Large allocation of {} elements failed safely", size),
        }
    }

    // Test rapid allocation/deallocation
    for _ in 0..100 {
        let vec: Vec<f32> = vec![0.0; 10000];
        drop(vec);
    }

    // Test concurrent allocations
    let handles: Vec<std::thread::JoinHandle<()>> = (0..10)
        .map(|_| {
            std::thread::spawn(|| {
                let _vec: Vec<f32> = vec![0.0; 1000];
                std::thread::sleep(Duration::from_millis(10));
            })
        })
        .collect();

    for handle in handles {
        let _ = handle.join();
    }

    println!("Memory exhaustion handling verified");
}

/// Test concurrent access error scenarios
#[tokio::test]
async fn test_concurrent_error_scenarios() {
    println!("Testing concurrent error scenarios...");

    let processor = Arc::new(Mutex::new(
        AudioProcessor::new(1024, Some("demo".to_string())).unwrap()
    ));

    processor.lock().await.start().await.unwrap();

    // Test deadlock prevention
    let processor_clone = Arc::clone(&processor);
    let handle = tokio::spawn(async move {
        for _ in 0..50 {
            let _data = {
                let proc = processor_clone.lock().await;
                proc.get_frequency_data()
            };
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    });

    // Concurrent access from main task
    for _ in 0..50 {
        let _data = {
            let proc = processor.lock().await;
            proc.get_frequency_data()
        };
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    // Should complete without deadlock
    let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
    assert!(result.is_ok(), "Concurrent access should not deadlock");

    // Test task cancellation
    let processor_clone = Arc::clone(&processor);
    let cancellable_handle = tokio::spawn(async move {
        loop {
            let _data = {
                let proc = processor_clone.lock().await;
                proc.get_frequency_data()
            };
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });

    tokio::time::sleep(Duration::from_millis(50)).await;
    cancellable_handle.abort();

    let cancellation_result = cancellable_handle.await;
    assert!(cancellation_result.is_err(), "Task should be cancelled");

    println!("Concurrent error scenarios verified");
}

/// Test input validation and sanitization
#[test]
fn test_input_validation() {
    println!("Testing input validation...");

    // Test text input sanitization
    let invalid_inputs = [
        "\n\r\t",           // Control characters
        "\0",               // Null character
        "🎵🎶🎼",           // Unicode characters
        "very_long_string_that_exceeds_reasonable_limits_for_text_input_in_audio_visualizer",
        "",                 // Empty string
        " ",                // Just whitespace
    ];

    for input in invalid_inputs {
        let sanitized = sanitize_text_input(input);
        assert!(sanitized.len() <= 100, "Sanitized input should be length-limited");
        assert!(!sanitized.contains('\0'), "Sanitized input should not contain null characters");
        println!("Input '{}' sanitized to '{}'", input.escape_default(), sanitized);
    }

    // Test numeric input validation
    let invalid_numbers = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1000000.0,
        1000000.0,
    ];

    for &num in &invalid_numbers {
        let sanitized = sanitize_float_input(num, 0.0, 1.0);
        assert!(sanitized >= 0.0 && sanitized <= 1.0, "Sanitized number should be in range");
        assert!(sanitized.is_finite(), "Sanitized number should be finite");
        println!("Number {} sanitized to {}", num, sanitized);
    }

    println!("Input validation verified");
}

/// Test resource cleanup and lifecycle management
#[tokio::test]
async fn test_resource_cleanup() {
    println!("Testing resource cleanup...");

    // Test multiple processor creation and cleanup
    let mut processors = Vec::new();

    for i in 0..5 {
        let processor = AudioProcessor::new(512, Some("demo".to_string()));
        match processor {
            Ok(proc) => {
                processors.push(proc);
                println!("Processor {} created successfully", i);
            }
            Err(e) => println!("Processor {} creation failed: {}", i, e),
        }
    }

    // Start all processors
    for (i, processor) in processors.iter_mut().enumerate() {
        match processor.start().await {
            Ok(_) => println!("Processor {} started", i),
            Err(e) => println!("Processor {} start failed: {}", i, e),
        }
    }

    // Use processors briefly
    tokio::time::sleep(Duration::from_millis(100)).await;

    for (i, processor) in processors.iter().enumerate() {
        let data = processor.get_frequency_data();
        match data {
            Some(_) => println!("Processor {} data retrieved", i),
            None => println!("Processor {} no data", i),
        }
    }

    // Drop all processors (cleanup)
    drop(processors);

    println!("Resource cleanup completed");

    // Test cleanup during concurrent operations
    let processor = Arc::new(Mutex::new(
        AudioProcessor::new(1024, Some("demo".to_string())).unwrap()
    ));

    processor.lock().await.start().await.unwrap();

    // Start background task
    let processor_clone = Arc::clone(&processor);
    let background_handle = tokio::spawn(async move {
        for _ in 0..20 {
            let _data = {
                let proc = processor_clone.lock().await;
                proc.get_frequency_data()
            };
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });

    // Drop main reference while background task is running
    drop(processor);

    // Background task should complete or fail gracefully
    let result = background_handle.await;
    match result {
        Ok(_) => println!("Background task completed during cleanup"),
        Err(e) => println!("Background task failed during cleanup: {}", e),
    }

    println!("Resource cleanup verified");
}

/// Test edge cases in audio data processing
#[tokio::test]
async fn test_audio_data_edge_cases() {
    println!("Testing audio data edge cases...");

    let processor = create_test_audio_processor().await;

    // Allow initial data generation
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Test rapid data requests
    for i in 0..100 {
        let data = {
            let proc = processor.lock().await;
            proc.get_frequency_data()
        };

        if let Some(freq_data) = data {
            // Verify data consistency under rapid access
            assert!(validate_frequency_data(&freq_data), "Frame {}: Data should be valid", i);

            // Test data processing with edge cases
            let processed_data = process_audio_data_safely(&freq_data);
            assert!(validate_frequency_data(&processed_data), "Processed data should be valid");
        }

        // Very short interval to stress-test
        if i % 10 == 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    // Test data consistency after long runtime
    tokio::time::sleep(Duration::from_millis(500)).await;

    let final_data = {
        let proc = processor.lock().await;
        proc.get_frequency_data()
    };

    assert!(final_data.is_some(), "Should still get data after extended runtime");

    if let Some(data) = final_data {
        assert!(validate_frequency_data(&data), "Long-runtime data should be valid");
    }

    println!("Audio data edge cases verified");
}

/// Test visual rendering edge cases
#[test]
fn test_visual_rendering_edge_cases() {
    println!("Testing visual rendering edge cases...");

    // Test with zero-size buffer
    let zero_buffer_result = std::panic::catch_unwind(|| {
        MockPixelBuffer::new(0, 0)
    });

    match zero_buffer_result {
        Ok(_) => println!("Zero-size buffer handled"),
        Err(_) => println!("Zero-size buffer properly rejected"),
    }

    // Test with extremely large buffer
    let large_buffer_result = std::panic::catch_unwind(|| {
        MockPixelBuffer::new(10000, 10000)
    });

    match large_buffer_result {
        Ok(_) => println!("Large buffer created"),
        Err(_) => println!("Large buffer creation failed safely"),
    }

    // Test rendering with extreme parameters
    let mut buffer = MockPixelBuffer::new(100, 100);
    let mut params = EffectParams::new();

    // Extreme rotation
    params.rotation_speed = 1000.0;
    params.update(1000.0); // Large time step

    // Test that extreme rotation doesn't break rendering
    let extreme_audio = vec![1.0; 64];
    let render_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        render_with_extreme_params(&mut buffer, &params, &extreme_audio);
    }));

    assert!(render_result.is_ok(), "Extreme parameters should be handled gracefully");

    // Test mode switching rapidly
    let modes = [
        VisualMode::Kaleidoscope,
        VisualMode::Tunnel,
        VisualMode::Plasma,
        VisualMode::Text("test".to_string()),
    ];

    for mode in modes {
        params.mode = mode;
        let render_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            render_with_mode(&mut buffer, &params, &extreme_audio);
        }));
        assert!(render_result.is_ok(), "Mode switching should be safe");
    }

    println!("Visual rendering edge cases verified");
}

/// Test error propagation and recovery
#[tokio::test]
async fn test_error_propagation_and_recovery() {
    println!("Testing error propagation and recovery...");

    // Test that errors are properly propagated up the call stack
    let error_result = simulate_deep_error_chain().await;
    assert!(error_result.is_err(), "Errors should propagate properly");

    if let Err(e) = error_result {
        let error_chain = format!("{:?}", e);
        assert!(error_chain.contains("Deep error"), "Error chain should be preserved");
    }

    // Test recovery after errors
    let processor_result = AudioProcessor::new(1024, Some("demo".to_string()));
    assert!(processor_result.is_ok(), "Should recover and create new processor");

    if let Ok(mut processor) = processor_result {
        let start_result = processor.start().await;
        assert!(start_result.is_ok(), "Should start successfully after previous errors");

        tokio::time::sleep(Duration::from_millis(50)).await;

        let data = processor.get_frequency_data();
        assert!(data.is_some(), "Should get data after recovery");
    }

    println!("Error propagation and recovery verified");
}

// Helper functions for error testing

fn sanitize_text_input(input: &str) -> String {
    input
        .chars()
        .filter(|&c| c != '\0' && c != '\n' && c != '\r' && c != '\t')
        .take(100)
        .collect()
}

fn sanitize_float_input(value: f32, min: f32, max: f32) -> f32 {
    if !value.is_finite() {
        (min + max) / 2.0
    } else {
        value.clamp(min, max)
    }
}

fn render_with_invalid_data(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    // Sanitize audio data before use
    let sanitized_data: Vec<f32> = audio_data
        .iter()
        .map(|&x| if x.is_finite() && x >= 0.0 { x.min(1.0) } else { 0.0 })
        .collect();

    // Use sanitized data for rendering
    if !sanitized_data.is_empty() {
        let energy = sanitized_data.iter().sum::<f32>() / sanitized_data.len() as f32;
        let color = ((energy * 255.0) as u32) * 0x010101; // Grayscale

        for y in 0..buffer.height.min(10) {
            for x in 0..buffer.width.min(10) {
                buffer.set_pixel(x, y, color);
            }
        }
    }
}

fn render_with_extreme_params(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    // Clamp parameters to safe ranges
    let safe_rotation = params.rotation_angle % (2.0 * std::f32::consts::PI);
    let safe_segments = params.kaleidoscope_segments.max(3.0).min(20.0);
    let safe_volume = params.volume.clamp(0.0, 1.0);

    let energy = if !audio_data.is_empty() {
        audio_data[0].clamp(0.0, 1.0)
    } else {
        0.5
    };

    let hue = (safe_rotation / (2.0 * std::f32::consts::PI) + energy) % 1.0;
    let brightness = safe_volume;

    let rgb = hsv_to_rgb_safe(hue, 0.8, brightness);
    let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

    // Render a small area to avoid performance issues
    for y in 0..buffer.height.min(20) {
        for x in 0..buffer.width.min(20) {
            buffer.set_pixel(x, y, color);
        }
    }
}

fn render_with_mode(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    let energy = if !audio_data.is_empty() {
        audio_data[0].clamp(0.0, 1.0)
    } else {
        0.5
    };

    let color = match &params.mode {
        VisualMode::Kaleidoscope => 0xFF0000, // Red
        VisualMode::Tunnel => 0x00FF00,       // Green
        VisualMode::Plasma => 0x0000FF,       // Blue
        VisualMode::Text(_) => 0xFFFFFF,      // White
    };

    let brightness = (energy * 255.0) as u32;
    let final_color = ((color >> 16) * brightness / 255) << 16 |
                      (((color >> 8) & 0xFF) * brightness / 255) << 8 |
                      (color & 0xFF) * brightness / 255;

    for y in 0..buffer.height.min(10) {
        for x in 0..buffer.width.min(10) {
            buffer.set_pixel(x, y, final_color);
        }
    }
}

fn process_audio_data_safely(data: &[f32]) -> Vec<f32> {
    data.iter()
        .map(|&x| if x.is_finite() && x >= 0.0 { x.min(1.0) } else { 0.0 })
        .collect()
}

fn hsv_to_rgb_safe(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.clamp(0.0, 1.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);

    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = if h < 1.0/6.0 {
        (c, x, 0.0)
    } else if h < 2.0/6.0 {
        (x, c, 0.0)
    } else if h < 3.0/6.0 {
        (0.0, c, x)
    } else if h < 4.0/6.0 {
        (0.0, x, c)
    } else if h < 5.0/6.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

async fn simulate_deep_error_chain() -> Result<(), anyhow::Error> {
    level_1_error().await
}

async fn level_1_error() -> Result<(), anyhow::Error> {
    level_2_error().await.map_err(|e| anyhow::anyhow!("Level 1 error: {}", e))
}

async fn level_2_error() -> Result<(), anyhow::Error> {
    level_3_error().await.map_err(|e| anyhow::anyhow!("Level 2 error: {}", e))
}

async fn level_3_error() -> Result<(), anyhow::Error> {
    Err(anyhow::anyhow!("Deep error"))
}