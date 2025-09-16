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

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Normalize coordinates
    var uv = (in.tex_coords - 0.5) * 2.0;
    uv.x *= uniforms.resolution.x / uniforms.resolution.y;

    // Extract audio levels
    let bass = (uniforms.audio_levels[0] + uniforms.audio_levels[1] + uniforms.audio_levels[2]) / 3.0;
    let mid = (uniforms.audio_levels[20] + uniforms.audio_levels[21] + uniforms.audio_levels[22]) / 3.0;
    let high = (uniforms.audio_levels[50] + uniforms.audio_levels[51] + uniforms.audio_levels[52]) / 3.0;

    // Extract effect parameters
    let rotation_speed = uniforms.effect_params[0];
    let zoom = uniforms.effect_params[2];
    let color_shift = uniforms.effect_params[3];
    let warp_intensity = uniforms.effect_params[5];

    // Convert to polar coordinates
    let radius = length(uv);
    var angle = atan2(uv.y, uv.x);

    // Audio-reactive tunnel depth
    let time_offset = uniforms.time * (1.0 + bass * 2.0);
    let depth = 1.0 / (radius + 0.1) + time_offset;

    // Tunnel UV mapping
    let tunnel_u = angle / (2.0 * 3.14159265359) + 0.5;
    let tunnel_v = depth + sin(angle * 8.0 + uniforms.time * 3.0) * warp_intensity * mid;

    // Create tunnel rings
    let rings = sin(tunnel_v * 30.0) * 0.5 + 0.5;
    let spirals = sin(tunnel_u * 20.0 + tunnel_v * 5.0 + uniforms.time * 2.0) * 0.5 + 0.5;

    // Combine patterns
    let pattern = rings * spirals;

    // Audio-reactive color cycling
    let hue = color_shift + tunnel_v * 0.1 + high * 0.3;
    let saturation = 0.8 + mid * 0.2;
    let brightness = pattern * (0.5 + bass * 0.5);

    // Distance-based falloff
    let falloff = 1.0 / (1.0 + radius * radius * 2.0);
    let final_brightness = brightness * falloff;

    var color = hsv2rgb(hue % 1.0, saturation, final_brightness);

    // Add center glow
    let center_glow = exp(-radius * radius * 4.0) * bass * 0.5;
    color = color + vec3<f32>(center_glow * 0.5, center_glow, center_glow * 1.5);

    // Audio spectrum visualization on tunnel walls
    let spectrum_index = i32(abs(tunnel_u * 64.0)) % 64;
    let spectrum_boost = uniforms.audio_levels[spectrum_index] * 0.2;
    color = color + spectrum_boost;

    return vec4<f32>(color, 1.0);
}