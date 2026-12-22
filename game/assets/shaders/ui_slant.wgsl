// A flat button with the wordmark's slash for its sides (src/menu/front.rs `SlantMaterial`).

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Slant {
    // linear rgba
    color: vec4<f32>,
    // x: how far the slash leans over the button's height, as a share of that height
    shape: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: Slant;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * in.size;
    let lean = m.shape.x * in.size.y;
    let from_left = p.x - lean * (1.0 - in.uv.y);
    let from_right = in.size.x - lean * in.uv.y - p.x;
    let a = clamp(min(from_left, from_right) + 0.5, 0.0, 1.0);
    return vec4(m.color.rgb, m.color.a * a);
}
