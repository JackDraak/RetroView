use anyhow::{Context, Result};
use rustfft::{FftPlanner, num_complex::Complex};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::path::Path;

#[cfg(feature = "audio")]
use cpal::traits::{DeviceTrait};
#[cfg(feature = "audio")]
use cpal::{Device, SampleFormat, Stream, StreamConfig};

#[cfg(feature = "audio")]
use symphonia::core::audio::{AudioBufferRef, Signal};
#[cfg(feature = "audio")]
use symphonia::core::codecs::DecoderOptions;
#[cfg(feature = "audio")]
use symphonia::core::formats::FormatOptions;
#[cfg(feature = "audio")]
use symphonia::core::io::MediaSourceStream;
#[cfg(feature = "audio")]
use symphonia::core::meta::MetadataOptions;
#[cfg(feature = "audio")]
use symphonia::core::probe::Hint;

#[derive(Clone)]
pub enum AudioSource {
    Demo,
    Device(String),
    File(String),
}

pub struct AudioProcessor {
    fft_size: usize,
    frequency_data: Arc<Mutex<Vec<f32>>>,
    time_data: Arc<Mutex<Vec<f32>>>,
    source: AudioSource,
    #[cfg(feature = "audio")]
    input_stream: Option<Stream>,
    #[cfg(feature = "audio")]
    output_stream: Option<Stream>,
    start_time: Option<Instant>,
    #[cfg(feature = "audio")]
    playback_buffer: Arc<Mutex<Vec<f32>>>,
    playback_position: Arc<Mutex<usize>>,
    is_playing: Arc<Mutex<bool>>,
}

impl AudioProcessor {
    pub fn new(fft_size: usize, input: Option<String>) -> Result<Self> {
        let source = match input.as_deref() {
            None | Some("demo") => AudioSource::Demo,
            Some(path) if Path::new(path).exists() => {
                println!("Loading audio file: {}", path);
                AudioSource::File(path.to_string())
            }
            Some(device) => {
                println!("Using audio device: {}", device);
                AudioSource::Device(device.to_string())
            }
        };

        match &source {
            AudioSource::Demo => println!("Running in demo mode - simulated audio data"),
            AudioSource::File(path) => println!("File input: {}", path),
            AudioSource::Device(device) => println!("Device input: {}", device),
        }

        Ok(AudioProcessor {
            fft_size,
            frequency_data: Arc::new(Mutex::new(vec![0.0; fft_size / 2])),
            time_data: Arc::new(Mutex::new(vec![0.0; fft_size])),
            source,
            #[cfg(feature = "audio")]
            input_stream: None,
            #[cfg(feature = "audio")]
            output_stream: None,
            start_time: None,
            #[cfg(feature = "audio")]
            playback_buffer: Arc::new(Mutex::new(Vec::new())),
            playback_position: Arc::new(Mutex::new(0)),
            is_playing: Arc::new(Mutex::new(false)),
        })
    }

    pub async fn start(&mut self) -> Result<()> {
        match self.source.clone() {
            AudioSource::Demo => {
                self.start_time = Some(Instant::now());
                println!("Demo mode started - generating simulated music data");

                let frequency_data = Arc::clone(&self.frequency_data);
                let time_data = Arc::clone(&self.time_data);
                let fft_size = self.fft_size;

                tokio::spawn(async move {
                    Self::generate_demo_data(frequency_data, time_data, fft_size).await;
                });

                Ok(())
            }
            #[cfg(feature = "audio")]
            AudioSource::Device(device_name) => {
                self.start_device_capture(&device_name).await
            }
            #[cfg(feature = "audio")]
            AudioSource::File(file_path) => {
                self.start_file_playback(&file_path).await
            }
            #[cfg(not(feature = "audio"))]
            AudioSource::Device(_) | AudioSource::File(_) => {
                println!("Audio features not compiled, falling back to demo mode");
                self.source = AudioSource::Demo;

                // Manually start demo mode to avoid recursion
                self.start_time = Some(Instant::now());
                println!("Demo mode started - generating simulated music data");

                let frequency_data = Arc::clone(&self.frequency_data);
                let time_data = Arc::clone(&self.time_data);
                let fft_size = self.fft_size;

                tokio::spawn(async move {
                    Self::generate_demo_data(frequency_data, time_data, fft_size).await;
                });

                Ok(())
            }
        }
    }

