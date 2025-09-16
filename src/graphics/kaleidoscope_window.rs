use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use minifb::{Key, Window, WindowOptions};
use glam::Vec2;
use std::time::Instant;

use crate::audio::AudioProcessor;
use super::effects::{EffectParams, VisualMode};
use super::input_controller::{InputController, InputAction};
use super::hud_overlay::{HUDOverlay, MessageType};
use super::preset_manager::PresetManager;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub struct KaleidoscopeWindow {
    window: Window,
    buffer: Vec<u32>,
    #[allow(dead_code)]
    mode: String,
    effect_params: EffectParams,
    start_time: Instant,
    // Enhanced UX components
    input_controller: InputController,
    hud_overlay: HUDOverlay,
    preset_manager: PresetManager,
    show_hud: bool,
    last_frame_time: Instant,
}

impl KaleidoscopeWindow {
    pub fn new(mode: String) -> Result<Self> {
        let mut window = Window::new(
            "RetroView - Kaleidoscope Visualizer",
            WIDTH,
            HEIGHT,
            WindowOptions::default(),
        )?;

        // Limit to max 60 fps update rate
        window.set_target_fps(60);

        Ok(Self {
            window,
            buffer: vec![0; WIDTH * HEIGHT],
            mode,
            effect_params: EffectParams::new(),
            start_time: Instant::now(),
            input_controller: InputController::new(),
            hud_overlay: HUDOverlay::new(),
            preset_manager: PresetManager::new(Some("presets".to_string())),
            show_hud: true,
            last_frame_time: Instant::now(),
        })
    }

    pub async fn run(&mut self, audio_processor: Arc<Mutex<AudioProcessor>>) -> Result<()> {
        let audio_proc_for_controls = Arc::clone(&audio_processor);

        // Enhanced startup with constructivist design messaging
        println!("🎆 RetroView - Enhanced Interactive Visualizer");
        println!("✨ Features: Constructivist UI • Strategic Red Accents • Preset System");
        println!("Press H for help, TAB for presets, or start visualizing!");

        // Initialize with welcome messages
        self.hud_overlay.add_feedback(
            "Welcome to RetroView Enhanced!".to_string(),
            MessageType::Success
        );
        self.hud_overlay.add_feedback(
            "Press H for help, TAB for presets".to_string(),
            MessageType::Info
        );

        while self.window.is_open() {
            let now = Instant::now();
            let delta_time = now.duration_since(self.last_frame_time).as_secs_f32();
            self.last_frame_time = now;

            // Enhanced input handling with controller abstraction
            if let Err(e) = self.handle_enhanced_input(&audio_proc_for_controls).await {
                eprintln!("Input handling error: {}", e);
            }

            // Check for exit condition
            if self.input_controller.was_action_recent(
                InputAction::Exit,
                std::time::Duration::from_millis(100)
            ) {
                break;
            }

            // Get audio data
            let audio_data = if let Ok(processor) = audio_processor.try_lock() {
                processor.get_frequency_data()
            } else {
                None
            };

            // Update systems
            let elapsed = self.start_time.elapsed().as_secs_f32();
            self.effect_params.update(elapsed);
            self.hud_overlay.update(delta_time);

            // Render visual effects
            self.render(audio_data.as_deref(), elapsed);

            // Render HUD overlay if enabled
            if self.show_hud {
                self.hud_overlay.render_to_buffer(&mut self.buffer, WIDTH, HEIGHT);
            }

            // Update window
            self.window
                .update_with_buffer(&self.buffer, WIDTH, HEIGHT)?;

            // Small async yield
            tokio::task::yield_now().await;
        }

        Ok(())
    }

