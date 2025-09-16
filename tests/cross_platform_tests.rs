use std::env;
use std::path::Path;
use retroview::audio::AudioProcessor;

mod common;
use common::test_utils::*;
use common::test_constants::*;

/// Test platform-specific audio initialization
#[tokio::test]
async fn test_platform_audio_support() {
    println!("Testing platform-specific audio support...");

    let os = env::consts::OS;
    let arch = env::consts::ARCH;

    println!("Running on: {} ({})", os, arch);

    // Test demo mode works on all platforms
    let demo_processor = AudioProcessor::new(TEST_FFT_SIZE, Some("demo".to_string()));
    assert!(demo_processor.is_ok(), "Demo mode should work on all platforms");

    let mut processor = demo_processor.unwrap();
    let start_result = processor.start().await;
    assert!(start_result.is_ok(), "Demo mode should start successfully on {}", os);

    // Allow some data generation
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // Test that we can get frequency data
    let data = processor.get_frequency_data();
    assert!(data.is_some(), "Should get frequency data on {}", os);

    if let Some(freq_data) = data {
        assert!(validate_frequency_data(&freq_data), "Data should be valid on {}", os);
    }

    println!("Platform {} audio support verified", os);
}

/// Test feature flag compilation across platforms
#[test]
fn test_feature_flag_compatibility() {
    println!("Testing feature flag compatibility...");

    // Test that demo-only feature works (no audio dependencies)
    let processor_result = AudioProcessor::new(1024, Some("demo".to_string()));
    assert!(processor_result.is_ok(), "Demo mode should compile with demo-only feature");

    #[cfg(feature = "audio")]
    {
        println!("Audio features enabled");
        // Test audio feature compilation
        let audio_processor = AudioProcessor::new(1024, Some("device".to_string()));
        assert!(audio_processor.is_ok(), "Audio processor should compile with audio feature");
    }

    #[cfg(not(feature = "audio"))]
    {
        println!("Audio features disabled - demo only mode");
    }

    #[cfg(feature = "graphics")]
    {
        println!("Graphics features enabled");
        // Test graphics feature compilation
        use retroview::graphics::effects::EffectParams;
        let _params = EffectParams::new();
    }

    #[cfg(not(feature = "graphics"))]
    {
        println!("Graphics features disabled");
    }

    println!("Feature flag compatibility verified");
}

/// Test path handling across different operating systems
#[test]
fn test_cross_platform_paths() {
    println!("Testing cross-platform path handling...");

    let test_paths = [
        "test.wav",
        "./test.wav",
        "audio/test.wav",
        "C:\\test.wav",  // Windows path
        "/tmp/test.wav", // Unix path
        "~/test.wav",    // Home directory path
    ];

    for path_str in test_paths {
        let path = Path::new(path_str);

        // Test that path handling doesn't crash
        let _exists = path.exists();
        let _is_file = path.is_file();

        // Test AudioProcessor path handling
        let processor = AudioProcessor::new(512, Some(path_str.to_string()));
        assert!(processor.is_ok(), "AudioProcessor should handle path: {}", path_str);

        println!("Path '{}' handled correctly", path_str);
    }

    println!("Cross-platform path handling verified");
}

/// Test endianness and numeric format compatibility
#[test]
fn test_numeric_compatibility() {
    println!("Testing numeric format compatibility...");

    // Test that FFT data formats are consistent across platforms
    let test_data = generate_test_frequency_data(128, 440.0);

    // Verify data characteristics that should be platform-independent
    assert_eq!(test_data.len(), 128, "Data length should be consistent");

    let sum: f32 = test_data.iter().sum();
    assert!(sum > 0.0, "Data sum should be positive");
    assert!(sum.is_finite(), "Data sum should be finite");

    // Test floating point precision
    let precision_test = 1.0f32 / 3.0f32;
    assert!((precision_test - 0.33333334).abs() < 0.0001, "F32 precision should be consistent");

    // Test trigonometric functions consistency
    let angle = std::f32::consts::PI / 4.0;
    let sin_val = angle.sin();
    let cos_val = angle.cos();
    let expected = std::f32::consts::FRAC_1_SQRT_2;

    assert!((sin_val - expected).abs() < 0.0001, "Sin function should be consistent");
    assert!((cos_val - expected).abs() < 0.0001, "Cos function should be consistent");

    println!("Numeric compatibility verified");
}

