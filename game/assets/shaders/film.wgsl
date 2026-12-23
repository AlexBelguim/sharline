// A film's picture (src/film/mod.rs): the decoder's three planes to colour, fitted to the screen with black around it,
// and its grain, which is left out of the file because it would cost more than the picture.

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct FilmUniform {
    // x: the picture's width / height; y: grain (share of white); z: the grain's seed; w: 0 = no picture yet
    a: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: FilmUniform;
@group(1) @binding(1) var luma: texture_2d<f32>;
@group(1) @binding(2) var smooth_sampler: sampler;
@group(1) @binding(3) var blue: texture_2d<f32>;
@group(1) @binding(4) var red: texture_2d<f32>;

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

fn noise(p: vec2<f32>, seed: f32) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031 + seed * 0.317);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // The whole picture, as large as fits.
    let screen = in.size.x / in.size.y;
    let fit = select(vec2(screen / m.a.x, 1.0), vec2(1.0, m.a.x / screen), screen < m.a.x);
    let uv = (in.uv - 0.5) * fit + 0.5;
    let y = textureSampleLevel(luma, smooth_sampler, uv, 0.0).r;
    let cb = textureSampleLevel(blue, smooth_sampler, uv, 0.0).r - 128.0 / 255.0;
    let cr = textureSampleLevel(red, smooth_sampler, uv, 0.0).r - 128.0 / 255.0;
    if m.a.w < 0.5 || any(uv < vec2(0.0)) || any(uv > vec2(1.0)) {
        return vec4(0.0, 0.0, 0.0, 1.0);
    }
    // BT.709, limited range.
    let l = (y - 16.0 / 255.0) * 1.16438;
    var c = vec3(l + 1.79274 * cr, l - 0.21325 * cb - 0.53291 * cr, l + 2.11240 * cb);
    let grain = noise(floor(uv * vec2(1080.0 * m.a.x, 1080.0)), m.a.z) - 0.5;
    c = clamp(c + grain * 2.0 * m.a.y, vec3(0.0), vec3(1.0));
    return vec4(to_linear(c), 1.0);
}
