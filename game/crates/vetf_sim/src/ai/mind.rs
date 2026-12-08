//! Step 1's decision table (ENEMIES A7, before the utility mind of step 2): from what the agent knows, the one thing it
//! does this tick. Pure and table-tested.

use glam::Vec3;

/// What a bot does this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Act {
    /// A known enemy in sight and in range: aim, shoot, strafe.
    Fight { target: u64 },
    /// Its target just went behind cover its bullets pierce: keep shooting at where it was last seen, briefly.
    Suppress { target: u64, at: Vec3 },
    /// Empty magazine (or a calm top-up), nobody to shoot.
    Reload,
    /// Something to look at it cannot see well: a sound, a half-spotted shape, where an enemy was last seen, a hit from
    /// behind. It turns toward it, holding fire.
    Turn { to: Vec3 },
    /// Nothing going on: look around.
    #[default]
    Look,
}

/// The facts the table reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Situation {
    /// The enemy it can fight now (known, in sight, within the gun's range).
    pub target: Option<u64>,
    /// Its last target went out of sight within `wallbang_s` behind cover its bullets pierce: where to shoot.
    pub wallbang: Option<(u64, Vec3)>,
    /// A spot worth turning to (see [`Act::Turn`]).
    pub lead: Option<Vec3>,
    /// The magazine in the gun is empty.
    pub empty: bool,
    /// Another magazine holds rounds (a reload would do something).
    pub can_reload: bool,
    /// The share of a full magazine left in the gun.
    pub mag_frac: f32,
    /// Below this share it tops up when calm.
    pub calm_reload_frac: f32,
}

/// The table: fight, else suppress, else reload an empty gun, else turn to a lead, else top up, else look around.
pub fn decide(s: &Situation) -> Act {
    if let Some(target) = s.target {
        return Act::Fight { target };
    }
    if let Some((target, at)) = s.wallbang.filter(|_| !s.empty) {
        return Act::Suppress { target, at };
    }
    if s.empty && s.can_reload {
        return Act::Reload;
    }
    if let Some(to) = s.lead {
        return Act::Turn { to };
    }
    if s.can_reload && s.mag_frac < s.calm_reload_frac {
        return Act::Reload;
    }
    Act::Look
}
