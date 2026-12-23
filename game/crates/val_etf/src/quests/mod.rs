//! Quests (DIRECTION_LOG 84): the story told in raids. `quests.ron` has them; this keeps the player's progress
//! (`quests.ron` in the config folder), follows the tracked quest during a raid, and offers it to the menu's Quests page
//! and the HUD.
//!
//! Each player's own game follows their quest: a step is somewhere they stood, a container they opened, or getting out.
//! Nothing is paid out for one yet, so the host has nothing to check.

use crate::AppState;
use crate::config::CurrentLevel;
use crate::hud_pieces::{HudTracker, Step as HudStep, StepState};
use bevy::prelude::*;
use lightyear::prelude::Controlled;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;
use vetf_net::raid::{RaidSeat, RaidState};
use vetf_net::{PlayerInventory, PlayerMove, Vitals, WorldContainer};
use vetf_sim::campaign::MissionPhase;
use vetf_sim::raid::to_design;

pub struct QuestPlugin;

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(QuestLog::load())
            .add_systems(OnEnter(AppState::InGame), |mut log: ResMut<QuestLog>| log.lost())
            .add_systems(Update, (follow, missions, track_on_hud).chain().run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), |mut log: ResMut<QuestLog>| log.lost());
    }
}

// ---------------------------------------------------------------------------------------------- data

/// A box in the map's design frame.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Area((f32, f32, f32), (f32, f32, f32));

impl Area {
    pub fn holds(&self, p: Vec3) -> bool {
        let (a, b) = (Vec3::from(self.0), Vec3::from(self.1));
        p.cmpge(a).all() && p.cmple(b).all()
    }

    pub fn middle(&self) -> Vec3 {
        (Vec3::from(self.0) + Vec3::from(self.1)) * 0.5
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum What {
    Reach(Area),
    Search(Area),
    GetOut,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub text: String,
    pub what: What,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quest {
    pub id: String,
    pub title: String,
    /// The map its steps are on (a film has none).
    #[serde(default)]
    pub map: String,
    pub place: String,
    #[serde(default)]
    pub after: Vec<String>,
    /// A campaign mission, played alone and offline: done when it is won.
    #[serde(default)]
    pub mission: Option<String>,
    /// A film, played over the menu: done when it ends or is skipped.
    #[serde(default)]
    pub film: Option<String>,
    pub story: String,
    #[serde(default)]
    pub steps: Vec<Step>,
    pub found: String,
}

impl Quest {
    /// Followed step by step in raids, and counted by the season: not a mission or a film.
    pub fn in_raids(&self) -> bool {
        self.mission.is_none() && self.film.is_none()
    }

    /// How many steps finish it. A mission is one, and so is a film.
    fn len(&self) -> usize {
        if self.in_raids() { self.steps.len() } else { 1 }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestBook {
    pub season: String,
    pub quests: Vec<Quest>,
}

impl QuestBook {
    pub fn get() -> &'static QuestBook {
        static BOOK: OnceLock<QuestBook> = OnceLock::new();
        BOOK.get_or_init(|| {
            ron::from_str(include_str!("../../../../assets/data/quests.ron")).expect("the built-in quests.ron is valid")
        })
    }

    pub fn quest(&self, id: &str) -> Option<&Quest> {
        self.quests.iter().find(|q| q.id == id)
    }

    /// The quests the season counts: the ones followed in raids.
    pub fn season(&self) -> impl Iterator<Item = &Quest> {
        self.quests.iter().filter(|q| q.in_raids())
    }
}

// ---------------------------------------------------------------------------------------------- progress

/// How a quest stands for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Others come first.
    Locked,
    Open,
    Done,
}

/// The player's progress: how many steps of each quest are done, and the one they follow.
#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuestLog {
    steps: BTreeMap<String, usize>,
    pub tracked: Option<String>,
    /// The step to fall back to if this raid is lost: what was searched is carried until the player is out.
    #[serde(skip)]
    carried_from: Option<usize>,
    /// The film quests whose film could not be shown since the game started: still open, but they hold nothing up.
    #[serde(skip)]
    unseen: BTreeSet<String>,
}

/// What happened to the player this frame, as quests see it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Moment {
    /// Where they stand, in the design frame.
    pub at: Vec3,
    /// The container they have open, where it stands.
    pub open: Option<Vec3>,
    pub dead: bool,
    /// Out through an extract.
    pub out: bool,
}

impl QuestLog {
    const FILE: &'static str = "quests.ron";

