//! The loadout being edited on the Loadout screen, its rules and its derived numbers. Engine-free, so it
//! is tested on its own: attachments per slot, the contiguous magazine list (1..=6, slot 1 in the gun,
//! slot index = reload-wheel position), the custom halo, the points and the weapon stats.
//!
//! Team deathmatch and free-for-all sell picks instead ([`Draft::fixed`], `rules.ron` `deathmatch_loadout`):
//! the gun and its parts (the magazine type among them), ONE armor tier and ONE ammo type for all six
//! magazines. The draft is shaped to them when it opens, exactly as the host shapes what it receives, so a
//! loadout saved by an older build opens as its nearest picks.
//!
//! Weapon slots (DESIGN_DELTAS.md section 63): besides the PRIMARY a loadout may carry PRIMARY 2 and a SIDEARM, as the
//! mode allows (`rules.ron` `weapon_slots`). The gun tabs and the attachment cards edit one slot at a time
//! ([`Draft::editing`]); the magazines and the ammo stay the PRIMARY's (the extra guns load the loadout's ammo).
//!
//! The frame decides which guns a slot takes ([`vetf_sim::frame::FrameSpec::check_gun`], as the host checks them): a
//! one-handed frame (SCRAP CLAW) takes pistols and hand cannons only, in every slot. Picking it with a two-handed gun
//! puts its own one-handed gun in the PRIMARY and empties PRIMARY 2 ([`Draft::set_frame`]); a two-handed frame picked
//! with a pistol in the PRIMARY gets the default loadout's gun back.

use std::collections::BTreeMap;
use vetf_net::{GunChoice, LoadoutChoice, MatchMode};
use vetf_sim::GameData;
use vetf_sim::Zone;
use vetf_sim::ZoneTable;
use vetf_sim::data::{
    AmmoChoice, AmmoKind, AttachmentCategory, AttachmentSpec, CoreRules, DeathmatchLoadout, SlotRule, VariantLoadout,
    WeaponSpec, Zoom,
};
use vetf_sim::gear::{GearCost, HaloChoice, gear_cost, kit_arms_cost, kit_cost};
use vetf_sim::weapon::{MAX_MAGS, WeaponSlot};

/// The edit in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    pub agent: String,
    /// The frame (the body, `frames.ron`): one players may pick (an unknown or hidden one opens as the default).
    pub frame: String,
    pub weapon: String,
    /// Chosen attachment ids per weapon id: the current weapon's set is the loadout's, the others are what
    /// each gun had last (a weapon tab brings its set back).
    pub parts: BTreeMap<String, Vec<String>>,
    /// Magazines in slot order: 1..=6, no gaps.
    pub mags: Vec<AmmoChoice>,
    /// The halo: HALO CORES per body part (DIRECTION_LOG 41).
    pub halo: HaloChoice,
    /// Each part's last core count above 0 (a re-checked arc gets it back).
    pub last_cores: ZoneTable<u8>,
    /// How cores make tiers (`armor.ron` sockets and cores per tier).
    pub core_rules: CoreRules,
    /// The picks and points of team deathmatch and free-for-all: one armor tier (whole tiers of cores), and
    /// six magazines with one ammo type. None in the gun range (cores per part, ammo per magazine).
    pub fixed: Option<DeathmatchLoadout>,
    /// A variant's own loadout that lets players choose some slots (SKYSHOT: the Warden's optic): only these slots
    /// can change; the gun and everything else are the variant's. None: the full screen.
    pub locked: Option<Vec<AttachmentCategory>>,
    /// The extra guns (weapon slots round): PRIMARY 2 and the SIDEARM, None = that slot is empty. Their parts live
    /// in `parts` like every gun's (the same gun in two slots wears the same parts).
    pub primary2: Option<String>,
    pub sidearm: Option<String>,
    /// The slots this mode carries besides the PRIMARY ([`Draft::for_mode`]); a slot it does not carry keeps its
    /// gun in the saved loadout, but the screen does not show it and the points do not count it.
    pub slots: SlotRule,
    /// The slot the gun tabs and the attachment cards edit (the PRIMARY when the screen opens).
    pub editing: WeaponSlot,
    /// The frame carries no guns (SCRAP CLAW, DIRECTION_LOG 34): the screen shows the claw instead of the gun slots,
    /// and the points count the halo only. Follows the frame.
    pub melee_only: bool,
}

/// Why CONFIRM is off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    OverBudget {
        used: u32,
        budget: u32,
    },
    /// An arc above its loadout cap.
    TierCap,
    /// A magazine the gun cannot load (or NPC-only ammo).
    Ammo,
    /// No magazine at all (slot 1 must hold one).
    NoMag,
    /// A gun the frame cannot hold (a two-handed gun on a one-handed frame): [`vetf_sim::frame::FrameSpec::gun_rule`]
    /// says why.
    OneHanded,
}

impl Draft {
    /// Open a loadout for editing (unknown, hidden or misfit ids are cleaned up; `remembered` = other guns' sets),
    /// shaped to the picks of team deathmatch and free-for-all when `fixed` ([`LoadoutChoice::shaped`]).
    pub fn from_choice(
        c: &LoadoutChoice,
        remembered: &BTreeMap<String, Vec<String>>,
        data: &GameData,
        fixed: Option<DeathmatchLoadout>,
    ) -> Self {
        let c = &c.shaped(fixed.as_ref(), &data.armor);
        let frame = data.frames.offered_or_default(&c.frame).to_string();
        let body = data.frame(&frame);
        // An unknown or hidden gun (the SK-9 Skink, out for now), or one the frame does not take as its PRIMARY, opens
        // as the frame's own gun (SCRAP CLAW's) or the default gun.
        let weapon = match data.offered_weapon(&c.weapon).filter(|w| body.fits(WeaponSlot::Primary, w)) {
            Some(w) => w.id.clone(),
            None => primary_for(data, body).to_string(),
        };
        // The extra guns: offered ones the frame takes in their slot (else the slot opens empty).
        let arm = |g: &Option<GunChoice>, slot: WeaponSlot| {
            g.as_ref().filter(|g| data.offered_weapon(&g.weapon).is_some_and(|w| body.fits(slot, w))).cloned()
        };
        let (primary2, sidearm) = (arm(&c.primary2, WeaponSlot::Primary2), arm(&c.sidearm, WeaponSlot::Sidearm));
        let mut parts = BTreeMap::new();
        for w in &data.weapons.weapons {
            let extra = [&primary2, &sidearm].into_iter().flatten().find(|g| g.weapon == w.id);
            let wanted = if w.id == weapon {
                Some(c.attachments.clone())
            } else if let Some(g) = extra {
                Some(g.attachments.clone())
            } else {
                remembered.get(&w.id).cloned()
            };
            parts.insert(w.id.clone(), normalize_parts(data, &w.id, wanted.as_deref()));
        }
        let spec = data.weapon(&weapon).expect("checked above");
        let mut mags: Vec<AmmoChoice> = c.mags.iter().take(MAX_MAGS).copied().collect();
        for m in &mut mags {
            if !ammo_ok(data, spec, *m) {
                *m = AmmoChoice::STANDARD;
            }
        }
        if mags.is_empty() {
            mags.push(AmmoChoice::STANDARD);
        }
        let halo = c.halo.capped(data.armor.loadout_tier_caps, &data.armor);
        let last_cores = halo.cores.map(|_, c| (*c).max(1));
        // The deathmatch modes' slots until the screen says which mode it is in (`for_mode`), else the gun range's.
        let rules = &data.rules.weapon_slots;
        let slots = if fixed.is_some() { rules.tdm } else { rules.range };
        Self {
            agent: c.agent.clone(),
            frame,
            weapon,
            parts,
            mags,
            halo,
            last_cores,
            core_rules: data.armor.core_rules(),
            fixed,
            locked: None,
            primary2: primary2.map(|g| g.weapon),
            sidearm: sidearm.map(|g| g.weapon),
            slots,
            editing: WeaponSlot::Primary,
            melee_only: body.melee_only(),
        }
    }

    /// The weapon slots `mode` carries (`rules.ron` `weapon_slots`).
    pub fn for_mode(self, data: &GameData, mode: MatchMode) -> Self {
        self.with_slots(data.rules.weapon_slots.get(mode))
    }

    /// These weapon slots (back to editing the PRIMARY when the edited slot is not among them).
    pub fn with_slots(mut self, slots: SlotRule) -> Self {
        self.slots = slots;
        if !self.carries(self.editing) {
            self.editing = WeaponSlot::Primary;
        }
        self
    }

