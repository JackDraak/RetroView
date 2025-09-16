use std::collections::HashMap;
use std::time::{Duration, Instant};
use minifb::{Key, Window};
use glam::Vec2;

/// Abstract input action system for constructivist UX design
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputAction {
    // Primary navigation actions (red accent category)
    ToggleAutoRotate,
    SwitchMode,
    ToggleTextEdit,
    Randomize,
    Exit,

    // Parameter adjustment actions
    IncreaseSpeed,
    DecreaseSpeed,
    IncreaseSegments,
    DecreaseSegments,
    IncreaseVolume,
    DecreaseVolume,

    // Audio control actions
    TogglePlayback,

    // Text editing actions
    TextBackspace,
    TextMoveCursorLeft,
    TextMoveCursorRight,
    TextConfirm,
    TextInput(char),

    // UI navigation actions
    ShowHelp,
    HideHelp,
    NextPreset,
    PreviousPreset,
    SavePreset,

    // Mouse interactions for future expansion
    MouseClick,
    MouseDrag,
}

/// Input mapping configuration with constructivist organization
#[derive(Debug, Clone)]
pub struct InputMapping {
    pub key_bindings: HashMap<Key, InputAction>,
    pub key_modifiers: HashMap<(Key, bool), InputAction>, // (Key, shift_pressed)
    pub repeat_actions: Vec<InputAction>, // Actions that can repeat when held
}

impl Default for InputMapping {
    fn default() -> Self {
        let mut key_bindings = HashMap::new();
        let mut key_modifiers = HashMap::new();

        // Primary actions - Strategic red accent category
        key_bindings.insert(Key::Space, InputAction::ToggleAutoRotate);
        key_bindings.insert(Key::S, InputAction::SwitchMode);
        key_bindings.insert(Key::T, InputAction::ToggleTextEdit);
        key_bindings.insert(Key::R, InputAction::Randomize);
        key_bindings.insert(Key::Escape, InputAction::Exit);

        // Parameter adjustments - Geometric control pattern
        key_bindings.insert(Key::Up, InputAction::IncreaseSpeed);
        key_bindings.insert(Key::Down, InputAction::DecreaseSpeed);
        key_bindings.insert(Key::Left, InputAction::DecreaseSegments);
        key_bindings.insert(Key::Right, InputAction::IncreaseSegments);
        key_bindings.insert(Key::Equal, InputAction::IncreaseVolume);
        key_bindings.insert(Key::Minus, InputAction::DecreaseVolume);

        // Audio control
        key_bindings.insert(Key::P, InputAction::TogglePlayback);

        // Text editing
        key_bindings.insert(Key::Backspace, InputAction::TextBackspace);
        key_bindings.insert(Key::Enter, InputAction::TextConfirm);

        // UI navigation with modifier support
        key_bindings.insert(Key::H, InputAction::ShowHelp);
        key_modifiers.insert((Key::H, true), InputAction::HideHelp); // Shift+H
        key_bindings.insert(Key::Tab, InputAction::NextPreset);
        key_modifiers.insert((Key::Tab, true), InputAction::PreviousPreset); // Shift+Tab
        key_modifiers.insert((Key::S, true), InputAction::SavePreset); // Shift+S

        // Actions that can repeat when held down
        let repeat_actions = vec![
            InputAction::IncreaseSpeed,
            InputAction::DecreaseSpeed,
            InputAction::IncreaseSegments,
            InputAction::DecreaseSegments,
            InputAction::IncreaseVolume,
            InputAction::DecreaseVolume,
        ];

        Self {
            key_bindings,
            key_modifiers,
            repeat_actions,
        }
    }
}

/// Input state tracking for enhanced UX patterns
#[derive(Debug)]
pub struct InputState {
    pub last_action_time: HashMap<InputAction, Instant>,
    pub held_keys: HashMap<Key, Instant>,
    pub repeat_timer: HashMap<InputAction, Instant>,
    pub help_visible: bool,
    pub text_editing_mode: bool,
    pub shift_pressed: bool,
    pub ctrl_pressed: bool,
    pub last_feedback_message: Option<(String, Instant)>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            last_action_time: HashMap::new(),
            held_keys: HashMap::new(),
            repeat_timer: HashMap::new(),
            help_visible: false,
            text_editing_mode: false,
            shift_pressed: false,
            ctrl_pressed: false,
            last_feedback_message: None,
        }
    }
}

/// Constructivist input controller with clear separation of concerns
pub struct InputController {
    pub mapping: InputMapping,
    pub state: InputState,
    pub repeat_delay: Duration,
    pub repeat_rate: Duration,
    pub feedback_duration: Duration,
}

impl InputController {
    pub fn new() -> Self {
        Self {
            mapping: InputMapping::default(),
            state: InputState::default(),
            repeat_delay: Duration::from_millis(300), // Initial delay before repeat
            repeat_rate: Duration::from_millis(50),   // Rate of repeat
            feedback_duration: Duration::from_secs(2), // How long to show feedback
        }
    }

