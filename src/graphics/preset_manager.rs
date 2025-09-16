use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::Result;

use super::effects::{EffectParams, VisualMode};

/// Preset management system with constructivist organization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub description: String,
    pub visual_mode: PresetVisualMode,
    pub rotation_speed: f32,
    pub kaleidoscope_segments: f32,
    pub zoom_level: f32,
    pub feedback_amount: f32,
    pub auto_rotate: bool,
    pub warp_intensity: f32,
    pub pulse_frequency: f32,
    pub volume: f32,
    pub text_content: String,
    pub tags: Vec<String>,
    pub created_timestamp: u64,
    pub usage_count: u32,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PresetVisualMode {
    Kaleidoscope,
    Tunnel,
    Plasma,
    Text,
}

impl From<&VisualMode> for PresetVisualMode {
    fn from(mode: &VisualMode) -> Self {
        match mode {
            VisualMode::Kaleidoscope => PresetVisualMode::Kaleidoscope,
            VisualMode::Tunnel => PresetVisualMode::Tunnel,
            VisualMode::Plasma => PresetVisualMode::Plasma,
            VisualMode::Text(_) => PresetVisualMode::Text,
        }
    }
}

impl Into<VisualMode> for PresetVisualMode {
    fn into(self) -> VisualMode {
        match self {
            PresetVisualMode::Kaleidoscope => VisualMode::Kaleidoscope,
            PresetVisualMode::Tunnel => VisualMode::Tunnel,
            PresetVisualMode::Plasma => VisualMode::Plasma,
            PresetVisualMode::Text => VisualMode::Text("PRESET".to_string()),
        }
    }
}

/// Preset categories for constructivist organization
#[derive(Debug, Clone, Serialize, Deserialize, Eq, Hash, PartialEq)]
pub enum PresetCategory {
    Factory,    // Built-in presets
    User,       // User-created presets
    Favorites,  // Favorited presets
    Recent,     // Recently used presets
}

#[derive(Debug)]
pub struct PresetManager {
    pub presets: HashMap<String, Preset>,
    pub categories: HashMap<PresetCategory, Vec<String>>,
    pub current_preset: Option<String>,
    pub preset_directory: String,
    pub auto_save: bool,
    pub recent_presets: Vec<String>,
    pub max_recent: usize,
}

impl PresetManager {
    pub fn new(preset_directory: Option<String>) -> Self {
        let directory = preset_directory.unwrap_or_else(|| "presets".to_string());

        let mut manager = Self {
            presets: HashMap::new(),
            categories: HashMap::new(),
            current_preset: None,
            preset_directory: directory,
            auto_save: true,
            recent_presets: Vec::new(),
            max_recent: 10,
        };

        // Initialize categories
        manager.categories.insert(PresetCategory::Factory, Vec::new());
        manager.categories.insert(PresetCategory::User, Vec::new());
        manager.categories.insert(PresetCategory::Favorites, Vec::new());
        manager.categories.insert(PresetCategory::Recent, Vec::new());

        // Load factory presets
        manager.create_factory_presets();

        // Load user presets from disk
        if let Err(e) = manager.load_presets_from_disk() {
            eprintln!("Warning: Could not load presets from disk: {}", e);
        }

        manager
    }

