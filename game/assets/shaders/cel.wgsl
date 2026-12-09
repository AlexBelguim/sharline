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

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> cel: Cel;

// What the material is told about its surface besides the colour (vetf_art/src/harbour/surface.rs, numbers in
// assets/data/surface_look.ron).
struct Surface {
    // the blend edge's noise: x: lobe size (m), y: break size (m), z: the breaks' share, w: gain; x = 0: no cut
    blend: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> surface: Surface;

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

// The weight under which a blend skirt's pixel is dropped (ArtMesh::poly_w): big lobes with smaller breaks, a
// function of the place in the world alone, kept off 0 and 1 so the border always stays and the outer edge goes.
fn blend_edge(world: vec3<f32>, blend: vec4<f32>) -> f32 {
    let a = value_noise(world / blend.x);
    let b = value_noise(world / blend.y + vec3<f32>(19.7, 7.3, 31.1));
    let n = mix(a, b, blend.z);
    return clamp((n - 0.5) * blend.w + 0.5, 0.03, 0.97);
}
// BLEND-EDGE-END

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
#ifdef VERTEX_COLORS
    // a blend skirt (a mesh with weights in its vertex colours' alpha): cut along the broken edge, as the prepass does
    if (surface.blend.x > 0.0 && in.color.a < blend_edge(in.world_position.xyz, surface.blend)) {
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

    out.color = vec4<f32>(lit.rgb * scale * tint * (hemi * contact), lit.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
