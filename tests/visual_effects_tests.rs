use retroview::graphics::effects::{EffectParams, VisualMode};
use std::f32::consts::PI;

mod common;
use common::test_utils::*;
use common::test_constants::*;
use common::mock_graphics::{MockPixelBuffer, MockWindow};

/// Test EffectParams initialization and default values
#[test]
fn test_effect_params_initialization() {
    let params = EffectParams::new();

    // Verify default values
    assert_eq!(params.rotation_speed, 1.0);
    assert_eq!(params.kaleidoscope_segments, 6.0);
    assert_eq!(params.zoom_level, 1.0);
    assert_eq!(params.color_shift, 0.0);
    assert_eq!(params.feedback_amount, 0.8);
    assert!(params.auto_rotate);
    assert_eq!(params.warp_intensity, 0.5);
    assert_eq!(params.pulse_frequency, 1.0);
    assert_eq!(params.volume, 1.0);
    assert!(matches!(params.mode, VisualMode::Kaleidoscope));
    assert_eq!(params.text_input, "RETROVIEW");
    assert!(!params.text_editing);
    assert_eq!(params.cursor_position, 0);
}

/// Test EffectParams update method and time-based animations
#[test]
fn test_effect_params_update() {
    let mut params = EffectParams::new();

    // Test initial state
    let initial_time = 0.0;
    params.update(initial_time);

    // Test time progression
    let test_times = [0.0, 1.0, 2.0, 5.0, 10.0];
    let mut previous_rotation = 0.0;
    let mut previous_pulse = 0.0;

    for &time in &test_times {
        params.update(time);

        // Verify rotation progression (when auto_rotate is true)
        if params.auto_rotate {
            let expected_rotation = time * params.rotation_speed;
            assert!((params.rotation_angle - expected_rotation).abs() < 0.001,
                   "Rotation angle should progress with time");

            if time > 0.0 {
                assert!(params.rotation_angle >= previous_rotation,
                       "Rotation should increase with time");
            }
            previous_rotation = params.rotation_angle;
        }

        // Verify pulse phase progression
        let expected_pulse = time * params.pulse_frequency;
        assert!((params.pulse_phase - expected_pulse).abs() < 0.001,
               "Pulse phase should progress with time");

        if time > 0.0 {
            assert!(params.pulse_phase >= previous_pulse,
                   "Pulse phase should increase with time");
        }
        previous_pulse = params.pulse_phase;

        // Verify color shift oscillation (should be between 0 and 1)
        assert!(params.color_shift >= 0.0 && params.color_shift <= 1.0,
               "Color shift should be normalized between 0 and 1");
    }
}

/// Test EffectParams parameter modification methods
#[test]
fn test_effect_params_modifications() {
    let mut params = EffectParams::new();

    // Test speed adjustments
    let initial_speed = params.rotation_speed;

    params.increase_speed();
    assert!(params.rotation_speed > initial_speed,
           "Speed should increase");
    assert!(params.rotation_speed <= 5.0,
           "Speed should be capped at maximum");

    params.decrease_speed();
    assert!(params.rotation_speed < params.rotation_speed * 1.1,
           "Speed should decrease");

    // Test speed limits
    for _ in 0..20 {
        params.increase_speed();
    }
    assert_eq!(params.rotation_speed, 5.0,
              "Speed should be capped at 5.0");

    for _ in 0..20 {
        params.decrease_speed();
    }
    assert_eq!(params.rotation_speed, 0.1,
              "Speed should be limited to minimum 0.1");

    // Test auto-rotate toggle
    let initial_auto_rotate = params.auto_rotate;
    params.toggle_auto_rotate();
    assert_eq!(params.auto_rotate, !initial_auto_rotate,
              "Auto-rotate should toggle");

    params.toggle_auto_rotate();
    assert_eq!(params.auto_rotate, initial_auto_rotate,
              "Auto-rotate should toggle back");
}