    /// The Loadout screen in a variant whose own loadout lets players choose some slots (SKYSHOT: the Warden's
    /// optic): the variant's gun and parts, with the player's last picks for that gun (`remembered`) in the slots it
    /// lets them choose. Nothing else can change ([`Draft::set_part`] refuses other slots, the gun stays).
    pub fn for_variant(
        fixed: &VariantLoadout,
        remembered: &BTreeMap<String, Vec<String>>,
        data: &GameData,
        agent: &str,
    ) -> Self {
        let picked = remembered.get(&fixed.weapon).cloned().unwrap_or_default();
        let c = LoadoutChoice {
            weapon: fixed.weapon.clone(),
            mags: vec![AmmoChoice::STANDARD],
            attachments: fixed.attachments_with(data, &picked),
            halo: HaloChoice::default(),
            agent: agent.into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        Self { locked: Some(fixed.choose.clone()), ..Self::from_choice(&c, remembered, data, None) }
    }

    /// The same draft on frame `id` (one players may pick; else the default): a variant's own loadout keeps the
    /// player's frame, since a variant fixes the guns, not the body.
    pub fn with_frame(mut self, id: &str, data: &GameData) -> Self {
        self.set_frame(id, data);
        self
    }

    /// Pick frame `id` (the FRAME row). False when it is not one players may pick, already the pick, or one that
    /// cannot hold the gun of a variant's own loadout (whose gun is fixed: SKYSHOT's Warden and SCRAP CLAW). The guns
    /// follow the frame ([`Draft::fit_guns`]): SCRAP CLAW picked with a rifle gets its own one-handed gun.
    pub fn set_frame(&mut self, id: &str, data: &GameData) -> bool {
        let Some(f) = data.frames.offered(id) else { return false };
        let fixed_gun = self.locked.is_some() && data.weapon(&self.weapon).is_some_and(|w| !f.holds(w));
        if self.frame == id || fixed_gun {
            return false;
        }
        self.frame = id.to_string();
        self.melee_only = f.melee_only();
        self.editing = WeaponSlot::Primary;
        self.fit_guns(data);
        true
    }

    /// Each gun in a slot its frame takes it in, as the host checks them: a PRIMARY the frame cannot take becomes the
    /// frame's own one-handed gun (SCRAP CLAW's Mastiff), or for a two-handed frame the default loadout's gun; a
    /// PRIMARY 2 or SIDEARM it cannot take is emptied. Returns the magazine slots (0-based) whose ammo the new PRIMARY
    /// cannot load (now STANDARD).
    fn fit_guns(&mut self, data: &GameData) -> Vec<usize> {
        let body = data.frame(&self.frame);
        let fits = |slot: WeaponSlot, id: &str| data.weapon(id).is_some_and(|w| body.fits(slot, w));
        if self.primary2.as_deref().is_some_and(|g| !fits(WeaponSlot::Primary2, g)) {
            self.primary2 = None;
        }
        if self.sidearm.as_deref().is_some_and(|g| !fits(WeaponSlot::Sidearm, g)) {
            self.sidearm = None;
        }
        if fits(WeaponSlot::Primary, &self.weapon) {
            return Vec::new();
        }
        let id = primary_for(data, body).to_string();
        self.set_primary(&id, data)
    }

    /// The guns the gun tabs offer for the edited slot: the offered guns its frame takes there (two hands: main guns
    /// in the PRIMARY and PRIMARY 2, sidearms in the SIDEARM; SCRAP CLAW: pistols and hand cannons in every slot),
    /// with their index in `weapons.ron`.
    pub fn tab_guns<'a>(&self, data: &'a GameData) -> Vec<(usize, &'a WeaponSpec)> {
        let body = data.frame(&self.frame);
        data.offered_weapons().filter(|(_, w)| body.fits(self.editing, w)).collect()
    }

    /// Slot `cat` can change: every slot, or in a variant only the ones it lets players choose.
    pub fn can_pick(&self, cat: AttachmentCategory) -> bool {
        self.locked.as_ref().is_none_or(|l| l.contains(&cat))
    }

    // ------------------------------------------------------------------------------------------ weapon slots

    /// The mode carries this slot (the PRIMARY always).
    pub fn carries(&self, slot: WeaponSlot) -> bool {
        match slot {
            WeaponSlot::Primary => true,
            WeaponSlot::Primary2 => self.slots.primary2,
            WeaponSlot::Sidearm => self.slots.sidearm,
        }
    }

    /// The slots the screen switches between (none in a variant's own loadout, which has one gun, nor on a melee-only
    /// frame, which carries none).
    pub fn edit_slots(&self) -> Vec<WeaponSlot> {
        if self.locked.is_some() || self.melee_only {
            return Vec::new();
        }
        WeaponSlot::ALL.into_iter().filter(|s| self.carries(*s)).collect()
    }

    /// Edit another slot. False when the mode does not carry it (or in a variant's own loadout).
    pub fn set_editing(&mut self, slot: WeaponSlot) -> bool {
        if !self.edit_slots().contains(&slot) {
            return false;
        }
        self.editing = slot;
        true
    }

    /// The gun in a slot (None: an empty PRIMARY 2 or SIDEARM).
    pub fn slot_gun(&self, slot: WeaponSlot) -> Option<&str> {
        match slot {
            WeaponSlot::Primary => Some(&self.weapon),
            WeaponSlot::Primary2 => self.primary2.as_deref(),
            WeaponSlot::Sidearm => self.sidearm.as_deref(),
        }
    }

    /// The gun being edited: its id, or "" for an empty slot (no tab, part or model has that id).
    pub fn gun(&self) -> &str {
        self.slot_gun(self.editing).unwrap_or("")
    }

