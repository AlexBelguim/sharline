// Harbour Yard's sea (val_etf/src/harbour/water.rs, numbers in assets/data/harbour_art.ron `water`): a StandardMaterial
// extension, alpha blended, lit and banded like the cel material (cel.wgsl). Its colour comes from the depth of water
// over whatever lies beneath it, read from the depth prepass: shallow and clear over the quay's foot, the hulls and
// the shoals, deep and opaque beyond; a foam line where it meets them, and a second line breathing just off it. The
// surface is never still: a swell of gradient noise tilts its normal (so the cel bands and the sun's glints break it
// into facets), and two layers of moving Voronoi cell edges draw the toon caustic net over all of it, faded out with
// distance where the lines would shimmer. Everything runs on the view's clock. Without a depth prepass the water
// reads as deep everywhere.

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, globals},
    view_transformations::depth_ndc_to_view_z,
}
#ifdef DEPTH_PREPASS
#import bevy_pbr::prepass_utils
#endif

struct Cel {
    bands: vec4<f32>,
    warm: vec4<f32>,
    cool: vec4<f32>,
    ground: vec4<f32>,
}

struct Water {
    // rgb deep (linear), w: opacity where deep
    deep: vec4<f32>,
    // rgb shallow, w: the depth over which shallow turns deep (m)
    shallow: vec4<f32>,
    // rgb foam, w: the foam band (m of depth)
    foam: vec4<f32>,
    // rgb ripple lines, w: their size (m)
    ripple: vec4<f32>,
    // x: drift speed, y: opacity at the edge, z: line width
    motion: vec4<f32>,
    cel: Cel,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> water: Water;

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}

// Gradient noise (-1..1): smooth, with no grid-aligned creases (value noise showed its cells as seams).
fn gnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = dot(hash22(i) * 2.0 - 1.0, f);
    let b = dot(hash22(i + vec2<f32>(1.0, 0.0)) * 2.0 - 1.0, f - vec2<f32>(1.0, 0.0));
    let c = dot(hash22(i + vec2<f32>(0.0, 1.0)) * 2.0 - 1.0, f - vec2<f32>(0.0, 1.0));
    let d = dot(hash22(i + vec2<f32>(1.0, 1.0)) * 2.0 - 1.0, f - vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y) * 1.4;
}

// The swell's height (m) at p: two layers of gradient noise drifting different ways, and a long low swell.
fn swell(p: vec2<f32>, t: f32) -> f32 {
    let a = gnoise(p * 0.11 + vec2<f32>(0.21, 0.13) * t);
    let b = gnoise(p * 0.23 - vec2<f32>(0.11, 0.27) * t + vec2<f32>(5.2, 1.3));
    let c = sin(dot(p, vec2<f32>(0.05, 0.035)) - t * 0.9);
    return a * 0.35 + b * 0.18 + c * 0.12;
}

