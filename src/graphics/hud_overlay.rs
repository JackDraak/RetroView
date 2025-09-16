use std::time::{Duration, Instant};
use glam::{Vec2, Vec3};

/// Constructivist HUD design with geometric elements and strategic red accents
#[derive(Debug, Clone)]
pub struct HUDOverlay {
    pub elements: Vec<HUDElement>,
    pub feedback_messages: Vec<FeedbackMessage>,
    pub help_panel: HelpPanel,
    pub parameter_display: ParameterDisplay,
    pub enabled: bool,
    pub opacity: f32,
    pub fade_timer: Option<Instant>,
}

#[derive(Debug, Clone)]
pub struct HUDElement {
    pub position: Vec2,
    pub size: Vec2,
    pub element_type: HUDElementType,
    pub visible: bool,
    pub color: Vec3,
    pub opacity: f32,
    pub animation_state: AnimationState,
}

#[derive(Debug, Clone)]
pub enum HUDElementType {
    // Primary action indicators (red accent category)
    ActionIndicator { action_name: String, active: bool },

    // Parameter controls with geometric design
    ParameterBar {
        name: String,
        value: f32,
        min: f32,
        max: f32,
        recently_changed: bool
    },

    // Status indicators
    StatusIcon { icon_type: StatusIconType, state: bool },

    // Text elements with clean typography
    TextLabel { text: String, font_size: f32 },

    // Geometric shapes for visual hierarchy
    Rectangle { filled: bool, border_width: f32 },
    Circle { radius: f32, filled: bool },
    Line { end_position: Vec2, width: f32 },
}

#[derive(Debug, Clone)]
pub enum StatusIconType {
    AudioPlayback,
    AutoRotation,
    TextEditing,
    HelpVisible,
    VolumeLevel,
}

#[derive(Debug, Clone)]
pub struct AnimationState {
    pub start_time: Instant,
    pub duration: Duration,
    pub animation_type: AnimationType,
    pub completed: bool,
}

#[derive(Debug, Clone)]
pub enum AnimationType {
    FadeIn,
    FadeOut,
    SlideIn { direction: Vec2 },
    SlideOut { direction: Vec2 },
    Pulse { frequency: f32 },
    HighlightFlash,
    ParameterChange,
}

#[derive(Debug, Clone)]
pub struct FeedbackMessage {
    pub text: String,
    pub position: Vec2,
    pub color: Vec3,
    pub created_time: Instant,
    pub duration: Duration,
    pub message_type: MessageType,
}

#[derive(Debug, Clone)]
pub enum MessageType {
    Success,   // Green accent
    Warning,   // Yellow accent
    Error,     // Red accent (primary)
    Info,      // Blue accent
    Action,    // White/gray
}

#[derive(Debug, Clone)]
pub struct HelpPanel {
    pub visible: bool,
    pub position: Vec2,
    pub size: Vec2,
    pub content_lines: Vec<String>,
    pub background_opacity: f32,
    pub animation_state: Option<AnimationState>,
}

#[derive(Debug, Clone)]
pub struct ParameterDisplay {
    pub visible: bool,
    pub position: Vec2,
    pub parameters: Vec<ParameterInfo>,
    pub compact_mode: bool,
    pub auto_hide_timer: Option<Instant>,
}

#[derive(Debug, Clone)]
pub struct ParameterInfo {
    pub name: String,
    pub value: f32,
    pub display_value: String,
    pub min: f32,
    pub max: f32,
    pub recently_changed: bool,
    pub change_timestamp: Option<Instant>,
}

