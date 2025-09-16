use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub audio: AudioConfig,
    pub visualizer: VisualizerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub device_name: Option<String>,
    pub sample_rate: Option<u32>,
    pub fft_size: usize,
    pub smoothing: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizerConfig {
    pub mode: String,
    pub width: usize,
    pub height: usize,
    pub color_scheme: String,
    pub sensitivity: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            audio: AudioConfig {
                device_name: None,
                sample_rate: Some(44100),
                fft_size: 2048,
                smoothing: 0.8,
            },
            visualizer: VisualizerConfig {
                mode: "spectrum".to_string(),
                width: 80,
                height: 20,
                color_scheme: "rainbow".to_string(),
                sensitivity: 1.0,
            },
        }
    }
}

impl Config {
    #[allow(dead_code)]
    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    #[allow(dead_code)]
    pub fn save_to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }
}