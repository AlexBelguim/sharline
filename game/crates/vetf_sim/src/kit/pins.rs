//! Comment pins (DIRECTION_LOG 64): the user's way to say "this spot is wrong". In the builder the user drops a pin
//! on a spot with a short note; it is stored per map in data (`assets/data/maps/<map>/comments.ron`): where, the
//! note, when, open or done, and the agent's reply. The capture server takes a picture at each pin, and a map's
//! agent lists the open ones (`map_pins`), makes the change, and closes them with a reply.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PinStatus {
    #[default]
    Open,
    Done,
}

/// One pin. Design frame, metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub id: String,
    /// The spot.
    pub position: [f64; 3],
    /// Where the user's eye was when the pin was dropped (none: `kit.ron` `pins` picks a view).
    #[serde(default)]
    pub eye: Option<[f64; 3]>,
    pub note: String,
    /// Seconds since 1970 (UTC).
    pub time: u64,
    #[serde(default)]
    pub status: PinStatus,
    /// The agent's answer.
    #[serde(default)]
    pub reply: Option<String>,
}

/// A map's pins (`comments.ron`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pins {
    pub map_id: String,
    #[serde(default)]
    pub pins: Vec<Pin>,
}

/// The pins' numbers (`kit.ron` `pins`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinRules {
    /// The longest note (characters).
    pub note_max: usize,
    /// A pin with no eye is looked at from this far back (to the south) and this high over it (m).
    pub eye_back_m: f64,
    pub eye_up_m: f64,
    /// A pin picture's horizontal field of view (degrees).
    pub fov_deg: f32,
    /// The marker's height and width in the world (m).
    pub marker_m: (f32, f32),
}

/// `assets/data/maps/<map>/comments.ron`.
pub fn path(assets_root: &Path, map: &str) -> PathBuf {
    assets_root.join("data").join("maps").join(map.trim().to_ascii_lowercase()).join("comments.ron")
}

impl Pins {
    /// The map's pins (none yet: an empty list). A file that does not parse is an error, never an empty list (a
    /// save would lose the pins).
    pub fn load(assets_root: &Path, map: &str) -> Result<Self, String> {
        let file = path(assets_root, map);
        match std::fs::read_to_string(&file) {
            Ok(text) => ron::from_str(&text).map_err(|e| format!("{}: {e}", file.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(Pins { map_id: map.trim().to_ascii_lowercase(), pins: Vec::new() })
            }
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }

    pub fn to_ron(&self) -> String {
        let head = "// Comment pins (DIRECTION_LOG 64): dropped in the builder (F8, then F9 on a spot), answered and closed by\n\
                    // the map's agent (`map_pins`). Design frame, metres; time: seconds since 1970 (UTC).\n";
        let body = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::new().depth_limit(3)).unwrap_or_default();
        format!("{head}{body}\n")
    }

    /// Write the file (through a temporary file, so a reader never sees half of it).
    pub fn save(&self, assets_root: &Path) -> Result<(), String> {
        let file = path(assets_root, &self.map_id);
        let dir = file.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let tmp = file.with_extension("ron.tmp");
        std::fs::write(&tmp, self.to_ron()).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &file).map_err(|e| format!("{}: {e}", file.display()))
    }

    /// Drop a pin; its id comes back (`pin_1`, `pin_2`, ...: never one that was used, so a picture's name stays
    /// the pin's).
    pub fn add(
        &mut self,
        position: [f64; 3],
        eye: Option<[f64; 3]>,
        note: &str,
        time: u64,
        rules: &PinRules,
    ) -> String {
        let n = self.pins.iter().filter_map(|p| p.id.strip_prefix("pin_")?.parse::<u32>().ok()).max().unwrap_or(0) + 1;
        let id = format!("pin_{n}");
        let note: String = note.trim().chars().take(rules.note_max).collect();
        self.pins.push(Pin { id: id.clone(), position, eye, note, time, status: PinStatus::Open, reply: None });
        id
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let n = self.pins.len();
        self.pins.retain(|p| p.id != id);
        self.pins.len() != n
    }

    /// Close a pin with the agent's reply (or open it again: `status` Open keeps the reply).
    pub fn set_status(&mut self, id: &str, status: PinStatus, reply: Option<&str>) -> bool {
        let Some(p) = self.pins.iter_mut().find(|p| p.id == id) else { return false };
        p.status = status;
        if let Some(r) = reply {
            p.reply = Some(r.trim().to_string());
        }
        true
    }

    pub fn open(&self) -> impl Iterator<Item = &Pin> {
        self.pins.iter().filter(|p| p.status == PinStatus::Open)
    }
}

impl Pin {
    /// Where a picture of the pin is taken from: the user's eye, or a view from the south.
    pub fn view_eye(&self, rules: &PinRules) -> [f64; 3] {
        self.eye.filter(|e| e != &self.position).unwrap_or([
            self.position[0],
            self.position[1] - rules.eye_back_m,
            self.position[2] + rules.eye_up_m,
        ])
    }

    /// The pin's picture's name in a capture job (`pin_3.png`).
    pub fn shot_name(&self) -> String {
        self.id.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> PinRules {
        PinRules { note_max: 20, eye_back_m: 6.0, eye_up_m: 2.5, fov_deg: 75.0, marker_m: (2.0, 0.3) }
    }

    #[test]
    fn pins_round_trip_keep_their_ids_and_close_with_a_reply() {
        let root = std::env::temp_dir().join(format!("vetf_pins_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut pins = Pins::load(&root, "Rimewell").unwrap();
        assert_eq!((pins.map_id.as_str(), pins.pins.len()), ("rimewell", 0), "no file: no pins");
        let a = pins.add([10.0, 20.0, 1.0], Some([4.0, 14.0, 3.0]), "  this barrier floats  ", 1_800_000_000, &rules());
        let b = pins.add([30.0, 40.0, 0.0], None, "a note that is far too long for the limit", 1_800_000_100, &rules());
        assert_eq!((a.as_str(), b.as_str()), ("pin_1", "pin_2"));
        assert_eq!(pins.pins[0].note, "this barrier floats");
        assert_eq!(pins.pins[1].note.chars().count(), 20, "cut to the limit");
        pins.save(&root).unwrap();
        assert!(path(&root, "rimewell").ends_with("data/maps/rimewell/comments.ron"));
        let mut back = Pins::load(&root, "rimewell").unwrap();
        assert_eq!(back, pins);

        // the agent answers and closes one; the other stays open
        assert!(back.set_status("pin_1", PinStatus::Done, Some("sunk it 0.2 m")));
        assert!(!back.set_status("pin_9", PinStatus::Done, None));
        assert_eq!(back.open().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["pin_2"]);
        back.save(&root).unwrap();
        let again = Pins::load(&root, "rimewell").unwrap();
        assert_eq!((again.pins[0].status, again.pins[0].reply.as_deref()), (PinStatus::Done, Some("sunk it 0.2 m")));

        // a deleted pin's id is not given out again while a later one lives
        let mut p = again.clone();
        assert!(p.remove("pin_1") && !p.remove("pin_1"));
        assert_eq!(p.add([0.0; 3], None, "x", 0, &rules()), "pin_3");

        // the picture: from the user's eye, or from the south and above
        assert_eq!(again.pins[0].view_eye(&rules()), [4.0, 14.0, 3.0]);
        assert_eq!(again.pins[1].view_eye(&rules()), [30.0, 34.0, 2.5]);

        // a broken file is an error, not an empty list
        std::fs::write(path(&root, "rimewell"), "(map_id: oops").unwrap();
        assert!(Pins::load(&root, "rimewell").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
