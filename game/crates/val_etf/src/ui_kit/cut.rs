//! Cut corners, the Night hangar look (DIRECTION_LOG 28 and 29, `art/briefs/menu_redesign/` direction B): panels,
//! buttons and cards lose their top-right and bottom-left corners.
//!
//! bevy_ui draws only rectangles, so the shape is two 9-slice images made at start-up ([`mask`]): the filled shape
//! and its outline, white, tinted per element. An element marked [`Cut`] gets them as two children behind its own
//! (`ZIndex(-1)`, absolutely placed over the whole element), so its layout is untouched. An element with [`Looks`]
//! has them tinted by its look (the fill by the look's background, the outline by its border, `look::apply_looks`);
//! a plain panel keeps [`Cut`]'s own colours. An accent edge (the PLAY flyout's teal top, a killer card's red left)
//! is a thin bar child over the outline.

use super::look::{Active, Looks};
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, make_masks)
        .add_systems(PostUpdate, decorate.before(super::look::LookSystems).before(bevy::ui::UiSystems::Prepare));
}

/// How deep the corners are cut (px at 1080p).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CutSize {
    /// Buttons and chips.
    S,
    /// Cards.
    M,
    /// Panels.
    L,
}

const FILL: [Handle<Image>; 3] = [
    uuid_handle!("7b0c3e52-2f1a-4c1e-9a43-6a1d0f0e5a01"),
    uuid_handle!("7b0c3e52-2f1a-4c1e-9a43-6a1d0f0e5a02"),
    uuid_handle!("7b0c3e52-2f1a-4c1e-9a43-6a1d0f0e5a03"),
];
const LINE: [Handle<Image>; 3] = [
    uuid_handle!("7b0c3e52-2f1a-4c1e-9a43-6a1d0f0e5b01"),
    uuid_handle!("7b0c3e52-2f1a-4c1e-9a43-6a1d0f0e5b02"),
    uuid_handle!("7b0c3e52-2f1a-4c1e-9a43-6a1d0f0e5b03"),
];

/// The outline's width (px).
const LINE_W: f32 = 1.3;

impl CutSize {
    pub const ALL: [CutSize; 3] = [CutSize::S, CutSize::M, CutSize::L];

    /// The corner's depth along each edge (px).
    pub const fn corner(self) -> u32 {
        match self {
            CutSize::S => 10,
            CutSize::M => 16,
            CutSize::L => 22,
        }
    }

    fn i(self) -> usize {
        self as usize
    }

    /// The masks' size: the two corners and a few px of straight edge between them.
    pub const fn image_px(self) -> u32 {
        self.corner() * 2 + 8
    }

    fn slicer(self) -> NodeImageMode {
        NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(self.corner() as f32 + 1.0),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: 1.0,
        })
    }
}

/// An edge of a cut panel drawn in an accent colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CutAccent {
    Top(Color, f32),
    Left(Color, f32),
}

/// The element is drawn with cut corners: `fill` and `line` while it has no [`Looks`].
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub size: CutSize,
    pub fill: Color,
    pub line: Color,
    pub accent: Option<CutAccent>,
}

impl Cut {
    /// For an element with [`Looks`]: its look tints the shape.
    pub const fn looks(size: CutSize) -> Self {
        Self { size, fill: Color::NONE, line: Color::NONE, accent: None }
    }

    pub const fn colors(size: CutSize, fill: Color, line: Color) -> Self {
        Self { size, fill, line, accent: None }
    }

    pub const fn with_accent(mut self, accent: CutAccent) -> Self {
        self.accent = Some(accent);
        self
    }
}

/// The filled shape behind an element (tinted by its look's background).
#[derive(Component, Debug, Clone, Copy)]
pub struct CutFill;

/// The outline over the fill (tinted by its look's border).
#[derive(Component, Debug, Clone, Copy)]
pub struct CutLine;

/// Is pixel centre `(x, y)` inside the cut shape of a `w` x `h` image with corners `c` (y down; top-right and
/// bottom-left cut)? Returns the distance inside the nearest edge (negative outside).
pub fn inside(x: f32, y: f32, w: f32, h: f32, c: f32) -> f32 {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let edges = [
        x,
        w - x,
        y,
        h - y,
        // The top-right cut: the line x + (c - y) = w, i.e. x - y <= w - c.
        ((w - c) - (x - y)) * s,
        // The bottom-left cut: y - x <= h - c.
        ((h - c) - (y - x)) * s,
    ];
    edges.into_iter().fold(f32::MAX, f32::min)
}

/// A mask: white, the cut shape's coverage (4x4 samples a pixel) as alpha. `line`: only a band this wide along the
/// edges.
pub fn mask(size: u32, corner: u32, line: Option<f32>) -> Image {
    let (w, h, c) = (size as f32, size as f32, corner as f32);
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let mut cover = 0.0f32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let (x, y) = (px as f32 + (sx as f32 + 0.5) / 4.0, py as f32 + (sy as f32 + 0.5) / 4.0);
                    let d = inside(x, y, w, h, c);
                    let hit = match line {
                        Some(lw) => d >= 0.0 && d < lw,
                        None => d >= 0.0,
                    };
                    if hit {
                        cover += 1.0 / 16.0;
                    }
                }
            }
            data.extend_from_slice(&[255, 255, 255, (cover * 255.0).round() as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

fn make_masks(mut images: ResMut<Assets<Image>>) {
    for s in CutSize::ALL {
        let _ = images.insert(&FILL[s.i()], mask(s.image_px(), s.corner(), None));
        let _ = images.insert(&LINE[s.i()], mask(s.image_px(), s.corner(), Some(LINE_W)));
    }
}

fn layer() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        top: Val::Px(0.0),
        bottom: Val::Px(0.0),
        ..default()
    }
}

