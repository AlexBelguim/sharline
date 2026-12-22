// The main menu's page (src/menu/front.rs): two pictures side by side, cut by the wordmark's slash run down the whole
// screen. The picked side is open and in full colour, the other is narrow, pale and navy. `pick` slides between them.
// Lengths are px of the 1920 x 1080 page; colours are mixed in sRGB, as the page was drawn.

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct FrontUniform {
    // x: 0 the left side is picked .. 1 the right; y: how far the pointer is on the unpicked side (0..1)
    pick: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: FrontUniform;
@group(1) @binding(1) var left_texture: texture_2d<f32>;
@group(1) @binding(2) var left_sampler: sampler;
@group(1) @binding(3) var right_texture: texture_2d<f32>;
@group(1) @binding(4) var right_sampler: sampler;

const INK = vec3<f32>(0.047, 0.078, 0.141);
const SHADE = vec3<f32>(0.035, 0.063, 0.125);
const NAVY_LOW = vec3<f32>(0.039, 0.086, 0.212);
const NAVY = vec3<f32>(0.047, 0.118, 0.290);

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(max(c, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

// From `a` at 0 to `b` at `end`, then `b`.
fn ramp(a: f32, b: f32, start: f32, end: f32, x: f32) -> f32 {
    return mix(a, b, clamp((x - start) / (end - start), 0.0, 1.0));
}

// The picked side: dark where its text sits (the foot, and the right side's edge), clear in the middle.
fn lit(c: vec3<f32>, up: f32, from_right: f32, right: f32) -> vec3<f32> {
    let foot = select(ramp(0.52, 0.0, 0.30, 0.58, up), ramp(0.86, 0.52, 0.0, 0.30, up), up < 0.30);
    let head = ramp(0.60, 0.0, 0.0, 0.18, 1.0 - up);
    let edge = right * select(ramp(0.50, 0.0, 0.26, 0.50, from_right), ramp(0.78, 0.50, 0.0, 0.26, from_right), from_right < 0.26);
    let keep = (1.0 - foot) * (1.0 - head) * (1.0 - edge);
    return mix(SHADE, c, keep);
}

// The other side: pale, dim and under navy; it clears a little under the pointer.
fn dimmed(c: vec3<f32>, up: f32) -> vec3<f32> {
    let grey = dot(c, vec3(0.2126, 0.7152, 0.0722));
    let pale = mix(vec3(grey), c, 0.55) * 0.7;
    let low = clamp(up / 0.6, 0.0, 1.0);
    let high = clamp((up - 0.6) / 0.4, 0.0, 1.0);
    let a = mix(mix(0.86, 0.50, low), 0.66, high) - 0.16 * m.pick.y;
    return mix(pale, mix(mix(NAVY_LOW, NAVY, low), NAVY_LOW, high), a);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // the page's px on this window (ui_kit `ui_scale_for`)
    let scale = min(in.size.x / 1920.0, in.size.y / 1080.0);
    let page = in.size / scale;
    let p = in.uv * page;
    let to_right = m.pick.x;
    // the pictures cover the page (16:9) and slide with the slash
    let wide = max(page.x, page.y * 16.0 / 9.0);
    let pic = vec2(wide, wide * 9.0 / 16.0);
    let k = page.x / 1920.0;
    let centred = (page - pic) * 0.5;
    let left_uv = (p - centred - vec2(mix(0.0, -430.0, to_right) * k, 0.0)) / pic;
    let right_uv = (p - centred - vec2(mix(830.0, 350.0, to_right) * k, 0.0)) / pic;
    let left_c = to_srgb(textureSampleLevel(left_texture, left_sampler, left_uv, 0.0).rgb);
    let right_c = to_srgb(textureSampleLevel(right_texture, right_sampler, right_uv, 0.0).rgb);
    let up = 1.0 - in.uv.y;
    let left_side = mix(lit(left_c, up, 1.0 - in.uv.x, 0.0), dimmed(left_c, up), to_right);
    let right_side = mix(dimmed(right_c, up), lit(right_c, up, 1.0 - in.uv.x, 1.0), to_right);
    // the slash: 280 px over the page's height, 8 px of ink between the two
    let cut = mix(1290.0, 910.0, to_right) * k - 280.0 * in.uv.y * (page.y / 1080.0);
    let aa = 0.5 / scale;
    let past_left = smoothstep(cut - aa, cut + aa, p.x);
    let in_right = smoothstep(cut + 8.0 - aa, cut + 8.0 + aa, p.x);
    let c = mix(mix(left_side, INK, past_left), right_side, in_right);
    return vec4(to_linear(c), 1.0);
}
