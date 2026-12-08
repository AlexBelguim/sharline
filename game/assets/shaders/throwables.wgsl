// Smoke clouds and molotov fires (val_etf/src/render/throw_fx.rs): the hedges' card approach (foliage.wgsl) for
// volumes. One mesh per cloud or fire, a StandardMaterial extension whose own vertex and fragment stages replace
// the PBR ones (alpha blended smoke; premultiplied fire, so painted flames can both cover and glow; neither is in a
// prepass or casts a shadow). Everything is drawn procedurally here: no texture.
//
// Smoke: a low dome of puff cards facing the camera, on the ground (playtest round 4: "down on the ground, not an
// orb floating above it", "fluffy"). The vertex stage spreads the dome out along the ground and raises it (slower),
// keeps each puff on the ground under its place (the CPU's ground height per puff; a plane through the base while
// it spreads), drifts the puffs and lights each one for the cloud (light wrap on the dome's normal, light through
// the smoke toward the sun, a sun visibility per puff baked on the CPU against the level). The fragment stage draws
// the puff itself (`puff`): a soft round falloff broken by a little value-noise fbm that turns and drifts slowly,
// lit as a ball (its sun side lighter, its far side and its underside darker, a slightly darker rim); then it cuts
// the bullet tunnels and fades the puff out toward the ground under it (and, with a depth prepass, where it meets
// any surface). Puffs right at the camera vanish (no card in the face; GPU work bounded).
//
// Fire ("the flames look kind of bad still"): stylized painted fire. Flame tongues stand on the ground under their
// place and turn to the camera; each is a teardrop whose noise climbs it, swaying it and breaking its tip into licks,
// painted in crisp bands from a white-yellow core (low in its middle) through yellow and orange to a deep red rim.
// They flare up, settle and die down with the burn (the CPU's size curve) and flicker. Embers rise and burn out,
// some riding the wind; thin dark smoke wisps (the smoke's puff, small and dark) rise and drift. The scorch lies on
// the ground (tilted with it): a ragged char with glowing cracks and embers while it burns, cooling into a burnt
// mark after (its own mesh, drawn before the flames).
//
// EMP (throwables round; "make the emp vfx good"): a stylized electric pulse in the cel-and-ink look. A dome shooting
// out to the stun's reach (its rim in hard cel steps, a bright front band, field lines and crackle, an ink line on its
// silhouette), a hard white-blue flash star, a shock ring running out over the ground (a hard front, a flat band, an
// ink line ahead of it), lightning arcs lashing out in new directions, sparks thrown outward, and zaps lingering on
// the ground. The same lane draws the static crawling over a stunned robot and over our own gun (crawls and pops).
// Premultiplied: added light, only the ink lines have alpha.
//
// Gas (throwables round): toxic puff cards over the cells the gas fills (the smoke's puff, green-yellow, sized to stay
// clear of the walls), each fading in as the spread reaches its cell, and motes drifting in it. Alpha blended.
//
// Vertex data: POSITION the card's centre (mesh space, the full-size cloud or fire; a flame's foot), NORMAL its
// outward normal (smoke: scaled by its opacity; scorch: the ground's normal), UV_0 the corner's unit offset (-1..1;
// a flame's 0 at the foot, 1 at the tip), UV_1 the corner's offset in metres, COLOR r = sun visibility (smoke) or
// heat (fire), g = shade, b = the ground under the puff over the base (smoke) or the fire card's kind (0 flame,
// 1 ember, 2 scorch, 3 smoke wisp), a = a random phase.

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
    // x: kind (0 smoke, 1 fire, 2 EMP, 3 gas), y: growth (gas: its spread, m) (smoke size / fire spread, 0..1), z: alpha (smoke density, the fire's
    // burn-out, the scorch's fade), w: the area's age (s)
    state: vec4<f32>,
    // smoke: x young puff scale, y drift (m), z swirl (rad/s), w unused
    // fire: x flicker (share of the height), y flicker rate low (Hz), z high (Hz), w ember size (m)
    motion: vec4<f32>,
    // smoke: x wrap, y translucency, z translucency power, w spread while thinning
    // fire: x ember rise (m), y ember rise time (s), z flame glow, w ember glow
    shape: vec4<f32>,
    // smoke: rgb the puffs' albedo, a their opacity; fire: rgb the flames' yellow, a their red rim's opacity
    tint: vec4<f32>,
    // fire: rgb the embers' colour, a the share of drifters
    tint2: vec4<f32>,
    // smoke: xyz toward the sun, w 1 with a sun; fire: rgb the flames' core
    sun_dir: vec4<f32>,
    // smoke: rgb the sun's diffuse light (exposed, over PI); fire: rgb the flames' red rim, a how much licks break them
    sun: vec4<f32>,
    // smoke: rgb the ambient light (exposed); fire: rgb the scorch's glow colour, w its glow
    ambient: vec4<f32>,
    // smoke: x, y puffs fade out from y to x metres from the camera (and vanish closer), w live bullet tunnels;
    // fire: x, y, w where a flame's red rim, orange and yellow give way to the next band; z: soft depth (m)
    fade: vec4<f32>,
    // smoke: x tunnel radius (m), y its soft edge (m), z each puff's thickness (puffs' worth of smoke, 1 or more);
    // fire: rgb the char's colour, a its opacity
    tunnel: vec4<f32>,
    // smoke: x the dome's rise (0..1), y the ground fade (m), z the puff noise's frequency, w its turning (rad/s)
    // fire: x the flames' size (the burn's curve), y, z the wind (m/s, x and z), w the scorch's heat (0..1)
    smoke: vec4<f32>,
    // smoke: x the rim's darkness, y the self-shadow, z the underside's shade, w the edge's noise
    // fire: x a wisp's rise (m), y its rise time (s), z how much it grows, w its opacity
    smoke2: vec4<f32>,
    // fire: rgb the wisps' colour, a how fast the licks climb (flame heights per second)
    tint3: vec4<f32>,
    // a bullet line through the cloud: xyz its ends, w (of a) how open it is
    tunnel_a: array<vec4<f32>, 8>,
    tunnel_b: array<vec4<f32>, 8>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> fx: ThrowFx;

