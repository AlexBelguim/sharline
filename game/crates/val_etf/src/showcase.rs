//! What players see for now (`game/assets/data/showcase.ron`, DIRECTION_LOG 84): the maps with a card and the frames
//! that can be picked. The rest stays in the game's data, out of the menus: a map left out counts as retired (`--host`
//! still loads it), a frame left out as hidden. Capture mode, the viewer and the tests read the data unfiltered.

use crate::hub::maps::MapRegistry;
use bevy::prelude::*;
use serde::Deserialize;
use vetf_sim::GameData;

const EMBEDDED: &str = include_str!("../../../assets/data/showcase.ron");

/// An empty list shows everything.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Showcase {
    #[serde(default)]
    pub maps: Vec<String>,
    /// The first is the default frame.
    #[serde(default)]
    pub frames: Vec<String>,
}

impl Showcase {
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("the built-in showcase.ron is valid")
    }

    /// `data/showcase.ron`, or the built-in copy when it is missing or broken.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("showcase.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str(&t)) {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    /// Hide every frame that is not listed and make the first listed one the default. A list that names no known
    /// frame changes nothing: there is always a frame to wear.
    pub fn apply_frames(&self, data: &mut GameData) {
        let Some(first) = self.frames.iter().find(|id| data.frames.get(id).is_some()) else {
            if !self.frames.is_empty() {
                error!("showcase.ron: none of its frames exist; showing them all");
            }
            return;
        };
        data.frames.default.clone_from(first);
        for f in &mut data.frames.frames {
            f.hidden = !self.frames.contains(&f.id);
        }
        // The picker lists them in this file's order, the default first; the hidden ones follow.
        let place = |id: &str| self.frames.iter().position(|f| f == id).unwrap_or(usize::MAX);
        data.frames.frames.sort_by_key(|f| place(&f.id));
    }

    /// Take the card from every map that is not listed. A list that names no known map changes nothing.
    pub fn apply_maps(&self, reg: &mut MapRegistry) {
        if self.maps.is_empty() {
            return;
        }
        if !self.maps.iter().any(|id| reg.map(id).is_some()) {
            error!("showcase.ron: none of its maps exist; showing them all");
            return;
        }
        reg.show_only(&self.maps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DIRECTION_LOG 84 and 92: the white frame, its two upgrades and Harbour Front (and the gun range), nothing else,
    /// and nothing lost. The white frame stays the default.
    #[test]
    fn only_the_white_frames_and_harbour_front_show() {
        let show = Showcase::embedded();
        let mut data = GameData::embedded();
        let frames = data.frames.frames.len();
        show.apply_frames(&mut data);
        assert_eq!(
            data.frames.offered_frames().map(|f| f.id.as_str()).collect::<Vec<_>>(),
            ["android", "rearview", "workframe"]
        );
        assert_eq!(data.frames.offered_or_default("workframe"), "workframe");
        assert_eq!(data.frames.offered_or_default("standard"), "android", "a saved pick of a hidden frame");
        assert_eq!(data.frames.offered_or_default(vetf_sim::frame::STANDARD), "android", "the bots' frame");
        assert_eq!(data.frames.frames.len(), frames, "the others stay in the data");
        data.frames.validate(&data.hitboxes).expect("still valid");

        let mut reg = MapRegistry::load();
        let all = reg.maps.len();
        let before = reg.retired.len();
        show.apply_maps(&mut reg);
        assert_eq!(reg.maps.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["harbour_front", "fjord_range"]);
        assert!(reg.has_card("harbour_front") && reg.available("harbour_front"));
        assert_eq!(reg.retired.len(), before + all - 2);
        assert!(!reg.has_card("harbour_yard") && reg.available("harbour_yard"), "--host harbour_yard still loads");
        assert!(reg.has_card(vetf_sim::maps::GUN_RANGE), "the menu's GUN RANGE row goes by this");
        assert!(reg.problems().is_empty(), "{:?}", reg.problems());
    }

    #[test]
    fn empty_or_unknown_lists_show_everything() {
        for show in [Showcase::default(), Showcase { maps: vec!["nope".into()], frames: vec!["nope".into()] }] {
            let mut data = GameData::embedded();
            show.apply_frames(&mut data);
            assert_eq!(data.frames, GameData::embedded().frames);
            let mut reg = MapRegistry::embedded();
            show.apply_maps(&mut reg);
            assert_eq!(reg, MapRegistry::embedded());
        }
    }
}
