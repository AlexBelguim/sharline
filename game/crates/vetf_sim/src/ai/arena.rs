//! The arena (design/systems/AI_REWORK.md section 9): a headless match for measuring how bots behave. Real movement
//! ([`crate::player::step`]: the same code a player's input goes through), the real guns, hit boxes and damage flow,
//! bots against bots and against scripted players, on a box arena with cover or on a real map. It drives each bot the
//! way the host does (`val_etf/src/bots.rs` `drive_bots`) and records what the playtests asked about: how much of a
//! fight is sideways strafing, how far bots walk out of combat, how long from the first hit to cover, whether they lose
//! track of someone who breaks line of sight, and how long a kill takes per skill.
//!
//! Test-only. The table: `cargo test -p vetf_sim arena_table -- --ignored --nocapture`.

use super::nav::WalkGrid;
use super::squad::{Callout, Member, Squads};
use super::{Body, BotSkill, Gait, Noise, move_noise};
use crate::GameData;
use crate::bot::{BotBody, BotBrain, BotSees, BotTuning, BotWorld, Hit, Lob, kit_of};
use crate::combat::{Health, resolve_hit};
use crate::data::Mode;
use crate::hitbox::{Pose, raycast};
use crate::input::{Buttons, InputFrame, yaw_basis};
use crate::items::ItemState;
use crate::level::{Level, SpawnPoint, Team};
use crate::movement::MoveState;
use crate::movement::collision::{Brush, BrushKind};
use crate::player::{Loadout, Wounds};
use crate::shield::ShieldState;
use crate::weapon::{Shot, WeaponAction, WeaponState, shot_direction, shot_seed};
use glam::{Vec2, Vec3};

/// What a scripted player does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Script {
    /// Stands where it is.
    Still,
    /// Aims at `target`'s chest with a steady hand and fires from `from_s` for `fire_s`; then sprints to `via`, turns,
    /// walks on (silent) to `hide` and stays there.
    HitAndHide { target: u64, from_s: f32, fire_s: f32, via: Vec3, hide: Vec3 },
    /// Aims at `target` and fires whenever it sees it (a steady hand; it never moves).
    Sentry { target: u64 },
    /// Fires where it looks from `from_s` for `fire_s` (a noise; it never moves).
    Noise { from_s: f32, fire_s: f32 },
}

/// What one bot did (ticks unless said otherwise).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    pub alive: u32,
    /// With a target it is on.
    pub fight: u32,
    /// In a fight and moving mostly sideways to the line to its target.
    pub strafe: u32,
    /// In a fight and moving at all.
    pub fight_moving: u32,
    /// In a fight with the target more than 20 m away, and strafing then.
    pub fight_far: u32,
    pub strafe_far: u32,
    /// Out of a fight: ticks, metres walked, ticks within 2 m of its spawn.
    pub calm: u32,
    pub calm_m: f32,
    pub calm_at_spawn: u32,
    /// The first health hit of each life, and the first tick after it out of its attacker's sight (s; the pair is
    /// pushed when cover is reached, or with `f32::INFINITY` when it died or the run ended first).
    pub hit_to_cover_s: Vec<f32>,
    /// Seconds from its first shot at a target to that target's death.
    pub kill_s: Vec<f32>,
    pub kills: u32,
    pub deaths: u32,
    pub shots: u32,
    /// Grenades thrown, items used to the end.
    pub throws: u32,
    pub heals: u32,
    /// Ticks in each plan (by its label).
    pub plans: std::collections::BTreeMap<&'static str, u32>,
}

impl Stats {
    pub fn strafe_share(&self) -> f32 {
        self.strafe as f32 / self.fight.max(1) as f32
    }

    pub fn strafe_far_share(&self) -> f32 {
        self.strafe_far as f32 / self.fight_far.max(1) as f32
    }

    pub fn fight_moving_share(&self) -> f32 {
        self.fight_moving as f32 / self.fight.max(1) as f32
    }

    pub fn calm_m_per_min(&self, dt: f32) -> f32 {
        self.calm_m / (self.calm.max(1) as f32 * dt / 60.0)
    }

    pub fn at_spawn_share(&self) -> f32 {
        self.calm_at_spawn as f32 / self.calm.max(1) as f32
    }
}

