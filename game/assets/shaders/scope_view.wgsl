// The view through a magnified scope (src/weapon_models/optic_view.rs `ScopeMaterial`): over the whole screen, clear in
// the window where the zoomed view shows. Round it the eyepiece, too close to the eye to be sharp, and the world and the
// gun beyond it out of focus. The reticle is drawn here, with lines a set number of pixels wide.
// Distances are shares of the screen's height from its centre, y down.

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Scope {
    // x: window radius, y: tube radius, z: edge softness, w: vignette width
    tube: vec4<f32>,
    // xy: the eyepiece's drift, z: blur radius, w: how far it has opened (0..1)
    view: vec4<f32>,
    // x: 0 prism, 1 rifle, 2 variable, 3 duplex, y: step, z: line width (px), w: pale halo's strength
    reticle: vec4<f32>,
    // rgb: the lit centre (linear), a: strength
    lit: vec4<f32>,
    // x: brightness of the surround (0: none, dark), y: the window's radius in the housing's picture (0: no picture)
    surround: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: Scope;
@group(1) @binding(1) var surround_texture: texture_2d<f32>;
@group(1) @binding(2) var surround_sampler: sampler;
@group(1) @binding(3) var digits_texture: texture_2d<f32>;
@group(1) @binding(4) var digits_sampler: sampler;
@group(1) @binding(5) var frame_texture: texture_2d<f32>;
@group(1) @binding(6) var frame_sampler: sampler;

const TAU: f32 = 6.2831853;

fn blurred(uv: vec2<f32>, radius: f32, aspect: f32, turn: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 32; i++) {
        let k = f32(i) + 0.5;
        let a = k * 2.3999632 + turn;
        let r = radius * sqrt(k / 32.0);
        let q = uv + vec2<f32>(cos(a) / aspect, sin(a)) * r;
        sum += textureSampleLevel(surround_texture, surround_sampler, clamp(q, vec2<f32>(0.002), vec2<f32>(0.998)), 0.0).rgb;
    }
    return sum / 32.0;
}

// Coverage of a line `w` px wide at distance d (px).
fn line(d: f32, w: f32) -> f32 {
    return saturate(0.5 + w * 0.5 - abs(d));
}

// Coverage of the stretch lo..hi (px).
fn span(x: f32, lo: f32, hi: f32) -> f32 {
    return saturate(x - lo + 0.5) * saturate(hi - x + 0.5);
}

fn glyph(n: i32, q: vec2<f32>, h: f32) -> f32 {
    // q: from the digit's centre, h: its height
    let c = vec2<f32>(q.x / (h * 0.62) + 0.5, q.y / h + 0.5);
    let inside = step(0.0, c.x) * step(c.x, 1.0) * step(0.0, c.y) * step(c.y, 1.0);
    let uv = vec2<f32>((f32(n) + clamp(c.x, 0.02, 0.98)) / 10.0, clamp(c.y, 0.02, 0.98));
    return textureSampleLevel(digits_texture, digits_sampler, uv, 0.0).r * inside;
}

// A digit, grown by g steps on every side (its pale edge).
fn digit(n: i32, q: vec2<f32>, h: f32, g: f32) -> f32 {
    var c = glyph(n, q, h);
    if g > 0.0 {
        c = max(c, max(glyph(n, q + vec2<f32>(g, 0.0), h), glyph(n, q - vec2<f32>(g, 0.0), h)));
        c = max(c, max(glyph(n, q + vec2<f32>(0.0, g), h), glyph(n, q - vec2<f32>(0.0, g), h)));
    }
    return c;
}

