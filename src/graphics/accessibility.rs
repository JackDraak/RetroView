use std::collections::HashMap;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

/// Accessibility configuration following constructivist UX principles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityConfig {
    pub high_contrast_mode: bool,
    pub reduced_motion: bool,
    pub audio_feedback: bool,
    pub visual_feedback_duration: Duration,
    pub color_blind_support: ColorBlindMode,
    pub font_size_multiplier: f32,
    pub keyboard_navigation_sounds: bool,
    pub screen_reader_mode: bool,
    pub gesture_alternatives: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, Hash, PartialEq)]
pub enum ColorBlindMode {
    None,
    Protanopia,     // Red-green colorblind (red weak)
    Deuteranopia,   // Red-green colorblind (green weak)
    Tritanopia,     // Blue-yellow colorblind
    Monochrome,     // Complete color blindness
}

/// Accessibility manager with constructivist design patterns
#[derive(Debug)]
pub struct AccessibilityManager {
    pub config: AccessibilityConfig,
    pub feedback_history: Vec<AccessibilityFeedback>,
    pub navigation_state: NavigationState,
    pub audio_cues: AudioCueManager,
    pub color_adjustments: ColorAdjustmentManager,
}

#[derive(Debug, Clone)]
pub struct AccessibilityFeedback {
    pub message: String,
    pub feedback_type: FeedbackType,
    pub timestamp: Instant,
    pub duration: Duration,
    pub priority: FeedbackPriority,
}

#[derive(Debug, Clone)]
pub enum FeedbackType {
    Visual,
    Audio,
    Haptic,
    Combined,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum FeedbackPriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug)]
pub struct NavigationState {
    pub current_focus: Option<String>,
    pub focus_history: Vec<String>,
    pub tab_order: Vec<String>,
    pub focus_visible: bool,
    pub navigation_mode: NavigationMode,
}

#[derive(Debug, Clone)]
pub enum NavigationMode {
    Mouse,
    Keyboard,
    Touch,
    Voice,
    Mixed,
}

#[derive(Debug)]
pub struct AudioCueManager {
    pub enabled: bool,
    pub volume: f32,
    pub cue_library: HashMap<String, AudioCue>,
    pub last_played: HashMap<String, Instant>,
    pub cooldown_duration: Duration,
}

#[derive(Debug, Clone)]
pub struct AudioCue {
    pub name: String,
    pub frequency: f32,
    pub duration: Duration,
    pub waveform: WaveformType,
    pub volume: f32,
}

#[derive(Debug, Clone)]
pub enum WaveformType {
    Sine,
    Square,
    Triangle,
    Sawtooth,
    Noise,
}

#[derive(Debug)]
pub struct ColorAdjustmentManager {
    pub adjustments: HashMap<ColorBlindMode, ColorMatrix>,
    pub current_mode: ColorBlindMode,
    pub contrast_boost: f32,
    pub brightness_adjustment: f32,
}

#[derive(Debug, Clone)]
pub struct ColorMatrix {
    pub matrix: [[f32; 3]; 3],
    pub description: String,
}

impl Default for AccessibilityConfig {
    fn default() -> Self {
        Self {
            high_contrast_mode: false,
            reduced_motion: false,
            audio_feedback: false,
            visual_feedback_duration: Duration::from_secs(3),
            color_blind_support: ColorBlindMode::None,
            font_size_multiplier: 1.0,
            keyboard_navigation_sounds: false,
            screen_reader_mode: false,
            gesture_alternatives: true,
        }
    }
}

impl AccessibilityManager {
    pub fn new() -> Self {
        Self {
            config: AccessibilityConfig::default(),
            feedback_history: Vec::new(),
            navigation_state: NavigationState::new(),
            audio_cues: AudioCueManager::new(),
            color_adjustments: ColorAdjustmentManager::new(),
        }
    }

