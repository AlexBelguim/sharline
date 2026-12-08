//! What bots say, on the client (design/systems/AI_REWORK.md section 6; DIRECTION_LOG 52: readable enemies). The
//! host sends a [`BotCallout`] to the players in earshot; this plays it at the speaker and shows the line for a few
//! seconds, so a player can read what the bots are about to do ("Reloading!", "Going around!").
//!
//! The voices themselves are the audio session's: a callout plays `sounds.ron` `bots/<kind>` (`bots/spotted`,
//! `bots/reloading`, ...) when that sound exists, else a short placeholder blip. The line shows as text either way.

use super::Tuning;
use crate::sound::{Play, Sfx, SoundBank};
use bevy::prelude::*;
use lightyear::prelude::*;
use vetf_net::bots::BotCallout;
use vetf_net::{PlayerId, PlayerInfo, PlayerMove};
use vetf_sim::ai::plan::CalloutKind;

/// How long a line stays on screen (s), how many show at once, and where the voice sits over the speaker's feet (m).
const SHOW_S: f32 = 2.8;
const MOST: usize = 3;
const MOUTH_M: f32 = 1.6;
/// The placeholder blip until the voices are recorded.
const BLIP: &str = "ui/hover";

/// The lines on screen: seconds left, text.
#[derive(Resource, Default)]
struct Lines(Vec<(f32, String)>);

#[derive(Component)]
struct CalloutText;

pub(super) fn build(app: &mut App) {
    app.init_resource::<Lines>()
        .add_systems(Startup, spawn_text)
        .add_systems(Update, hear.run_if(resource_exists::<SoundBank>))
        .add_systems(Update, show.after(hear));
}

fn spawn_text(mut commands: Commands) {
    commands.spawn((
        CalloutText,
        Text::new(""),
        TextColor(Color::srgba(0.95, 0.9, 0.75, 0.9)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(3.0),
            bottom: Val::Percent(30.0),
            ..default()
        },
    ));
}

/// The sound id of a kind of line (`sounds.ron`, when the audio session adds it).
fn sound_id(kind: CalloutKind) -> &'static str {
    match kind {
        CalloutKind::Spotted => "bots/spotted",
        CalloutKind::Heard => "bots/heard",
        CalloutKind::Reloading => "bots/reloading",
        CalloutKind::Hurt => "bots/hurt",
        CalloutKind::Pushing => "bots/pushing",
        CalloutKind::Flanking => "bots/flanking",
        CalloutKind::Grenade => "bots/grenade",
        CalloutKind::Throwing => "bots/throwing",
        CalloutKind::Lost => "bots/lost",
        CalloutKind::Down => "bots/down",
        CalloutKind::Healing => "bots/healing",
    }
}

fn hear(
    mut rx: Query<&mut MessageReceiver<BotCallout>, With<Client>>,
    tuning: Res<Tuning>,
    players: Query<(&PlayerId, &PlayerInfo, &PlayerMove)>,
    mut lines: ResMut<Lines>,
    mut sfx: Sfx,
) {
    for mut r in &mut rx {
        for c in r.receive() {
            let Some(kind) = c.kind() else { continue };
            let Some(text) = tuning.0.line(kind, c.line) else { continue };
            let speaker = players.iter().find(|(id, ..)| id.0 == c.from);
            let name = speaker.map_or("BOT", |(_, info, _)| info.name.as_str());
            lines.0.push((SHOW_S, format!("{name}: {text}")));
            if lines.0.len() > MOST {
                lines.0.remove(0);
            }
            let at = speaker.map(|(_, _, mv)| mv.0.pos + Vec3::Y * MOUTH_M);
            let id = sound_id(kind);
            let known = sfx.data().sounds.contains_key(id);
            // The blip's pitch tells the kinds apart a little until there are voices.
            let pitch = if known { 1.0 } else { 0.8 + 0.05 * kind.index() as f32 };
            sfx.play(Play::new(if known { id } else { BLIP }).at(at).pitch(pitch));
        }
    }
}

fn show(time: Res<Time>, mut lines: ResMut<Lines>, mut text: Query<&mut Text, With<CalloutText>>) {
    if lines.0.is_empty() && text.iter().all(|t| t.0.is_empty()) {
        return;
    }
    let dt = time.delta_secs();
    lines.0.retain_mut(|(left, _)| {
        *left -= dt;
        *left > 0.0
    });
    let joined = lines.0.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>().join("\n");
    for mut t in &mut text {
        if t.0 != joined {
            t.0 = joined.clone();
        }
    }
}
