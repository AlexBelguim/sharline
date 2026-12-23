//! What stands on each Settings page: its rows in order, in the player's words. `look.rs` draws them and `mod.rs` runs
//! them. A row that waits for something the game does not have yet is on its page all the same, faint, and says so.

use super::bindings::{Action, Binding};
use super::controls::{Ch, FieldKind, Num, Tg, UiState, choice_labels, get_choice};
use super::model::{FrameLimit, Settings, SettingsData, Tab};
use crate::hud_pieces::style::sentence;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ctl {
    /// One of a few; the listed ones cannot be picked yet.
    Pick(Ch, &'static [usize]),
    Toggle(Tg),
    /// A slider with its number, which can be typed.
    Slide(Num),
    /// A number or a name to type.
    Type(FieldKind),
    /// The game a sensitivity comes from, and the sensitivity.
    Import,
    /// The crosshair's colour.
    Colour,
    /// The crosshair's code: copy, paste.
    Code,
    /// The four walking keys, set one after another.
    Move,
    Key(Action),
    /// A key that cannot be changed.
    Fixed(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: String,
    pub ctl: Ctl,
    /// What it does, at the right.
    pub say: String,
    /// The game does not have it yet: faint, and it cannot be changed.
    pub later: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Cap(&'static str),
    Row(Row),
}

fn row(name: &str, ctl: Ctl, say: &str) -> Item {
    Item::Row(Row { name: name.into(), ctl, say: say.into(), later: false })
}

fn later(name: &str, ctl: Ctl, say: &str) -> Item {
    Item::Row(Row { name: name.into(), ctl, say: say.into(), later: true })
}

fn key(name: &str, a: Action, say: &str) -> Item {
    Item::Row(Row { name: name.into(), ctl: Ctl::Key(a), say: say.into(), later: a.later() })
}

/// What a page's rows are, `scan` being whether the SCAN skill is switched on (`frames.ron` `scan.enabled`).
pub fn items(tab: Tab, d: &SettingsData, scan: bool) -> Vec<Item> {
    use Ctl::{Pick, Slide, Toggle, Type};
    match tab {
        Tab::Gameplay => vec![
            Item::Cap("You"),
            row("Your name", Type(FieldKind::PlayerName), "What other players see. 3 to 16 letters and numbers."),
            Item::Cap("Moving"),
            row(
                "Run by itself",
                Toggle(Tg::AutoSprint),
                "Going forward runs. Hold the walk key to walk without a sound.",
            ),
            row("Jetpack", Pick(Ch::Jetpack, &[1]), "How the jetpack starts. A key of its own is not in the game yet."),
            row("Slide", Pick(Ch::Slide, &[1]), "How a slide starts. Turning it off is not in the game yet."),
            Item::Cap("Magazines and grenades"),
            row(
                "Magazine check stays",
                Pick(Ch::MagCard, &[1]),
                "How long the magazine's picture stays up after a check.",
            ),
            row(
                "Magazine check on the range",
                Pick(Ch::RangeMagCheck, &[]),
                "On the gun range only: how full the magazine is, or the exact rounds. In a match the host decides.",
            ),
            row(
                "Line of a throw",
                Toggle(Tg::ThrowLine),
                "With the link spike in hand, shows the way it will fly. Grenades always show it.",
            ),
            row(
                "Hold to open a ring",
                Slide(Num::RadialHold),
                "How long to hold reload or heal before its ring opens.",
            ),
            row(
                "Pick from a ring",
                Pick(Ch::RadialPick, &[]),
                "Whether letting go of the key picks, or a click does. The first magazine is at the top.",
            ),
            if scan {
                row("Scan", Pick(Ch::Scan, &[]), "Keep the crosshair on an enemy for about a second to scan them.")
            } else {
                later("Scan", Pick(Ch::Scan, &[]), "Switched off for now. A hit's flash shows you the shield.")
            },
            Item::Cap("Network"),
            row(
                "Port when you host",
                Type(FieldKind::Num(Num::HostPort)),
                "The port your game listens on when friends join.",
            ),
            row(
                "Network graph",
                Toggle(Tg::NetGraph),
                "Shows the ping and lost packets. Picture, Frame rate shows it too.",
            ),
        ],
        Tab::MouseAim => {
            let mut v = vec![
                Item::Cap("Speed"),
                row(
                    "Mouse DPI",
                    Type(FieldKind::Num(Num::Dpi)),
                    "How fine your mouse counts. Its own software tells you.",
                ),
                row(
                    "Mouse travel for a full turn",
                    Slide(Num::Cm),
                    "How far the mouse moves on your desk to turn once. A longer way is slower and steadier.",
                ),
                row(
                    "Copy from another game",
                    Ctl::Import,
                    "Pick the game, then click the number and type your sensitivity from it. The DPI stays the same.",
                ),
                Item::Cap("With the sight up (ADS)"),
                row(
                    "Speed",
                    Pick(Ch::AdsScaling, &[]),
                    "Matches the zoom: things move under the crosshair as fast as without the sight. The rows below \
                     make each sight slower or faster.",
                ),
            ];
            for (i, o) in d.optic_rows.iter().enumerate() {
                let name = o.name.as_deref().unwrap_or(&o.label);
                let say = format!("{}. 1.00 leaves the speed as it is.", o.label);
                v.push(row(name, Slide(Num::Optic(i as u8)), &say));
            }
            v.extend([
                row("Raise the sight", Pick(Ch::AdsInput, &[]), "Hold the button to aim, or press it once and again."),
                Item::Cap("View"),
                row(
                    "Width of the view",
                    Slide(Num::FovH),
                    "How much you see to the sides, on a 16:9 screen. A wider screen shows more.",
                ),
                row("Width of the gun's view", Slide(Num::ViewmodelFov), "How big your gun and hands look."),
                row("Flip up and down", Toggle(Tg::InvertY), "Moving the mouse forward looks down."),
            ]);
            v
        }
        Tab::Crosshair => vec![
            Item::Cap("Lines"),
            row(
                "Colour",
                Ctl::Colour,
                "Pick one that stands out from the map. Your own is six letters and numbers, as in #52E5A5.",
            ),
            row("Length", Slide(Num::XhLength), "How long the four lines are."),
            row("Gap from the middle", Slide(Num::XhGap), "How far the four lines stand from the middle."),
            row("Thickness", Slide(Num::XhWidth), "How thick the lines and the dot are."),
            row("Dark edge", Pick(Ch::XhOutline, &[]), "A thin dark line round the crosshair, for bright places."),
            row("Dot in the middle", Pick(Ch::XhDot, &[]), "A dot where the shot goes."),
            Item::Cap("When you hit"),
            row("Hit marks", Pick(Ch::HitMarkers, &[]), "Which hits show a mark on the crosshair."),
            Item::Cap("Share it"),
            row("Crosshair code", Ctl::Code, "Copy it to send your crosshair to a friend, or paste theirs."),
        ],
        Tab::Keybinds => {
            let mut v = vec![
                Item::Cap("Moving"),
                row("Forward, left, back, right", Ctl::Move, "Click, then press the four keys in this order."),
                key("Jump, hold in the air for the jetpack", Action::Jump, "Press again in the air and hold to fly."),
                key("Walk without a sound", Action::Walk, "Hold it. Others do not hear you walk."),
                key("Run", Action::Sprint, "Only needed when Run by itself is off, on the Play page."),
                key("Crouch, slide while running", Action::Crouch, "Crouched you are lower and shoot steadier."),
                key("Use, open, grab a line", Action::Interact, "Doors, boxes, ziplines, and picking a friend up."),
                Item::Cap("Fighting"),
                key("Shoot", Action::Fire, "Fires the gun, or throws what you hold."),
                key("Raise the sight (ADS)", Action::Ads, "Aims down the sight."),
                key(
                    "Reload, hold to pick a magazine",
                    Action::Reload,
                    "Tap to put in the next magazine. Hold to open the ring and pick one.",
                ),
                row(
                    "Pick a magazine from the ring",
                    Ctl::Fixed("1 to 6"),
                    "Works while the ring is open. These keys stay as they are.",
                ),
                key("Check the magazine", Action::MagCheck, "Shows about how full it is."),
                key("Single or automatic fire", Action::FireMode, "Changes how the gun fires, where it can."),
                key("Launcher under the barrel", Action::Underbarrel, "Fires the launcher, on a gun that has one."),
                key("Laser or flashlight", Action::Laser, "Turns it on or off, on a gun that has one."),
                key("Hit up close", Action::Melee, "For robots that fight with their hands."),
                key(
                    "Hold steady",
                    Action::HoldBreath,
                    "With a sniper scope up, steadies the shot. It may share a key with walking.",
                ),
                key("Zoom in", Action::ZoomIn, "With a scope that zooms, while aiming."),
                key(
                    "Zoom out",
                    Action::ZoomOut,
                    "With a scope that zooms, while aiming. It may share a key with jumping.",
                ),
                key("Scan", Action::Scan, "Hold it with the crosshair on an enemy."),
                Item::Cap("Guns"),
                key("First gun", Action::WeaponPrimary, "Takes it in hand."),
                key("Second gun", Action::WeaponPrimary2, "Takes it in hand."),
                key("Sidearm", Action::WeaponSidearm, "Takes it in hand."),
                key("Next gun", Action::WeaponNext, "Goes through your guns."),
                key("Gun before", Action::WeaponPrev, "Goes through your guns the other way."),
                key("Gun ring", Action::WeaponWheel, "Tap for the last gun. Hold to pick one."),
                Item::Cap("Robot, heals and grenades"),
                key("Ability", Action::Ability1, "Your robot's ability."),
                key("Signature", Action::Signature, "What your robot is known for."),
                key("Ultimate", Action::Ultimate, "Your robot's strongest move, where it has one."),
                key("Heals, hold to pick", Action::Heal, "Tap for the last one used. Hold to open the ring."),
                key("Next shield", Action::SwitchShield, "In a raid, turns on your next shield with fuel in it."),
                key("Grenades, hold to pick", Action::ThrowWheel, "Tap to throw the last kind. Hold to open the ring."),
                key("Smoke", Action::ThrowSmoke, "Takes it in hand."),
                key("Molotov", Action::ThrowMolotov, "Takes it in hand."),
                key("Grenade", Action::ThrowGrenade, "Takes it in hand."),
                key("Link spike", Action::ThrowKnife, "Takes it in hand. Shoot throws it, the aim button stabs."),
                Item::Cap("Screens"),
                key("Scoreboard", Action::Scoreboard, "Hold it. It has the join code too."),
                key("Map", Action::Map, "Opens and closes the big map."),
                key("Inventory", Action::Inventory, "Opens and closes your bags, where there is loot."),
                key("Look for loot", Action::LootScan, "In a raid, lights up what you can open near you."),
                key("Mark a place", Action::Ping, "Shows your team where you point."),
                key("Chat", Action::Chat, "Writes to your team, or to everyone."),
                key("Change your gear", Action::ChangeLoadout, "While you are out of the fight."),
                row("Match menu", Ctl::Fixed("Esc"), "This key stays as it is."),
            ];
            v.retain(|i| scan || !matches!(i, Item::Row(Row { ctl: Ctl::Key(Action::Scan), .. })));
            v
        }
        Tab::Video => vec![
            Item::Cap("Screen"),
            row("Window", Pick(Ch::WindowMode, &[]), "Borderless switches to other programs fastest."),
            row(
                "Size",
                Pick(Ch::Resolution, &[]),
                "How many dots the picture has. The screen's own size is the sharpest.",
            ),
            later(
                "Size of the 3D picture",
                Slide(Num::RenderScale),
                "Less is easier on the graphics card. The words stay sharp.",
            ),
            row("Frame limit", Pick(Ch::FrameLimit, &[]), "The most frames a second the game draws."),
            row(
                "Wait for the screen (V-sync)",
                Pick(Ch::Vsync, &[]),
                "Stops the picture from tearing. The mouse feels a little slower.",
            ),
            row("Brightness", Slide(Num::Brightness), "Of the 3D picture."),
            row(
                "Frame rate in the corner",
                Pick(Ch::Overlay, &[]),
                "Shows how fast the game runs. Everything adds what holds it up.",
            ),
            Item::Cap("Quality"),
            row("Everything", Pick(Ch::Preset, &[]), "Sets the rows from Smooth edges to Reflections in one go."),
            row("Smooth edges", Pick(Ch::Aa, &[]), "Takes the steps off slanted lines."),
            row(
                "Shadows",
                Pick(Ch::Shadows, &[]),
                "How sharp the shadows are and how far away you still see them. Low is the easiest on the graphics card.",
            ),
            row("Glow", Pick(Ch::Bloom, &[]), "The light round shields, sights and jets."),
            later("Sparks and smoke", Pick(Ch::Particles, &[]), "How many there are. Shield hits always show."),
            row("Small shadows", Toggle(Tg::ContactShadows), "Shadows where things touch the ground."),
            row("Reflections", Toggle(Tg::Ssr), "On wet and shiny ground."),
            row("Blur when you move", Toggle(Tg::MotionBlur), "Smears the picture when you turn."),
            row("Darker corners", Toggle(Tg::Vignette), "Shades the edges of the picture."),
            Item::Cap("Style"),
            row("Ink lines", Toggle(Tg::Outlines), "Draws a line on every edge. A test."),
            row("Surfaces", Pick(Ch::TextureStyle, &[]), "How walls and ground are painted."),
            row("Light", Pick(Ch::LightingStyle, &[]), "The sun, the sky and the colours."),
        ],
        Tab::Audio => {
            let names: [(&str, &str); 7] = [
                ("Everything", "All the sound of the game."),
                ("Guns", "Your shots and everyone else's."),
                ("Steps and moving", "Footsteps, the jetpack, slides and ziplines."),
                ("Abilities and shields", "What robots do, and shields filling up."),
                ("Hits", "The sound of your own hits."),
                ("Menus", "Clicks and notices."),
                ("Music", "In the menus and at the end of a match."),
            ];
            let mut v = vec![Item::Cap("How loud")];
            v.extend(names.iter().enumerate().map(|(i, (n, say))| row(n, Slide(Num::Vol(i as u8)), say)));
            v.extend([
                Item::Cap("What you hear"),
                row(
                    "Shield hits",
                    Toggle(Tg::ShieldHit),
                    "A ring when you hit a shield. A stronger shield rings higher.",
                ),
                row("Head hits", Toggle(Tg::Headshot), "A sound of its own when you hit the head."),
                row(
                    "Magazine almost empty",
                    Pick(Ch::LowMag, &[]),
                    "The trigger clicks lighter near the end. About where is never told.",
                ),
                row("When you are in another program", Toggle(Tg::PlayInBg), "Keeps the sound on."),
                Item::Cap("Where it comes out"),
                later("Speakers", Pick(Ch::OutputDevice, &[]), "The game uses the ones Windows does."),
                later("Made for", Pick(Ch::Mix, &[]), "Night makes loud sounds softer and soft ones louder."),
            ]);
            v
        }
        Tab::Hud => vec![
            Item::Cap("Size and place"),
            row("Size", Slide(Num::HudScale), "How big everything on the HUD is."),
            row("Room at the edges", Slide(Num::SafeArea), "Pushes the HUD in from the edge of the screen."),
            row(
                "On a wide screen",
                Pick(Ch::Ultrawide, &[]),
                "Keeps the HUD in the middle, or puts it at the far sides.",
            ),
            later("Size of the words", Pick(Ch::TextSize, &[]), "On the HUD."),
            Item::Cap("What it shows"),
            row("Small map", Toggle(Tg::ShowMinimap), "The map key opens the big one either way."),
            row("Small map's top", Pick(Ch::Minimap, &[]), "It turns with you, or north stays up."),
            row("Lines in the kill list", Pick(Ch::KillFeed, &[]), "How many show at once."),
            later("Health in numbers", Pick(Ch::HealthNumbers, &[]), "Beside the bars."),
            later("Damage in numbers", Pick(Ch::DamageNumbers, &[]), "Where your shot hits."),
            later("Names of enemies", Pick(Ch::EnemyNames, &[]), "When you see them."),
            Item::Cap("Colours"),
            row(
                "Colours of the teams",
                Pick(Ch::TeamColours, &[]),
                "For eyes that see colours differently. Shield colours stay the same.",
            ),
            later("Line round enemies", Pick(Ch::EnemyOutline, &[]), "It can be thicker, and never off."),
            row("Lines round boxes", Pick(Ch::UiOutline, &[]), "How thick the dark line round boxes is."),
            row("Behind the HUD", Pick(Ch::HudSurfaces, &[]), "Solid reads best over bright places."),
            Item::Cap("Comfort"),
            row("Screen shake", Slide(Num::ScreenShake), "From shots, blasts and landings."),
            row("Flash when you are hit", Pick(Ch::DamageFlash, &[]), "At the edges of the screen."),
            row("Less flashing", Toggle(Tg::ReduceFlashing), "Softens everything that blinks."),
            row("Run, crouch and health", Pick(Ch::HoldToggle, &[]), "Hold the key, or press it once and again."),
        ],
    }
}

/// The options of a choice in the page's words, in the order of its labels.
fn words(c: Ch) -> &'static [&'static str] {
    match c {
        Ch::Jetpack => &["Hold jump in the air", "A key of its own"],
        Ch::Slide => &["Crouch while running", "Off"],
        Ch::MagCard => &["3 seconds", "While you hold the key"],
        Ch::RangeMagCheck => &["About how full", "The exact rounds"],
        Ch::RadialPick => &["Let go of the key", "Click"],
        Ch::Scan => &["By itself", "While you hold the key"],
        Ch::ImportGame => &["Valorant", "CS2", "Apex", "Overwatch 2"],
        Ch::AdsScaling => &["Matches the zoom", "Same as without", "Your own"],
        Ch::AdsInput | Ch::HoldToggle => &["Hold the button", "Press once"],
        Ch::XhOutline | Ch::XhDot => &["On", "Off"],
        Ch::HitMarkers => &["Shield and body", "Body only", "Off"],
        Ch::WindowMode => &["Full screen", "Borderless", "In a window"],
        Ch::Vsync | Ch::LowMag | Ch::DamageNumbers => &["Off", "On"],
        Ch::Overlay => &["Off", "Frame rate", "Frame rate and network", "Everything"],
        Ch::Aa => &["Off", "FXAA", "SMAA", "TAA", "MSAA 4×"],
        Ch::Mix => &["Headphones", "Speakers", "Night"],
        Ch::Ultrawide => &["In the middle", "Full width"],
        Ch::HealthNumbers => &["Show", "Bars only"],
        Ch::Minimap => &["Turns with you", "North stays up"],
        Ch::EnemyNames => &["When you aim at them", "Never"],
        Ch::TeamColours => &["Standard", "Deutan", "Protan", "Tritan"],
        Ch::TextSize => &["Small", "Medium", "Large"],
        _ => &[],
    }
}

/// What a choice shows.
pub fn shown(c: Ch, s: &Settings, ui: &UiState, d: &SettingsData) -> String {
    let i = get_choice(s, ui, d, c);
    if c == Ch::FrameLimit && s.video.frame_limit == FrameLimit::Monitor {
        return "Same as the screen".into();
    }
    let word = words(c).get(i).map(|w| (*w).to_string());
    let word = word
        .or_else(|| {
            choice_labels(ui, d, c, s).get(i).map(|l| if c == Ch::Resolution { l.to_string() } else { sentence(l) })
        })
        .unwrap_or_default();
    if c == Ch::Preset && s.quality_custom(&d.presets) { format!("{word}, changed by you") } else { word }
}

/// The choice after (or before) the one now, past the ones that cannot be picked; at an end it goes round.
pub fn next(c: Ch, by: i32, off: &[usize], s: &Settings, ui: &UiState, d: &SettingsData) -> Option<usize> {
    let n = choice_labels(ui, d, c, s).len() as i32;
    let now = get_choice(s, ui, d, c) as i32;
    (1..n).map(|k| (now + by * k).rem_euclid(n) as usize).find(|i| !off.contains(i))
}

/// A key as the page writes it: "Left Shift", "Wheel down".
pub fn key_words(b: Binding) -> String {
    let l = b.label();
    match l.as_str() {
        "LMB" => "Left mouse".into(),
        "RMB" => "Right mouse".into(),
        "MMB" => "Middle mouse".into(),
        "M4" => "Mouse 4".into(),
        "M5" => "Mouse 5".into(),
        "WHEEL ↑" => "Wheel up".into(),
        "WHEEL ↓" => "Wheel down".into(),
        "PGUP" => "Page up".into(),
        "PGDN" => "Page down".into(),
        "CAPS" => "Caps lock".into(),
        _ if l.starts_with("L-") => format!("Left {}", sentence(&l[2..])),
        _ if l.starts_with("R-") => format!("Right {}", sentence(&l[2..])),
        _ if l.len() > 3 => sentence(&l),
        "TAB" | "INS" | "DEL" | "END" => sentence(&l),
        _ => l,
    }
}

#[cfg(test)]
mod tests {
    use super::super::controls::range;
    use super::super::model::embedded;
    use super::*;

    fn rows(scan: bool) -> Vec<Row> {
        let all = Tab::ALL.into_iter().flat_map(|t| items(t, embedded(), scan));
        all.filter_map(|i| if let Item::Row(r) = i { Some(r) } else { None }).collect()
    }

    /// Every key, and every value there was a control for, has one row.
    #[test]
    fn every_setting_has_one_row() {
        let rows = rows(true);
        let count = |c: Ctl| rows.iter().filter(|r| r.ctl == c).count();
        for a in Action::ALL {
            assert_eq!(count(Ctl::Key(a)), usize::from(!Action::MOVE.contains(&a)), "{a:?}");
        }
        assert_eq!((count(Ctl::Move), count(Ctl::Colour), count(Ctl::Code), count(Ctl::Import)), (1, 1, 1, 1));
        for t in [
            Tg::AutoSprint,
            Tg::ThrowLine,
            Tg::NetGraph,
            Tg::InvertY,
            Tg::Outlines,
            Tg::ContactShadows,
            Tg::Ssr,
            Tg::MotionBlur,
            Tg::Vignette,
            Tg::ShieldHit,
            Tg::Headshot,
            Tg::PlayInBg,
            Tg::ReduceFlashing,
            Tg::ShowMinimap,
        ] {
            assert_eq!(count(Ctl::Toggle(t)), 1, "{t:?}");
        }
        let picks = |c: Ch| rows.iter().filter(|r| matches!(r.ctl, Ctl::Pick(x, _) if x == c)).count();
        for c in Ch::ALL {
            // (the import's game has its own row)
            let own = usize::from(c != Ch::ImportGame);
            assert_eq!(picks(c), own, "{c:?}");
        }
        let nums = |n: Num| count(Ctl::Slide(n)) + count(Ctl::Type(FieldKind::Num(n)));
        let optics = (0..embedded().optic_rows.len()).map(|i| Num::Optic(i as u8));
        for n in Num::PLAIN.into_iter().chain((0..7).map(Num::Vol)).chain(optics) {
            assert_eq!(nums(n), 1, "{n:?}");
            assert!(range(embedded(), n).max > range(embedded(), n).min);
        }
        assert_eq!(count(Ctl::Type(FieldKind::PlayerName)), 1);
    }

    #[test]
    fn a_choice_has_a_word_for_every_option() {
        let (d, ui) = (embedded(), UiState::default());
        for c in Ch::ALL {
            let n = choice_labels(&ui, d, c, &d.defaults).len();
            assert!(words(c).is_empty() || words(c).len() == n, "{c:?}");
        }
        for r in rows(false) {
            assert!(!r.name.is_empty() && r.say.ends_with('.'), "{r:?}");
            assert!(!r.name.contains('—') && !r.say.contains('—'), "{r:?}");
        }
    }

    /// Left and right go round and skip what cannot be picked yet.
    #[test]
    fn a_choice_steps_past_what_is_not_there_yet() {
        let (d, ui) = (embedded(), UiState::default());
        let s = &d.defaults;
        assert_eq!(next(Ch::Slide, 1, &[1], s, &ui, d), None);
        assert_eq!(next(Ch::HitMarkers, -1, &[], s, &ui, d), Some(2));
        assert_eq!(next(Ch::HitMarkers, 1, &[], s, &ui, d), Some(1));
        assert_eq!(shown(Ch::Preset, s, &ui, d), "High, changed by you");
        assert_eq!(shown(Ch::FrameLimit, s, &ui, d), "Same as the screen");
    }

    #[test]
    fn keys_read_as_words() {
        let id = |s: &str| key_words(Binding::from_id(s).unwrap());
        for (b, want) in [
            ("KeyR", "R"),
            ("ShiftLeft", "Left Shift"),
            ("ControlRight", "Right Ctrl"),
            ("MouseLeft", "Left mouse"),
            ("WheelDown", "Wheel down"),
            ("Space", "Space"),
            ("Tab", "Tab"),
            ("F11", "F11"),
            ("Numpad4", "Num 4"),
        ] {
            assert_eq!(id(b), want);
        }
    }
}
