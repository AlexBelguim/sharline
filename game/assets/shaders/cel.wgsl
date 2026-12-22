// The cel material (vetf_art/src/harbour/mod.rs, numbers in assets/data/harbour_art.ron): a StandardMaterial lit as usual,
// whose light is then snapped to bands of equal steps of light. A surface's light is the ratio of its lit colour to
// its albedo (it holds the sun, the shadows, the sky light and the lamps); banding that ratio in log space keeps the
// steps even at any exposure, and keeps the light's own colour (a warm sun, a cool shadow). On top, the painted touches
// that keep flat colours from reading flat: the light is tinted warm in the sun and cool in the shade, faces turned up
// are a little lighter than faces turned down, and walls darken toward the ground they stand on. Only the main pass
// is replaced; the prepass (the depth the ink outlines read) is StandardMaterial's, but for the blend skirts'
// (cel_blend_prepass.wgsl: the same prepass with the skirts' cut).
//
// Shadows, cleanly: a surface is lit with no shadows at all, then the sun's shadow is taken off again as one clean
// step. Bevy's shadow-map filter gives a soft 0..1 edge a few shadow texels wide, and where a shadow is thinner than
// a texel (a rail's, a kerb's) a faint, patchy one; banded together with the light, that ramp became a staircase of
// band edges that follow the texels, and the patchy ones stipple and crawl as the view moves. Here the filtered value
// is snapped at its middle (SHADOW_EDGE wide), so a shadow is in or out, its edge on the geometric one. The contact
// shadows (Settings > VIDEO) are left off this material: they are screen-space rays jittered by a noise that changes
// every pixel and every frame, which the bands turned into dither; on the lifted paint layers (whose depth is biased
// toward the camera, harbour/mod.rs `Paint::layer`) and on faces the sun grazes the rays hit their own surface, which
// sparkled along painted edges and striped flat panels. The ink outlines and the ground contact below do their job.

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{
        alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing, calculate_diffuse_color,
        calculate_F0_dielectric,
    },
    pbr_types::PbrInput,
    mesh_view_bindings as view_bindings,
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    lighting,
    lighting::LAYER_BASE,
    shadows,
}
#ifdef BINDLESS
#import bevy_pbr::mesh_bindings::mesh
#endif

// How soft the sun's shadow edge is: the share of the shadow filter's 0..1 (0 = in shadow, 1 = in sun) over which it
// turns, round the middle. Filter values above 0.5 + SHADOW_EDGE are full sun, so a faint, patchy shadow is none.
const SHADOW_EDGE: f32 = 0.12;

struct Cel {
    // x: stops per band, y: edge softness (share of a band), z: strength (0 = plain), w: shadow lift
    bands: vec4<f32>,
    // rgb: the light's tint in full sun, w: full sun's light (lit colour over albedo)
    warm: vec4<f32>,
    // rgb: the tint in shadow, w: stops below full sun where it is all shadow tint
    cool: vec4<f32>,
    // x: contact darkening, y: its height (m), z: the ground's height, w: the hemisphere's strength
    ground: vec4<f32>,
}

// BINDLESS: every cel material's numbers lie in one bind group, so meshes of different materials draw in one go; the
// fragment picks its own (`own`) into these two before anything else reads them. Without it (an older card, or a
// material of its own on this shader: the ground cover) each material has a bind group with its two uniforms.
#ifdef BINDLESS
struct CelIndices {
    cel: u32,     // 100
    surface: u32, // 101
}
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var<storage> cel_indices: array<CelIndices>;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var<storage> cel_array: array<Cel>;
var<private> cel: Cel;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> cel: Cel;
#endif