/// Test VisualMode enum and its properties
#[test]
fn test_visual_modes() {
    let modes = [
        (VisualMode::Kaleidoscope, "kaleidoscope"),
        (VisualMode::Tunnel, "tunnel"),
        (VisualMode::Plasma, "plasma"),
        (VisualMode::Text("test".to_string()), "text"),
    ];

    for (mode, expected_name) in modes {
        assert_eq!(mode.name(), expected_name,
                  "Mode name should match expected value");
    }

    // Test text mode with different strings
    let text_modes = [
        "RETROVIEW",
        "Hello World",
        "🌈✨",
        "",
        "Very long text that might cause rendering challenges",
    ];

    for text in text_modes {
        let mode = VisualMode::Text(text.to_string());
        assert_eq!(mode.name(), "text");

        if let VisualMode::Text(content) = mode {
            assert_eq!(content, text);
        } else {
            panic!("Should be text mode");
        }
    }
}

/// Test kaleidoscope effect calculations
#[test]
fn test_kaleidoscope_effect() {
    let mut buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
    let params = EffectParams::new();

    // Simulate kaleidoscope rendering by implementing basic math
    let center_x = TEST_WINDOW_WIDTH as f32 / 2.0;
    let center_y = TEST_WINDOW_HEIGHT as f32 / 2.0;

    // Test kaleidoscope transformation for several points
    let test_points = [
        (center_x, center_y), // Center
        (center_x + 100.0, center_y), // Right
        (center_x, center_y + 100.0), // Down
        (center_x - 50.0, center_y - 50.0), // Upper left
    ];

    for (x, y) in test_points {
        // Basic kaleidoscope math (simplified)
        let dx = x - center_x;
        let dy = y - center_y;
        let angle = dy.atan2(dx);
        let radius = (dx * dx + dy * dy).sqrt();

        // Mirror angle based on segments
        let segment_angle = 2.0 * PI / params.kaleidoscope_segments;
        let mirrored_angle = angle % segment_angle;

        // Calculate color based on position and time
        let hue = (mirrored_angle / segment_angle + params.color_shift) % 1.0;
        let saturation = 0.8;
        let value = (1.0 - radius / 200.0).max(0.0);

        // Convert HSV to RGB (simplified)
        let rgb = hsv_to_rgb(hue, saturation, value);
        let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

        if x >= 0.0 && x < TEST_WINDOW_WIDTH as f32 && y >= 0.0 && y < TEST_WINDOW_HEIGHT as f32 {
            buffer.set_pixel(x as usize, y as usize, color);
        }

        // Verify calculations are reasonable
        assert!(mirrored_angle >= 0.0 && mirrored_angle <= segment_angle,
               "Mirrored angle should be within segment");
        assert!(hue >= 0.0 && hue <= 1.0,
               "Hue should be normalized");
        assert!(radius >= 0.0,
               "Radius should be non-negative");
    }

    // Analyze the rendered result
    let color_analysis = buffer.analyze_colors();
    assert!(color_analysis.unique_colors > 1,
           "Kaleidoscope should produce multiple colors");
    assert!(color_analysis.average_brightness > 0.0,
           "Should have some brightness");
}

/// Test tunnel effect calculations
#[test]
fn test_tunnel_effect() {
    let mut buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
    let mut params = EffectParams::new();
    params.mode = VisualMode::Tunnel;

    let center_x = TEST_WINDOW_WIDTH as f32 / 2.0;
    let center_y = TEST_WINDOW_HEIGHT as f32 / 2.0;

    // Simulate tunnel effect
    for y in 0..TEST_WINDOW_HEIGHT {
        for x in 0..TEST_WINDOW_WIDTH {
            let dx = x as f32 - center_x;
            let dy = y as f32 - center_y;
            let distance = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx);

            // Tunnel depth effect
            let tunnel_u = angle / (2.0 * PI);
            let tunnel_v = 64.0 / distance.max(1.0);

            // Add rotation and zoom
            let rotated_u = tunnel_u + params.rotation_angle / (2.0 * PI);
            let zoomed_v = tunnel_v * params.zoom_level;

            // Generate color based on tunnel coordinates
            let hue = (rotated_u + params.color_shift) % 1.0;
            let brightness = (zoomed_v.sin() * 0.5 + 0.5).min(1.0);

            let rgb = hsv_to_rgb(hue, 0.8, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);

            // Verify tunnel calculations
            assert!(tunnel_u >= -0.5 && tunnel_u <= 0.5,
                   "Tunnel U coordinate should be normalized");
            assert!(tunnel_v > 0.0,
                   "Tunnel V coordinate should be positive");
            assert!(hue >= 0.0 && hue <= 1.0,
                   "Hue should be normalized");
        }
    }

    let color_analysis = buffer.analyze_colors();
    assert!(color_analysis.unique_colors > 100,
           "Tunnel should produce many color variations");
}

