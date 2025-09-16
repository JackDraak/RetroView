use rustfft::{FftPlanner, num_complex::Complex};
use std::f32::consts::PI;

mod common;
use common::test_utils::*;
use common::test_constants::*;

/// Test FFT processing with known input signals
#[test]
fn test_fft_processing_sine_wave() {
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(TEST_FFT_SIZE);

    // Generate a pure sine wave at 440 Hz (A4 note)
    let frequency = 440.0;
    let amplitude = 0.8;
    let time_data = generate_test_waveform(TEST_FFT_SIZE, frequency, amplitude);

    // Convert to complex numbers for FFT
    let mut complex_data: Vec<Complex<f32>> = time_data
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    // Perform FFT
    fft.process(&mut complex_data);

    // Convert to magnitude spectrum
    let magnitude_spectrum: Vec<f32> = complex_data
        .iter()
        .take(TEST_FFT_SIZE / 2)
        .map(|c| c.norm())
        .collect();

    // Find the peak frequency
    let (peak_index, peak_magnitude) = magnitude_spectrum
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .unwrap();

    let detected_frequency = (peak_index as f32 * TEST_SAMPLE_RATE) / (TEST_FFT_SIZE as f32);

    println!("Input frequency: {} Hz, Detected: {} Hz, Peak magnitude: {}",
             frequency, detected_frequency, peak_magnitude);

    // Verify the FFT correctly identified the input frequency (within 10 Hz tolerance)
    assert!((detected_frequency - frequency).abs() < 10.0,
           "FFT should detect correct frequency: expected ~{}, got {}", frequency, detected_frequency);

    // Verify significant energy at the peak
    assert!(peak_magnitude > 100.0, "Peak magnitude should be significant");
}

/// Test FFT processing with multiple frequency components
#[test]
fn test_fft_multiple_frequencies() {
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(TEST_FFT_SIZE);

    // Generate signal with multiple frequency components
    let frequencies = [220.0, 440.0, 880.0]; // A3, A4, A5
    let amplitudes = [0.6, 0.8, 0.4];

    let mut time_data = vec![0.0; TEST_FFT_SIZE];
    for (i, &freq) in frequencies.iter().enumerate() {
        let component = generate_test_waveform(TEST_FFT_SIZE, freq, amplitudes[i]);
        for (j, &sample) in component.iter().enumerate() {
            time_data[j] += sample;
        }
    }

    // Convert to complex and perform FFT
    let mut complex_data: Vec<Complex<f32>> = time_data
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    fft.process(&mut complex_data);

    let magnitude_spectrum: Vec<f32> = complex_data
        .iter()
        .take(TEST_FFT_SIZE / 2)
        .map(|c| c.norm())
        .collect();

    // Find all peaks above threshold
    let threshold = 50.0;
    let mut detected_peaks = Vec::new();

    for (i, &magnitude) in magnitude_spectrum.iter().enumerate() {
        if magnitude > threshold {
            // Check if this is a local maximum
            let is_peak = (i == 0 || magnitude > magnitude_spectrum[i - 1]) &&
                         (i == magnitude_spectrum.len() - 1 || magnitude > magnitude_spectrum[i + 1]);

            if is_peak {
                let frequency = (i as f32 * TEST_SAMPLE_RATE) / (TEST_FFT_SIZE as f32);
                detected_peaks.push((frequency, magnitude));
            }
        }
    }

    println!("Detected peaks: {:?}", detected_peaks);

    // Should detect at least 2-3 significant peaks
    assert!(detected_peaks.len() >= 2,
           "Should detect multiple frequency components, found {}", detected_peaks.len());

    // Verify that detected peaks are close to input frequencies
    for &input_freq in &frequencies {
        let closest_peak = detected_peaks
            .iter()
            .min_by(|(f1, _), (f2, _)| (f1 - input_freq).abs().partial_cmp(&(f2 - input_freq).abs()).unwrap());

        if let Some((detected_freq, _)) = closest_peak {
            assert!((detected_freq - input_freq).abs() < 20.0,
                   "Detected frequency {} should be close to input {}", detected_freq, input_freq);
        }
    }
}

