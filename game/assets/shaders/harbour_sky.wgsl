// Harbour Yard's sky (val_etf/src/harbour/sky.rs, numbers in assets/data/harbour_art.ron `sky`): an unlit dome round
// the view, painted in the ink-and-cel look. The gradient runs from the fog's colour on the horizon (so the fogged sea
// meets it without a seam) to the zenith in a few soft steps; the sun is a disc with a stepped halo; the clouds are
// flat two-tone shapes (a lit side toward the sun, a shaded side away from it) with a darker outline, drifting on
// the view's clock. Colours arrive linear and already in the view's units after exposure, as the fog's are.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals},
}

struct Sky {
    // rgb overhead, w: the gradient's steps (0 = smooth)
    zenith: vec4<f32>,
    // rgb on the horizon (the fog's)
    horizon: vec4<f32>,
    // xyz toward the sun, w: cos of the disc's radius
    sun: vec4<f32>,
    // rgb the sun's colour and brightness, w: cos of the halo's radius
    sun_color: vec4<f32>,
    // rgb lit cloud, w: cover (0 to 1)
    cloud: vec4<f32>,
    // rgb shaded cloud, w: scale
    cloud_shade: vec4<f32>,
    // rgb outline, w: drift per second
    cloud_rim: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> sky: Sky;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash2(i);
    let b = hash2(i + vec2<f32>(1.0, 0.0));
    let c = hash2(i + vec2<f32>(0.0, 1.0));
    let d = hash2(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var q = p;
    for (var k = 0; k < 4; k++) {
        v += a * noise(q);
        q = q * 2.03 + vec2<f32>(17.1, 9.4);
        a *= 0.5;
    }
    return v;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let h = d.y;

    // the gradient: the horizon's colour up to the zenith, in soft steps
    var g = pow(saturate(h / 0.85), 0.6);
    let steps = sky.zenith.w;
    if steps >= 1.0 {
        let x = g * steps;
        let k = floor(x);
        g = (k + smoothstep(0.42, 0.58, x - k)) / steps;
    }
    var col = mix(sky.horizon.rgb, sky.zenith.rgb, g);

    // the sun: a disc, two stepped rings of halo
    let c = dot(d, sky.sun.xyz);
    let disc = smoothstep(sky.sun.w - 0.00002, sky.sun.w + 0.00002, c);
    let halo_cos = sky.sun_color.w;
    let inner = smoothstep(-0.0004, 0.0004, c - mix(halo_cos, sky.sun.w, 0.55));
    let outer = smoothstep(-0.0004, 0.0004, c - halo_cos);
    col = mix(col, mix(col, sky.sun_color.rgb * 0.25, 0.25), outer);
    col = mix(col, mix(col, sky.sun_color.rgb * 0.25, 0.5), inner);

    // the clouds: a layer overhead, seen in perspective; flat shapes, lit toward the sun
    let up = max(h, 0.0) + 0.1;
    let drift = vec2<f32>(1.0, 0.35) * globals.time * sky.cloud_rim.w;
    let uv = d.xz / up * 1.5 * sky.cloud_shade.w + drift;
    let dens = fbm(uv);
    let edge = 0.72 - 0.3 * sky.cloud.w;
    let fw = max(fwidth(dens), 1e-4);
    let mask = smoothstep(edge - fw, edge + fw, dens);
    // shaded where the cloud thickens toward the sun
    let toward = normalize(sky.sun.xz + vec2<f32>(1e-4, 0.0));
    let ahead = fbm(uv + toward * 0.09);
    let lit = 1.0 - smoothstep(0.0, 0.008, ahead - dens - 0.01);
    // a thin darker line round each cloud: the ink's look where the ink pass does not reach
    let rim = mask * (1.0 - smoothstep(edge + 1.5 * fw, edge + 3.0 * fw, dens));
    var cloud = mix(sky.cloud_shade.rgb, sky.cloud.rgb, lit);
    cloud = mix(cloud, sky.cloud_rim.rgb, rim * 0.85);
    // the layer thins into the haze toward the horizon, and is never in front of the sun's disc
    let show = mask * smoothstep(0.03, 0.16, h);
    col = mix(col, cloud, show);
    col = mix(col, sky.sun_color.rgb, disc * (1.0 - show));

    // below the horizon (seen only past the sea's edge): the horizon's colour
    col = select(col, sky.horizon.rgb, h < 0.0);
    return vec4<f32>(col, 1.0);
}
