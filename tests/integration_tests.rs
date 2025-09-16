use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::{Duration, Instant};
use retroview::audio::AudioProcessor;
use retroview::graphics::effects::{EffectParams, VisualMode};
use retroview::visualizer::ConsoleVisualizer;

mod common;
use common::test_utils::*;
use common::test_constants::*;
use common::mock_graphics::{MockPixelBuffer, MockWindow};

/// Integration test for audio-visual synchronization pipeline
#[tokio::test]
async fn test_audio_visual_synchronization() {
    println!("Testing audio-visual synchronization pipeline...");

    // Create audio processor in demo mode
    let audio_processor = create_test_audio_processor().await;

    // Allow demo data generation
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create visual components
    let mut effect_params = EffectParams::new();
    let mut console_visualizer = ConsoleVisualizer::new(TEST_CONSOLE_WIDTH, "spectrum".to_string());

    // Test synchronization over multiple frames
    let frame_count = 30;
    let mut frame_times = Vec::new();
    let mut audio_data_received = 0;

    for frame in 0..frame_count {
        let frame_start = Instant::now();

        // Get audio data (simulating real-time audio processing)
        let frequency_data = {
            let processor = audio_processor.lock().await;
            processor.get_frequency_data()
        };

        if let Some(data) = frequency_data {
            audio_data_received += 1;

            // Verify data validity
            assert!(validate_frequency_data(&data),
                   "Frame {}: Audio data should be valid", frame);

            // Test visual parameter updates based on audio
            let bass_energy: f32 = data[0..8].iter().sum::<f32>() / 8.0;
            let mid_energy: f32 = data[16..32].iter().sum::<f32>() / 16.0;
            let high_energy: f32 = data[32..48].iter().sum::<f32>() / 16.0;

            // Update visual effects based on audio analysis
            effect_params.volume = bass_energy;
            effect_params.pulse_frequency = 1.0 + mid_energy * 2.0;
            effect_params.color_shift = high_energy;

            // Update effect animation
            let time = frame as f32 * (1.0 / TARGET_FPS as f32);
            effect_params.update(time);

            // Render console visualization
            console_visualizer.render(&data);

            // Verify audio-reactive parameters are in expected ranges
            assert!(effect_params.volume >= 0.0 && effect_params.volume <= 1.0,
                   "Volume should be normalized");
            assert!(effect_params.pulse_frequency >= 1.0 && effect_params.pulse_frequency <= 3.0,
                   "Pulse frequency should be in reasonable range");
            assert!(effect_params.color_shift >= 0.0 && effect_params.color_shift <= 1.0,
                   "Color shift should be normalized");
        }

        let frame_time = frame_start.elapsed();
        frame_times.push(frame_time);

        // Maintain target framerate
        let target_frame_time = Duration::from_millis(FRAME_TIME_MS);
        if frame_time < target_frame_time {
            tokio::time::sleep(target_frame_time - frame_time).await;
        }
    }

    // Analyze synchronization performance
    let avg_frame_time = frame_times.iter().sum::<Duration>() / frame_times.len() as u32;
    let max_frame_time = frame_times.iter().max().unwrap();
    let min_frame_time = frame_times.iter().min().unwrap();

    println!("Synchronization analysis:");
    println!("  Frames processed: {}", frame_count);
    println!("  Audio data received: {}", audio_data_received);
    println!("  Average frame time: {:?}", avg_frame_time);
    println!("  Min frame time: {:?}", min_frame_time);
    println!("  Max frame time: {:?}", max_frame_time);

    // Verify synchronization quality
    assert!(audio_data_received >= frame_count * 3 / 4,
           "Should receive audio data for most frames");
    assert!(avg_frame_time < Duration::from_millis(FRAME_TIME_MS),
           "Average frame time should meet 60 FPS target");
    assert!(max_frame_time < Duration::from_millis(FRAME_TIME_MS * 2),
           "No frame should take more than 2x target time");
}