/// One player of the arena: a bot (a brain) or a scripted one.
pub struct Agent {
    pub id: u64,
    pub team: Option<Team>,
    pub loadout: Loadout,
    pub mv: MoveState,
    pub yaw: f32,
    pub pitch: f32,
    pub ws: WeaponState,
    pub items: ItemState,
    pub wounds: Wounds,
    pub health: Health,
    pub shield: ShieldState,
    pub brain: Option<BotBrain>,
    pub skill: BotSkill,
    pub script: Script,
    pub spawn: SpawnPoint,
    pub stats: Stats,
    /// Never dies (a target for kill-time runs keeps its shield off and its health counted instead).
    pub immortal: bool,
    last_shot: Option<Shot>,
    hit: Option<Hit>,
    since_shot_s: f32,
    respawn_s: f32,
    /// This life's first health hit: when, by whom, and whether cover was reached already.
    first_hit: Option<(f32, u64, bool)>,
    /// Its first shot at each target this life (the target's id, when).
    first_shot_at: Option<(u64, f32)>,
    last_plan: &'static str,
    /// A scripted player's leg (0: to `via`, 1: to `hide`).
    leg: u8,
}

impl Agent {
    pub fn dead(&self) -> bool {
        self.health.dead
    }

    pub fn feet(&self) -> Vec3 {
        self.mv.pos
    }

    pub fn eye(&self) -> Vec3 {
        self.mv.eye_pos()
    }

    fn pose(&self, d: &GameData) -> Pose {
        Pose::new(self.mv.pos, self.yaw, self.mv.stance).with_body(self.loadout.body(d))
    }

    pub fn chest(&self, d: &GameData) -> Vec3 {
        Body::of_pose(d, self.id, &self.pose(d), Vec3::ZERO, Gait::Still).chest
    }
}

/// A headless match.
pub struct Arena {
    pub d: GameData,
    pub t: BotTuning,
    pub level: Level,
    pub mode: Mode,
    pub agents: Vec<Agent>,
    pub secs: f32,
    /// Dead players come back at their spawn after this long (s); `None`: they stay down.
    pub respawn_s: Option<f32>,
    /// The first player's id (a bot's id seeds its brain: another base, another run).
    pub id_base: u64,
    /// The first footwork (`think` + `fight_legs`, as the host drove bots before the rework): the "before" column.
    pub legacy: bool,
    /// The walk grid ([`Arena::build_nav`]).
    pub nav: Option<WalkGrid>,
    pub squads: Squads,
    /// Every line spoken: when, in which squad, what.
    pub said: Vec<(f32, Option<u32>, Callout)>,
    /// Every grenade thrown: who, the launch.
    pub thrown: Vec<(u64, crate::throwable::Launch)>,
    /// A grenade about to go off (every bot within 7 m is told).
    pub danger: Option<Vec3>,
    /// Wall-clock seconds spent in the bots' brains and the squads (the host's cost of the AI), and the ticks run.
    pub brain_s: f64,
    pub ticks: u32,
    /// Bots never run out: a gun with no round and no magazine left is given a fresh set (duels and kill-time runs,
    /// where nobody dies to get one).
    pub endless_ammo: bool,
    /// With `trace` on: every change of plan (when, who, the plan, where, health share, its cover, sees its target).
    pub trace: bool,
    pub log: Vec<String>,
}

