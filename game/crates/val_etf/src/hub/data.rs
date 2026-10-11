//! `hub.ron`: every number of the ship hub (boot view, walking, stations, the sky, the drop-pod launch). Colours are
//! sRGB hex (`0xRRGGBB`).

use super::route::{ConsoleTab, StationUse};
use bevy::prelude::*;
use serde::Deserialize;

const EMBEDDED: &str = include_str!("../../../../assets/data/hub.ron");

#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct HubData {
    /// The 3D ship hub is the menu (DIRECTION_LOG 27: off for now, the old 2D menu is; `--hub` turns it on for a
    /// run). Off, nothing of the ship loads: no scene, sky, walking, stations, lobby ship, hatch climb or drop pod.
    #[serde(default)]
    pub enabled: bool,
    pub boot: BootSpec,
    pub camera: CameraSpec,
    pub walk: WalkSpec,
    pub console: ConsoleSpec,
    pub stations: Vec<StationSpec>,
    pub ship: ShipSpec,
    pub ambient: AmbientSpec,
    pub sky: SkySpec,
    pub drop_pod: PodSpec,
    pub hatch: HatchSpec,
    pub practice: PracticeSpec,
    pub visitors: VisitorSpec,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BootSpec {
    /// The seat the game opens in (its view is the `BOOT_CAM` socket while the console is closed).
    pub station: String,
    /// The faint ESC hint fades in after this many seconds without input (0 = never shown).
    pub esc_hint_delay_s: f32,
    pub esc_hint_fade_s: f32,
    /// Its opacity once in.
    pub esc_hint_alpha: f32,
    /// Seated, the mouse turns the head this far each side and up or down (degrees).
    pub seat_look_yaw_deg: f32,
    pub seat_look_pitch_deg: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CameraSpec {
    /// Vertical field of view in the ship (degrees), where a camera socket suggests none (walking).
    pub fov_deg: f32,
    /// The boot view's field of view across (degrees) and how much more it looks up than its socket: the art's
    /// dash fills the bottom ~20 % at 90 degrees, and the user wants mostly the window.
    pub boot_fov_h_deg: f32,
    pub boot_pitch_up_deg: f32,
    pub near_m: f32,
    /// The camera eases between framings (boot view, a station, walking) over this long.
    pub blend_s: f32,
    /// A move longer than this (m) is a quick fade through black instead (no flying through walls), over `fade_s`.
    pub fade_travel_m: f32,
    pub fade_s: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WalkSpec {
    /// Rain walks the ship with the match's character controller at these speeds (no jump, slide or jetpack).
    pub jog_mps: f32,
    pub sprint_mps: f32,
    /// Fixed steps of the controller per second.
    pub tick_hz: f32,
    /// Standing up from a seat, the view rises to the standing eye over this long.
    pub stand_up_s: f32,
    /// A seat sat in first person (`seat_eye`): the eye this high over the seat's socket.
    pub seated_eye_m: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ConsoleSpec {
    /// ESC away from a station: the console opens over the first-person view, dimmed this much (0..1).
    pub dim_alpha: f32,
    /// At the locker the panel takes this share of the width (right side), so Rain shows on the mirror pad (over the
    /// view, the greybox).
    pub locker_panel_width: f32,
    /// On an in-world screen: the reading camera puts the screen across this share of the view.
    pub screen_fill: f32,
    /// The console texture's resolution over its layout size, at most (the window's UI scale, within 1 and this).
    pub screen_max_scale: f32,
}

/// A station: its sockets are `STATION_<id>` (the interact point F aims at) and `CAM_<id>` (the camera while it is
/// in use).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StationSpec {
    pub id: String,
    /// The F prompt: "F  Flight console".
    pub label: String,
    /// The console tab it opens (None: a seat only).
    #[serde(default)]
    pub tab: Option<ConsoleTab>,
    /// Rain sits here (the camera holds `CAM_<id>` until she moves).
    #[serde(default)]
    pub sit: bool,
    /// The camera pulls out to third person on the mirror pad (the locker).
    #[serde(default)]
    pub third_person: bool,
    /// When friends visit, only the host sits here (the pilot seat; a guest gets the console read-only).
    #[serde(default)]
    pub host_only: bool,
    /// Sitting here is first person from the seat (`walk.seated_eye_m` up, facing the seat's way), not its `CAM_<id>`
    /// (the art's sofa and stool cameras are third-person idle views that need a seated body).
    #[serde(default)]
    pub seat_eye: bool,
    /// The practice lane's gun: F picks it up from `GUN_practice` (where F aims) and puts it back.
    #[serde(default)]
    pub gun: bool,
}

/// The art's ship (`ship_interior.glb`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ShipSpec {
    /// Its lights come in as Blender watts read as 4π × W lumens: times this. 683 / 4π (54.35) is Blender's look at
    /// Bevy's default exposure.
    pub glb_light_scale: f32,
    /// Lights off while their room is shut (name prefixes): the reserved bays.
    pub dark_lights: Vec<String>,
}

impl StationSpec {
    pub fn usage(&self) -> StationUse {
        match self.tab {
            Some(tab) => StationUse::Console(tab),
            None if self.gun => StationUse::Gun,
            None => StationUse::Sit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AmbientSpec {
    pub color: u32,
    pub brightness: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SkySpec {
    /// Bodies are drawn this far from the sky camera (metres; it only turns, never moves).
    pub distance_m: f32,
    pub bodies: Vec<SkyBodySpec>,
    pub suns: Vec<SunSpec>,
    pub stars: StarSpec,
}

/// A direction seen from the cockpit: yaw from the nose (+ to starboard, Rain's right), pitch (+ up), degrees.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SkyDir {
    pub yaw_deg: f32,
    pub pitch_deg: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SkyBodySpec {
    /// A body of `maps.ron`.
    pub body: String,
    pub dir: SkyDir,
    /// How wide it looks (degrees).
    pub diameter_deg: f32,
    /// It turns this fast about its axis (degrees per second).
    pub spin_deg_s: f32,
    pub look: BodyLook,
}

/// The planet shader's parameters (`shaders/hub_sky.wgsl`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BodyLook {
    pub surface: Surface,
    pub seed: f32,
    /// Ocean (or base ground) deep and shallow, land low and high, and the accent (beaches, ice cracks, crater rims).
    pub deep: u32,
    pub shallow: u32,
    pub land: u32,
    pub land2: u32,
    pub accent: u32,
    /// Share of the surface under water (oceans) or under the second colour (moons), 0..1.
    pub sea_level: f32,
    /// Continent / feature size: higher is smaller.
    pub scale: f32,
    pub cloud: u32,
    /// 0 = no clouds.
    pub cloud_cover: f32,
    /// Clouds drift over the ground this fast (radians per second).
    pub cloud_speed: f32,
    /// Ice caps from this latitude (0..1 of the way to the pole; 1 = none).
    pub ice_caps: f32,
    /// Cracks (ice), craters (rock, desert): 0..1.
    pub detail: f32,
    /// The atmosphere's colour at the rim, and how strong (0 = none: no glow shell either).
    pub rim: u32,
    pub rim_strength: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Surface {
    /// Oceans, continents, clouds and ice caps.
    Earthlike,
    /// Shallow seas and island chains.
    Ocean,
    /// Ice plates, blue cracks, a few craters.
    Ice,
    /// Dunes, a canyon band and craters.
    Desert,
    /// Slate mesas in terraces and craters.
    Rock,
}

impl Surface {
    /// The shader's surface number.
    pub fn index(self) -> f32 {
        match self {
            Surface::Earthlike => 0.0,
            Surface::Ocean => 1.0,
            Surface::Ice => 2.0,
            Surface::Desert => 3.0,
            Surface::Rock => 4.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SunSpec {
    pub dir: SkyDir,
    pub diameter_deg: f32,
    pub color: u32,
    /// The glow around the disc, in disc radii.
    pub glow: f32,
    /// Its light in the ship (lux) and whether it casts shadows (only the big white sun does).
    pub illuminance: f32,
    pub shadows: bool,
    /// Shadow reach (m) and cascades, for the one that casts them.
    #[serde(default)]
    pub shadow_distance_m: f32,
    #[serde(default)]
    pub cascades: usize,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StarSpec {
    /// Star cells across the sky (more = more, smaller stars) and the share of cells that hold a star.
    pub density: f32,
    pub coverage: f32,
    pub brightness: f32,
    /// A faint band of the galaxy: its colour and strength.
    pub band: u32,
    pub band_strength: f32,
}

/// The drop-pod launch that hides the map load (LAYOUT.md section 6).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PodSpec {
    /// The shot plays at least this long, even when the map is in at once.
    pub min_s: f32,
    /// It opens from black over this long.
    pub fade_in_s: f32,
    /// The target body grows from this to this angular size (degrees) over the fall.
    pub start_diameter_deg: f32,
    pub end_diameter_deg: f32,
    /// The fall reaches the clouds after this long; from then on cloud layers stream past (and loop while loading).
    pub clouds_at_s: f32,
    /// Cloud layers in flight at once, how far apart (m) and how fast the pod falls through them (m/s).
    pub cloud_layers: u32,
    pub cloud_spacing_m: f32,
    pub fall_mps: f32,
    /// The progress mark shows once the shot has run this long and the map is still loading.
    pub progress_after_s: f32,
    /// The view cuts to the match with a fade this long.
    pub fade_out_s: f32,
    /// With the art: the shot opens outside for this long, playing the art's cameras and pod path up to
    /// `exterior_art_end_s` of their own time, then cuts inside the pod.
    pub exterior_s: f32,
    pub exterior_art_end_s: f32,
    /// Cameras farther than this from the ship see its LOD1.
    pub lod1_beyond_m: f32,
    /// The retro-thrusters fire from this time of the art's shot (`POD_DROP_1`).
    pub thrusters_from_s: f32,
    /// The engines' and thrusters' glow: colours, emissive strength, sizes (m).
    pub engine_color: u32,
    pub thruster_color: u32,
    pub glow_nits: f32,
    pub engine_glow_m: f32,
    pub thruster_plume_m: f32,
    /// The pod camera's ambient light.
    pub ambient: f32,
    /// Past this the shot stops waiting (the match shows however far it got).
    pub give_up_s: f32,
}

/// The climb down the belly hatch before a launch (`hatch.rs`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HatchSpec {
    /// The view fades to black over `fade_s`, cuts to above the hatch while the grate swings open (`open_s`), goes
    /// `drop_m` down the well over `climb_s`, and fades out over the last `fade_s`.
    pub fade_s: f32,
    pub open_s: f32,
    pub climb_s: f32,
    /// The eye starts this high over the deck, `back_m` behind the hatch's centre (against its facing), looking
    /// down by `pitch_top_deg`, and ends `drop_m` lower looking down by `pitch_bottom_deg`.
    pub eye_m: f32,
    pub drop_m: f32,
    pub back_m: f32,
    pub pitch_top_deg: f32,
    pub pitch_bottom_deg: f32,
    /// The grate's node in the art's ship (its origin on the hinge): it turns `cover_open_deg` about `cover_axis`
    /// (Bevy, its parent's space).
    pub cover: String,
    pub cover_axis: (f32, f32, f32),
    pub cover_open_deg: f32,
    /// `sounds.ron` ids: as the grate opens, and at the bottom.
    pub hiss_sound: String,
    pub land_sound: String,
}

/// The practice lane in the hold (`practice.rs`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PracticeSpec {
    /// The gun on the table (`weapons.ron`), its attachments (empty: the gun's defaults) and magazines (refilled
    /// when the last runs dry: it is practice).
    pub weapon: String,
    pub attachments: Vec<String>,
    pub mags: usize,
    /// Walking this far off the lane (the table's gun rest to the target, on the deck) puts the gun back.
    pub leave_lane_m: f32,
    /// The board's face (`TARGET_range`): a disc this wide. Each shot that lands marks it, the newest `max_marks`
    /// kept.
    pub board_radius_m: f32,
    pub mark_m: f32,
    pub max_marks: usize,
    /// On the table the gun lies on its side (turned `rest_roll_deg` about its barrel), `rest_lift_m` over the rest
    /// point; a player holding it carries it at `carry_m` (right, up, ahead of the feet) for the others.
    pub rest_roll_deg: f32,
    pub rest_lift_m: f32,
    pub carry_m: (f32, f32, f32),
    /// The aim dot while it is held from the hip (pixels across).
    pub dot_px: f32,
}

/// Friends in the host's ship during the lobby (LAYOUT.md section 4b, `visitors.rs`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct VisitorSpec {
    /// Guest pads: `SPAWN_PAD_1` .. `SPAWN_PAD_<pads>`.
    pub pads: usize,
    /// Guests past the pads (the 16-player raids) take them again in a second wave this much later.
    pub second_wave_s: f32,
    /// Each player sends its pose this often (Hz); the others' bodies ease toward it at this rate (per second).
    pub send_hz: f32,
    pub follow_rate: f32,
    /// Seated, a visitor is drawn crouched (rain.glb has no sit clip yet) this far in front of the seat's point.
    pub seated_forward_m: f32,
    /// A visitor walks above this speed and sprints above `sprint_anim_mps` (m/s); her loops play at their own speeds.
    pub move_anim_mps: f32,
    pub sprint_anim_mps: f32,
    /// The callsign tag: this high over the feet, shown within `tag_max_m` while nothing of the ship is in between.
    pub tag_height_m: f32,
    pub tag_max_m: f32,
}

impl HubData {
    pub fn embedded() -> Self {
        ron::from_str(EMBEDDED).expect("the built-in hub.ron is valid")
    }

    /// `game/assets/data/hub.ron`, or the built-in copy.
    pub fn load() -> Self {
        let path = crate::config::assets_root().join("data").join("hub.ron");
        match std::fs::read_to_string(&path).map(|t| ron::from_str::<HubData>(&t)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }

    pub fn station(&self, id: &str) -> Option<usize> {
        self.stations.iter().position(|s| s.id == id)
    }

    /// A tab's home station: the first station that opens it (its screen shows that tab).
    pub fn home_station(&self, tab: ConsoleTab) -> Option<usize> {
        self.stations.iter().position(|s| s.tab == Some(tab))
    }
}

/// `0xRRGGBB` (sRGB) to a colour.
pub fn srgb(hex: u32) -> Color {
    Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// `0xRRGGBB` to linear RGB for a shader uniform.
pub fn linear(hex: u32) -> Vec3 {
    let c = srgb(hex).to_linear();
    Vec3::new(c.red, c.green, c.blue)
}

/// A sky direction to a Bevy direction in the ship's frame (the nose looks down +Z, starboard is -X).
pub fn sky_dir(d: SkyDir) -> Vec3 {
    let (yaw, pitch) = (d.yaw_deg.to_radians(), d.pitch_deg.to_radians());
    let forward = Vec3::Z;
    let starboard = Vec3::NEG_X;
    (forward * yaw.cos() * pitch.cos() + starboard * yaw.sin() * pitch.cos() + Vec3::Y * pitch.sin()).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_ron_parses_and_matches_the_built_in_copy() {
        let d = HubData::embedded();
        assert_eq!(HubData::load(), d, "the disk copy is the built-in one");
        assert!(d.camera.blend_s > 0.0 && d.walk.tick_hz >= 30.0);
        assert!(d.drop_pod.min_s >= 3.0 && d.drop_pod.min_s <= 4.0, "a 3-4 s shot (DIRECTION_LOG 23)");
        assert_eq!(d.boot.esc_hint_delay_s, 8.0, "LAYOUT.md: the hint after 8 s idle");
    }

    /// The stations open the tabs LAYOUT.md section 3 gives them.
    #[test]
    fn stations_route_to_their_tabs() {
        let d = HubData::embedded();
        let usage = |id: &str| d.stations[d.station(id).unwrap_or_else(|| panic!("station {id}"))].usage();
        assert_eq!(usage("pilot_seat"), StationUse::Console(ConsoleTab::Play));
        assert_eq!(usage("comms"), StationUse::Console(ConsoleTab::Friends));
        assert_eq!(usage("log"), StationUse::Console(ConsoleTab::History));
        assert_eq!(usage("locker"), StationUse::Console(ConsoleTab::Loadout));
        assert_eq!(usage("bunk"), StationUse::Console(ConsoleTab::Settings));
        assert_eq!(usage("sofa_0"), StationUse::Sit);
        assert_eq!(usage("copilot_seat"), StationUse::Sit);
        assert_eq!(d.boot.station, "pilot_seat");
        let pilot = &d.stations[d.station("pilot_seat").unwrap()];
        assert!(pilot.sit && pilot.host_only, "the pilot seat is sat in, and the host's");
        assert!(d.stations[d.station("locker").unwrap()].third_person);
    }

    /// Only the big white sun casts shadows (LAYOUT.md section 7).
    #[test]
    fn one_shadowed_sun() {
        let d = HubData::embedded();
        assert_eq!(d.sky.suns.len(), 2);
        assert_eq!(d.sky.suns.iter().filter(|s| s.shadows).count(), 1);
        assert!(
            d.sky.suns[0].shadows
                && d.sky.suns[0].cascades == 2
                && d.sky.suns[0].diameter_deg > d.sky.suns[1].diameter_deg
        );
    }

    #[test]
    fn sky_directions_follow_the_ship() {
        let ahead = sky_dir(SkyDir { yaw_deg: 0.0, pitch_deg: 0.0 });
        assert!(ahead.abs_diff_eq(Vec3::Z, 1e-6), "the nose looks down +Z");
        assert!(sky_dir(SkyDir { yaw_deg: 90.0, pitch_deg: 0.0 }).abs_diff_eq(Vec3::NEG_X, 1e-6), "starboard");
        assert!(sky_dir(SkyDir { yaw_deg: 0.0, pitch_deg: 90.0 }).abs_diff_eq(Vec3::Y, 1e-6));
        assert_eq!(srgb(0xFF8000).to_srgba().to_u8_array(), [255, 128, 0, 255]);
    }
}