// `p` turned by `a` radians about the vertical.
fn rotate_y(p: vec3<f32>, a: f32) -> vec3<f32> {
    let s = sin(a);
    let c = cos(a);
    return vec3<f32>(p.x * c - p.z * s, p.y, p.x * s + p.z * c);
}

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

// A soft puff at `q` (-1..1 over its card): x its fluff noise, y its density, z its noise-broken edge distance.
fn puff(q: vec2<f32>, phase: f32, t: f32, scale: f32, spin: f32, edge_noise: f32) -> vec3<f32> {
    let turn = phase * TAU + t * spin * (phase * 2.0 - 1.0);
    let np = rotate2(q, turn) * scale + vec2<f32>(phase * 37.0 + t * 0.05, phase * 91.0 - t * 0.03);
    let fluff = fbm2(np);
    let r = length(q);
    let edge = r + (fluff - 0.5) * edge_noise;
    let body = (1.0 - smoothstep(0.45, 0.95, edge)) * (1.0 - smoothstep(0.8, 1.0, r));
    return vec3<f32>(fluff, body * (0.75 + 0.25 * fluff), edge);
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
        // The cloud's density (`alpha`) thins the puff in the fragment stage, after its thickness.
        color = vec4<f32>(diffuse * lit, data.g, back * lit, fx.tint.a * near * opacity);
        // The fragment stage's puff: its phase and the ground under it (world height), its middle's height and its
        // half size.
        uv_b = vec2<f32>(phase, origin.y + ground_here);
        nrm = vec3<f32>(centre.y, max(half * size, 1e-3), 0.0);
    } else if fx.state.x < 1.5 {
        // ------------------------------------------------------------------ fire
        // Every card sits on the ground under its place (its height over the fire's ground point, at full spread).
        let kind = data.b;
        let size = fx.smoke.x;
        let wind = vec3<f32>(fx.smoke.y, 0.0, fx.smoke.z);
        let foot = (world_from_local * vec4<f32>(vertex.position * growth, 1.0)).xyz;
        uv_b = vec2<f32>(phase, kind);
        if kind < 0.5 {
            // A flame tongue: stands up from the ground and turns to the camera about the vertical; its height
            // follows the burn (flare up, settle, die down) and flickers, and it leans a little with the wind.
            let hz = mix(fx.motion.y, fx.motion.z, phase);
            let flicker = 1.0 + fx.motion.x
                * (0.65 * sin(t * hz * TAU + phase * 13.0) + 0.35 * sin(t * hz * 2.7 * TAU + phase * 5.0));
            let height = alpha * flicker * size * mix(0.35, 1.0, growth);
            let to_cam = cam - foot;
            let right = normalize(vec3<f32>(to_cam.z, 0.0, -to_cam.x) + vec3<f32>(1e-4, 0.0, 0.0));
            // Its foot sinks a little into the ground: no straight bottom edge shows, on a slope either.
            let rise = corner.y * height - 0.12 * height;
            let width = mix(0.7, 1.0, alpha) * mix(0.85, 1.1, saturate(size));
            world = foot + right * corner.x * width + vec3<f32>(0.0, rise, 0.0) + wind * 0.05 * rise * rise;
            color = vec4<f32>(data.r, alpha, size, 1.0);
        } else if kind < 1.5 {
            // An ember: rises from the flames, wobbling, and burns out; drifters ride the wind farther and longer.
            let drifter = select(0.0, 1.0, fract(phase * 7.13) < fx.tint2.w);
            let life = max(fx.shape.y, 0.05) * (1.0 + drifter * 1.2);
            let u = fract(t / life + phase);
            let age = u * life;
            let wob = vec3<f32>(sin(age * 5.0 + phase * 9.0), 0.0, cos(age * 4.0 + phase * 7.0)) * 0.12 * (1.0 + u);
            let up = vec3<f32>(0.0, u * fx.shape.x * (1.0 + drifter * 0.5), 0.0);
            let centre = foot + up + wind * age * (0.35 + drifter * 0.9) + wob;
            let s = fx.motion.w * (1.0 - u * 0.6) * alpha * mix(0.5, 1.0, saturate(size));
            world = centre + (cam_right * corner.x + cam_up * corner.y) * s * 2.0;
            let fade = (1.0 - u) * smoothstep(0.0, 0.08, u);
            color = vec4<f32>(fx.tint2.rgb * fx.shape.w * fade * alpha, 0.0);
        } else if kind < 2.5 {
            // The scorch: a card lying on the ground under it (NORMAL: the ground's), spreading with the fire.
            let n = normalize(vertex.normal + vec3<f32>(0.0, 1e-4, 0.0));
            let t1 = normalize(vec3<f32>(n.y, -n.x, 0.0));
            let t2 = cross(t1, n);
            let o = rotate2(corner, phase * TAU) * mix(0.4, 1.0, growth);
            world = foot + t1 * o.x + t2 * o.y + n * 0.03;
            color = vec4<f32>(data.r, 0.0, 0.0, 1.0);
        } else {
            // A smoke wisp: a small dark puff rising from the flames, growing, drifting with the wind, thinning out.
            let life = max(fx.smoke2.y, 0.1);
            let u = fract(t / life + phase);
            let age = u * life;
            let wob = vec3<f32>(sin(age * 1.3 + phase * 6.0), 0.0, cos(age * 1.1 + phase * 4.0)) * 0.25 * u;
            let centre = foot + vec3<f32>(0.0, 0.5 * saturate(size) + u * fx.smoke2.x, 0.0) + wind * age * 0.8 + wob;
            let s = mix(0.6, 1.0 + fx.smoke2.z, u);
            world = centre + (cam_right * corner.x + cam_up * corner.y) * s;
            let a = fx.smoke2.w * smoothstep(0.0, 0.2, u) * (1.0 - u) * alpha * saturate(size);
            color = vec4<f32>(fx.tint3.rgb, a);
        }
    } else if fx.state.x < 2.5 {
        // ------------------------------------------------------------------ EMP
        // Lanes (throw_fx.rs `emp_uniform`, `static_uniform`): motion x the reach (m), y an arc's width (m), z the
        // sparks' speed (m/s), w a spark's size (m); shape x the sparks' gravity, y their life (s), w the arcs'
        // alpha; ambient x the ring's radius (m), y its width (m), z the flash's size (m), w the shell's cel steps;
        // smoke x the crawl's strike rate (Hz), y the arcs', z a crawl's width (m), w its alpha; smoke2 x the shell's
        // front, y the crawl's duty, z its hop round the axis (rad), w the shell's field lines; tint3 x a pop's glow,
        // y its size (m), z its gravity. COLOR b the card's kind (throw_fx.rs `emp_kind`).
        let kind = data.b;
        let origin = (world_from_local * vec4<f32>(0.0, 0.0, 0.0, 1.0)).xyz;
        let reach = fx.motion.x * growth;
        uv_b = vec2<f32>(phase, kind);
        if kind > 6.5 {
            // A crawl (static on a body, on a gun, on the ground) or a pop: at every strike it jumps within COLOR r
            // metres of its place (and round the axis by COLOR g of the hop) and goes off along a new, up-ish
            // direction (its NORMAL's length: a crawl's length, a pop's speed). It lights on `duty` of the strikes.
            let pop = kind > 7.5;
            let hz = fx.smoke.x * select(1.0, 0.5, pop) * mix(0.8, 1.25, phase);
            let cycle = t * hz + phase * 5.3;
            let n = floor(cycle);
            let u = fract(cycle);
            let on = select(0.0, 1.0, hash2(vec2<f32>(n, phase * 91.0)) < fx.smoke2.y);
            let h = vec3<f32>(
                hash2(vec2<f32>(n * 1.7 + 3.1, phase * 37.0)),
                hash2(vec2<f32>(n * 2.3 + 7.7, phase * 53.0)),
                hash2(vec2<f32>(n * 0.7 + 1.3, phase * 17.0)),
            );
            let g = vec3<f32>(
                hash2(vec2<f32>(n * 3.1 + 0.4, phase * 23.0)),
                hash2(vec2<f32>(n * 1.9 + 5.5, phase * 67.0)),
                hash2(vec2<f32>(n * 2.9 + 2.2, phase * 41.0)),
            );
            let start = rotate_y(vertex.position, (g.x - 0.5) * fx.smoke2.z * data.g) + (h - 0.5) * 2.0 * data.r;
            let d = normalize(vec3<f32>(g.y - 0.5, abs(g.z - 0.5) + 0.2, h.x - 0.5)) * length(vertex.normal);
            let a = (world_from_local * vec4<f32>(start, 1.0)).xyz;
            let dw = (world_from_local * vec4<f32>(d, 0.0)).xyz;
            if pop {
                // Thrown off along it, falling, burning out within its strike.
                let dt_s = u / max(hz, 1e-3);
                let p = a + dw * dt_s - vec3<f32>(0.0, 0.5 * fx.tint3.z * dt_s * dt_s, 0.0);
                let s = fx.tint3.y * (1.0 - u) * on;
                world = p + (cam_right * corner.x + cam_up * corner.y) * s * 2.0;
                color = vec4<f32>(fx.tint2.rgb * fx.tint3.x * (1.0 - u) * on * fx.smoke.w, 0.0);
            } else {
                // A ribbon along it, turned to face the camera about its own length; it flares and dies within
                // its strike.
                let along = a + dw * corner.y;
                let side = normalize(cross(dw + vec3<f32>(1e-5, 0.0, 0.0), cam - along));
                world = along + side * corner.x * fx.smoke.z;
                color = vec4<f32>(on * fx.smoke.w * (1.0 - 0.6 * u), 0.0, 0.0, 0.0);
            }
        } else if kind > 5.5 {
            // The shock ring: a flat card on the ground under the blast (POSITION), as wide as its front now.
            let centre = (world_from_local * vec4<f32>(vertex.position, 1.0)).xyz;
            world = centre + vec3<f32>(corner.x, 0.0, corner.y) * (fx.ambient.x + fx.ambient.y);
            color = vec4<f32>(0.0);
        } else if kind > 4.5 {
            // The flash star at the blast, facing the camera (no size once it is over: nothing drawn).
            world = origin + (cam_right * corner.x + cam_up * corner.y) * fx.ambient.z * 0.5;
            color = vec4<f32>(0.0);
        } else if kind > 3.5 {
            // The shell: the unit sphere scaled to the pulse's reach now.
            world = origin + vertex.position * reach;
            nrm = normalize(vertex.normal);
            color = vec4<f32>(0.0, 0.0, 0.0, alpha);
        } else if kind > 0.5 {
            // An arc: a ribbon from the blast out along its direction (POSITION: the end, a share of the reach),
            // turned to face the camera about its own length. Every strike it lashes out in a new direction (turned
            // about the vertical); 70% of strikes light.
            let cycle = t * fx.smoke.y * mix(0.8, 1.2, phase) + phase * 3.0;
            let n = floor(cycle);
            let turn = hash2(vec2<f32>(n, phase * 71.0)) * TAU;
            let on = select(0.0, 1.0, hash2(vec2<f32>(n * 1.3 + 2.0, phase * 29.0)) < 0.7);
            let end = rotate_y(vertex.position, turn) * fx.motion.x * mix(0.35, 1.0, growth);
            let along = origin + end * corner.y;
            let side = normalize(cross(end + vec3<f32>(1e-4, 0.0, 0.0), cam - along));
            world = along + side * corner.x * fx.motion.y * (1.0 + 2.0 * corner.y);
            color = vec4<f32>(on * fx.shape.w, 0.0, 0.0, 0.0);
        } else {
            // A spark: thrown out from the blast, falling, burning out over its life.
            let life = max(fx.shape.y, 0.05) * mix(0.6, 1.0, phase);
            let u = saturate(t / life);
            let p = origin + vertex.position * fx.motion.z * t * mix(0.5, 1.0, phase)
                - vec3<f32>(0.0, 0.5 * fx.shape.x * t * t, 0.0);
            let s = fx.motion.w * (1.0 - u);
            world = p + (cam_right * corner.x + cam_up * corner.y) * s * 2.0;
            color = vec4<f32>(fx.tint2.rgb * fx.shape.z * (1.0 - u), 0.0);
        }
    } else {
        // ------------------------------------------------------------------ gas
        // state.y: how far it has spread (m of squashed distance); COLOR b: the puff's distance. motion: x the
        // fade-in's width (m), y the drift (m), z the swirl (rad/s); a puff's NORMAL length is its opacity.
        let kind = data.b;
        let spread = fx.state.y;
        uv_b = vec2<f32>(phase, 0.0);
        if data.r > 0.5 {
            // A mote: a speck drifting about its place in the gas, glinting.
            let orbit = phase * TAU + t * (0.3 + phase * 0.5);
            let drift = vec3<f32>(cos(orbit), sin(t * 0.4 + phase * 5.0) * 0.6, sin(orbit * 1.3)) * 0.6;
            let centre = (world_from_local * vec4<f32>(vertex.position + drift, 1.0)).xyz;
            let reveal = smoothstep(kind - fx.motion.x, kind, spread);
            world = centre + (cam_right * corner.x + cam_up * corner.y) * reveal;
            let glint = 0.6 + 0.4 * sin(t * 3.0 + phase * 17.0);
            color = vec4<f32>(fx.tint2.rgb, fx.tint2.a * alpha * reveal * glint);
            uv_b = vec2<f32>(phase, 1.0);
        } else {
            // A puff: faces the camera, wanders about its place, fades in as the spread reaches it.
            let orbit = phase * TAU + t * fx.motion.z * (0.6 + phase * 0.8);
            let wander = vec3<f32>(cos(orbit), sin(t * 0.21 + phase * 3.3) * 0.3, sin(orbit)) * fx.motion.y;
            let centre = (world_from_local * vec4<f32>(vertex.position + wander, 1.0)).xyz;
            let reveal = smoothstep(kind - fx.motion.x, kind, spread);
            let dist = distance(cam, centre);
            let near = smoothstep(fx.fade.x, fx.fade.y, dist);
            let keep = select(0.0, 1.0, dist > fx.fade.x);
            let breathe = 1.0 + 0.05 * sin(t * 0.8 + phase * 7.0);
            world = centre + (cam_right * corner.x + cam_up * corner.y) * mix(0.4, 1.0, reveal) * breathe * keep;
            // Lit from above: the sun's side lighter, light wrapping round.
            let L = fx.sun_dir.xyz;
            let lit = max((L.y + 0.6) / 1.6, 0.0) * fx.sun_dir.w;
            color = vec4<f32>(lit, data.g, 0.0, fx.tint.a * alpha * near * reveal * length(vertex.normal));
        }
    }

    out.world_position = vec4<f32>(world, 1.0);
    out.position = position_world_to_clip(world);
    out.world_normal = nrm;
