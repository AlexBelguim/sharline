// Smoke clouds and molotov fires (val_etf/src/render/throw_fx.rs): the hedges' card approach (foliage.wgsl) for
// volumes. One mesh per cloud or fire, a StandardMaterial extension whose own vertex and fragment stages replace
// the PBR ones (alpha blended smoke, additive fire; neither is in a prepass or casts a shadow).
//
// Smoke: a low dome of puff cards facing the camera, on the ground (playtest round 4: "down on the ground, not an
// orb floating above it", "fluffy"). The vertex stage spreads the dome out along the ground and raises it (slower),
// keeps each puff on the ground under its place (the CPU's ground height per puff; a plane through the base while
// it spreads), drifts the puffs and lights each one for the cloud (light wrap on the dome's normal, light through
// the smoke toward the sun, a sun visibility per puff baked on the CPU against the level). The fragment stage draws
// the puff itself, procedurally (no painted disc): a soft round falloff broken by a little value-noise fbm that turns
// and drifts slowly, lit as a ball (its sun side lighter, its far side and its underside darker, a slightly darker
// rim); then it cuts the bullet tunnels and fades the puff out toward the ground under it (and, with a depth prepass,
// where it meets any surface). Puffs right at the camera vanish (no card in the face; GPU work bounded).
//
// Fire: a patch of burning ground (flat glowing blobs lying on it, covering the whole burning disc), flame cards
// standing up from it and turning to the camera, flickering, and small ember sparks rising and fading. Unlit and
// additive, like the streak aura's embers.
//
// Vertex data: POSITION the card's centre (mesh space, the full-size cloud or fire), NORMAL its outward normal,
// UV_0 the atlas, UV_1 the corner's offset from the centre in metres (flames: from the foot), COLOR r = sun
// visibility (smoke) or heat (fire), g = shade, b = the ground under the puff over the base (smoke) or 0 flame,
// 1 ember, 2 burning ground (fire), a = a random phase. A smoke puff's NORMAL is scaled by its opacity.

#import bevy_pbr::{
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::{position_world_to_clip, depth_ndc_to_view_z},
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    pbr_types,
    pbr_functions::main_pass_post_lighting_processing,
}
#ifdef DEPTH_PREPASS
#ifndef MULTISAMPLED
#import bevy_pbr::prepass_utils::prepass_depth
#endif
#endif

const TAU: f32 = 6.283185307179586;
const TUNNELS: u32 = 8u;

