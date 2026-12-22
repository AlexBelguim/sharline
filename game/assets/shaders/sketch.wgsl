// The sketch paper (val_etf/src/render/sketch.rs, sketch.ron): while the robot works a throw out, the world is a cheap
// picture (coarse blocks, few steps of light, little colour, a cold tint, its edges penned in) and the sums drawn on it
// stay sharp. One pass, before TAA. Two marks tell it what to leave alone:
// - pen lines are drawn far brighter than anything in the world (sketch.rs `PEN`) and come out here at their own colour;
// - a player's body writes a low alpha (ally_rim.wgsl), so players stay clear and bright; smoke over them covers it.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Sketch {
    // x: how much of it (0..1), y: block width (px at 1080p), z: steps of light, w: colour left
    look: vec4<f32>,
    // rgb: added in the dark, w: edge start
    dark: vec4<f32>,
    // rgb: times the light, w: edge full
    light: vec4<f32>,
    // x: edge strength, y: a body's brightness, z: a pen line's brightness, w: unused
    more: vec4<f32>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var<uniform> s: Sketch;

fn load(p: vec2<i32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(screen));
    return textureLoad(screen, clamp(p, vec2<i32>(0), size - vec2<i32>(1)), 0);
}

fn top(c: vec3<f32>) -> f32 {
    return max(c.r, max(c.g, c.b));
}

// As it will look, 0..1, and back to light.
fn seen(c: vec3<f32>) -> vec3<f32> {
    return c / (vec3<f32>(1.0) + c);
}

fn unseen(c: vec3<f32>) -> vec3<f32> {
    let x = clamp(c, vec3<f32>(0.0), vec3<f32>(0.96));
    return x / (vec3<f32>(1.0) - x);
}

// The world at a block, dodging a pen line that crosses it.
fn world(p: vec2<i32>, by: i32) -> vec3<f32> {
    let a = load(p).rgb;
    let b = load(p + vec2<i32>(by, by)).rgb;
    return seen(select(a, b, top(b) < top(a)));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let src = load(p);
    let pen = smoothstep(s.more.z * 0.25, s.more.z * 0.6, top(src.rgb));
    let block = max(1, i32(round(s.look.y * f32(textureDimensions(screen).y) / 1080.0)));
    let q = (p / block) * block + vec2<i32>(block / 2);

    let c = world(q, block);
    let grey = vec3<f32>(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)));
    var out = mix(grey, c, s.look.w);
    out = floor(out * s.look.z + vec3<f32>(0.5)) / s.look.z;
    out = out * s.light.rgb + s.dark.rgb;
    let jump = length(c - world(q + vec2<i32>(block, 0), block)) + length(c - world(q + vec2<i32>(0, block), block));
    out = out + s.light.rgb * smoothstep(s.dark.w, s.light.w, jump) * s.more.x;

    let body = 1.0 - smoothstep(0.35, 0.75, src.a);
    let clear = min(src.rgb, vec3<f32>(8.0)) * s.more.y;
    let page = mix(unseen(out), clear, body);
    let picture = mix(min(src.rgb, vec3<f32>(60.0)), page, s.look.x);
    let line = src.rgb / max(top(src.rgb), 1e-3);
    return vec4<f32>(mix(picture, line * 1.4, pen), src.a);
}