#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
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

// A painted flame tongue at `q` (x -1..1 across, y 0 at its foot to 1 at its tip): (premultiplied colour, alpha).
fn flame(q: vec2<f32>, phase: f32, t: f32, heat: f32) -> vec4<f32> {
    let y = saturate(q.y);
    let climb = t * fx.tint3.a;
    // The noise climbs the flame: it sways it (more toward the tip) and breaks the tip into licks.
    let n1 = fbm2(vec2<f32>(q.x * 1.4 + phase * 17.0, y * 1.6 - climb + phase * 5.0));
    let n2 = noise2(vec2<f32>(q.x * 3.2 + phase * 31.0, y * 3.4 - climb * 1.7));
    let x = q.x + (n1 - 0.5) * 1.5 * y + sin(t * 1.9 + phase * 9.0 + y * 3.0) * 0.1 * y;
    // A tongue: wide at its foot (it merges with its neighbours; inside its card as it sways), pinched to a tip.
    let w = 0.85 * pow(max(1.0 - y, 0.0), 0.7);
    let body = 1.0 - abs(x) / max(w, 1e-3);
    let f = body - (n2 - 0.35) * fx.sun.a * y - y * y * 0.3;
    // Hotter low and in the middle of a flame, and in the middle of the fire (heat).
    let v = f * (1.15 - 0.6 * y) * mix(0.7, 1.0, heat);
    // Painted bands with crisp edges: red rim, orange, yellow, white-yellow core.
    let e = 0.03;
    let orange = mix(fx.tint.rgb, fx.sun.rgb, 0.5);
    var c = fx.sun.rgb;
    c = mix(c, orange, smoothstep(fx.fade.x, fx.fade.x + e, v));
    c = mix(c, fx.tint.rgb, smoothstep(fx.fade.y, fx.fade.y + e, v));
    c = mix(c, fx.sun_dir.rgb, smoothstep(fx.fade.w, fx.fade.w + e, v));
    let solid = mix(fx.tint.a, 1.0, smoothstep(fx.fade.x, fx.fade.x + e, v));
    let a = smoothstep(0.0, e, f) * smoothstep(0.0, 0.06, 1.0 - y) * solid;
    return vec4<f32>(c * fx.shape.z * a, a);
}