// The rifle reticle: x: dark lines, y: lit centre. s: from the aim point in steps, u: pixels per step.
fn rifle(s: vec2<f32>, u: f32, w: f32) -> vec2<f32> {
    let g = max(w - m.reticle.z, 0.0) * 0.5 / u;
    let a = abs(s);
    let d = s * u;
    let reach = 11.0;
    var dark = 0.0;
    // the cross, open round the aim point
    dark = max(dark, line(d.y, w) * span(a.x * u, 0.45 * u, reach * u));
    dark = max(dark, line(d.x, w) * span(a.y * u, 0.45 * u, reach * u) * select(1.0, step(-6.0, s.y), s.y < 0.0));
    // ticks: long on whole steps, short on halves
    let ix = round(a.x);
    let hx = floor(a.x) + 0.5;
    let iy = round(a.y);
    let hy = floor(a.y) + 0.5;
    if ix >= 1.0 && ix <= 10.0 {
        let l = select(0.22, 0.38, i32(ix) % 2 == 0);
        dark = max(dark, line((a.x - ix) * u, w) * span(a.y * u, -1.0, l * u));
    }
    if hx < 10.0 {
        dark = max(dark, line((a.x - hx) * u, w * 0.8) * span(a.y * u, -1.0, 0.12 * u) * 0.8);
    }
    if iy >= 1.0 && iy <= select(10.0, 6.0, s.y < 0.0) {
        let l = select(0.22, 0.38, i32(iy) % 2 == 0);
        dark = max(dark, line((a.y - iy) * u, w) * span(a.x * u, -1.0, l * u));
    }
    if hy < select(10.0, 6.0, s.y < 0.0) {
        dark = max(dark, line((a.y - hy) * u, w * 0.8) * span(a.x * u, -1.0, 0.12 * u) * 0.8);
    }
    // the tree under the aim point: small crosses on whole steps, dots between, wider every row
    if s.y > 0.5 && iy >= 2.0 && iy <= 9.0 {
        let wide = 1.0 + floor(iy * 0.5);
        if ix >= 1.0 && ix <= wide {
            let c = vec2<f32>(a.x - ix, a.y - iy) * u;
            let arm = 0.13 * u;
            let cr = max(line(c.x, w) * span(abs(c.y), -1.0, arm), line(c.y, w) * span(abs(c.x), -1.0, arm));
            let dt = saturate(1.4 + w * 0.5 - length(c));
            dark = max(dark, select(dt, cr, i32(iy) % 2 == 0) * 0.92);
        }
        // the row's number at its right end
        if i32(iy) % 2 == 0 {
            dark = max(dark, digit(i32(iy), vec2<f32>(s.x - wide - 0.85, s.y - iy), 0.72, g));
            dark = max(dark, digit(i32(iy), vec2<f32>(s.x + wide + 0.85, s.y - iy), 0.72, g));
        }
    }
    // numbers over the arms
    if i32(ix) % 2 == 0 && ix >= 2.0 && ix <= 8.0 {
        dark = max(dark, digit(i32(ix), vec2<f32>(a.x * sign(s.x) - ix * sign(s.x), s.y + 0.85), 0.72, g));
    }
    // heavy posts from the edge
    let post = max(max(line(d.y, 4.2) * step(reach, a.x), 0.0), line(d.x, 4.2) * step(reach, s.y));
    dark = max(dark, post);
    // the lit centre: a dot, and the first step of the arms
    let lit = saturate(0.5 + 1.25 - length(d));
    return vec2<f32>(dark, lit);
}