/// Give every [`Cut`] element its fill and outline (again, if a rebuild of its children took them away).
#[allow(clippy::type_complexity)]
fn decorate(
    mut commands: Commands,
    cuts: Query<(Entity, &Cut, Option<&Looks>, Option<&Active>, Option<&Children>)>,
    parts: Query<(), Or<(With<CutFill>, With<CutLine>)>>,
) {
    for (e, cut, looks, active, kids) in &cuts {
        if kids.is_some_and(|k| k.iter().any(|c| parts.contains(c))) {
            continue;
        }
        let (fill, line) = match looks {
            Some(l) => {
                let look = if active.is_some_and(|a| a.0) { l.on } else { l.idle };
                (look.bg, look.border)
            }
            None => (cut.fill, cut.line),
        };
        let s = cut.size;
        let mut ids = vec![
            commands
                .spawn((
                    CutFill,
                    layer(),
                    ImageNode::new(FILL[s.i()].clone()).with_color(fill).with_mode(s.slicer()),
                    ZIndex(-1),
                    Pickable::IGNORE,
                ))
                .id(),
            commands
                .spawn((
                    CutLine,
                    layer(),
                    ImageNode::new(LINE[s.i()].clone()).with_color(line).with_mode(s.slicer()),
                    ZIndex(-1),
                    Pickable::IGNORE,
                ))
                .id(),
        ];
        let c = s.corner() as f32;
        match cut.accent {
            Some(CutAccent::Top(color, width)) => ids.push(
                commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            right: Val::Px(c),
                            top: Val::Px(0.0),
                            height: Val::Px(width),
                            ..default()
                        },
                        BackgroundColor(color),
                        ZIndex(-1),
                        Pickable::IGNORE,
                    ))
                    .id(),
            ),
            Some(CutAccent::Left(color, width)) => ids.push(
                commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(c),
                            width: Val::Px(width),
                            ..default()
                        },
                        BackgroundColor(color),
                        ZIndex(-1),
                        Pickable::IGNORE,
                    ))
                    .id(),
            ),
            None => {}
        }
        commands.entity(e).add_children(&ids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corners are cut: the top-right and bottom-left corner pixels are empty, the other two full, the middle
    /// full; the outline is a thin band (empty in the middle).
    #[test]
    fn the_masks_cut_two_corners() {
        let s = CutSize::M;
        let n = s.image_px();
        let fill = mask(n, s.corner(), None);
        let line = mask(n, s.corner(), Some(LINE_W));
        let a = |img: &Image, x: u32, y: u32| img.data.as_ref().unwrap()[((y * n + x) * 4 + 3) as usize];
        assert_eq!(a(&fill, n - 1, 0), 0, "top right cut");
        assert_eq!(a(&fill, 0, n - 1), 0, "bottom left cut");
        assert_eq!(a(&fill, 0, 0), 255, "top left kept");
        assert_eq!(a(&fill, n - 1, n - 1), 255);
        assert_eq!(a(&fill, n / 2, n / 2), 255);
        assert_eq!(a(&line, n / 2, n / 2), 0, "an outline is hollow");
        assert!(a(&line, n / 2, 0) > 200, "its top edge");
        // On the diagonal of the top-right cut the outline runs too.
        let c = s.corner();
        assert!(a(&line, n - c / 2 - 1, c / 2) > 60, "{}", a(&line, n - c / 2 - 1, c / 2));
    }

    #[test]
    fn inside_measures_from_the_nearest_edge() {
        assert!(inside(50.0, 50.0, 100.0, 100.0, 20.0) > 40.0);
        assert!(inside(99.0, 1.0, 100.0, 100.0, 20.0) < 0.0, "in the top-right cut");
        assert!(inside(1.0, 99.0, 100.0, 100.0, 20.0) < 0.0, "in the bottom-left cut");
        assert!(inside(1.0, 1.0, 100.0, 100.0, 20.0) > 0.0);
    }

    /// A cut element gets its fill and outline once, behind its content, in its colours (its look's, with Looks).
    #[test]
    fn cut_elements_get_their_shape_once() {
        let mut app = App::new();
        app.add_systems(Update, decorate);
        let blue = Color::srgb(0.0, 0.0, 1.0);
        let e = app.world_mut().spawn(Cut::colors(CutSize::L, blue, Color::WHITE)).id();
        app.update();
        app.update();
        let kids: Vec<Entity> = app.world().get::<Children>(e).unwrap().iter().collect();
        assert_eq!(kids.len(), 2, "fill and outline, once");
        let fill = kids.iter().find(|k| app.world().get::<CutFill>(**k).is_some()).unwrap();
        assert_eq!(app.world().get::<ImageNode>(*fill).unwrap().color, blue);
        assert_eq!(app.world().get::<ZIndex>(*fill), Some(&ZIndex(-1)));
        // Children rebuilt without them: put back.
        app.world_mut().entity_mut(e).despawn_related::<Children>();
        app.update();
        assert_eq!(app.world().get::<Children>(e).unwrap().len(), 2);
    }
}