    /// Apply accessibility transformations to colors
    pub fn adjust_color(&self, color: &mut glam::Vec3) {
        // Apply color blindness adjustments
        if let Some(matrix) = self.color_adjustments.adjustments.get(&self.color_adjustments.current_mode) {
            let adjusted = self.apply_color_matrix(color, &matrix.matrix);
            *color = adjusted;
        }

        // Apply high contrast mode
        if self.config.high_contrast_mode {
            // Increase contrast by pushing colors toward extremes
            color.x = if color.x > 0.5 {
                (color.x * 1.5).min(1.0)
            } else {
                (color.x * 0.5).max(0.0)
            };
            color.y = if color.y > 0.5 {
                (color.y * 1.5).min(1.0)
            } else {
                (color.y * 0.5).max(0.0)
            };
            color.z = if color.z > 0.5 {
                (color.z * 1.5).min(1.0)
            } else {
                (color.z * 0.5).max(0.0)
            };
        }

        // Apply contrast boost
        if self.color_adjustments.contrast_boost != 1.0 {
            *color = glam::Vec3::lerp(
                glam::Vec3::new(0.5, 0.5, 0.5),
                *color,
                self.color_adjustments.contrast_boost
            );
        }

        // Apply brightness adjustment
        if self.color_adjustments.brightness_adjustment != 0.0 {
            *color = (*color + glam::Vec3::splat(self.color_adjustments.brightness_adjustment))
                .clamp(glam::Vec3::ZERO, glam::Vec3::ONE);
        }
    }

    fn apply_color_matrix(&self, color: &glam::Vec3, matrix: &[[f32; 3]; 3]) -> glam::Vec3 {
        glam::Vec3::new(
            color.x * matrix[0][0] + color.y * matrix[0][1] + color.z * matrix[0][2],
            color.x * matrix[1][0] + color.y * matrix[1][1] + color.z * matrix[1][2],
            color.x * matrix[2][0] + color.y * matrix[2][1] + color.z * matrix[2][2],
        ).clamp(glam::Vec3::ZERO, glam::Vec3::ONE)
    }

    /// Add accessibility feedback
    pub fn add_feedback(&mut self, message: String, feedback_type: FeedbackType, priority: FeedbackPriority) {
        let feedback = AccessibilityFeedback {
            message: message.clone(),
            feedback_type: feedback_type.clone(),
            timestamp: Instant::now(),
            duration: self.config.visual_feedback_duration,
            priority: priority.clone(),
        };

        self.feedback_history.push(feedback);

        // Trim history to last 20 items
        if self.feedback_history.len() > 20 {
            self.feedback_history.remove(0);
        }

        // Play audio cue if enabled
        if self.config.audio_feedback {
            match priority {
                FeedbackPriority::Critical => self.audio_cues.play_cue("error"),
                FeedbackPriority::High => self.audio_cues.play_cue("warning"),
                FeedbackPriority::Medium => self.audio_cues.play_cue("info"),
                FeedbackPriority::Low => self.audio_cues.play_cue("subtle"),
            }
        }

        // Provide screen reader output if enabled
        if self.config.screen_reader_mode {
            println!("[SCREEN_READER] {}: {}",
                match priority {
                    FeedbackPriority::Critical => "CRITICAL",
                    FeedbackPriority::High => "IMPORTANT",
                    FeedbackPriority::Medium => "INFO",
                    FeedbackPriority::Low => "NOTICE",
                },
                message
            );
        }
    }

    /// Toggle high contrast mode
    pub fn toggle_high_contrast(&mut self) {
        self.config.high_contrast_mode = !self.config.high_contrast_mode;
        self.add_feedback(
            format!("High contrast: {}", if self.config.high_contrast_mode { "ON" } else { "OFF" }),
            FeedbackType::Combined,
            FeedbackPriority::Medium
        );
    }

    /// Cycle through color blind support modes
    pub fn cycle_color_blind_support(&mut self) {
        self.config.color_blind_support = match self.config.color_blind_support {
            ColorBlindMode::None => ColorBlindMode::Protanopia,
            ColorBlindMode::Protanopia => ColorBlindMode::Deuteranopia,
            ColorBlindMode::Deuteranopia => ColorBlindMode::Tritanopia,
            ColorBlindMode::Tritanopia => ColorBlindMode::Monochrome,
            ColorBlindMode::Monochrome => ColorBlindMode::None,
        };

        self.color_adjustments.current_mode = self.config.color_blind_support.clone();

        let mode_name = match self.config.color_blind_support {
            ColorBlindMode::None => "None",
            ColorBlindMode::Protanopia => "Protanopia (red-weak)",
            ColorBlindMode::Deuteranopia => "Deuteranopia (green-weak)",
            ColorBlindMode::Tritanopia => "Tritanopia (blue-weak)",
            ColorBlindMode::Monochrome => "Monochrome",
        };

        self.add_feedback(
            format!("Color blind support: {}", mode_name),
            FeedbackType::Combined,
            FeedbackPriority::Medium
        );
    }
}

