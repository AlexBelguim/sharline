// The ship hub's sky (val_etf/src/hub/sky.rs): the big planet, the four moons, the twin suns, the stars, and the
// drop pod's cloud layers. One material for all of it, drawn on the sky layer by its own camera (it only turns with
// the view, never moves, so the bodies sit at "infinity"). Everything is procedural: no texture.
//
// u.kind.x picks what is drawn:
//   0  a body: sphere, invented surfaces by u.kind.y (0 earthlike, 1 ocean, 2 ice, 3 desert, 4 rock mesas), spun on
//      the view's clock about its axis, lit by the two suns (a soft terminator, the companion's warm rim), with an
//      atmosphere Fresnel rim and drifting clouds where it has them;
//   1  an atmosphere shell: a slightly larger sphere, additive, glowing at the limb on the lit side;
//   2  the stars: an inside-out sphere, hashed star cells that twinkle, and a faint galactic band;
//   3  a sun: a camera-facing card, a bright disc and its glow (additive);
//   4  a cloud deck (the drop pod): a flat card of drifting cloud, alpha blended.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals},
}

struct Sky {
    // x what (above), y surface, z seed, w spin (rad/s)
    kind: vec4<f32>,
    // rgb deep water / base, w share under water
    deep: vec4<f32>,
    // rgb shallow, w feature scale
    shallow: vec4<f32>,
    // rgb land low, w cloud cover
    land: vec4<f32>,
    // rgb land high, w cloud drift (rad/s)
    land2: vec4<f32>,
    // rgb accent (beaches, cracks, rims), w ice caps from this latitude
    accent: vec4<f32>,
    // rgb clouds, w detail (cracks, craters)
    cloud: vec4<f32>,
    // rgb atmosphere, w its strength
    rim: vec4<f32>,
    // xyz toward the main sun, w its strength
    sun: vec4<f32>,
    // xyz toward the companion, w its strength
    sun2: vec4<f32>,
    // rgb the companion's colour
    sun2_color: vec4<f32>,
    // stars: x cells, y coverage, z brightness, w band strength; sun: x glow (in disc radii); deck: x opacity, y drift
    extra: vec4<f32>,
    // stars: rgb the band; sun: rgb its colour
    band: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> u: Sky;

// ------------------------------------------------------------------------------------------------ noise

fn hash13(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn hash33(p: vec3<f32>) -> vec3<f32> {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = mix(hash13(i), hash13(i + vec3<f32>(1.0, 0.0, 0.0)), w.x);
    let b = mix(hash13(i + vec3<f32>(0.0, 1.0, 0.0)), hash13(i + vec3<f32>(1.0, 1.0, 0.0)), w.x);
    let c = mix(hash13(i + vec3<f32>(0.0, 0.0, 1.0)), hash13(i + vec3<f32>(1.0, 0.0, 1.0)), w.x);
    let d = mix(hash13(i + vec3<f32>(0.0, 1.0, 1.0)), hash13(i + vec3<f32>(1.0, 1.0, 1.0)), w.x);
    return mix(mix(a, b, w.y), mix(c, d, w.y), w.z);
}

fn fbm(p: vec3<f32>, octaves: i32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    var norm = 0.0;
    for (var i = 0; i < octaves; i++) {
        sum += amp * noise3(q);
        norm += amp;
        q = q * 2.03 + vec3<f32>(1.7, 9.2, 3.1);
        amp *= 0.5;
    }
    return sum / norm;
}

// Cellular noise: the nearest and second-nearest feature distances (cracks are where they meet; craters round the
// nearest).
fn cells(p: vec3<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    var d1 = 8.0;
    var d2 = 8.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let o = vec3<f32>(f32(x), f32(y), f32(z));
                let r = o + hash33(i + o) - f;
                let d = dot(r, r);
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
    }
    return vec2<f32>(sqrt(d1), sqrt(d2));
}

fn rot_y(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

// Craters: a darker bowl and a light rim round the nearest cell point, on some cells only.
fn craters(d: vec3<f32>, scale: f32, amount: f32, seed: vec3<f32>) -> vec2<f32> {
    let p = d * scale + seed;
    let c = cells(p);
    let keep = step(1.0 - amount * 0.6, hash13(floor(p) + 3.7));
    let r = 0.32;
    let bowl = (1.0 - smoothstep(r * 0.55, r, c.x)) * keep;
    let rim = smoothstep(r * 0.75, r, c.x) * (1.0 - smoothstep(r, r * 1.25, c.x)) * keep;
    return vec2<f32>(bowl, rim);
}

// ------------------------------------------------------------------------------------------------ surfaces

fn surface_color(d: vec3<f32>, kind: f32) -> vec3<f32> {
    let seed = vec3<f32>(u.kind.z, u.kind.z * 1.7, u.kind.z * 2.3);
    let s = u.shallow.w;
    let warp = vec3<f32>(fbm(d * s * 0.8 + seed + 5.2, 3), fbm(d * s * 0.8 + seed + 1.3, 3), fbm(d * s * 0.8 + seed + 9.1, 3));
    let h = fbm(d * s + (warp - 0.5) * 1.6 + seed, 6);
    let detail = u.cloud.w;
    if kind < 1.5 {
        // Earthlike and ocean: water below the threshold, coasts, beaches, land low to high, ice caps.
        let th = mix(0.36, 0.62, u.deep.w);
        let water = mix(u.deep.rgb, u.shallow.rgb, smoothstep(th - 0.09, th, h));
        let up = smoothstep(th + 0.02, th + 0.2, h + (fbm(d * s * 4.0 + seed, 3) - 0.5) * 0.12);
        var land = mix(u.land.rgb, u.land2.rgb, up);
        land = mix(u.accent.rgb, land, smoothstep(th, th + 0.018, h));
        var c = select(water, land, h > th);
        let lat = abs(d.y) + (fbm(d * 6.0 + seed, 3) - 0.5) * 0.08;
        c = mix(c, vec3<f32>(0.93, 0.95, 0.97), smoothstep(u.accent.w, u.accent.w + 0.04, lat));
        return c;
    }
    if kind < 2.5 {
        // Ice: plates of two whites, blue cracks along cell edges, a few craters.
        var c = mix(u.deep.rgb, u.shallow.rgb, smoothstep(0.4, 0.6, h));
        c = mix(c, u.land2.rgb, smoothstep(0.62, 0.75, fbm(d * s * 2.0 + seed + 4.0, 4)) * 0.6);
        let cl = cells(d * s * 1.6 + seed);
        let crack = 1.0 - smoothstep(0.0, 0.05 + 0.03 * detail, cl.y - cl.x);
        c = mix(c, u.accent.rgb, crack * detail);
        let cr = craters(d, s * 2.5, detail * 0.5, seed + 11.0);
        c = mix(c, u.land.rgb, cr.x * 0.7);
        return c + cr.y * 0.08;
    }
    if kind < 3.5 {
        // Desert: dune ripples, a winding canyon band, grey plateaus and craters.
        let ripple = sin(dot(d, normalize(vec3<f32>(0.3, 0.8, 0.5))) * 80.0 * s / 2.4 + fbm(d * s * 3.0 + seed, 3) * 9.0);
        var c = mix(u.shallow.rgb, u.land.rgb, smoothstep(0.35, 0.65, h) * 0.7 + ripple * 0.06);
        let wind = d.y + (fbm(d * s * 1.2 + seed + 2.0, 4) - 0.5) * 0.6;
        let canyon = 1.0 - smoothstep(0.06, 0.13, abs(wind));
        c = mix(c, u.deep.rgb, canyon);
        let edge = smoothstep(0.05, 0.08, abs(wind)) * (1.0 - smoothstep(0.08, 0.13, abs(wind)));
        c = mix(c, u.accent.rgb, edge * 0.7);
        c = mix(c, u.land2.rgb, smoothstep(0.62, 0.7, h) * (1.0 - canyon));
        let cr = craters(d, s * 3.0, detail, seed + 7.0);
        c = mix(c, u.accent.rgb, cr.x * 0.45);
        return c + cr.y * 0.12;
    }
    // Rock: mesas in terraces with dark cliff lines, and craters.
    let steps = 6.0;
    let t = h * steps;
    let q = floor(t) / steps;
    var c = mix(u.deep.rgb, u.land2.rgb, smoothstep(0.25, 0.75, q));
    let cliff = 1.0 - smoothstep(0.0, 0.12, fract(t));
    c = mix(c, u.accent.rgb, cliff * 0.8);
    c = mix(c, u.shallow.rgb, (fbm(d * s * 5.0 + seed, 3) - 0.5) * 0.5 + 0.2);
    let cr = craters(d, s * 3.2, detail, seed + 5.0);
    c = mix(c, u.accent.rgb, cr.x * 0.5);
    return c + cr.y * 0.1;
}

fn clouds(d: vec3<f32>) -> f32 {
    let cover = u.land.w;
    if cover <= 0.0 {
        return 0.0;
    }
    let t = globals.time * u.land2.w;
    let dc = rot_y(d, -t);
    let seed = vec3<f32>(u.kind.z * 3.1, 0.0, u.kind.z);
    // Swirls: the lookup bent round a slow field.
    let swirl = vec3<f32>(fbm(dc * 2.0 + seed, 3), fbm(dc * 2.0 + seed + 7.7, 3), fbm(dc * 2.0 + seed + 3.3, 3)) - 0.5;
    let c = fbm(dc * 4.5 + swirl * 2.2 + seed, 5);
    let band = 0.75 + 0.25 * cos(d.y * 9.0);
    return smoothstep(1.0 - cover - 0.06, 1.0 - cover + 0.2, c * band + 0.08);
}

fn lit(albedo: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let l = normalize(u.sun.xyz);
    let l2 = normalize(u.sun2.xyz);
    let ndl = dot(n, l);
    let day = smoothstep(-0.12, 0.55, ndl);
    let warm = max(dot(n, l2), 0.0);
    return albedo * (0.035 + u.sun.w * day) + albedo * u.sun2_color.rgb * u.sun2.w * warm * 0.55;
}

// ------------------------------------------------------------------------------------------------ fragment

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let kind = u.kind.x;
    let to_eye = normalize(view.world_position - in.world_position.xyz);
    if kind < 0.5 {
        let n = normalize(in.world_normal);
        let d = rot_y(n, -globals.time * u.kind.w);
        var albedo = surface_color(d, u.kind.y);
        let cl = clouds(d);
        albedo = mix(albedo, u.cloud.rgb, cl);
        var c = lit(albedo, n);
        let fres = pow(1.0 - max(dot(n, to_eye), 0.0), 3.0);
        let lit_side = smoothstep(-0.35, 0.45, dot(n, normalize(u.sun.xyz)));
        c += u.rim.rgb * u.rim.w * fres * (0.2 + 0.8 * lit_side);
        return vec4<f32>(c, 1.0);
    }
    if kind < 1.5 {
        // The atmosphere shell: strongest at the limb, on the lit side.
        let n = normalize(in.world_normal);
        let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 2.6);
        let lit_side = smoothstep(-0.4, 0.5, dot(n, normalize(u.sun.xyz)));
        let a = edge * u.rim.w * (0.15 + 0.85 * lit_side) * 0.9;
        return vec4<f32>(u.rim.rgb * a, a);
    }
    if kind < 2.5 {
        // Stars on the inside of a big sphere round the sky camera.
        let dir = -to_eye;
        let cellsize = u.extra.x;
        let p = dir * cellsize;
        let i = floor(p);
        let f = fract(p);
        let r = hash33(i);
        let centre = 0.25 + 0.5 * r;
        let dist = length(f - centre);
        let on = step(hash13(i + 17.0), u.extra.y);
        let twinkle = 0.75 + 0.25 * sin(globals.time * (1.0 + 3.0 * r.z) + r.x * 40.0);
        let star = (1.0 - smoothstep(0.0, 0.16, dist)) * on * (0.35 + 0.65 * r.y) * twinkle * u.extra.z;
        let tint = mix(vec3<f32>(0.75, 0.85, 1.0), vec3<f32>(1.0, 0.9, 0.75), r.x);
        let axis = normalize(vec3<f32>(0.35, 0.8, -0.48));
        let across = dot(dir, axis);
        let band = exp(-across * across / 0.05) * (0.4 + 0.6 * fbm(dir * 3.5, 4)) * u.extra.w;
        let base = vec3<f32>(0.006, 0.008, 0.018);
        return vec4<f32>(base + u.band.rgb * band + tint * star, 1.0);
    }
    if kind < 3.5 {
        // A sun: the disc fills 1 / (1 + glow) of the card's radius; past it the glow falls off.
        let r = length(in.uv - vec2<f32>(0.5)) * 2.0;
        let disc = 1.0 / (1.0 + u.extra.x);
        let core = 1.0 - smoothstep(disc * 0.9, disc, r);
        let glow = pow(max(1.0 - r, 0.0), 2.4);
        let c = u.band.rgb * (core * 3.0 + glow * 0.9);
        let a = clamp(core + glow, 0.0, 1.0);
        return vec4<f32>(c, a);
    }
    // A cloud deck: drifting cloud on a flat card, faded at its edges.
    let q = in.uv * 6.0 + vec2<f32>(globals.time * u.extra.y, u.kind.z);
    let n3 = vec3<f32>(q.x, q.y, u.kind.z * 0.37);
    let c = fbm(n3 + (vec3<f32>(fbm(n3 * 0.5, 3), fbm(n3 * 0.5 + 4.1, 3), 0.0) - 0.5) * 1.5, 5);
    let edge = 1.0 - smoothstep(0.35, 0.5, length(in.uv - vec2<f32>(0.5)));
    let a = smoothstep(0.38, 0.62, c) * edge * u.extra.x;
    let shade = mix(u.deep.rgb, u.cloud.rgb, smoothstep(0.4, 0.8, c));
    return vec4<f32>(shade, a);
}