// Cell lines: the edges of moving Voronoi cells (F2 - F1 small), the toon water's caustic net. Returns F2 - F1.
fn cells(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var f1 = 8.0;
    var f2 = 8.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let o = vec2<f32>(f32(x), f32(y));
            let h = hash22(i + o);
            let c = o + 0.5 + 0.42 * sin(t * (0.6 + 0.5 * h) + 6.2831 * h);
            let d = length(c - f);
            if d < f1 {
                f2 = f1;
                f1 = d;
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    return f2 - f1;
}

// Metres of water straight down from this point to whatever the depth prepass saw behind it (1e4: nothing).
fn water_depth(frag: vec4<f32>, world: vec3<f32>) -> f32 {
    var depth = 1e4;
#ifdef DEPTH_PREPASS
    let scene = prepass_utils::prepass_depth(frag, 0u);
    let own_z = depth_ndc_to_view_z(frag.z);
    let scene_z = depth_ndc_to_view_z(max(scene, 1e-7));
    // along the view ray, then straight down
    let ray = normalize(world - view.world_position);
    let forward = -normalize(view.world_from_view[2].xyz);
    let along = max(own_z - scene_z, 0.0) / max(dot(ray, forward), 0.05);
    let d = along * abs(ray.y);
    depth = select(d, 1e4, scene <= 0.0);
#endif
    return depth;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // the cell lines first: their derivatives must be taken before anything branches
    let p = in.world_position.xz;
    let t = globals.time * water.motion.x * 10.0;
    let warp = vec2<f32>(gnoise(p * 0.05 + 0.1 * t), gnoise(p * 0.05 - 0.1 * t + 7.7)) * 1.6;
    let s1 = (p + warp) / water.ripple.w;
    let s2 = (p - warp * 0.7) / (water.ripple.w * 0.55) + vec2<f32>(3.1, 8.4);
    let e1 = cells(s1, t);
    let e2 = cells(s2, t * 1.3);
    let fw1 = fwidth(e1);
    let fw2 = fwidth(e2);
    let width = water.motion.z;
    let l1 = 1.0 - smoothstep(width - fw1, width + fw1, e1);
    let l2 = 1.0 - smoothstep(width * 0.8 - fw2, width * 0.8 + fw2, e2);
    // gone where a line would be thinner than a pixel can hold (far out it is all one colour)
    let line = max(l1 * (1.0 - smoothstep(0.12, 0.3, fw1)), 0.6 * l2 * (1.0 - smoothstep(0.12, 0.3, fw2)));

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let depth = water_depth(in.position, in.world_position.xyz);
    let dist = length(in.world_position.xyz - view.world_position);

    // wave facets: the swell's slope tilts the normal, so the cel bands and the sun's glints break up the surface
    let ht = globals.time * 0.6;
    let e = 0.6;
    let h0 = swell(p, ht);
    let hx = swell(p + vec2<f32>(e, 0.0), ht);
    let hz = swell(p + vec2<f32>(0.0, e), ht);
    let calm = 1.0 - smoothstep(60.0, 400.0, dist);
    let tilt = 1.6 * calm;
    let n = normalize(vec3<f32>(-(hx - h0) / e * tilt, 1.0, -(hz - h0) / e * tilt));
    pbr_input.N = n;
    pbr_input.world_normal = n;

    // shallow over anything close below, deep beyond; the crests a touch lighter
    let deep = smoothstep(0.0, water.shallow.w, depth);
    var col = mix(water.shallow.rgb, water.deep.rgb, deep);
    col = col * (1.0 + 0.18 * calm * smoothstep(0.1, 0.45, h0));
    col = mix(col, water.ripple.rgb, line * (0.45 + 0.4 * deep));

    // the foam where the water meets something (the band widens with distance so it still reads there), ragged,
    // and a second line breathing just off it
    let band0 = water.foam.w * (1.0 + dist * 0.025);
    let rag = gnoise(p * 1.1 + vec2<f32>(0.0, globals.time * 0.4)) * 0.5 + 0.5;
    let band = band0 * (0.6 + 0.8 * rag);
    var foam = 1.0 - smoothstep(band * 0.8, band, depth);
    let swell_at = band0 * (2.0 + 0.5 * sin(globals.time * 1.1 + rag * 3.0));
    let ring = 1.0 - smoothstep(0.08, 0.16, abs(depth - swell_at) / max(band0, 1e-3));
    foam = max(foam, ring * 0.8 * smoothstep(0.3, 0.5, rag));
    col = mix(col, water.foam.rgb, foam);

    pbr_input.material.base_color = vec4<f32>(col, 1.0);
    let lit = apply_pbr_lighting(pbr_input);

    // the cel bands, as cel.wgsl does them
    let cel = water.cel;
    let albedo = max(luminance(col), 1e-4);
    let light = max(luminance(lit.rgb) / albedo, 1e-6);
    let sb = log2(light) / cel.bands.x;
    let i = floor(sb);
    let f = sb - i;
    let w = max(cel.bands.y, 1e-3);
    var q = i + smoothstep(0.5 - w, 0.5 + w, f);
    q = q + cel.bands.w * saturate(-q) * 0.25;
    let banded = exp2(q * cel.bands.x);
    let scale = mix(1.0, banded / light, cel.bands.z);
    let under = saturate(-log2(max(banded, 1e-6) / cel.warm.w) / cel.cool.w);
    let tint = mix(cel.warm.rgb, cel.cool.rgb, under);

    let alpha = max(mix(water.motion.y, water.deep.w, deep), foam);
    var out: FragmentOutput;
    out.color = vec4<f32>(lit.rgb * scale * tint, alpha);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
