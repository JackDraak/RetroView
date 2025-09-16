use anyhow::Result;
use clap::Parser;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::fs;
use std::path::Path;

mod audio;
mod visualizer;
mod utils;
#[cfg(feature = "graphics")]
mod graphics;

use audio::AudioProcessor;
use visualizer::ConsoleVisualizer;

#[cfg(feature = "graphics")]
use graphics::KaleidoscopeWindow;

#[derive(Parser)]
#[command(name = "retroview")]
#[command(about = "Jeff Minter-style audio visualizer with interactive controls")]
struct Cli {
    /// Audio input: device name, file path, or 'demo'
    #[arg(short, long)]
    input: Option<String>,

    /// Use sample folder: scans ./sample/ for audio files
    #[arg(short, long)]
    sample: bool,

    /// FFT size (power of 2, default: 2048)
    #[arg(short, long, default_value = "2048")]
    fft_size: usize,

    /// Visualization mode: spectrum, bars, waveform, kaleidoscope, tunnel, plasma, text
    #[arg(short, long, default_value = "spectrum")]
    mode: String,

    /// Graphics backend: console, gpu
    #[arg(short, long, default_value = "console")]
    graphics: String,

    /// Console output width
    #[arg(short, long, default_value = "80")]
    width: usize,

    /// Text for psychedelic text mode
    #[arg(short, long, default_value = "RETROVIEW")]
    text: String,
}

fn scan_audio_files(sample_dir: &str) -> Result<Vec<String>> {
    let sample_path = Path::new(sample_dir);
    if !sample_path.exists() {
        return Err(anyhow::anyhow!("Sample directory '{}' does not exist", sample_dir));
    }

    let mut audio_files = Vec::new();
    let audio_extensions = ["mp3", "wav", "flac", "ogg", "m4a"];

    for entry in fs::read_dir(sample_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(extension) = path.extension() {
                if let Some(ext_str) = extension.to_str() {
                    if audio_extensions.contains(&ext_str.to_lowercase().as_str()) {
                        if let Some(path_str) = path.to_str() {
                            audio_files.push(path_str.to_string());
                        }
                    }
                }
            }
        }
    }

    audio_files.sort();
    Ok(audio_files)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Cli::parse();

    println!("🌈 RetroView - Audio Visualizer");
    println!("Press Ctrl+C to exit\n");

    // Handle sample folder scanning
    let audio_input = if args.sample {
        match scan_audio_files("./sample") {
            Ok(files) => {
                if files.is_empty() {
                    println!("No audio files found in ./sample/ directory");
                    args.input
                } else {
                    println!("Found {} audio files in ./sample/:", files.len());
                    for (i, file) in files.iter().enumerate() {
                        println!("  {}: {}", i + 1, file);
                    }
                    println!("Using first file: {}\n", files[0]);
                    Some(files[0].clone())
                }
            }
            Err(e) => {
                println!("Error scanning sample folder: {}", e);
                println!("Falling back to input argument or demo mode\n");
                args.input
            }
        }
    } else {
        args.input
    };

    // Note: Using tokio::sync::Mutex which is Send+Sync, so Arc is appropriate here
    #[allow(clippy::arc_with_non_send_sync)]
    let audio_processor = Arc::new(Mutex::new(
        AudioProcessor::new(args.fft_size, audio_input)?
    ));

    // Start audio processing
    audio_processor.lock().await.start().await?;

    match args.graphics.as_str() {
        #[cfg(feature = "graphics")]
        "gpu" => {
            println!("Starting kaleidoscope window...");
            let mut kaleidoscope_window = KaleidoscopeWindow::new(args.mode)?;
            kaleidoscope_window.run(audio_processor).await?;
        }
        #[cfg(not(feature = "graphics"))]
        "gpu" => {
            println!("GPU graphics not compiled, falling back to console mode");
            let mut console_visualizer = ConsoleVisualizer::new(args.width, args.mode);

            loop {
                let audio_data = {
                    let processor = audio_processor.lock().await;
                    processor.get_frequency_data()
                };

                if let Some(data) = audio_data {
                    console_visualizer.render(&data);
                }

                tokio::time::sleep(tokio::time::Duration::from_millis(16)).await;
            }
        }
        "console" => {
            println!("Starting console visualizer...");
            let mut console_visualizer = ConsoleVisualizer::new(args.width, args.mode);

            // Main visualization loop
            loop {
                let audio_data = {
                    let processor = audio_processor.lock().await;
                    processor.get_frequency_data()
                };

                if let Some(data) = audio_data {
                    console_visualizer.render(&data);
                }

                tokio::time::sleep(tokio::time::Duration::from_millis(16)).await; // ~60fps
            }
        }
        _ => {
            println!("Unknown graphics backend '{}', falling back to console mode", args.graphics);
            let mut console_visualizer = ConsoleVisualizer::new(args.width, args.mode);

            // Main visualization loop
            loop {
                let audio_data = {
                    let processor = audio_processor.lock().await;
                    processor.get_frequency_data()
                };

                if let Some(data) = audio_data {
                    console_visualizer.render(&data);
                }

                tokio::time::sleep(tokio::time::Duration::from_millis(16)).await; // ~60fps
            }
        }
    }

    Ok(())
}
