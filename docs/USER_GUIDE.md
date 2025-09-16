# RetroView User Guide

A comprehensive guide to using RetroView's professional audio visualization features.

## Table of Contents
1. [Getting Started](#getting-started)
2. [Visual Modes](#visual-modes)
3. [Controls and Navigation](#controls-and-navigation)
4. [Preset System](#preset-system)
5. [Text Mode](#text-mode)
6. [Audio Controls](#audio-controls)
7. [Accessibility Features](#accessibility-features)
8. [Advanced Features](#advanced-features)
9. [Tips and Tricks](#tips-and-tricks)

## Getting Started

### First Launch
When you first start RetroView, it launches in **Kaleidoscope** mode with demo audio:

```bash
# Launch with default settings
cargo run --release

# Launch in GUI mode with demo audio
cargo run --release -- --graphics gpu --mode kaleidoscope
```

### Understanding the Interface
RetroView features a professional HUD overlay that provides:
- **Parameter Display**: Shows current effect settings
- **Help System**: Press `H` to view available controls
- **Status Indicators**: Visual feedback for active features
- **Feedback Messages**: Notifications for actions and changes

## Visual Modes

### Kaleidoscope Mode 🎆
The signature Jeff Minter-inspired kaleidoscope effect.

**How to Use:**
- Press `S` to switch to Kaleidoscope mode
- Use `←/→` to adjust segment count (3-16 segments)
- Press `SPACE` to toggle auto-rotation
- Use `↑/↓` to control rotation speed

**Best Practices:**
- Start with 6 segments for classic kaleidoscope effect
- Try 12 segments with fast rotation for intense patterns
- Use slower speeds with bass-heavy music for hypnotic effects

### Tunnel Mode 🌀
Infinite tunnel effects with spiraling patterns.

**How to Use:**
- Press `S` repeatedly to cycle to Tunnel mode
- `↑/↓` controls tunnel movement speed
- Auto-rotation creates spiral effects
- Bass frequencies drive tunnel depth

**Best Practices:**
- Works best with electronic music with strong bass
- Higher speeds create more intense tunnel effects
- Try with different audio sources for varied experiences

### Plasma Mode ⚡
Classic demoscene plasma effects with flowing patterns.

**How to Use:**
- Cycle to Plasma mode with `S`
- Speed controls affect wave frequencies
- Creates organic, flowing patterns
- Excellent for ambient and electronic music

**Best Practices:**
- Use moderate speeds for smooth flowing effects
- Plasma mode excels with continuous audio (not percussive)
- Try with different volume levels for intensity variation

### Text Mode 📝
Psychedelic text effects with real-time editing.

**How to Use:**
1. Press `T` to enter text editing mode
2. Type your desired text
3. Use `←/→` to navigate cursor
4. Press `BACKSPACE` to delete characters
5. Press `ENTER` to confirm text
6. Press `ESC` to exit text mode

**Text Effects:**
- Characters react individually to audio
- Text warping based on bass frequencies
- Color cycling driven by mid/high frequencies
- Spatial distortion creates psychedelic text effects

**Best Practices:**
- Short phrases (5-15 characters) work best
- ALL CAPS text is most visible
- Try phrases like "RETROVIEW", "MUSIC", "PSYCHEDELIC"
- Experiment with numbers and symbols

## Controls and Navigation

### Primary Controls
```
SPACE    - Toggle auto-rotation on/off
S        - Switch between visual modes
T        - Enter/exit text editing mode
R        - Randomize all parameters
H        - Show/hide help display
ESC      - Exit application or cancel text editing
```

### Parameter Adjustment
```
↑/↓      - Increase/decrease speed
←/→      - Adjust segments or navigate UI
+/-      - Volume control (requires audio output)
```

### Advanced Controls
```
TAB         - Next preset
SHIFT+TAB   - Previous preset
SHIFT+S     - Save current settings as preset
P           - Play/pause audio (when audio output enabled)
```

### Text Editing Controls
When in text editing mode (`T`):
```
A-Z, 0-9    - Type characters
SPACE       - Space character
←/→         - Move cursor
BACKSPACE   - Delete character
ENTER       - Confirm text input
ESC         - Exit text editing mode
```

## Preset System

### Using Presets
RetroView includes professionally designed factory presets:

1. **Classic Kaleidoscope**: Balanced kaleidoscope with moderate rotation
2. **Hypnotic Spiral**: Fast tunnel with intense visual feedback
3. **Gentle Plasma**: Smooth plasma waves with soft reactivity
4. **Psychedelic Text**: Text mode with maximum effects
5. **Minimal Geometry**: Clean constructivist aesthetics

**Navigation:**
- Press `TAB` to cycle through presets
- Press `SHIFT+TAB` to go to previous preset
- Current preset name appears in the HUD

### Creating Custom Presets
1. Adjust parameters to your liking using the controls
2. Press `SHIFT+S` to save current settings
3. Your preset is automatically saved and available via `TAB`

**Preset Features:**
- Presets remember all parameter values
- Text content is saved with text mode presets
- Presets are automatically organized by usage frequency
- Most-used presets appear first in the cycle

### Preset Categories
- **Factory**: Built-in professional presets
- **User**: Your custom presets
- **Recent**: Most recently used presets
- **Favorites**: Starred presets (future feature)

## Text Mode

### Getting Started with Text Mode
1. Launch RetroView in GUI mode
2. Press `T` to enter text editing mode
3. Type "HELLO WORLD"
4. Press `ENTER` to confirm
5. Watch your text come alive with psychedelic effects!

### Text Effects Explained
- **Character Animation**: Each letter reacts individually to audio
- **Warping Effects**: Bass frequencies cause spatial distortion
- **Color Cycling**: Mid and high frequencies drive color changes
- **Intensity Mapping**: Overall audio level affects brightness

### Advanced Text Techniques
- **Short Phrases**: 5-15 characters work best for visibility
- **Impactful Words**: Words like "MUSIC", "DANCE", "ENERGY" are effective
- **Punctuation**: Try adding ! or ? for extra visual elements
- **Numbers**: Years, dates, and numbers create interesting patterns

### Text Mode Performance Tips
- Shorter text renders faster and more smoothly
- UPPERCASE letters are more visible than lowercase
- Avoid very long sentences for best performance
- Experiment with single words for maximum impact

## Audio Controls

### Audio Sources
RetroView supports multiple audio input sources:

**Demo Mode** (Default):
- Built-in simulated audio with bass, mid, and treble components
- Perfect for testing and demonstrations
- No external audio hardware required

**System Audio** (when available):
- Live audio from your system's default audio input
- Microphone input for real-time audio visualization
- Requires audio dependencies (`cargo build` with full features)

**File Playback** (when available):
- Load MP3, FLAC, WAV, or OGG audio files
- `cargo run -- --input song.mp3`

### Volume Control
- Press `+` to increase volume
- Press `-` to decrease volume
- Volume affects both audio output and visual intensity
- Volume changes appear in the parameter display

### Audio-Visual Mapping
Understanding how audio affects visuals helps you get the most from RetroView:

- **Bass (0-344 Hz)**: Controls zoom, segment count, text warping
- **Mid (688-1378 Hz)**: Drives rotation speed, color cycling
- **High (1722-2410 Hz)**: Affects brightness, detail modulation

## Accessibility Features

### Visual Accessibility
RetroView includes enterprise-grade accessibility features:

**High Contrast Mode:**
- Enhanced contrast for better visibility
- Pushes colors toward extremes for clarity
- Useful for users with visual impairments

**Color Blindness Support:**
- Support for Protanopia (red-weak)
- Support for Deuteranopia (green-weak)
- Support for Tritanopia (blue-weak)
- Monochrome mode for complete color blindness

**Activation:**
- Accessibility features are built into the color rendering system
- Configure via the accessibility configuration system
- Future versions will include keyboard shortcuts for toggling

### Audio Accessibility
- **Audio Cues**: Optional sound feedback for button presses
- **Screen Reader Support**: Text output for screen readers
- **Keyboard Navigation**: Full keyboard accessibility without mouse
- **Focus Indicators**: Clear visual indication of focused elements

### Reduced Motion
- Option to minimize animations for users sensitive to motion
- Maintains visual effects while reducing rapid changes
- Configurable through accessibility settings

## Advanced Features

### Parameter Monitoring
The HUD displays real-time parameter values:
- **Speed**: Current rotation/animation speed multiplier
- **Segments**: Number of kaleidoscope segments
- **Volume**: Audio output level
- **Mode**: Current visual effect mode

Recent parameter changes are highlighted with red accents.

### Help System
Press `H` to display context-sensitive help:
- Shows all available controls for current mode
- Different help content for text editing mode
- Slide-in animation with professional styling
- Press `H` again or `ESC` to close help

### Randomization
Press `R` to randomize parameters:
- Speed: 0.5x to 3.0x random multiplier
- Segments: 3 to 10 random segments
- Zoom: 0.5x to 2.0x random zoom level
- Feedback: 0.5 to 0.95 random intensity
- Warp: 0.0 to 1.0 random warping
- Pulse: 0.5 to 2.0 Hz random frequency

Perfect for discovering new visual combinations!

### Performance Optimization
RetroView is optimized for 60 FPS performance:
- **Efficient Rendering**: Optimized pixel buffer operations
- **Smart Updates**: Only recalculates changed elements
- **Memory Management**: Pre-allocated buffers minimize garbage collection
- **Multi-threading**: Audio processing runs on separate thread

## Tips and Tricks

### Getting the Best Visuals
1. **Start with Factory Presets**: Use built-in presets as starting points
2. **Match Music Genre**: Different effects work better with different music styles
3. **Experiment with Speed**: Very slow or very fast speeds create unique effects
4. **Combine Features**: Use text mode with meaningful words related to your music

### Performance Tips
1. **Use Demo Mode**: When external audio isn't needed, demo mode is most efficient
2. **Shorter Text**: Keep text mode content under 15 characters for best performance
3. **Adjust Window Size**: If performance is slow, consider console mode for lightweight visualization

### Creative Usage
1. **Live Performances**: Use RetroView as a VJ tool during DJ sets
2. **Meditation**: Gentle plasma mode with ambient music for relaxation
3. **Presentations**: Use text mode to display meeting titles or event names
4. **Art Creation**: Screenshot interesting patterns for digital art projects

### Troubleshooting Common Issues
1. **No Audio Input**: Use demo mode (`--input demo`) if audio hardware is unavailable
2. **Performance Issues**: Try console mode (`--graphics console`) for better performance
3. **Text Not Visible**: Use ALL CAPS and shorter phrases in text mode
4. **Controls Not Working**: Make sure RetroView window has focus

### Keyboard Shortcuts Quick Reference
```
Essential Controls:
SPACE - Auto-rotation    S - Switch modes       T - Text mode
H - Help                R - Randomize          ESC - Exit

Parameter Control:
↑↓ - Speed              ←→ - Segments          +/- - Volume

Presets:
TAB - Next preset       SHIFT+TAB - Previous   SHIFT+S - Save

Text Editing:
A-Z 0-9 - Type          ←→ - Cursor           BACKSPACE - Delete
ENTER - Confirm         ESC - Exit text mode
```

## Getting Help

### In-Application Help
- Press `H` at any time to display context-sensitive help
- Help content changes based on current mode (normal vs text editing)
- Professional HUD overlay provides real-time parameter feedback

### Documentation Resources
- `README.md` - Project overview and quick start
- `FEATURES.md` - Technical implementation details
- `UBUNTU_SETUP.md` - Ubuntu-specific installation instructions
- `TEST_COVERAGE_REPORT.md` - Testing and quality assurance information

### Community and Support
RetroView is designed to be intuitive and self-documenting. The built-in help system and visual feedback should guide you through most features. For technical issues, refer to the troubleshooting section or the comprehensive test suite documentation.

---

*RetroView User Guide v2.0 - Professional Audio Visualizer*
*Experience the psychedelic world of Jeff Minter-inspired visualization with enterprise-grade features.*