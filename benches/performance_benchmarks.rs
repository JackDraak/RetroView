use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use rustfft::{FftPlanner, num_complex::Complex};
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;

// Import the modules we're testing
use retroview::audio::AudioProcessor;
use retroview::graphics::effects::EffectParams;

mod common;
use common::test_utils::*;
use common::test_constants::*;
use common::mock_graphics::MockPixelBuffer;

/// Benchmark FFT processing performance across different sizes
fn benchmark_fft_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("fft_processing");

    let fft_sizes = [512, 1024, 2048, 4096, 8192];

    for &size in &fft_sizes {
        group.throughput(Throughput::Elements(size as u64));

        group.bench_with_input(
            BenchmarkId::new("forward_fft", size),
            &size,
            |b, &size| {
                let mut planner = FftPlanner::new();
                let fft = planner.plan_fft_forward(size);

                // Generate test signal
                let time_data = generate_test_waveform(size, 440.0, 0.8);
                let mut complex_data: Vec<Complex<f32>> = time_data
                    .iter()
                    .map(|&x| Complex::new(x, 0.0))
                    .collect();

                b.iter(|| {
                    fft.process(black_box(&mut complex_data));
                    // Also benchmark magnitude calculation
                    let _magnitude: Vec<f32> = complex_data
                        .iter()
                        .take(size / 2)
                        .map(|c| c.norm())
                        .collect();
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("fft_with_windowing", size),
            &size,
            |b, &size| {
                let mut planner = FftPlanner::new();
                let fft = planner.plan_fft_forward(size);

                let base_signal = generate_test_waveform(size, 440.0, 0.8);

                b.iter(|| {
                    // Apply Hanning window
                    let mut windowed_signal = base_signal.clone();
                    for (i, sample) in windowed_signal.iter_mut().enumerate() {
                        let window_value = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (size - 1) as f32).cos());
                        *sample *= window_value;
                    }

                    // Convert to complex and process
                    let mut complex_data: Vec<Complex<f32>> = windowed_signal
                        .iter()
                        .map(|&x| Complex::new(x, 0.0))
                        .collect();

                    fft.process(black_box(&mut complex_data));

                    // Calculate magnitude spectrum
                    let _magnitude: Vec<f32> = complex_data
                        .iter()
                        .take(size / 2)
                        .map(|c| c.norm())
                        .collect();
                });
            },
        );
    }

    group.finish();
}

/// Benchmark audio processing pipeline
fn benchmark_audio_processing(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    c.bench_function("audio_processor_creation", |b| {
        b.iter(|| {
            let _processor = AudioProcessor::new(
                black_box(TEST_FFT_SIZE),
                black_box(Some("demo".to_string()))
            );
        });
    });

    c.bench_function("demo_data_generation", |b| {
        b.to_async(&rt).iter(|| async {
            let processor = create_test_audio_processor().await;

            // Allow data generation
            tokio::time::sleep(Duration::from_millis(1)).await;

            let _data = {
                let proc = processor.lock().await;
                proc.get_frequency_data()
            };
        });
    });

    c.bench_function("concurrent_audio_access", |b| {
        b.to_async(&rt).iter(|| async {
            let processor = create_test_audio_processor().await;

            // Allow data generation
            tokio::time::sleep(Duration::from_millis(1)).await;

            // Simulate multiple consumers
            let mut handles = Vec::new();
            for _ in 0..5 {
                let proc_clone = Arc::clone(&processor);
                let handle = tokio::spawn(async move {
                    let _data = {
                        let proc = proc_clone.lock().await;
                        proc.get_frequency_data()
                    };
                });
                handles.push(handle);
            }

            for handle in handles {
                let _ = handle.await;
            }
        });
    });
}