    /// The gun being edited (None: an empty slot).
    pub fn gun_spec<'a>(&self, data: &'a GameData) -> Option<&'a WeaponSpec> {
        data.weapon(self.gun())
    }

    /// Magazines the edited gun carries in a mode with picks: the kit's for the PRIMARY, the slot's own count
    /// (`rules.ron` `weapon_slots`) for the others.
    pub fn slot_mags(&self, data: &GameData, kit_mags: u8) -> u8 {
        let rules = &data.rules.weapon_slots;
        match self.editing {
            WeaponSlot::Primary => kit_mags,
            WeaponSlot::Primary2 => rules.primary2_mags,
            WeaponSlot::Sidearm => rules.sidearm_mags,
        }
    }

    /// NONE on an extra slot: leave it empty. False for the PRIMARY (always carried) or an empty slot.
    pub fn clear_slot(&mut self) -> bool {
        let slot = match self.editing {
            WeaponSlot::Primary => return false,
            WeaponSlot::Primary2 => &mut self.primary2,
            WeaponSlot::Sidearm => &mut self.sidearm,
        };
        slot.take().is_some()
    }

    /// The loadout to send to the host.
    pub fn choice(&self) -> LoadoutChoice {
        LoadoutChoice {
            weapon: self.weapon.clone(),
            mags: self.mags.clone(),
            attachments: self.parts.get(&self.weapon).cloned().unwrap_or_default(),
            halo: self.halo,
            agent: self.agent.clone(),
            primary2: self.arm_choice(&self.primary2),
            sidearm: self.arm_choice(&self.sidearm),
            frame: self.frame.clone(),
        }
    }

    fn arm_choice(&self, id: &Option<String>) -> Option<GunChoice> {
        let id = id.as_ref()?;
        Some(GunChoice { weapon: id.clone(), attachments: self.parts.get(id).cloned().unwrap_or_default() })
    }

    /// The PRIMARY (its magazines and ammo are the loadout's).
    pub fn spec<'a>(&self, data: &'a GameData) -> &'a WeaponSpec {
        data.weapon(&self.weapon).unwrap_or(&data.weapons.weapons[0])
    }

    // ------------------------------------------------------------------------------------------ attachments

    /// The part in a slot of the gun being edited (None = empty, or no part fits).
    pub fn equipped<'a>(&self, cat: AttachmentCategory, data: &'a GameData) -> Option<&'a AttachmentSpec> {
        self.parts.get(self.gun())?.iter().filter_map(|id| data.attachment(id)).find(|a| a.cat == cat)
    }

    /// Every equipped part of the current gun.
    pub fn equipped_all<'a>(&self, data: &'a GameData) -> Vec<&'a AttachmentSpec> {
        AttachmentCategory::ALL.iter().filter_map(|c| self.equipped(*c, data)).collect()
    }

    /// Equip `id` in its slot, or empty the slot (`None`; only optional slots can be empty).
    pub fn set_part(&mut self, cat: AttachmentCategory, id: Option<&str>, data: &GameData) {
        let gun = self.gun().to_string();
        if !self.can_pick(cat) || gun.is_empty() {
            return;
        }
        let list = self.parts.entry(gun.clone()).or_default();
        list.retain(|p| data.attachment(p).is_none_or(|a| a.cat != cat));
        if let Some(id) = id
            && data.attachment(id).is_some_and(|a| a.cat == cat && a.fits.contains(&gun))
        {
            list.push(id.to_string());
        }
        let normalized = normalize_parts(data, &gun, Some(list));
        *list = normalized;
    }

    /// R on a slot: back to the gun's default part (or empty for an optional slot without one).
    pub fn reset_part(&mut self, cat: AttachmentCategory, data: &GameData) {
        let def = default_part(data, self.gun(), cat).map(|a| a.id.clone());
        self.set_part(cat, def.as_deref(), data);
    }

    /// Load a gun preset into the edited slot (INVENTORY.md section 12): its gun (when the slot takes that kind of
    /// gun) and all its parts at once. False when nothing can change: a variant's own loadout, an empty slot that
    /// cannot take the gun, or a gun of another slot kind.
    pub fn apply_gun_preset(&mut self, weapon: &str, parts: &[String], data: &GameData) -> bool {
        if self.locked.is_some() {
            return false;
        }
        if self.gun() != weapon {
            self.switch_weapon(weapon, data);
            if self.gun() != weapon {
                return false;
            }
        }
        self.parts.insert(weapon.to_string(), normalize_parts(data, weapon, Some(parts)));
        true
    }

    /// The edited gun's parts as saved (normalised; empty for an empty slot).
    pub fn gun_parts(&self) -> Vec<String> {
        self.parts.get(self.gun()).cloned().unwrap_or_default()
    }

    /// The parts of the gun in `slot` (empty for an empty slot).
    pub fn slot_parts(&self, slot: WeaponSlot) -> Vec<String> {
        self.slot_gun(slot).and_then(|g| self.parts.get(g)).cloned().unwrap_or_default()
    }

    /// Switch the edited slot's gun (not to a hidden one, nor to one the frame does not take in that slot: a gun of
    /// another kind of slot, or a two-handed gun on SCRAP CLAW). Its attachments come back as it had them last (or its
    /// defaults); for the PRIMARY, magazines it cannot load turn to STANDARD. Returns the magazine slots (0-based) that
    /// changed, for the warning flash.
    pub fn switch_weapon(&mut self, id: &str, data: &GameData) -> Vec<usize> {
        let body = data.frame(&self.frame);
        if self.locked.is_some() || !data.offered_weapon(id).is_some_and(|w| body.fits(self.editing, w)) {
            return Vec::new();
        }
        if !self.parts.contains_key(id) {
            self.parts.insert(id.to_string(), normalize_parts(data, id, None));
        }
        match self.editing {
            WeaponSlot::Primary => return self.set_primary(id, data),
            WeaponSlot::Primary2 => self.primary2 = Some(id.to_string()),
            WeaponSlot::Sidearm => self.sidearm = Some(id.to_string()),
        }
        Vec::new()
    }

    /// Put gun `id` in the PRIMARY (its parts as it had them last, or its defaults); magazines it cannot load turn to
    /// STANDARD. Returns those magazine slots (0-based).
    fn set_primary(&mut self, id: &str, data: &GameData) -> Vec<usize> {
        let Some(spec) = data.weapon(id) else { return Vec::new() };
        if !self.parts.contains_key(id) {
            self.parts.insert(id.to_string(), normalize_parts(data, id, None));
        }
        self.weapon = id.to_string();
        let mut changed = Vec::new();
        for (i, m) in self.mags.iter_mut().enumerate() {
            if !ammo_ok(data, spec, *m) {
                *m = AmmoChoice::STANDARD;
                changed.push(i);
            }
        }
        changed
    }

    // ------------------------------------------------------------------------------------------ magazines

    /// Load `slot` (0-based) with `ammo`. The first empty slot adds a magazine; slots past it do nothing.
    pub fn set_mag(&mut self, slot: usize, ammo: AmmoChoice) -> bool {
        if slot < self.mags.len() {
            self.mags[slot] = ammo;
            true
        } else if slot == self.mags.len() && slot < MAX_MAGS {
            self.mags.push(ammo);
            true
        } else {
            false
        }
    }

    /// Remove the last magazine (only the last can go, so the list never has a gap; slot 1 always stays).
    pub fn remove_last_mag(&mut self) -> bool {
        if self.mags.len() > 1 {
            self.mags.pop();
            true
        } else {
            false
        }
    }

    /// Swap two loaded magazines' ammo (the slot numbers stay with the positions).
    pub fn swap_mags(&mut self, a: usize, b: usize) -> bool {
        if a != b && a < self.mags.len() && b < self.mags.len() {
            self.mags.swap(a, b);
            true
        } else {
            false
        }
    }

    /// The slot that shows "+ ADD MAG" (None with six magazines).
    pub fn add_slot(&self) -> Option<usize> {
        (self.mags.len() < MAX_MAGS).then_some(self.mags.len())
    }

    /// The one ammo type of a team deathmatch or free-for-all draft (every magazine's; slot 1's in the gun
    /// range).
    pub fn ammo(&self) -> AmmoChoice {
        self.mags.first().copied().unwrap_or(AmmoChoice::STANDARD)
    }

    /// Load every magazine with `ammo` (the one ammo type of team deathmatch and free-for-all). False when the
    /// gun cannot load it.
    pub fn set_ammo(&mut self, ammo: AmmoChoice, data: &GameData) -> bool {
        if !ammo_ok(data, self.spec(data), ammo) {
            return false;
        }
        self.mags.iter_mut().for_each(|m| *m = ammo);
        true
    }

    /// Ammo rows of the picker for this gun: type x tier, players' ammo only, in data order.
    pub fn ammo_options(&self, data: &GameData) -> Vec<AmmoChoice> {
        let spec = self.spec(data);
        let mut out = Vec::new();
        for (kind, ty) in &data.ammo.types {
            for tier in 1..=ty.tiers.len() as u8 {
                let c = AmmoChoice { kind: *kind, tier };
                if ammo_ok(data, spec, c) {
                    out.push(c);
                }
            }
        }
        // Standard first, then the rest in data order (BTreeMap order puts Standard first already).
        out.sort_by_key(|c| (c.kind != AmmoKind::Standard, kind_order(c.kind), c.tier));
        out
    }

    // ------------------------------------------------------------------------------------------ halo

    /// Each part's tier.
    pub fn tiers(&self) -> ZoneTable<u8> {
        self.core_rules.tiers_of(&self.halo.cores)
    }

    /// The most cores a loadout may put on part `z` (its tier cap in cores).
    pub fn max_cores(&self, z: Zone, caps: ZoneTable<u8>) -> u8 {
        self.core_rules.cores_for_tier(z, caps[z])
    }

    /// Check or uncheck a part: off empties it, on brings back its last cores (1 the first time).
    pub fn toggle_arc(&mut self, z: Zone, caps: ZoneTable<u8>) {
        if self.halo.cores[z] > 0 {
            self.last_cores[z] = self.halo.cores[z];
            self.halo.cores[z] = 0;
        } else {
            let max = self.max_cores(z, caps);
            self.halo.cores[z] = self.last_cores[z].clamp(1, max.max(1)).min(max);
        }
    }

    /// Set one part's cores; false (and nothing changes) above its cap.
    pub fn set_cores(&mut self, z: Zone, cores: u8, caps: ZoneTable<u8>) -> bool {
        if cores > self.max_cores(z, caps) {
            return false;
        }
        self.halo.cores[z] = cores;
        if cores > 0 {
            self.last_cores[z] = cores;
        }
        true
    }

    /// Shift+click: every covered part to whole tier `tier` (each within its cap).
    pub fn set_tier_all(&mut self, tier: u8, caps: ZoneTable<u8>) {
        for z in Zone::ALL {
            if self.halo.cores[z] > 0 {
                let c = self.core_rules.cores_for_tier(z, tier.min(caps[z]).max(1));
                self.halo.cores[z] = c;
                self.last_cores[z] = c;
            }
        }
    }

    // ------------------------------------------------------------------------------------------ picks

    /// The armor tier (1-based) of a team deathmatch or free-for-all draft: the tier its halo is (a draft
    /// always holds one), else the one it makes. None in the gun range.
    pub fn armor_tier(&self) -> Option<u8> {
        let kit = self.fixed.as_ref()?;
        let tiers = self.tiers();
        Some(kit.tier_of(tiers).unwrap_or_else(|| kit.tier_for(tiers)))
    }

    /// Wear armor tier `tier` (team deathmatch, free-for-all). False in the gun range or for a tier that
    /// does not exist.
    pub fn set_armor_tier(&mut self, tier: u8) -> bool {
        let Some(kit) = &self.fixed else { return false };
        if kit.armor_tier(tier).is_none() {
            return false;
        }
        let tiers = kit.armor_tier(tier).map_or(ZoneTable::splat(0), |a| a.tiers);
        self.halo = HaloChoice::new(self.core_rules.cores_for_tiers(&tiers));
        true
    }

    /// The magazine type: the gun's part in its magazine slot.
    #[cfg(test)]
    pub fn mag_type<'a>(&self, data: &'a GameData) -> Option<&'a AttachmentSpec> {
        self.equipped(AttachmentCategory::Mag, data)
    }

    /// The magazine types this gun takes, in data order (the standard one first): the MAG slot's popover.
    #[cfg(test)]
    pub fn mag_options<'a>(&self, data: &'a GameData) -> Vec<&'a AttachmentSpec> {
        parts_for(data, self.gun(), AttachmentCategory::Mag)
    }

    /// Team deathmatch and free-for-all: the points of part `id` (None: an empty slot). A magazine type
    /// (`mag_points`), an optic (`optic_points`: the variable 1-3x), a tiered part (`tier_points`: T2 and T3 stocks,
    /// grips and compensators) and a suppressor (`part_points`) may have a price; every other part, and an empty
    /// slot, is free. None in the gun range (parts are not priced there).
    pub fn part_points(&self, data: &GameData, id: Option<&str>) -> Option<u32> {
        let kit = self.fixed.as_ref()?;
        Some(id.and_then(|id| data.attachment(id)).map_or(0, |a| kit.part_points(a)))
    }

    /// The points of what slot `cat` holds now (what its card shows; None in the gun range).
    pub fn slot_points(&self, cat: AttachmentCategory, data: &GameData) -> Option<u32> {
        self.part_points(data, self.equipped(cat, data).map(|a| a.id.as_str()))
    }

    // ------------------------------------------------------------------------------------------ budget

    /// The points. Team deathmatch and free-for-all: the armor tier, the one ammo type once and the gun's parts
    /// (the magazine type, the optic, tiered parts and suppressors); the gun range: the arc tiers and every
    /// magazine's ammo.
    pub fn gear(&self, data: &GameData) -> GearCost {
        let spec = self.spec(data);
        // A melee-only frame (SCRAP CLAW) pays for its halo only: no gun, no gun points (as the host prices it).
        if self.melee_only {
            let all = match (&self.fixed, self.armor_tier()) {
                (Some(kit), Some(tier)) => kit_cost(data, kit, spec, tier, self.ammo(), &[]),
                _ => gear_cost(data, spec, &self.halo, &self.mags),
            };
            return GearCost { halo: all.halo, ..GearCost::default() };
        }
        match (&self.fixed, self.armor_tier()) {
            (Some(kit), Some(tier)) => {
                let parts = self.parts.get(&self.weapon).cloned().unwrap_or_default();
                kit_cost(data, kit, spec, tier, self.ammo(), &parts) + self.arms_gear(data, kit)
            }
            _ => gear_cost(data, spec, &self.halo, &self.mags),
        }
    }

    /// The parts of the extra guns this mode carries, priced as the PRIMARY's are (as the host prices them).
    fn arms_gear(&self, data: &GameData, kit: &DeathmatchLoadout) -> GearCost {
        let carried = [(WeaponSlot::Primary2, &self.primary2), (WeaponSlot::Sidearm, &self.sidearm)];
        let arms: Vec<(&WeaponSpec, &[String])> = carried
            .into_iter()
            .filter(|(slot, _)| self.carries(*slot))
            .filter_map(|(_, id)| {
                let id = id.as_ref()?;
                Some((data.weapon(id)?, self.parts.get(id).map_or(&[][..], Vec::as_slice)))
            })
            .collect();
        kit_arms_cost(data, kit, &arms)
    }

    /// The points with one pick changed (`f` changes a copy): what a card shows before it is picked.
    pub fn gear_with(&self, data: &GameData, f: impl FnOnce(&mut Draft)) -> GearCost {
        let mut d = self.clone();
        f(&mut d);
        d.gear(data)
    }

    /// What keeps CONFIRM off (empty = the build is valid). `budget` None = no limit.
    pub fn problems(&self, data: &GameData, budget: Option<u32>) -> Vec<Problem> {
        let mut out = Vec::new();
        let spec = self.spec(data);
        if self.mags.is_empty() {
            out.push(Problem::NoMag);
        }
        if self.mags.iter().any(|m| !ammo_ok(data, spec, *m)) {
            out.push(Problem::Ammo);
        }
        if !self.halo.within_caps(data.armor.loadout_tier_caps, &data.armor) {
            out.push(Problem::TierCap);
        }
        // A gun its frame cannot hold (the host refuses it): a two-handed gun on a one-handed frame. A melee-only frame
        // (SCRAP CLAW) carries none: its PRIMARY is stowed, the host drops the rest.
        let body = data.frame(&self.frame);
        let carried = WeaponSlot::ALL.into_iter().filter(|s| self.carries(*s));
        if !body.melee_only() && carried.filter_map(|s| data.weapon(self.slot_gun(s)?)).any(|w| !body.holds(w)) {
            out.push(Problem::OneHanded);
        }
        let used = self.gear(data).total();
        if let Some(budget) = budget
            && used > budget
        {
            out.push(Problem::OverBudget { used, budget });
        }
        out
    }
}