    async fn handle_enhanced_input(&mut self, audio_processor: &Arc<Mutex<AudioProcessor>>) -> Result<()> {
        // Process input through controller abstraction
        let actions = self.input_controller.process_input(&self.window);

        for action in actions {
            match action {
                InputAction::ToggleAutoRotate => {
                    self.effect_params.toggle_auto_rotate();
                    let status = if self.effect_params.auto_rotate { "ON" } else { "OFF" };
                    self.hud_overlay.add_feedback(
                        format!("Auto-rotate: {}", status),
                        MessageType::Action
                    );
                    self.hud_overlay.update_parameter(
                        "Auto Rotate",
                        if self.effect_params.auto_rotate { 1.0 } else { 0.0 },
                        0.0, 1.0,
                        Some(status.to_string())
                    );
                },
                InputAction::IncreaseSpeed => {
                    self.effect_params.increase_speed();
                    self.hud_overlay.update_parameter(
                        "Speed", self.effect_params.rotation_speed, 0.1, 5.0, None
                    );
                },
                InputAction::DecreaseSpeed => {
                    self.effect_params.decrease_speed();
                    self.hud_overlay.update_parameter(
                        "Speed", self.effect_params.rotation_speed, 0.1, 5.0, None
                    );
                },
                InputAction::IncreaseSegments => {
                    self.effect_params.increase_segments();
                    self.hud_overlay.update_parameter(
                        "Segments", self.effect_params.kaleidoscope_segments, 3.0, 12.0, None
                    );
                },
                InputAction::DecreaseSegments => {
                    self.effect_params.decrease_segments();
                    self.hud_overlay.update_parameter(
                        "Segments", self.effect_params.kaleidoscope_segments, 3.0, 12.0, None
                    );
                },
                InputAction::IncreaseVolume => {
                    self.effect_params.increase_volume();
                    self.hud_overlay.update_parameter(
                        "Volume", self.effect_params.volume, 0.0, 2.0, None
                    );
                },
                InputAction::DecreaseVolume => {
                    self.effect_params.decrease_volume();
                    self.hud_overlay.update_parameter(
                        "Volume", self.effect_params.volume, 0.0, 2.0, None
                    );
                },
                InputAction::TogglePlayback => {
                    if let Ok(processor) = audio_processor.try_lock() {
                        if let Err(e) = processor.toggle_playback() {
                            self.hud_overlay.add_feedback(
                                format!("Playback error: {}", e),
                                MessageType::Error
                            );
                        } else {
                            self.hud_overlay.add_feedback(
                                "Playback toggled".to_string(),
                                MessageType::Success
                            );
                        }
                    }
                },
                InputAction::SwitchMode => {
                    self.effect_params.next_mode();
                    self.hud_overlay.add_feedback(
                        format!("Switched to {} mode", self.effect_params.mode.name()),
                        MessageType::Info
                    );
                },
                InputAction::ToggleTextEdit => {
                    self.effect_params.toggle_text_editing();
                    self.input_controller.set_text_editing_mode(self.effect_params.text_editing);

                    if self.effect_params.text_editing {
                        self.hud_overlay.add_feedback(
                            format!("Text editing: '{}' | Type to edit, ENTER to finish",
                                   self.effect_params.text_input),
                            MessageType::Info
                        );
                    } else {
                        self.hud_overlay.add_feedback(
                            format!("Text: '{}'", self.effect_params.text_input),
                            MessageType::Success
                        );
                    }
                },
                InputAction::TextInput(ch) => {
                    self.effect_params.add_char(ch);
                },
                InputAction::TextBackspace => {
                    self.effect_params.backspace();
                },
                InputAction::TextMoveCursorLeft => {
                    self.effect_params.move_cursor_left();
                },
                InputAction::TextMoveCursorRight => {
                    self.effect_params.move_cursor_right();
                },
                InputAction::TextConfirm => {
                    self.effect_params.text_editing = false;
                    self.input_controller.set_text_editing_mode(false);
                    self.hud_overlay.add_feedback(
                        format!("Text confirmed: '{}'", self.effect_params.text_input),
                        MessageType::Success
                    );
                },
                InputAction::Randomize => {
                    self.effect_params.randomize();
                    self.hud_overlay.add_feedback(
                        "Parameters randomized!".to_string(),
                        MessageType::Action
                    );
                    // Update all parameter displays
                    self.hud_overlay.update_parameter(
                        "Speed", self.effect_params.rotation_speed, 0.1, 5.0, None
                    );
                    self.hud_overlay.update_parameter(
                        "Segments", self.effect_params.kaleidoscope_segments, 3.0, 12.0, None
                    );
                },
                InputAction::ShowHelp => {
                    let help_text = self.input_controller.get_help_text();
                    self.hud_overlay.show_help(help_text);
                    self.input_controller.set_help_visible(true);
                },
                InputAction::HideHelp => {
                    self.hud_overlay.hide_help();
                    self.input_controller.set_help_visible(false);
                },
                InputAction::NextPreset => {
                    if let Some(preset_name) = self.preset_manager.get_next_preset() {
                        if let Err(e) = self.preset_manager.apply_preset(&preset_name, &mut self.effect_params) {
                            self.hud_overlay.add_feedback(
                                format!("Preset error: {}", e),
                                MessageType::Error
                            );
                        } else {
                            self.hud_overlay.add_feedback(
                                format!("Preset: {}", preset_name),
                                MessageType::Success
                            );
                        }
                    }
                },
                InputAction::PreviousPreset => {
                    if let Some(preset_name) = self.preset_manager.get_previous_preset() {
                        if let Err(e) = self.preset_manager.apply_preset(&preset_name, &mut self.effect_params) {
                            self.hud_overlay.add_feedback(
                                format!("Preset error: {}", e),
                                MessageType::Error
                            );
                        } else {
                            self.hud_overlay.add_feedback(
                                format!("Preset: {}", preset_name),
                                MessageType::Success
                            );
                        }
                    }
                },
                InputAction::SavePreset => {
                    let preset_name = format!("User_{}", chrono::Utc::now().timestamp());
                    if let Err(e) = self.preset_manager.save_current_as_preset(
                        preset_name.clone(),
                        "User-created preset".to_string(),
                        &self.effect_params,
                        vec!["user".to_string()]
                    ) {
                        self.hud_overlay.add_feedback(
                            format!("Save error: {}", e),
                            MessageType::Error
                        );
                    } else {
                        self.hud_overlay.add_feedback(
                            format!("Saved preset: {}", preset_name),
                            MessageType::Success
                        );
                    }
                },
                InputAction::Exit => {
                    // Exit will be handled by the main loop
                },
                _ => {
                    // Other actions can be implemented as needed
                }
            }
        }

        Ok(())
    }