/// A 70 x 50 m yard with a wall round it and cover in it: two tall crates either side of the middle, a long low wall,
/// and pillars near each end. Team A spawns at the west end, team B at the east end.
pub fn yard() -> Level {
    let mut level = Level { name: "arena_yard".into(), kill_y: -20.0, ..Default::default() };
    let w = &mut level.world;
    let solid = |min: [f32; 3], max: [f32; 3]| Brush::cuboid(Vec3::from(min), Vec3::from(max), BrushKind::Solid);
    w.push(solid([-36.0, -1.0, -26.0], [36.0, 0.0, 26.0]));
    for (min, max) in [
        ([-36.0, 0.0, -26.0], [36.0, 4.0, -25.0]),
        ([-36.0, 0.0, 25.0], [36.0, 4.0, 26.0]),
        ([-36.0, 0.0, -26.0], [-35.0, 4.0, 26.0]),
        ([35.0, 0.0, -26.0], [36.0, 4.0, 26.0]),
        // tall crates (full cover)
        ([-8.0, 0.0, -12.0], [-5.0, 2.6, -6.0]),
        ([5.0, 0.0, 6.0], [8.0, 2.6, 12.0]),
        ([-2.0, 0.0, -2.0], [2.0, 2.6, 2.0]),
        // a long low wall (crouch cover)
        ([-12.0, 0.0, 8.0], [-2.0, 1.1, 8.6]),
        ([2.0, 0.0, -8.6], [12.0, 1.1, -8.0]),
        // pillars near each end
        ([-22.0, 0.0, -3.0], [-20.5, 3.0, -1.5]),
        ([-22.0, 0.0, 10.0], [-20.5, 3.0, 11.5]),
        ([-22.0, 0.0, -14.0], [-20.5, 3.0, -12.5]),
        ([20.5, 0.0, 1.5], [22.0, 3.0, 3.0]),
        ([20.5, 0.0, -11.5], [22.0, 3.0, -10.0]),
        ([20.5, 0.0, 12.5], [22.0, 3.0, 14.0]),
    ] {
        w.push(solid(min, max));
    }
    w.build_index();
    for k in 0..5 {
        let z = -16.0 + 8.0 * k as f32;
        // Facing east (+X): yaw 3/2 pi; facing west: pi / 2.
        level.spawns.push(SpawnPoint {
            pos: Vec3::new(-31.0, 0.0, z),
            yaw: std::f32::consts::PI * 1.5,
            team: Some(Team::A),
        });
        level.spawns.push(SpawnPoint {
            pos: Vec3::new(31.0, 0.0, z),
            yaw: std::f32::consts::FRAC_PI_2,
            team: Some(Team::B),
        });
    }
    level
}

fn view_move(yaw: f32, dir: Vec3) -> Vec2 {
    let (forward, right) = yaw_basis(yaw);
    Vec2::new(dir.dot(right), dir.dot(forward)).clamp_length_max(1.0)
}

fn hostile(a: Option<Team>, b: Option<Team>) -> bool {
    a.is_none() || b.is_none() || a != b
}

impl Arena {
    pub fn new(level: Level, mode: Mode) -> Self {
        Self {
            d: GameData::embedded(),
            t: BotTuning::embedded(),
            level,
            mode,
            agents: Vec::new(),
            secs: 0.0,
            respawn_s: None,
            id_base: 100,
            legacy: false,
            nav: None,
            squads: Squads::new(7),
            said: Vec::new(),
            thrown: Vec::new(),
            danger: None,
            brain_s: 0.0,
            ticks: 0,
            endless_ammo: false,
            trace: false,
            log: Vec::new(),
        }
    }

    /// The bots' cost a tick, in milliseconds (wall clock: only a release build's number means anything).
    pub fn brain_ms_per_tick(&self) -> f64 {
        self.brain_s * 1000.0 / self.ticks.max(1) as f64
    }

    pub fn dt(&self) -> f32 {
        self.d.tick_dt()
    }

    /// Build the map's walk grid from its spawns (and the players already placed).
    pub fn build_nav(&mut self) {
        let mut seeds: Vec<Vec3> = self.level.spawns.iter().map(|s| s.pos).collect();
        seeds.extend(self.agents.iter().map(|a| a.spawn.pos));
        self.nav = Some(WalkGrid::build(&self.level.world, &seeds, &self.t.nav, self.level.kill_y));
    }

    fn fresh(&self, id: u64, team: Option<Team>, spawn: SpawnPoint) -> Agent {
        let d = &self.d;
        let loadout = Loadout::default_for(d, self.mode);
        let mut ws = WeaponState::new(d, &loadout.weapon);
        ws.action = WeaponAction::Ready;
        Agent {
            id,
            team,
            mv: MoveState::spawn(spawn.pos, 0.0),
            yaw: spawn.yaw,
            pitch: 0.0,
            ws,
            items: ItemState::for_loadout(&loadout),
            wounds: Wounds::default(),
            health: Health::new(d.armor.zone_hp),
            shield: ShieldState::full(&loadout.tank),
            loadout,
            brain: None,
            skill: BotSkill::Regular,
            script: Script::Still,
            spawn,
            stats: Stats::default(),
            immortal: false,
            last_shot: None,
            hit: None,
            since_shot_s: f32::INFINITY,
            respawn_s: 0.0,
            first_hit: None,
            first_shot_at: None,
            last_plan: "",
            leg: 0,
        }
    }

    /// Add a bot of `skill` at `spawn`. Returns its index.
    pub fn add_bot(&mut self, team: Option<Team>, spawn: SpawnPoint, skill: BotSkill) -> usize {
        let id = self.id_base + self.agents.len() as u64;
        let mut a = self.fresh(id, team, spawn);
        a.brain = Some(BotBrain::new(spawn.yaw, 0.0, id).with_persona(self.t.deal_persona(id)));
        a.skill = skill;
        self.agents.push(a);
        self.agents.len() - 1
    }