/// Test full application lifecycle integration
#[tokio::test]
async fn test_application_lifecycle() {
    println!("Testing application lifecycle integration...");

    // 1. Initialize audio processor
    let audio_processor = create_test_audio_processor().await;

    // 2. Initialize graphics components
    let mut effect_params = EffectParams::new();
    let mut mock_window = MockWindow::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
    let mut pixel_buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);

    // 3. Simulate application startup
    tokio::time::sleep(Duration::from_millis(50)).await;

    // 4. Test mode switching
    let modes = [
        VisualMode::Kaleidoscope,
        VisualMode::Tunnel,
        VisualMode::Plasma,
        VisualMode::Text("TEST".to_string()),
    ];

    for mode in modes {
        effect_params.mode = mode.clone();

        // Simulate running for several frames in each mode
        for frame in 0..10 {
            let time = frame as f32 * 0.016; // 60 FPS

            // Get audio data
            let frequency_data = {
                let processor = audio_processor.lock().await;
                processor.get_frequency_data()
            };

            if let Some(data) = frequency_data {
                // Update effects
                effect_params.update(time);

                // Render based on mode
                match &effect_params.mode {
                    VisualMode::Kaleidoscope => {
                        render_kaleidoscope(&mut pixel_buffer, &effect_params, &data);
                    }
                    VisualMode::Tunnel => {
                        render_tunnel(&mut pixel_buffer, &effect_params, &data);
                    }
                    VisualMode::Plasma => {
                        render_plasma(&mut pixel_buffer, &effect_params, &data);
                    }
                    VisualMode::Text(text) => {
                        render_text(&mut pixel_buffer, &effect_params, &data, text);
                    }
                }

                // Verify rendering results
                let color_analysis = pixel_buffer.analyze_colors();
                assert!(color_analysis.unique_colors > 0,
                       "Rendering should produce visual output");
                assert!(color_analysis.average_brightness > 0.0,
                       "Should have some brightness");
            }

            tokio::time::sleep(Duration::from_millis(16)).await;
        }

        println!("Mode '{}' lifecycle completed successfully", mode.name());
    }

    // 5. Test graceful shutdown
    mock_window.close();
    println!("Application lifecycle test completed");
}

/// Test cross-component state management
#[tokio::test]
async fn test_state_management_integration() {
    println!("Testing cross-component state management...");

    let audio_processor = create_test_audio_processor().await;
    let mut effect_params = EffectParams::new();

    // Test state persistence across parameter changes
    let initial_speed = effect_params.rotation_speed;
    let initial_segments = effect_params.kaleidoscope_segments;

    // Simulate user interactions
    effect_params.increase_speed();
    effect_params.increase_speed();
    assert!(effect_params.rotation_speed > initial_speed,
           "Speed should increase with user input");

    effect_params.decrease_segments();
    assert!(effect_params.kaleidoscope_segments < initial_segments,
           "Segments should decrease with user input");

    // Test state consistency during mode switching
    let custom_speed = effect_params.rotation_speed;
    let custom_segments = effect_params.kaleidoscope_segments;

    effect_params.mode = VisualMode::Tunnel;
    effect_params.mode = VisualMode::Kaleidoscope;

    assert_eq!(effect_params.rotation_speed, custom_speed,
              "Speed should persist across mode changes");
    assert_eq!(effect_params.kaleidoscope_segments, custom_segments,
              "Segments should persist across mode changes");

    // Test audio-reactive state updates
    let test_data = generate_complex_audio_spectrum(TEST_FFT_SIZE / 2);

    // Simulate audio reactivity
    let bass_energy: f32 = test_data[0..8].iter().sum::<f32>() / 8.0;
    let previous_volume = effect_params.volume;

    effect_params.volume = bass_energy;
    assert_ne!(effect_params.volume, previous_volume,
              "Audio should affect visual parameters");

    println!("State management integration test completed");
}

