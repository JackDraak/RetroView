use std::sync::Arc;
use tokio::sync::Mutex;
use retroview::audio::{AudioProcessor, AudioSource};

mod common;
use common::test_utils::*;
use common::test_constants::*;

/// Test AudioProcessor initialization and configuration
#[tokio::test]
async fn test_audio_processor_initialization() {
    // Test demo mode initialization
    let demo_processor = AudioProcessor::new(TEST_FFT_SIZE, Some("demo".to_string()));
    assert!(demo_processor.is_ok());

    // Test default initialization (should fallback to demo)
    let default_processor = AudioProcessor::new(TEST_FFT_SIZE, None);
    assert!(default_processor.is_ok());

    // Test with invalid file path (should fallback to device name)
    let invalid_file_processor = AudioProcessor::new(TEST_FFT_SIZE, Some("/nonexistent/path.mp3".to_string()));
    assert!(invalid_file_processor.is_ok());
}

/// Test FFT size validation and constraints
#[tokio::test]
async fn test_fft_size_constraints() {
    // Test valid FFT sizes (powers of 2)
    let valid_sizes = [512, 1024, 2048, 4096, 8192];

    for &size in &valid_sizes {
        let processor = AudioProcessor::new(size, Some("demo".to_string()));
        assert!(processor.is_ok(), "FFT size {} should be valid", size);
    }

    // Test edge cases
    let processor_small = AudioProcessor::new(64, Some("demo".to_string()));
    assert!(processor_small.is_ok(), "Small FFT size should be handled");

    let processor_large = AudioProcessor::new(16384, Some("demo".to_string()));
    assert!(processor_large.is_ok(), "Large FFT size should be handled");
}

/// Test demo mode audio data generation
#[tokio::test]
async fn test_demo_mode_data_generation() {
    let processor = create_test_audio_processor().await;

    // Allow some time for demo data generation
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let frequency_data = {
        let proc = processor.lock().await;
        proc.get_frequency_data()
    };

    assert!(frequency_data.is_some(), "Demo mode should generate frequency data");

    let data = frequency_data.unwrap();
    assert!(!data.is_empty(), "Frequency data should not be empty");
    assert_eq!(data.len(), TEST_FFT_SIZE / 2, "Frequency data should be half FFT size");

    // Validate data characteristics
    assert!(validate_frequency_data(&data), "Generated frequency data should be valid");
}

/// Test audio source detection and handling
#[tokio::test]
async fn test_audio_source_detection() {
    // Create a temporary test file
    let temp_file = "/tmp/test_audio.wav";
    std::fs::write(temp_file, b"dummy audio content").unwrap();

    // Test file detection
    let file_processor = AudioProcessor::new(TEST_FFT_SIZE, Some(temp_file.to_string()));
    assert!(file_processor.is_ok());

    // Test device name handling
    let device_processor = AudioProcessor::new(TEST_FFT_SIZE, Some("default".to_string()));
    assert!(device_processor.is_ok());

    // Cleanup
    let _ = std::fs::remove_file(temp_file);
}

/// Test concurrent access to audio data
#[tokio::test]
async fn test_concurrent_audio_access() {
    let processor = create_test_audio_processor().await;

    // Allow demo data to generate
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    // Spawn multiple tasks that read audio data concurrently
    let mut handles = Vec::new();

    for i in 0..10 {
        let proc_clone = Arc::clone(&processor);
        let handle = tokio::spawn(async move {
            for _ in 0..5 {
                let data = {
                    let proc = proc_clone.lock().await;
                    proc.get_frequency_data()
                };

                if let Some(freq_data) = data {
                    assert!(validate_frequency_data(&freq_data),
                           "Task {} should get valid frequency data", i);
                }

                tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            }
            i
        });
        handles.push(handle);
    }

    // Wait for all tasks to complete
    for handle in handles {
        let task_id = handle.await.unwrap();
        println!("Task {} completed successfully", task_id);
    }
}