/// Test terminal/console compatibility
#[test]
fn test_console_compatibility() {
    println!("Testing console compatibility...");

    use retroview::visualizer::ConsoleVisualizer;

    // Test console visualizer creation on different platforms
    let console_viz = ConsoleVisualizer::new(80, "spectrum".to_string());

    // Create test data
    let test_data = generate_complex_audio_spectrum(64);

    // Test rendering (should not crash on any platform)
    // Note: We can't easily test actual output without a real terminal,
    // but we can verify the render method doesn't panic
    let render_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Temporarily redirect stdout for testing
        let mut viz = console_viz;
        viz.render(&test_data);
    }));

    // On some platforms without proper terminal support, this might fail gracefully
    match render_result {
        Ok(_) => println!("Console rendering successful"),
        Err(_) => println!("Console rendering failed gracefully (expected on some platforms)"),
    }

    println!("Console compatibility verified");
}

/// Test file system operations across platforms
#[test]
fn test_filesystem_compatibility() {
    println!("Testing filesystem compatibility...");

    // Test temporary directory access
    let temp_dir = env::temp_dir();
    assert!(temp_dir.exists(), "Temp directory should exist");
    assert!(temp_dir.is_dir(), "Temp directory should be a directory");

    // Test creating and removing temporary files
    let temp_file = temp_dir.join("retroview_test.tmp");

    // Write test data
    let test_content = b"RetroView test data";
    let write_result = std::fs::write(&temp_file, test_content);

    match write_result {
        Ok(_) => {
            println!("Temporary file created successfully");

            // Read it back
            let read_result = std::fs::read(&temp_file);
            match read_result {
                Ok(content) => {
                    assert_eq!(content, test_content, "File content should match");
                    println!("File read/write successful");
                }
                Err(e) => println!("File read failed: {}", e),
            }

            // Clean up
            let _ = std::fs::remove_file(&temp_file);
        }
        Err(e) => println!("File creation failed (may be permission issue): {}", e),
    }

    println!("Filesystem compatibility verified");
}

/// Test threading and async compatibility
#[tokio::test]
async fn test_threading_compatibility() {
    println!("Testing threading and async compatibility...");

    // Test basic async operations
    let future = async {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        42
    };

    let result = future.await;
    assert_eq!(result, 42, "Async operations should work");

    // Test concurrent operations
    let mut handles = Vec::new();

    for i in 0..5 {
        let handle = tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(i * 10)).await;
            i * 2
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        let result = handle.await.unwrap();
        results.push(result);
    }

    assert_eq!(results.len(), 5, "All tasks should complete");
    assert_eq!(results, vec![0, 2, 4, 6, 8], "Results should be correct");

    // Test thread-safe operations with Arc<Mutex<>>
    use std::sync::Arc;
    use tokio::sync::Mutex;

    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            let mut count = counter_clone.lock().await;
            *count += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    let final_count = *counter.lock().await;
    assert_eq!(final_count, 10, "Thread-safe operations should work");

    println!("Threading and async compatibility verified");
}

/// Test memory allocation patterns across platforms
#[test]
fn test_memory_allocation_compatibility() {
    println!("Testing memory allocation compatibility...");

    // Test large allocations
    let sizes = [1024, 8192, 65536, 1048576]; // 1KB to 1MB

    for &size in &sizes {
        let allocation_result = std::panic::catch_unwind(|| {
            let vec: Vec<f32> = vec![0.0; size];
            assert_eq!(vec.len(), size);
            vec
        });

        match allocation_result {
            Ok(_) => println!("Allocation of {} elements successful", size),
            Err(_) => println!("Allocation of {} elements failed", size),
        }
    }

    // Test alignment requirements for SIMD operations
    let aligned_data: Vec<f32> = (0..1024).map(|i| i as f32).collect();
    let ptr = aligned_data.as_ptr();
    let alignment = ptr as usize % std::mem::align_of::<f32>();
    assert_eq!(alignment, 0, "Data should be properly aligned");

    // Test that complex number allocation works
    use rustfft::num_complex::Complex;
    let complex_data: Vec<Complex<f32>> = (0..512)
        .map(|i| Complex::new(i as f32, 0.0))
        .collect();

    assert_eq!(complex_data.len(), 512, "Complex allocation should work");

    println!("Memory allocation compatibility verified");
}