    /// Create built-in factory presets with constructivist design principles
    fn create_factory_presets(&mut self) {
        let factory_presets = vec![
            Preset {
                name: "Classic Kaleidoscope".to_string(),
                description: "Jeff Minter-style kaleidoscope with moderate rotation".to_string(),
                visual_mode: PresetVisualMode::Kaleidoscope,
                rotation_speed: 1.0,
                kaleidoscope_segments: 6.0,
                zoom_level: 1.0,
                feedback_amount: 0.8,
                auto_rotate: true,
                warp_intensity: 0.5,
                pulse_frequency: 1.0,
                volume: 1.0,
                text_content: "RETROVIEW".to_string(),
                tags: vec!["classic".to_string(), "balanced".to_string()],
                created_timestamp: 0,
                usage_count: 0,
                favorite: false,
            },
            Preset {
                name: "Hypnotic Spiral".to_string(),
                description: "Fast-spinning tunnel with intense visual feedback".to_string(),
                visual_mode: PresetVisualMode::Tunnel,
                rotation_speed: 2.5,
                kaleidoscope_segments: 8.0,
                zoom_level: 0.7,
                feedback_amount: 0.9,
                auto_rotate: true,
                warp_intensity: 0.8,
                pulse_frequency: 2.0,
                volume: 1.2,
                text_content: "HYPNOTIC".to_string(),
                tags: vec!["intense".to_string(), "fast".to_string()],
                created_timestamp: 0,
                usage_count: 0,
                favorite: false,
            },
            Preset {
                name: "Gentle Plasma".to_string(),
                description: "Smooth plasma waves with soft audio reactivity".to_string(),
                visual_mode: PresetVisualMode::Plasma,
                rotation_speed: 0.5,
                kaleidoscope_segments: 4.0,
                zoom_level: 1.2,
                feedback_amount: 0.6,
                auto_rotate: true,
                warp_intensity: 0.3,
                pulse_frequency: 0.8,
                volume: 0.8,
                text_content: "PLASMA".to_string(),
                tags: vec!["gentle".to_string(), "smooth".to_string()],
                created_timestamp: 0,
                usage_count: 0,
                favorite: false,
            },
            Preset {
                name: "Psychedelic Text".to_string(),
                description: "Text mode with maximum warping and color cycling".to_string(),
                visual_mode: PresetVisualMode::Text,
                rotation_speed: 1.8,
                kaleidoscope_segments: 12.0,
                zoom_level: 0.8,
                feedback_amount: 0.95,
                auto_rotate: true,
                warp_intensity: 1.0,
                pulse_frequency: 1.5,
                volume: 1.4,
                text_content: "PSYCHEDELIC".to_string(),
                tags: vec!["text".to_string(), "intense".to_string(), "colorful".to_string()],
                created_timestamp: 0,
                usage_count: 0,
                favorite: false,
            },
            Preset {
                name: "Minimal Geometry".to_string(),
                description: "Clean geometric patterns with constructivist aesthetics".to_string(),
                visual_mode: PresetVisualMode::Kaleidoscope,
                rotation_speed: 0.3,
                kaleidoscope_segments: 3.0,
                zoom_level: 1.5,
                feedback_amount: 0.4,
                auto_rotate: false,
                warp_intensity: 0.1,
                pulse_frequency: 0.5,
                volume: 0.6,
                text_content: "MINIMAL".to_string(),
                tags: vec!["minimal".to_string(), "geometric".to_string(), "clean".to_string()],
                created_timestamp: 0,
                usage_count: 0,
                favorite: false,
            },
        ];

        for preset in factory_presets {
            let name = preset.name.clone();
            self.presets.insert(name.clone(), preset);
            self.categories.get_mut(&PresetCategory::Factory)
                .unwrap()
                .push(name);
        }
    }

    /// Apply preset to effect parameters
    pub fn apply_preset(&mut self, preset_name: &str, effect_params: &mut EffectParams) -> Result<()> {
        let preset = self.presets.get(preset_name)
            .ok_or_else(|| anyhow::anyhow!("Preset '{}' not found", preset_name))?
            .clone();

        // Apply preset parameters
        effect_params.rotation_speed = preset.rotation_speed;
        effect_params.kaleidoscope_segments = preset.kaleidoscope_segments;
        effect_params.zoom_level = preset.zoom_level;
        effect_params.feedback_amount = preset.feedback_amount;
        effect_params.auto_rotate = preset.auto_rotate;
        effect_params.warp_intensity = preset.warp_intensity;
        effect_params.pulse_frequency = preset.pulse_frequency;
        effect_params.volume = preset.volume;

        // Apply visual mode
        effect_params.mode = match preset.visual_mode {
            PresetVisualMode::Kaleidoscope => VisualMode::Kaleidoscope,
            PresetVisualMode::Tunnel => VisualMode::Tunnel,
            PresetVisualMode::Plasma => VisualMode::Plasma,
            PresetVisualMode::Text => VisualMode::Text(preset.text_content.clone()),
        };

        if let VisualMode::Text(_) = &effect_params.mode {
            effect_params.text_input = preset.text_content;
        }

        // Update usage tracking
        self.presets.get_mut(preset_name).unwrap().usage_count += 1;
        self.current_preset = Some(preset_name.to_string());

        // Update recent presets
        self.add_to_recent(preset_name);

        // Auto-save if enabled
        if self.auto_save {
            let _ = self.save_user_presets();
        }

        Ok(())
    }