    // Legacy input handler for fallback (simplified)
    #[allow(dead_code)]
    async fn handle_input_legacy(&mut self, audio_processor: &Arc<Mutex<AudioProcessor>>) {
        // Basic controls (legacy fallback)
        if self.window.is_key_pressed(Key::Space, minifb::KeyRepeat::No) {
            self.effect_params.toggle_auto_rotate();
            println!("Auto-rotate: {}", if self.effect_params.auto_rotate { "ON" } else { "OFF" });
        }
        if self.window.is_key_down(Key::Up) {
            self.effect_params.increase_speed();
        }
        if self.window.is_key_down(Key::Down) {
            self.effect_params.decrease_speed();
        }
        if self.window.is_key_down(Key::Left) {
            self.effect_params.decrease_segments();
        }
        if self.window.is_key_down(Key::Right) {
            self.effect_params.increase_segments();
        }

        // Volume controls
        if self.window.is_key_down(Key::Equal) {
            self.effect_params.increase_volume();
        }
        if self.window.is_key_down(Key::Minus) {
            self.effect_params.decrease_volume();
        }

        // Audio playback control
        if self.window.is_key_pressed(Key::P, minifb::KeyRepeat::No) {
            if let Ok(processor) = audio_processor.try_lock() {
                if let Err(e) = processor.toggle_playback() {
                    eprintln!("Playback control error: {}", e);
                }
            }
        }

        // Mode switching
        if self.window.is_key_pressed(Key::S, minifb::KeyRepeat::No) {
            self.effect_params.next_mode();
            println!("🔄 Switched to {} mode", self.effect_params.mode.name());
        }

        // Text mode entry and editing
        if self.window.is_key_pressed(Key::T, minifb::KeyRepeat::No) {
            self.effect_params.toggle_text_editing();
            if self.effect_params.text_editing {
                println!("📝 Text editing mode: '{}' | Type to edit, ENTER to finish", self.effect_params.text_input);
            } else {
                println!("📝 Text mode: '{}'", self.effect_params.text_input);
            }
        }

        // Handle text input when in text editing mode
        if self.effect_params.text_editing {
            self.handle_text_input();
        }

        // Randomize
        if self.window.is_key_pressed(Key::R, minifb::KeyRepeat::No) {
            self.effect_params.randomize();
            println!("🎲 Randomized parameters!");
        }
    }

    fn handle_text_input(&mut self) {
        // Exit text editing mode
        if self.window.is_key_pressed(Key::Enter, minifb::KeyRepeat::No) {
            self.effect_params.text_editing = false;
            println!("📝 Text editing finished: '{}'", self.effect_params.text_input);
            return;
        }

        // Backspace
        if self.window.is_key_pressed(Key::Backspace, minifb::KeyRepeat::No) {
            self.effect_params.backspace();
        }

        // Cursor movement
        if self.window.is_key_pressed(Key::Left, minifb::KeyRepeat::No) {
            self.effect_params.move_cursor_left();
        }
        if self.window.is_key_pressed(Key::Right, minifb::KeyRepeat::No) {
            self.effect_params.move_cursor_right();
        }

        // Character input (simplified mapping)
        self.handle_character_input();
    }