// What the material is told about its surface besides the colour (vetf_art/src/harbour/surface.rs, numbers in
// assets/data/surface_look.ron).
struct Surface {
    // the blend edge's noise: x: lobe size (m), y: break size (m), z: the breaks' share, w: gain; x = 0: no cut
    blend: vec4<f32>,
    // x: the pattern's kind (0: none, the flat colour), y: its strength (0: off), z, w: the way the wind blows (x, z)
    kind: vec4<f32>,
    // x: the fine marks' size (m), y: the first marks' tone (stops), z: the second marks' tone, w: how many (0..1)
    fine: vec4<f32>,
    // the broad variation: x: its patches' size (m), y: one step's tone (stops), z: steps (2 or 3), w: stretch
    broad: vec4<f32>,
    // x, y: the fine marks fade out between these distances (m), z: the broad variation is gone at this distance,
    // w: the fine marks are gone where a pixel covers this share of their size
    fade: vec4<f32>,
    // rgb: the darker tones' tint, w: 1 = a built surface's grain runs up the wall
    shade: vec4<f32>,
    // the blend edge's swell: x: its size (m), y: its share of the noise
    swell: vec4<f32>,
}

#ifdef BINDLESS
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var<storage> surface_array: array<Surface>;
var<private> surface: Surface;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> surface: Surface;
#endif

// BLEND-EDGE-BEGIN (the same text in cel_blend_prepass.wgsl; surface.rs mirrors it and its tests check both)
// A 0..1 value on an integer lattice point: an integer hash, so it is the same on every GPU and in the Rust mirror.
fn lattice(i: vec3<i32>) -> f32 {
    let u = bitcast<vec3<u32>>(i);
    var h = (u.x * 0x8da6b343u) ^ (u.y * 0xd8163841u) ^ (u.z * 0xcb1ab31fu);
    h = h ^ (h >> 16u);
    h = h * 0x7feb352du;
    h = h ^ (h >> 15u);
    h = h * 0x846ca68bu;
    h = h ^ (h >> 16u);
    return f32(h & 0xffffffu) / 16777216.0;
}

// Value noise over the lattice, 0..1, smooth: one lobe per unit.
fn value_noise(p: vec3<f32>) -> f32 {
    let fl = floor(p);
    let f = p - fl;
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let i = vec3<i32>(fl);
    let x00 = mix(lattice(i), lattice(i + vec3<i32>(1, 0, 0)), u.x);
    let x10 = mix(lattice(i + vec3<i32>(0, 1, 0)), lattice(i + vec3<i32>(1, 1, 0)), u.x);
    let x01 = mix(lattice(i + vec3<i32>(0, 0, 1)), lattice(i + vec3<i32>(1, 0, 1)), u.x);
    let x11 = mix(lattice(i + vec3<i32>(0, 1, 1)), lattice(i + vec3<i32>(1, 1, 1)), u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// The weight under which a blend skirt's pixel is dropped (ArtMesh::poly_w): big lobes with smaller breaks, on a
// slow swell that carries the edge in and out across the band over metres; a function of the place in the world
// alone, kept off 0 and 1 so the border always stays and the outer edge goes (bent toward 0.03 and 0.97, never
// clamped there: a clamp would draw the band's own straight edge).
fn blend_edge(world: vec3<f32>, blend: vec4<f32>, swell: vec4<f32>) -> f32 {
    let a = value_noise(world / blend.x);
    let b = value_noise(world / blend.y + vec3<f32>(19.7, 7.3, 31.1));
    let c = value_noise(world / swell.x + vec3<f32>(5.3, 41.9, 11.7));
    let n = mix(mix(a, b, blend.z), c, swell.y);
    let t = (n - 0.5) * blend.w * 2.0;
    return 0.5 + 0.47 * t * inverseSqrt(1.0 + t * t);
}

// Whether a blend skirt's pixel of weight `w` is dropped. Most of a skirt's triangle lies past the edge (its weight
// runs on below 0): that goes without the noise.
fn blend_drops(w: f32, world: vec3<f32>) -> bool {
    if (surface.blend.x <= 0.0) {
        return false;
    }
    if (w < 0.03) {
        return true;
    }
    return w < blend_edge(world, surface.blend, surface.swell);
}
// BLEND-EDGE-END

// SURFACE-PATTERN-BEGIN (DIRECTION_LOG 73, 75. vetf_art/src/harbour/pattern.rs is this code in Rust, name for name,
// and its tests say what a pattern does: keep the two in step.)
//
// A pattern is a tone: the stops the lit colour is shifted by at a place in the world, built from masks that are each
// 0 or 1 with one antialiased pixel between (brush marks, not gradients): a broad variation across metres in two or
// three steps, and the kind's fine marks. It fades to nothing with distance and where a pixel covers a mark.

const K_GRASS: f32 = 1.0;
const K_DIRT: f32 = 2.0;
const K_GRAVEL: f32 = 3.0;
const K_SAND: f32 = 4.0;
const K_SNOW: f32 = 5.0;
const K_ROCK: f32 = 6.0;
const K_HARD: f32 = 7.0;
const K_STROKES: f32 = 8.0;
const K_BOARDS: f32 = 9.0;
const K_GRAIN: f32 = 10.0;
const K_ROOF: f32 = 11.0;

fn is_kind(kind: f32, k: f32) -> bool {
    return abs(kind - k) < 0.5;
}

fn hash2(i: vec2<f32>, salt: i32) -> f32 {
    return lattice(vec3<i32>(i32(i.x), i32(i.y), salt));
}

fn noise2(p: vec2<f32>, salt: i32) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash2(i, salt), hash2(i + vec2<f32>(1.0, 0.0), salt), u.x);
    let b = mix(hash2(i + vec2<f32>(0.0, 1.0), salt), hash2(i + vec2<f32>(1.0, 1.0), salt), u.x);
    return mix(a, b, u.y);
}

