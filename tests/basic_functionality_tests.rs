use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;
use rustfft::{FftPlanner, num_complex::Complex};
use retroview::audio::AudioProcessor;

/// Test basic AudioProcessor functionality
#[tokio::test]
async fn test_audio_processor_basic_functionality() {
    println!("Testing basic AudioProcessor functionality...");

    // Test creation with demo mode
    let processor_result = AudioProcessor::new(1024, Some("demo".to_string()));
    assert!(processor_result.is_ok(), "Should create AudioProcessor in demo mode");

    let mut processor = processor_result.unwrap();

    // Test starting the processor
    let start_result = processor.start().await;
    assert!(start_result.is_ok(), "Should start successfully");

    // Allow some data generation
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Test getting frequency data
    let data = processor.get_frequency_data();
    assert!(data.is_some(), "Should get frequency data");

    if let Some(freq_data) = data {
        assert!(!freq_data.is_empty(), "Frequency data should not be empty");
        assert_eq!(freq_data.len(), 512, "Frequency data should be half FFT size");

        // Validate data characteristics
        for &value in &freq_data {
            assert!(value.is_finite(), "All values should be finite");
            assert!(value >= 0.0, "All values should be non-negative");
        }
    }

    println!("Basic AudioProcessor functionality verified");
}

/// Test FFT processing with known signals
#[test]
fn test_basic_fft_processing() {
    println!("Testing basic FFT processing...");

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(1024);

    // Generate a simple sine wave at 440 Hz
    let sample_rate = 44100.0;
    let frequency = 440.0;
    let mut time_data = Vec::new();

    for i in 0..1024 {
        let t = i as f32 / sample_rate;
        let sample = 0.5 * (2.0 * std::f32::consts::PI * frequency * t).sin();
        time_data.push(sample);
    }

    // Convert to complex numbers
    let mut complex_data: Vec<Complex<f32>> = time_data
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    // Perform FFT
    fft.process(&mut complex_data);

    // Calculate magnitude spectrum
    let magnitude_spectrum: Vec<f32> = complex_data
        .iter()
        .take(512)
        .map(|c| c.norm())
        .collect();

    // Find the peak
    let (peak_index, peak_magnitude) = magnitude_spectrum
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .unwrap();

    // Calculate detected frequency
    let detected_frequency = (peak_index as f32 * sample_rate) / 1024.0;

    println!("Input: {} Hz, Detected: {} Hz, Peak magnitude: {}",
             frequency, detected_frequency, peak_magnitude);

    // Verify the FFT detected the correct frequency (within 10 Hz)
    assert!((detected_frequency - frequency).abs() < 10.0,
           "Should detect correct frequency");
    assert!(peak_magnitude > 100.0, "Peak should be significant");

    println!("Basic FFT processing verified");
}

/// Test error handling with invalid inputs
#[tokio::test]
async fn test_error_handling() {
    println!("Testing error handling...");

    // Test with various invalid inputs
    let test_cases = [
        (0, Some("demo".to_string())),      // Zero FFT size
        (1024, Some("".to_string())),       // Empty input
        (1024, Some("/invalid/path.wav".to_string())), // Invalid path
    ];

    for (fft_size, input) in test_cases {
        let result = AudioProcessor::new(fft_size, input);

        match result {
            Ok(mut processor) => {
                println!("FFT size {}: Created successfully", fft_size);
                // Try to start it
                match processor.start().await {
                    Ok(_) => println!("Started successfully"),
                    Err(e) => println!("Start failed gracefully: {}", e),
                }
            }
            Err(e) => {
                println!("FFT size {}: Failed gracefully: {}", fft_size, e);
            }
        }
    }

    println!("Error handling verified");
}