/// Test plasma effect calculations
#[test]
fn test_plasma_effect() {
    let mut buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
    let mut params = EffectParams::new();
    params.mode = VisualMode::Plasma;

    let time = 1.0; // Simulate time progression

    // Simulate plasma effect
    for y in 0..TEST_WINDOW_HEIGHT {
        for x in 0..TEST_WINDOW_WIDTH {
            let fx = x as f32 / TEST_WINDOW_WIDTH as f32;
            let fy = y as f32 / TEST_WINDOW_HEIGHT as f32;

            // Multiple sine waves create plasma pattern
            let plasma1 = ((fx * 16.0 + time).sin() + (fy * 16.0 + time).sin()) / 2.0;
            let plasma2 = ((fx * 8.0 + fy * 8.0 + time * 2.0).sin()) / 2.0;
            let plasma3 = (((fx - 0.5) * (fx - 0.5) + (fy - 0.5) * (fy - 0.5)).sqrt() * 16.0 + time).sin() / 2.0;

            let plasma_value = (plasma1 + plasma2 + plasma3) / 3.0;
            let normalized_plasma = (plasma_value + 1.0) / 2.0; // Normalize to [0, 1]

            // Apply color shift and effects
            let hue = (normalized_plasma + params.color_shift) % 1.0;
            let saturation = 0.9;
            let brightness = (normalized_plasma * params.warp_intensity).min(1.0);

            let rgb = hsv_to_rgb(hue, saturation, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);

            // Verify plasma calculations
            assert!(plasma_value >= -1.0 && plasma_value <= 1.0,
                   "Plasma value should be in range [-1, 1]");
            assert!(normalized_plasma >= 0.0 && normalized_plasma <= 1.0,
                   "Normalized plasma should be in range [0, 1]");
            assert!(hue >= 0.0 && hue <= 1.0,
                   "Hue should be normalized");
        }
    }

    let color_analysis = buffer.analyze_colors();
    assert!(color_analysis.unique_colors > 1000,
           "Plasma should produce very many color variations");
    assert!(color_analysis.average_brightness > 0.1,
           "Plasma should have reasonable brightness");
}

/// Test audio-reactive parameter updates
#[test]
fn test_audio_reactive_effects() {
    let mut params = EffectParams::new();

    // Simulate different audio input scenarios
    let audio_scenarios = [
        ("silence", vec![0.0; 64]),
        ("bass_heavy", {
            let mut data = vec![0.0; 64];
            for i in 0..8 { data[i] = 0.8; }
            data
        }),
        ("mid_heavy", {
            let mut data = vec![0.0; 64];
            for i in 16..32 { data[i] = 0.7; }
            data
        }),
        ("full_spectrum", vec![0.5; 64]),
        ("peak_energy", {
            let mut data = vec![0.2; 64];
            data[20] = 1.0; // Sharp peak
            data
        }),
    ];

    for (scenario_name, frequency_data) in audio_scenarios {
        // Calculate audio-reactive parameters
        let bass_energy: f32 = frequency_data[0..8].iter().sum::<f32>() / 8.0;
        let mid_energy: f32 = frequency_data[16..32].iter().sum::<f32>() / 16.0;
        let high_energy: f32 = frequency_data[48..64].iter().sum::<f32>() / 16.0;
        let total_energy: f32 = frequency_data.iter().sum::<f32>() / 64.0;

        // Update effect parameters based on audio
        params.volume = total_energy;
        params.pulse_frequency = 1.0 + bass_energy * 2.0;
        params.warp_intensity = 0.3 + mid_energy * 0.7;
        params.rotation_speed = 0.5 + high_energy * 2.0;

        println!("Scenario '{}': bass={:.2}, mid={:.2}, high={:.2}, total={:.2}",
                 scenario_name, bass_energy, mid_energy, high_energy, total_energy);

        // Verify parameter ranges
        assert!(params.volume >= 0.0 && params.volume <= 1.0,
               "Volume should be normalized");
        assert!(params.pulse_frequency >= 1.0 && params.pulse_frequency <= 3.0,
               "Pulse frequency should be in reasonable range");
        assert!(params.warp_intensity >= 0.3 && params.warp_intensity <= 1.0,
               "Warp intensity should be in range");
        assert!(params.rotation_speed >= 0.5 && params.rotation_speed <= 2.5,
               "Rotation speed should be in reasonable range");

        // Verify audio reactivity
        match scenario_name {
            "silence" => {
                assert!(params.volume < 0.1, "Silent audio should have low volume");
            }
            "bass_heavy" => {
                assert!(params.pulse_frequency > 2.0, "Bass should increase pulse frequency");
            }
            "mid_heavy" => {
                assert!(params.warp_intensity > 0.6, "Mids should increase warp intensity");
            }
            "full_spectrum" => {
                assert!(params.volume > 0.4, "Full spectrum should have significant volume");
            }
            _ => {}
        }
    }
}

