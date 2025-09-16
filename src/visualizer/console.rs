use crossterm::{
    cursor,
    execute,
    style::{Color, Print, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use std::io::{stdout, Write};

pub struct ConsoleVisualizer {
    width: usize,
    mode: String,
    frame_count: u64,
}

impl ConsoleVisualizer {
    pub fn new(width: usize, mode: String) -> Self {
        // Test if terminal supports colors
        if let Err(e) = crossterm::terminal::enable_raw_mode() {
            eprintln!("Warning: Could not enable terminal raw mode: {}", e);
        } else {
            let _ = crossterm::terminal::disable_raw_mode();
        }

        Self {
            width,
            mode,
            frame_count: 0,
        }
    }

    pub fn render(&mut self, frequency_data: &[f32]) {
        match self.mode.as_str() {
            "spectrum" => self.render_spectrum(frequency_data),
            "bars" => self.render_bars(frequency_data),
            "waveform" => self.render_waveform(frequency_data),
            _ => self.render_spectrum(frequency_data),
        }
        self.frame_count += 1;
    }

    fn render_spectrum(&self, data: &[f32]) {
        let bar_count = self.width.min(data.len() / 4);
        let step = if bar_count > 0 { data.len() / bar_count } else { 1 };

        // Calculate max amplitude for normalization
        let max_amp = data.iter().take(bar_count * step).fold(0.0f32, |acc, &x| acc.max(x));
        let scale = if max_amp > 0.0 { 20.0 / max_amp } else { 1.0 };

        // Use crossterm for colors
        let mut stdout = stdout();
        let _ = execute!(stdout, cursor::MoveToColumn(0), Clear(ClearType::CurrentLine));

        for i in 0..bar_count {
            let amplitude = data[i * step] * scale;
            let bar_height = (amplitude as usize).min(20);

            let color = self.get_spectrum_color(i, bar_count);
            let char = self.get_bar_char(bar_height);

            let _ = execute!(
                stdout,
                SetForegroundColor(Color::AnsiValue(color)),
                Print(char)
            );
        }

        let _ = execute!(stdout, SetForegroundColor(Color::Reset));
        let _ = stdout.flush();
    }

    fn render_bars(&self, data: &[f32]) {
        let bar_count = (self.width / 2).min(data.len() / 8);
        let step = data.len() / bar_count;

        execute!(stdout(), cursor::MoveToColumn(0)).unwrap_or(());

        for i in 0..bar_count {
            let amplitude = data[i * step];
            let normalized = (amplitude * 10.0) as usize;
            let bar_height = normalized.min(10);

            let color = self.get_spectrum_color(i, bar_count);

            for h in 0..=10 {
                if h < bar_height {
                    execute!(
                        stdout(),
                        SetForegroundColor(Color::AnsiValue(color)),
                        Print("█"),
                    ).unwrap_or(());
                } else {
                    execute!(stdout(), Print(" ")).unwrap_or(());
                }
            }
            execute!(stdout(), Print("|")).unwrap_or(());
        }
    }

    fn render_waveform(&self, data: &[f32]) {
        let sample_count = self.width.min(data.len());
        let step = data.len() / sample_count;

        let mut output = String::new();

        for i in 0..sample_count {
            let sample = data[i * step];
            let normalized = ((sample + 1.0) * 0.5 * 10.0) as usize;
            let level = normalized.min(9);

            let color = match level {
                0..=2 => 21,  // Blue
                3..=5 => 46,  // Green
                6..=7 => 226, // Yellow
                8..=9 => 196, // Red
                _ => 15,      // White
            };

            let chars = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█", "█", "█"];
            output.push_str(&format!("\x1b[38;5;{}m{}\x1b[0m", color, chars[level]));
        }

        execute!(
            stdout(),
            cursor::MoveToColumn(0),
            Clear(ClearType::CurrentLine),
            Print(output),
        ).unwrap_or(());
    }

    fn get_spectrum_color(&self, index: usize, total: usize) -> u8 {
        // Create rainbow effect across spectrum
        let hue = (index as f32 / total as f32 * 360.0) as u8;
        let cycle_offset = (self.frame_count / 2) % 360;

        match ((hue as u64 + cycle_offset) % 360) / 60 {
            0 => 196, // Red
            1 => 208, // Orange
            2 => 226, // Yellow
            3 => 46,  // Green
            4 => 51,  // Cyan
            5 => 21,  // Blue
            _ => 129, // Purple
        }
    }

    fn get_bar_char(&self, height: usize) -> char {
        match height {
            0 => ' ',
            1..=2 => '▁',
            3..=4 => '▂',
            5..=6 => '▃',
            7..=8 => '▄',
            9..=10 => '▅',
            11..=12 => '▆',
            13..=14 => '▇',
            _ => '█',
        }
    }
}