    /// The saved progress; a new player follows the first quest.
    fn load() -> Self {
        let mut log: Self = crate::user_config::load_or_default(Self::FILE);
        let book = QuestBook::get();
        log.past_the_films(book);
        if log.tracked.as_deref().is_none_or(|t| book.quest(t).is_none()) {
            log.track_next(book);
        }
        log
    }

    /// A player who has finished a quest is past the films: they stay to be watched, and hold nothing up.
    fn past_the_films(&mut self, book: &QuestBook) {
        if book.quests.iter().any(|q| self.done(q)) {
            for q in book.quests.iter().filter(|q| q.film.is_some()) {
                self.steps.insert(q.id.clone(), 1);
            }
        }
    }

    pub fn save(&self) {
        if let Err(e) = crate::user_config::save(Self::FILE, &self.kept()) {
            warn!("cannot save the quests: {e}");
        }
    }

    /// What survives if the raid is lost now.
    fn kept(&self) -> Self {
        let mut k = self.clone();
        k.lost();
        k
    }

    /// The raid is over without getting out: what was carried is gone.
    fn lost(&mut self) {
        if let (Some(back), Some(id)) = (self.carried_from.take(), self.tracked.clone()) {
            self.steps.insert(id, back);
        }
    }

    pub fn steps_done(&self, q: &Quest) -> usize {
        self.steps.get(&q.id).copied().unwrap_or(0).min(q.len())
    }

    pub fn done(&self, q: &Quest) -> bool {
        self.steps_done(q) == q.len()
    }

    pub fn standing(&self, book: &QuestBook, q: &Quest) -> Standing {
        if self.done(q) {
            Standing::Done
        } else if q.after.iter().filter_map(|id| book.quest(id)).all(|b| self.done(b) || self.unseen(b)) {
            Standing::Open
        } else {
            Standing::Locked
        }
    }

    pub fn finished(&self, book: &QuestBook) -> usize {
        book.season().filter(|q| self.done(q)).count()
    }

    /// Follow `id`, if it is open.
    pub fn track(&mut self, book: &QuestBook, id: &str) {
        if self.tracked.as_deref() != Some(id)
            && book.quest(id).is_some_and(|q| q.in_raids() && self.standing(book, q) == Standing::Open)
        {
            self.lost();
            self.tracked = Some(id.into());
            self.save();
        }
    }

    fn track_next(&mut self, book: &QuestBook) {
        self.tracked = book.season().find(|q| self.standing(book, q) == Standing::Open).map(|q| q.id.clone());
    }

    /// Mission `id` is won. True: that finished its quest.
    pub fn won(&mut self, book: &QuestBook, id: &str) -> bool {
        let Some(q) = book.quests.iter().find(|q| q.mission.as_deref() == Some(id)) else { return false };
        !self.done(q) && self.steps.insert(q.id.clone(), 1).is_none_or(|n| n == 0)
    }

    /// Film `id` could not be shown (its file is missing or broken). Its quest stays open, and the ones after it open
    /// too, so that nobody is held up. True: its quest was not done yet.
    pub fn not_shown(&mut self, book: &QuestBook, id: &str) -> bool {
        let Some(q) = book.quests.iter().find(|q| q.film.as_deref() == Some(id)) else { return false };
        !self.done(q) && {
            self.unseen.insert(q.id.clone());
            true
        }
    }

    /// Whether `q` is a film that could not be shown.
    pub fn unseen(&self, q: &Quest) -> bool {
        self.unseen.contains(&q.id) && !self.done(q)
    }

    /// Film `id` is over: seen or skipped. True: that finished its quest.
    pub fn watched(&mut self, book: &QuestBook, id: &str) -> bool {
        let Some(q) = book.quests.iter().find(|q| q.film.as_deref() == Some(id)) else { return false };
        !self.done(q) && self.steps.insert(q.id.clone(), 1).is_none_or(|n| n == 0)
    }