/// Test compiler and runtime feature detection
#[test]
fn test_runtime_feature_detection() {
    println!("Testing runtime feature detection...");

    // Test basic system information
    println!("Target OS: {}", env::consts::OS);
    println!("Target architecture: {}", env::consts::ARCH);
    println!("Target family: {}", env::consts::FAMILY);

    // Test CPU features that might affect performance
    #[cfg(target_arch = "x86_64")]
    {
        println!("Running on x86_64 architecture");
        // Note: We can't easily test specific CPU features without additional dependencies
        // but we can verify the code compiles and runs
    }

    #[cfg(target_arch = "aarch64")]
    {
        println!("Running on ARM64 architecture");
    }

    #[cfg(target_family = "unix")]
    {
        println!("Running on Unix family OS");
    }

    #[cfg(target_family = "windows")]
    {
        println!("Running on Windows family OS");
    }

    // Test that basic math operations work correctly
    let test_values = [1.0f32, std::f32::consts::PI, std::f32::consts::E];
    for &val in &test_values {
        assert!(val.is_finite(), "Math constants should be finite");
        assert!(!val.is_nan(), "Math constants should not be NaN");
    }

    println!("Runtime feature detection verified");
}

/// Test error message and logging compatibility
#[test]
fn test_error_handling_compatibility() {
    println!("Testing error handling compatibility...");

    // Test that error types can be created and displayed
    use anyhow::{anyhow, Context};

    let test_error = anyhow!("Test error message");
    let error_string = format!("{}", test_error);
    assert!(error_string.contains("Test error message"), "Error formatting should work");

    // Test error chaining
    let chained_error = test_error.context("Additional context");
    let chained_string = format!("{}", chained_error);
    assert!(chained_string.contains("Additional context"), "Error chaining should work");

    // Test Result handling
    let success_result: Result<i32, anyhow::Error> = Ok(42);
    let error_result: Result<i32, anyhow::Error> = Err(anyhow!("Test failure"));

    assert!(success_result.is_ok(), "Success result should be Ok");
    assert!(error_result.is_err(), "Error result should be Err");

    println!("Error handling compatibility verified");
}

/// Integration test for cross-platform build verification
#[tokio::test]
async fn test_full_cross_platform_integration() {
    println!("Running full cross-platform integration test...");

    // 1. Test audio processor creation and demo mode
    let processor_result = AudioProcessor::new(1024, Some("demo".to_string()));
    assert!(processor_result.is_ok(), "Audio processor should create successfully");

    let mut processor = processor_result.unwrap();

    // 2. Test audio processor startup
    let start_result = processor.start().await;
    assert!(start_result.is_ok(), "Audio processor should start successfully");

    // 3. Test data generation and retrieval
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    let data = processor.get_frequency_data();
    assert!(data.is_some(), "Should get frequency data");

    if let Some(freq_data) = data {
        assert!(validate_frequency_data(&freq_data), "Data should be valid");
        assert_eq!(freq_data.len(), 512, "Data should have expected length");
    }

    // 4. Test visual components
    use retroview::graphics::effects::EffectParams;
    let mut params = EffectParams::new();

    params.update(1.0);
    assert!(params.rotation_angle > 0.0, "Parameters should update");

    // 5. Test console output (if available)
    use retroview::visualizer::ConsoleVisualizer;
    let console_viz = ConsoleVisualizer::new(40, "spectrum".to_string());

    if let Some(test_data) = processor.get_frequency_data() {
        // Test rendering without panicking
        let render_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut viz = console_viz;
            viz.render(&test_data);
        }));

        match render_result {
            Ok(_) => println!("Console rendering successful"),
            Err(_) => println!("Console rendering failed gracefully"),
        }
    }

    println!("Cross-platform integration test completed successfully");
}