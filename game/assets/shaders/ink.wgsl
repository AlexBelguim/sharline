// INK OUTLINES (val_etf/src/render/ink.rs, a style test): dark lines where the depth bends (silhouettes and creases)
// and, near the camera, where the colour jumps. Runs before TAA, so TAA smooths the lines like the rest of the frame.
//
// The depth is Bevy's reverse-Z infinite projection: device depth = near / distance. That is linear across the screen
// on any flat surface, so its second difference is zero on a plane and large on an edge or a crease, whatever the
// distance. Lines fade out with distance so far detail does not turn to noise.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct Ink {
    // rgb: the line colour (linear), a: strength
    colour: vec4<f32>,
    // x: near plane (m), y: line width (px at 1080p), z/w: depth edge start / full (relative second difference)
    depth: vec4<f32>,
    // x/y: colour edge start / full, z: colour edge strength, w: colour edges are gone past this distance (m)
    tint: vec4<f32>,
    // x/y: distance fade start / end (m), z: strength left past the end, w: the colour lines' fade start (m)
    fade: vec4<f32>,
    // x: the first-person gun is closer than this (m), y: its line width as a share of the world's, zw: unused
    near_view: vec4<f32>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> ink: Ink;
#ifdef MULTISAMPLED
@group(0) @binding(3) var depth_tex: texture_depth_multisampled_2d;
#else
@group(0) @binding(3) var depth_tex: texture_depth_2d;
#endif

fn raw_depth(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth_tex));
    let q = clamp(p, vec2<i32>(0), size - vec2<i32>(1));
    return textureLoad(depth_tex, q, 0);
}

fn colour_at(p: vec2<i32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(screen));
    let q = clamp(p, vec2<i32>(0), size - vec2<i32>(1));
    let c = textureLoad(screen, q, 0).rgb;
    // compare colours as they will look, not as HDR light
    return c / (vec3<f32>(1.0) + c);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(screen));
    let p = vec2<i32>(in.position.xy);
    let src = textureLoad(screen, p, 0);

    let d = raw_depth(p);
    // the sky (depth 0) has no lines of its own; a surface next to it draws the silhouette
    let dist = select(ink.depth.x / max(d, 1e-7), 1e6, d <= 0.0);

    var w = ink.depth.y * size.y / 1080.0;
    if dist < ink.near_view.x {
        w = w * ink.near_view.y;
    }
    let s = max(1, i32(round(w)));

    let l = raw_depth(p - vec2<i32>(s, 0));
    let r = raw_depth(p + vec2<i32>(s, 0));
    let u = raw_depth(p - vec2<i32>(0, s));
    let b = raw_depth(p + vec2<i32>(0, s));
    let dc = max(d, max(max(l, r), max(u, b)) * 0.5);
    let bend = (abs(l + r - 2.0 * d) + abs(u + b - 2.0 * d)) / max(dc, 1e-7);
    var e = smoothstep(ink.depth.z, ink.depth.w, bend);

    // colour lines: only near, where they read as drawn detail and not as noise
    if ink.tint.z > 0.0 && dist < ink.tint.w {
        let c = colour_at(p);
        let jump = length(c - colour_at(p - vec2<i32>(s, 0))) + length(c - colour_at(p + vec2<i32>(0, s)));
        let near_share = 1.0 - smoothstep(ink.fade.w, ink.tint.w, dist);
        e = max(e, smoothstep(ink.tint.x, ink.tint.y, jump) * ink.tint.z * near_share);
    }

    let far = mix(1.0, ink.fade.z, smoothstep(ink.fade.x, ink.fade.y, dist));
    e = e * far * ink.colour.a;
    return vec4<f32>(mix(src.rgb, ink.colour.rgb, e), src.a);
}