impl HUDOverlay {
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
            feedback_messages: Vec::new(),
            help_panel: HelpPanel::new(),
            parameter_display: ParameterDisplay::new(),
            enabled: true,
            opacity: 0.9,
            fade_timer: None,
        }
    }

    /// Update HUD state and animations
    pub fn update(&mut self, _delta_time: f32) {
        let now = Instant::now();

        // Update element animations
        for i in 0..self.elements.len() {
            let now = Instant::now();
            let animation = &mut self.elements[i].animation_state;

            if animation.completed {
                continue;
            }

            let elapsed = now.duration_since(animation.start_time);
            let progress = (elapsed.as_secs_f32() / animation.duration.as_secs_f32()).min(1.0);

            match animation.animation_type {
                AnimationType::FadeIn => {
                    self.elements[i].opacity = progress;
                },
                AnimationType::FadeOut => {
                    self.elements[i].opacity = 1.0 - progress;
                },
                AnimationType::Pulse { frequency } => {
                    let pulse = (now.elapsed().as_secs_f32() * frequency * 2.0 * std::f32::consts::PI).sin();
                    self.elements[i].opacity = 0.5 + 0.5 * pulse;
                },
                AnimationType::HighlightFlash => {
                    // Flash between normal and red accent
                    let flash = (progress * 4.0 * std::f32::consts::PI).sin().abs();
                    self.elements[i].color = Vec3::lerp(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 0.2, 0.2), flash);
                },
                AnimationType::ParameterChange => {
                    // Brief highlight when parameter changes
                    let highlight = (1.0 - progress) * 0.5;
                    self.elements[i].color = Vec3::new(1.0, 1.0 - highlight, 1.0 - highlight);
                },
                _ => {},
            }

            if progress >= 1.0 {
                self.elements[i].animation_state.completed = true;
            }
        }

        // Update help panel animation
        if let Some(ref mut animation) = self.help_panel.animation_state {
            if now >= animation.start_time + animation.duration {
                animation.completed = true;
                self.help_panel.animation_state = None;
            }
        }

        // Clean up expired feedback messages
        self.feedback_messages.retain(|msg| {
            now.duration_since(msg.created_time) < msg.duration
        });

        // Update parameter display auto-hide
        if let Some(hide_time) = self.parameter_display.auto_hide_timer {
            if now >= hide_time {
                self.parameter_display.visible = false;
                self.parameter_display.auto_hide_timer = None;
            }
        }

        // Update parameter change highlights
        for param in &mut self.parameter_display.parameters {
            if let Some(change_time) = param.change_timestamp {
                if now.duration_since(change_time) > Duration::from_secs(2) {
                    param.recently_changed = false;
                    param.change_timestamp = None;
                }
            }
        }
    }


    /// Add feedback message with constructivist styling
    pub fn add_feedback(&mut self, text: String, message_type: MessageType) {
        let color = match message_type {
            MessageType::Success => Vec3::new(0.2, 0.8, 0.2),
            MessageType::Warning => Vec3::new(0.9, 0.7, 0.1),
            MessageType::Error => Vec3::new(1.0, 0.2, 0.2),    // Strategic red accent
            MessageType::Info => Vec3::new(0.3, 0.6, 0.9),
            MessageType::Action => Vec3::new(0.9, 0.9, 0.9),
        };

        let message = FeedbackMessage {
            text,
            position: Vec2::new(20.0, 50.0 + (self.feedback_messages.len() as f32 * 25.0)),
            color,
            created_time: Instant::now(),
            duration: Duration::from_secs(3),
            message_type,
        };

        self.feedback_messages.push(message);

        // Keep only the last 5 messages
        if self.feedback_messages.len() > 5 {
            self.feedback_messages.remove(0);
        }
    }

    /// Update parameter display with new values
    pub fn update_parameter(&mut self, name: &str, value: f32, min: f32, max: f32, display_value: Option<String>) {
        let display_val = display_value.unwrap_or_else(|| format!("{:.2}", value));

        // Find existing parameter or create new one
        if let Some(param) = self.parameter_display.parameters.iter_mut().find(|p| p.name == name) {
            if (param.value - value).abs() > 0.001 {
                param.recently_changed = true;
                param.change_timestamp = Some(Instant::now());
            }
            param.value = value;
            param.display_value = display_val;
            param.min = min;
            param.max = max;
        } else {
            self.parameter_display.parameters.push(ParameterInfo {
                name: name.to_string(),
                value,
                display_value: display_val,
                min,
                max,
                recently_changed: true,
                change_timestamp: Some(Instant::now()),
            });
        }

        // Show parameter display and reset auto-hide timer
        self.parameter_display.visible = true;
        self.parameter_display.auto_hide_timer = Some(
            Instant::now() + Duration::from_secs(5)
        );
    }

    /// Show help panel with slide-in animation
    pub fn show_help(&mut self, content: Vec<String>) {
        self.help_panel.content_lines = content;
        self.help_panel.visible = true;
        self.help_panel.animation_state = Some(AnimationState {
            start_time: Instant::now(),
            duration: Duration::from_millis(300),
            animation_type: AnimationType::SlideIn {
                direction: Vec2::new(-1.0, 0.0)
            },
            completed: false,
        });
    }

    /// Hide help panel with slide-out animation
    pub fn hide_help(&mut self) {
        if self.help_panel.visible {
            self.help_panel.animation_state = Some(AnimationState {
                start_time: Instant::now(),
                duration: Duration::from_millis(200),
                animation_type: AnimationType::SlideOut {
                    direction: Vec2::new(-1.0, 0.0)
                },
                completed: false,
            });
        }
    }

    /// Create action indicator element
    pub fn add_action_indicator(&mut self, action_name: String, position: Vec2, active: bool) {
        let color = if active {
            Vec3::new(1.0, 0.2, 0.2) // Strategic red accent for active state
        } else {
            Vec3::new(0.7, 0.7, 0.7)
        };

        let element = HUDElement {
            position,
            size: Vec2::new(120.0, 30.0),
            element_type: HUDElementType::ActionIndicator { action_name, active },
            visible: true,
            color,
            opacity: 0.8,
            animation_state: AnimationState {
                start_time: Instant::now(),
                duration: Duration::from_millis(200),
                animation_type: if active {
                    AnimationType::HighlightFlash
                } else {
                    AnimationType::FadeIn
                },
                completed: false,
            },
        };

        self.elements.push(element);
    }

    /// Create parameter bar element with constructivist design
    pub fn add_parameter_bar(&mut self, name: String, value: f32, min: f32, max: f32, position: Vec2) {
        let element = HUDElement {
            position,
            size: Vec2::new(200.0, 20.0),
            element_type: HUDElementType::ParameterBar {
                name,
                value,
                min,
                max,
                recently_changed: true
            },
            visible: true,
            color: Vec3::new(0.8, 0.8, 0.8),
            opacity: 0.9,
            animation_state: AnimationState {
                start_time: Instant::now(),
                duration: Duration::from_millis(300),
                animation_type: AnimationType::ParameterChange,
                completed: false,
            },
        };

        self.elements.push(element);
    }

    /// Render HUD to pixel buffer (simplified implementation)
    pub fn render_to_buffer(&self, buffer: &mut [u32], width: usize, height: usize) {
        if !self.enabled {
            return;
        }

        // Render feedback messages
        for (i, message) in self.feedback_messages.iter().enumerate() {
            let y_offset = i as f32 * 25.0;
            let color = self.color_to_u32(message.color);

            // Simple text rendering (placeholder - would use actual font rendering)
            self.render_text_simple(
                buffer,
                width,
                height,
                &message.text,
                Vec2::new(20.0, 50.0 + y_offset),
                color
            );
        }

        // Render parameter display if visible
        if self.parameter_display.visible {
            self.render_parameter_display(buffer, width, height);
        }

        // Render help panel if visible
        if self.help_panel.visible {
            self.render_help_panel(buffer, width, height);
        }

        // Render HUD elements
        for element in &self.elements {
            if element.visible {
                self.render_element(buffer, width, height, element);
            }
        }
    }

    fn render_parameter_display(&self, buffer: &mut [u32], width: usize, height: usize) {
        let start_y = height as f32 - 150.0;
        let _bar_height = 20.0;
        let spacing = 25.0;

        for (i, param) in self.parameter_display.parameters.iter().enumerate() {
            let y = start_y + (i as f32 * spacing);

            // Parameter name
            let name_color = if param.recently_changed {
                Vec3::new(1.0, 0.2, 0.2) // Red accent for recent changes
            } else {
                Vec3::new(0.9, 0.9, 0.9)
            };

            self.render_text_simple(
                buffer,
                width,
                height,
                &format!("{}: {}", param.name, param.display_value),
                Vec2::new(20.0, y),
                self.color_to_u32(name_color)
            );

            // Parameter bar background
            self.render_rectangle(
                buffer,
                width,
                height,
                Vec2::new(150.0, y + 5.0),
                Vec2::new(100.0, 10.0),
                self.color_to_u32(Vec3::new(0.3, 0.3, 0.3))
            );

            // Parameter bar fill
            let fill_width = ((param.value - param.min) / (param.max - param.min)) * 100.0;
            let fill_color = if param.recently_changed {
                Vec3::new(1.0, 0.3, 0.3) // Red accent
            } else {
                Vec3::new(0.5, 0.7, 1.0)
            };

            self.render_rectangle(
                buffer,
                width,
                height,
                Vec2::new(150.0, y + 5.0),
                Vec2::new(fill_width, 10.0),
                self.color_to_u32(fill_color)
            );
        }
    }

    fn render_help_panel(&self, buffer: &mut [u32], width: usize, height: usize) {
        let panel_width = 400.0;
        let panel_height = 300.0;
        let panel_x = (width as f32 - panel_width) * 0.5;
        let panel_y = (height as f32 - panel_height) * 0.5;

        // Semi-transparent background
        self.render_rectangle(
            buffer,
            width,
            height,
            Vec2::new(panel_x, panel_y),
            Vec2::new(panel_width, panel_height),
            self.color_to_u32_with_alpha(Vec3::new(0.1, 0.1, 0.1), 0.8)
        );

        // Border with red accent
        self.render_rectangle_border(
            buffer,
            width,
            height,
            Vec2::new(panel_x, panel_y),
            Vec2::new(panel_width, panel_height),
            2.0,
            self.color_to_u32(Vec3::new(1.0, 0.2, 0.2))
        );

        // Help text
        for (i, line) in self.help_panel.content_lines.iter().enumerate() {
            let text_color = if line.starts_with('🎆') || line.starts_with('📝') {
                Vec3::new(1.0, 0.2, 0.2) // Red accent for headers
            } else if line.trim().is_empty() {
                continue;
            } else {
                Vec3::new(0.9, 0.9, 0.9)
            };

            self.render_text_simple(
                buffer,
                width,
                height,
                line,
                Vec2::new(panel_x + 20.0, panel_y + 30.0 + (i as f32 * 20.0)),
                self.color_to_u32(text_color)
            );
        }
    }

    fn render_element(&self, buffer: &mut [u32], width: usize, height: usize, element: &HUDElement) {
        match &element.element_type {
            HUDElementType::Rectangle { filled, border_width } => {
                if *filled {
                    self.render_rectangle(
                        buffer, width, height,
                        element.position, element.size,
                        self.color_to_u32_with_alpha(element.color, element.opacity)
                    );
                } else {
                    self.render_rectangle_border(
                        buffer, width, height,
                        element.position, element.size,
                        *border_width,
                        self.color_to_u32_with_alpha(element.color, element.opacity)
                    );
                }
            },
            HUDElementType::TextLabel { text, .. } => {
                self.render_text_simple(
                    buffer, width, height,
                    text, element.position,
                    self.color_to_u32_with_alpha(element.color, element.opacity)
                );
            },
            _ => {
                // Other element types would be implemented similarly
            }
        }
    }

    // Simplified rendering methods (would be replaced with proper graphics library)
    fn render_text_simple(&self, buffer: &mut [u32], width: usize, height: usize, _text: &str, position: Vec2, color: u32) {
        // Placeholder for text rendering
        // In a real implementation, this would use a font rendering library
        let x = position.x as usize;
        let y = position.y as usize;

        if x < width && y < height {
            let index = y * width + x;
            if index < buffer.len() {
                buffer[index] = color;
            }
        }
    }

    fn render_rectangle(&self, buffer: &mut [u32], width: usize, height: usize, position: Vec2, size: Vec2, color: u32) {
        let x1 = position.x as usize;
        let y1 = position.y as usize;
        let x2 = (position.x + size.x) as usize;
        let y2 = (position.y + size.y) as usize;

        for y in y1..y2.min(height) {
            for x in x1..x2.min(width) {
                let index = y * width + x;
                if index < buffer.len() {
                    buffer[index] = color;
                }
            }
        }
    }

    fn render_rectangle_border(&self, buffer: &mut [u32], width: usize, height: usize, position: Vec2, size: Vec2, border_width: f32, color: u32) {
        let border = border_width as usize;

        // Top and bottom borders
        for i in 0..border {
            self.render_rectangle(buffer, width, height,
                Vec2::new(position.x, position.y + i as f32),
                Vec2::new(size.x, 1.0), color);
            self.render_rectangle(buffer, width, height,
                Vec2::new(position.x, position.y + size.y - i as f32 - 1.0),
                Vec2::new(size.x, 1.0), color);
        }

        // Left and right borders
        for i in 0..border {
            self.render_rectangle(buffer, width, height,
                Vec2::new(position.x + i as f32, position.y),
                Vec2::new(1.0, size.y), color);
            self.render_rectangle(buffer, width, height,
                Vec2::new(position.x + size.x - i as f32 - 1.0, position.y),
                Vec2::new(1.0, size.y), color);
        }
    }

    fn color_to_u32(&self, color: Vec3) -> u32 {
        let r = (color.x.clamp(0.0, 1.0) * 255.0) as u32;
        let g = (color.y.clamp(0.0, 1.0) * 255.0) as u32;
        let b = (color.z.clamp(0.0, 1.0) * 255.0) as u32;
        (r << 16) | (g << 8) | b
    }

    fn color_to_u32_with_alpha(&self, color: Vec3, alpha: f32) -> u32 {
        let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        let r = (color.x.clamp(0.0, 1.0) * 255.0) as u32;
        let g = (color.y.clamp(0.0, 1.0) * 255.0) as u32;
        let b = (color.z.clamp(0.0, 1.0) * 255.0) as u32;
        (a << 24) | (r << 16) | (g << 8) | b
    }
}

impl HelpPanel {
    fn new() -> Self {
        Self {
            visible: false,
            position: Vec2::new(200.0, 150.0),
            size: Vec2::new(400.0, 300.0),
            content_lines: Vec::new(),
            background_opacity: 0.8,
            animation_state: None,
        }
    }
}

impl ParameterDisplay {
    fn new() -> Self {
        Self {
            visible: false,
            position: Vec2::new(20.0, 400.0),
            parameters: Vec::new(),
            compact_mode: false,
            auto_hide_timer: None,
        }
    }
}

impl Default for HUDOverlay {
    fn default() -> Self {
        Self::new()
    }
}