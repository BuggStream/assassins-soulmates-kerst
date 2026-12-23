//! The game rules: who hunts whom, with which mission, under which code.
//!
//! Everything here is pure and takes its randomness as an argument, so the
//! rules can be tested without a database.

use std::collections::{HashMap, HashSet};

use rand::{
    Rng,
    seq::{IndexedRandom, SliceRandom},
};

pub const MIN_PLAYERS: usize = 3;
pub const CODE_LENGTH: usize = 4;

/// Leaves out 0/O and 1/I/L, which are hard to tell apart in handwriting.
const CODE_ALPHABET: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";

#[derive(Debug, Clone, Copy)]
pub struct DraftPlayer {
    pub id: i64,
    pub is_moderator: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct DraftMission {
    pub id: i64,
    /// `None` for the general pool.
    pub target_id: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assignment {
    pub holder_id: i64,
    pub target_id: i64,
    pub mission_id: i64,
}

/// What is still missing before a game can start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readiness {
    pub player_count: usize,
    /// Moderators can see the general pool, so they need a mission of their own.
    pub moderators_without_mission: Vec<i64>,
    pub general_needed: usize,
    pub general_available: usize,
}

impl Readiness {
    pub fn check(players: &[DraftPlayer], missions: &[DraftMission]) -> Self {
        let covered: HashSet<i64> = missions.iter().filter_map(|m| m.target_id).collect();
        let (moderators, others): (Vec<&DraftPlayer>, Vec<&DraftPlayer>) = players
            .iter()
            .filter(|p| !covered.contains(&p.id))
            .partition(|p| p.is_moderator);
        Self {
            player_count: players.len(),
            moderators_without_mission: moderators.iter().map(|p| p.id).collect(),
            general_needed: others.len(),
            general_available: missions.iter().filter(|m| m.target_id.is_none()).count(),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.player_count >= MIN_PLAYERS
            && self.moderators_without_mission.is_empty()
            && self.general_available >= self.general_needed
    }
}

/// Puts all players in one random circle and gives each a mission for the next.
/// Returns `None` when the game is not ready to start.
pub fn draft<R: Rng>(
    players: &[DraftPlayer],
    missions: &[DraftMission],
    rng: &mut R,
) -> Option<Vec<Assignment>> {
    if !Readiness::check(players, missions).is_ready() {
        return None;
    }

    let mut circle: Vec<i64> = players.iter().map(|p| p.id).collect();
    circle.shuffle(rng);

    let mut personal: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut general: Vec<i64> = Vec::new();
    for mission in missions {
        match mission.target_id {
            Some(target) => personal.entry(target).or_default().push(mission.id),
            None => general.push(mission.id),
        }
    }
    general.shuffle(rng);

    circle
        .iter()
        .enumerate()
        .map(|(i, &holder_id)| {
            let target_id = circle[(i + 1) % circle.len()];
            let mission_id = match personal.get(&target_id) {
                Some(own) => *own.choose(rng)?,
                None => general.pop()?,
            };
            Some(Assignment {
                holder_id,
                target_id,
                mission_id,
            })
        })
        .collect()
}

/// A victim, and their killer if there was one.
pub type Report = (i64, Option<i64>);

/// The drawn circle, which stays the same during the whole game.
pub struct Circle {
    /// The player who hunted each target at the start.
    hunters: HashMap<i64, i64>,
}

impl Circle {
    /// Takes the (holder, target) pairs of the draft.
    pub fn new(pairs: impl IntoIterator<Item = (i64, i64)>) -> Self {
        Self {
            hunters: pairs.into_iter().map(|(h, t)| (t, h)).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.hunters.len()
    }

    pub fn is_empty(&self) -> bool {
        self.hunters.is_empty()
    }

    pub fn contains(&self, player_id: i64) -> bool {
        self.hunters.contains_key(&player_id)
    }

    /// Everybody in hunting order: each player hunts the next one.
    pub fn order(&self) -> Vec<i64> {
        let targets: HashMap<i64, i64> = self.hunters.iter().map(|(&t, &h)| (h, t)).collect();
        let first = targets.keys().min().copied();
        std::iter::successors(first, |player| {
            targets.get(player).copied().filter(|t| Some(*t) != first)
        })
        .collect()
    }

    /// Who holds the card about `target_id` now. A killer takes over the
    /// victim's card, so that is the nearest living predecessor in the circle.
    ///
    /// The last survivor ends up with the card about themselves. Returns `None`
    /// when the target is out: nobody plays that card any more.
    pub fn card_holder(&self, target_id: i64, out: &HashSet<i64>) -> Option<i64> {
        if out.contains(&target_id) {
            return None;
        }
        let mut holder = *self.hunters.get(&target_id)?;
        while out.contains(&holder) {
            holder = *self.hunters.get(&holder)?;
        }
        Some(holder)
    }

    /// Puts these (victim, killer) reports in an order in which they can have
    /// happened, or returns `None` when they can't all be true. Without a
    /// killer, the player simply stopped.
    ///
    /// Reports can come in late, so a killer may be reported out before their
    /// own last kill is. Such a kill goes right before the killer's own
    /// elimination, and the rest stays in the order of the reports. Each victim
    /// may occur only once.
    pub fn possible_order(&self, eliminations: &[Report]) -> Option<Vec<Report>> {
        let mut left = eliminations.to_vec();
        let mut ordered = Vec::with_capacity(left.len());
        let mut out = HashSet::new();
        while !left.is_empty() {
            // The oldest report comes next, or else what must have happened before it.
            let mut next = 0;
            let mut steps = 0;
            loop {
                let (victim, killer) = left[next];
                let holder = self.card_holder(victim, &out);
                next = if let Some(own_kill) = left.iter().position(|r| r.1 == Some(victim)) {
                    own_kill
                } else if killer.is_none() || killer == holder {
                    break;
                } else {
                    // Whoever stands between the killer and the victim went first.
                    left.iter().position(|r| Some(r.0) == holder)?
                };
                steps += 1;
                if steps > left.len() {
                    return None; // They all wait for each other.
                }
            }
            let report = left.remove(next);
            out.insert(report.0);
            ordered.push(report);
        }
        Some(ordered)
    }
}

/// Picks a spare for `target_id`: one about them if possible, else a general one.
pub fn pick_replacement<R: Rng>(
    target_id: i64,
    spares: &[DraftMission],
    rng: &mut R,
) -> Option<i64> {
    let pick = |wanted: Option<i64>, rng: &mut R| {
        let pool: Vec<i64> = spares
            .iter()
            .filter(|m| m.target_id == wanted)
            .map(|m| m.id)
            .collect();
        pool.choose(rng).copied()
    };
    pick(Some(target_id), rng).or_else(|| pick(None, rng))
}

pub fn unique_codes<R: Rng>(count: usize, rng: &mut R) -> Vec<String> {
    let mut seen = HashSet::with_capacity(count);
    let mut codes = Vec::with_capacity(count);
    while codes.len() < count {
        let code: String = (0..CODE_LENGTH)
            .map(|_| char::from(*CODE_ALPHABET.choose(rng).expect("alphabet is not empty")))
            .collect();
        if seen.insert(code.clone()) {
            codes.push(code);
        }
    }
    codes
}

#[cfg(test)]
mod tests {
    use rand::{RngExt, SeedableRng, rngs::StdRng};

