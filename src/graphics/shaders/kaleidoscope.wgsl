struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
}

struct Uniforms {
    time: f32,
    resolution: vec2<f32>,
    audio_levels: array<f32, 64>,
    effect_params: array<f32, 16>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = vec4<f32>(in.position, 1.0);
    out.tex_coords = in.tex_coords;
    return out;
}

fn rotate2d(angle: f32) -> mat2x2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return mat2x2<f32>(c, -s, s, c);
}

fn hsv2rgb(h: f32, s: f32, v: f32) -> vec3<f32> {
    let c = v * s;
    let x = c * (1.0 - abs(((h * 6.0) % 2.0) - 1.0));
    let m = v - c;

    var rgb: vec3<f32>;
    if (h < 1.0/6.0) {
        rgb = vec3<f32>(c, x, 0.0);
    } else if (h < 2.0/6.0) {
        rgb = vec3<f32>(x, c, 0.0);
    } else if (h < 3.0/6.0) {
        rgb = vec3<f32>(0.0, c, x);
    } else if (h < 4.0/6.0) {
        rgb = vec3<f32>(0.0, x, c);
    } else if (h < 5.0/6.0) {
        rgb = vec3<f32>(x, 0.0, c);
    } else {
        rgb = vec3<f32>(c, 0.0, x);
    }

    return rgb + m;
}

fn kaleidoscope(uv: vec2<f32>, segments: f32) -> vec2<f32> {
    let angle = atan2(uv.y, uv.x);
    let radius = length(uv);

    let slice_angle = 2.0 * 3.14159265359 / segments;
    let folded_angle = abs((angle % slice_angle) - slice_angle * 0.5);

    return vec2<f32>(cos(folded_angle), sin(folded_angle)) * radius;
}

fn tunnel_warp(uv: vec2<f32>, time: f32) -> vec2<f32> {
    let r = length(uv);
    let angle = atan2(uv.y, uv.x);

    let z = time * 0.1;
    let u = angle / (2.0 * 3.14159265359) + 0.5;
    let v = 1.0 / r + z;

    return vec2<f32>(u, v);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Normalize coordinates to [-1, 1]
    var uv = (in.tex_coords - 0.5) * 2.0;
    uv.x *= uniforms.resolution.x / uniforms.resolution.y;

    // Extract effect parameters
    let rotation_angle = uniforms.effect_params[0];
    let segments = uniforms.effect_params[1];
    let zoom = uniforms.effect_params[2];
    let color_shift = uniforms.effect_params[3];
    let feedback = uniforms.effect_params[4];
    let warp_intensity = uniforms.effect_params[5];
    let pulse_phase = uniforms.effect_params[6];
    let pulse_freq = uniforms.effect_params[7];

    // Apply zoom and rotation
    uv = uv / zoom;
    uv = rotate2d(rotation_angle) * uv;

    // Audio-reactive warp
    let bass_level = uniforms.audio_levels[0] + uniforms.audio_levels[1] + uniforms.audio_levels[2];
    let mid_level = uniforms.audio_levels[16] + uniforms.audio_levels[17] + uniforms.audio_levels[18];
    let high_level = uniforms.audio_levels[48] + uniforms.audio_levels[49] + uniforms.audio_levels[50];

    // Kaleidoscope effect
    let kaleid_uv = kaleidoscope(uv, segments + bass_level * 2.0);

    // Tunnel warp based on audio
    let tunnel_uv = tunnel_warp(kaleid_uv, uniforms.time + mid_level * 10.0);

    // Create base pattern
    let pattern1 = sin(tunnel_uv.x * 20.0 + uniforms.time * 2.0) * 0.5 + 0.5;
    let pattern2 = sin(tunnel_uv.y * 15.0 + uniforms.time * 1.5) * 0.5 + 0.5;
    let pattern3 = sin(length(kaleid_uv) * 30.0 - uniforms.time * 3.0) * 0.5 + 0.5;

    // Combine patterns
    let intensity = (pattern1 * pattern2 + pattern3) * 0.5;

    // Audio-reactive color
    let hue = color_shift + high_level * 0.5 + uniforms.time * 0.1;
    let saturation = 0.8 + mid_level * 0.2;
    let brightness = intensity * (0.7 + bass_level * 0.3);

    // Pulse effect
    let pulse = sin(pulse_phase * pulse_freq) * 0.5 + 0.5;
    let final_brightness = brightness * (0.8 + pulse * 0.2);

    var color = hsv2rgb(hue % 1.0, saturation, final_brightness);

    // Add some feedback/trails effect
    color = color * (1.0 - feedback) + color * feedback * 0.98;

    // Enhance with audio spectrum
    let spectrum_boost = uniforms.audio_levels[i32(abs(uv.x) * 32.0) % 64] * 0.3;
    color = color + spectrum_boost;

    return vec4<f32>(color, 1.0);
}