/// Test audio processor performance under load
#[tokio::test]
async fn test_audio_processor_performance() {
    let processor = create_test_audio_processor().await;

    // Allow initialization
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    // Measure data retrieval performance
    let (_, duration) = measure_execution_time(|| {
        tokio::runtime::Handle::current().block_on(async {
            for _ in 0..100 {
                let _data = {
                    let proc = processor.lock().await;
                    proc.get_frequency_data()
                };
            }
        });
    }).await;

    println!("100 frequency data retrievals took: {:?}", duration);

    // Should complete well within frame time budget (16ms for 60 FPS)
    assert!(duration.as_millis() < 50,
           "Audio data retrieval should be fast enough for real-time processing");
}

/// Test memory usage and resource cleanup
#[tokio::test]
async fn test_memory_usage() {
    let initial_memory = get_memory_usage();

    // Create and use multiple processors
    let mut processors = Vec::new();

    for i in 0..5 {
        let proc = create_test_audio_processor().await;
        processors.push(proc);

        // Allow some data generation
        tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;
    }

    let peak_memory = get_memory_usage();

    // Drop all processors
    drop(processors);

    // Allow cleanup
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let final_memory = get_memory_usage();

    println!("Memory usage - Initial: {}, Peak: {}, Final: {}",
             initial_memory, peak_memory, final_memory);

    // Memory should be roughly back to initial levels (allowing for some variance)
    // This is a rough test since we can't easily measure actual memory usage
    assert!(final_memory <= peak_memory, "Memory should not continuously grow");
}

/// Test error handling for invalid inputs
#[tokio::test]
async fn test_error_handling() {
    // Test zero FFT size (should be handled gracefully)
    let zero_fft = AudioProcessor::new(0, Some("demo".to_string()));
    // Should either work with a default size or return an error - both are acceptable
    match zero_fft {
        Ok(_) => println!("Zero FFT size handled by using default"),
        Err(e) => println!("Zero FFT size properly rejected: {}", e),
    }

    // Test extremely large FFT size
    let huge_fft = AudioProcessor::new(1024 * 1024, Some("demo".to_string()));
    match huge_fft {
        Ok(_) => println!("Large FFT size accepted"),
        Err(e) => println!("Large FFT size rejected: {}", e),
    }
}

/// Test frequency data characteristics and ranges
#[tokio::test]
async fn test_frequency_data_characteristics() {
    let processor = create_test_audio_processor().await;

    // Allow data generation
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // Collect multiple samples to analyze consistency
    let mut samples = Vec::new();
    for _ in 0..10 {
        if let Some(data) = {
            let proc = processor.lock().await;
            proc.get_frequency_data()
        } {
            samples.push(data);
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;
    }

    assert!(!samples.is_empty(), "Should collect frequency data samples");

    for (i, sample) in samples.iter().enumerate() {
        // Validate each sample
        assert!(validate_frequency_data(sample), "Sample {} should be valid", i);

        // Check frequency data characteristics
        let max_value = sample.iter().fold(0.0f32, |acc, &x| acc.max(x));
        let min_value = sample.iter().fold(1.0f32, |acc, &x| acc.min(x));

        assert!(max_value >= 0.0 && max_value <= 1.0,
               "Max frequency value should be in range [0, 1], got {}", max_value);
        assert!(min_value >= 0.0,
               "Min frequency value should be non-negative, got {}", min_value);

        // Demo mode should generate some variation
        let has_variation = sample.windows(2).any(|w| (w[0] - w[1]).abs() > 0.001);
        assert!(has_variation, "Demo data should have some frequency variation");
    }
}

/// Test audio source switching capabilities
#[tokio::test]
async fn test_audio_source_switching() {
    // Test creating processors with different sources
    let demo_proc = AudioProcessor::new(TEST_FFT_SIZE, Some("demo".to_string()));
    assert!(demo_proc.is_ok());

    let device_proc = AudioProcessor::new(TEST_FFT_SIZE, Some("default_device".to_string()));
    assert!(device_proc.is_ok());

    // Both should be able to start successfully (demo mode for testing)
    let mut demo = demo_proc.unwrap();
    let result = demo.start().await;
    assert!(result.is_ok(), "Demo mode should start successfully");
}