impl NavigationState {
    fn new() -> Self {
        Self {
            current_focus: None,
            focus_history: Vec::new(),
            tab_order: vec![
                "help".to_string(),
                "presets".to_string(),
                "parameters".to_string(),
                "mode_switch".to_string(),
                "volume".to_string(),
            ],
            focus_visible: true,
            navigation_mode: NavigationMode::Mixed,
        }
    }
}

impl AudioCueManager {
    fn new() -> Self {
        let mut cue_library = HashMap::new();

        // Define standard audio cues
        cue_library.insert("focus".to_string(), AudioCue {
            name: "focus".to_string(),
            frequency: 800.0,
            duration: Duration::from_millis(100),
            waveform: WaveformType::Sine,
            volume: 0.3,
        });

        cue_library.insert("error".to_string(), AudioCue {
            name: "error".to_string(),
            frequency: 200.0,
            duration: Duration::from_millis(300),
            waveform: WaveformType::Square,
            volume: 0.6,
        });

        cue_library.insert("warning".to_string(), AudioCue {
            name: "warning".to_string(),
            frequency: 400.0,
            duration: Duration::from_millis(200),
            waveform: WaveformType::Triangle,
            volume: 0.4,
        });

        cue_library.insert("info".to_string(), AudioCue {
            name: "info".to_string(),
            frequency: 600.0,
            duration: Duration::from_millis(150),
            waveform: WaveformType::Sine,
            volume: 0.3,
        });

        cue_library.insert("subtle".to_string(), AudioCue {
            name: "subtle".to_string(),
            frequency: 1000.0,
            duration: Duration::from_millis(50),
            waveform: WaveformType::Sine,
            volume: 0.2,
        });

        Self {
            enabled: false,
            volume: 0.5,
            cue_library,
            last_played: HashMap::new(),
            cooldown_duration: Duration::from_millis(100),
        }
    }

    fn play_cue(&mut self, cue_name: &str) {
        if !self.enabled {
            return;
        }

        let now = Instant::now();
        if let Some(&last_time) = self.last_played.get(cue_name) {
            if now.duration_since(last_time) < self.cooldown_duration {
                return; // Still in cooldown
            }
        }

        if let Some(_cue) = self.cue_library.get(cue_name) {
            // In a real implementation, this would generate and play the audio
            // For now, we'll just print a debug message
            #[cfg(debug_assertions)]
            println!("[AUDIO_CUE] Playing: {}", cue_name);

            self.last_played.insert(cue_name.to_string(), now);
        }
    }
}

impl ColorAdjustmentManager {
    fn new() -> Self {
        let mut adjustments = HashMap::new();

        // Color blind adjustment matrices (simplified)
        adjustments.insert(ColorBlindMode::Protanopia, ColorMatrix {
            matrix: [
                [0.567, 0.433, 0.000],
                [0.558, 0.442, 0.000],
                [0.000, 0.242, 0.758],
            ],
            description: "Protanopia (red-weak) adjustment".to_string(),
        });

        adjustments.insert(ColorBlindMode::Deuteranopia, ColorMatrix {
            matrix: [
                [0.625, 0.375, 0.000],
                [0.700, 0.300, 0.000],
                [0.000, 0.300, 0.700],
            ],
            description: "Deuteranopia (green-weak) adjustment".to_string(),
        });

        adjustments.insert(ColorBlindMode::Tritanopia, ColorMatrix {
            matrix: [
                [0.950, 0.050, 0.000],
                [0.000, 0.433, 0.567],
                [0.000, 0.475, 0.525],
            ],
            description: "Tritanopia (blue-weak) adjustment".to_string(),
        });

        adjustments.insert(ColorBlindMode::Monochrome, ColorMatrix {
            matrix: [
                [0.299, 0.587, 0.114],
                [0.299, 0.587, 0.114],
                [0.299, 0.587, 0.114],
            ],
            description: "Monochrome adjustment".to_string(),
        });

        Self {
            adjustments,
            current_mode: ColorBlindMode::None,
            contrast_boost: 1.0,
            brightness_adjustment: 0.0,
        }
    }
}

impl Default for AccessibilityManager {
    fn default() -> Self {
        Self::new()
    }
}