fn step_aa(edge: f32, x: f32, aa: f32) -> f32 {
    let w = clamp(aa, 1e-4, 0.5);
    return smoothstep(edge - w, edge + w, x);
}

fn bent(p: vec2<f32>, cell: vec2<f32>, salt: i32) -> vec2<f32> {
    let g = p / cell;
    let w = noise2(g / 2.3 + vec2<f32>(17.0), salt + 50) - 0.5;
    return vec2<f32>(0.94 * g.x + 0.34 * g.y + 1.3 * w, -0.34 * g.x + 0.94 * g.y - 1.1 * w);
}

fn blobs(p: vec2<f32>, cell: vec2<f32>, thr: f32, salt: i32, fp: f32) -> f32 {
    let n = noise2(bent(p, cell, salt), salt);
    return step_aa(thr, n, 1.5 * fp / min(cell.x, cell.y));
}

fn dabs(p: vec2<f32>, cell: f32, len: f32, wid: f32, spread: f32, density: f32, salt: i32, fp: f32) -> f32 {
    let turn = f32(salt) * 2.399;
    let ts = sin(turn);
    let tc = cos(turn);
    let g = vec2<f32>(tc * p.x + ts * p.y, -ts * p.x + tc * p.y) / cell;
    let id = floor(g);
    if (hash2(id, salt) > density) {
        return 0.0;
    }
    let r1 = hash2(id, salt + 1);
    let r2 = hash2(id, salt + 2);
    let r3 = hash2(id, salt + 3);
    let r4 = hash2(id, salt + 4);
    let l = len * (0.55 + 0.45 * r3);
    let w = wid * (0.6 + 0.4 * r4);
    let room = max(0.5 - l - w, 0.0);
    let centre = vec2<f32>(0.5 + (r1 - 0.5) * 2.0 * room, 0.5 + (r2 - 0.5) * 2.0 * room);
    let a = (r4 - 0.5) * 2.0 * spread + (r3 - 0.5) * spread;
    let s = sin(a);
    let c = cos(a);
    let q0 = g - id - centre;
    let q = vec2<f32>(c * q0.x + s * q0.y, -s * q0.x + c * q0.y);
    let along = min(abs(q.x) / max(l, 1e-4), 1.0);
    let half = w * (1.0 - 0.55 * along * along);
    let d = length(vec2<f32>(max(abs(q.x) - l, 0.0), q.y));
    return 1.0 - step_aa(half, d, fp / cell);
}

fn broad_steps(p: vec2<f32>, broad: vec4<f32>, fp: f32) -> f32 {
    let cell = vec2<f32>(broad.x * broad.w, broad.x);
    let m = noise2(bent(p, cell, 11), 11) * 0.65 + noise2(bent(p, cell * 0.37, 12), 12) * 0.35;
    let aa = 1.5 * fp / (broad.x * 0.37);
    if (broad.z > 2.5) {
        return step_aa(0.44, m, aa) + step_aa(0.56, m, aa) - 1.0;
    }
    return step_aa(0.5, m, aa) - 0.5;
}