    use super::*;

    fn player(id: i64, is_moderator: bool) -> DraftPlayer {
        DraftPlayer { id, is_moderator }
    }

    fn mission(id: i64, target_id: Option<i64>) -> DraftMission {
        DraftMission { id, target_id }
    }

    /// Players 1 and 2 moderate; every third player has two personal missions.
    fn setup(size: i64) -> (Vec<DraftPlayer>, Vec<DraftMission>) {
        let players: Vec<_> = (1..=size).map(|id| player(id, id <= 2)).collect();
        let mut missions = vec![];
        for p in &players {
            if p.is_moderator || p.id % 3 == 0 {
                missions.push(mission(1000 + p.id, Some(p.id)));
                missions.push(mission(2000 + p.id, Some(p.id)));
            } else {
                missions.push(mission(3000 + p.id, None));
            }
        }
        (players, missions)
    }

    #[test]
    fn draft_is_one_closed_circle_with_fitting_missions() {
        for size in 3..=40 {
            let (players, missions) = setup(size);
            let targets: HashMap<i64, Option<i64>> =
                missions.iter().map(|m| (m.id, m.target_id)).collect();
            for seed in 0..50 {
                let result = draft(&players, &missions, &mut StdRng::seed_from_u64(seed)).unwrap();
                assert_eq!(result.len(), players.len());

                let next: HashMap<i64, i64> =
                    result.iter().map(|a| (a.holder_id, a.target_id)).collect();
                let mut visited = HashSet::new();
                let mut current = 1;
                while visited.insert(current) {
                    assert_ne!(next[&current], current);
                    current = next[&current];
                }
                assert_eq!(current, 1);
                assert_eq!(visited.len(), players.len());

                let used: HashSet<i64> = result.iter().map(|a| a.mission_id).collect();
                assert_eq!(used.len(), result.len());
                let has_personal: HashSet<i64> = targets.values().flatten().copied().collect();
                for a in &result {
                    match targets[&a.mission_id] {
                        Some(about) => assert_eq!(about, a.target_id),
                        None => assert!(!has_personal.contains(&a.target_id)),
                    }
                }
            }
        }
    }

