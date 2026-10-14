//! Placements and the win: last robot standing (DIRECTION_LOG 40). Nobody respawns. Whoever is eliminated takes the
//! place of the robots left standing plus one, so the last one down before the winner is #2. Robots eliminated in the
//! same tick share that place. The match ends once one robot stands (its winner) or none does (a draw, everyone
//! who fell last sharing #1). A match that began with one robot only (a solo test) runs until that robot falls.

use serde::{Deserialize, Serialize};

/// One robot in the match, from the drop on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entrant {
    pub id: u64,
    pub name: String,
    pub bot: bool,
    /// Its place (1 is the winner); 0 while it stands.
    pub placement: u16,
    /// Seconds from the landing to its fall (or to the end, for the winner).
    pub survived_s: f32,
    pub kills: u16,
}

impl Entrant {
    pub fn new(id: u64, name: impl Into<String>, bot: bool) -> Self {
        Self { id, name: name.into(), bot, placement: 0, survived_s: 0.0, kills: 0 }
    }

    pub fn standing(&self) -> bool {
        self.placement == 0
    }
}

/// How a match ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// One robot stands.
    Winner(u64),
    /// Nobody stands: the last ones fell together.
    Draw,
}

/// Everyone who dropped, and how each one did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Roster {
    pub entrants: Vec<Entrant>,
}

impl Roster {
    pub fn new(entrants: Vec<Entrant>) -> Self {
        Self { entrants }
    }

    pub fn get(&self, id: u64) -> Option<&Entrant> {
        self.entrants.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Entrant> {
        self.entrants.iter_mut().find(|e| e.id == id)
    }

    /// The robots still standing.
    pub fn standing(&self) -> impl Iterator<Item = &Entrant> {
        self.entrants.iter().filter(|e| e.standing())
    }

    pub fn standing_count(&self) -> usize {
        self.standing().count()
    }

    /// The robots in `ids` (still standing; others are ignored) fall `at_s` seconds after the landing, all in one tick:
    /// they share the place after those left standing. Returns that place (0 when nobody fell).
    pub fn eliminate(&mut self, ids: &[u64], at_s: f32) -> u16 {
        let falling: Vec<u64> = self.standing().filter(|e| ids.contains(&e.id)).map(|e| e.id).collect();
        if falling.is_empty() {
            return 0;
        }
        let place = (self.standing_count() - falling.len()) as u16 + 1;
        for id in falling {
            if let Some(e) = self.get_mut(id) {
                e.placement = place;
                e.survived_s = at_s.max(0.0);
            }
        }
        place
    }

    /// Whether the match is over: with two or more entrants, once at most one stands; with one (a solo test), once it
    /// falls. `None` while it goes on.
    pub fn outcome(&self) -> Option<Outcome> {
        let standing: Vec<&Entrant> = self.standing().collect();
        match (self.entrants.len(), standing.as_slice()) {
            (0, _) => None,
            (_, []) => Some(Outcome::Draw),
            (n, [one]) if n >= 2 => Some(Outcome::Winner(one.id)),
            _ => None,
        }
    }

    /// The match is over: the winner takes #1 and its time.
    pub fn finish(&mut self, outcome: Outcome, at_s: f32) {
        if let Outcome::Winner(id) = outcome
            && let Some(e) = self.get_mut(id)
        {
            e.placement = 1;
            e.survived_s = at_s.max(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roster(n: u64) -> Roster {
        Roster::new((1..=n).map(|i| Entrant::new(i, format!("R{i}"), i > 2)).collect())
    }

    /// Each robot that falls takes the place after those still standing; the last one standing wins.
    #[test]
    fn the_last_robot_standing_wins() {
        let mut r = roster(4);
        assert_eq!(r.outcome(), None);
        assert_eq!(r.eliminate(&[3], 30.0), 4, "first out of four: #4");
        assert_eq!(r.eliminate(&[3], 31.0), 0, "already out");
        assert_eq!(r.get(3).unwrap().survived_s, 30.0);
        assert_eq!(r.eliminate(&[1], 100.0), 3);
        assert_eq!(r.outcome(), None, "two stand");
        assert_eq!(r.eliminate(&[4], 250.0), 2);
        assert_eq!(r.outcome(), Some(Outcome::Winner(2)));
        r.finish(Outcome::Winner(2), 251.0);
        let places: Vec<u16> = r.entrants.iter().map(|e| e.placement).collect();
        assert_eq!(places, vec![3, 1, 4, 2]);
        assert_eq!(r.get(2).unwrap().survived_s, 251.0);
    }

    /// Robots that fall in the same tick share a place; if the last ones fall together it is a draw.
    #[test]
    fn falling_together_shares_a_place() {
        let mut r = roster(5);
        assert_eq!(r.eliminate(&[1, 2], 10.0), 4, "two of five fall together: both #4");
        assert_eq!((r.get(1).unwrap().placement, r.get(2).unwrap().placement), (4, 4));
        assert_eq!(r.eliminate(&[3, 4, 5], 60.0), 1, "the last three fall together: all #1");
        assert_eq!(r.outcome(), Some(Outcome::Draw));
        r.finish(Outcome::Draw, 60.0);
        assert!(r.entrants.iter().all(|e| e.placement > 0));
    }

    /// A solo test (one robot) is not won at once: it runs until that robot falls.
    #[test]
    fn a_solo_match_runs_until_its_robot_falls() {
        let mut r = roster(1);
        assert_eq!(r.outcome(), None);
        assert_eq!(r.eliminate(&[1], 400.0), 1);
        assert_eq!(r.outcome(), Some(Outcome::Draw));
        assert_eq!(Roster::default().outcome(), None, "nobody dropped: nothing to decide");
    }
}