struct ThrowFx {
    // x: kind (0 smoke, 1 fire), y: growth (smoke size / fire spread, 0..1), z: alpha (smoke density, the fire's
    // burn-out), w: the area's age (s)
    state: vec4<f32>,
    // smoke: x young puff scale, y drift (m), z swirl (rad/s), w puff roll (rad/s)
    // fire: x flicker (share of the height), y flicker rate low (Hz), z high (Hz), w ember size (m)
    motion: vec4<f32>,
    // smoke: x wrap, y translucency, z translucency power, w spread while thinning
    // fire: x ember rise (m), y ember rise time (s), z flame glow, w ember glow
    shape: vec4<f32>,
    // rgb: the puffs' albedo / the flames' tint; a: the puffs' opacity
    tint: vec4<f32>,
    // rgb: the embers' tint
    tint2: vec4<f32>,
    // xyz: toward the sun; w: 1 with a sun
    sun_dir: vec4<f32>,
    // rgb: the sun's diffuse light (exposed, over PI)
    sun: vec4<f32>,
    // smoke: rgb the ambient light (exposed); fire: rgb the burning ground's colour, w its glow
    ambient: vec4<f32>,
    // x, y: puffs fade out from y to x metres from the camera (and vanish closer); z: soft depth (m);
    // w: live bullet tunnels
    fade: vec4<f32>,
    // x: tunnel radius (m), y: its soft edge (m)
    tunnel: vec4<f32>,
    // smoke: x the dome's rise (0..1), y the ground fade (m), z the puff noise's frequency, w its turning (rad/s)
    smoke: vec4<f32>,
    // smoke: x the rim's darkness, y the self-shadow, z the underside's shade, w the edge's noise
    smoke2: vec4<f32>,
    // a bullet line through the cloud: xyz its ends, w (of a) how open it is
    tunnel_a: array<vec4<f32>, 8>,
    tunnel_b: array<vec4<f32>, 8>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> fx: ThrowFx;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var atlas_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var atlas_sampler: sampler;

fn rotate2(p: vec2<f32>, a: f32) -> vec2<f32> {
    let s = sin(a);
    let c = cos(a);
    return vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
}

fn hash2(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

// Smooth value noise (0..1).
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash2(i);
    let b = hash2(i + vec2<f32>(1.0, 0.0));
    let c = hash2(i + vec2<f32>(0.0, 1.0));
    let d = hash2(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// Three octaves of it (0..1).
fn fbm2(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < 3; i = i + 1) {
        sum += amp * noise2(q);
        q = q * 2.03 + vec2<f32>(17.1, 9.2);
        amp *= 0.5;
    }
    return sum / 0.875;
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let data = vertex.color;
    let phase = data.a;
    let corner = vertex.uv_b;
    let t = fx.state.w;
    let growth = fx.state.y;
    let alpha = fx.state.z;
    let cam = view.world_position.xyz;
    let cam_right = view.world_from_view[0].xyz;
    let cam_up = view.world_from_view[1].xyz;

    var world: vec3<f32>;
    var color: vec4<f32>;
    var uv = vertex.uv;
    var uv_b = vertex.uv_b;
    var nrm = vec3<f32>(0.0, 1.0, 0.0);
    if fx.state.x < 0.5 {
        // ------------------------------------------------------------------ smoke
        // The dome spreads out along the ground (growth) and rises slower (rise), and spreads a little as it thins.
        // Each puff keeps to the ground under its place (data.b at full size; a plane through the base while it
        // spreads) and wanders slowly around its place; it never sinks below resting on that ground.
        let spread = 1.0 + fx.shape.w * (1.0 - alpha);
        let rise = fx.smoke.x;
        let half = abs(corner.x);
        let breathe = 1.0 + 0.06 * sin(t * 0.7 + phase * 9.0);
        let scale = mix(fx.motion.x, 1.0, growth) * spread * breathe;
        let out_by = growth * spread;
        let ground_here = data.b * out_by;
        let above = max((vertex.position.y - data.b) * rise, half * 0.6 * scale);
        let orbit = phase * TAU + t * fx.motion.z * (0.6 + phase * 0.8);
        let wander = vec3<f32>(cos(orbit), sin(t * 0.23 + phase * 4.3) * 0.25, sin(orbit)) * fx.motion.y * growth;
        let local = vec3<f32>(vertex.position.x * out_by, ground_here + above, vertex.position.z * out_by) + wander;
        let centre = (world_from_local * vec4<f32>(local, 1.0)).xyz;
        let origin = (world_from_local * vec4<f32>(0.0, 0.0, 0.0, 1.0)).xyz;
        let dist = distance(cam, centre);
        // Close to the camera a puff fades out, then vanishes (a degenerate card draws nothing).
        let near = smoothstep(fx.fade.x, fx.fade.y, dist);
        let keep = select(0.0, 1.0, dist > fx.fade.x);
        let size = scale * keep;
        world = centre + (cam_right * corner.x + cam_up * corner.y) * size;

        // Lit for the cloud, per puff: the dome's outward normal with light wrap, light through the smoke toward the
        // sun, the puff's sun visibility (CPU); the fragment stage lights the puff itself as a ball.
        let opacity = length(vertex.normal);
        let n = normalize((world_from_local * vec4<f32>(vertex.normal, 0.0)).xyz + vec3<f32>(0.0, 1e-4, 0.0));
        let wrap = fx.shape.x;
        let L = fx.sun_dir.xyz;
        let diffuse = max((dot(n, L) + wrap) / (1.0 + wrap), 0.0);
        let v = normalize(cam - centre);
        let back = pow(saturate(dot(-v, L)), fx.shape.z) * fx.shape.y;
        let lit = data.r * fx.sun_dir.w;
        color = vec4<f32>(diffuse * lit, data.g, back * lit, fx.tint.a * alpha * near * opacity);
        // The fragment stage's puff: its corner (-1..1, screen aligned), its phase and the ground under it (world
        // height), its middle's height and its half size.
        uv = sign(corner);
        uv_b = vec2<f32>(phase, origin.y + ground_here);
        nrm = vec3<f32>(centre.y, max(half * size, 1e-3), 0.0);
    } else {
        // ------------------------------------------------------------------ fire
        // Every card sits on the ground under its place (its height over the fire's ground point, at full spread).
        let local = vertex.position * vec3<f32>(growth, growth, growth);
        if data.b < 0.5 {
            // A flame: stands up from the ground and turns to the camera about the vertical, flickering.
            let hz = mix(fx.motion.y, fx.motion.z, phase);
            let flicker = 1.0 + fx.motion.x * sin(t * hz * TAU + phase * 13.0);
            let height = alpha * flicker * mix(0.35, 1.0, growth);
            let foot = (world_from_local * vec4<f32>(local, 1.0)).xyz;
            let to_cam = cam - foot;
            let right = normalize(vec3<f32>(to_cam.z, 0.0, -to_cam.x) + vec3<f32>(1e-4, 0.0, 0.0));
            let rise = corner.y * height;
            let sway = sin(t * 2.3 + phase * 7.0) * 0.12 * rise;
            world = foot + right * (corner.x * mix(0.6, 1.0, alpha) + sway) + vec3<f32>(0.0, rise, 0.0);
            let heat = data.r;
            color = vec4<f32>(fx.tint.rgb * fx.shape.z * (0.65 + 0.35 * heat), alpha);
        } else if data.b < 1.5 {
            // An ember: rises from the flames and burns out.
            let up = fract(t / max(fx.shape.y, 0.05) + phase);
            let rising = local + vec3<f32>(sin(up * 5.0 + phase * 9.0) * 0.15, up * fx.shape.x, cos(up * 4.0 + phase * 7.0) * 0.15);
            let centre = (world_from_local * vec4<f32>(rising, 1.0)).xyz;
            let size = fx.motion.w * (1.0 - up) * alpha;
            world = centre + (cam_right * corner.x + cam_up * corner.y) * size;
            color = vec4<f32>(fx.tint2.rgb * fx.shape.w, alpha * (1.0 - up));
        } else {
            // Burning ground: a glowing blob lying flat on the ground (a little above it), turning slowly, growing
            // with the spread and pulsing gently; it covers the whole burning disc.
            let foot = (world_from_local * vec4<f32>(local, 1.0)).xyz;
            let a = phase * TAU + t * 0.15;
            let s = sin(a);
            let c = cos(a);
            let o = vec2<f32>(corner.x * c - corner.y * s, corner.x * s + corner.y * c) * mix(0.4, 1.0, growth);
            world = foot + vec3<f32>(o.x, 0.04, o.y);
            let pulse = 0.85 + 0.15 * sin(t * 2.7 + phase * 11.0);
            color = vec4<f32>(fx.ambient.rgb * fx.ambient.w * (0.6 + 0.4 * data.r) * pulse, alpha);
        }
    }

    out.world_position = vec4<f32>(world, 1.0);
    out.position = position_world_to_clip(world);
    if fx.state.x < 0.5 {
        out.world_normal = nrm;
    } else {
        out.world_normal = normalize(cam - world);
    }
#ifdef VERTEX_UVS_A
    out.uv = uv;
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = uv_b;
#endif
#ifdef VERTEX_COLORS
    out.color = color;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
    return out;
}

// Distance from `p` to the segment `a..b`.
fn segment_distance(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> f32 {
    let ab = b - a;
    let s = saturate(dot(p - a, ab) / max(dot(ab, ab), 1e-6));
    return distance(p, a + ab * s);
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    // Sampled for every card (uniform control flow); the smoke's puffs do not use it.
    let tex = textureSample(atlas_texture, atlas_sampler, in.uv);
    let smoke = fx.state.x < 0.5;
    var rgb: vec3<f32>;
    var a = tex.a * in.color.a;
    if smoke {
        // The puff: a soft round falloff, its edge broken by noise that turns (each puff its own way) and drifts.
        let q = in.uv;
        let phase = in.uv_b.x;
        let t = fx.state.w;
        let turn = phase * TAU + t * fx.smoke.w * (phase * 2.0 - 1.0);
        let np = rotate2(q, turn) * fx.smoke.z + vec2<f32>(phase * 37.0 + t * 0.05, phase * 91.0 - t * 0.03);
        let fluff = fbm2(np);
        let r = length(q);
        let edge = r + (fluff - 0.5) * fx.smoke2.w;
        let body = (1.0 - smoothstep(0.45, 0.95, edge)) * (1.0 - smoothstep(0.8, 1.0, r));
        let dens = body * (0.75 + 0.25 * fluff);
        // Lit as a ball: lighter toward the sun, darker on its far side (self-shadow), underneath and at its rim.
        let right = view.world_from_view[0].xyz;
        let up = view.world_from_view[1].xyz;
        let toward_cam = view.world_from_view[2].xyz;
        let L = fx.sun_dir.xyz;
        let ball = vec3<f32>(q * 0.85, sqrt(saturate(1.0 - r * r)));
        let facing = dot(ball, vec3<f32>(dot(L, right), dot(L, up), dot(L, toward_cam))) + (fluff - 0.5) * 0.5;
        let self_lit = mix(1.0 - fx.smoke2.y, 1.0, saturate(facing * 0.5 + 0.5));
        let mid_y = in.world_normal.x;
        let half = in.world_normal.y;
        let under = mix(fx.smoke2.z, 1.0, smoothstep(mid_y - half, mid_y + half * 0.4, in.world_position.y));
        let rim = mix(fx.smoke2.x, 1.0, 1.0 - smoothstep(0.35, 0.95, edge));
        let shade = self_lit * under * rim;
        let albedo = fx.tint.rgb * in.color.g;
        let sun = fx.sun.rgb * (in.color.r * shade + in.color.b * (1.0 - 0.6 * dens));
        rgb = albedo * (fx.ambient.rgb * mix(0.7, 1.0, under * rim) + sun);
        a = in.color.a * dens;
        // Fades out toward the ground under it: no hard line where the cloud meets the ground.
        if fx.smoke.y > 0.0 {
            a *= smoothstep(0.0, fx.smoke.y, in.world_position.y - in.uv_b.y);
        }
        // Bullet tunnels: puffs near a recent bullet line fade away, a clear tube along it.
        let n = min(u32(fx.fade.w), TUNNELS);
        let p = in.world_position.xyz;
        for (var i = 0u; i < n; i = i + 1u) {
            let ta = fx.tunnel_a[i];
            let d = segment_distance(p, ta.xyz, fx.tunnel_b[i].xyz);
            let clear = 1.0 - smoothstep(fx.tunnel.x - fx.tunnel.y, fx.tunnel.x + fx.tunnel.y, d);
            a *= 1.0 - clear * ta.w;
        }
    } else {
        // Hot cores go yellow-white.
        let heat = tex.r;
        rgb = in.color.rgb * mix(vec3<f32>(1.0), vec3<f32>(1.6, 1.5, 1.2), heat * heat) * heat;
    }
#ifdef DEPTH_PREPASS
#ifndef MULTISAMPLED
    // Soft where a card meets the level.
    if fx.fade.z > 0.0 {
        let scene_z = depth_ndc_to_view_z(prepass_depth(in.position, 0u));
        let card_z = depth_ndc_to_view_z(in.position.z);
        a *= saturate((card_z - scene_z) / fx.fade.z);
    }
#endif
#endif
    if a < 0.003 {
        discard;
    }
    var pbr_input = pbr_types::pbr_input_new();
    pbr_input.world_position = in.world_position;
    pbr_input.frag_coord = in.position;
    if smoke {
        pbr_input.material.flags = pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    } else {
        pbr_input.material.flags = pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(rgb, a));
    return out;
}
