//! The FRAME row (frames, DIRECTION_LOG 24): a header, one card per frame players may pick (its name, passive and
//! ultimate) and the picked frame's description. It is a self-contained loadout row any screen can host: the Loadout
//! screen today (`loadout/view.rs`'s FRAME section), the ship console's LOADOUT tab later. The host screen says what a
//! click on a card does by the bundle it gives each card ([`frame_row`]'s `card`), so the row knows nothing of its
//! screen's actions.

use crate::ui_kit::*;
use bevy::prelude::*;
use vetf_sim::GameData;
use vetf_sim::frame::FrameSpec;

/// What a frame card's lines say: its passive and its ultimate ("NO PASSIVE · NO ULTIMATE" for STANDARD). A frame
/// whose gimmick is still to come says so in the passive's place (REARVIEW: "VISION SKILL: LATER", `skill_note`).
pub fn card_lines(f: &FrameSpec) -> (String, String) {
    let passive = match (&f.passive, &f.skill_note) {
        (Some(p), _) => format!("PASSIVE: {}", p.label()),
        (None, Some(note)) => note.clone(),
        (None, None) => "NO PASSIVE".to_string(),
    };
    let ult = match &f.ultimate {
        Some(u) if u.kind.has_effect() => format!("ULTIMATE: {}", u.kind.label()),
        Some(_) => "ULTIMATE: NOT YET".to_string(),
        None => "NO ULTIMATE".to_string(),
    };
    (passive, ult)
}

/// The frames the row shows: the ones players may pick, with their index in `frames.ron` (a host screen's action
/// names the frame by it).
pub fn row_frames(data: &GameData) -> impl Iterator<Item = (usize, &FrameSpec)> {
    data.frames.frames.iter().enumerate().filter(|(_, f)| !f.hidden)
}

/// Spawn the FRAME row into `p`: `picked` is the frame id the loadout wears; `card(i, frame)` is the host screen's
/// bundle for the card of frame `i` (its click action and focus marker; the row adds the button, look and layout).
pub fn frame_row<B: Bundle>(
    p: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    data: &GameData,
    picked: &str,
    card: impl Fn(usize, &FrameSpec) -> B,
) {
    let picked = data.frames.offered_or_default(picked);
    p.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Baseline,
            margin: UiRect::bottom(px(10)),
            ..default()
        },
        children![
            fonts.role(TextRole::H2, "FRAME"),
            fonts.role(TextRole::Micro, "THE BODY · ITS PASSIVE AND ULTIMATE")
        ],
    ));
    p.spawn(Node { height: px(64), column_gap: px(6), ..default() }).with_children(|row| {
        for (i, f) in row_frames(data) {
            let on = f.id == picked;
            let looks = Looks::new(
                Look::new(W03, white_on(0.16, 0.03), TEXT_MID),
                Look::new(W06, white_on(0.32, 0.06), TEXT_MID),
                Look::new(translucent(TEAL, 0.08), TEAL, TEXT_HI),
            );
            let (passive, ult) = card_lines(f);
            row.spawn((
                Button,
                card(i, f),
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(px(12), px(6)),
                    border: UiRect::all(px(if on { 2.0 } else { 1.0 })),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(if on { looks.on.bg } else { looks.idle.bg }),
                BorderColor::all(if on { TEAL } else { looks.idle.border }),
                looks,
                Active(on),
            ))
            .with_children(|b| {
                b.spawn((
                    fonts.role_color(TextRole::SlotValue, &f.name, if on { TEXT_HI } else { TEXT }),
                    TextLayout::no_wrap(),
                ));
                b.spawn((fonts.role(TextRole::Micro, passive), TextLayout::no_wrap()));
                b.spawn((fonts.role(TextRole::Micro, ult), TextLayout::no_wrap()));
            });
        }
    });
    if let Some(f) = data.frames.get(picked) {
        p.spawn((fonts.role(TextRole::Desc, &f.description), Node { margin: UiRect::top(px(8)), ..default() }));
        // A one-handed frame (SCRAP CLAW) says what it does to the guns: the gun tabs offer only those it can hold.
        if let Some(rule) = f.gun_rule() {
            p.spawn((fonts.role_color(TextRole::Desc, rule, WARN), Node { margin: UiRect::top(px(4)), ..default() }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row shows the frames players may pick (HOVER waits for its art; WORKFRAME and SCRAP CLAW follow it in
    /// `frames.ron`), and each card names its passive and ultimate.
    #[test]
    fn the_row_shows_the_offered_frames_with_their_kit() {
        let d = GameData::embedded();
        let shown: Vec<(usize, &str)> = row_frames(&d).map(|(i, f)| (i, f.id.as_str())).collect();
        assert_eq!(shown, [(0, "standard"), (1, "rearview"), (3, "workframe"), (4, "android"), (5, "scrap_claw")]);
        assert_eq!(card_lines(d.frame("workframe")), ("NO PASSIVE".into(), "NO ULTIMATE".into()));
        assert_eq!(card_lines(d.frame("standard")), ("NO PASSIVE".into(), "NO ULTIMATE".into()));
        let (passive, ult) = card_lines(d.frame("rearview"));
        assert_eq!(passive, "VISION SKILL: LATER", "its mirror is gone (DIRECTION_LOG 42)");
        assert_eq!(ult, "ULTIMATE: NOT YET", "the placeholder says so");
        assert_eq!(card_lines(d.frame("scrap_claw")), ("PASSIVE: CRANE CLAW".into(), "NO ULTIMATE".into()));
    }
}