/// Test error handling and recovery across components
#[tokio::test]
async fn test_error_handling_integration() {
    println!("Testing error handling and recovery integration...");

    // Test audio processor error handling
    let result = AudioProcessor::new(0, Some("invalid_source".to_string()));
    match result {
        Ok(mut processor) => {
            // If created successfully, test that it can handle startup
            let start_result = processor.start().await;
            match start_result {
                Ok(_) => println!("Processor handled invalid source gracefully"),
                Err(e) => println!("Processor correctly failed with: {}", e),
            }
        }
        Err(e) => println!("Processor creation correctly failed with: {}", e),
    }

    // Test visual effects with invalid data
    let mut effect_params = EffectParams::new();
    let invalid_data = vec![f32::NAN, f32::INFINITY, -1.0, 2.0]; // Invalid audio data

    // Should not crash when given invalid data
    let recovered_data = sanitize_audio_data(&invalid_data);
    assert!(validate_frequency_data(&recovered_data),
           "Should recover from invalid audio data");

    // Test rendering with extreme parameters
    effect_params.rotation_speed = 1000.0; // Extreme speed
    effect_params.kaleidoscope_segments = 0.1; // Invalid segment count

    // Update should clamp values to reasonable ranges
    effect_params.update(1.0);

    // Verify parameters are in reasonable ranges
    assert!(effect_params.rotation_speed <= 5.0,
           "Speed should be clamped to maximum");
    assert!(effect_params.kaleidoscope_segments >= 3.0,
           "Segments should be clamped to minimum");

    println!("Error handling integration test completed");
}