    /// Add a scripted player at `spawn`. Returns its index.
    pub fn add_script(&mut self, team: Option<Team>, spawn: SpawnPoint, script: Script) -> usize {
        let id = self.id_base + self.agents.len() as u64;
        let mut a = self.fresh(id, team, spawn);
        a.script = script;
        self.agents.push(a);
        self.agents.len() - 1
    }

    /// Fill both teams from the level's team spawns: `per_team` bots a side.
    pub fn add_teams(&mut self, per_team: usize, skill: BotSkill) {
        for team in [Team::A, Team::B] {
            let spawns: Vec<SpawnPoint> = self.level.spawns.iter().filter(|s| s.team == Some(team)).copied().collect();
            for k in 0..per_team {
                self.add_bot(Some(team), spawns[k % spawns.len()], skill);
            }
        }
    }

    pub fn run(&mut self, secs: f32) {
        let ticks = (secs / self.dt()) as u32;
        for _ in 0..ticks {
            self.step();
        }
    }

    /// One fixed tick: gather what the senses get, each brain's input, the players' step, the shots.
    pub fn step(&mut self) {
        let dt = self.dt();
        let d = &self.d;
        let t = &self.t;
        let speed = &d.movement.speed;
        let hold = 1.0 / t.sight.idle_hz.max(0.1);
        // Respawns.
        if let Some(wait) = self.respawn_s {
            for i in 0..self.agents.len() {
                if self.agents[i].dead() {
                    self.agents[i].respawn_s += dt;
                    if self.agents[i].respawn_s >= wait {
                        let old = &self.agents[i];
                        let mut a = self.fresh(old.id, old.team, old.spawn);
                        a.stats = old.stats.clone();
                        a.skill = old.skill;
                        a.script = old.script;
                        a.immortal = old.immortal;
                        if let Some(b) = &old.brain {
                            a.brain = Some(BotBrain::new(a.yaw, 0.0, a.id).with_persona(b.tactics.persona));
                        }
                        self.agents[i] = a;
                    }
                }
            }
        }
        // What the senses get.
        let mut bodies: Vec<(Option<Team>, Body)> = Vec::new();
        let mut noises: Vec<Noise> = Vec::new();
        for a in &self.agents {
            if a.dead() {
                continue;
            }
            let mut b = Body::of_pose(d, a.id, &a.pose(d), a.mv.vel, Gait::of(&a.mv, speed.jog));
            let steps = move_noise(&d.movement.noise_radius_m, &a.mv, speed.walk, speed.jog, false);
            if steps > 0.0 {
                noises.push(Noise { from: a.id, at: a.mv.pos, radius_m: steps });
            }
            if a.since_shot_s <= hold {
                b.firing = true;
                let r = a.loadout.held(&a.ws).spec(d).noise_m.unwrap_or(t.hearing.gun_default_m);
                noises.push(Noise { from: a.id, at: a.eye(), radius_m: r });
            }
            bodies.push((a.team, b));
        }
        // The squads.
        let clock = std::time::Instant::now();
        if !self.legacy {
            let alive: Vec<Member> = self
                .agents
                .iter()
                .filter(|a| a.brain.is_some() && !a.dead())
                .map(|a| Member { id: a.id, team: a.team, pos: a.mv.pos })
                .collect();
            self.squads.sync(&self.t.squads, &alive);
            self.squads.tick(&self.t.squads, self.nav.as_ref(), dt);
        }
        self.brain_s += clock.elapsed().as_secs_f64();
        self.ticks += 1;
        let weak: Vec<u64> = self
            .agents
            .iter()
            .filter(|a| {
                !a.dead() && (!a.shield.is_up() || kit_of(d, &a.loadout, &a.items, &a.health, &a.shield).1 < 0.5)
            })
            .map(|a| a.id)
            .collect();
        // Inputs.
        let half =
            Vec3::new(d.movement.capsule.radius, d.movement.capsule.height_stand * 0.5, d.movement.capsule.radius);
        let mut inputs: Vec<InputFrame> = Vec::with_capacity(self.agents.len());
        for i in 0..self.agents.len() {
            if self.agents[i].dead() {
                inputs.push(InputFrame::default());
                continue;
            }
            let (id, team) = (self.agents[i].id, self.agents[i].team);
            let enemies: Vec<Body> =
                bodies.iter().filter(|(tm, b)| b.id != id && hostile(team, *tm)).map(|(_, b)| *b).collect();
            let heard: Vec<Noise> = noises
                .iter()
                .filter(|n| n.from != id && bodies.iter().any(|(tm, b)| b.id == n.from && hostile(team, *tm)))
                .copied()
                .collect();
            let input = if self.agents[i].brain.is_some() {
                let clock = std::time::Instant::now();
                let f = if self.legacy {
                    self.drive_bot(i, &enemies, &heard, half, dt)
                } else {
                    self.drive_new(i, &enemies, &heard, &weak, half, dt)
                };
                self.brain_s += clock.elapsed().as_secs_f64();
                f
            } else {
                self.drive_script(i, &bodies)
            };
            inputs.push(input);
        }
        // The players' step and their shots.
        let mut shots: Vec<(usize, Shot, Vec3, Vec3)> = Vec::new();
        for (i, input) in inputs.iter().enumerate() {
            let a = &mut self.agents[i];
            if a.dead() {
                continue;
            }
            a.since_shot_s += dt;
            if self.endless_ammo && a.ws.mag() == 0 && a.ws.next_slot().is_none() {
                a.ws = WeaponState::new(&self.d, &a.loadout.weapon);
                a.ws.action = WeaponAction::Ready;
            }
            a.yaw = input.yaw;
            a.pitch = input.pitch;
            let before = a.mv.pos;
            let ev = crate::player::step(
                &self.d,
                &self.level,
                &a.loadout,
                &mut a.mv,
                &mut a.ws,
                &mut a.items,
                &mut a.wounds,
                input,
            );
            if let Some((slot, zone)) = ev.items.finished {
                let spec = self.d.items.spec(&a.loadout.kit[slot as usize]);
                let wear = a.loadout.wear(&self.d);
                crate::items::apply(spec, zone, &mut a.health, &self.d.shield, &a.loadout.tanks(), &mut a.shield, wear);
                a.stats.heals += 1;
            }
            if let Some(l) = ev.throw.launched {
                a.stats.throws += 1;
                self.thrown.push((a.id, l));
            }
            a.wounds.tag_slow_s = (a.wounds.tag_slow_s - dt).max(0.0);
            if a.mv.pos.y < self.level.kill_y {
                a.health.dead = true;
            }
            // What it did, for the table.
            let moved = Vec3::new(a.mv.pos.x - before.x, 0.0, a.mv.pos.z - before.z);
            a.stats.alive += 1;
            let in_fight = a.brain.as_ref().is_some_and(|b| b.target.is_some());
            let target_at = a.brain.as_ref().and_then(|b| b.target_at);
            // On its way somewhere (cover, a peek, a push): that is not strafing.
            let going = a.brain.as_ref().is_some_and(|b| {
                use super::plan::Plan;
                b.legs.walking()
                    || matches!(
                        b.tactics.plan,
                        Plan::ToCover { .. } | Plan::Peek { .. } | Plan::Push | Plan::Flank { .. } | Plan::Dodge { .. }
                    )
            });
            if let Some(b) = &a.brain {
                let label = b.tactics.plan.label();
                *a.stats.plans.entry(label).or_default() += 1;
                if self.trace && label != a.last_plan {
                    a.last_plan = label;
                    let hp: f32 = a.health.hp.iter().map(|(_, h)| *h).sum();
                    self.log.push(format!(
                        "{:6.2} s  {:>4}  {:<11} at ({:6.1}, {:6.1})  hp {:5.1}  cover {:?}  target {:?}  speed {:.1}",
                        self.secs,
                        a.id,
                        label,
                        a.mv.pos.x,
                        a.mv.pos.z,
                        hp,
                        b.tactics.cover_at().map(|c| (c.x, c.z)),
                        b.target,
                        a.mv.horizontal_speed(),
                    ));
                }
            }
            if in_fight {
                a.stats.fight += 1;
                let far =
                    target_at.is_some_and(|at| Vec3::new(at.x - a.mv.pos.x, 0.0, at.z - a.mv.pos.z).length() > 20.0);
                a.stats.fight_far += far as u32;
                let v = moved / dt;
                if v.length() > 1.0 {
                    a.stats.fight_moving += 1;
                    if let Some(at) = target_at.filter(|_| !going) {
                        let line = Vec3::new(at.x - a.mv.pos.x, 0.0, at.z - a.mv.pos.z).normalize_or_zero();
                        let along = v.dot(line).abs();
                        let across = (v - line * v.dot(line)).length();
                        if across > along && across > 1.0 {
                            a.stats.strafe += 1;
                            a.stats.strafe_far += far as u32;
                        }
                    }
                }
            } else if a.brain.is_some() {
                a.stats.calm += 1;
                a.stats.calm_m += moved.length();
                if a.mv.pos.distance(a.spawn.pos) < 2.0 {
                    a.stats.calm_at_spawn += 1;
                }
            }
            if let Some(shot) = ev.weapon.shot {
                a.since_shot_s = 0.0;
                a.last_shot = Some(shot);
                a.stats.shots += 1;
                let (ay, ap) = shot.aim(input.yaw, input.pitch);
                let dir = shot_direction(ay, ap, shot.spread_deg, shot_seed(a.id, shot.seq));
                shots.push((i, shot, a.mv.eye_pos(), dir));
            }
        }
        self.secs += dt;
        let now = self.secs;
        for (i, shot, eye, dir) in shots {
            let wall = self.level.world.raycast(eye, dir, 300.0).map_or(300.0, |(d, _)| d);
            let (sid, steam) = (self.agents[i].id, self.agents[i].team);
            let mut best: Option<(usize, crate::zone::Zone, f32)> = None;
            for (j, v) in self.agents.iter().enumerate() {
                if j == i || v.dead() || !hostile(steam, v.team) {
                    continue;
                }
                if let Some((zone, at)) = raycast(&self.d, &v.pose(&self.d), eye, dir, wall)
                    && best.is_none_or(|b| at < b.2)
                {
                    best = Some((j, zone, at));
                }
            }
            // Who it was shooting at (for the kill time): its brain's target, else whoever the round met.
            let aimed = self.agents[i].brain.as_ref().and_then(|b| b.target).or(best.map(|b| self.agents[b.0].id));
            if let Some(tid) = aimed
                && self.agents[i].first_shot_at.is_none_or(|(id, _)| id != tid)
            {
                self.agents[i].first_shot_at = Some((tid, now));
            }
            let Some((j, zone, range)) = best else { continue };
            let gun = self.agents[i].loadout.gun(shot.slot).unwrap_or(&self.agents[i].loadout.weapon).clone();
            let (spec, ammo) = (gun.spec(&self.d), gun.ammo(shot.ammo_slot).clone());
            let from = eye;
            let rules = self.d.rules.rulesets.get(self.mode);
            let v = &mut self.agents[j];
            let spill = self.d.weapons.spill_to_torso;
            let hp_before: f32 = v.health.hp.iter().map(|(_, h)| *h).sum();
            let r = resolve_hit(spec, &ammo, range, zone, &spill, &v.loadout.tank, &mut v.shield, &mut v.health, 1.0);
            v.wounds.sync(&mut v.health, &rules);
            if v.immortal {
                v.health.dead = false;
            }
            if r.to_hp > 0.0 {
                v.wounds.tag_slow_s = v.wounds.tag_slow_s.max(self.d.combat.wounded.tag_slow_s);
            }
            let hp_after: f32 = v.health.hp.iter().map(|(_, h)| *h).sum();
            let health = hp_after < hp_before - 0.01;
            v.hit = Some(Hit { from: Some((sid, from)), health: health || v.hit.is_some_and(|h| h.health) });
            if health && v.first_hit.is_none() {
                v.first_hit = Some((now, sid, false));
            }
            if v.health.dead {
                v.stats.deaths += 1;
                v.respawn_s = 0.0;
                if let Some((_, _, false)) = v.first_hit {
                    v.stats.hit_to_cover_s.push(f32::INFINITY);
                }
                let vid = v.id;
                let fresh = self.endless_ammo.then(|| {
                    let mut ws = WeaponState::new(&self.d, &self.agents[i].loadout.weapon);
                    ws.action = WeaponAction::Ready;
                    ws
                });
                let k = &mut self.agents[i];
                if let Some(ws) = fresh {
                    k.ws = ws;
                }
                k.stats.kills += 1;
                if let Some((tid, at)) = k.first_shot_at
                    && tid == vid
                {
                    k.stats.kill_s.push(now - at);
                }
                k.first_shot_at = None;
            }
        }
        // Cover reached: out of the first attacker's sight.
        for i in 0..self.agents.len() {
            let Some((at, by, false)) = self.agents[i].first_hit else { continue };
            if self.agents[i].dead() {
                continue;
            }
            let Some(attacker) = self.agents.iter().find(|a| a.id == by && !a.dead()) else { continue };
            let chest = self.agents[i].chest(&self.d);
            let head = self.agents[i].eye();
            let eye = attacker.eye();
            if !self.level.world.line_of_sight(eye, chest) && !self.level.world.line_of_sight(eye, head) {
                self.agents[i].stats.hit_to_cover_s.push(now - at);
                self.agents[i].first_hit = Some((at, by, true));
            }
        }
    }