    /// Save current parameters as a new preset
    pub fn save_current_as_preset(&mut self, name: String, description: String, effect_params: &EffectParams, tags: Vec<String>) -> Result<()> {
        if self.presets.contains_key(&name) {
            return Err(anyhow::anyhow!("Preset '{}' already exists", name));
        }

        let preset = Preset {
            name: name.clone(),
            description,
            visual_mode: PresetVisualMode::from(&effect_params.mode),
            rotation_speed: effect_params.rotation_speed,
            kaleidoscope_segments: effect_params.kaleidoscope_segments,
            zoom_level: effect_params.zoom_level,
            feedback_amount: effect_params.feedback_amount,
            auto_rotate: effect_params.auto_rotate,
            warp_intensity: effect_params.warp_intensity,
            pulse_frequency: effect_params.pulse_frequency,
            volume: effect_params.volume,
            text_content: effect_params.text_input.clone(),
            tags,
            created_timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            usage_count: 0,
            favorite: false,
        };

        self.presets.insert(name.clone(), preset);
        self.categories.get_mut(&PresetCategory::User)
            .unwrap()
            .push(name.clone());

        // Auto-save if enabled
        if self.auto_save {
            self.save_user_presets()?;
        }

        Ok(())
    }

    /// Get next preset in current category
    pub fn get_next_preset(&self) -> Option<String> {
        if let Some(current) = &self.current_preset {
            // Find current preset in recent list first
            if let Some(pos) = self.recent_presets.iter().position(|name| name == current) {
                let next_pos = (pos + 1) % self.recent_presets.len();
                return Some(self.recent_presets[next_pos].clone());
            }
        }

        // Fall back to factory presets
        let factory_presets = self.categories.get(&PresetCategory::Factory)?;
        factory_presets.first().cloned()
    }

    /// Get previous preset in current category
    pub fn get_previous_preset(&self) -> Option<String> {
        if let Some(current) = &self.current_preset {
            if let Some(pos) = self.recent_presets.iter().position(|name| name == current) {
                let prev_pos = if pos == 0 {
                    self.recent_presets.len() - 1
                } else {
                    pos - 1
                };
                return Some(self.recent_presets[prev_pos].clone());
            }
        }

        // Fall back to factory presets
        let factory_presets = self.categories.get(&PresetCategory::Factory)?;
        factory_presets.last().cloned()
    }

    /// Toggle favorite status of a preset
    pub fn toggle_favorite(&mut self, preset_name: &str) -> Result<bool> {
        let preset = self.presets.get_mut(preset_name)
            .ok_or_else(|| anyhow::anyhow!("Preset '{}' not found", preset_name))?;

        let favorite_status = !preset.favorite;
        preset.favorite = favorite_status;

        // Update favorites category
        let favorites = self.categories.get_mut(&PresetCategory::Favorites).unwrap();
        if favorite_status {
            if !favorites.contains(&preset_name.to_string()) {
                favorites.push(preset_name.to_string());
            }
        } else {
            favorites.retain(|name| name != preset_name);
        }

        // Auto-save if enabled
        if self.auto_save {
            let _ = self.save_user_presets();
        }

        Ok(favorite_status)
    }

