use rand::Rng;

#[derive(Clone)]
pub enum VisualMode {
    Kaleidoscope,
    Tunnel,
    Plasma,
    Text(String),
}

impl VisualMode {
    pub fn name(&self) -> &str {
        match self {
            VisualMode::Kaleidoscope => "kaleidoscope",
            VisualMode::Tunnel => "tunnel",
            VisualMode::Plasma => "plasma",
            VisualMode::Text(_) => "text",
        }
    }
}

pub struct EffectParams {
    pub rotation_speed: f32,
    pub kaleidoscope_segments: f32,
    pub zoom_level: f32,
    pub color_shift: f32,
    pub feedback_amount: f32,
    pub auto_rotate: bool,
    pub warp_intensity: f32,
    pub pulse_frequency: f32,
    pub volume: f32,
    pub mode: VisualMode,
    pub text_input: String,
    pub text_editing: bool,
    pub cursor_position: usize,

    // Internal state
    rotation_angle: f32,
    pulse_phase: f32,
}

impl EffectParams {
    pub fn new() -> Self {
        Self {
            rotation_speed: 1.0,
            kaleidoscope_segments: 6.0,
            zoom_level: 1.0,
            color_shift: 0.0,
            feedback_amount: 0.8,
            auto_rotate: true,
            warp_intensity: 0.5,
            pulse_frequency: 1.0,
            volume: 1.0,
            mode: VisualMode::Kaleidoscope,
            text_input: "RETROVIEW".to_string(),
            text_editing: false,
            cursor_position: 0,
            rotation_angle: 0.0,
            pulse_phase: 0.0,
        }
    }

    pub fn update(&mut self, time: f32) {
        if self.auto_rotate {
            self.rotation_angle = time * self.rotation_speed;
        }
        self.pulse_phase = time * self.pulse_frequency;
        self.color_shift = (time * 0.5).sin() * 0.5 + 0.5;
    }

    pub fn toggle_auto_rotate(&mut self) {
        self.auto_rotate = !self.auto_rotate;
    }

    pub fn increase_speed(&mut self) {
        self.rotation_speed = (self.rotation_speed * 1.1).min(5.0);
    }

    pub fn decrease_speed(&mut self) {
        self.rotation_speed = (self.rotation_speed * 0.9).max(0.1);
    }

    pub fn increase_segments(&mut self) {
        self.kaleidoscope_segments = (self.kaleidoscope_segments + 1.0).min(12.0);
    }

    pub fn decrease_segments(&mut self) {
        self.kaleidoscope_segments = (self.kaleidoscope_segments - 1.0).max(3.0);
    }

    pub fn randomize(&mut self) {
        let mut rng = rand::thread_rng();
        self.rotation_speed = rng.gen_range(0.5..3.0);
        self.kaleidoscope_segments = rng.gen_range(3.0..10.0);
        self.zoom_level = rng.gen_range(0.5..2.0);
        self.feedback_amount = rng.gen_range(0.5..0.95);
        self.warp_intensity = rng.gen_range(0.0..1.0);
        self.pulse_frequency = rng.gen_range(0.5..2.0);
    }

    pub fn next_mode(&mut self) {
        self.mode = match &self.mode {
            VisualMode::Kaleidoscope => VisualMode::Tunnel,
            VisualMode::Tunnel => VisualMode::Plasma,
            VisualMode::Plasma => VisualMode::Text(self.text_input.clone()),
            VisualMode::Text(_) => VisualMode::Kaleidoscope,
        };
    }

    pub fn increase_volume(&mut self) {
        self.volume = (self.volume + 0.1).min(2.0);
    }

    pub fn decrease_volume(&mut self) {
        self.volume = (self.volume - 0.1).max(0.0);
    }

    #[allow(dead_code)]
    pub fn set_text(&mut self, text: String) {
        self.text_input = text.clone();
        if let VisualMode::Text(_) = &self.mode {
            self.mode = VisualMode::Text(text);
        }
    }

    pub fn toggle_text_editing(&mut self) {
        self.text_editing = !self.text_editing;
        if self.text_editing {
            self.cursor_position = self.text_input.len();
            self.mode = VisualMode::Text(self.text_input.clone());
        }
    }

    pub fn add_char(&mut self, ch: char) {
        if self.text_editing && self.text_input.len() < 50 { // Limit to 50 chars
            self.text_input.insert(self.cursor_position, ch);
            self.cursor_position += 1;
            self.mode = VisualMode::Text(self.text_input.clone());
        }
    }

    pub fn backspace(&mut self) {
        if self.text_editing && self.cursor_position > 0 {
            self.cursor_position -= 1;
            self.text_input.remove(self.cursor_position);
            self.mode = VisualMode::Text(self.text_input.clone());
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.text_editing && self.cursor_position > 0 {
            self.cursor_position -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.text_editing && self.cursor_position < self.text_input.len() {
            self.cursor_position += 1;
        }
    }

    pub fn as_array(&self) -> [f32; 16] {
        [
            self.rotation_angle,
            self.kaleidoscope_segments,
            self.zoom_level,
            self.color_shift,
            self.feedback_amount,
            self.warp_intensity,
            self.pulse_phase,
            self.pulse_frequency,
            // Padding for future parameters
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ]
    }
}