    /// Process window input and return triggered actions
    pub fn process_input(&mut self, window: &Window) -> Vec<InputAction> {
        let mut triggered_actions = Vec::new();
        let now = Instant::now();

        // Update modifier state
        self.state.shift_pressed = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        self.state.ctrl_pressed = window.is_key_down(Key::LeftCtrl) || window.is_key_down(Key::RightCtrl);

        // Process key presses and releases
        for (&key, &action) in &self.mapping.key_bindings {
            if window.is_key_pressed(key, minifb::KeyRepeat::No) {
                triggered_actions.push(action);
                self.state.last_action_time.insert(action, now);

                // Start repeat timer for repeatable actions
                if self.mapping.repeat_actions.contains(&action) {
                    self.state.held_keys.insert(key, now);
                    self.state.repeat_timer.insert(action, now + self.repeat_delay);
                }
            }
        }

        // Process modifier key combinations
        for (&(key, shift_required), &action) in &self.mapping.key_modifiers {
            if shift_required == self.state.shift_pressed &&
               window.is_key_pressed(key, minifb::KeyRepeat::No) {
                triggered_actions.push(action);
                self.state.last_action_time.insert(action, now);
            }
        }

        // Handle key repeats for held keys
        let mut keys_to_remove = Vec::new();
        for (&key, &_press_time) in &self.state.held_keys {
            if !window.is_key_down(key) {
                keys_to_remove.push(key);
                continue;
            }

            if let Some(&action) = self.mapping.key_bindings.get(&key) {
                if self.mapping.repeat_actions.contains(&action) {
                    if let Some(&next_repeat) = self.state.repeat_timer.get(&action) {
                        if now >= next_repeat {
                            triggered_actions.push(action);
                            self.state.repeat_timer.insert(action, now + self.repeat_rate);
                        }
                    }
                }
            }
        }

        // Clean up released keys
        for key in keys_to_remove {
            self.state.held_keys.remove(&key);
            if let Some(&action) = self.mapping.key_bindings.get(&key) {
                self.state.repeat_timer.remove(&action);
            }
        }

        // Handle text input when in text editing mode
        if self.state.text_editing_mode {
            self.process_text_input(window, &mut triggered_actions);
        }

        triggered_actions
    }

    /// Process character input for text editing
    fn process_text_input(&mut self, window: &Window, actions: &mut Vec<InputAction>) {
        // Handle special text editing keys
        if window.is_key_pressed(Key::Left, minifb::KeyRepeat::No) {
            actions.push(InputAction::TextMoveCursorLeft);
        }
        if window.is_key_pressed(Key::Right, minifb::KeyRepeat::No) {
            actions.push(InputAction::TextMoveCursorRight);
        }

        // Character input mapping (simplified but functional)
        let character_mappings = [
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

        for (key, ch) in &character_mappings {
            if window.is_key_pressed(*key, minifb::KeyRepeat::No) {
                // Apply case transformation based on shift
                let final_char = if self.state.shift_pressed && ch.is_ascii_alphabetic() {
                    *ch
                } else if !self.state.shift_pressed && ch.is_ascii_alphabetic() {
                    ch.to_ascii_lowercase()
                } else {
                    *ch
                };
                actions.push(InputAction::TextInput(final_char));
                break;
            }
        }
    }

    /// Set text editing mode state
    pub fn set_text_editing_mode(&mut self, enabled: bool) {
        self.state.text_editing_mode = enabled;
    }

    /// Set help visibility state
    pub fn set_help_visible(&mut self, visible: bool) {
        self.state.help_visible = visible;
    }

    /// Add feedback message with timestamp
    pub fn add_feedback(&mut self, message: String) {
        self.state.last_feedback_message = Some((message, Instant::now()));
    }

    /// Get current feedback message if still valid
    pub fn get_current_feedback(&self) -> Option<&str> {
        if let Some((ref message, timestamp)) = self.state.last_feedback_message {
            if timestamp.elapsed() < self.feedback_duration {
                Some(message)
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Check if an action was recently triggered (for visual feedback)
    pub fn was_action_recent(&self, action: InputAction, within: Duration) -> bool {
        if let Some(&timestamp) = self.state.last_action_time.get(&action) {
            timestamp.elapsed() < within
        } else {
            false
        }
    }

    /// Customize key bindings for accessibility
    pub fn customize_key_binding(&mut self, key: Key, action: InputAction) {
        self.mapping.key_bindings.insert(key, action);
    }

    /// Get help text for current input mode
    pub fn get_help_text(&self) -> Vec<String> {
        if self.state.text_editing_mode {
            vec![
                "📝 TEXT EDITING MODE".to_string(),
                "Type to edit text".to_string(),
                "ENTER - Confirm text".to_string(),
                "← → - Move cursor".to_string(),
                "BACKSPACE - Delete character".to_string(),
                "ESC - Exit text mode".to_string(),
            ]
        } else {
            vec![
                "🎆 RETROVIEW CONTROLS".to_string(),
                "".to_string(),
                "Primary Actions:".to_string(),
                "SPACE - Toggle auto-rotation".to_string(),
                "S - Switch visual mode".to_string(),
                "T - Text mode".to_string(),
                "R - Randomize parameters".to_string(),
                "".to_string(),
                "Parameter Controls:".to_string(),
                "↑/↓ - Speed control".to_string(),
                "←/→ - Segments/Navigation".to_string(),
                "+/- - Volume control".to_string(),
                "".to_string(),
                "Audio & Presets:".to_string(),
                "P - Play/Pause audio".to_string(),
                "TAB - Next preset".to_string(),
                "SHIFT+TAB - Previous preset".to_string(),
                "SHIFT+S - Save current preset".to_string(),
                "".to_string(),
                "H - Toggle this help".to_string(),
                "ESC - Exit".to_string(),
            ]
        }
    }
}

impl Default for InputController {
    fn default() -> Self {
        Self::new()
    }
}