/// Does a pick push the loadout over the points total (`budget`; None: no limit): `with` its points instead of
/// `now`? Over, or further over: a cheaper pick that still leaves the loadout over is not what pushes it over.
pub fn pushes_over(budget: Option<u32>, now: u32, with: u32) -> bool {
    budget.is_some_and(|b| with > b && with > now)
}

fn kind_order(k: AmmoKind) -> u8 {
    match k {
        AmmoKind::Standard => 0,
        AmmoKind::ArmorPiercing => 1,
        AmmoKind::Rip => 2,
        AmmoKind::Slug => 3,
        AmmoKind::Shrapnel => 4,
    }
}

/// The PRIMARY a frame gets when its PRIMARY cannot stay: a one-handed frame's own gun (SCRAP CLAW's Mastiff), else the
/// default loadout's gun.
fn primary_for<'a>(data: &'a GameData, body: &'a vetf_sim::frame::FrameSpec) -> &'a str {
    body.one_handed.as_ref().map_or(data.rules.default_loadout.primary.as_str(), |o| o.gun.as_str())
}

/// A player may load this ammo in this gun.
pub fn ammo_ok(data: &GameData, spec: &WeaponSpec, c: AmmoChoice) -> bool {
    data.ammo_for(spec, c).is_some_and(|a| a.player_loadout)
}

/// Parts of a category that fit a gun, in data order.
pub fn parts_for<'a>(data: &'a GameData, weapon: &str, cat: AttachmentCategory) -> Vec<&'a AttachmentSpec> {
    data.attachments.attachments.iter().filter(|a| a.cat == cat && a.fits.iter().any(|f| f == weapon)).collect()
}

/// The part a slot resets to: the gun's default, else (required slots) the first part that fits.
pub fn default_part<'a>(data: &'a GameData, weapon: &str, cat: AttachmentCategory) -> Option<&'a AttachmentSpec> {
    let parts = parts_for(data, weapon, cat);
    parts
        .iter()
        .find(|a| a.default_for.iter().any(|w| w == weapon))
        .copied()
        .or_else(|| if data.part_optional(weapon, cat) { None } else { parts.first().copied() })
}

/// A clean attachment list for a gun: parts that fit, one per slot, and a part in every required slot
/// (`None` = the gun's defaults).
pub fn normalize_parts(data: &GameData, weapon: &str, wanted: Option<&[String]>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut taken: Vec<AttachmentCategory> = Vec::new();
    if let Some(list) = wanted {
        for id in list {
            if let Some(a) = data.attachment(id)
                && a.fits.iter().any(|f| f == weapon)
                && !taken.contains(&a.cat)
            {
                taken.push(a.cat);
                out.push(a.id.clone());
            }
        }
    }
    for cat in AttachmentCategory::ALL {
        if taken.contains(&cat) {
            continue;
        }
        // Optional slots stay empty when a list was given (NONE was picked); defaults otherwise.
        if wanted.is_some() && data.part_optional(weapon, cat) {
            continue;
        }
        if let Some(a) = default_part(data, weapon, cat) {
            out.push(a.id.clone());
        }
    }
    // Slot order, so lists compare and save the same way every time.
    out.sort_by_key(|id| data.attachment(id).map(|a| a.cat));
    out
}

// ---------------------------------------------------------------------------------------------- stats

/// The weapon numbers the stats panel shows.
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponStats {
    pub ads_s: f32,
    pub rpm: f32,
    /// 100 = the stock pattern.
    pub recoil_v: f32,
    pub recoil_h: f32,
    /// Move speed with the gun in hand, % of base.
    pub mobility: f32,
    pub reload_s: f32,
    /// Largest distance that still deals full damage.
    pub range_m: f32,
    pub mag: u16,
    // Not shown as rows, but used for the attachment list's deltas.
    pub sway: f32,
    pub hip_spread: f32,
    pub sprint_to_fire_s: f32,
    /// A shotgun's pellet cone multiplier (the chokes).
    pub cone: f32,
    pub zoom: Option<Zoom>,
}

/// Stats of a gun with a set of parts.
pub fn weapon_stats(data: &GameData, spec: &WeaponSpec, parts: &[&AttachmentSpec]) -> WeaponStats {
    let m = vetf_sim::data::ModifierTotals::combine(parts.iter().copied());
    let range_m = spec
        .falloff
        .iter()
        .filter(|(_, dmg)| *dmg >= spec.falloff.first().map_or(0.0, |f| f.1))
        .map(|(d, _)| *d)
        .fold(0.0_f32, f32::max);
    let mag = parts
        .iter()
        .find(|a| a.cat == AttachmentCategory::Mag)
        .and_then(|a| a.capacity)
        .or_else(|| data.attachment(&spec.mag_default).and_then(|a| a.capacity))
        .unwrap_or(0);
    WeaponStats {
        ads_s: spec.ads_s * m.ads_time,
        rpm: spec.rpm,
        recoil_v: 100.0 * m.recoil_v,
        recoil_h: 100.0 * m.recoil_h,
        mobility: 100.0 * spec.move_mult_held * m.move_mult,
        reload_s: spec.reload_tactical_s * m.reload,
        range_m,
        mag,
        sway: m.sway,
        hip_spread: m.hip_spread,
        sprint_to_fire_s: spec.sprint_to_fire_s * m.sprint_to_fire,
        cone: m.cone,
        zoom: parts.iter().find(|a| a.cat == AttachmentCategory::Optic).and_then(|a| a.zoom),
    }
}