    /// The film that plays by itself: the first quest's, for a player who has finished nothing.
    pub fn first_film<'a>(&self, book: &'a QuestBook) -> Option<&'a str> {
        let film = book.quests.first()?.film.as_deref()?;
        (!book.quests.iter().any(|q| self.done(q))).then_some(film)
    }

    /// The first quest to do next, by its place in the book.
    pub fn first_left(&self, book: &QuestBook) -> usize {
        book.quests.iter().position(|q| !self.done(q) && !self.unseen(q)).unwrap_or(0)
    }

    /// The followed quest and the step it is on.
    pub fn current<'a>(&self, book: &'a QuestBook) -> Option<(&'a Quest, &'a Step)> {
        let q = book.quest(self.tracked.as_deref()?)?;
        Some((q, q.steps.get(self.steps_done(q))?))
    }

    /// Take the followed quest on by what happened. True: something changed.
    pub fn advance(&mut self, book: &QuestBook, map: &str, now: &Moment) -> bool {
        let Some((q, step)) = self.current(book).filter(|(q, _)| q.map == map) else { return false };
        if now.dead && !now.out {
            let had = self.carried_from.is_some();
            self.lost();
            return had;
        }
        let met = match step.what {
            What::Reach(a) => !now.out && a.holds(now.at),
            What::Search(a) => !now.out && now.open.is_some_and(|p| a.holds(p)),
            What::GetOut => now.out,
        };
        if !met {
            return false;
        }
        let at = self.steps_done(q);
        self.steps.insert(q.id.clone(), at + 1);
        match step.what {
            What::Search(_) => {
                self.carried_from.get_or_insert(at);
            }
            What::GetOut => self.carried_from = None,
            What::Reach(_) => {}
        }
        if self.done(q) {
            self.track_next(book);
        }
        true
    }
}

/// During a raid: where the player is and what they do, against the followed quest.
#[allow(clippy::type_complexity)]
fn follow(
    level: Option<Res<CurrentLevel>>,
    raids: Query<&RaidState>,
    me: Query<(&PlayerMove, &Vitals, Option<&RaidSeat>, &vetf_net::PlayerId), With<Controlled>>,
    inventories: Query<&PlayerInventory>,
    containers: Query<&WorldContainer>,
    mut log: ResMut<QuestLog>,
) {
    let (Some(level), Some((mv, v, seat, id))) = (level, me.iter().next()) else { return };
    if !raids.iter().any(|r| r.active) {
        return;
    }
    let open = inventories
        .iter()
        .find(|i| i.player == id.0)
        .and_then(|i| i.open.as_ref())
        .and_then(|o| containers.iter().find(|c| c.id == o.of))
        .map(|c| to_design(c.pos));
    let now = Moment { at: to_design(mv.0.pos), open, dead: v.health.dead, out: seat.is_some_and(|s| s.out.is_some()) };
    let mut next = log.clone();
    if next.advance(QuestBook::get(), &level.name, &now) {
        next.save();
        *log = next;
    }
}

/// A quest that is a mission is done when the mission is won.
fn missions(states: Query<&vetf_net::CampaignState, Changed<vetf_net::CampaignState>>, mut log: ResMut<QuestLog>) {
    for s in &states {
        if s.run.phase == MissionPhase::Won {
            let mut next = log.clone();
            if next.won(QuestBook::get(), &s.run.mission) {
                next.save();
                *log = next;
            }
        }
    }
}

/// The tracker's lines for the followed quest, in a raid on `map`: its steps up to the one it is on.
fn hud_lines(log: &QuestLog, book: &QuestBook, map: &str) -> HudTracker {
    let Some((q, _)) = log.current(book).filter(|(q, _)| q.map == map) else { return HudTracker::default() };
    let done = log.steps_done(q);
    let steps = q.steps[..=done].iter().enumerate().map(|(i, s)| HudStep {
        text: s.text.clone(),
        sub: None,
        state: if i < done { StepState::Done } else { StepState::Active },
        count: None,
        at: match s.what {
            What::Reach(a) if i == done => Some(vetf_sim::raid::to_bevy(a.middle())),
            _ => None,
        },
    });
    HudTracker { title: Some(q.title.clone()), steps: steps.collect() }
}

