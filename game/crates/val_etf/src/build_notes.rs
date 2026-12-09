//! "Note to Claude" (art/briefs/showhome_v3_handoff/04_BUILDER_UX.md, section 6): F9 in the builder opens a text
//! box; Enter writes one folder per note to `game/builder_inbox/<map>_<YYYYMMDD-HHMMSS>/` with the text, where the
//! camera was, what was under the cursor and selected (`note.json`), and two screenshots: `screen.png` without the
//! editor UI and `screen_ui.png` with it. The lead Claude session watches that folder, makes the change, and
//! writes `reply.json` (`{ "state": "done" | "question" | "working", "text": "..." }`) beside it; the builder lists
//! the notes with their replies, and clicking one flies back to where it was written. Only paths relative to the
//! game folder go into a note, never a user name or an absolute path.
use crate::build_editor::{EditorAction, EditorActive, EditorState};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::path::PathBuf;

/// One note in the builder's list.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteEntry {
    pub folder: String,
    pub text: String,
    /// "sent" until a reply comes, then the reply's state.
    pub state: String,
    pub reply: String,
    pub camera: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// The inbox: `builder_inbox` beside the game's assets folder (`game/builder_inbox` in the repo).
pub fn inbox_dir() -> PathBuf {
    crate::config::assets_root().parent().map_or_else(|| PathBuf::from("builder_inbox"), |p| p.join("builder_inbox"))
}

/// `YYYYMMDD-HHMMSS` (UTC) for seconds since 1970.
pub fn stamp(unix_s: u64) -> String {
    let days = (unix_s / 86_400) as i64;
    let rem = unix_s % 86_400;
    // Civil date from days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// What the camera saw: its position (Bevy and design metres), yaw, pitch and vertical field of view (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPose {
    pub pos: Vec3,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub fov_deg: f32,
}

/// The note's `note.json`. `placements` is the editor file relative to the game folder.
#[allow(clippy::too_many_arguments)]
pub fn note_json(
    text: &str,
    map: &str,
    unix_s: u64,
    camera: CameraPose,
    origin: [f64; 3],
    cursor: Option<[f64; 3]>,
    selection: &[vetf_sim::build_mode::EditableItem],
    placements: &str,
    placements_hash: Option<&str>,
    tool: Option<String>,
    hotbar: &[String],
) -> serde_json::Value {
    let design = |p: Vec3| [p.x as f64 + origin[0], -p.z as f64 + origin[1], p.y as f64 + origin[2]];
    let selected: Vec<serde_json::Value> = selection
        .iter()
        .map(|i| {
            let (kind, prop) = match i {
                vetf_sim::build_mode::EditableItem::Prop(p) => ("prop", Some(p.prop_id.clone())),
                vetf_sim::build_mode::EditableItem::Foliage(_) => ("foliage", None),
                vetf_sim::build_mode::EditableItem::Clip(_) => ("clip", None),
                vetf_sim::build_mode::EditableItem::Spawn(_) => ("spawn", None),
                vetf_sim::build_mode::EditableItem::Extract(_) => ("extract", None),
                vetf_sim::build_mode::EditableItem::Loot(_) => ("loot", None),
                vetf_sim::build_mode::EditableItem::Decal(d) => ("decal", Some(d.decal_id.clone())),
                vetf_sim::build_mode::EditableItem::Blockout(b) => ("blockout", Some(b.shape.as_str().to_string())),
                vetf_sim::build_mode::EditableItem::Kit(k) => ("kit", Some(k.kit.clone())),
            };
            serde_json::json!({
                "id": i.id(),
                "kind": kind,
                "prop_id": prop,
                "position_design_m": i.position(),
                "yaw_deg": crate::build_gizmo::yaw_of(i),
            })
        })
        .collect();
    serde_json::json!({
        "text": text,
        "map": map,
        "time_unix_s": unix_s,
        "time_utc": stamp(unix_s),
        "frames": "design metres: x east, y north, z up, origin = the map's south-west; bevy: x east, y up, z south",
        "camera": {
            "position_bevy": [camera.pos.x, camera.pos.y, camera.pos.z],
            "position_design_m": design(camera.pos),
            "yaw_deg": camera.yaw_deg,
            "pitch_deg": camera.pitch_deg,
            "vertical_fov_deg": camera.fov_deg,
        },
        "cursor_hit_design_m": cursor,
        "selection": selected,
        "placements_file": placements,
        "placements_hash": placements_hash,
        "tool": tool,
        "hotbar": hotbar,
        "screenshots": { "without_ui": "screen.png", "with_ui": "screen_ui.png" },
        "reply_with": "reply.json: { \"state\": \"done\" | \"question\" | \"working\", \"text\": \"...\" }",
    })
}