    /// Get presets by category
    pub fn get_presets_by_category(&self, category: &PresetCategory) -> Vec<&Preset> {
        if let Some(preset_names) = self.categories.get(category) {
            preset_names.iter()
                .filter_map(|name| self.presets.get(name))
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Search presets by tags or name
    pub fn search_presets(&self, query: &str) -> Vec<&Preset> {
        let query_lower = query.to_lowercase();
        self.presets.values()
            .filter(|preset| {
                preset.name.to_lowercase().contains(&query_lower) ||
                preset.description.to_lowercase().contains(&query_lower) ||
                preset.tags.iter().any(|tag| tag.to_lowercase().contains(&query_lower))
            })
            .collect()
    }

    /// Get preset information for display
    pub fn get_preset_info(&self, preset_name: &str) -> Option<String> {
        if let Some(preset) = self.presets.get(preset_name) {
            let mode_name = match preset.visual_mode {
                PresetVisualMode::Kaleidoscope => "Kaleidoscope",
                PresetVisualMode::Tunnel => "Tunnel",
                PresetVisualMode::Plasma => "Plasma",
                PresetVisualMode::Text => "Text",
            };

            Some(format!(
                "{} | {} | Speed: {:.1} | Segments: {:.0} | {}",
                preset.name,
                mode_name,
                preset.rotation_speed,
                preset.kaleidoscope_segments,
                if preset.favorite { "⭐" } else { "" }
            ))
        } else {
            None
        }
    }

    /// Add preset to recent list
    fn add_to_recent(&mut self, preset_name: &str) {
        // Remove if already exists
        self.recent_presets.retain(|name| name != preset_name);

        // Add to front
        self.recent_presets.insert(0, preset_name.to_string());

        // Trim to max size
        if self.recent_presets.len() > self.max_recent {
            self.recent_presets.truncate(self.max_recent);
        }

        // Update recent category
        self.categories.insert(PresetCategory::Recent, self.recent_presets.clone());
    }

    /// Load presets from disk
    fn load_presets_from_disk(&mut self) -> Result<()> {
        let preset_path = Path::new(&self.preset_directory);
        if !preset_path.exists() {
            fs::create_dir_all(preset_path)?;
            return Ok(());
        }

        let user_presets_file = preset_path.join("user_presets.json");
        if user_presets_file.exists() {
            let content = fs::read_to_string(&user_presets_file)?;
            let user_presets: Vec<Preset> = serde_json::from_str(&content)?;

            for preset in user_presets {
                let name = preset.name.clone();
                if preset.favorite {
                    self.categories.get_mut(&PresetCategory::Favorites)
                        .unwrap()
                        .push(name.clone());
                }
                self.categories.get_mut(&PresetCategory::User)
                    .unwrap()
                    .push(name.clone());
                self.presets.insert(name, preset);
            }
        }

        // Load recent presets
        let recent_file = preset_path.join("recent.json");
        if recent_file.exists() {
            let content = fs::read_to_string(&recent_file)?;
            self.recent_presets = serde_json::from_str(&content)?;
            self.categories.insert(PresetCategory::Recent, self.recent_presets.clone());
        }

        Ok(())
    }

    /// Save user-created presets to disk
    fn save_user_presets(&self) -> Result<()> {
        let preset_path = Path::new(&self.preset_directory);
        fs::create_dir_all(preset_path)?;

        // Save user presets
        let user_preset_names = self.categories.get(&PresetCategory::User).unwrap();
        let user_presets: Vec<&Preset> = user_preset_names.iter()
            .filter_map(|name| self.presets.get(name))
            .collect();

        let user_presets_file = preset_path.join("user_presets.json");
        let content = serde_json::to_string_pretty(&user_presets)?;
        fs::write(&user_presets_file, content)?;

        // Save recent presets
        let recent_file = preset_path.join("recent.json");
        let recent_content = serde_json::to_string_pretty(&self.recent_presets)?;
        fs::write(&recent_file, recent_content)?;

        Ok(())
    }

    /// Export preset to file
    pub fn export_preset(&self, preset_name: &str, file_path: &str) -> Result<()> {
        let preset = self.presets.get(preset_name)
            .ok_or_else(|| anyhow::anyhow!("Preset '{}' not found", preset_name))?;

        let content = serde_json::to_string_pretty(preset)?;
        fs::write(file_path, content)?;

        Ok(())
    }

    /// Import preset from file
    pub fn import_preset(&mut self, file_path: &str) -> Result<String> {
        let content = fs::read_to_string(file_path)?;
        let preset: Preset = serde_json::from_str(&content)?;

        let name = preset.name.clone();
        if self.presets.contains_key(&name) {
            return Err(anyhow::anyhow!("Preset '{}' already exists", name));
        }

        self.presets.insert(name.clone(), preset);
        self.categories.get_mut(&PresetCategory::User)
            .unwrap()
            .push(name.clone());

        // Auto-save if enabled
        if self.auto_save {
            self.save_user_presets()?;
        }

        Ok(name)
    }
}

impl Default for PresetManager {
    fn default() -> Self {
        Self::new(None)
    }
}