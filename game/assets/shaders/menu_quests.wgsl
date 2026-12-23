// The menu's Quests page and the pages over it (src/menu/quests.rs, over.rs): the navy list on the left, the quest's place on the right, cut by the
// wordmark's slash. Lengths are px of the 1920 x 1080 page; colours are mixed in sRGB, as the page was drawn.

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct PlaceUniform {
    // x: how much darker the picture is (0..1); y: how much further right the slash is, px
    shade: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: PlaceUniform;
@group(1) @binding(1) var place_texture: texture_2d<f32>;
@group(1) @binding(2) var place_sampler: sampler;

const INK = vec3<f32>(0.047, 0.078, 0.141);
const SHADE = vec3<f32>(0.035, 0.063, 0.125);
const LIST_TOP = vec3<f32>(0.082, 0.141, 0.278);
const LIST_FOOT = vec3<f32>(0.047, 0.086, 0.188);

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(max(c, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

fn ramp(a: f32, b: f32, start: f32, end: f32, x: f32) -> f32 {
    return mix(a, b, clamp((x - start) / (end - start), 0.0, 1.0));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let scale = min(in.size.x / 1920.0, in.size.y / 1080.0);
    let page = in.size / scale;
    let p = in.uv * page;
    let k = page.x / 1920.0;
    let wide = max(page.x, page.y * 16.0 / 9.0);
    let pic = vec2(wide, wide * 9.0 / 16.0);
    let uv = (p - (page - pic) * 0.5 - vec2(400.0 * k, 0.0)) / pic;
    let c = to_srgb(textureSampleLevel(place_texture, place_sampler, uv, 0.0).rgb);
    let from_right = 1.0 - in.uv.x;
    let up = 1.0 - in.uv.y;
    // dark where the story sits: the right side and the foot
    let edge = select(ramp(0.60, 0.0, 0.32, 0.62, from_right), ramp(0.86, 0.60, 0.0, 0.32, from_right), from_right < 0.32);
    let foot = ramp(0.75, 0.0, 0.0, 0.40, up);
    let head = ramp(0.60, 0.0, 0.0, 0.18, in.uv.y);
    let place = mix(SHADE, c, (1.0 - edge) * (1.0 - foot) * (1.0 - head) * (1.0 - m.shade.x));
    let list = mix(LIST_TOP, LIST_FOOT, in.uv.y);
    let cut = (940.0 + m.shade.y) * k - 280.0 * in.uv.y * (page.y / 1080.0);
    let aa = 0.5 / scale;
    let past = smoothstep(cut - aa, cut + aa, p.x);
    let on_place = smoothstep(cut + 8.0 - aa, cut + 8.0 + aa, p.x);
    return vec4(to_linear(mix(mix(list, INK, past), place, on_place)), 1.0);
}