fn ground_marks(kind: f32, p: vec2<f32>, q: vec2<f32>, height: f32, fine: vec4<f32>, fp: f32) -> f32 {
    let s = fine.x;
    let t1 = fine.y;
    let t2 = fine.z;
    let dens = fine.w;
    if (is_kind(kind, K_GRASS)) {
        let dark = dabs(p, s, 0.3, 0.07, 1.2, dens, 100, fp);
        let pr = vec2<f32>(0.8 * p.x + 0.6 * p.y, -0.6 * p.x + 0.8 * p.y) + vec2<f32>(7.3);
        let light = dabs(pr, s * 1.37, 0.3, 0.06, 1.2, dens * 0.8, 110, fp);
        let mottle = blobs(p, vec2<f32>(s * 4.0), 0.6, 120, fp);
        return t1 * max(dark, 0.6 * mottle) + t2 * light * (1.0 - dark);
    }
    if (is_kind(kind, K_DIRT)) {
        let speck = dabs(p, s, 0.0, 0.16, 0.0, dens, 200, fp);
        let clods = blobs(p, vec2<f32>(s * 3.5), 0.63, 210, fp);
        let pale = dabs(p + vec2<f32>(3.1), s * 1.9, 0.06, 0.13, 3.0, dens * 0.5, 220, fp);
        return t1 * max(speck, 0.7 * clods) + t2 * pale * (1.0 - speck);
    }
    if (is_kind(kind, K_GRAVEL)) {
        let a = dabs(p, s, 0.05, 0.16, 3.0, dens, 300, fp);
        let b = dabs(p + vec2<f32>(1.7), s * 1.31, 0.06, 0.15, 3.0, dens, 310, fp);
        let c = dabs(p + vec2<f32>(5.9), s * 0.73, 0.0, 0.14, 0.0, dens * 0.7, 320, fp);
        return t1 * max(a, 0.6 * c * (1.0 - b)) + t2 * b * (1.0 - a);
    }
    if (is_kind(kind, K_SAND)) {
        let v = q.x / s + (noise2(q / (s * 6.0), 400) - 0.5) * 2.4;
        let aa = fp / s;
        let trough = 1.0 - step_aa(0.14, abs(fract(v) - 0.5), aa);
        let crest = 1.0 - step_aa(0.11, abs(fract(v + 0.27) - 0.5), aa);
        let ripples = blobs(q, vec2<f32>(s * 5.0, s * 11.0), 1.0 - dens, 410, fp);
        return (t1 * trough + t2 * crest) * ripples;
    }
    if (is_kind(kind, K_SNOW)) {
        let streak = blobs(q, vec2<f32>(s * 9.0, s), 1.0 - 0.5 * dens, 500, fp);
        let hollow = blobs(q + vec2<f32>(13.7), vec2<f32>(s * 6.0, s * 2.4), 1.0 - 0.55 * dens, 510, fp);
        return t1 * hollow * (1.0 - streak) + t2 * streak;
    }
    if (is_kind(kind, K_ROCK)) {
        let h = height / s + (noise2(p / (s * 8.0), 600) - 0.5) * 1.3;
        let bed = floor(h);
        let tone = floor(hash2(vec2<f32>(bed, 0.0), 610) * 3.0) - 1.0;
        let aa = fp / s;
        let fh = fract(h);
        let seam = 1.0 - step_aa(0.04, min(fh, 1.0 - fh), aa);
        let c = abs(noise2(p / (s * 3.0), 620) - 0.5);
        let crack = (1.0 - step_aa(0.014, c, 0.5 * fp / (s * 3.0)))
            * step_aa(1.0 - dens, noise2(p / (s * 7.0), 630), 0.05);
        return t2 * tone * (1.0 - seam) + t1 * max(seam, crack);
    }
    if (is_kind(kind, K_HARD)) {
        let speck = dabs(p, s, 0.0, 0.2, 0.0, dens, 700, fp);
        let fleck = dabs(p + vec2<f32>(2.3), s * 1.6, 0.05, 0.16, 3.0, dens * 0.6, 710, fp);
        let blotch = blobs(p, vec2<f32>(s * 9.0), 0.62, 720, fp);
        return t1 * max(speck, 0.6 * blotch) + t2 * fleck * (1.0 - speck);
    }
    return 0.0;
}