/// The current parts with one slot replaced (`None` = that slot empty).
pub fn parts_with<'a>(
    current: &[&'a AttachmentSpec],
    cat: AttachmentCategory,
    part: Option<&'a AttachmentSpec>,
) -> Vec<&'a AttachmentSpec> {
    let mut v: Vec<&AttachmentSpec> = current.iter().copied().filter(|a| a.cat != cat).collect();
    v.extend(part);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default loadout as the gun range edits it (ammo per magazine, any core).
    fn draft() -> (GameData, Draft) {
        let d = GameData::embedded();
        let c = crate::config::loadout_choice(&crate::loadout::tests::plain_cli(), &d);
        let draft = Draft::from_choice(&c, &BTreeMap::new(), &d, None);
        (d, draft)
    }

    const AP2: AmmoChoice = AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 2 };
    const RIP1: AmmoChoice = AmmoChoice { kind: AmmoKind::Rip, tier: 1 };

    #[test]
    fn the_default_draft_round_trips_to_a_choice() {
        let (d, dr) = draft();
        assert_eq!(dr.weapon, "ar7_mako");
        assert_eq!(dr.mags.len(), 4);
        let c = dr.choice();
        assert_eq!(c.attachments, vec!["optic_holo", "mako_stock_standard", "mag_30"]);
        assert_eq!(Draft::from_choice(&c, &dr.parts, &d, None), dr);
        assert!(dr.problems(&d, Some(d.rules.tdm.gear_budget)).is_empty());
    }

    /// Weapon slots (DESIGN_DELTAS.md section 63): the SIDEARM and PRIMARY 2 edit their own guns and parts; the
    /// magazines stay the PRIMARY's; NONE empties an extra slot; the choice carries them and opens again the same.
    #[test]
    fn the_extra_slots_edit_their_own_guns() {
        let (d, mut dr) = draft();
        assert_eq!(dr.edit_slots(), WeaponSlot::ALL.to_vec(), "the gun range carries all three");
        assert_eq!((dr.editing, dr.gun()), (WeaponSlot::Primary, "ar7_mako"));
        assert_eq!(dr.sidearm.as_deref(), Some("fp57_wren"), "the default sidearm");
        assert!(dr.set_editing(WeaponSlot::Sidearm));
        assert_eq!(dr.gun(), "fp57_wren");
        assert_eq!(dr.equipped(AttachmentCategory::Mag, &d).map(|a| a.id.as_str()), Some("wren_mag_20"));
        let mags = dr.mags.clone();
        assert!(dr.switch_weapon("vk50_warden", &d).is_empty() && dr.gun() == "fp57_wren", "no rifle in the SIDEARM");
        dr.switch_weapon("hc50_mastiff", &d);
        assert_eq!((dr.gun(), dr.weapon.as_str()), ("hc50_mastiff", "ar7_mako"), "the PRIMARY stays");
        assert_eq!(dr.mags, mags, "the magazines are the PRIMARY's");
        dr.set_part(AttachmentCategory::Optic, Some("optic_holo"), &d);
        assert_eq!(dr.equipped(AttachmentCategory::Optic, &d), None, "the holo does not fit a pistol");
        dr.set_part(AttachmentCategory::Optic, Some("optic_pistol_dot"), &d);
        let c = dr.choice();
        let side = c.sidearm.clone().unwrap();
        assert_eq!(side.weapon, "hc50_mastiff");
        assert!(side.attachments.contains(&"optic_pistol_dot".to_string()));
        assert_eq!(
            c.attachments,
            vec!["optic_holo", "mako_stock_standard", "mag_30"],
            "the PRIMARY's parts as they were"
        );
        // PRIMARY 2: empty, then the Warden; NONE empties it again.
        assert!(dr.set_editing(WeaponSlot::Primary2));
        assert_eq!((dr.gun(), dr.gun_spec(&d)), ("", None), "an empty slot");
        assert!(dr.switch_weapon("fp57_wren", &d).is_empty() && dr.primary2.is_none(), "no pistol in PRIMARY 2");
        dr.switch_weapon("vk50_warden", &d);
        assert_eq!(dr.choice().primary2.map(|g| g.weapon).as_deref(), Some("vk50_warden"));
        let again = Draft::from_choice(&dr.choice(), &BTreeMap::new(), &d, None);
        assert_eq!((again.primary2.as_deref(), again.sidearm.as_deref()), (Some("vk50_warden"), Some("hc50_mastiff")));
        assert_eq!(again.choice(), dr.choice(), "the extra guns and their parts open as they were");
        assert!(dr.clear_slot() && dr.primary2.is_none() && dr.choice().primary2.is_none());
        assert!(dr.set_editing(WeaponSlot::Primary) && !dr.clear_slot(), "the PRIMARY is always carried");
        // A gun in the wrong kind of slot opens empty.
        let mut odd = dr.choice();
        odd.sidearm = Some(GunChoice::new("ar7_mako"));
        assert_eq!(Draft::from_choice(&odd, &BTreeMap::new(), &d, None).sidearm, None);
    }

    /// Team deathmatch carries the SIDEARM but no PRIMARY 2 (`rules.ron` `weapon_slots`): the SIDEARM's priced parts
    /// count against the points as the host counts them; a PRIMARY 2 kept in the saved loadout costs nothing here.
    #[test]
    fn the_deathmatch_points_count_the_sidearms_parts() {
        let d = GameData::embedded();
        let kit = d.rules.fixed_loadout(MatchMode::Tdm).cloned().unwrap();
        let mut c = crate::config::loadout_choice(&crate::loadout::tests::plain_cli(), &d);
        c.primary2 = Some(GunChoice { weapon: "bk12_bison".into(), attachments: vec!["supp_12g".into()] });
        let mut dr = Draft::from_choice(&c, &BTreeMap::new(), &d, Some(kit.clone())).for_mode(&d, MatchMode::Tdm);
        assert_eq!(dr.edit_slots(), vec![WeaponSlot::Primary, WeaponSlot::Sidearm]);
        assert!(!dr.set_editing(WeaponSlot::Primary2));
        let before = dr.gear(&d);
        assert!(dr.set_editing(WeaponSlot::Sidearm));
        dr.set_part(AttachmentCategory::Muzzle, Some("supp_57"), &d);
        dr.set_part(AttachmentCategory::Mag, Some("wren_mag_30"), &d);
        let after = dr.gear(&d);
        let supp = kit.part_points(d.attachment("supp_57").unwrap());
        let mag = kit.part_points(d.attachment("wren_mag_30").unwrap());
        assert!(supp > 0 && mag > 0, "priced parts");
        assert_eq!((after.parts, after.mags), (before.parts + supp, before.mags + mag));
        // The host's price for the same choice, and the summary's.
        let choice = dr.choice();
        let primary =
            vetf_sim::gear::loadout_cost(&d, MatchMode::Tdm, dr.spec(&d), &dr.halo, &dr.mags, &choice.attachments);
        let side = choice.sidearm.clone().unwrap();
        let arms = vetf_sim::gear::arms_cost(
            &d,
            MatchMode::Tdm,
            &[(d.weapon(&side.weapon).unwrap(), side.attachments.as_slice())],
        );
        assert_eq!(after.total(), (primary + arms).total());
        assert_eq!(crate::loadout::summary(&choice, &d, MatchMode::Tdm).gear_cost, after.total());
    }

    /// SKYSHOT's Loadout screen (user: "flying scoutsman should allow you to choose a visor, and that's all"): the
    /// Warden with the variant's parts and the player's last optic for it; only the optic changes, the gun stays,
    /// and the choice it sends is what the host takes.
    #[test]
    fn the_skyshot_draft_picks_the_optic_only() {
        let d = GameData::embedded();
        let fixed = d.rules.variant(vetf_sim::data::Variant::Skyshot).and_then(|r| r.fixed_loadout.clone()).unwrap();
        let mut remembered = BTreeMap::new();
        remembered.insert("vk50_warden".to_string(), vec!["optic_3x".to_string(), "warden_stock_folding".to_string()]);
        let mut dr = Draft::for_variant(&fixed, &remembered, &d, "kestrel");
        assert_eq!(dr.weapon, "vk50_warden");
        let id = |dr: &Draft, c| dr.equipped(c, &d).map(|a| a.id.clone());
        assert_eq!(id(&dr, AttachmentCategory::Optic).as_deref(), Some("optic_3x"), "their last optic");
        assert_eq!(id(&dr, AttachmentCategory::Stock).as_deref(), Some("warden_stock_standard"), "the variant's stock");
        dr.set_part(AttachmentCategory::Optic, Some("optic_thermal"), &d);
        dr.set_part(AttachmentCategory::Stock, Some("warden_stock_folding"), &d);
        dr.set_part(AttachmentCategory::Muzzle, Some("supp_338"), &d);
        assert_eq!(id(&dr, AttachmentCategory::Optic).as_deref(), Some("optic_thermal"));
        assert_eq!(id(&dr, AttachmentCategory::Stock).as_deref(), Some("warden_stock_standard"), "locked");
        assert_eq!(id(&dr, AttachmentCategory::Muzzle), None, "locked");
        assert!(dr.switch_weapon("ar7_mako", &d).is_empty() && dr.weapon == "vk50_warden", "the gun stays");
        assert!(dr.can_pick(AttachmentCategory::Optic) && !dr.can_pick(AttachmentCategory::Mag));
        assert!(dr.problems(&d, Some(d.rules.tdm.gear_budget)).is_empty());
        let picked = fixed.attachments_with(&d, &dr.choice().attachments);
        assert_eq!(picked, ["optic_thermal"], "what the host takes from it");
        // A fresh player with nothing remembered starts on the variant's 6-12x.
        let fresh = Draft::for_variant(&fixed, &BTreeMap::new(), &d, "kestrel");
        assert_eq!(id(&fresh, AttachmentCategory::Optic).as_deref(), Some("optic_sniper"));
        // The full screen never locks.
        let (_, full) = draft();
        assert!(full.locked.is_none() && full.can_pick(AttachmentCategory::Stock));
    }

    /// The FRAME row (DIRECTION_LOG 24): a loadout from before frames, an unknown frame and a hidden one (HOVER) open
    /// as the default; an offered frame is picked and goes out with the choice; a hidden one cannot be picked; a
    /// variant's own draft keeps the player's frame.
    #[test]
    fn the_frame_pick_opens_cleaned_and_goes_out_with_the_choice() {
        let (d, mut dr) = draft();
        assert_eq!(dr.frame, "standard", "the CLI loadout names no frame: the default");
        for odd in ["", "x-ray", "hover"] {
            let c = LoadoutChoice { frame: odd.into(), ..dr.choice() };
            assert_eq!(Draft::from_choice(&c, &dr.parts, &d, None).frame, "standard", "{odd:?}");
        }
        assert!(dr.set_frame("rearview", &d));
        assert!(!dr.set_frame("rearview", &d), "already the pick");
        assert!(!dr.set_frame("hover", &d), "not in the loadout until its art exists");
        assert!(!dr.set_frame("x-ray", &d));
        assert_eq!(dr.choice().frame, "rearview");
        assert_eq!(Draft::from_choice(&dr.choice(), &dr.parts, &d, None), dr, "it opens again the same");
        let fixed = d.rules.variant(vetf_sim::data::Variant::Skyshot).and_then(|r| r.fixed_loadout.clone()).unwrap();
        let sky = Draft::for_variant(&fixed, &BTreeMap::new(), &d, "kestrel").with_frame("rearview", &d);
        assert_eq!(sky.choice().frame, "rearview");
    }

    /// SCRAP CLAW carries no guns (DIRECTION_LOG 34). Picked with the Mako, a Warden in PRIMARY 2 and the Wren sidearm,
    /// the draft goes melee only: no gun slots to edit, no guns in the tabs, PRIMARY 2 and the sidearm empty, no gun
    /// takes; nothing is wrong, the points count the halo only, the choice opens again the same and the host takes it.
    /// Back on STANDARD the gun slots return (empty extras, the default gun). A variant's draft (SKYSHOT's Warden)
    /// refuses the claw.
    #[test]
    fn scrap_claw_carries_no_guns() {
        use WeaponSlot::{Primary, Primary2};
        let (d, mut dr) = draft();
        assert!(!dr.melee_only && !dr.edit_slots().is_empty());
        assert!(dr.set_editing(Primary2));
        dr.switch_weapon("vk50_warden", &d);
        assert!(dr.set_editing(Primary2));
        assert!(dr.set_frame("scrap_claw", &d));
        assert!(dr.melee_only);
        assert_eq!(dr.editing, Primary, "back on the PRIMARY");
        assert!(dr.edit_slots().is_empty(), "no gun slots to edit");
        assert!(dr.tab_guns(&d).is_empty(), "no guns in the tabs");
        assert_eq!((dr.primary2.as_deref(), dr.sidearm.as_deref()), (None, None));
        let before = dr.weapon.clone();
        for gun in ["ar7_mako", "fp57_wren", "hc50_mastiff"] {
            assert!(dr.switch_weapon(gun, &d).is_empty() && dr.weapon == before, "{gun}: no gun takes");
        }
        assert!(dr.problems(&d, None).is_empty());
        let g = dr.gear(&d);
        assert_eq!(g.total(), g.halo, "the halo's points only");
        let c = dr.choice();
        assert_eq!(Draft::from_choice(&c, &dr.parts, &d, None), dr, "it opens again the same");
        for mode in [MatchMode::Range, MatchMode::Tdm] {
            let l = crate::server::loadout_from_choice(&d, &c, mode).unwrap();
            assert_eq!(l.frame, "scrap_claw", "{mode:?}");
            assert!(l.primary2.is_none() && l.sidearm.is_none());
        }
        // Back on STANDARD.
        let mut back = dr.clone();
        assert!(back.set_frame("standard", &d));
        assert!(!back.melee_only && !back.edit_slots().is_empty());
        assert_eq!(back.weapon, d.rules.default_loadout.primary, "the default gun");
        assert!(back.problems(&d, None).is_empty());
        assert!(!back.tab_guns(&d).is_empty());
        // SKYSHOT's own loadout: the Warden is fixed, so the claw cannot be picked there.
        let fixed = d.rules.variant(vetf_sim::data::Variant::Skyshot).and_then(|r| r.fixed_loadout.clone()).unwrap();
        let mut sky = Draft::for_variant(&fixed, &BTreeMap::new(), &d, "kestrel");
        assert!(!sky.set_frame("scrap_claw", &d) && sky.frame == "standard" && sky.weapon == "vk50_warden");
        assert!(sky.set_frame("rearview", &d));
    }

    #[test]
    fn magazines_stay_contiguous() {
        let (_, mut dr) = draft();
        assert_eq!(dr.add_slot(), Some(4));
        assert!(!dr.set_mag(5, AP2), "slot 6 is not the first empty one");
        assert!(dr.set_mag(4, AP2));
        assert!(dr.set_mag(5, AP2));
        assert_eq!(dr.add_slot(), None, "six is the most");
        assert!(!dr.set_mag(6, AP2));
        assert!(dr.swap_mags(0, 5));
        assert_eq!(dr.mags[0], AP2);
        assert_eq!(dr.mags[5], AmmoChoice::STANDARD);
        assert!(!dr.swap_mags(0, 6));
        for _ in 0..5 {
            assert!(dr.remove_last_mag());
        }
        assert_eq!(dr.mags, vec![AP2]);
        assert!(!dr.remove_last_mag(), "slot 1 always holds a magazine");
    }

    /// The SK-9 Skink is out for now: a saved loadout with it opens on the Mako (its parts, ammo it loads),
    /// and the screen cannot switch to it.
    #[test]
    fn a_hidden_gun_opens_as_the_mako_and_cannot_be_picked() {
        let d = GameData::embedded();
        let rip3 = AmmoChoice { kind: AmmoKind::Rip, tier: 3 };
        let old = LoadoutChoice {
            weapon: "sk9_skink".into(),
            mags: vec![AP2, rip3],
            attachments: vec!["optic_reddot".into(), "skink_mag_60".into()],
            halo: crate::config::halo_from_armor(Some("arm_mender_scout"), &d),
            agent: "kestrel".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        for fixed in [None, d.rules.fixed_loadout(vetf_net::MatchMode::Tdm).cloned()] {
            let dr = Draft::from_choice(&old, &BTreeMap::new(), &d, fixed.clone());
            assert_eq!(dr.weapon, "ar7_mako", "{fixed:?}");
            assert!(dr.equipped_all(&d).iter().all(|a| a.fits.contains(&dr.weapon)), "{fixed:?}: Mako parts");
            assert!(dr.mags.iter().all(|m| *m != rip3), "{fixed:?}: no RIP in a rifle");
            assert_eq!(dr.mag_type(&d).map(|m| m.id.as_str()), Some("mag_30"), "{fixed:?}");
            assert_eq!(dr.choice().weapon, "ar7_mako", "{fixed:?}: what goes to the host");
        }
        let (d, mut dr) = draft();
        assert_eq!(dr.switch_weapon("sk9_skink", &d), Vec::<usize>::new());
        assert_eq!(dr.weapon, "ar7_mako", "no switch to a hidden gun");
    }

    #[test]
    fn switching_guns_keeps_parts_per_gun_and_falls_back_on_ammo() {
        let (_, mut dr) = draft();
        let d = crate::loadout::tests::data_with_skink();
        dr.set_part(AttachmentCategory::Under, Some("grip_t2"), &d);
        // The picker only offers what the gun loads; a stale RIP mag from an SMG preset is cleaned on open.
        dr.mags[1] = RIP1;
        assert_eq!(dr.problems(&d, None), vec![Problem::Ammo]);
        let changed = dr.switch_weapon("sk9_skink", &d);
        assert_eq!(changed, Vec::<usize>::new(), "the SMG loads RIP");
        dr.set_mag(2, RIP1);
        let changed = dr.switch_weapon("ar7_mako", &d);
        assert_eq!(changed, vec![1, 2], "a rifle cannot load RIP");
        assert_eq!(dr.mags[1], AmmoChoice::STANDARD);
        assert_eq!(dr.equipped(AttachmentCategory::Under, &d).map(|a| a.id.as_str()), Some("grip_t2"));
        dr.switch_weapon("vk50_warden", &d);
        assert_eq!(dr.equipped(AttachmentCategory::Optic, &d).map(|a| a.id.as_str()), Some("optic_sniper"));
        assert!(dr.equipped(AttachmentCategory::Muzzle, &d).is_none(), "a bare muzzle by default");
        let muzzles: Vec<&str> =
            parts_for(&d, "vk50_warden", AttachmentCategory::Muzzle).iter().map(|a| a.id.as_str()).collect();
        assert_eq!(muzzles, ["supp_338"], "the bolt gun takes its suppressor, no compensator");
    }

    /// Round 5: a saved loadout with an old grip id opens with its rail grip, the shield's slot is the muzzle, and
    /// a tiered part's points show on its card and in the total.
    #[test]
    fn old_grips_open_as_rail_grips_and_tiered_parts_show_their_points() {
        let d = GameData::embedded();
        let kit = d.rules.fixed_loadout(vetf_net::MatchMode::Tdm).cloned().unwrap();
        let old = LoadoutChoice {
            weapon: "ar7_mako".into(),
            mags: vec![AmmoChoice::STANDARD],
            attachments: vec!["grip_vertical".into(), "shield_front".into()],
            halo: HaloChoice::new(ZoneTable { head: 2, torso: 2, arms: 1, legs: 1 }),
            agent: "kestrel".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        let mut dr = Draft::from_choice(&old, &BTreeMap::new(), &d, Some(kit));
        assert_eq!(dr.equipped(AttachmentCategory::Under, &d).map(|a| a.id.as_str()), Some("grip_t3"));
        assert!(dr.equipped(AttachmentCategory::Muzzle, &d).is_none(), "the shield is gone");
        assert_eq!(dr.slot_points(AttachmentCategory::Under, &d), Some(2), "a T3 grip");
        assert_eq!(dr.gear(&d).parts, 2);
        dr.set_part(AttachmentCategory::Muzzle, Some("comp_556_t2"), &d);
        dr.set_part(AttachmentCategory::Stock, Some("stock_tube_t1"), &d);
        assert_eq!(
            (dr.slot_points(AttachmentCategory::Muzzle, &d), dr.slot_points(AttachmentCategory::Stock, &d)),
            (Some(1), Some(0))
        );
        assert_eq!(dr.gear(&d).parts, 3);
        assert_eq!(dr.gear(&d).total(), 1 + 3, "T1 armour and the parts");
        dr.set_part(AttachmentCategory::Muzzle, Some("supp_556"), &d);
        assert_eq!(dr.slot_points(AttachmentCategory::Muzzle, &d), Some(1), "a suppressor");
        dr.set_part(AttachmentCategory::Muzzle, None, &d);
        assert_eq!(dr.slot_points(AttachmentCategory::Muzzle, &d), Some(0), "a bare muzzle is free");
    }

    #[test]
    fn slots_reset_to_the_default_and_optional_slots_can_be_empty() {
        let (d, mut dr) = draft();
        dr.set_part(AttachmentCategory::Optic, Some("optic_3x"), &d);
        dr.set_part(AttachmentCategory::Under, Some("ugl_launcher"), &d);
        dr.set_part(AttachmentCategory::Under, None, &d);
        assert!(dr.equipped(AttachmentCategory::Under, &d).is_none());
        dr.set_part(AttachmentCategory::Optic, None, &d);
        assert_eq!(
            dr.equipped(AttachmentCategory::Optic, &d).map(|a| a.id.as_str()),
            Some("optic_holo"),
            "a required slot cannot be emptied: it falls back to the default"
        );
        dr.set_part(AttachmentCategory::Stock, Some("bipod"), &d);
        assert_eq!(dr.equipped(AttachmentCategory::Stock, &d).map(|a| a.id.as_str()), Some("mako_stock_standard"));
        dr.set_part(AttachmentCategory::Optic, Some("optic_3x"), &d);
        dr.reset_part(AttachmentCategory::Optic, &d);
        assert_eq!(dr.equipped(AttachmentCategory::Optic, &d).map(|a| a.id.as_str()), Some("optic_holo"));
    }

    /// The fold-out projector is offered in the optic slot of both modelled guns and can be equipped.
    #[test]
    fn the_projector_is_a_pickable_optic() {
        let (d, mut dr) = draft();
        for gun in ["ar7_mako", "vk50_warden"] {
            let optics: Vec<&str> =
                parts_for(&d, gun, AttachmentCategory::Optic).iter().map(|a| a.id.as_str()).collect();
            assert!(optics.contains(&"optic_projector"), "{gun}: {optics:?}");
        }
        dr.set_part(AttachmentCategory::Optic, Some("optic_projector"), &d);
        assert_eq!(dr.equipped(AttachmentCategory::Optic, &d).map(|a| a.id.as_str()), Some("optic_projector"));
    }

    #[test]
    fn ammo_rows_are_what_the_gun_can_load() {
        let (_, mut dr) = draft();
        let d = crate::loadout::tests::data_with_skink();
        let names = |dr: &Draft| dr.ammo_options(&d).iter().map(|c| d.ammo.long_name(*c).unwrap()).collect::<Vec<_>>();
        assert_eq!(names(&dr), ["STANDARD", "AP I", "AP II", "AP III"]);
        dr.switch_weapon("sk9_skink", &d);
        assert_eq!(names(&dr), ["STANDARD", "AP I", "AP II", "AP III", "RIP I", "RIP II", "RIP III"]);
    }

    /// The gun range's halo: cores per part (DIRECTION_LOG 41), within the loadout caps (in cores); a part toggles off
    /// and back to its last cores; the tiers follow.
    #[test]
    fn arcs_toggle_and_respect_caps() {
        let (d, mut dr) = draft();
        let caps = d.armor.loadout_tier_caps;
        assert_eq!((dr.halo.cores.head, dr.tiers().head), (4, 2), "the default halo: H2 T2 (4 cores each)");
        dr.toggle_arc(Zone::Head, caps);
        assert_eq!(dr.halo.cores.head, 0);
        dr.toggle_arc(Zone::Head, caps);
        assert_eq!(dr.halo.cores.head, 4, "a re-checked part gets its last cores back");
        dr.toggle_arc(Zone::Legs, caps);
        assert_eq!(dr.halo.cores.legs, 1, "one core the first time");
        assert_eq!(dr.max_cores(Zone::Legs, caps), 2, "legs cap at T2: 2 cores");
        assert!(!dr.set_cores(Zone::Legs, 3, caps));
        assert!(dr.set_cores(Zone::Legs, 2, caps));
        assert!(dr.set_cores(Zone::Head, 7, caps), "an odd core: T4 on the head");
        assert_eq!(dr.tiers().head, 4);
        dr.set_tier_all(4, caps);
        assert_eq!(dr.halo.cores, ZoneTable { head: 8, torso: 8, arms: 0, legs: 2 });
        assert_eq!(dr.tiers(), ZoneTable { head: 4, torso: 4, arms: 0, legs: 2 });
        let budget = Some(10);
        assert!(dr.problems(&d, budget).is_empty(), "10 points fit a budget of 10");
        dr.set_mag(0, AmmoChoice { kind: AmmoKind::ArmorPiercing, tier: 3 });
        assert!(matches!(dr.problems(&d, budget).as_slice(), [Problem::OverBudget { used: 14, .. }]));
        assert!(dr.problems(&d, None).is_empty(), "the gun range has no limit");
        dr.halo.cores.legs = 4;
        assert!(dr.problems(&d, None).contains(&Problem::TierCap));
    }

    /// Team deathmatch and free-for-all: whatever the preset held (a Volt core, a halo that is no armor tier,
    /// mixed ammo, fewer magazines), the draft opens as the picks the mode sells: an armor tier, six
    /// magazines of one ammo type, the gun's magazine type. Each pick has its points.
    #[test]
    fn a_deathmatch_draft_is_an_armor_tier_a_magazine_type_and_one_ammo_type() {
        let d = crate::loadout::tests::data_with_skink();
        let ap = |tier| AmmoChoice { kind: AmmoKind::ArmorPiercing, tier };
        let old = LoadoutChoice {
            weapon: "ar7_mako".into(),
            mags: vec![AmmoChoice::STANDARD, ap(3), ap(3), ap(1)],
            attachments: vec!["mag_45".into()],
            halo: HaloChoice::new(ZoneTable { head: 4, torso: 6, arms: 1, legs: 0 }),
            agent: "solace".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        for mode in [vetf_net::MatchMode::Tdm, vetf_net::MatchMode::Ffa] {
            let kit = d.rules.fixed_loadout(mode).cloned();
            let budget = Some(d.rules.deathmatch(mode).gear_budget);
            let mut dr = Draft::from_choice(&old, &BTreeMap::new(), &d, kit.clone());
            let kit = kit.unwrap();
            assert_eq!(dr.mags, vec![AmmoChoice::STANDARD; 6], "slot 1's ammo in six magazines");
            assert_eq!(dr.armor_tier(), Some(3), "torso 3 makes T3");
            assert_eq!(dr.halo, HaloChoice::of_tier(&kit, 3, &d.armor), "whole tiers of cores");
            assert_eq!(dr.mag_type(&d).map(|m| m.id.as_str()), Some("mag_45"));
            assert_eq!(dr.gear(&d), GearCost { halo: 3, ammo: 0, mags: 1, ..GearCost::default() });
            // the picks
            assert!(dr.set_armor_tier(4));
            assert_eq!(dr.tiers(), d.armor.loadout_tier_caps);
            assert!(!dr.set_armor_tier(5));
            // NO HALO (DIRECTION_LOG 18): the first pick, free, and it stays no halo through the host's shaping
            assert!(dr.set_armor_tier(0));
            assert_eq!((dr.armor_tier(), dr.halo.cores, dr.gear(&d).halo), (Some(0), ZoneTable::splat(0), 0));
            assert!(!dr.halo.is_lit());
            assert_eq!(dr.choice().for_mode(&d, mode).halo.cores, ZoneTable::splat(0));
            let again = Draft::from_choice(&dr.choice(), &BTreeMap::new(), &d, Some(kit.clone()));
            assert_eq!(again.armor_tier(), Some(0), "a saved NO HALO opens as NO HALO");
            assert!(dr.set_armor_tier(4));
            assert!(dr.set_ammo(ap(2), &d));
            assert!(dr.mags.iter().all(|m| *m == ap(2)) && dr.ammo() == ap(2));
            assert!(!dr.set_ammo(AmmoChoice { kind: AmmoKind::Rip, tier: 1 }, &d), "a rifle cannot load RIP");
            dr.set_part(AttachmentCategory::Mag, Some("mag_drum60"), &d);
            let opts: Vec<&str> = dr.mag_options(&d).iter().map(|m| m.id.as_str()).collect();
            assert_eq!(opts, ["mag_30", "mag_45", "mag_drum60"]);
            assert_eq!(dr.gear(&d), GearCost { halo: 5, ammo: 2, mags: 2, ..GearCost::default() }, "AP II paid once");
            assert!(matches!(dr.problems(&d, budget).as_slice(), [Problem::OverBudget { used: 9, budget: 8 }]));
            let with_ext = dr.gear_with(&d, |x| x.set_part(AttachmentCategory::Mag, Some("mag_45"), &d));
            assert_eq!(with_ext.total(), 8, "an extended magazine instead fits");
            assert_eq!(dr.gear(&d).total(), 9, "gear_with leaves the draft alone");
            dr.set_part(AttachmentCategory::Mag, Some("mag_45"), &d);
            assert!(dr.problems(&d, budget).is_empty());
            // the choice it confirms is what the host builds from it
            assert_eq!(dr.choice(), dr.choice().for_mode(&d, mode));
            // a gun that cannot load the ammo falls back to standard in every magazine
            dr.set_ammo(ap(3), &d);
            dr.switch_weapon("sk9_skink", &d);
            assert!(dr.mags.iter().all(|m| *m == ap(3)), "the SMG loads AP too");
            assert_eq!(dr.mag_type(&d).map(|m| m.id.as_str()), Some("skink_mag_40"), "the SMG's own magazine");
            dr.set_ammo(AmmoChoice { kind: AmmoKind::Rip, tier: 2 }, &d);
            let changed = dr.switch_weapon("ar7_mako", &d);
            assert_eq!(changed.len(), 6);
            assert!(dr.mags.iter().all(|m| *m == AmmoChoice::STANDARD));
            assert_eq!(dr.mag_type(&d).map(|m| m.id.as_str()), Some("mag_45"), "the Mako's magazine comes back");
        }
        // the gun range has no armor tier
        let mut range = Draft::from_choice(&old, &BTreeMap::new(), &d, None);
        assert_eq!(range.armor_tier(), None);
        assert!(!range.set_armor_tier(2));
        assert_eq!(range.gear(&d).mags, 0);
    }

    /// Every attachment card shows the points of what it holds, all the time (DIRECTION_LOG: "points should
    /// show here for whatever options selected"): the magazine type has its price, every other part and an
    /// empty slot are free, and the gun range prices no parts.
    #[test]
    fn every_slot_shows_its_points_in_a_deathmatch() {
        let d = GameData::embedded();
        let c = LoadoutChoice {
            weapon: "ar7_mako".into(),
            mags: vec![AmmoChoice::STANDARD],
            attachments: vec!["optic_holo".into(), "mag_drum60".into()],
            halo: HaloChoice::new(ZoneTable { head: 2, torso: 2, arms: 1, legs: 1 }),
            agent: "kestrel".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        let kit = d.rules.fixed_loadout(vetf_net::MatchMode::Tdm).cloned().unwrap();
        let mut dr = Draft::from_choice(&c, &BTreeMap::new(), &d, Some(kit.clone()));
        assert_eq!(dr.slot_points(AttachmentCategory::Mag, &d), Some(2), "the drum");
        assert_eq!(dr.slot_points(AttachmentCategory::Mag, &d), Some(dr.gear(&d).mags), "what the total counts");
        assert_eq!(dr.slot_points(AttachmentCategory::Optic, &d), Some(0), "an optic is free");
        assert_eq!(dr.slot_points(AttachmentCategory::Side, &d), Some(0), "an empty slot is free");
        // the popover's options: each magazine type at its own price
        let prices: Vec<u32> = dr.mag_options(&d).iter().map(|m| dr.part_points(&d, Some(&m.id)).unwrap()).collect();
        assert_eq!(prices, [0, 1, 2], "standard, extended, drum");
        assert_eq!(dr.part_points(&d, Some("optic_holo")), Some(0));
        assert_eq!(dr.part_points(&d, None), Some(0));
        dr.set_part(AttachmentCategory::Mag, Some("mag_45"), &d);
        assert_eq!(dr.slot_points(AttachmentCategory::Mag, &d), Some(1), "follows the pick");
        // the gun range: no prices on parts
        let range = Draft::from_choice(&c, &BTreeMap::new(), &d, None);
        assert_eq!(range.slot_points(AttachmentCategory::Mag, &d), None);
        assert_eq!(range.part_points(&d, Some("mag_drum60")), None);
    }

    /// Item 8d: the variable 1-3x is offered in the optic slot of both guns the 3x fits, at a point where the 3x is
    /// free; the card, the popover row and the total agree, and the summary splits it out.
    #[test]
    fn the_variable_optic_is_a_priced_pick() {
        let d = GameData::embedded();
        let kit = d.rules.fixed_loadout(vetf_net::MatchMode::Tdm).cloned().unwrap();
        for gun in ["ar7_mako", "vk50_warden"] {
            let c = LoadoutChoice {
                weapon: gun.into(),
                mags: vec![AmmoChoice::STANDARD],
                attachments: vec![],
                halo: HaloChoice::new(ZoneTable { head: 2, torso: 2, arms: 1, legs: 1 }),
                agent: "kestrel".into(),
                primary2: None,
                sidearm: None,
                frame: String::new(),
            };
            let mut dr = Draft::from_choice(&c, &BTreeMap::new(), &d, Some(kit.clone()));
            let optics: Vec<&str> =
                parts_for(&d, gun, AttachmentCategory::Optic).iter().map(|a| a.id.as_str()).collect();
            assert!(optics.contains(&"optic_1_3x") && optics.contains(&"optic_3x"), "{gun}: {optics:?}");
            assert_eq!(dr.part_points(&d, Some("optic_1_3x")), Some(1));
            assert_eq!(dr.part_points(&d, Some("optic_3x")), Some(0));
            let before = dr.gear(&d).total();
            let with = dr.gear_with(&d, |x| x.set_part(AttachmentCategory::Optic, Some("optic_1_3x"), &d));
            assert_eq!((with.total(), with.optic), (before + 1, 1), "{gun}: what picking it would cost");
            dr.set_part(AttachmentCategory::Optic, Some("optic_1_3x"), &d);
            assert_eq!(dr.equipped(AttachmentCategory::Optic, &d).map(|a| a.id.as_str()), Some("optic_1_3x"));
            assert_eq!(dr.slot_points(AttachmentCategory::Optic, &d), Some(1), "{gun}: the card");
            assert_eq!(dr.gear(&d).optic, 1);
            dr.set_part(AttachmentCategory::Optic, Some("optic_3x"), &d);
            assert_eq!((dr.slot_points(AttachmentCategory::Optic, &d), dr.gear(&d).total()), (Some(0), before));
        }
        assert!(!parts_for(&d, "sk9_skink", AttachmentCategory::Optic).iter().any(|a| a.id == "optic_1_3x"));
        // the summary (the match menu's points line) and the host agree with the screen
        let c = LoadoutChoice {
            weapon: "vk50_warden".into(),
            mags: vec![AmmoChoice::STANDARD],
            attachments: vec!["optic_1_3x".into()],
            halo: HaloChoice::new(ZoneTable { head: 2, torso: 2, arms: 1, legs: 1 }),
            agent: "kestrel".into(),
            primary2: None,
            sidearm: None,
            frame: String::new(),
        };
        let s = super::super::summary(&c, &d, vetf_net::MatchMode::Tdm);
        assert_eq!((s.optic_cost, s.halo_cost(), s.gear_cost), (1, 1, 2));
    }

    /// Gun presets (INVENTORY.md section 12): loading one puts its gun in the edited slot and all its parts on at
    /// once; a gun of another slot kind, or a variant's own loadout, takes nothing.
    #[test]
    fn a_gun_preset_loads_its_gun_and_parts_into_the_edited_slot() {
        let (d, mut dr) = draft();
        let cqb: Vec<String> =
            ["optic_holo", "stock_tube_t2", "mag_30", "grip_t2", "laser", "comp_556_t2"].map(String::from).to_vec();
        assert!(dr.apply_gun_preset("ar7_mako", &cqb, &d));
        let mut parts = dr.gun_parts();
        parts.sort();
        let mut want = cqb.clone();
        want.sort();
        assert_eq!(parts, want);
        assert_eq!(dr.choice().attachments.len(), 6, "the loadout sends them");
        // another gun's preset switches the slot's gun
        assert!(dr.apply_gun_preset("hx9_hornet", &["optic_reddot".into()], &d));
        assert_eq!(dr.gun(), "hx9_hornet");
        assert_eq!(dr.equipped(AttachmentCategory::Optic, &d).map(|a| a.id.as_str()), Some("optic_reddot"));
        assert!(dr.slot_parts(WeaponSlot::Primary).contains(&"optic_reddot".to_string()));
        // a pistol preset does not go in the PRIMARY
        assert!(!dr.apply_gun_preset("fp57_wren", &[], &d));
        assert_eq!(dr.gun(), "hx9_hornet");
        // but it does in the SIDEARM
        assert!(dr.set_editing(WeaponSlot::Sidearm));
        assert!(dr.apply_gun_preset("hc50_mastiff", &["laser".into()], &d));
        assert_eq!(dr.slot_gun(WeaponSlot::Sidearm), Some("hc50_mastiff"));
        assert!(dr.slot_parts(WeaponSlot::Sidearm).contains(&"laser".to_string()));
        // SKYSHOT's own loadout takes no preset
        let v = d.rules.variant(vetf_sim::data::Variant::Skyshot).and_then(|r| r.fixed_loadout.as_ref()).unwrap();
        let mut sky = Draft::for_variant(v, &BTreeMap::new(), &d, "kestrel");
        assert!(!sky.apply_gun_preset("vk50_warden", &[], &d));
    }

    #[test]
    fn a_pick_pushes_over_only_when_it_adds_to_an_overrun() {
        assert!(pushes_over(Some(8), 6, 9), "over");
        assert!(!pushes_over(Some(8), 6, 8), "exactly the total fits");
        assert!(pushes_over(Some(8), 9, 10), "further over");
        assert!(!pushes_over(Some(8), 11, 9), "cheaper, still over: not the culprit");
        assert!(!pushes_over(None, 0, 99), "no limit");
    }

    #[test]
    fn stats_follow_the_data() {
        let d = GameData::embedded();
        let mako = d.weapon("ar7_mako").unwrap();
        let def: Vec<_> =
            ["optic_holo", "mako_stock_standard", "mag_30"].iter().map(|i| d.attachment(i).unwrap()).collect();
        let s = weapon_stats(&d, mako, &def);
        assert!((s.ads_s - 0.13).abs() < 1e-5);
        assert_eq!((s.rpm, s.range_m, s.mag), (720.0, 35.0, 30));
        assert!((s.recoil_v - 100.0).abs() < 1e-4 && (s.mobility - 100.0).abs() < 1e-4);
        assert!((s.reload_s - 2.1).abs() < 1e-5);
        let grip = parts_with(&def, AttachmentCategory::Under, d.attachment("grip_t2"));
        let g = weapon_stats(&d, mako, &grip);
        assert!((g.ads_s - 0.13 * 1.03).abs() < 1e-5);
        let drum = parts_with(&def, AttachmentCategory::Mag, d.attachment("mag_drum60"));
        assert_eq!(weapon_stats(&d, mako, &drum).mag, 60);
        assert_eq!(weapon_stats(&d, d.weapon("vk50_warden").unwrap(), &[]).range_m, 60.0);
        assert_eq!(weapon_stats(&d, d.weapon("sk9_skink").unwrap(), &[]).range_m, 10.0);
    }
}