    #[test]
    fn draft_varies_with_the_seed() {
        let (players, missions) = setup(10);
        let run = |seed| draft(&players, &missions, &mut StdRng::seed_from_u64(seed));
        assert_eq!(run(1), run(1));
        assert_ne!(run(1), run(2));
    }

    #[test]
    fn readiness_reports_what_is_missing() {
        let players = [player(1, true), player(2, true), player(3, false)];

        let check = Readiness::check(&players, &[mission(1, Some(1))]);
        assert_eq!(check.moderators_without_mission, vec![2]);
        assert_eq!((check.general_needed, check.general_available), (1, 0));
        assert!(!check.is_ready());

        // A general mission does not count for a moderator.
        let general = [
            mission(1, Some(1)),
            mission(2, None),
            mission(3, None),
            mission(4, None),
        ];
        assert!(!Readiness::check(&players, &general).is_ready());
        assert!(draft(&players, &general, &mut StdRng::seed_from_u64(0)).is_none());

        let complete = [mission(1, Some(1)), mission(2, Some(2)), mission(3, None)];
        assert!(Readiness::check(&players, &complete).is_ready());
        assert!(!Readiness::check(&players[..2], &complete).is_ready());
    }

    /// Plays whole games by hand, moving cards from victim to killer, and checks
    /// that the circle gives the same answer after every step.
    #[test]
    fn card_holder_follows_the_cards_down_to_one_survivor() {
        for seed in 0..300 {
            let mut rng = StdRng::seed_from_u64(seed);
            let size = 3 + (seed as i64 % 25);
            let (players, missions) = setup(size);
            let drawn = draft(&players, &missions, &mut rng).unwrap();
            let circle = Circle::new(drawn.iter().map(|a| (a.holder_id, a.target_id)));
            assert_eq!(circle.len(), players.len());

            let mut hand: HashMap<i64, i64> =
                drawn.iter().map(|a| (a.holder_id, a.target_id)).collect();
            let mut order: Vec<i64> = players.iter().map(|p| p.id).collect();
            order.shuffle(&mut rng);
            let survivor = order.pop().unwrap();

            let mut out = HashSet::new();
            for victim in order {
                let killer = circle.card_holder(victim, &out).unwrap();
                assert_ne!(killer, victim);
                assert_eq!(hand[&killer], victim);
                let next = hand.remove(&victim).unwrap();
                hand.insert(killer, next);
                out.insert(victim);

                assert_eq!(circle.card_holder(victim, &out), None);
                for (&holder, &target) in &hand {
                    assert_eq!(circle.card_holder(target, &out), Some(holder));
                }
            }
            assert_eq!(hand, HashMap::from([(survivor, survivor)]));
        }
        assert_eq!(Circle::new([]).card_holder(1, &HashSet::new()), None);
    }