    async fn generate_demo_data(
        frequency_data: Arc<Mutex<Vec<f32>>>,
        time_data: Arc<Mutex<Vec<f32>>>,
        fft_size: usize,
    ) {
        let mut frame = 0u64;
        let mut interval = tokio::time::interval(Duration::from_millis(16)); // ~60fps

        loop {
            interval.tick().await;

            // Generate simulated frequency spectrum data
            let mut freq_data = vec![0.0f32; fft_size / 2];
            let time_sec = frame as f32 * 0.016;

            // Simulate multiple frequency components like a real song
            for i in 0..freq_data.len() {
                let freq = i as f32 / freq_data.len() as f32;

                // Bass frequencies (low freq, high amplitude)
                if freq < 0.1 {
                    freq_data[i] = 0.8 * (time_sec * 2.0 + freq * 50.0).sin().abs();
                }
                // Mid frequencies
                else if freq < 0.5 {
                    freq_data[i] = 0.4 * (time_sec * 4.0 + freq * 20.0).sin().abs();
                }
                // High frequencies (sparse)
                else {
                    freq_data[i] = 0.2 * (time_sec * 8.0 + freq * 10.0).sin().abs()
                        * if (frame / 20) % 3 == 0 { 1.0 } else { 0.1 };
                }

                // Add some randomness for realism
                freq_data[i] *= 0.8 + 0.4 * ((frame + i as u64) as f32 * 0.1).sin();
            }

            // Generate corresponding time domain data
            let mut time_samples = vec![0.0f32; fft_size];
            for (i, sample) in time_samples.iter_mut().enumerate() {
                let t = i as f32 / fft_size as f32;
                *sample = 0.3 * (time_sec * 440.0 * 2.0 * std::f32::consts::PI + t * 10.0).sin()
                    + 0.2 * (time_sec * 880.0 * 2.0 * std::f32::consts::PI + t * 5.0).sin();
            }

            // Update shared data
            if let Ok(mut data) = frequency_data.lock() {
                data.copy_from_slice(&freq_data);
            }

            if let Ok(mut data) = time_data.lock() {
                data.copy_from_slice(&time_samples);
            }

            frame += 1;
        }
    }

    pub fn get_frequency_data(&self) -> Option<Vec<f32>> {
        self.frequency_data.lock().ok().map(|data| data.clone())
    }

    #[allow(dead_code)]
    pub fn get_time_data(&self) -> Option<Vec<f32>> {
        self.time_data.lock().ok().map(|data| data.clone())
    }

    #[cfg(feature = "audio")]
    pub fn play(&self) -> Result<()> {
        *self.is_playing.lock().unwrap() = true;
        println!("▶️ Audio playback started");
        Ok(())
    }

    #[cfg(feature = "audio")]
    pub fn pause(&self) -> Result<()> {
        *self.is_playing.lock().unwrap() = false;
        println!("⏸️ Audio playback paused");
        Ok(())
    }

    #[cfg(feature = "audio")]
    pub fn toggle_playback(&self) -> Result<()> {
        let is_playing = *self.is_playing.lock().unwrap();
        if is_playing {
            self.pause()
        } else {
            self.play()
        }
    }

    #[cfg(not(feature = "audio"))]
    pub fn play(&self) -> Result<()> { Ok(()) }

    #[cfg(not(feature = "audio"))]
    pub fn pause(&self) -> Result<()> { Ok(()) }

    #[cfg(not(feature = "audio"))]
    pub fn toggle_playback(&self) -> Result<()> { Ok(()) }

    #[cfg(feature = "audio")]
    async fn load_audio_file(&self, file_path: &str) -> Result<Vec<f32>> {
        use std::fs::File;

        let file = File::open(file_path)?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(extension) = Path::new(file_path).extension() {
            if let Some(ext_str) = extension.to_str() {
                hint.with_extension(ext_str);
            }
        }

        let meta_opts: MetadataOptions = Default::default();
        let fmt_opts: FormatOptions = Default::default();

        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &fmt_opts, &meta_opts)?;