/// Benchmark visual effects rendering
fn benchmark_visual_effects(c: &mut Criterion) {
    let mut group = c.benchmark_group("visual_effects");

    let buffer_sizes = [
        (400, 300),   // Small
        (800, 600),   // Medium
        (1920, 1080), // Large
    ];

    for &(width, height) in &buffer_sizes {
        let pixel_count = width * height;
        group.throughput(Throughput::Elements(pixel_count as u64));

        group.bench_with_input(
            BenchmarkId::new("kaleidoscope_render", format!("{}x{}", width, height)),
            &(width, height),
            |b, &(w, h)| {
                let mut buffer = MockPixelBuffer::new(w, h);
                let params = EffectParams::new();
                let audio_data = generate_complex_audio_spectrum(TEST_FFT_SIZE / 2);

                b.iter(|| {
                    render_kaleidoscope_bench(black_box(&mut buffer), black_box(&params), black_box(&audio_data));
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("tunnel_render", format!("{}x{}", width, height)),
            &(width, height),
            |b, &(w, h)| {
                let mut buffer = MockPixelBuffer::new(w, h);
                let params = EffectParams::new();
                let audio_data = generate_complex_audio_spectrum(TEST_FFT_SIZE / 2);

                b.iter(|| {
                    render_tunnel_bench(black_box(&mut buffer), black_box(&params), black_box(&audio_data));
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("plasma_render", format!("{}x{}", width, height)),
            &(width, height),
            |b, &(w, h)| {
                let mut buffer = MockPixelBuffer::new(w, h);
                let params = EffectParams::new();
                let audio_data = generate_complex_audio_spectrum(TEST_FFT_SIZE / 2);

                b.iter(|| {
                    render_plasma_bench(black_box(&mut buffer), black_box(&params), black_box(&audio_data));
                });
            },
        );
    }

    group.finish();
}

/// Benchmark frame rate performance simulation
fn benchmark_frame_rate_simulation(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    c.bench_function("60fps_simulation", |b| {
        b.to_async(&rt).iter(|| async {
            let processor = create_test_audio_processor().await;
            let mut effect_params = EffectParams::new();
            let mut buffer = MockPixelBuffer::new(800, 600);

            // Allow initial data generation
            tokio::time::sleep(Duration::from_millis(1)).await;

            // Simulate one frame of processing at 60 FPS
            let frame_start = std::time::Instant::now();

            // 1. Get audio data
            let frequency_data = {
                let proc = processor.lock().await;
                proc.get_frequency_data()
            };

            if let Some(data) = frequency_data {
                // 2. Update effect parameters
                let bass_energy: f32 = data[0..8].iter().sum::<f32>() / 8.0;
                effect_params.volume = bass_energy;
                effect_params.update(0.016); // 60 FPS time step

                // 3. Render frame
                render_kaleidoscope_bench(&mut buffer, &effect_params, &data);
            }

            let _frame_time = frame_start.elapsed();
        });
    });

    c.bench_function("frame_rate_stress_test", |b| {
        b.to_async(&rt).iter(|| async {
            let processor = create_test_audio_processor().await;
            let mut buffers: Vec<MockPixelBuffer> = (0..4)
                .map(|_| MockPixelBuffer::new(400, 300))
                .collect();

            // Allow initial data generation
            tokio::time::sleep(Duration::from_millis(1)).await;

            // Simulate rendering to multiple buffers simultaneously
            let frequency_data = {
                let proc = processor.lock().await;
                proc.get_frequency_data()
            };

            if let Some(data) = frequency_data {
                let params = EffectParams::new();

                for buffer in &mut buffers {
                    render_kaleidoscope_bench(buffer, &params, &data);
                }
            }
        });
    });
}

/// Benchmark memory allocation patterns
fn benchmark_memory_patterns(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_patterns");

    group.bench_function("buffer_allocation", |b| {
        b.iter(|| {
            let width = black_box(800);
            let height = black_box(600);
            let _buffer = MockPixelBuffer::new(width, height);
        });
    });

    group.bench_function("fft_data_allocation", |b| {
        b.iter(|| {
            let size = black_box(TEST_FFT_SIZE);
            let time_data = generate_test_waveform(size, 440.0, 0.8);
            let _complex_data: Vec<Complex<f32>> = time_data
                .iter()
                .map(|&x| Complex::new(x, 0.0))
                .collect();
        });
    });

    group.bench_function("effect_params_copy", |b| {
        let params = EffectParams::new();
        b.iter(|| {
            let _copied_params = black_box(params.clone());
        });
    });

    group.finish();
}

/// Benchmark frequency band analysis
fn benchmark_frequency_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("frequency_analysis");

    let spectrum_sizes = [512, 1024, 2048, 4096];

    for &size in &spectrum_sizes {
        group.throughput(Throughput::Elements(size as u64));

        group.bench_with_input(
            BenchmarkId::new("band_separation", size),
            &size,
            |b, &size| {
                let spectrum = generate_complex_audio_spectrum(size);

                b.iter(|| {
                    let spectrum = black_box(&spectrum);

                    // Bass band (0-250 Hz)
                    let bass_end = size / 8;
                    let bass_energy: f32 = spectrum[0..bass_end].iter().map(|&x| x * x).sum();

                    // Mid band (250-4000 Hz)
                    let mid_end = size / 2;
                    let mid_energy: f32 = spectrum[bass_end..mid_end].iter().map(|&x| x * x).sum();

                    // High band (4000+ Hz)
                    let high_energy: f32 = spectrum[mid_end..].iter().map(|&x| x * x).sum();

                    black_box((bass_energy, mid_energy, high_energy));
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("peak_detection", size),
            &size,
            |b, &size| {
                let spectrum = generate_complex_audio_spectrum(size);

                b.iter(|| {
                    let spectrum = black_box(&spectrum);
                    let threshold = 0.1;

                    let peaks: Vec<(usize, f32)> = spectrum
                        .iter()
                        .enumerate()
                        .filter(|(i, &magnitude)| {
                            magnitude > threshold &&
                            (*i == 0 || magnitude > spectrum[i - 1]) &&
                            (*i == spectrum.len() - 1 || magnitude > spectrum[i + 1])
                        })
                        .map(|(i, &mag)| (i, mag))
                        .collect();

                    black_box(peaks);
                });
            },
        );
    }

    group.finish();
}

// Helper functions for benchmarking

fn render_kaleidoscope_bench(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    let center_x = buffer.width as f32 / 2.0;
    let center_y = buffer.height as f32 / 2.0;
    let audio_influence = if !audio_data.is_empty() { audio_data[0] } else { 0.5 };

    for y in 0..buffer.height {
        for x in 0..buffer.width {
            let dx = x as f32 - center_x;
            let dy = y as f32 - center_y;
            let angle = dy.atan2(dx);

            let segment_angle = 2.0 * std::f32::consts::PI / params.kaleidoscope_segments;
            let mirrored_angle = angle % segment_angle;

            let hue = (mirrored_angle / segment_angle + params.color_shift + audio_influence) % 1.0;
            let brightness = params.volume;

            let rgb = hsv_to_rgb_bench(hue, 0.8, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);
        }
    }
}

fn render_tunnel_bench(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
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

            let rgb = hsv_to_rgb_bench(hue, 0.9, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);
        }
    }
}

fn render_plasma_bench(buffer: &mut MockPixelBuffer, params: &EffectParams, audio_data: &[f32]) {
    let audio_influence = if !audio_data.is_empty() {
        audio_data.iter().sum::<f32>() / audio_data.len() as f32
    } else {
        0.5
    };

    for y in 0..buffer.height {
        for x in 0..buffer.width {
            let fx = x as f32 / buffer.width as f32;
            let fy = y as f32 / buffer.height as f32;

            let plasma1 = (fx * 16.0 + audio_influence * 4.0).sin();
            let plasma2 = (fy * 16.0 + audio_influence * 4.0).sin();
            let plasma = (plasma1 + plasma2) / 2.0;

            let hue = (plasma + 1.0) / 2.0 + params.color_shift;
            let brightness = ((plasma + 1.0) / 2.0) * params.volume;

            let rgb = hsv_to_rgb_bench(hue % 1.0, 0.8, brightness);
            let color = ((rgb.0 as u32) << 16) | ((rgb.1 as u32) << 8) | (rgb.2 as u32);

            buffer.set_pixel(x, y, color);
        }
    }
}

fn hsv_to_rgb_bench(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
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

criterion_group!(
    benches,
    benchmark_fft_processing,
    benchmark_audio_processing,
    benchmark_visual_effects,
    benchmark_frame_rate_simulation,
    benchmark_memory_patterns,
    benchmark_frequency_analysis
);
criterion_main!(benches);