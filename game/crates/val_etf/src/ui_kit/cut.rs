//! The Night hangar's cut corners (DIRECTION_LOG 28-29) are gone: ink and cel has rounded 6 px corners everywhere
//! (DIRECTION_LOG 54, CANON 63). [`Cut`] stays so the screens that still add it keep compiling; an element with a
//! [`Cut`] is drawn as an ink box (`ink.rs` adopts it: a panel's surface, or its look's colours). Remove this file once
//! no screen uses it (IMPLEMENTATION_PLAN 2).

use bevy::prelude::*;

/// How large an element was (it no longer changes the shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CutSize {
    /// Buttons and chips.
    S,
    /// Cards.
    M,
    /// Panels.
    L,
}

impl CutSize {
    pub const ALL: [CutSize; 3] = [CutSize::S, CutSize::M, CutSize::L];
}

/// An edge in an accent colour (kept for the API; ink boxes take accents from the theme's panels).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CutAccent {
    Top(Color, f32),
    Left(Color, f32),
}

/// The element was drawn with cut corners; it is an ink box now.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub size: CutSize,
    pub fill: Color,
    pub line: Color,
    pub accent: Option<CutAccent>,
}

impl Cut {
    /// For an element with [`Looks`](super::Looks): its look paints the box.
    pub const fn looks(size: CutSize) -> Self {
        Self { size, fill: Color::NONE, line: Color::NONE, accent: None }
    }

    /// A panel: it takes its surface's fill and line.
    pub const fn colors(size: CutSize, fill: Color, line: Color) -> Self {
        Self { size, fill, line, accent: None }
    }

    pub const fn with_accent(mut self, accent: CutAccent) -> Self {
        self.accent = Some(accent);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    /// A cut element becomes an ink box once: no shape children, rounded corners, an ink line.
    #[test]
    fn cut_elements_become_ink_boxes() {
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin);
        app.init_resource::<UiScale>();
        crate::ui_kit::ink_test_plugin(&mut app);
        let e = app.world_mut().spawn((Node::default(), Cut::colors(CutSize::L, Color::BLACK, Color::WHITE))).id();
        app.update();
        app.update();
        let w = app.world();
        assert!(w.get::<InkBox>(e).is_some(), "adopted");
        assert!(w.get::<Children>(e).is_none_or(|c| c.is_empty()), "no shape children");
        let node = w.get::<Node>(e).unwrap();
        assert_eq!(node.border_radius, BorderRadius::all(px(theme().geometry.radius)));
        assert_eq!(w.get::<BackgroundColor>(e).unwrap().0, PAPER, "a panel on paper");
        assert_eq!(w.get::<BorderColor>(e).unwrap().top, INK_COLOR);
    }
}