    /// Close the books at the end of a run: a hit that never reached cover counts as never.
    pub fn finish(&mut self) {
        for a in &mut self.agents {
            if let Some((_, _, false)) = a.first_hit {
                a.stats.hit_to_cover_s.push(f32::INFINITY);
                a.first_hit = None;
            }
        }
    }

    /// One bot's input, the way the host builds it (`val_etf/src/bots.rs` `drive_bots`).
    fn drive_bot(&mut self, i: usize, enemies: &[Body], heard: &[Noise], half: Vec3, dt: f32) -> InputFrame {
        let (d, t) = (&self.d, &self.t);
        let world = &self.level.world;
        let a = &mut self.agents[i];
        let skill = a.skill;
        let brain = a.brain.as_mut().expect("a bot");
        if let Some(shot) = a.last_shot.take() {
            brain.on_shot(t, skill, &shot);
        }
        let gun = a.loadout.held(&a.ws);
        let spec = gun.spec(d);
        let engage =
            if spec.is_sidearm() { t.sidearm_range_m.min(t.range_m) } else { t.engage_m(&spec.id).min(t.range_m) };
        let mut sight = |x: Vec3, y: Vec3| world.line_of_sight(x, y);
        let round = d.round(spec, gun.ammo(a.ws.loaded));
        let pierce = |x: Vec3, y: Vec3| {
            let len = x.distance(y);
            len > 0.0 && d.penetration.trace(world, x, (y - x) / len, len, round).alive_at(len)
        };
        let sees = BotSees {
            eye: a.mv.eye_pos(),
            moving: a.mv.horizontal_speed() > 0.5,
            enemies,
            noises: heard,
            hit: a.hit.take(),
            blind: false,
            engage_m: engage,
            capacity: gun.mag_capacity,
        };
        let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
        let mut frame = brain.think(t, skill, &sees, &mut bw, &a.ws, None, a.loadout.sidearm.is_some(), dt);
        let keep = t.legs.keep_for(engage);
        if let Some(legs) = brain.fight_legs(t, skill, world, a.mv.pos, half, keep, dt) {
            frame.movement = view_move(frame.yaw, legs.dir);
            frame.buttons.set(Buttons::CROUCH, legs.crouch);
        }
        frame
    }