/// The screenshots of the note being sent: the UI hides for one shot, then shows for the other.
#[derive(Resource, Default)]
pub struct NoteCapture {
    dir: Option<PathBuf>,
    step: u8,
}

/// Send a note (`EditorAction::SendNote`): write its folder and `note.json`, then take the two screenshots over the
/// next frames.
#[allow(clippy::too_many_arguments)]
pub fn send_notes(
    mut actions: MessageReader<EditorAction>,
    active: Res<EditorActive>,
    mut s: ResMut<EditorState>,
    cams: Query<(&Transform, &Projection), With<crate::render::ViewCamera>>,
    mut cap: ResMut<NoteCapture>,
    mut commands: Commands,
) {
    for action in actions.read() {
        let EditorAction::SendNote(text) = action else { continue };
        if !active.0 {
            continue;
        }
        let Some((t, proj)) = cams.iter().next() else { continue };
        let (yaw, pitch, _) = t.rotation.to_euler(EulerRot::YXZ);
        let fov = match proj {
            Projection::Perspective(p) => p.fov.to_degrees(),
            _ => 0.0,
        };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let map = s.map_name().to_string();
        let dir = inbox_dir().join(format!("{map}_{}", stamp(now)));
        let origin = s.document().map_or([0.0; 3], |d| d.origin);
        let hotbar: Vec<String> =
            s.hotbar.slots.iter().map(|x| x.as_ref().map_or(String::new(), |x| x.label())).collect();
        let json = note_json(
            text,
            &map,
            now,
            CameraPose { pos: t.translation, yaw_deg: yaw.to_degrees(), pitch_deg: pitch.to_degrees(), fov_deg: fov },
            origin,
            s.cursor_point,
            &crate::build_gizmo::selection(&s),
            &s.relative_path(),
            s.saved_hash_str(),
            s.hotbar.current().map(|x| x.label()),
            &hotbar,
        );
        let written = std::fs::create_dir_all(&dir).and_then(|()| {
            std::fs::write(dir.join("note.json"), serde_json::to_string_pretty(&json).unwrap_or_default())
        });
        match written {
            Ok(()) => {
                s.status = "Note sent to Claude · screenshots next".into();
                cap.dir = Some(dir);
                cap.step = 1;
                s.hide_ui = true;
                s.ui_revision += 1;
            }
            Err(e) => s.status = format!("Note not written: {e}"),
        }
    }
    // The shots: hide the UI (step 1), shoot without it (2), show it (3), shoot with it (4).
    let Some(dir) = cap.dir.clone() else { return };
    match cap.step {
        1 | 3 => cap.step += 1,
        2 => {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join("screen.png")));
            s.hide_ui = false;
            s.ui_revision += 1;
            cap.step = 3;
        }
        _ => {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join("screen_ui.png")));
            *cap = NoteCapture::default();
        }
    }
}

