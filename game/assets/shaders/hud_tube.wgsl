// The shield's fuel as the liquid in a slanted glass tube (src/hud_pieces/style.rs `TubeMaterial`; the look is
// art/mocks/ui_premium_hud/tube.js). The node is the tube with `pad` around it for the caps' overhang and the glow.

#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Tube {
    // the liquid's upper and lower colour and its glow (linear rgba)
    top: vec4<f32>,
    low: vec4<f32>,
    glow: vec4<f32>,
    // x: how full (0..1), y: how full once the vial is in (x when none is), z: the tank's grade, w: 1 with fuel in it
    level: vec4<f32>,
    // design px: x the tube's width, y its height, z the pad, w the lean over the height
    size: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> m: Tube;

const CAP: f32 = 16.0;
const GAP: f32 = 7.0;
const PAPER: vec3<f32> = vec3<f32>(0.905, 0.871, 0.791);
const DRY: vec3<f32> = vec3<f32>(0.227, 0.279, 0.429);
const INK: vec3<f32> = vec3<f32>(0.0037, 0.007, 0.0176);

// How much of the pixel at `q` (x already straightened from the slash) lies in a box, `aa` design px wide edges.
fn cover(q: vec2<f32>, x0: f32, x1: f32, y0: f32, y1: f32, aa: f32) -> f32 {
    let d = min(min(q.x - x0, x1 - q.x), min(q.y - y0, y1 - q.y));
    return clamp(d / aa + 0.5, 0.0, 1.0);
}

fn over(under: vec4<f32>, c: vec3<f32>, a: f32) -> vec4<f32> {
    // premultiplied
    return vec4(c * a + under.rgb * (1.0 - a), a + under.a * (1.0 - a));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let w = m.size.x;
    let h = m.size.y;
    let pad = m.size.z;
    let lean = m.size.w;
    let design = vec2(w + lean + 2.0 * pad, h + 2.0 * pad);
    let aa = design.x / max(in.size.x, 1.0);
    let p = in.uv * design - vec2(pad);
    // the slash straightened: x counts from the slanted left side
    let q = vec2(p.x - lean * (1.0 - p.y / h), p.y);
    let x0 = CAP + GAP;
    let x1 = w - CAP - GAP;
    let run = x1 - x0;
    let t = globals.time;
    let lit = m.level.w;
    // the liquid's end moves a little, as liquid does
    let sway = sin(q.y * 0.16 + t * 1.7) * 0.9 + sin(t * 0.9) * 0.6;
    let end = x0 + run * m.level.x + sway * step(m.level.x, 0.995) * lit;
    let to = max(end, x0 + run * m.level.y);

    var c = vec4<f32>(0.0);
    // the glow around the liquid
    if lit > 0.5 || to > end + 0.5 {
        let out = max(vec2(max(x0 - q.x, q.x - to), max(-q.y, q.y - h)), vec2(0.0));
        let d = length(out);
        c = over(c, m.glow.rgb, 0.34 * exp(-d * d / 110.0));
    }
    // the glass
    let glass = cover(q, x0, x1, 0.0, h, aa);
    c = over(c, INK, glass * mix(0.46, 0.7, lit));
    let shade = smoothstep(0.4, 1.0, q.y / h);
    let liquid = mix(m.top.rgb, m.low.rgb, shade);
    // what the vial is still pouring in, paler
    if to > end + 0.5 {
        c = over(c, liquid, 0.5 * cover(q, end, to, 0.0, h, aa));
        c = over(c, vec3(1.0), 0.9 * cover(q, to - 3.0, to, 0.0, h, aa));
    }
    if lit > 0.5 {
        c = over(c, liquid, cover(q, x0, end, 0.0, h, aa));
        c = over(c, vec3(1.0), 0.85 * cover(q, max(end - 4.0, x0), end, 0.0, h, aa));
        // bubbles drifting along the tube
        let room = end - x0 - 34.0;
        let n = i32(round(16.0 * m.level.x));
        for (var i = 0; i < n; i++) {
            let k = f32(i);
            let s = k % 3.0;
            let along = fract(k * 0.6180 + t * (0.010 + 0.004 * s));
            let at = vec2(x0 + 17.0 + along * max(room, 1.0), h * 0.35 + (k * 53.0) % 19.0 + sin(t * 0.8 + k) * 1.5);
            let r = 1.3 + s * 0.8;
            // fades in and out at the ends of its way
            let a = (0.35 + 0.12 * s) * smoothstep(0.0, 0.06, along) * (1.0 - smoothstep(0.94, 1.0, along));
            c = over(c, vec3(1.0), a * clamp((r - distance(q, at)) / aa + 0.5, 0.0, 1.0));
        }
    }
    // the light along the glass
    c = over(c, vec3(1.0), mix(0.14, 0.34, lit) * cover(q, x0, x1, h * 0.1, h * 0.25, aa));
    // the caps, and one mark a grade on the far one
    let caps = max(cover(q, 0.0, CAP, -4.0, h + 4.0, aa), cover(q, w - CAP, w, -4.0, h + 4.0, aa));
    c = over(c, mix(DRY, PAPER, lit), caps);
    for (var i = 0; i < i32(m.level.z); i++) {
        let y = 3.0 + f32(i) * 9.0;
        c = over(c, INK, cover(q, w - CAP + 3.0, w - 3.0, y, y + 5.0, aa));
    }
    return vec4(c.rgb / max(c.a, 1e-4), c.a);
}