/// The followed quest on the HUD while a raid runs.
fn track_on_hud(
    level: Option<Res<CurrentLevel>>,
    raids: Query<&RaidState>,
    log: Res<QuestLog>,
    mut tracker: ResMut<HudTracker>,
    mut ours: Local<bool>,
) {
    let on = raids.iter().any(|r| r.active);
    let want = match level {
        Some(level) if on => hud_lines(&log, QuestBook::get(), &level.name),
        _ if *ours => HudTracker::default(),
        _ => return,
    };
    *ours = on;
    tracker.set_if_neq(want);
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = "harbour_front";

    fn at(step: &Step) -> Moment {
        match step.what {
            What::Reach(a) => Moment { at: a.middle(), ..default() },
            What::Search(a) => Moment { open: Some(a.middle()), ..default() },
            What::GetOut => Moment { out: true, dead: true, ..default() },
        }
    }

    fn finish(log: &mut QuestLog, book: &QuestBook, id: &str) {
        log.track(book, id);
        for s in &book.quest(id).unwrap().steps {
            assert!(log.advance(book, MAP, &at(s)), "{id}: {}", s.text);
        }
        assert!(log.done(book.quest(id).unwrap()));
    }

    #[test]
    fn the_quests_hang_together() {
        let book = QuestBook::get();
        for (i, q) in book.quests.iter().enumerate() {
            assert!(
                q.after.iter().all(|a| book.quests[..i].iter().any(|b| &b.id == a)),
                "{}: after an earlier one",
                q.id
            );
            if q.film.is_some() {
                assert!(q.steps.is_empty() && q.mission.is_none(), "{}", q.id);
                continue;
            }
            if let Some(id) = &q.mission {
                let m = crate::campaign::data().mission(id).unwrap_or_else(|| panic!("{}: no mission {id}", q.id));
                assert!(q.steps.is_empty() && m.map == q.map, "{}", q.id);
                continue;
            }
            assert_eq!(q.steps.last().map(|s| s.what), Some(What::GetOut), "{} ends outside", q.id);
            for s in &q.steps {
                if let What::Reach(a) | What::Search(a) = s.what {
                    assert!(Vec3::from(a.0).cmplt(Vec3::from(a.1)).all(), "{}: {}", q.id, s.text);
                }
            }
        }
    }

    /// Every SEARCH step has a container that is always there, or one of a group that always lays at least one.
    #[test]
    fn every_search_has_a_loot_spot_in_it() {
        let file = crate::world_loot::spawn_file::load(MAP).expect("the map's loot.ron");
        for q in &QuestBook::get().quests {
            for s in &q.steps {
                if let What::Search(a) = s.what {
                    let spots = file.loot_spots.iter().filter(|l| {
                        a.holds(Vec3::new(l.position[0] as f32, l.position[1] as f32, l.position[2] as f32))
                    });
                    assert!(spots.count() > 0, "{}: {}", q.id, s.text);
                }
            }
        }
    }

    #[test]
    fn a_quest_is_played_through_and_the_next_is_followed() {
        let book = QuestBook::get();
        let mut log = QuestLog::default();
        log.track_next(book);
        assert_eq!(log.tracked.as_deref(), Some("missing_manifest"));
        for s in &book.quest("missing_manifest").unwrap().steps {
            assert!(!log.advance(book, "elsewhere", &at(s)), "only on its own map");
            assert!(log.advance(book, MAP, &at(s)));
        }
        assert_eq!(log.finished(book), 1);
        assert_eq!(log.tracked.as_deref(), Some("last_shift"));
    }

    #[test]
    fn a_won_mission_finishes_its_quest_outside_the_season() {
        let book = QuestBook::get();
        let q = book.quest("nobody_home").unwrap();
        let mut log = QuestLog::default();
        assert!(log.watched(book, "good_morning"));
        assert_eq!(log.standing(book, q), Standing::Open);
        log.track(book, &q.id);
        assert_eq!(log.tracked, None, "nothing to follow in a raid");
        assert!(!log.won(book, "c1_loaner"));
        assert!(log.won(book, "q1_nobody_home") && !log.won(book, "q1_nobody_home"), "once");
        assert_eq!((log.standing(book, q), log.finished(book)), (Standing::Done, 0));
    }

    #[test]
    fn the_film_comes_first_and_opens_the_next_quest_once() {
        let book = QuestBook::get();
        let next = book.quest("nobody_home").unwrap();
        let mut log = QuestLog::default();
        assert_eq!((log.first_film(book), log.first_left(book)), (Some("good_morning"), 0));
        assert_eq!(log.standing(book, next), Standing::Locked);
        assert!(!log.watched(book, "another_film"));
        assert!(log.watched(book, "good_morning") && !log.watched(book, "good_morning"), "once");
        assert_eq!((log.first_film(book), log.first_left(book), log.finished(book)), (None, 1, 0));
        assert_eq!(log.standing(book, next), Standing::Open);
    }

    #[test]
    fn a_film_that_cannot_be_shown_stays_open_and_holds_nothing_up() {
        let book = QuestBook::get();
        let (film, next) = (book.quest("good_morning").unwrap(), book.quest("nobody_home").unwrap());
        let mut log = QuestLog::default();
        assert!(!log.not_shown(book, "another_film"));
        assert!(log.not_shown(book, "good_morning"));
        assert_eq!((log.standing(book, film), log.standing(book, next)), (Standing::Open, Standing::Open));
        assert_eq!((log.first_left(book), log.unseen(film)), (1, true));
        // Only for this run of the game: the next one tries again.
        let saved: QuestLog = ron::from_str(&ron::to_string(&log.kept()).unwrap()).unwrap();
        assert_eq!((saved.first_film(book), saved.standing(book, next)), (Some("good_morning"), Standing::Locked));
        // The file is there after all.
        assert!(log.watched(book, "good_morning") && !log.unseen(film) && !log.not_shown(book, "good_morning"));
    }

    /// A save from before the film: nothing it opened is locked again, and the film does not play by itself.
    #[test]
    fn an_older_save_is_past_the_film() {
        let book = QuestBook::get();
        for old in ["(steps: {\"nobody_home\": 1})", "(steps: {\"missing_manifest\": 9})"] {
            let mut log: QuestLog = ron::from_str(old).unwrap();
            log.past_the_films(book);
            assert_eq!(log.first_film(book), None, "{old}");
            assert_ne!(log.standing(book, book.quest("nobody_home").unwrap()), Standing::Locked, "{old}");
        }
        let mut new = QuestLog::default();
        new.past_the_films(book);
        assert!(new.first_film(book).is_some(), "a new player still gets it");
    }

    #[test]
    fn what_was_searched_is_lost_with_the_raid() {
        let book = QuestBook::get();
        let q = book.quest("last_shift").unwrap();
        let mut log = QuestLog::default();
        log.track(book, "last_shift");
        log.advance(book, MAP, &at(&q.steps[0]));
        log.advance(book, MAP, &at(&q.steps[1]));
        assert_eq!(log.steps_done(q), 2);
        assert_eq!(log.kept().steps_done(q), 1, "not saved until they are out");
        assert!(log.advance(book, MAP, &Moment { dead: true, ..default() }));
        assert_eq!(log.steps_done(q), 1, "the canteen stays found");
    }

    #[test]
    fn the_hud_shows_the_steps_so_far() {
        let book = QuestBook::get();
        let mut log = QuestLog::default();
        log.track(book, "last_shift");
        assert_eq!(hud_lines(&log, book, MAP).steps.len(), 1);
        log.advance(book, MAP, &at(&book.quest("last_shift").unwrap().steps[0]));
        let hud = hud_lines(&log, book, MAP);
        assert_eq!(hud.steps.iter().map(|s| s.state).collect::<Vec<_>>(), [StepState::Done, StepState::Active]);
        assert_eq!(hud_lines(&log, book, "elsewhere"), HudTracker::default());
    }

    #[test]
    fn locked_quests_open_after_the_ones_before() {
        let book = QuestBook::get();
        let mut log = QuestLog::default();
        let cable = book.quest("unmarked_cable").unwrap();
        assert_eq!(log.standing(book, cable), Standing::Locked);
        log.track(book, "unmarked_cable");
        assert_eq!(log.tracked, None, "a locked one cannot be followed");
        for id in ["cold_chain", "unmarked_cable", "missing_manifest", "last_shift", "ghost_frequency", "berth_zero"] {
            finish(&mut log, book, id);
        }
        assert_eq!((log.finished(book), log.tracked.as_deref()), (6, None));
    }
}