// The scorch at `q` (-1..1 over its card): a ragged char, glowing cracks and embers while it is hot.
// (premultiplied colour, alpha)
fn scorch(q: vec2<f32>, phase: f32, t: f32, heat: f32) -> vec4<f32> {
    let r = length(q);
    let rq = rotate2(q, phase * TAU);
    let n = fbm2(rq * 2.0 + vec2<f32>(phase * 13.0, phase * 29.0));
    let edge = r + (n - 0.5) * 0.5;
    let mark = (1.0 - smoothstep(0.5, 0.92, edge)) * (1.0 - smoothstep(0.85, 1.0, r));
    let cracks = fbm2(rq * 3.5 + vec2<f32>(phase * 7.0, 3.0));
    let line = 1.0 - smoothstep(0.0, 0.06, abs(cracks - 0.5));
    let spots = smoothstep(0.66, 0.8, noise2(rq * 7.0 + vec2<f32>(phase * 3.0, t * 0.35)));
    let pulse = 0.75 + 0.25 * sin(t * 2.3 + phase * 11.0 + cracks * 6.0);
    let hot = fx.smoke.w * heat;
    let glow = (line * 0.9 + spots * 0.7 + 0.25 * (1.0 - smoothstep(0.0, 0.7, edge))) * hot * pulse * mark;
    let fade = fx.state.z;
    let a = mark * fx.tunnel.a * fade;
    return vec4<f32>(fx.tunnel.rgb * a + fx.ambient.rgb * fx.ambient.a * glow * fade, a);
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    let smoke = fx.state.x < 0.5;
    let gas = fx.state.x > 2.5;
    // Smoke and gas blend by their alpha; fire and the EMP are premultiplied (they may glow past it).
    let blended = smoke || gas;
    let t = fx.state.w;
    let q = in.uv;
    var rgb: vec3<f32>;
    var a: f32;
    if smoke {
        // The puff: a soft round falloff, its edge broken by noise that turns (each puff its own way) and drifts.
        let phase = in.uv_b.x;
        let p = puff(q, phase, t, fx.smoke.z, fx.smoke.w, fx.smoke2.w);
        let fluff = p.x;
        let dens = p.y;
        let edge = p.z;
        let r = length(q);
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
        // Thickness (DIRECTION_LOG 32, "the smokes should look more dense"): the puff drawn as `tunnel.z` puffs' worth
        // of smoke, 1 - (1 - a)^k, so the cloud's middle closes up while each puff keeps its soft edge; then the
        // cloud's density (state.z) thins it, so a thinning cloud fades out evenly as before.
        a = (1.0 - pow(max(1.0 - saturate(a), 1e-6), max(fx.tunnel.z, 1.0))) * fx.state.z;
        // Fades out toward the ground under it: no hard line where the cloud meets the ground.
        if fx.smoke.y > 0.0 {
            a *= smoothstep(0.0, fx.smoke.y, in.world_position.y - in.uv_b.y);
        }
        // Bullet tunnels: puffs near a recent bullet line fade away, a clear tube along it.
        let n = min(u32(fx.fade.w), TUNNELS);
        let p_world = in.world_position.xyz;
        for (var i = 0u; i < n; i = i + 1u) {
            let ta = fx.tunnel_a[i];
            let d = segment_distance(p_world, ta.xyz, fx.tunnel_b[i].xyz);
            let clear = 1.0 - smoothstep(fx.tunnel.x - fx.tunnel.y, fx.tunnel.x + fx.tunnel.y, d);
            a *= 1.0 - clear * ta.w;
        }
    } else if gas {
        let phase = in.uv_b.x;
        if in.uv_b.y > 0.5 {
            // A mote: a soft speck.
            let g = 1.0 - smoothstep(0.2, 1.0, length(q));
            rgb = in.color.rgb;
            a = in.color.a * g * g;
        } else {
            let p = puff(q, phase, t, fx.smoke.z, fx.smoke.w, fx.smoke2.w);
            let r = length(q);
            // Lit as a ball from above, darker underneath and at the rim, a sickly sheen where it is thin.
            let up = view.world_from_view[1].xyz;
            let ball = q.y * 0.85 * dot(up, vec3<f32>(0.0, 1.0, 0.0));
            let shade = mix(0.7, 1.0, saturate(ball * 0.5 + 0.5)) * mix(0.8, 1.0, 1.0 - smoothstep(0.35, 0.95, p.z));
            let albedo = fx.tint.rgb * in.color.g;
            rgb = albedo * (fx.ambient.rgb + fx.sun.rgb * in.color.r * shade) + fx.tint2.rgb * 0.15 * (1.0 - p.y);
            a = in.color.a * p.y * (1.0 - 0.15 * r);
        }
    } else if fx.state.x > 1.5 {
        // The EMP: added light (premultiplied); only its ink lines have alpha (they darken what is behind).
        let phase = in.uv_b.x;
        let kind = in.uv_b.y;
        var c = vec3<f32>(0.0);
        var ink = 0.0;
        if kind > 7.5 || kind < 0.5 {
            // A spark (thrown or popping): a hard bright diamond with a hotter core, two flat cel steps.
            let d = abs(q.x) + abs(q.y);
            let body = 1.0 - smoothstep(0.55, 0.65, d);
            let core = 1.0 - smoothstep(0.22, 0.3, d);
            c = in.color.rgb * (body * 0.55 + core * 0.9);
        } else if kind > 6.5 || kind < 1.5 {
            // An arc or a crawl: a jagged hard line along the ribbon in a flat halo, fading toward its ends.
            let y = saturate(q.y);
            let jag = (fbm2(vec2<f32>(y * 7.0 + phase * 13.0, t * 24.0 + phase * 7.0)) - 0.5) * 1.1;
            let d = abs(q.x - jag);
            let core = 1.0 - smoothstep(0.12, 0.2, d);
            let halo = (1.0 - smoothstep(0.42, 0.52, d)) * 0.3 + (1.0 - smoothstep(0.85, 1.0, d)) * 0.12;
            let ends = smoothstep(0.0, 0.08, y) * (1.0 - smoothstep(0.75, 1.0, y));
            c = (fx.tint2.rgb * core * 2.0 + fx.tint.rgb * halo) * fx.tint2.a * ends * in.color.r;
        } else if kind > 5.5 {
            // The shock ring: a hard white-hot front, a flat band behind it and a dim trail (cel steps), crackling
            // along its length, a thin ink line just ahead of the front; nothing beyond.
            let w = max(fx.ambient.y, 1e-3);
            let r = length(q) * (fx.ambient.x + w);
            let x = (fx.ambient.x - r) / w;
            let px = max(fwidth(x), 1e-4);
            let inside = smoothstep(-px, px, x);
            let front = 1.0 - smoothstep(0.18 - px, 0.18 + px, x);
            let mid = 1.0 - smoothstep(0.6 - px, 0.6 + px, x);
            let tail = 1.0 - smoothstep(1.0, 1.5, x);
            let level = 0.22 + 0.33 * mid + 0.45 * front;
            let ang = atan2(q.y, q.x);
            let k = smoothstep(0.35, 0.65, fbm2(vec2<f32>(ang * (fx.ambient.x + 1.0) * 1.3 + phase * 7.0, x * 2.0 - t * 7.0)));
            let bright = fx.sun.a;
            c = (fx.sun.rgb * level * mix(0.55, 1.35, k) + fx.tint2.rgb * front * 0.6) * bright * inside * tail;
            let ahead = (1.0 - smoothstep(0.0, 2.0 * px + 0.04, -x)) * (1.0 - inside);
            ink = fx.fade.y * ahead * saturate(bright);
        } else if kind > 4.5 {
            // The flash: a white-hot hard disc, a star of four long and four short rays, a soft glow round it.
            let r = length(q);
            let ang = atan2(q.y, q.x) + phase * TAU;
            let rays = max(pow(abs(cos(ang * 2.0)), 40.0), 0.55 * pow(abs(cos(ang * 2.0 + TAU / 4.0)), 40.0));
            let star = 1.0 - smoothstep(rays * 0.95 - 0.03, rays * 0.95 + 0.03, r);
            let core = 1.0 - smoothstep(0.2, 0.24, r);
            let glow = (1.0 - smoothstep(0.0, 1.0, r));
            c = (mix(fx.sun_dir.rgb, vec3<f32>(1.0), core) * (core + star * 0.8) + fx.sun_dir.rgb * glow * glow * 0.3)
                * fx.sun_dir.a;
        } else {
            // The shell, cel shaded: a faint flat fill, its rim in hard steps, a bright front band at the blast's
            // height, field lines running up it with pulses, crackle, and a thin ink line on its silhouette.
            let n = normalize(in.world_normal);
            let v = normalize(view.world_position.xyz - in.world_position.xyz);
            let rim = 1.0 - abs(dot(n, v));
            let bands = max(fx.ambient.w, 1.0);
            let xr = pow(rim, 1.6) * bands;
            let pw = max(fwidth(xr), 1e-4);
            let stepped = (floor(xr) + smoothstep(0.5 - pw, 0.5 + pw, fract(xr))) / bands;
            let band_w = max(fwidth(n.y), 1e-4);
            let band = 1.0 - smoothstep(0.06 - band_w, 0.06 + band_w, abs(n.y));
            // (Whole lines round: at atan2's seam the lines meet; there the width is capped so no seam shows.)
            let m = abs(fract(atan2(n.z, n.x) / TAU * fx.smoke2.w) - 0.5) * 2.0;
            let lw = clamp(fwidth(m), 1e-4, 0.2);
            let line = smoothstep(0.92 - lw, 0.92 + lw, m) * smoothstep(0.55, 0.95, fract(n.y * 1.5 - t * 2.5 + phase));
            let crackle = smoothstep(0.6, 0.68, fbm2(vec2<f32>(n.x * 3.0 + n.z * 2.0 + t * 2.5, n.y * 4.0 - t * 3.5)));
            let a_now = in.color.a;
            c = (fx.tint.rgb * (0.06 + stepped * 1.3 + band * fx.smoke2.x)
                + fx.tint2.rgb * (crackle * (0.45 + rim) + line * 0.4)) * fx.tint.a * a_now;
            let ink_w = max(fwidth(rim), 1e-4);
            ink = fx.fade.x * smoothstep(0.985 - ink_w, 0.985 + ink_w, rim) * a_now;
        }
        rgb = c * (1.0 - ink);
        a = ink;
    } else {
        // Premultiplied: rgb may glow past alpha (alpha 0: purely added light).
        let phase = in.uv_b.x;
        let kind = in.uv_b.y;
        var c: vec4<f32>;
        if kind < 0.5 {
            c = flame(q, phase, t, in.color.r);
            c *= in.color.g;
        } else if kind < 1.5 {
            let g = 1.0 - smoothstep(0.15, 1.0, length(q));
            c = vec4<f32>(in.color.rgb * g * g, 0.0);
        } else if kind < 2.5 {
            c = scorch(q, phase, t, in.color.r);
        } else {
            let p = puff(q, phase, t, 2.0, 0.3, 0.5);
            let pa = in.color.a * p.y;
            c = vec4<f32>(in.color.rgb * pa, pa);
        }
        rgb = c.rgb;
        a = c.a;
    }
#ifdef DEPTH_PREPASS
#ifndef MULTISAMPLED
    // Soft where a card meets the level.
    if fx.fade.z > 0.0 {
        let scene_z = depth_ndc_to_view_z(prepass_depth(in.position, 0u));
        let card_z = depth_ndc_to_view_z(in.position.z);
        let k = saturate((card_z - scene_z) / fx.fade.z);
        a *= k;
        if !blended {
            rgb *= k;
        }
    }
#endif
#endif
    if max(a, select(max(rgb.r, max(rgb.g, rgb.b)), 0.0, blended)) < 0.003 {
        discard;
    }
    var pbr_input = pbr_types::pbr_input_new();
    pbr_input.world_position = in.world_position;
    pbr_input.frag_coord = in.position;
    if blended {
        pbr_input.material.flags = pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    } else {
        pbr_input.material.flags = 0u;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(rgb, a));
    return out;
}