// The prism's reticle: a fine lit horseshoe round a dot, drop marks under it, dark arms.
fn prism(s: vec2<f32>, u: f32, w: f32) -> vec2<f32> {
    let g = max(w - m.reticle.z, 0.0) * 0.5 / u;
    let a = abs(s);
    let d = s * u;
    var dark = line(d.y, w) * span(a.x * u, 2.6 * u, 9.0 * u);
    dark = max(dark, line(d.x, w) * span(s.y * u, 2.4 * u, 9.0 * u));
    let ix = round(a.x);
    if ix >= 3.0 && ix <= 8.0 {
        dark = max(dark, line((a.x - ix) * u, w) * span(a.y * u, -1.0, 0.24 * u));
    }
    for (var i = 0; i < 4; i++) {
        let y = 3.0 + f32(i) * 1.5;
        let half = 1.05 - f32(i) * 0.2;
        dark = max(dark, line((s.y - y) * u, w) * span(a.x * u, -1.0, half * u));
        dark = max(dark, digit(i + 3, vec2<f32>(s.x - half - 0.55, s.y - y), 0.72, g));
    }
    let post = max(line(d.y, 4.2) * step(9.0, a.x), line(d.x, 4.2) * step(9.0, s.y));
    dark = max(dark, post);
    let r = length(s);
    let open = step(-0.72, -s.y / max(r, 1e-3));
    var lit = line((r - 1.7) * u, w * 1.25) * open;
    lit = max(lit, saturate(0.5 + 1.5 - length(d)));
    return vec2<f32>(dark, lit);
}

// The variable sight's reticle: a fine lit ring with four ticks standing out from it, round a dot.
fn variable(s: vec2<f32>, u: f32, w: f32) -> vec2<f32> {
    let a = abs(s);
    let d = s * u;
    let r = length(s);
    var lit = line((r - 2.6) * u, w * 1.25);
    lit = max(lit, line(min(a.x, a.y) * u, w * 1.25) * span(max(a.x, a.y) * u, 2.6 * u, 3.5 * u));
    lit = max(lit, saturate(0.5 + 1.6 - length(d)));
    return vec2<f32>(0.0, lit);
}

// The fixed 2x's reticle: heavy posts from three sides that end in fine lines, open round a small lit chevron whose tip
// is the aim point.
fn duplex(s: vec2<f32>, u: f32, w: f32) -> vec2<f32> {
    let a = abs(s);
    let d = s * u;
    var dark = line(d.y, w) * span(a.x * u, 2.2 * u, 5.5 * u);
    dark = max(dark, line(d.x, w) * span(s.y * u, 2.2 * u, 5.5 * u));
    dark = max(dark, line(d.y, 5.0) * step(5.5, a.x));
    dark = max(dark, line(d.x, 5.0) * step(5.5, s.y));
    let arm = (s.y - a.x * 1.35) * u / 1.68;
    let lit = line(arm - w, w * 2.0) * span(s.y * u, 0.0, 1.05 * u);
    return vec2<f32>(dark, lit);
}