    /// One bot's input from the whole brain ([`BotBrain::drive`]), the way the host builds it now.
    fn drive_new(
        &mut self,
        i: usize,
        enemies: &[Body],
        heard: &[Noise],
        weak: &[u64],
        half: Vec3,
        dt: f32,
    ) -> InputFrame {
        let Arena { d, t, level, agents, nav, squads, said, danger, .. } = self;
        let world = &level.world;
        let a = &mut agents[i];
        let skill = a.skill;
        let brain = a.brain.as_mut().expect("a bot");
        if let Some(shot) = a.last_shot.take() {
            brain.on_shot(t, skill, &shot);
        }
        let gun = a.loadout.held(&a.ws);
        let spec = gun.spec(d);
        let engage =
            if spec.is_sidearm() { t.sidearm_range_m.min(t.range_m) } else { t.engage_m(&spec.id).min(t.range_m) };
        let mut sight = |x: Vec3, y: Vec3| world.line_of_sight(x, y);
        let round = d.round(spec, gun.ammo(a.ws.loaded));
        let pierce = |x: Vec3, y: Vec3| {
            let len = x.distance(y);
            len > 0.0 && d.penetration.trace(world, x, (y - x) / len, len, round).alive_at(len)
        };
        let sees = BotSees {
            eye: a.mv.eye_pos(),
            moving: a.mv.horizontal_speed() > 0.5,
            enemies,
            noises: heard,
            hit: a.hit.take(),
            blind: false,
            engage_m: engage,
            capacity: gun.mag_capacity,
        };
        let (kit, health, shield) = kit_of(d, &a.loadout, &a.items, &a.health, &a.shield);
        let view = squads.view(&t.squads, a.id);
        let body = BotBody {
            feet: a.mv.pos,
            half,
            world,
            nav: nav.as_ref(),
            roam: true,
            health,
            shield,
            kit,
            using_item: a.items.using.is_some(),
            danger: danger.filter(|g| g.distance(a.mv.pos) < t.tactics.dodge_m),
            weak,
            squad: view.as_ref(),
            goal: None,
            throw_lob: Some(Lob::of_throw(&d.throwables)),
            door_near: false,
        };
        let mut bw = BotWorld { sight: &mut sight, pierce: &pierce };
        let out = brain.drive(t, skill, &sees, &mut bw, &a.ws, None, a.loadout.sidearm.is_some(), &body, dt);
        if let Some(c) = squads.report(&t.squads, &t.callouts, a.id, &out.report) {
            said.push((squads.now, squads.squad_of(c.from), c));
        }
        out.frame
    }

