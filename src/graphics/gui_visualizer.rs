use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use winit::{
    event::{Event, WindowEvent, VirtualKeyCode, ElementState},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};
use pixels::{Pixels, SurfaceTexture};
use glam::Vec2;
use std::time::Instant;

use crate::audio::AudioProcessor;
use super::effects::EffectParams;

const WIDTH: u32 = 800;
const HEIGHT: u32 = 600;

pub struct GuiVisualizer {
    window: Window,
    pixels: Pixels,
    mode: String,
    effect_params: EffectParams,
    start_time: Instant,
}

impl GuiVisualizer {
    pub async fn new(mode: String, event_loop: &EventLoop<()>) -> Result<Self> {
        let window = WindowBuilder::new()
            .with_title("RetroView - GPU Kaleidoscope Visualizer")
            .with_inner_size(winit::dpi::LogicalSize::new(WIDTH, HEIGHT))
            .build(event_loop)?;

        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        let pixels = Pixels::new(WIDTH, HEIGHT, surface_texture)?;

        Ok(Self {
            window,
            pixels,
            mode,
            effect_params: EffectParams::new(),
            start_time: Instant::now(),
        })
    }

    pub fn run(mut self, audio_processor: Arc<Mutex<AudioProcessor>>, event_loop: EventLoop<()>) -> Result<()> {
        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Poll;

            match event {
                Event::WindowEvent {
                    ref event,
                    window_id,
                } if window_id == self.window.id() => {
                    match event {
                        WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                        WindowEvent::KeyboardInput {
                            input: winit::event::KeyboardInput {
                                state: ElementState::Pressed,
                                virtual_keycode: Some(key),
                                ..
                            },
                            ..
                        } => {
                            match key {
                                VirtualKeyCode::Escape => *control_flow = ControlFlow::Exit,
                                VirtualKeyCode::Space => self.effect_params.toggle_auto_rotate(),
                                VirtualKeyCode::Up => self.effect_params.increase_speed(),
                                VirtualKeyCode::Down => self.effect_params.decrease_speed(),
                                VirtualKeyCode::Left => self.effect_params.decrease_segments(),
                                VirtualKeyCode::Right => self.effect_params.increase_segments(),
                                VirtualKeyCode::R => self.effect_params.randomize(),
                                _ => {}
                            }
                        }
                        WindowEvent::Resized(physical_size) => {
                            if let Err(err) = self.pixels.resize_surface(physical_size.width, physical_size.height) {
                                eprintln!("pixels.resize_surface() failed: {err}");
                                *control_flow = ControlFlow::Exit;
                            }
                        }
                        _ => {}
                    }
                }
                Event::RedrawRequested(_) => {
                    // Get audio data
                    let audio_data = if let Ok(processor) = audio_processor.try_lock() {
                        processor.get_frequency_data()
                    } else {
                        None
                    };

                    self.update(audio_data.as_deref());
                    self.render();

                    if let Err(err) = self.pixels.render() {
                        eprintln!("pixels.render() failed: {err}");
                        *control_flow = ControlFlow::Exit;
                    }
                }
                Event::MainEventsCleared => {
                    self.window.request_redraw();
                }
                _ => {}
            }
        })
    }

    fn update(&mut self, audio_data: Option<&[f32]>) {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        self.effect_params.update(elapsed);
    }

    fn render(&mut self) {
        let frame = self.pixels.frame_mut();
        let elapsed = self.start_time.elapsed().as_secs_f32();

        match self.mode.as_str() {
            "kaleidoscope" => self.render_kaleidoscope(frame, elapsed),
            "tunnel" => self.render_tunnel(frame, elapsed),
            "plasma" => self.render_plasma(frame, elapsed),
            _ => self.render_kaleidoscope(frame, elapsed),
        }
    }

    fn render_kaleidoscope(&self, frame: &mut [u8], time: f32) {
        let params = self.effect_params.as_array();
        let rotation = params[0];
        let segments = params[1] as i32;
        let zoom = params[2];

        for (i, pixel) in frame.chunks_exact_mut(4).enumerate() {
            let x = (i % WIDTH as usize) as f32;
            let y = (i / WIDTH as usize) as f32;

            // Normalize coordinates to [-1, 1]
            let mut uv = Vec2::new(
                (x / WIDTH as f32 - 0.5) * 2.0,
                (y / HEIGHT as f32 - 0.5) * 2.0,
            );

            // Apply aspect ratio correction
            uv.x *= WIDTH as f32 / HEIGHT as f32;

            // Apply zoom
            uv /= zoom;

            // Apply rotation
            let cos_r = rotation.cos();
            let sin_r = rotation.sin();
            let rotated_uv = Vec2::new(
                uv.x * cos_r - uv.y * sin_r,
                uv.x * sin_r + uv.y * cos_r,
            );

            // Kaleidoscope effect
            let angle = rotated_uv.y.atan2(rotated_uv.x);
            let radius = rotated_uv.length();

            let slice_angle = 2.0 * std::f32::consts::PI / segments as f32;
            let folded_angle = ((angle % slice_angle) - slice_angle * 0.5).abs();

            let kaleid_uv = Vec2::new(
                folded_angle.cos() * radius,
                folded_angle.sin() * radius,
            );

            // Create pattern
            let pattern1 = (kaleid_uv.x * 10.0 + time * 2.0).sin() * 0.5 + 0.5;
            let pattern2 = (kaleid_uv.y * 8.0 + time * 1.5).sin() * 0.5 + 0.5;
            let pattern3 = (radius * 15.0 - time * 3.0).sin() * 0.5 + 0.5;

            let intensity = (pattern1 * pattern2 + pattern3) * 0.5;

            // Color based on angle and time
            let hue = folded_angle + time * 0.1;
            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), 0.8, intensity);

            pixel[0] = (color.x * 255.0) as u8; // R
            pixel[1] = (color.y * 255.0) as u8; // G
            pixel[2] = (color.z * 255.0) as u8; // B
            pixel[3] = 255; // A
        }
    }

    fn render_tunnel(&self, frame: &mut [u8], time: f32) {
        for (i, pixel) in frame.chunks_exact_mut(4).enumerate() {
            let x = (i % WIDTH as usize) as f32;
            let y = (i / WIDTH as usize) as f32;

            let uv = Vec2::new(
                (x / WIDTH as f32 - 0.5) * 2.0,
                (y / HEIGHT as f32 - 0.5) * 2.0,
            );

            let radius = uv.length();
            let angle = uv.y.atan2(uv.x);

            let depth = 1.0 / (radius + 0.1) + time;
            let spiral = angle + depth * 0.5;

            let tunnel_pattern = (spiral * 8.0).sin() * (depth * 20.0).sin();
            let intensity = (tunnel_pattern * 0.5 + 0.5) / (1.0 + radius * radius);

            let hue = depth * 0.1 + time * 0.05;
            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), 0.9, intensity);

            pixel[0] = (color.x * 255.0) as u8;
            pixel[1] = (color.y * 255.0) as u8;
            pixel[2] = (color.z * 255.0) as u8;
            pixel[3] = 255;
        }
    }

    fn render_plasma(&self, frame: &mut [u8], time: f32) {
        for (i, pixel) in frame.chunks_exact_mut(4).enumerate() {
            let x = (i % WIDTH as usize) as f32;
            let y = (i / WIDTH as usize) as f32;

            let uv = Vec2::new(x / WIDTH as f32, y / HEIGHT as f32);

            let plasma1 = (uv.x * 10.0 + time).sin();
            let plasma2 = ((uv.x * uv.x + uv.y * uv.y) * 50.0 + time * 2.0).sin();
            let plasma3 = (uv.y * 8.0 + time * 1.5).sin();

            let plasma_value = (plasma1 + plasma2 + plasma3) / 3.0;
            let intensity = plasma_value * 0.5 + 0.5;

            let hue = plasma_value + time * 0.1;
            let color = hsv_to_rgb(hue % (2.0 * std::f32::consts::PI), 0.8, intensity);

            pixel[0] = (color.x * 255.0) as u8;
            pixel[1] = (color.y * 255.0) as u8;
            pixel[2] = (color.z * 255.0) as u8;
            pixel[3] = 255;
        }
    }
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