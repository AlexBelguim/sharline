// A holographic sight's aiming mark (src/weapon_models/optic_view.rs `ReticleMaterial`). The mesh is the sight's pane;
// the mark is drawn at infinity along the gun's own forward axis, so it covers the same spot of the world wherever the
// eye is behind the glass, and only turning the gun moves it. Sizes are tangents of angles in the view; lines keep a
// least width in pixels, so they stay fine and sharp at every resolution.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_functions::get_world_from_local,
    mesh_view_bindings::view,
}

struct Reticle {
    // rgb: linear colour times brightness, a: how much of the background it covers
    color: vec4<f32>,
    // x: ring radius, y: dot radius, z: tick length, w: glow radius (tangents)
    shape: vec4<f32>,
    // x: line width (px), y: least dot diameter (px), z: glow strength, w: speckle
    look: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Reticle;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1130));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn grain(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), p - i);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), f.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let model = get_world_from_local(in.instance_index);
    // the exports' muzzle is glTF +Z, up +Y (Blender -Y, +Z)
    let ahead = normalize((model * vec4<f32>(0.0, 0.0, 1.0, 0.0)).xyz);
    let up0 = normalize((model * vec4<f32>(0.0, 1.0, 0.0, 0.0)).xyz);
    let right = normalize(cross(ahead, up0));
    let up = cross(right, ahead);
    let d = normalize(in.world_position.xyz - view.world_position);
    let depth = dot(d, ahead);
    let p = vec2<f32>(dot(d, right), dot(d, up)) / max(depth, 1e-3);
    // one screen pixel in tangents
    let px = max(length(vec2<f32>(dpdx(p.x), dpdy(p.x))), 1e-6);
    if depth < 0.2 {
        discard;
    }

    let r = length(p);
    let half_line = m.look.x * 0.5 * px;
    let ring = abs(r - m.shape.x) - half_line;
    let dot_r = max(m.shape.y, m.look.y * 0.5 * px);
    let spot = r - dot_r;
    // four short ticks standing outward on the ring
    let a = abs(p);
    let along = max(a.x, a.y) - m.shape.x;
    let across = min(a.x, a.y);
    let tick = max(across - half_line, max(-along, along - m.shape.z));
    // a plain dot sight has no ring
    let dist = select(min(min(ring, spot), tick), spot, m.shape.x <= 0.0);

    let core = saturate(0.5 - dist / px);
    let glow = m.look.z * exp(-max(dist, 0.0) / max(m.shape.w, px));
    // laser light is grainy: a fine still speckle over the lines
    let s = 1.0 + m.look.w * (grain(p / (px * 1.7)) - 0.5) * 2.0;
    let light = core * s + glow;
    let alpha = saturate(core * m.color.a + glow * 0.25);
    return vec4<f32>(m.color.rgb * light, alpha);
}
