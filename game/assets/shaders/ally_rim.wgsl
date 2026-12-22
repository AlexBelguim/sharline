// Player bodies (val_etf/src/render/friend_foe.rs): a StandardMaterial extension with two jobs.
//
// - The ally rim: a soft fresnel rim in the ally colour on a teammate's body (art/DIRECTION_LOG.md item 17). Everyone
//   else's body has strength 0: no glow, no colour tell. The rim is emissive light on the body's own surface, so it
//   is depth tested like the body: a wall in front of a teammate hides it (no silhouette through walls).
// - The cel bands (DIRECTION_LOG 52, `render/frame_look.rs`): the frames' flat palette lit like the ink-and-cel maps,
//   the light snapped to bands as in cel.wgsl (its maths, minus the darkening toward the ground: a body's feet are
//   always near it). The glow (the visor, the screens, the ally rim) is added after the bands, so it stays smooth.
//   Strength 0 (the ORIGINAL texture style) draws exactly as a plain StandardMaterial.
//
// Only the main pass is replaced; the prepass (the depth the ink outlines read) is StandardMaterial's.

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings as view_bindings,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
}

struct Rim {
    // rgb: the ally colour (linear), a: strength at the edge (0 = no glow)
    color: vec4<f32>,
    // x: fresnel exponent, y: wash over the whole body (share of the edge's glow), zw: unused
    shape: vec4<f32>,
}

// cel.wgsl's `Cel` (harbour/mod.rs `CelUniform`)
struct Cel {
    // x: stops per band, y: edge softness (share of a band), z: strength (0 = plain), w: shadow lift
    bands: vec4<f32>,
    // rgb: the light's tint in full sun, w: full sun's light (lit colour over albedo)
    warm: vec4<f32>,
    // rgb: the tint in shadow, w: stops below full sun where it is all shadow tint
    cool: vec4<f32>,
    // x: contact darkening (unused here), y: its height, z: the ground's height, w: the hemisphere's strength
    ground: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> rim: Rim;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> cel: Cel;

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

    if rim.color.a > 0.0 {
        // 1 where the surface turns away from the eye (the silhouette's edge), 0 facing it.
        let facing = saturate(dot(pbr_input.N, pbr_input.V));
        let edge = pow(1.0 - facing, rim.shape.x);
        let glow = rim.color.rgb * rim.color.a * (edge + rim.shape.y);
        pbr_input.material.emissive = vec4<f32>(pbr_input.material.emissive.rgb + glow, pbr_input.material.emissive.a);
    }

    var out: FragmentOutput;
    if cel.bands.z > 0.0 {
        // the light alone (no glow), as apply_pbr_lighting adds the glow back below
        let emissive = pbr_input.material.emissive;
        pbr_input.material.emissive = vec4<f32>(0.0, 0.0, 0.0, emissive.a);
        let lit = apply_pbr_lighting(pbr_input);
        pbr_input.material.emissive = emissive;
        let glow = emissive.rgb * pbr_input.material.base_color.a * mix(1.0, view_bindings::view.exposure, emissive.a);

        let albedo = max(luminance(pbr_input.material.base_color.rgb), 1e-4);
        let light = max(luminance(lit.rgb) / albedo, 1e-6);
        // which band the light falls in, with a soft step at each band's middle
        let s = log2(light) / cel.bands.x;
        let i = floor(s);
        let f = s - i;
        let w = max(cel.bands.y, 1e-3);
        var q = i + smoothstep(0.5 - w, 0.5 + w, f);
        q = q + cel.bands.w * saturate(-q) * 0.25;
        let banded = exp2(q * cel.bands.x);
        let scale = mix(1.0, banded / light, cel.bands.z);
        // warm in the sun, cool in the shade; faces up a little lighter, faces down a little darker
        let under = saturate(-log2(max(banded, 1e-6) / cel.warm.w) / cel.cool.w);
        let tint = mix(cel.warm.rgb, cel.cool.rgb, under);
        let hemi = 1.0 + cel.ground.w * 0.5 * normalize(pbr_input.N).y;
        out.color = vec4<f32>(lit.rgb * scale * tint * hemi + glow, lit.a);
    } else {
        out.color = apply_pbr_lighting(pbr_input);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    // A body marks its pixels for the sketch picture (sketch.wgsl), which keeps players clear; nothing else reads it.
    // Our own arms (shape.w) are part of the picture.
    if rim.shape.w < 0.5 {
        out.color.a = 0.25;
    }
    return out;
}