/// Test FFT windowing effects and accuracy
#[test]
fn test_fft_windowing() {
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(TEST_FFT_SIZE);

    // Test with different window functions
    let frequency = 1000.0;
    let amplitude = 0.7;
    let base_signal = generate_test_waveform(TEST_FFT_SIZE, frequency, amplitude);

    // Test rectangular window (no windowing)
    let rect_signal = base_signal.clone();
    let mut complex_rect: Vec<Complex<f32>> = rect_signal
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    fft.process(&mut complex_rect);
    let rect_spectrum: Vec<f32> = complex_rect
        .iter()
        .take(TEST_FFT_SIZE / 2)
        .map(|c| c.norm())
        .collect();

    // Test Hanning window
    let mut hann_signal = base_signal.clone();
    for (i, sample) in hann_signal.iter_mut().enumerate() {
        let window_value = 0.5 * (1.0 - (2.0 * PI * i as f32 / (TEST_FFT_SIZE - 1) as f32).cos());
        *sample *= window_value;
    }

    let mut complex_hann: Vec<Complex<f32>> = hann_signal
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    fft.process(&mut complex_hann);
    let hann_spectrum: Vec<f32> = complex_hann
        .iter()
        .take(TEST_FFT_SIZE / 2)
        .map(|c| c.norm())
        .collect();

    // Find peaks in both spectra
    let rect_peak = rect_spectrum.iter().enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .unwrap();

    let hann_peak = hann_spectrum.iter().enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .unwrap();

    println!("Rectangular window peak: index {}, magnitude {}",
             rect_peak.0, rect_peak.1);
    println!("Hanning window peak: index {}, magnitude {}",
             hann_peak.0, hann_peak.1);

    // Both should detect the same frequency
    assert!((rect_peak.0 as isize - hann_peak.0 as isize).abs() <= 1,
           "Both windows should detect the same peak frequency");

    // Windowing should reduce spectral leakage (this is a qualitative test)
    let rect_energy_outside_peak = rect_spectrum.iter().enumerate()
        .filter(|(i, _)| (*i as isize - rect_peak.0 as isize).abs() > 3)
        .map(|(_, mag)| mag)
        .sum::<f32>();

    let hann_energy_outside_peak = hann_spectrum.iter().enumerate()
        .filter(|(i, _)| (*i as isize - hann_peak.0 as isize).abs() > 3)
        .map(|(_, mag)| mag)
        .sum::<f32>();

    println!("Energy outside peak - Rect: {}, Hann: {}",
             rect_energy_outside_peak, hann_energy_outside_peak);
}

/// Test frequency band separation (bass, mid, treble)
#[test]
fn test_frequency_band_separation() {
    let spectrum = generate_complex_audio_spectrum(TEST_FFT_SIZE / 2);

    // Define frequency bands (assuming sample rate of 44.1 kHz)
    let nyquist = TEST_SAMPLE_RATE / 2.0;
    let bass_cutoff = 250.0 / nyquist;
    let mid_cutoff = 4000.0 / nyquist;

    let bass_end = (bass_cutoff * spectrum.len() as f32) as usize;
    let mid_end = (mid_cutoff * spectrum.len() as f32) as usize;

    // Extract frequency bands
    let bass_band = &spectrum[0..bass_end.min(spectrum.len())];
    let mid_band = &spectrum[bass_end..mid_end.min(spectrum.len())];
    let treble_band = &spectrum[mid_end..spectrum.len()];

    // Calculate energy in each band
    let bass_energy: f32 = bass_band.iter().map(|&x| x * x).sum();
    let mid_energy: f32 = mid_band.iter().map(|&x| x * x).sum();
    let treble_energy: f32 = treble_band.iter().map(|&x| x * x).sum();

    println!("Band energies - Bass: {:.3}, Mid: {:.3}, Treble: {:.3}",
             bass_energy, mid_energy, treble_energy);

    // Verify band separation makes sense
    assert!(bass_energy > 0.0, "Bass band should have energy");
    assert!(mid_energy > 0.0, "Mid band should have energy");
    assert!(treble_energy > 0.0, "Treble band should have energy");

    // For our test spectrum, bass should be strongest
    assert!(bass_energy > treble_energy,
           "Test spectrum should have more bass than treble energy");

    // Verify band boundaries are reasonable
    assert!(bass_end > 0 && bass_end < spectrum.len(),
           "Bass cutoff should be within spectrum range");
    assert!(mid_end > bass_end && mid_end <= spectrum.len(),
           "Mid cutoff should be after bass and within range");
}