    /// A scripted player's input.
    fn drive_script(&mut self, i: usize, bodies: &[(Option<Team>, Body)]) -> InputFrame {
        let a = &self.agents[i];
        let mut f = InputFrame { yaw: a.yaw, pitch: a.pitch, ..Default::default() };
        let mut leg = a.leg;
        let aim_at = |f: &mut InputFrame, target: u64| -> bool {
            let Some((_, b)) = bodies.iter().find(|(_, b)| b.id == target) else { return false };
            let (yaw, pitch) = super::aim_angles(a.eye(), b.chest);
            f.yaw = yaw;
            f.pitch = pitch;
            self.level.world.line_of_sight(a.eye(), b.chest)
        };
        match a.script {
            Script::Still => {}
            Script::Noise { from_s, fire_s } => {
                f.buttons.set(Buttons::FIRE, self.secs >= from_s && self.secs < from_s + fire_s);
            }
            Script::Sentry { target } => {
                let sees = aim_at(&mut f, target);
                f.buttons.set(Buttons::FIRE, sees && a.ws.mag() > 0);
                f.buttons.set(Buttons::RELOAD, a.ws.mag() == 0 && self.secs.fract() < 0.05);
            }
            Script::HitAndHide { target, from_s, fire_s, via, hide } => {
                if self.secs < from_s {
                    aim_at(&mut f, target);
                } else if self.secs < from_s + fire_s {
                    let sees = aim_at(&mut f, target);
                    f.buttons.set(Buttons::FIRE, sees);
                } else {
                    let goal = if leg == 0 { via } else { hide };
                    let to = Vec3::new(goal.x - a.mv.pos.x, 0.0, goal.z - a.mv.pos.z);
                    if leg == 0 && to.length() <= 0.6 {
                        leg = 1;
                    }
                    if to.length() > 0.4 {
                        let dir = to.normalize();
                        f.yaw = super::aim_angles(Vec3::ZERO, dir).0;
                        f.pitch = 0.0;
                        f.movement = Vec2::new(0.0, 1.0);
                        f.buttons.set(Buttons::SPRINT, leg == 0);
                        f.buttons.set(Buttons::WALK, leg == 1);
                    }
                }
            }
        }
        self.agents[i].leg = leg;
        f
    }