fn built_marks(kind: f32, p: vec2<f32>, fine: vec4<f32>, fp: f32) -> f32 {
    let s = fine.x;
    let t1 = fine.y;
    let t2 = fine.z;
    let dens = fine.w;
    if (is_kind(kind, K_STROKES)) {
        let dark = blobs(p, vec2<f32>(s * 7.0, s), 1.0 - 0.45 * dens, 800, fp);
        let light = blobs(p + vec2<f32>(9.1), vec2<f32>(s * 5.0, s * 1.3), 1.0 - 0.4 * dens, 810, fp);
        return t1 * dark + t2 * light * (1.0 - dark);
    }
    if (is_kind(kind, K_BOARDS)) {
        let b = p.y / s;
        let aa = fp / s;
        let f = fract(b);
        let seam = 1.0 - step_aa(0.05, min(f, 1.0 - f), aa);
        let tone = floor(hash2(vec2<f32>(floor(b), 0.0), 900) * 3.0) - 1.0;
        let grain = blobs(p + vec2<f32>(floor(b) * 3.7, 0.0), vec2<f32>(s * 9.0, s * 0.3), 1.0 - 0.4 * dens, 910, fp);
        return t2 * tone * (1.0 - seam) + t1 * max(seam, 0.35 * grain);
    }
    if (is_kind(kind, K_GRAIN)) {
        let speck = dabs(p, s, 0.0, 0.2, 0.0, dens, 1000, fp);
        let fleck = dabs(p + vec2<f32>(4.3), s * 1.7, 0.05, 0.16, 3.0, dens * 0.6, 1010, fp);
        let streak = blobs(p, vec2<f32>(s * 3.0, s * 30.0), 0.66, 1020, fp);
        return t1 * max(speck, 0.5 * streak) + t2 * fleck * (1.0 - speck);
    }
    if (is_kind(kind, K_ROOF)) {
        let row = floor(p.y / s);
        let aa = fp / s;
        let fy = fract(p.y / s);
        let u = p.x / (s * 3.5) + 0.5 * row;
        let fx = fract(u);
        let seam = 1.0 - step_aa(0.04, min(fy, 1.0 - fy), aa) * step_aa(0.012, min(fx, 1.0 - fx), aa / 3.5);
        let r = hash2(vec2<f32>(floor(u), row), 1100);
        let tone = step_aa(1.0 - 0.2 * dens, r, 0.0) - (1.0 - step_aa(0.2 * dens, r, 0.0));
        return t2 * tone * (1.0 - seam) + t1 * seam;
    }
    return 0.0;
}

fn fades(dist: f32, fp: f32, fine: vec4<f32>, broad: vec4<f32>, fade: vec4<f32>) -> vec2<f32> {
    let near = 1.0 - smoothstep(fade.x, fade.y, dist);
    let sharp = 1.0 - smoothstep(0.4 * fade.w, fade.w, fp / fine.x);
    let far = 1.0 - smoothstep(0.5 * fade.z, fade.z, dist);
    let wide = 1.0 - smoothstep(0.12, 0.3, fp / broad.x);
    return vec2<f32>(near * sharp, far * wide);
}

fn wind_turn(p: vec2<f32>) -> vec2<f32> {
    let dir = surface.kind.zw;
    return vec2<f32>(dir.x * p.x + dir.y * p.y, -dir.y * p.x + dir.x * p.y);
}

