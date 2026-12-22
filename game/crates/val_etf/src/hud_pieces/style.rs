//! The HUD's look (the mock `art/mocks/ui_premium_hud/`): plain text with a soft shadow straight on the game, the
//! wordmark's slash for the sides of its bars, paper white for what matters, a cooler tone for the rest, and orange as
//! the one accent. No panels.

use crate::ui_kit::{Face, UiFonts};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use serde::Deserialize;
use vetf_sim::minimap::Hex;

pub(crate) const PAPER: Color = Color::srgb(0.957, 0.941, 0.902);
pub(crate) const MID: Color = Color::srgb(0.827, 0.851, 0.890);
pub(crate) const SIGNAL: Color = Color::srgb(1.0, 0.416, 0.169);
pub(crate) const INK: Color = Color::srgb(0.047, 0.078, 0.141);
/// The slash's lean, as a share of the height it runs over.
pub(crate) const LEAN: f32 = 0.26;

/// The shadow that keeps text readable on a bright sky.
pub(crate) fn shadow() -> TextShadow {
    TextShadow { offset: Vec2::new(0.0, 1.5), color: INK.with_alpha(0.72) }
}

/// Big words and numbers: Barlow Condensed.
pub(crate) fn title(fonts: &UiFonts, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (fonts.text(s, Face::Display, 700, size, color, 0.0), shadow(), TextLayout::no_wrap())
}

/// Everything else: Barlow.
pub(crate) fn body(fonts: &UiFonts, s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (fonts.text(s, Face::Body, 600, size, color, 0.0), shadow(), TextLayout::no_wrap())
}

/// "MORE THAN HALF" as the HUD writes it: "More than half".
pub(crate) fn sentence(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect())
}

fn lin(c: Color) -> Vec4 {
    let c = c.to_linear();
    Vec4::new(c.red, c.green, c.blue, c.alpha)
}

/// `hud_bar.wgsl`'s uniform.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub(crate) struct BarUniform {
    fill: Vec4,
    trail: Vec4,
    back: Vec4,
    shape: Vec4,
}

impl BarUniform {
    pub fn new(fill: Color, trail: Color, back: Color, share: f32, trail_share: f32) -> Self {
        BarUniform {
            fill: lin(fill),
            trail: lin(trail),
            back: lin(back),
            shape: Vec4::new(share.clamp(0.0, 1.0), trail_share.clamp(0.0, 1.0), LEAN, 0.0),
        }
    }

    /// One flat colour, slash sides (a key's chip).
    pub fn flat(c: Color) -> Self {
        BarUniform::new(c, c, c, 1.0, 1.0)
    }
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(crate) struct BarMaterial {
    #[uniform(0)]
    pub u: BarUniform,
}

impl UiMaterial for BarMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/hud_bar.wgsl".into()
    }
}

/// A shield liquid's colours: `hud.ron` `body.fluids`, one a grade.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fluid {
    pub top: Hex,
    pub low: Hex,
    pub glow: Hex,
}

fn hex(h: &Hex) -> Vec4 {
    lin(Color::srgba_u8(h.0[0], h.0[1], h.0[2], h.0[3]))
}

/// `hud_tube.wgsl`'s uniform.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub(crate) struct TubeUniform {
    top: Vec4,
    low: Vec4,
    glow: Vec4,
    level: Vec4,
    size: Vec4,
}

/// Room around the tube for its glow and the caps' overhang (px).
pub(crate) const TUBE_PAD: f32 = 26.0;

impl TubeUniform {
    /// The tube `size` px big: `share` full, `to` full once a vial is in, of a tank of `grade`.
    pub fn new(fluid: &Fluid, size: Vec2, share: f32, to: f32, grade: u8) -> Self {
        let share = share.clamp(0.0, 1.0);
        TubeUniform {
            top: hex(&fluid.top),
            low: hex(&fluid.low),
            glow: hex(&fluid.glow),
            level: Vec4::new(share, to.clamp(share, 1.0), grade as f32, if share > 0.0 { 1.0 } else { 0.0 }),
            size: size.extend(TUBE_PAD).extend(LEAN * size.y),
        }
    }
}

/// The node a tube of `size` needs, pad and lean included.
pub(crate) fn tube_node(size: Vec2) -> Vec2 {
    size + Vec2::new(LEAN * size.y + 2.0 * TUBE_PAD, 2.0 * TUBE_PAD)
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(crate) struct TubeMaterial {
    #[uniform(0)]
    pub u: TubeUniform,
}

impl UiMaterial for TubeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/hud_tube.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((UiMaterialPlugin::<BarMaterial>::default(), UiMaterialPlugin::<TubeMaterial>::default()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_turn_into_sentences() {
        assert_eq!(sentence("MORE THAN HALF"), "More than half");
        assert_eq!(sentence(""), "");
    }

    /// The pour never reads lower than what is in the tank, and an empty tank is unlit.
    #[test]
    fn the_tube_takes_shares() {
        let f = &super::super::hud_data().body.fluids[1];
        let u = TubeUniform::new(f, Vec2::new(460.0, 40.0), 0.5, 0.2, 3);
        assert_eq!(u.level, Vec4::new(0.5, 0.5, 3.0, 1.0));
        let u = TubeUniform::new(f, Vec2::new(460.0, 40.0), 0.0, 0.4, 1);
        assert_eq!(u.level, Vec4::new(0.0, 0.4, 1.0, 0.0));
    }

    /// Both shaders compile (naga, as Bevy builds them), and read the uniforms the materials send.
    #[test]
    fn the_shaders_compile() {
        use naga_oil::compose::{ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderLanguage};
        let vertex = "#define_import_path bevy_ui::ui_vertex_output
            struct UiVertexOutput {
                @location(0) uv: vec2<f32>,
                @location(1) border_widths: vec4<f32>,
                @location(2) border_radius: vec4<f32>,
                @location(3) @interpolate(flat) size: vec2<f32>,
                @builtin(position) position: vec4<f32>,
            };";
        let globals = "#define_import_path bevy_render::globals
            struct Globals { time: f32, delta_time: f32, frame_count: u32, };";
        for file in ["hud_bar.wgsl", "hud_tube.wgsl"] {
            let path = crate::config::assets_root().join("shaders").join(file);
            let source = std::fs::read_to_string(path).unwrap();
            let mut composer = Composer::default();
            for (name, source) in [("ui_vertex_output.wgsl", vertex), ("globals.wgsl", globals)] {
                composer
                    .add_composable_module(ComposableModuleDescriptor {
                        source,
                        file_path: name,
                        language: ShaderLanguage::Wgsl,
                        ..Default::default()
                    })
                    .unwrap();
            }
            let made = composer.make_naga_module(NagaModuleDescriptor {
                source: &source,
                file_path: file,
                ..Default::default()
            });
            let module = made.unwrap_or_else(|e| panic!("{file}: {}", e.emit_to_string(&composer)));
            let mut v =
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all());
            v.validate(&module).unwrap_or_else(|e| panic!("{file}: {e:?}"));
        }
        assert_eq!(std::mem::size_of::<BarUniform>(), 4 * 16);
        assert_eq!(std::mem::size_of::<TubeUniform>(), 5 * 16);
    }
}