    fn handle_character_input(&mut self) {
        // Map common keys to characters
        let key_chars = [
            (Key::A, 'A'), (Key::B, 'B'), (Key::C, 'C'), (Key::D, 'D'), (Key::E, 'E'),
            (Key::F, 'F'), (Key::G, 'G'), (Key::H, 'H'), (Key::I, 'I'), (Key::J, 'J'),
            (Key::K, 'K'), (Key::L, 'L'), (Key::M, 'M'), (Key::N, 'N'), (Key::O, 'O'),
            (Key::P, 'P'), (Key::Q, 'Q'), (Key::R, 'R'), (Key::S, 'S'), (Key::T, 'T'),
            (Key::U, 'U'), (Key::V, 'V'), (Key::W, 'W'), (Key::X, 'X'), (Key::Y, 'Y'),
            (Key::Z, 'Z'), (Key::Space, ' '),
            (Key::Key0, '0'), (Key::Key1, '1'), (Key::Key2, '2'), (Key::Key3, '3'),
            (Key::Key4, '4'), (Key::Key5, '5'), (Key::Key6, '6'), (Key::Key7, '7'),
            (Key::Key8, '8'), (Key::Key9, '9'),
        ];

        for (key, ch) in &key_chars {
            if self.window.is_key_pressed(*key, minifb::KeyRepeat::No) {
                self.effect_params.add_char(*ch);
                break;
            }
        }
    }

    fn render(&mut self, audio_data: Option<&[f32]>, time: f32) {
        match self.effect_params.mode.clone() {
            VisualMode::Kaleidoscope => self.render_kaleidoscope(audio_data, time),
            VisualMode::Tunnel => self.render_tunnel(audio_data, time),
            VisualMode::Plasma => self.render_plasma(audio_data, time),
            VisualMode::Text(text) => self.render_text(&text, audio_data, time),
        }
    }

    fn render_kaleidoscope(&mut self, audio_data: Option<&[f32]>, time: f32) {
        let params = self.effect_params.as_array();
        let rotation = params[0];
        let segments = params[1] as i32;
        let zoom = params[2];

        // Audio reactive parameters with volume control
        let volume = self.effect_params.volume;
        let (bass, mid, high) = if let Some(data) = audio_data {
            let bass = data.iter().take(8).sum::<f32>() / 8.0;
            let mid = data.iter().skip(16).take(16).sum::<f32>() / 16.0;
            let high = data.iter().skip(40).take(16).sum::<f32>() / 16.0;
            (bass * 2.0 * volume, mid * 1.5 * volume, high * 3.0 * volume)
        } else {
            (0.5 * volume, 0.3 * volume, 0.2 * volume)
        };

        for (i, pixel) in self.buffer.iter_mut().enumerate() {
            let x = (i % WIDTH) as f32;
            let y = (i / WIDTH) as f32;

            // Normalize coordinates to [-1, 1]
            let mut uv = Vec2::new(
                (x / WIDTH as f32 - 0.5) * 2.0,
                (y / HEIGHT as f32 - 0.5) * 2.0,
            );

            // Apply aspect ratio correction
            uv.x *= WIDTH as f32 / HEIGHT as f32;

            // Apply zoom with bass reaction
            uv /= zoom + bass * 0.3;

            // Apply rotation
            let total_rotation = rotation + mid * 0.5;
            let cos_r = total_rotation.cos();
            let sin_r = total_rotation.sin();
            let rotated_uv = Vec2::new(
                uv.x * cos_r - uv.y * sin_r,
                uv.x * sin_r + uv.y * cos_r,
            );

            // Kaleidoscope effect with audio-reactive segments
            let angle = rotated_uv.y.atan2(rotated_uv.x);
            let radius = rotated_uv.length();

            let dynamic_segments = segments + (bass * 4.0) as i32;
            let slice_angle = 2.0 * std::f32::consts::PI / dynamic_segments.max(3) as f32;
            let folded_angle = ((angle % slice_angle) - slice_angle * 0.5).abs();

            let kaleid_uv = Vec2::new(
                folded_angle.cos() * radius,
                folded_angle.sin() * radius,
            );

            // Create multiple pattern layers
            let pattern1 = (kaleid_uv.x * 10.0 + time * 2.0 + high * 5.0).sin() * 0.5 + 0.5;
            let pattern2 = (kaleid_uv.y * 8.0 + time * 1.5 + mid * 3.0).sin() * 0.5 + 0.5;
            let pattern3 = (radius * 15.0 - time * 3.0 + bass * 10.0).sin() * 0.5 + 0.5;

            // Audio-reactive tunnel distortion
            let tunnel_depth = 1.0 / (radius + 0.1) + time * 0.5;
            let tunnel_rings = (tunnel_depth * 20.0 + high * 10.0).sin() * 0.3 + 0.7;

            let intensity = ((pattern1 * pattern2 + pattern3) * tunnel_rings) * 0.5;

            // Dynamic color cycling with audio
            let hue = folded_angle + time * 0.1 + high * 0.3;
            let saturation = 0.8 + mid * 0.2;
            let brightness = intensity * (0.6 + bass * 0.4);

            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), saturation, brightness);

