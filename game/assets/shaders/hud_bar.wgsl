// A health bar on the HUD (src/hud_pieces/style.rs `BarMaterial`): the wordmark's slash for its sides, the fill, and
// recent damage behind it. A full bar in one colour is also the HUD's key chip.

#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Bar {
    // linear rgba
    fill: vec4<f32>,
    trail: vec4<f32>,
    back: vec4<f32>,
    // x: how full (0..1), y: how full with the recent damage, z: the slash's lean as a share of the height
    shape: vec4<f32>,
}

@group(1) @binding(0) var<uniform> m: Bar;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let lean = m.shape.z * in.size.y;
    let run = max(in.size.x - lean, 1.0);
    // px from the slanted left side
    let x = in.uv.x * in.size.x - lean * (1.0 - in.uv.y);
    let inside = clamp(min(x, run - x) + 0.5, 0.0, 1.0);
    // an empty bar shows no sliver, a full one no gap
    let full = clamp(m.shape.x * run - x + 0.5, 0.0, 1.0) * step(0.001, m.shape.x);
    let trail = clamp(m.shape.y * run - x + 0.5, 0.0, 1.0) * step(0.001, m.shape.y);
    var c = mix(m.back, m.trail, trail);
    c = mix(c, m.fill, full);
    return vec4(c.rgb, c.a * inside);
}