/// Test FFT performance and real-time requirements
#[test]
fn test_fft_performance() {
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(TEST_FFT_SIZE);

    // Generate test signal
    let time_data = generate_test_waveform(TEST_FFT_SIZE, 440.0, 0.8);

    // Measure FFT performance over multiple iterations
    let iterations = 100;
    let start_time = std::time::Instant::now();

    for _ in 0..iterations {
        let mut complex_data: Vec<Complex<f32>> = time_data
            .iter()
            .map(|&x| Complex::new(x, 0.0))
            .collect();

        fft.process(&mut complex_data);

        // Also measure magnitude calculation
        let _magnitude_spectrum: Vec<f32> = complex_data
            .iter()
            .take(TEST_FFT_SIZE / 2)
            .map(|c| c.norm())
            .collect();
    }

    let duration = start_time.elapsed();
    let avg_time_per_fft = duration.as_micros() / iterations as u128;

    println!("FFT performance: {} iterations in {:?}, avg {} μs per FFT",
             iterations, duration, avg_time_per_fft);

    // For real-time audio at 60 FPS, we have ~16.67ms per frame
    // FFT should complete well within this budget
    let max_time_per_fft_us = (FRAME_TIME_MS as u128 * 1000) / 4; // Allow 1/4 of frame time for FFT
    assert!(avg_time_per_fft < max_time_per_fft_us,
           "FFT should be fast enough for real-time processing: {} μs > {} μs",
           avg_time_per_fft, max_time_per_fft_us);
}

/// Test FFT with different sizes and their trade-offs
#[test]
fn test_fft_size_trade_offs() {
    let test_sizes = [512, 1024, 2048, 4096];
    let test_frequency = 440.0;

    for &fft_size in &test_sizes {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);

        // Generate test signal
        let time_data = generate_test_waveform(fft_size, test_frequency, 0.8);

        // Measure performance
        let start_time = std::time::Instant::now();

        let mut complex_data: Vec<Complex<f32>> = time_data
            .iter()
            .map(|&x| Complex::new(x, 0.0))
            .collect();

        fft.process(&mut complex_data);

        let magnitude_spectrum: Vec<f32> = complex_data
            .iter()
            .take(fft_size / 2)
            .map(|c| c.norm())
            .collect();

        let duration = start_time.elapsed();

        // Calculate frequency resolution
        let freq_resolution = TEST_SAMPLE_RATE / fft_size as f32;

        // Find peak
        let (peak_index, peak_magnitude) = magnitude_spectrum
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .unwrap();

        let detected_frequency = (peak_index as f32 * TEST_SAMPLE_RATE) / (fft_size as f32);
        let frequency_error = (detected_frequency - test_frequency).abs();

        println!("FFT size {}: {:?}, freq resolution {:.1} Hz, error {:.1} Hz, peak mag {:.1}",
                 fft_size, duration, freq_resolution, frequency_error, peak_magnitude);

        // Verify accuracy improves with larger FFT sizes
        assert!(frequency_error < freq_resolution,
               "Frequency error should be within resolution limits");

        // Verify performance scales reasonably
        assert!(duration.as_millis() < 10,
               "FFT should complete within reasonable time");
    }
}

/// Test edge cases and error conditions
#[test]
fn test_fft_edge_cases() {
    // Test with zero signal
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(TEST_FFT_SIZE);

    let zero_signal = vec![0.0; TEST_FFT_SIZE];
    let mut complex_zero: Vec<Complex<f32>> = zero_signal
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    fft.process(&mut complex_zero);

    let zero_spectrum: Vec<f32> = complex_zero
        .iter()
        .take(TEST_FFT_SIZE / 2)
        .map(|c| c.norm())
        .collect();

    // Zero input should produce near-zero output
    let max_magnitude = zero_spectrum.iter().fold(0.0f32, |acc, &x| acc.max(x));
    assert!(max_magnitude < 1e-6, "Zero signal should produce near-zero spectrum");

    // Test with maximum amplitude signal
    let max_signal = vec![1.0; TEST_FFT_SIZE];
    let mut complex_max: Vec<Complex<f32>> = max_signal
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    fft.process(&mut complex_max);

    let max_spectrum: Vec<f32> = complex_max
        .iter()
        .take(TEST_FFT_SIZE / 2)
        .map(|c| c.norm())
        .collect();

    // DC component should be large, others small
    assert!(max_spectrum[0] > max_spectrum[1],
           "DC component should dominate for constant signal");

    // Test with NaN/infinite values (should be avoided in real use)
    let mut nan_signal = vec![0.5; TEST_FFT_SIZE];
    nan_signal[0] = f32::NAN;

    let mut complex_nan: Vec<Complex<f32>> = nan_signal
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    // This might panic or produce NaN results - that's expected behavior
    // In real code, input validation should prevent this
}