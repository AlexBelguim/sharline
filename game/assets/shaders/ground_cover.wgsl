// The 3D ground cover near the camera (val_etf/src/ground_cover.rs, numbers in assets/data/surface_look.ron `cover`;
// DIRECTION_LOG 73): grass blades, dry tufts, small stones, a few flowers. This is its vertex stage only. Its fragment
// stage is the cel material's (cel.wgsl), so cover is lit, banded and tinted exactly as the ground it stands on; it
// is out of the depth prepass and the shadow maps (no shadow cast, no ink outline, no decal lands on it).
//
// A cover mesh's vertex: POSITION = the item's root on the ground (the cell's frame), COLOR xyz = this corner's
// offset from the root (m), w = how much it sways (0 at the ground, 1 at a blade's tip), UV_0 = the corner's colour's
// red and green, UV_1 = (its blue, the item's own number 0..1). NORMAL is the ground's under the item's root, on
// every corner: the whole item lights like the ground it stands on. (The pipeline never reads the normal prepass:
// cover is not in it, ground_cover.rs `own_normals`.)
//
// With distance each item shrinks into its root at a distance of its own (by its number) between fade.x and fade.y,
// so the cover thins out and is gone at fade.y. The wind runs on the view's clock: nothing is updated on the CPU.

#import bevy_pbr::{
    mesh_functions,
    mesh_view_bindings::{view, globals},
    forward_io::{Vertex, VertexOutput},
    view_transformations::position_world_to_clip,
}

struct Cover {
    // xy: the way the wind blows (world x, z; unit), z: a tip's sway (m), w: its speed (rad/s)
    wind: vec4<f32>,
    // x, y: items go between these distances (m), z: over how many metres one shrinks, w: a gust's wave length (m)
    fade: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(102) var<uniform> cover: Cover;

// COVER-FADE-BEGIN (ground_cover.rs `shown` is this in Rust)
// How much of an item with the number `r` shows `dist` metres from the eye: 1 near, 0 from its own distance on.
fn shown(dist: f32, r: f32, fade: vec4<f32>) -> f32 {
    let gone = mix(fade.x, fade.y, r);
    return 1.0 - smoothstep(gone - max(fade.z, 0.01), gone, dist);
}
// COVER-FADE-END

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let root = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(v.position, 1.0)).xyz;
    var offset = vec4<f32>(0.0);
#ifdef VERTEX_COLORS
    offset = v.color;
#endif
    var rg = vec2<f32>(1.0);
#ifdef VERTEX_UVS_A
    rg = v.uv;
#endif
    var b_r = vec2<f32>(1.0, 0.0);
#ifdef VERTEX_UVS_B
    b_r = v.uv_b;
#endif
    let s = shown(distance(view.world_position.xyz, root), b_r.y, cover.fade);
    // the wind: a wave that travels along it, and a slower one across, so a field does not sway as one
    let along = dot(root.xz, cover.wind.xy);
    let across = dot(root.xz, vec2<f32>(-cover.wind.y, cover.wind.x));
    let k = 6.2831853 / max(cover.fade.w, 0.1);
    let t = globals.time * cover.wind.w;
    let wave = sin(along * k - t) + 0.5 * sin(across * k * 0.37 + t * 0.6 + b_r.y * 6.2831853);
    let push = cover.wind.xy * cover.wind.z * (0.6 + wave * 0.6) * offset.w * offset.w * s;
    // the tip moves with the wind and drops a little (the blade keeps its length)
    let world = root + offset.xyz * s + vec3<f32>(push.x, -0.3 * length(push), push.y);

    out.world_position = vec4<f32>(world, 1.0);
    out.position = position_world_to_clip(world);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, v.instance_index);
#ifdef VERTEX_UVS_A
    out.uv = vec2<f32>(0.0);
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = vec2<f32>(0.0);
#endif
#ifdef VERTEX_TANGENTS
    out.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
#endif
#ifdef VERTEX_COLORS
    // the corner's colour: StandardMaterial multiplies the base colour by it
    out.color = vec4<f32>(rg, b_r.x, 1.0);
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = v.instance_index;
#endif
#ifdef VISIBILITY_RANGE_DITHER
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        v.instance_index, world_from_local[3]);
#endif
    return out;
}