/// Read the notes of this map and their replies every couple of seconds, newest first (the last six).
pub fn read_notes(dir: &std::path::Path, map: &str) -> Vec<NoteEntry> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("note.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&format!("{map}_")))
        .collect();
    names.sort();
    names.reverse();
    names
        .into_iter()
        .take(6)
        .filter_map(|folder| {
            let note: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(dir.join(&folder).join("note.json")).ok()?).ok()?;
            let reply: Option<serde_json::Value> = std::fs::read_to_string(dir.join(&folder).join("reply.json"))
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok());
            let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
            let pos = &note["camera"]["position_bevy"];
            Some(NoteEntry {
                text: note["text"].as_str().unwrap_or_default().to_string(),
                state: reply.as_ref().and_then(|r| r["state"].as_str()).unwrap_or("sent").to_string(),
                reply: reply.as_ref().and_then(|r| r["text"].as_str()).unwrap_or_default().to_string(),
                camera: [f(&pos[0]), f(&pos[1]), f(&pos[2])],
                yaw: f(&note["camera"]["yaw_deg"]).to_radians(),
                pitch: f(&note["camera"]["pitch_deg"]).to_radians(),
                folder,
            })
        })
        .collect()
}

pub fn poll_notes(active: Res<EditorActive>, time: Res<Time>, mut next: Local<f32>, mut s: ResMut<EditorState>) {
    if !active.0 || time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 2.0;
    let notes = read_notes(&inbox_dir(), s.map_name());
    if notes != s.notes {
        s.notes = notes;
        s.ui_revision += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_are_utc_date_and_time() {
        assert_eq!(stamp(0), "19700101-000000");
        // 2026-10-10 22:05:58 UTC
        assert_eq!(stamp(1_791_669_958), "20261010-220558");
        assert_eq!(stamp(951_782_400), "20000229-000000", "a leap day");
    }

    #[test]
    fn a_note_carries_the_view_and_no_user_paths() {
        let cam = CameraPose { pos: Vec3::new(1.0, 2.0, -3.0), yaw_deg: 90.0, pitch_deg: -10.0, fov_deg: 70.0 };
        let j = note_json(
            "make this hedge taller",
            "showhome_v3",
            1_791_669_958,
            cam,
            [330.0, 620.0, 0.0],
            Some([340.0, 630.0, 0.5]),
            &[],
            "assets/maps/showhome_v3/placements.editor.ron",
            Some("abc"),
            Some("HEDGE".into()),
            &["HEDGE".into(), String::new()],
        );
        assert_eq!(j["text"], "make this hedge taller");
        assert_eq!(j["camera"]["position_design_m"], serde_json::json!([331.0, 623.0, 2.0]));
        assert_eq!(j["cursor_hit_design_m"], serde_json::json!([340.0, 630.0, 0.5]));
        let text = j.to_string();
        let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
        assert!(user.is_empty() || !text.contains(&user), "no user name in a note");
        assert!(!text.contains(":\\\\") && !text.contains("C:/") && !text.contains("/Users/"), "no absolute paths");
    }

    #[test]
    fn notes_are_read_newest_first_with_their_replies() {
        let dir = std::env::temp_dir().join(format!("vetf_notes_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (name, reply) in [
            ("showhome_v3_20261010-100000", None),
            ("showhome_v3_20261010-110000", Some("done")),
            ("other_20261010-120000", None),
        ] {
            let d = dir.join(name);
            std::fs::create_dir_all(&d).unwrap();
            let cam = CameraPose { pos: Vec3::ONE, yaw_deg: 0.0, pitch_deg: 0.0, fov_deg: 70.0 };
            let j = note_json(name, "showhome_v3", 0, cam, [0.0; 3], None, &[], "p", None, None, &[]);
            std::fs::write(d.join("note.json"), j.to_string()).unwrap();
            if let Some(state) = reply {
                std::fs::write(d.join("reply.json"), format!("{{\"state\":\"{state}\",\"text\":\"taller now\"}}"))
                    .unwrap();
            }
        }
        let notes = read_notes(&dir, "showhome_v3");
        assert_eq!(notes.len(), 2, "only this map's notes");
        assert_eq!((notes[0].state.as_str(), notes[0].reply.as_str()), ("done", "taller now"));
        assert_eq!(notes[1].state, "sent");
        assert_eq!(notes[0].camera, [1.0, 1.0, 1.0]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