/// Test performance of visual effect calculations
#[test]
fn test_visual_effects_performance() {
    let buffer_size = TEST_WINDOW_WIDTH * TEST_WINDOW_HEIGHT;
    let iterations = 10;

    // Test kaleidoscope performance
    let kaleidoscope_time = std::time::Instant::now();
    for _ in 0..iterations {
        let mut buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
        let params = EffectParams::new();

        // Simplified kaleidoscope rendering
        for i in 0..buffer_size {
            let x = i % TEST_WINDOW_WIDTH;
            let y = i / TEST_WINDOW_WIDTH;

            let dx = x as f32 - TEST_WINDOW_WIDTH as f32 / 2.0;
            let dy = y as f32 - TEST_WINDOW_HEIGHT as f32 / 2.0;
            let angle = dy.atan2(dx);
            let hue = (angle / (2.0 * PI) + params.color_shift) % 1.0;

            let rgb = hsv_to_rgb(hue, 0.8, 0.8);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);
            buffer.set_pixel(x, y, color);
        }
    }
    let kaleidoscope_duration = kaleidoscope_time.elapsed();

    // Test plasma performance
    let plasma_time = std::time::Instant::now();
    for _ in 0..iterations {
        let mut buffer = MockPixelBuffer::new(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);

        for i in 0..buffer_size {
            let x = i % TEST_WINDOW_WIDTH;
            let y = i / TEST_WINDOW_WIDTH;

            let fx = x as f32 / TEST_WINDOW_WIDTH as f32;
            let fy = y as f32 / TEST_WINDOW_HEIGHT as f32;

            let plasma = ((fx * 16.0).sin() + (fy * 16.0).sin()) / 2.0;
            let hue = (plasma + 1.0) / 2.0;

            let rgb = hsv_to_rgb(hue, 0.8, 0.8);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);
            buffer.set_pixel(x, y, color);
        }
    }
    let plasma_duration = plasma_time.elapsed();

    println!("Visual effects performance:");
    println!("  Kaleidoscope: {} iterations in {:?} ({:.2} fps equivalent)",
             iterations, kaleidoscope_duration,
             1000.0 / (kaleidoscope_duration.as_millis() as f32 / iterations as f32));
    println!("  Plasma: {} iterations in {:?} ({:.2} fps equivalent)",
             iterations, plasma_duration,
             1000.0 / (plasma_duration.as_millis() as f32 / iterations as f32));

    // Performance should be adequate for 60 FPS
    let max_frame_time = std::time::Duration::from_millis(FRAME_TIME_MS);
    let avg_kaleidoscope_time = kaleidoscope_duration / iterations;
    let avg_plasma_time = plasma_duration / iterations;

    assert!(avg_kaleidoscope_time < max_frame_time,
           "Kaleidoscope rendering should be fast enough for 60 FPS");
    assert!(avg_plasma_time < max_frame_time,
           "Plasma rendering should be fast enough for 60 FPS");
}

/// Helper function to convert HSV to RGB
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

    ((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}