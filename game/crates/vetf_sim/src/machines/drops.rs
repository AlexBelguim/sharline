//! What a destroyed machine leaves (ENEMIES B1, "clean kills pay"): every intact part with salvage drops it; every
//! broken part is scrap; some scrap always; and a kind's extras by chance (a SKITTER's spark coil). Shooting weak
//! points kills faster, shooting the body keeps the good parts.

use super::{KindSpec, PartEffect};
use crate::rng::SplitMix;
use serde::{Deserialize, Serialize};

/// The item id of scrap.
pub const SCRAP: &str = "scrap";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drop {
    pub item: String,
    pub count: u8,
    /// Salvage (an intact part) rather than scrap or an extra.
    pub salvage: bool,
}

/// The drops of a machine of `spec` with `broken` parts, rolled from `seed` (the machine's id: the same wreck always
/// gives the same). Same items are merged; salvage first, then extras, then scrap.
pub fn drops(spec: &KindSpec, broken: u16, seed: u64) -> Vec<Drop> {
    let mut rng = SplitMix::from_parts(&[seed, 0xD20B]);
    let mut out: Vec<Drop> = Vec::new();
    let mut add = |item: &str, count: u8, salvage: bool| {
        if count == 0 {
            return;
        }
        match out.iter_mut().find(|d| d.item == item) {
            Some(d) => d.count = d.count.saturating_add(count),
            None => out.push(Drop { item: item.to_string(), count, salvage }),
        }
    };
    let mut broken_parts = 0u8;
    for (i, p) in spec.parts.iter().enumerate() {
        if broken & (1 << i) != 0 {
            if p.effect != PartEffect::Flip {
                broken_parts += 1;
            }
            continue;
        }
        if let Some((item, n)) = &p.salvage {
            add(item, *n, true);
        }
    }
    for (item, chance) in &spec.extra {
        if rng.next_f32() < *chance {
            add(item, 1, false);
        }
    }
    let (lo, hi) = spec.scrap;
    let base = lo + (rng.next_f32() * (hi.saturating_sub(lo) as f32 + 1.0)).floor().min((hi - lo) as f32) as u8;
    add(SCRAP, base.saturating_add(broken_parts), false);
    out
}

/// A readable line: "SERVO ACTUATOR ×4, SENSOR BAR, SCRAP ×3".
pub fn describe(drops: &[Drop]) -> String {
    drops
        .iter()
        .map(|d| {
            let name = d.item.replace('_', " ").to_uppercase();
            if d.count > 1 { format!("{name} ×{}", d.count) } else { name }
        })
        .collect::<Vec<_>>()
        .join(", ")
}
