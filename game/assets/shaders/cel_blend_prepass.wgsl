// The prepass of a cel material's blend skirts (vetf_art/src/harbour/mod.rs `Cel::specialize` picks it for meshes
// with vertex colours; every other cel mesh keeps Bevy's own prepass). It is Bevy 0.19.1's pbr_prepass.wgsl (without
// its meshlet branches) with one addition: the skirt's cut along the broken blend edge (ArtMesh::poly_w), exactly as
// cel.wgsl makes it in the main pass, so the depth, the normals and the shadows the skirt writes are those of the
// pixels it draws. Without it the prepass would write the whole skirt's depth and the ground under the cut-away part
// would fail the depth test: holes.

#import bevy_pbr::{
    pbr_prepass_functions,
    pbr_bindings,
    pbr_bindings::material,
    pbr_types,
    pbr_functions,
    pbr_functions::SampleBias,
    prepass_io,
    mesh_bindings::mesh,
    mesh_view_bindings::view,
}

#ifdef BINDLESS
#import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d}
#endif  // BINDLESS


#ifdef BINDLESS
#import bevy_pbr::pbr_bindings::material_indices
#endif  // BINDLESS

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

// as in cel.wgsl: one bind group for every cel material where the card can, else a uniform per material
#ifdef BINDLESS
struct CelIndices {
    cel: u32,     // 100
    surface: u32, // 101
}
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var<storage> cel_indices: array<CelIndices>;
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

fn blend_cut(in: prepass_io::VertexOutput) {
#ifdef VERTEX_COLORS
#ifdef BINDLESS
    // this mesh's own block out of the slab every cel material shares
    let own = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    surface = surface_array[cel_indices[own].surface];
#endif
    if (blend_drops(in.color.a, in.world_position.xyz)) {
        discard;
    }
#endif
}

#ifdef PREPASS_FRAGMENT
@fragment
fn fragment(
    in: prepass_io::VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> prepass_io::FragmentOutput {

#ifdef BINDLESS
    let slot = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    let flags = pbr_bindings::material_array[material_indices[slot].material].flags;
    let uv_transform = pbr_bindings::material_array[material_indices[slot].material].uv_transform;
#else   // BINDLESS
    let flags = pbr_bindings::material.flags;
    let uv_transform = pbr_bindings::material.uv_transform;
#endif  // BINDLESS

    // If we're in the crossfade section of a visibility range, conditionally
    // discard the fragment according to the visibility pattern.
#ifdef VISIBILITY_RANGE_DITHER
    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);
#endif  // VISIBILITY_RANGE_DITHER

    blend_cut(in);
    pbr_prepass_functions::prepass_alpha_discard(in);

    var out: prepass_io::FragmentOutput;

#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.frag_depth = in.unclipped_depth;
#endif // UNCLIPPED_DEPTH_ORTHO_EMULATION

#ifdef NORMAL_PREPASS
    // NOTE: Unlit bit not set means == 0 is true, so the true case is if lit
    if (flags & pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        let double_sided = (flags & pbr_types::STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u;

        let world_normal = pbr_functions::prepare_world_normal(
            in.world_normal,
            double_sided,
            is_front,
        );

        var normal = world_normal;

#ifdef VERTEX_UVS
#ifdef VERTEX_TANGENTS
#ifdef STANDARD_MATERIAL_NORMAL_MAP

// TODO: Transforming UVs mean we need to apply derivative chain rule for meshlet mesh material pass
#ifdef STANDARD_MATERIAL_NORMAL_MAP_UV_B
        let uv = (uv_transform * vec3(in.uv_b, 1.0)).xy;
#else
        let uv = (uv_transform * vec3(in.uv, 1.0)).xy;
#endif

        // Fill in the sample bias so we can sample from textures.
        var bias: SampleBias;
        bias.mip_bias = view.mip_bias;

        let Nt =
            textureSampleBias(
#ifdef BINDLESS
                bindless_textures_2d[material_indices[slot].normal_map_texture],
                bindless_samplers_filtering[material_indices[slot].normal_map_sampler],
#else   // BINDLESS
                pbr_bindings::normal_map_texture,
                pbr_bindings::normal_map_sampler,
#endif  // BINDLESS
                uv,
                bias.mip_bias,
            ).rgb;
        let TBN = pbr_functions::calculate_tbn_mikktspace(normal, in.world_tangent);

        normal = pbr_functions::apply_normal_mapping(
            flags,
            TBN,
            double_sided,
            is_front,
            Nt,
        );

#endif  // STANDARD_MATERIAL_NORMAL_MAP
#endif  // VERTEX_TANGENTS
#endif  // VERTEX_UVS

        out.normal = vec4(normal * 0.5 + vec3(0.5), 1.0);
    } else {
        out.normal = vec4(in.world_normal * 0.5 + vec3(0.5), 1.0);
    }
#endif // NORMAL_PREPASS

#ifdef MOTION_VECTOR_PREPASS
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(in.world_position, in.previous_world_position);
#endif

    return out;
}
#else
@fragment
fn fragment(in: prepass_io::VertexOutput) {
    blend_cut(in);
    pbr_prepass_functions::prepass_alpha_discard(in);
}
#endif // PREPASS_FRAGMENT