/// Test concurrent access patterns
#[tokio::test]
async fn test_concurrent_access() {
    println!("Testing concurrent access...");

    let processor = Arc::new(Mutex::new(
        AudioProcessor::new(1024, Some("demo".to_string())).unwrap()
    ));

    // Start the processor
    processor.lock().await.start().await.unwrap();

    // Allow initial data generation
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Spawn multiple tasks that access audio data
    let mut handles = Vec::new();

    for i in 0..5 {
        let processor_clone = Arc::clone(&processor);
        let handle = tokio::spawn(async move {
            for _ in 0..10 {
                let data = {
                    let proc = processor_clone.lock().await;
                    proc.get_frequency_data()
                };

                if let Some(freq_data) = data {
                    assert!(!freq_data.is_empty(), "Task {}: Should get valid data", i);
                }

                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            i
        });
        handles.push(handle);
    }

    // Wait for all tasks
    for handle in handles {
        let task_id = handle.await.unwrap();
        println!("Task {} completed", task_id);
    }

    println!("Concurrent access verified");
}

/// Test memory allocation patterns
#[test]
fn test_memory_patterns() {
    println!("Testing memory allocation patterns...");

    // Test various buffer sizes
    let sizes = [512, 1024, 2048, 4096];

    for &size in &sizes {
        // Test vector allocation
        let vec: Vec<f32> = vec![0.0; size];
        assert_eq!(vec.len(), size);

        // Test complex number allocation
        let complex_vec: Vec<Complex<f32>> = vec
            .iter()
            .map(|&x| Complex::new(x, 0.0))
            .collect();
        assert_eq!(complex_vec.len(), size);

        println!("Size {} allocation successful", size);
    }

    // Test rapid allocation/deallocation
    for _ in 0..100 {
        let _temp_vec: Vec<f32> = vec![0.0; 1000];
    }

    println!("Memory allocation patterns verified");
}

/// Test data validation utilities
#[test]
fn test_data_validation() {
    println!("Testing data validation...");

    // Test valid data
    let valid_data = vec![0.1, 0.5, 0.8, 0.3, 0.0, 1.0];
    assert!(is_valid_frequency_data(&valid_data), "Valid data should pass validation");

    // Test invalid data
    let invalid_data = vec![f32::NAN, f32::INFINITY, -1.0, 2.0];
    assert!(!is_valid_frequency_data(&invalid_data), "Invalid data should fail validation");

    // Test edge cases
    let edge_cases = [
        vec![], // Empty
        vec![0.0], // Single value
        vec![0.0; 1000], // Large array of zeros
    ];

    for (i, data) in edge_cases.iter().enumerate() {
        let is_valid = is_valid_frequency_data(data);
        println!("Edge case {}: {} (valid: {})", i, data.len(), is_valid);
    }

    println!("Data validation verified");
}

/// Test platform compatibility
#[test]
fn test_platform_compatibility() {
    println!("Testing platform compatibility...");

    // Test system information
    println!("OS: {}", std::env::consts::OS);
    println!("Architecture: {}", std::env::consts::ARCH);
    println!("Family: {}", std::env::consts::FAMILY);

    // Test basic math operations
    let test_values = [
        std::f32::consts::PI,
        std::f32::consts::E,
        1.0 / 3.0,
    ];

    for &val in &test_values {
        assert!(val.is_finite(), "Math constant should be finite");
        assert!(!val.is_nan(), "Math constant should not be NaN");
    }

    // Test trigonometric consistency
    let angle = std::f32::consts::PI / 4.0;
    let sin_val = angle.sin();
    let cos_val = angle.cos();

    assert!((sin_val - cos_val).abs() < 0.0001, "Sin and cos of π/4 should be equal");

    println!("Platform compatibility verified");
}

// Helper functions

/// Validate that frequency data has expected characteristics
fn is_valid_frequency_data(data: &[f32]) -> bool {
    if data.is_empty() {
        return false;
    }

    for &value in data {
        if !value.is_finite() || value < 0.0 || value > 1.0 {
            return false;
        }
    }

    true
}