// The light round the shooter, so the housing is dark in a dark room and bright in the sun.
fn light_round() -> f32 {
    var sum = 0.0;
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * TAU / 8.0;
        let c = textureSampleLevel(surround_texture, surround_sampler, vec2<f32>(0.5) + vec2<f32>(cos(a), sin(a)) * 0.42, 0.0).rgb;
        sum += dot(c, vec3<f32>(0.21, 0.72, 0.07));
    }
    return clamp(0.30 + sum / 8.0 * 2.4, 0.30, 1.25);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let aspect = in.size.x / in.size.y;
    let p = (in.uv - 0.5) * vec2<f32>(aspect, 1.0);
    let px = 1.0 / in.size.y;
    let q = p - m.view.xy;
    let r = length(q);
    let dir = q / max(r, 1e-4);
    let soft = m.tube.z;
    let framed = m.surround.y > 0.0;
    let inner = select(m.tube.x, m.surround.y, framed);
    let outer = select(m.tube.y, m.surround.y, framed);

    // ---- beyond the eyepiece: the world and the gun, out of focus
    var beyond = vec3<f32>(0.004, 0.0045, 0.006);
    if m.surround.x > 0.0 && r > outer - soft * 2.5 {
        let turn = fract(sin(dot(in.position.xy, vec2<f32>(12.9898, 78.233))) * 43758.547) * 0.8;
        beyond = blurred(in.uv, m.view.z, aspect, turn) * m.surround.x;
        // the eyepiece shades what is close behind it
        beyond *= 1.0 - 0.45 * exp(-max(r - outer, 0.0) / 0.035);
    }

    // ---- the eyepiece ring: black rubber and anodised metal catching a little light from above
    let t = saturate((r - inner) / (outer - inner));
    let top = saturate(-dir.y * 0.8 - dir.x * 0.35);
    let low = saturate(dir.y * 0.7 + dir.x * 0.5);
    var ring = vec3<f32>(0.0035, 0.0037, 0.0042);
    ring += vec3<f32>(0.050, 0.054, 0.062) * exp(-pow((t - 0.80) / 0.13, 2.0)) * (0.15 + top);
    ring += vec3<f32>(0.020, 0.022, 0.026) * exp(-pow((t - 0.34) / 0.07, 2.0)) * (0.10 + top + 0.5 * low);
    ring += vec3<f32>(0.018, 0.020, 0.025) * exp(-pow((t - 0.06) / 0.035, 2.0)) * (0.15 + low);
    // a coated lens edge
    ring += vec3<f32>(0.004, 0.010, 0.020) * exp(-pow((r - inner) / 0.006, 2.0)) * (0.3 + low);

    let out_mix = smoothstep(outer - soft, outer + soft, r);
    var solid = mix(ring, beyond, out_mix);
    if framed && r > inner - 0.01 {
        // the housing's picture is 3:2 and as tall as the screen
        let c = textureSampleLevel(frame_texture, frame_sampler, vec2<f32>(q.x / 1.5, q.y) + 0.5, 0.0);
        let inside = step(abs(q.x), 0.75);
        let k = select(0.8, light_round(), m.surround.x > 0.0);
        solid = mix(beyond, c.rgb * k, c.a * inside);
    }

    // ---- the window: the zoomed view, darker toward the edge
    let shade = smoothstep(inner - m.tube.w * select(1.0, 0.45, framed), inner - 0.004, r);
    var alpha = shade * shade * select(0.93, 0.70, framed);
    alpha = max(alpha, 1.0 - smoothstep(0.0, 1.0, m.view.w));
    var color = vec3<f32>(0.0);

    // the reticle stays on the aim point, whatever the eyepiece does
    // (whole, even pixels a step and the cross on a pixel's middle, so every line is one crisp row)
    let u = max(round(m.reticle.y / px * 0.5) * 2.0, 4.0);
    let s = (floor(p / px) + select(vec2<f32>(0.0), vec2<f32>(0.5), fract(in.size * 0.5) > vec2<f32>(0.25))) / u;
    let w = m.reticle.z;
    var mark: vec2<f32>;
    var halo: vec2<f32>;
    if m.reticle.x > 2.5 {
        mark = duplex(s, u, w);
        halo = duplex(s, u, w + 2.0);
    } else if m.reticle.x > 1.5 {
        mark = variable(s, u, w);
        halo = vec2<f32>(0.0);
    } else if m.reticle.x > 0.5 {
        mark = rifle(s, u, w);
        halo = rifle(s, u, w + 2.0);
    } else {
        mark = prism(s, u, w);
        halo = prism(s, u, w + 2.0);
    }
    let on = m.view.w;
    // colours times their coverage from here (each mark goes over what is under it), divided out at the end
    let h = halo.x * m.reticle.w * on;
    color = mix(color, vec3<f32>(0.8) * (1.0 - alpha), h);
    alpha = mix(alpha, 1.0, h);
    let k = mark.x * 0.96 * on;
    color = mix(color, vec3<f32>(0.0025), k);
    alpha = mix(alpha, 1.0, k);
    let lit = mark.y * m.lit.a * on;
    color = mix(color, m.lit.rgb, lit);
    alpha = mix(alpha, 1.0, lit);

    // the window's edge is as soft as the ring in front of it
    let edge = select(smoothstep(inner - soft * 0.5, inner + soft * 0.35, r), smoothstep(inner - 1.5 * px, inner + 0.5 * px, r), framed);
    color = mix(color, solid, edge);
    alpha = mix(alpha, 1.0, edge);
    return vec4<f32>(color / max(alpha, 1e-4), alpha);
}
