// Library interface for RetroView components
// This allows other crates and tests to use RetroView modules

pub mod audio;
pub mod visualizer;
pub mod utils;

#[cfg(feature = "graphics")]
pub mod graphics;

// Re-export main types for convenience
pub use audio::{AudioProcessor, AudioSource};
pub use visualizer::ConsoleVisualizer;

#[cfg(feature = "graphics")]
pub use graphics::{
    KaleidoscopeWindow,
    effects::{EffectParams, VisualMode},
    input_controller::{InputController, InputAction, InputMapping},
    accessibility::{AccessibilityConfig, AccessibilityManager, ColorBlindMode},
};