    /// Compares the rule with trying every order, moving the cards by hand.
    #[test]
    fn reports_are_possible_when_some_order_of_events_explains_them() {
        fn explained(hand: &HashMap<i64, i64>, left: &[Report]) -> bool {
            left.is_empty()
                || left.iter().enumerate().any(|(i, &(victim, killer))| {
                    let hunter = hand.iter().find(|(_, target)| **target == victim);
                    let Some((&hunter, _)) = hunter else {
                        return false;
                    };
                    if hunter == victim || killer.is_some_and(|k| k != hunter) {
                        return false;
                    }
                    let mut hand = hand.clone();
                    let next = hand.remove(&victim).unwrap();
                    hand.insert(hunter, next);
                    let mut left = left.to_vec();
                    left.remove(i);
                    explained(&hand, &left)
                })
        }

        let mut rng = StdRng::seed_from_u64(0);
        let (mut possible, mut impossible) = (0, 0);
        for _ in 0..20_000 {
            let size = rng.random_range(3..=6);
            let hand: HashMap<i64, i64> = (0..size).map(|i| (i, (i + 1) % size)).collect();
            let circle = Circle::new(hand.clone());
            let mut victims: Vec<i64> = (0..size).collect();
            victims.shuffle(&mut rng);
            victims.truncate(rng.random_range(1..size as usize));
            let reports: Vec<Report> = victims
                .into_iter()
                .map(|victim| {
                    // Near predecessors, so that enough of the reports are possible.
                    let killer = (victim + size - rng.random_range(1..=2)) % size;
                    (victim, rng.random_bool(0.8).then_some(killer))
                })
                .collect();
            let expected = explained(&hand, &reports);
            let order = circle.possible_order(&reports);
            assert_eq!(order.is_some(), expected, "{size} {reports:?}");
            if let Some(order) = order {
                // Replays from start to finish, and only moves what has to move.
                let mut hand = hand.clone();
                for &(victim, killer) in &order {
                    let next = hand.remove(&victim).unwrap();
                    let hunter = *hand.iter().find(|(_, t)| **t == victim).unwrap().0;
                    assert!(killer.is_none_or(|k| k == hunter), "{reports:?} {order:?}");
                    hand.insert(hunter, next);
                }
                assert_eq!(circle.possible_order(&order), Some(order.clone()));
                let sorted = |reports: &[Report]| {
                    let mut reports = reports.to_vec();
                    reports.sort();
                    reports
                };
                assert_eq!(sorted(&order), sorted(&reports));
            }
            *(if expected {
                &mut possible
            } else {
                &mut impossible
            }) += 1;
        }
        assert!(possible > 2000 && impossible > 2000);
    }

    #[test]
    fn a_late_report_goes_right_before_the_end_of_its_killer() {
        let circle = Circle::new((0..8).map(|i| (i, (i + 1) % 8)));
        let order = |reports: &[Report]| circle.possible_order(reports).unwrap();

        // That 1 caught 2 is only reported when 4 and 5 are out as well.
        let (first, second) = ((1, Some(0)), (4, Some(3)));
        let (third, late) = ((5, Some(3)), (2, Some(1)));
        assert_eq!(
            order(&[first, second, third, late]),
            [late, first, second, third]
        );
        // The same for a whole series, of which each needs the one before it.
        let later = (3, Some(1));
        let stopped = (6, None);
        assert_eq!(
            order(&[stopped, first, late, later]),
            [stopped, late, later, first]
        );
        // Without late reports nothing moves.
        let on_time = [second, late, stopped, first];
        assert_eq!(order(&on_time), on_time);
    }

    #[test]
    fn replacement_prefers_personal_then_general_and_never_someone_elses() {
        let mut rng = StdRng::seed_from_u64(0);
        let spares = [mission(1, None), mission(2, Some(7)), mission(3, Some(8))];
        for _ in 0..50 {
            assert_eq!(pick_replacement(7, &spares, &mut rng), Some(2));
            assert_eq!(pick_replacement(9, &spares, &mut rng), Some(1));
        }
        assert_eq!(pick_replacement(9, &spares[1..], &mut rng), None);
    }

    #[test]
    fn codes_are_unique_and_readable() {
        let codes = unique_codes(5000, &mut StdRng::seed_from_u64(0));
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), 5000);
        for code in codes {
            assert_eq!(code.len(), CODE_LENGTH);
            assert!(!code.contains(['0', 'O', '1', 'I', 'L']));
        }
    }
}