// The pattern's tone (stops, before the strength) at `world`, on a face turned `normal`, `dist` metres from the eye,
// where a pixel covers `fp` metres.
fn pattern_tone(world: vec3<f32>, normal: vec3<f32>, dist: f32, fp: f32) -> f32 {
    let kind = surface.kind.x;
    if (kind < 0.5 || surface.kind.y <= 0.0) {
        return 0.0;
    }
    let f = fades(dist, fp, surface.fine, surface.broad, surface.fade);
    if (f.x <= 0.0 && f.y <= 0.0) {
        return 0.0;
    }
    let n = normalize(normal);
    if (kind < 7.5) {
        // the ground: seen from above on flat ground, from the side on steep ground (so nothing smears down a cliff)
        let top = smoothstep(0.55, 0.75, abs(n.y));
        var t = 0.0;
        if (top > 0.0) {
            let p = world.xz;
            let q = wind_turn(p);
            t += top * (f.y * surface.broad.y * broad_steps(q, surface.broad, fp)
                + f.x * ground_marks(kind, p, q, world.y, surface.fine, fp));
        }
        if (top < 1.0) {
            var p = world.xy;
            if (abs(n.x) > abs(n.z)) {
                p = world.zy;
            }
            t += (1.0 - top) * (f.y * surface.broad.y * broad_steps(p, surface.broad, fp)
                + f.x * ground_marks(kind, p, p, world.y, surface.fine, fp));
        }
        return t;
    }
    // a built surface: along the wall and up it (or up a roof's slope); a flat top along the wind's line
    var p = wind_turn(world.xz);
    if (abs(n.y) <= 0.92) {
        let h = max(length(n.xz), 1e-4);
        let along = vec2<f32>(-n.z, n.x) / h;
        p = vec2<f32>(along.x * world.x + along.y * world.z, world.y / h);
    }
    if (surface.shade.w > 0.5) {
        p = vec2<f32>(p.y, -p.x);
    }
    return f.y * surface.broad.y * broad_steps(p, surface.broad, fp) + f.x * built_marks(kind, p, surface.fine, fp);
}

