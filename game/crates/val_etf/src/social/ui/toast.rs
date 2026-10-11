//! Toasts: friend requests, invites and news, small on the right edge over any screen (the menu, the lobby, the
//! match). A request has ACCEPT / DECLINE and an invite JOIN / DISMISS, clickable wherever the pointer is free; F7
//! opens FRIENDS anywhere, where requests and invites wait after their toast has gone. COMMS shows them itself, so
//! no toast shows while it is open.

use super::Act;
use crate::screens::{Screen, Screens};
use crate::social::data::SocialData;
use crate::social::{Social, SocialCmd, ToastKind};
use crate::ui_kit::*;
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (spawn_layer, refresh).chain().run_if(resource_exists::<UiFonts>));
}

/// The layer the toasts stack in (always there; it takes no clicks itself).
#[derive(Component)]
struct ToastLayer {
    shown: Option<Vec<u64>>,
}

fn spawn_layer(layers: Query<(), With<ToastLayer>>, mut commands: Commands) {
    if !layers.is_empty() {
        return;
    }
    commands.spawn((
        ToastLayer { shown: None },
        // Over every screen and the HUD.
        GlobalZIndex(900),
        Node {
            width: px(400),
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            ..abs(None, Some(32.0), Some(300.0), None)
        },
        Pickable::IGNORE,
    ));
}

fn refresh(
    social: Res<Social>,
    screens: Res<Screens>,
    data: Res<SocialData>,
    fonts: Res<UiFonts>,
    mut layers: Query<(Entity, &mut ToastLayer)>,
    mut commands: Commands,
) {
    let comms_open = screens.iter().any(|s| matches!(s, Screen::Comms(_)));
    let shown: Vec<&crate::social::Toast> =
        if comms_open { Vec::new() } else { social.toasts.iter().rev().take(data.toasts.max_shown).collect() };
    let ids: Vec<u64> = shown.iter().map(|t| t.id).collect();
    let fonts = &*fonts;
    for (e, mut layer) in &mut layers {
        if layer.shown.as_ref() == Some(&ids) {
            continue;
        }
        layer.shown = Some(ids.clone());
        commands.entity(e).despawn_children().with_children(|l| {
            for t in &shown {
                l.spawn(panel_of(
                    PanelKind::Popover,
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(px(16), px(12)),
                        row_gap: px(8),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(
                        |top| {
                            top.spawn(fonts.role_color(TextRole::Micro, t.title.clone(), TEAL));
                            top.spawn(spacer());
                            top.spawn(keycap(fonts, "F7", KeyStyle::Ghost, 16.0));
                            top.spawn(fonts.micro("Friends"));
                        },
                    );
                    p.spawn(fonts.role_color(TextRole::Body, t.body.clone(), TEXT_HI));
                    let buttons: Vec<(&str, BtnKind, SocialCmd)> = match t.kind {
                        ToastKind::Request => vec![
                            ("Accept", BtnKind::Ally, SocialCmd::Accept(t.key)),
                            ("Decline", BtnKind::Normal, SocialCmd::Decline(t.key)),
                        ],
                        ToastKind::Invite => vec![
                            ("Join", BtnKind::Primary, SocialCmd::JoinInvite(t.key)),
                            ("Dismiss", BtnKind::Normal, SocialCmd::DismissInvite(t.key)),
                        ],
                        ToastKind::News => vec![("OK", BtnKind::Normal, SocialCmd::DismissToast(t.id))],
                    };
                    if !buttons.is_empty() {
                        p.spawn(Node { column_gap: px(8), ..default() }).with_children(|row| {
                            for (label, kind, cmd) in buttons {
                                row.spawn((Act::Cmd(cmd), button(fonts, label, kind, BtnSize::Xs)));
                            }
                        });
                    }
                });
            }
        });
    }
}