    /// Every bot's stats pooled.
    pub fn pooled(&self) -> Stats {
        let mut s = Stats::default();
        for a in self.agents.iter().filter(|a| a.brain.is_some()) {
            let o = &a.stats;
            s.alive += o.alive;
            s.fight += o.fight;
            s.strafe += o.strafe;
            s.fight_moving += o.fight_moving;
            s.fight_far += o.fight_far;
            s.strafe_far += o.strafe_far;
            s.calm += o.calm;
            s.calm_m += o.calm_m;
            s.calm_at_spawn += o.calm_at_spawn;
            s.hit_to_cover_s.extend(o.hit_to_cover_s.iter().copied());
            s.kill_s.extend(o.kill_s.iter().copied());
            s.kills += o.kills;
            s.deaths += o.deaths;
            s.shots += o.shots;
            s.throws += o.throws;
            s.heals += o.heals;
            for (k, v) in &o.plans {
                *s.plans.entry(k).or_default() += v;
            }
        }
        s
    }
}

/// The median of `v` (infinite entries count; an empty list: NaN).
pub fn median(v: &[f32]) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s[s.len() / 2]
}

/// The share of `v` under `limit`.
pub fn share_under(v: &[f32], limit: f32) -> f32 {
    v.iter().filter(|x| **x < limit).count() as f32 / v.len().max(1) as f32
}
