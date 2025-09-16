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

fn noise(p: vec2<f32>) -> f32 {
    let K1 = vec2<f32>(23.14069263277926, 2.665144142690225);
    return fract(cos(dot(p, K1)) * 12345.6789);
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
    let speed = uniforms.effect_params[0] * 0.5;
    let zoom = uniforms.effect_params[2];
    let color_shift = uniforms.effect_params[3];
    let warp_intensity = uniforms.effect_params[5];

    // Scale UV
    uv = uv * zoom;

    // Time with audio influence
    let audio_time = uniforms.time + bass * 5.0;

    // Classic plasma calculation
    let plasma1 = sin(uv.x * 10.0 + audio_time * speed);
    let plasma2 = sin(10.0 * (uv.x * sin(audio_time * 0.7) + uv.y * cos(audio_time * 0.3)));
    let plasma3 = sin(sqrt(100.0 * (uv.x * uv.x + uv.y * uv.y) + 1.0) + audio_time * speed * 2.0);

    // Audio-reactive distortion
    let distortion_x = sin(uv.y * 5.0 + mid * 10.0) * warp_intensity * 0.1;
    let distortion_y = cos(uv.x * 5.0 + high * 10.0) * warp_intensity * 0.1;

    let distorted_uv = uv + vec2<f32>(distortion_x, distortion_y);
    let plasma4 = sin(distorted_uv.x * 15.0 + distorted_uv.y * 15.0 + audio_time * speed * 1.5);

    // Combine plasma layers
    let plasma_value = (plasma1 + plasma2 + plasma3 + plasma4) * 0.25;

    // Audio-reactive color palette
    let hue = color_shift + plasma_value * 0.2 + uniforms.time * 0.05;
    let saturation = 0.7 + mid * 0.3;
    let brightness = (plasma_value * 0.5 + 0.5) * (0.6 + bass * 0.4);

    var color = hsv2rgb(hue % 1.0, saturation, brightness);

    // Add audio spectrum overlay
    let spectrum_pos = (uv.x + 1.0) * 0.5 * 64.0;
    let spectrum_index = i32(spectrum_pos) % 64;
    let spectrum_strength = uniforms.audio_levels[spectrum_index];

    // Create vertical bars for spectrum
    let bar_width = 2.0 / 64.0;
    let bar_x = f32(spectrum_index) / 64.0 * 2.0 - 1.0;
    if (abs(uv.x - bar_x) < bar_width && uv.y < (spectrum_strength * 2.0 - 1.0)) {
        color = color + vec3<f32>(0.3, 0.5, 0.8) * spectrum_strength;
    }

    // Pulsing effect based on overall audio level
    let overall_level = (bass + mid + high) / 3.0;
    let pulse = sin(uniforms.time * 10.0) * overall_level * 0.2;
    color = color * (1.0 + pulse);

    return vec4<f32>(color, 1.0);
}