/// Test memory usage and resource management across components
#[tokio::test]
async fn test_resource_management_integration() {
    println!("Testing resource management integration...");

    let initial_memory = get_memory_usage();

    // Create multiple audio processors and visual components
    let mut processors = Vec::new();
    let mut buffers = Vec::new();

    for i in 0..5 {
        // Create audio processor
        let processor = create_test_audio_processor().await;
        processors.push(processor);

        // Create pixel buffer
        let buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
        buffers.push(buffer);

        // Allow some processing
        tokio::time::sleep(Duration::from_millis(20)).await;

        println!("Created component set {}", i + 1);
    }

    let peak_memory = get_memory_usage();

    // Process data with all components
    for _ in 0..10 {
        for (i, processor) in processors.iter().enumerate() {
            let data = {
                let proc = processor.lock().await;
                proc.get_frequency_data()
            };

            if let Some(freq_data) = data {
                // Use the data for rendering (simulated)
                let _ = freq_data.len();
            }
        }

        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // Clean up resources
    drop(processors);
    drop(buffers);

    // Allow cleanup
    tokio::time::sleep(Duration::from_millis(100)).await;

    let final_memory = get_memory_usage();

    println!("Memory usage - Initial: {}, Peak: {}, Final: {}",
             initial_memory, peak_memory, final_memory);

    // Memory should not grow unbounded
    assert!(final_memory <= peak_memory,
           "Memory should not continue growing after cleanup");

    println!("Resource management integration test completed");
}

/// Test concurrent access patterns across components
#[tokio::test]
async fn test_concurrent_access_integration() {
    println!("Testing concurrent access integration...");

    let audio_processor = Arc::new(Mutex::new(
        AudioProcessor::new(TEST_FFT_SIZE, Some("demo".to_string())).unwrap()
    ));

    // Start audio processing
    audio_processor.lock().await.start().await.unwrap();

    // Allow initial data generation
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Spawn multiple tasks that access audio data concurrently
    let mut handles = Vec::new();

    // Audio data readers
    for i in 0..3 {
        let processor_clone = Arc::clone(&audio_processor);
        let handle = tokio::spawn(async move {
            for frame in 0..20 {
                let data = {
                    let proc = processor_clone.lock().await;
                    proc.get_frequency_data()
                };

                if let Some(freq_data) = data {
                    assert!(validate_frequency_data(&freq_data),
                           "Reader {}, frame {}: Data should be valid", i, frame);
                }

                tokio::time::sleep(Duration::from_millis(16)).await;
            }
            format!("Reader {} completed", i)
        });
        handles.push(handle);
    }

    // Visual effect processors
    for i in 0..2 {
        let processor_clone = Arc::clone(&audio_processor);
        let handle = tokio::spawn(async move {
            let mut effect_params = EffectParams::new();
            let mut buffer = MockPixelBuffer::new(400, 300);

            for frame in 0..15 {
                let data = {
                    let proc = processor_clone.lock().await;
                    proc.get_frequency_data()
                };

                if let Some(freq_data) = data {
                    // Update effects based on audio
                    let energy: f32 = freq_data.iter().sum::<f32>() / freq_data.len() as f32;
                    effect_params.volume = energy;

                    // Render effects
                    render_kaleidoscope(&mut buffer, &effect_params, &freq_data);

                    let analysis = buffer.analyze_colors();
                    assert!(analysis.unique_colors > 0,
                           "Processor {}, frame {}: Should render colors", i, frame);
                }

                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            format!("Processor {} completed", i)
        });
        handles.push(handle);
    }

    // Wait for all tasks to complete
    for handle in handles {
        let result = handle.await.unwrap();
        println!("{}", result);
    }

    println!("Concurrent access integration test completed");
}

// Helper functions for integration testing

fn sanitize_audio_data(data: &[f32]) -> Vec<f32> {
    data.iter()
        .map(|&x| {
            if x.is_finite() && x >= 0.0 && x <= 1.0 {
                x
            } else {
                0.0
            }
        })
        .collect()
}

fn render_kaleidoscope(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    let center_x = buffer.width as f32 / 2.0;
    let center_y = buffer.height as f32 / 2.0;
    let audio_influence = if !audio_data.is_empty() { audio_data[0] } else { 0.5 };

    for y in 0..buffer.height {
        for x in 0..buffer.width {
            let dx = x as f32 - center_x;
            let dy = y as f32 - center_y;
            let angle = dy.atan2(dx);
            let radius = (dx * dx + dy * dy).sqrt();

            let hue = (angle / (2.0 * std::f32::consts::PI) + params.color_shift + audio_influence) % 1.0;
            let brightness = (1.0 - radius / 200.0).max(0.0) * params.volume;

            let rgb = hsv_to_rgb(hue, 0.8, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);
        }
    }
}

fn render_tunnel(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    let center_x = buffer.width as f32 / 2.0;
    let center_y = buffer.height as f32 / 2.0;
    let audio_influence = if !audio_data.is_empty() { audio_data[audio_data.len() / 2] } else { 0.5 };

    for y in 0..buffer.height {
        for x in 0..buffer.width {
            let dx = x as f32 - center_x;
            let dy = y as f32 - center_y;
            let distance = (dx * dx + dy * dy).sqrt();

            let tunnel_depth = 64.0 / distance.max(1.0);
            let hue = (tunnel_depth + params.color_shift + audio_influence) % 1.0;
            let brightness = (tunnel_depth.sin() * 0.5 + 0.5) * params.volume;

            let rgb = hsv_to_rgb(hue, 0.9, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);
        }
    }
}

fn render_plasma(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    let audio_influence = if !audio_data.is_empty() {
        audio_data.iter().sum::<f32>() / audio_data.len() as f32
    } else {
        0.5
    };

    for y in 0..buffer.height {
        for x in 0..buffer.width {
            let fx = x as f32 / buffer.width as f32;
            let fy = y as f32 / buffer.height as f32;

            let plasma = ((fx * 16.0).sin() + (fy * 16.0).sin() + audio_influence * 8.0) / 2.0;
            let hue = (plasma + 1.0) / 2.0 + params.color_shift;
            let brightness = ((plasma + 1.0) / 2.0) * params.volume;

            let rgb = hsv_to_rgb(hue % 1.0, 0.8, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);
        }
    }
}

fn render_text(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32], text: &str) {
    // Simplified text rendering for testing
    let audio_intensity = if !audio_data.is_empty() {
        audio_data.iter().sum::<f32>() / audio_data.len() as f32
    } else {
        0.5
    };

    let hue = params.color_shift + audio_intensity;
    let brightness = params.volume;

    let rgb = hsv_to_rgb(hue % 1.0, 0.9, brightness);
    let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

    // Fill a region with text color (simplified)
    let text_region_size = text.len().min(10) * 20;
    for y in 0..(text_region_size).min(buffer.height) {
        for x in 0..(text_region_size).min(buffer.width) {
            buffer.set_pixel(x, y, color);
        }
    }
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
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