        let mut format = probed.format;
        let (track_id, codec_params) = {
            let track = format
                .tracks()
                .iter()
                .find(|t| t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
                .context("No supported audio tracks found")?;
            (track.id, track.codec_params.clone())
        };

        let dec_opts: DecoderOptions = Default::default();
        let mut decoder = symphonia::default::get_codecs()
            .make(&codec_params, &dec_opts)?;

        let mut all_samples = Vec::new();

        while let Ok(packet) = format.next_packet() {

            if packet.track_id() != track_id {
                continue;
            }

            let decoded = decoder.decode(&packet)?;

            // Convert to f32 samples
            let mut samples = Vec::new();
            match decoded {
                AudioBufferRef::F32(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample);
                    }
                }
                AudioBufferRef::F64(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32);
                    }
                }
                AudioBufferRef::S16(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32 / 32768.0);
                    }
                }
                AudioBufferRef::S32(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32 / 2147483648.0);
                    }
                }
                AudioBufferRef::U16(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push((sample as f32 - 32768.0) / 32768.0);
                    }
                }
                AudioBufferRef::U32(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push((sample as f32 - 2147483648.0) / 2147483648.0);
                    }
                }
                AudioBufferRef::U24(buf) => {
                    for &sample in buf.chan(0) {
                        let sample_f32 = (sample.inner() as f32 - 8388608.0) / 8388608.0;
                        samples.push(sample_f32);
                    }
                }
                AudioBufferRef::S24(buf) => {
                    for &sample in buf.chan(0) {
                        let sample_f32 = sample.inner() as f32 / 8388608.0;
                        samples.push(sample_f32);
                    }
                }
                AudioBufferRef::S8(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32 / 128.0);
                    }
                }
                AudioBufferRef::U8(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push((sample as f32 - 128.0) / 128.0);
                    }
                }
            }

            all_samples.extend(samples);
        }

        println!("Loaded {} audio samples", all_samples.len());
        Ok(all_samples)
    }

    #[cfg(feature = "audio")]
    async fn start_audio_output(&mut self) -> Result<()> {
        use cpal::traits::*;

        let host = cpal::default_host();
        let device = host.default_output_device()
            .context("No default output device available")?;

        let config = device.default_output_config()?;
        println!("Output device: {}", device.name()?);
        println!("Output config: {:?}", config);

        let playback_buffer = Arc::clone(&self.playback_buffer);
        let playback_position = Arc::clone(&self.playback_position);
        let is_playing = Arc::clone(&self.is_playing);

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => self.build_output_stream_f32(&device, &config.into(), playback_buffer, playback_position, is_playing)?,
            cpal::SampleFormat::I16 => self.build_output_stream_i16(&device, &config.into(), playback_buffer, playback_position, is_playing)?,
            cpal::SampleFormat::U16 => self.build_output_stream_u16(&device, &config.into(), playback_buffer, playback_position, is_playing)?,
            format => return Err(anyhow::anyhow!("Unsupported sample format: {}", format)),
        };

        stream.play()?;
        self.output_stream = Some(stream);
        println!("Audio output stream started");

        Ok(())
    }

    #[cfg(feature = "audio")]
    fn build_output_stream_f32(
        &self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        playback_buffer: Arc<Mutex<Vec<f32>>>,
        playback_position: Arc<Mutex<usize>>,
        is_playing: Arc<Mutex<bool>>,
    ) -> Result<cpal::Stream> {
        let channels = config.channels as usize;

        let stream = device.build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                if !*is_playing.lock().unwrap() {
                    // Fill with silence when paused
                    for sample in data.iter_mut() {
                        *sample = 0.0;
                    }
                    return;
                }

                let buffer = playback_buffer.lock().unwrap();
                let mut position = playback_position.lock().unwrap();

                for frame in data.chunks_mut(channels) {
                    let sample = if *position < buffer.len() {
                        buffer[*position]
                    } else {
                        0.0 // End of file
                    };

                    // Fill all channels with the same sample (mono to stereo)
                    for output_sample in frame.iter_mut() {
                        *output_sample = sample;
                    }

                    *position += 1;
                }
            },
            |err| eprintln!("Audio output error: {}", err),
            None,
        )?;

        Ok(stream)
    }

    #[cfg(feature = "audio")]
    fn build_output_stream_i16(
        &self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        playback_buffer: Arc<Mutex<Vec<f32>>>,
        playback_position: Arc<Mutex<usize>>,
        is_playing: Arc<Mutex<bool>>,
    ) -> Result<cpal::Stream> {
        let channels = config.channels as usize;

        let stream = device.build_output_stream(
            config,
            move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                if !*is_playing.lock().unwrap() {
                    // Fill with silence when paused
                    for sample in data.iter_mut() {
                        *sample = 0;
                    }
                    return;
                }

                let buffer = playback_buffer.lock().unwrap();
                let mut position = playback_position.lock().unwrap();

                for frame in data.chunks_mut(channels) {
                    let sample = if *position < buffer.len() {
                        buffer[*position]
                    } else {
                        0.0 // End of file
                    };

                    // Convert f32 to i16
                    let sample_i16 = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;

                    // Fill all channels with the same sample (mono to stereo)
                    for output_sample in frame.iter_mut() {
                        *output_sample = sample_i16;
                    }

                    *position += 1;
                }
            },
            |err| eprintln!("Audio output error: {}", err),
            None,
        )?;

        Ok(stream)
    }

    #[cfg(feature = "audio")]
    fn build_output_stream_u16(
        &self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        playback_buffer: Arc<Mutex<Vec<f32>>>,
        playback_position: Arc<Mutex<usize>>,
        is_playing: Arc<Mutex<bool>>,
    ) -> Result<cpal::Stream> {
        let channels = config.channels as usize;

        let stream = device.build_output_stream(
            config,
            move |data: &mut [u16], _: &cpal::OutputCallbackInfo| {
                if !*is_playing.lock().unwrap() {
                    // Fill with silence when paused
                    for sample in data.iter_mut() {
                        *sample = 32768; // 0 point for u16
                    }
                    return;
                }

                let buffer = playback_buffer.lock().unwrap();
                let mut position = playback_position.lock().unwrap();

                for frame in data.chunks_mut(channels) {
                    let sample = if *position < buffer.len() {
                        buffer[*position]
                    } else {
                        0.0 // End of file
                    };

                    // Convert f32 to u16 (offset by 32768)
                    let sample_u16 = ((sample * 32767.0) + 32768.0).clamp(0.0, 65535.0) as u16;

                    // Fill all channels with the same sample (mono to stereo)
                    for output_sample in frame.iter_mut() {
                        *output_sample = sample_u16;
                    }

                    *position += 1;
                }
            },
            |err| eprintln!("Audio output error: {}", err),
            None,
        )?;

        Ok(stream)
    }

    #[cfg(feature = "audio")]
    async fn process_playback_analysis(
        frequency_data: Arc<Mutex<Vec<f32>>>,
        time_data: Arc<Mutex<Vec<f32>>>,
        playback_buffer: Arc<Mutex<Vec<f32>>>,
        playback_position: Arc<Mutex<usize>>,
        is_playing: Arc<Mutex<bool>>,
        fft_size: usize,
    ) {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);

        loop {
            if !*is_playing.lock().unwrap() {
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            }

            // Extract current window for analysis directly from buffer
            let mut sample_window = vec![0.0f32; fft_size];
            let should_continue = {
                let buffer_guard = playback_buffer.lock().unwrap();
                let position_guard = playback_position.lock().unwrap();
                let position = *position_guard;

                if position >= buffer_guard.len() {
                    true // Signal to continue the loop
                } else {
                    let start = position.saturating_sub(fft_size / 2);
                    let end = (start + fft_size).min(buffer_guard.len());

                    for (i, &sample) in buffer_guard[start..end].iter().enumerate() {
                        if i < sample_window.len() {
                            sample_window[i] = sample;
                        }
                    }
                    false // Signal to continue processing
                }
            };

            if should_continue {
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            }

            // Update time domain data
            if let Ok(mut time_data) = time_data.lock() {
                time_data.copy_from_slice(&sample_window);
            }

            // Apply window function and FFT
            for (i, sample) in sample_window.iter_mut().enumerate() {
                let window = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (fft_size - 1) as f32).cos());
                *sample *= window;
            }

            let mut complex_buffer: Vec<Complex<f32>> = sample_window
                .iter()
                .map(|&x| Complex::new(x, 0.0))
                .collect();

            fft.process(&mut complex_buffer);

            // Convert to magnitude spectrum
            let magnitudes: Vec<f32> = complex_buffer
                .iter()
                .take(fft_size / 2)
                .map(|c| c.norm())
                .collect();

            if let Ok(mut freq_data) = frequency_data.lock() {
                freq_data.copy_from_slice(&magnitudes);
            }

            tokio::time::sleep(Duration::from_millis(16)).await; // ~60fps
        }
    }

    #[cfg(feature = "audio")]
    async fn start_device_capture(&mut self, device_name: &str) -> Result<()> {
        use cpal::traits::*;

        let host = cpal::default_host();

        let device = if device_name == "default" {
            host.default_input_device()
                .context("No default input device available")?
        } else {
            // Try to find device by name
            let mut found_device = None;
            for device in host.input_devices()? {
                if device.name()?.to_lowercase().contains(&device_name.to_lowercase()) {
                    found_device = Some(device);
                    break;
                }
            }
            found_device.context(format!("Device '{}' not found", device_name))?
        };

        println!("Using audio device: {}", device.name()?);

        let config = device.default_input_config()?;
        println!("Audio config: {:?}", config);

        let sample_format = config.sample_format();
        let config: StreamConfig = config.into();

        let frequency_data = Arc::clone(&self.frequency_data);
        let time_data = Arc::clone(&self.time_data);
        let fft_size = self.fft_size;

        let stream = match sample_format {
            SampleFormat::F32 => Self::build_input_stream::<f32>(
                &device, &config, frequency_data, time_data, fft_size
            )?,
            SampleFormat::I16 => Self::build_input_stream::<i16>(
                &device, &config, frequency_data, time_data, fft_size
            )?,
            SampleFormat::U16 => Self::build_input_stream::<u16>(
                &device, &config, frequency_data, time_data, fft_size
            )?,
            _ => anyhow::bail!("Unsupported sample format: {:?}", sample_format),
        };

        stream.play()?;
        self.input_stream = Some(stream);

        println!("Audio stream started");
        Ok(())
    }

    #[cfg(feature = "audio")]
    fn build_input_stream<T>(
        device: &Device,
        config: &StreamConfig,
        frequency_data: Arc<Mutex<Vec<f32>>>,
        time_data: Arc<Mutex<Vec<f32>>>,
        fft_size: usize,
    ) -> Result<Stream>
    where
        T: cpal::Sample + Into<f32> + cpal::SizedSample,
    {
        let mut sample_buffer = vec![0.0f32; fft_size];
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);

        let stream = device.build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let samples: Vec<f32> = data.iter().map(|&s| s.into()).collect();

                // Update rolling buffer
                if samples.len() >= sample_buffer.len() {
                    let buffer_len = sample_buffer.len();
                    sample_buffer.copy_from_slice(&samples[samples.len() - buffer_len..]);
                } else {
                    sample_buffer.rotate_left(samples.len());
                    let start = sample_buffer.len() - samples.len();
                    sample_buffer[start..].copy_from_slice(&samples);
                }

                // Update time domain data
                if let Ok(mut time_data) = time_data.lock() {
                    time_data.copy_from_slice(&sample_buffer);
                }

                // Perform FFT
                let mut complex_buffer: Vec<Complex<f32>> = sample_buffer
                    .iter()
                    .map(|&x| Complex::new(x, 0.0))
                    .collect();

                fft.process(&mut complex_buffer);

                // Convert to magnitude spectrum
                let magnitudes: Vec<f32> = complex_buffer
                    .iter()
                    .take(fft_size / 2)
                    .map(|c| c.norm())
                    .collect();

                if let Ok(mut freq_data) = frequency_data.lock() {
                    freq_data.copy_from_slice(&magnitudes);
                }
            },
            |err| eprintln!("Audio stream error: {}", err),
            None,
        )?;

        Ok(stream)
    }

    #[cfg(feature = "audio")]
    async fn start_file_playback(&mut self, file_path: &str) -> Result<()> {
        println!("Starting audio file playback: {}", file_path);

        // Load the entire file into playback buffer first
        let audio_samples = self.load_audio_file(file_path).await?;
        *self.playback_buffer.lock().unwrap() = audio_samples;
        *self.playback_position.lock().unwrap() = 0;
        *self.is_playing.lock().unwrap() = true;

        // Start output stream for playback
        self.start_audio_output().await?;

        // Start analysis processing
        let frequency_data = Arc::clone(&self.frequency_data);
        let time_data = Arc::clone(&self.time_data);
        let playback_buffer = Arc::clone(&self.playback_buffer);
        let playback_position = Arc::clone(&self.playback_position);
        let is_playing = Arc::clone(&self.is_playing);
        let fft_size = self.fft_size;

        tokio::spawn(async move {
            Self::process_playback_analysis(
                frequency_data, time_data, playback_buffer,
                playback_position, is_playing, fft_size
            ).await;
        });

        Ok(())
    }

    #[cfg(feature = "audio")]
    #[allow(dead_code)]
    async fn process_audio_file(
        file_path: &str,
        frequency_data: Arc<Mutex<Vec<f32>>>,
        time_data: Arc<Mutex<Vec<f32>>>,
        fft_size: usize,
    ) -> Result<()> {
        use std::fs::File;

        let file = File::open(file_path)?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(extension) = Path::new(file_path).extension() {
            if let Some(ext_str) = extension.to_str() {
                hint.with_extension(ext_str);
            }
        }

        let meta_opts: MetadataOptions = Default::default();
        let fmt_opts: FormatOptions = Default::default();

        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &fmt_opts, &meta_opts)?;

        let mut format = probed.format;
        let (track_id, codec_params) = {
            let track = format
                .tracks()
                .iter()
                .find(|t| t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
                .context("No supported audio tracks found")?;
            (track.id, track.codec_params.clone())
        };

        let dec_opts: DecoderOptions = Default::default();
        let mut decoder = symphonia::default::get_codecs()
            .make(&codec_params, &dec_opts)?;

        let mut sample_buffer = vec![0.0f32; fft_size];
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);

        while let Ok(packet) = format.next_packet() {

            if packet.track_id() != track_id {
                continue;
            }

            let decoded = decoder.decode(&packet)?;

            // Convert audio buffer to f32 samples
            let mut samples = Vec::new();
            match decoded {
                AudioBufferRef::F32(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample);
                    }
                }
                AudioBufferRef::U8(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push((sample as f32 - 128.0) / 128.0);
                    }
                }
                AudioBufferRef::U16(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push((sample as f32 - 32768.0) / 32768.0);
                    }
                }
                AudioBufferRef::U24(buf) => {
                    for &sample in buf.chan(0) {
                        let sample_f32 = (sample.inner() as f32 - 8388608.0) / 8388608.0;
                        samples.push(sample_f32);
                    }
                }
                AudioBufferRef::U32(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push((sample as f32 - 2147483648.0) / 2147483648.0);
                    }
                }
                AudioBufferRef::S8(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32 / 128.0);
                    }
                }
                AudioBufferRef::S16(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32 / 32768.0);
                    }
                }
                AudioBufferRef::S24(buf) => {
                    for &sample in buf.chan(0) {
                        let sample_f32 = sample.inner() as f32 / 8388608.0;
                        samples.push(sample_f32);
                    }
                }
                AudioBufferRef::S32(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32 / 2147483648.0);
                    }
                }
                AudioBufferRef::F64(buf) => {
                    for &sample in buf.chan(0) {
                        samples.push(sample as f32);
                    }
                }
            }

            // Process samples in chunks
            for chunk in samples.chunks(fft_size / 4) {
                // Update rolling buffer
                if chunk.len() >= sample_buffer.len() {
                    let buffer_len = sample_buffer.len();
                    sample_buffer.copy_from_slice(&chunk[chunk.len() - buffer_len..]);
                } else {
                    sample_buffer.rotate_left(chunk.len());
                    let start = sample_buffer.len() - chunk.len();
                    sample_buffer[start..].copy_from_slice(chunk);
                }

                // Update time domain data
                if let Ok(mut time_data) = time_data.lock() {
                    time_data.copy_from_slice(&sample_buffer);
                }

                // Perform FFT
                let mut complex_buffer: Vec<Complex<f32>> = sample_buffer
                    .iter()
                    .map(|&x| Complex::new(x, 0.0))
                    .collect();

                fft.process(&mut complex_buffer);

                // Convert to magnitude spectrum
                let magnitudes: Vec<f32> = complex_buffer
                    .iter()
                    .take(fft_size / 2)
                    .map(|c| c.norm())
                    .collect();

                if let Ok(mut freq_data) = frequency_data.lock() {
                    freq_data.copy_from_slice(&magnitudes);
                }

                // Control playback speed (~60fps)
                tokio::time::sleep(Duration::from_millis(16)).await;
            }
        }

        Ok(())
    }
}