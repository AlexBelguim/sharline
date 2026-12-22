// The minimap and the full map (src/minimap.rs): the map image laid out by a widget frame (player-centred and turning
// with the view, or north up), cut to a circle or a rounded square, fading into the panel colour at the rim, with a rim
// line. While the HUD is scrambled (an EMP) the picture tears into sideways bands and fills with static.
//
// The frame (vetf_sim::minimap::WidgetFrame): image uv at widget point n (x right, y down, -1..1 edge to edge) is
// centre + n.x * axis_x + n.y * axis_y.

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct MapUniform {
    // xy: image uv at the widget's centre
    centre: vec4<f32>,
    // xy: uv per widget unit to the right (axis_x), zw: per widget unit down (axis_y)
    axes: vec4<f32>,
    // x: 0 circle, 1 rounded square, 2 a box with its right side cut by the slash; y: the corner radius (share of the
    // half size) or the slash's lean (share of the width); z: edge fade and w: rim line width
    // (both in widget units)
    shape: vec4<f32>,
    // x: scramble strength 0..1, y: time (s), z: how opaque the picture is (0..1), w: how far it is calmed
    // down (0 as drawn .. 1 grey and dark)
    fx: vec4<f32>,
    // the panel colour around the map and beyond its edge (linear rgba)
    outside: vec4<f32>,
    // the rim line (linear rgb, a = strength)
    border: vec4<f32>,
    // The battle royale's circle now and the next one, in image uv: xy the centre, zw the radius along u and v.
    zone_now: vec4<f32>,
    zone_next: vec4<f32>,
    // x: the circle now shows (1) or not (0), y: the next one shows, z: how strongly outside is tinted (0..1)
    zone_fx: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: MapUniform;
@group(1) @binding(1) var map_texture: texture_2d<f32>;
@group(1) @binding(2) var map_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

// A circle's edge in screen pixels from `uv` (negative inside): the distance in its radii, scaled to the radius along
// u and to one pixel's step in u.
fn zone_px(uv: vec2<f32>, z: vec4<f32>, px_u: f32) -> f32 {
    let q = (uv - z.xy) / max(z.zw, vec2<f32>(1e-6));
    let d = (length(q) - 1.0) * z.z;
    return d / max(px_u, 1e-7);
}

// Signed distance to the outline in widget units (the half size is 1), negative inside.
fn outline(n: vec2<f32>) -> f32 {
    if m.shape.x < 0.5 {
        return length(n) - 1.0;
    }
    if m.shape.x > 1.5 {
        let right = 1.0 - m.shape.y * (n.y + 1.0);
        return max(max(abs(n.y) - 1.0, -1.0 - n.x), n.x - right);
    }
    let r = clamp(m.shape.y, 0.0, 1.0);
    let q = abs(n) - vec2<f32>(1.0 - r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let n = in.uv * 2.0 - 1.0;
    // one screen pixel in widget units
    let px = 2.0 / max(min(in.size.x, in.size.y), 1.0);
    let s = clamp(m.fx.x, 0.0, 1.0);
    let t = m.fx.y;

    // the scramble tears rows of the picture sideways, a few bands at a time, jumping several times a second
    let band = floor(in.uv.y * 18.0) + floor(t * 9.0) * 7.0;
    let k = hash(vec2<f32>(band, floor(t * 13.0)));
    let tear = select(0.0, (k - 0.5) * 0.7 * s, k > 1.0 - 0.6 * s);
    let uv = m.centre.xy + (n.x + tear) * m.axes.xy + n.y * m.axes.zw;

    let texel = textureSample(map_texture, map_sampler, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)));
    let on_map = all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0));
    var col = select(m.outside.rgb, texel.rgb, on_map);

    let grey = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(col, mix(vec3<f32>(grey), col, 0.45) * 0.5, m.fx.w);

    // The battle royale: outside the circle the picture goes red, the circle's edge is a bright red line and the next
    // circle a white one.
    // one screen pixel's step in u (taken here, in uniform control flow)
    let px_u = fwidth(uv.x);
    if m.zone_fx.x > 0.5 {
        let d = zone_px(uv, m.zone_now, px_u);
        if d > 0.0 {
            col = mix(col, vec3<f32>(0.62, 0.08, 0.10), clamp(m.zone_fx.z, 0.0, 1.0));
        }
        let edge = 1.0 - smoothstep(1.2, 2.6, abs(d));
        col = mix(col, vec3<f32>(1.0, 0.28, 0.22), edge);
    }
    if m.zone_fx.y > 0.5 {
        let line = 1.0 - smoothstep(0.8, 2.0, abs(zone_px(uv, m.zone_next, px_u)));
        col = mix(col, vec3<f32>(0.96, 0.96, 0.92), line * 0.9);
    }

    // static and a rolling scan line while scrambled
    let grain = hash(floor(in.position.xy * 0.5) + vec2<f32>(floor(t * 30.0) * 17.0, floor(t * 30.0) * 5.0));
    col = mix(col, vec3<f32>(grain * 0.55), 0.6 * s);
    let scan = 0.8 + 0.2 * sin(in.position.y * 1.3 + t * 42.0);
    col = col * mix(1.0, scan, s);

    // the rim: the picture fades into the panel colour, then a thin line, then the cut
    let d = outline(n);
    let fade = smoothstep(0.0, 1.0, clamp(-d / max(m.shape.z, 1e-4), 0.0, 1.0));
    col = mix(m.outside.rgb, col, fade * clamp(m.fx.z, 0.0, 1.0));
    let w = max(m.shape.w, px);
    let rim = select(0.0, 1.0 - smoothstep(0.0, px, abs(d + w * 0.5) - w * 0.5), m.shape.w > 0.0);
    col = mix(col, m.border.rgb, rim * m.border.a);
    let alpha = 1.0 - smoothstep(-px, 0.0, d);
    return vec4<f32>(col, alpha * m.outside.a);
}
