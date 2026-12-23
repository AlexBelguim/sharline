// THE LOOT SCANNER's look (val_etf/src/render/scan_glow.rs; DIRECTION_LOG 89): a ring that rolls out from the scanner
// over whatever is there, and what it found glowing: a tint and scan lines on the thing itself, a bright edge round it,
// and only a faint outline where something stands in front. Runs before TAA, so TAA smooths it like the rest.
//
// It reads the depth the frame was just drawn with: every pixel's place in the world comes from it, so nothing needs a
// material, a mesh or a depth prepass of its own.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

const MOST: u32 = 48u;
// Closer to the eye than this is the first-person gun: no ring runs over it, and it hides nothing.
const NEAR_M: f32 = 0.9;
// A thing's own surface may lie this far outside its box (m).
const SKIN_M: f32 = 0.02;

struct Found {
    // xyz: the box's middle, w: how strongly it glows (0..1)
    mid: vec4<f32>,
    // xyz: the way each side runs (unit), w: half its length (m)
    x: vec4<f32>,
    y: vec4<f32>,
    z: vec4<f32>,
    // rgb: its colour (linear light), w: how many times brighter its edges shine
    colour: vec4<f32>,
    // where it is on the screen: min x, min y, max x, max y (uv)
    rect: vec4<f32>,
}

struct Scan {
    world_from_clip: mat4x4<f32>,
    // xyz: the eye, w: how many boxes
    eye: vec4<f32>,
    // xyz: where the scan started, w: how far the ring is (m)
    start: vec4<f32>,
    // rgb: the ring's colour, w: its strength now
    ring: vec4<f32>,
    // x: the ring's width (m), y: its tail (m), z: how much the world is dimmed now, w: the range (m)
    shape: vec4<f32>,
    // x: fill, y: edges, z: hidden outlines, w: an edge's width (px at 1080p)
    look: vec4<f32>,
    found: array<Found, MOST>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var<uniform> scan: Scan;
#ifdef MULTISAMPLED
@group(0) @binding(2) var depth_tex: texture_depth_multisampled_2d;
#else
@group(0) @binding(2) var depth_tex: texture_depth_2d;
#endif

// The place in the world the pixel shows. The sky (depth 0) is far off along the view.
fn place(p: vec2<i32>, size: vec2<i32>) -> vec3<f32> {
    let q = clamp(p, vec2<i32>(0), size - vec2<i32>(1));
    let d = max(textureLoad(depth_tex, q, 0), 1e-6);
    let uv = (vec2<f32>(q) + 0.5) / vec2<f32>(size);
    let w = scan.world_from_clip * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    return w.xyz / w.w;
}

fn turned(v: vec3<f32>, f: Found) -> vec3<f32> {
    return vec3<f32>(dot(v, f.x.xyz), dot(v, f.y.xyz), dot(v, f.z.xyz));
}

fn half_of(f: Found) -> vec3<f32> {
    return vec3<f32>(f.x.w, f.y.w, f.z.w);
}

fn inside(at: vec3<f32>, f: Found) -> bool {
    let q = abs(turned(at - f.mid.xyz, f)) - half_of(f) - SKIN_M;
    return max(q.x, max(q.y, q.z)) <= 0.0;
}

// How far a point on the box's surface is from the nearest edge of its face (m): the middle one of its three distances
// (the smallest is to the face it is on).
fn to_edge(local: vec3<f32>, half: vec3<f32>) -> f32 {
    let e = abs(half - abs(local));
    return max(min(e.x, e.y), min(max(e.x, e.y), e.z));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(screen));
    let p = vec2<i32>(in.position.xy);
    let src = textureLoad(screen, p, 0);
    let uv = (vec2<f32>(p) + 0.5) / vec2<f32>(size);
    let eye = scan.eye.xyz;
    let at = place(p, size);
    let dist = distance(at, eye);
    let dir = (at - eye) / max(dist, 1e-4);

    var out = src.rgb;

    // the world steps back while the scan shows, where the ring has been
    let out_there = distance(at, scan.start.xyz);
    let been = 1.0 - smoothstep(scan.start.w - 0.5, scan.start.w, out_there);
    out = out * (1.0 - scan.shape.z * been);

    // the ring: a bright front and a tail that thins out behind it
    if (scan.ring.w > 0.0 && dist > NEAR_M && out_there <= scan.shape.w) {
        let behind = scan.start.w - out_there;
        let front = 1.0 - smoothstep(0.5, 1.0, abs(behind) / scan.shape.x);
        let tail = step(0.0, behind) * saturate(1.0 - behind / scan.shape.y);
        out = mix(out, scan.ring.rgb, scan.ring.w * max(front, 0.35 * tail * tail));
    }

    let px = max(1, i32(round(scan.look.w * f32(size.y) / 1080.0)));
    // what a pixel covers at 1 m, near enough: from one row to the next, along the view
    let a_pixel = distance(place(p + vec2<i32>(0, 1), size), at);
    let count = min(u32(scan.eye.w), MOST);
    for (var i = 0u; i < count; i = i + 1u) {
        let f = scan.found[i];
        if (uv.x < f.rect.x || uv.y < f.rect.y || uv.x > f.rect.z || uv.y > f.rect.w || f.mid.w <= 0.0) {
            continue;
        }
        let half = half_of(f);
        if (inside(at, f)) {
            // the thing itself: tinted, with lines running down it, and bright where it ends on the screen or at its
            // box's own edges
            let local = turned(at - f.mid.xyz, f);
            let lines = 0.75 + 0.25 * step(0.5, fract(at.y * 45.0));
            let ends = !(inside(place(p + vec2<i32>(px, 0), size), f) && inside(place(p - vec2<i32>(px, 0), size), f)
                && inside(place(p + vec2<i32>(0, px), size), f) && inside(place(p - vec2<i32>(0, px), size), f));
            let width = clamp(a_pixel * f32(px), 0.003, 0.02);
            let rim = max(f32(ends), 1.0 - smoothstep(width, width * 1.6, to_edge(local, half)));
            out = mix(out, f.colour.rgb, f.mid.w * scan.look.x * lines);
            out = mix(out, f.colour.rgb * f.colour.w, f.mid.w * scan.look.y * rim);
            continue;
        }
        // behind something: where the view would meet its box
        let o = turned(eye - f.mid.xyz, f);
        let d = turned(dir, f);
        let inv = 1.0 / select(d, vec3<f32>(1e-6), abs(d) < vec3<f32>(1e-6));
        let t1 = (-half - o) * inv;
        let t2 = (half - o) * inv;
        let lo = min(t1, t2);
        let hi = max(t1, t2);
        let t = max(lo.x, max(lo.y, lo.z));
        if (t <= 0.0 || t > min(hi.x, min(hi.y, hi.z)) || dist < NEAR_M || t < dist) {
            continue;
        }
        let width = clamp(t * 0.0011 * f32(px), 0.004, 0.05);
        let line = 1.0 - smoothstep(width, width * 1.6, to_edge(o + d * t, half));
        out = mix(out, f.colour.rgb, f.mid.w * scan.look.z * max(line, 0.12));
    }
    return vec4<f32>(out, src.a);
}