            // Pack RGB into u32
            let r = (color.x.clamp(0.0, 1.0) * 255.0) as u32;
            let g = (color.y.clamp(0.0, 1.0) * 255.0) as u32;
            let b = (color.z.clamp(0.0, 1.0) * 255.0) as u32;
            *pixel = (r << 16) | (g << 8) | b;
        }
    }

    fn render_tunnel(&mut self, audio_data: Option<&[f32]>, time: f32) {
        let volume = self.effect_params.volume;
        let (bass, mid, high) = if let Some(data) = audio_data {
            let bass = data.iter().take(8).sum::<f32>() / 8.0;
            let mid = data.iter().skip(16).take(16).sum::<f32>() / 16.0;
            let high = data.iter().skip(40).take(16).sum::<f32>() / 16.0;
            (bass * 3.0 * volume, mid * 2.0 * volume, high * 4.0 * volume)
        } else {
            (0.3 * volume, 0.2 * volume, 0.1 * volume)
        };

        for (i, pixel) in self.buffer.iter_mut().enumerate() {
            let x = (i % WIDTH) as f32;
            let y = (i / WIDTH) as f32;

            let uv = Vec2::new(
                (x / WIDTH as f32 - 0.5) * 2.0,
                (y / HEIGHT as f32 - 0.5) * 2.0,
            );

            let radius = uv.length();
            let angle = uv.y.atan2(uv.x);

            // Audio-reactive tunnel depth
            let depth = 1.0 / (radius + 0.1) + time * (1.0 + bass);
            let spiral = angle + depth * 0.5 + mid * 2.0;

            // Multiple tunnel rings with audio reaction
            let rings = (depth * 30.0 + high * 20.0).sin() * 0.5 + 0.5;
            let spirals = (spiral * 8.0 + bass * 10.0).sin() * 0.5 + 0.5;

            let tunnel_pattern = rings * spirals;
            let intensity = tunnel_pattern / (1.0 + radius * radius * 2.0);

            // Center glow with bass reaction
            let center_glow = (-radius * radius * 4.0).exp() * bass;
            let final_intensity = intensity + center_glow;

            let hue = depth * 0.1 + time * 0.05 + high * 0.2;
            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), 0.9, final_intensity);

            let r = (color.x.clamp(0.0, 1.0) * 255.0) as u32;
            let g = (color.y.clamp(0.0, 1.0) * 255.0) as u32;
            let b = (color.z.clamp(0.0, 1.0) * 255.0) as u32;
            *pixel = (r << 16) | (g << 8) | b;
        }
    }

    fn render_plasma(&mut self, audio_data: Option<&[f32]>, time: f32) {
        let volume = self.effect_params.volume;
        let (bass, mid, high) = if let Some(data) = audio_data {
            let bass = data.iter().take(8).sum::<f32>() / 8.0;
            let mid = data.iter().skip(16).take(16).sum::<f32>() / 16.0;
            let high = data.iter().skip(40).take(16).sum::<f32>() / 16.0;
            (bass * 2.0 * volume, mid * 1.5 * volume, high * 3.0 * volume)
        } else {
            (0.4 * volume, 0.3 * volume, 0.2 * volume)
        };

        for (i, pixel) in self.buffer.iter_mut().enumerate() {
            let x = (i % WIDTH) as f32;
            let y = (i / WIDTH) as f32;

            let uv = Vec2::new(x / WIDTH as f32, y / HEIGHT as f32);

            // Classic plasma with audio modulation
            let plasma1 = (uv.x * 10.0 + time + bass * 5.0).sin();
            let plasma2 = ((uv.x * uv.x + uv.y * uv.y) * 50.0 + time * 2.0 + mid * 10.0).sin();
            let plasma3 = (uv.y * 8.0 + time * 1.5 + high * 3.0).sin();

            // Audio-reactive distortion
            let distort_x = (uv.y * 5.0 + mid * 10.0).sin() * high * 0.1;
            let distort_y = (uv.x * 5.0 + bass * 8.0).cos() * mid * 0.1;
            let distorted_uv = uv + Vec2::new(distort_x, distort_y);

            let plasma4 = (distorted_uv.x * 15.0 + distorted_uv.y * 15.0 + time * 1.8).sin();

            let plasma_value = (plasma1 + plasma2 + plasma3 + plasma4) / 4.0;
            let intensity = plasma_value * 0.5 + 0.5;

            // Pulsing effect with overall audio level
            let overall_level = (bass + mid + high) / 3.0;
            let pulse = (time * 10.0).sin() * overall_level * 0.2;
            let final_intensity = intensity * (1.0 + pulse);

            let hue = plasma_value + time * 0.1 + high * 0.2;
            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), 0.8, final_intensity);

            let r = (color.x.clamp(0.0, 1.0) * 255.0) as u32;
            let g = (color.y.clamp(0.0, 1.0) * 255.0) as u32;
            let b = (color.z.clamp(0.0, 1.0) * 255.0) as u32;
            *pixel = (r << 16) | (g << 8) | b;
        }
    }

    fn render_text(&mut self, text: &str, audio_data: Option<&[f32]>, time: f32) {
        // Audio reactive parameters with volume control
        let volume = self.effect_params.volume;
        let (bass, mid, high) = if let Some(data) = audio_data {
            let bass = data.iter().take(8).sum::<f32>() / 8.0;
            let mid = data.iter().skip(16).take(16).sum::<f32>() / 16.0;
            let high = data.iter().skip(40).take(16).sum::<f32>() / 16.0;
            (bass * 2.0 * volume, mid * 1.5 * volume, high * 3.0 * volume)
        } else {
            (0.5 * volume, 0.3 * volume, 0.2 * volume)
        };

        for (i, pixel) in self.buffer.iter_mut().enumerate() {
            let x = (i % WIDTH) as f32;
            let y = (i / WIDTH) as f32;

            // Normalize coordinates
            let uv = Vec2::new(
                (x / WIDTH as f32 - 0.5) * 2.0,
                (y / HEIGHT as f32 - 0.5) * 2.0,
            );

            // Create psychedelic text field
            let text_scale = 8.0 + bass * 4.0;
            let char_width = WIDTH as f32 / text.len().max(1) as f32;

            // Simple character index based on x position
            let char_index = ((x / char_width) as usize).min(text.len().saturating_sub(1));
            let char_ascii = text.chars().nth(char_index).unwrap_or(' ') as u32;

            // Create bitmap-style patterns for each character
            let pattern = create_char_pattern(char_ascii, uv.x * text_scale, uv.y * text_scale);

            // Audio-reactive distortion
            let distort = (uv.x * 5.0 + time + mid * 3.0).sin() * high * 0.3;
            let warped_pattern = pattern + distort;

            // Color cycling with audio
            let hue = time * 0.2 + bass * 0.5 + char_ascii as f32 * 0.1;
            let saturation = 0.8 + mid * 0.2;
            let brightness = warped_pattern.abs() * (0.7 + high * 0.3);

            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), saturation, brightness);

            let r = (color.x.clamp(0.0, 1.0) * 255.0) as u32;
            let g = (color.y.clamp(0.0, 1.0) * 255.0) as u32;
            let b = (color.z.clamp(0.0, 1.0) * 255.0) as u32;
            *pixel = (r << 16) | (g << 8) | b;
        }
    }
}

fn create_char_pattern(ascii: u32, x: f32, y: f32) -> f32 {
    // Simple procedural character patterns
    let char_seed = ascii as f32;
    let pattern1 = (x * 2.0 + char_seed).sin();
    let pattern2 = (y * 3.0 + char_seed * 0.5).cos();
    let pattern3 = ((x * x + y * y) * 10.0 + char_seed).sin();

    (pattern1 + pattern2 + pattern3) / 3.0
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> glam::Vec3 {
    let h = h / (2.0 * std::f32::consts::PI) * 6.0; // Convert to 0-6 range
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;

    let (r, g, b) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    glam::Vec3::new(r + m, g + m, b + m)
}