// What the lit colour is multiplied by for a tone of `t` stops: the tone times the strength, the darker tones tinted.
fn pattern_tint(t: f32) -> vec3<f32> {
    let stops = t * surface.kind.y;
    return vec3<f32>(exp2(stops)) * mix(vec3<f32>(1.0), surface.shade.rgb, saturate(-stops * 4.0));
}
// SURFACE-PATTERN-END

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// The light the shadow-casting directional lights (the level's sun) lose to their shadows here, with each shadow
// snapped to a clean step: what `apply_pbr_lighting` takes off, `light * (1 - shadow) * exposure`, with the shadow
// cleaned. The lighting input is built as `apply_pbr_lighting` builds it (no clearcoat, anisotropy or transmission:
// the cel material has none).
fn sun_shadow_loss(p: PbrInput) -> vec3<f32> {
    let base = p.material.base_color.rgb;
    let metallic = p.material.metallic;
    let rough = p.material.perceptual_roughness;
    let n_dot_v = max(dot(p.N, p.V), 0.0001);
    var li: lighting::LightingInput;
    li.layers[LAYER_BASE].NdotV = n_dot_v;
    li.layers[LAYER_BASE].N = p.N;
    li.layers[LAYER_BASE].R = reflect(-p.V, p.N);
    li.layers[LAYER_BASE].perceptual_roughness = rough;
    li.layers[LAYER_BASE].roughness = lighting::perceptualRoughnessToRoughness(rough);
    li.P = p.world_position.xyz;
    li.V = p.V;
    li.diffuse_color = calculate_diffuse_color(
        base, metallic, p.material.specular_transmission, p.material.diffuse_transmission
    );
    li.metallic = metallic;
    li.F0_dielectric = calculate_F0_dielectric(p.material.reflectance);
    li.F0_metallic = base;
    li.F_ab = lighting::F_AB(rough, n_dot_v);

    // the view depth the cascades are picked by, as `apply_pbr_lighting` takes it
    let view_z = dot(vec4<f32>(
        view_bindings::view.view_from_world[0].z,
        view_bindings::view.view_from_world[1].z,
        view_bindings::view.view_from_world[2].z,
        view_bindings::view.view_from_world[3].z
    ), p.world_position);

    var loss = vec3<f32>(0.0);
    let n = view_bindings::lights.n_directional_lights;
    for (var i: u32 = 0u; i < n; i = i + 1u) {
        if ((view_bindings::lights.directional_lights[i].flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) == 0u) {
            continue;
        }
        let filtered = shadows::fetch_directional_shadow(i, p.world_position, p.world_normal, view_z, p.frag_coord.xy);
        let sun = smoothstep(0.5 - SHADOW_EDGE, 0.5 + SHADOW_EDGE, filtered);
        if (sun < 1.0) {
            loss += lighting::directional_light(i, &li, true) * (1.0 - sun);
        }
    }
    return loss * view_bindings::view.exposure;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
#ifdef BINDLESS
    // this mesh's own two blocks out of the slab every cel material shares (BINDLESS, at the top)
    let own = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    cel = cel_array[cel_indices[own].cel];
    surface = surface_array[cel_indices[own].surface];
#endif
    // how much of the world one pixel covers here (m), for the pattern's antialiasing and fade: taken before anything
    // is discarded
    let footprint = max(length(dpdx(in.world_position.xyz)), length(dpdy(in.world_position.xyz)));
#ifdef VERTEX_COLORS
    // a blend skirt (a mesh with weights in its vertex colours' alpha): cut along the broken edge, as the prepass does
    if (blend_drops(in.color.a, in.world_position.xyz)) {
        discard;
    }
#endif
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

    var out: FragmentOutput;
    // lit with no shadows (and so no contact shadows), then the sun's shadow taken off as a clean step
    var unshadowed = pbr_input;
    unshadowed.flags = pbr_input.flags & ~MESH_FLAGS_SHADOW_RECEIVER_BIT;
    var lit = apply_pbr_lighting(unshadowed);
    if ((pbr_input.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u) {
        lit = vec4<f32>(max(lit.rgb - sun_shadow_loss(pbr_input), vec3<f32>(0.0)), lit.a);
    }
    let albedo = max(luminance(pbr_input.material.base_color.rgb), 1e-4);
    let light = max(luminance(lit.rgb) / albedo, 1e-6);

    // which band the light falls in, with a soft step at each band's middle
    let s = log2(light) / cel.bands.x;
    let i = floor(s);
    let f = s - i;
    let w = max(cel.bands.y, 1e-3);
    var q = i + smoothstep(0.5 - w, 0.5 + w, f);
    // the shadow lift pulls everything below the band of the brightest light up a little
    q = q + cel.bands.w * saturate(-q) * 0.25;
    let banded = exp2(q * cel.bands.x);

    let scale = mix(1.0, banded / light, cel.bands.z);

    // warm in the sun, cool in the shade, by how many stops the (banded) light is under full sun
    let under = saturate(-log2(max(banded, 1e-6) / cel.warm.w) / cel.cool.w);
    let tint = mix(cel.warm.rgb, cel.cool.rgb, under);
    // faces up a little lighter, faces down a little darker
    let n = normalize(pbr_input.N);
    let hemi = 1.0 + cel.ground.w * 0.5 * n.y;
    // sides darken toward the ground (not floors: they lie on it)
    let h = in.world_position.y - cel.ground.z;
    let side = 1.0 - smoothstep(0.5, 0.8, abs(n.y));
    let contact = 1.0 - cel.ground.x * side * (1.0 - smoothstep(0.0, cel.ground.y, h));

    // the surface's pattern (flat for a paint without one, and when the look is off)
    var pattern = vec3<f32>(1.0);
    var patterned = surface.kind.x > 0.5 && surface.kind.y > 0.0;
#ifdef VERTEX_UVS_A
    // an object's faces (ArtMesh::object: a prop, a vehicle, a loot container) carry UV (1, 0): flat, whatever the paint
    patterned = patterned && in.uv.x < 0.5;
#endif
    if (patterned) {
        let dist = distance(in.world_position.xyz, view_bindings::view.world_position);
        pattern = pattern_tint(pattern_tone(in.world_position.xyz, in.world_normal, dist, footprint));
    }

    out.color = vec4<f32>(lit.rgb * scale * tint * (hemi * contact) * pattern, lit.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
