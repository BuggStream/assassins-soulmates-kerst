//! How Soulmates ended: who found each other, what their forms got right, and
//! in which order the scores are revealed.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;

use crate::error::{ApiError, ApiResult};

// These are also printed on the cards, see `templates/cards.typ`.
const START: i64 = 10;
const FOUND_SOULMATE: i64 = 5;
const RIGHT_CODEWORD: i64 = 1;
const RIGHT_PAIR: i64 = 2;
const WAS_GUESSED: i64 = -2;

/// Everybody down to this place is in the finale.
const FINALE: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Stage {
    /// Not over yet, or not even drawn.
    Playing,
    /// Helpers mark who found each other.
    Matching,
    /// Helpers check the forms.
    Guessing,
    /// The big screen shows the scores step by step.
    Revealing,
}

impl Stage {
    pub async fn load(db: &mut SqliteConnection, game_id: i64) -> ApiResult<Self> {
        Ok(
            sqlx::query_scalar("SELECT soulmates_stage FROM games WHERE id = ?")
                .bind(game_id)
                .fetch_one(db)
                .await?,
        )
    }

    pub fn is_next_to(self, other: Self) -> bool {
        (self as i8 - other as i8).abs() == 1
    }

    pub fn require(self, stage: Self) -> ApiResult<()> {
        if self == stage {
            Ok(())
        } else {
            Err(ApiError::conflict("soulmates_other_stage"))
        }
    }
}

/// Somebody who takes part, helpers who stand in included. Given by their card,
/// because a helper can stand in for several players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub card_id: i64,
    pub code: String,
    pub name: String,
}

/// Everybody who takes part with the same codeword.
#[derive(Debug)]
pub struct Pair {
    pub codeword_id: i64,
    pub word: String,
    /// Just one if their soulmate isn't there.
    pub people: Vec<Person>,
    /// Never for somebody alone.
    pub found: bool,
}

/// Those who hand in one form: a pair that found each other, or one person.
#[derive(Debug)]
pub struct Team {
    pub codeword_id: i64,
    pub people: Vec<Person>,
    /// The cards of everybody whose codeword they have right. `None` as long as
    /// nobody checked the form.
    pub guessed: Option<HashSet<i64>>,
}

impl Team {
    /// Under which card the form is stored.
    pub fn form_id(&self) -> i64 {
        let cards = self.people.iter().map(|person| person.card_id);
        cards.min().expect("a team has people")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PartKind {
    Start,
    Soulmate,
    Codewords,
    Pairs,
    /// Separate for every time that somebody has one of them right.
    Guessed,
}

/// One reason why a team has points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Part {
    pub kind: PartKind,
    pub points: i64,
}

/// Teams with the same score share a place.
#[derive(Debug, PartialEq, Eq)]
pub struct Place {
    pub rank: usize,
    pub score: i64,
    /// Their numbers in [`Scoring::teams`].
    pub teams: Vec<usize>,
}

pub struct Scoring {
    pub stage: Stage,
    /// How many steps of the reveal the big screen shows.
    pub revealed: usize,
    /// Sorted by name.
    pub pairs: Vec<Pair>,
    /// Sorted by name.
    pub teams: Vec<Team>,
}

#[derive(sqlx::FromRow)]
struct PersonRow {
    card_id: i64,
    code: String,
    codeword_id: i64,
    word: String,
    found: bool,
    name: String,
    stands_in: bool,
}

impl Scoring {
    pub async fn load(db: &mut SqliteConnection, game_id: i64) -> ApiResult<Self> {
        let (stage, revealed): (Stage, i64) =
            sqlx::query_as("SELECT soulmates_stage, soulmates_revealed FROM games WHERE id = ?")
                .bind(game_id)
                .fetch_one(&mut *db)
                .await?;
        let rows: Vec<PersonRow> = sqlx::query_as(
            "SELECT c.id AS card_id, c.code, c.codeword_id, w.word, w.found, p.name,
                    c.stand_in_id IS NOT NULL AS stands_in
             FROM soulmate_cards c
             JOIN codewords w ON w.id = c.codeword_id
             JOIN players p ON p.id = COALESCE(c.stand_in_id, c.holder_id)
             WHERE c.game_id = ?
               AND (c.stand_in_id IS NOT NULL OR (NOT c.replaced AND NOT p.soulmates_absent))",
        )
        .bind(game_id)
        .fetch_all(&mut *db)
        .await?;
        let forms: Vec<i64> = sqlx::query_scalar(
            "SELECT f.card_id FROM soulmate_forms f
             JOIN soulmate_cards c ON c.id = f.card_id WHERE c.game_id = ?",
        )
        .bind(game_id)
        .fetch_all(&mut *db)
        .await?;
        let guesses: Vec<(i64, i64)> = sqlx::query_as(
            "SELECT g.form_id, g.guessed_card_id FROM soulmate_guesses g
             JOIN soulmate_cards c ON c.id = g.form_id WHERE c.game_id = ?",
        )
        .bind(game_id)
        .fetch_all(db)
        .await?;

        let mut checked: HashMap<i64, HashSet<i64>> =
            forms.into_iter().map(|id| (id, HashSet::new())).collect();
        for (form_id, card_id) in guesses {
            checked.entry(form_id).or_default().insert(card_id);
        }
        let pairs = pairs(rows);
        let teams = teams(&pairs, &mut checked);
        Ok(Self {
            stage,
            revealed: revealed as usize,
            pairs,
            teams,
        })
    }

    pub fn all_checked(&self) -> bool {
        self.teams.iter().all(|team| team.guessed.is_some())
    }

    /// Where the points of a team come from. Only parts that count.
    pub fn parts(&self, team: &Team) -> Vec<Part> {
        let people = team.people.len() as i64;
        let nobody = HashSet::new();
        let guessed = team.guessed.as_ref().unwrap_or(&nobody);
        let whole_pairs = self.pairs.iter().filter(|pair| {
            pair.people.len() == 2 && pair.people.iter().all(|p| guessed.contains(&p.card_id))
        });
        let soulmate = if people == 2 { FOUND_SOULMATE } else { 0 };
        let mut parts = vec![
            (PartKind::Start, START * people),
            (PartKind::Soulmate, soulmate * people),
            (PartKind::Codewords, RIGHT_CODEWORD * guessed.len() as i64),
            (PartKind::Pairs, RIGHT_PAIR * whole_pairs.count() as i64),
        ];
        parts.retain(|(_, points)| *points != 0);
        let times_guessed = self
            .teams
            .iter()
            .filter_map(|other| other.guessed.as_ref())
            .flat_map(|cards| team.people.iter().filter(|p| cards.contains(&p.card_id)))
            .count();
        parts.extend(vec![(PartKind::Guessed, WAS_GUESSED); times_guessed]);
        parts
            .into_iter()
            .map(|(kind, points)| Part { kind, points })
            .collect()
    }

    /// Best first.
    pub fn places(&self) -> Vec<Place> {
        let mut by_score: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
        for (index, team) in self.teams.iter().enumerate() {
            let score = self.parts(team).iter().map(|part| part.points).sum();
            by_score.entry(score).or_default().push(index);
        }
        let mut rank = 1;
        by_score
            .into_iter()
            .rev()
            .map(|(score, teams)| {
                let place = Place { rank, score, teams };
                rank += place.teams.len();
                place
            })
            .collect()
    }
}

/// Leaves out a codeword that only a helper still plays with.
fn pairs(rows: Vec<PersonRow>) -> Vec<Pair> {
    let mut words: HashMap<i64, Vec<PersonRow>> = HashMap::new();
    for row in rows {
        words.entry(row.codeword_id).or_default().push(row);
    }
    let mut pairs: Vec<Pair> = words
        .into_iter()
        .filter(|(_, rows)| rows.iter().any(|row| !row.stands_in))
        .map(|(codeword_id, mut rows)| {
            rows.sort_by_cached_key(|row| (row.name.to_lowercase(), row.card_id));
            Pair {
                codeword_id,
                word: rows[0].word.clone(),
                found: rows[0].found && rows.len() == 2,
                people: rows
                    .into_iter()
                    .map(|row| Person {
                        card_id: row.card_id,
                        code: row.code,
                        name: row.name,
                    })
                    .collect(),
            }
        })
        .collect();
    pairs.sort_by_cached_key(|pair| order_of(&pair.people));
    pairs
}

fn teams(pairs: &[Pair], checked: &mut HashMap<i64, HashSet<i64>>) -> Vec<Team> {
    let mut teams: Vec<Team> = pairs
        .iter()
        .flat_map(|pair| {
            let size = if pair.found { 2 } else { 1 };
            pair.people.chunks(size).map(|people| Team {
                codeword_id: pair.codeword_id,
                people: people.to_vec(),
                guessed: None,
            })
        })
        .collect();
    for team in &mut teams {
        team.guessed = checked.remove(&team.form_id());
    }
    teams.sort_by_cached_key(|team| order_of(&team.people));
    teams
}

fn order_of(people: &[Person]) -> (String, i64) {
    (people[0].name.to_lowercase(), people[0].card_id)
}

/// What the big screen shows after a number of steps: first the places outside
/// the finale from last to first, then the finalists without their scores, then
/// the winner, and at last who guessed whom.
#[derive(Debug, PartialEq, Eq)]
pub struct Reveal<'a> {
    /// Best first.
    pub places: &'a [Place],
    /// Only while their scores are still secret.
    pub finalists: Vec<usize>,
    pub guesses: bool,
}

/// How many places are revealed one by one, before the finale.
fn before_finale(places: &[Place]) -> usize {
    places.iter().filter(|place| place.rank > FINALE).count()
}

pub fn reveal_steps(places: &[Place]) -> usize {
    before_finale(places) + 3
}

pub fn reveal(places: &[Place], revealed: usize) -> Reveal<'_> {
    let before = before_finale(places);
    let finale = places.len() - before;
    let hidden = if revealed >= before + 2 {
        0
    } else {
        places.len() - revealed.min(before)
    };
    let mut finalists = vec![];
    if revealed == before + 1 {
        finalists.extend(places[..finale].iter().flat_map(|place| &place.teams));
        // In the order of the teams, which says nothing about who won.
        finalists.sort_unstable();
    }
    Reveal {
        places: &places[hidden..],
        finalists,
        guesses: revealed >= before + 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pair has the cards 10n and 10n + 1. `found` says who found each other.
    fn scoring(found: &[bool], guesses: &[(i64, &[i64])]) -> Scoring {
        let rows = found
            .iter()
            .enumerate()
            .flat_map(|(pair, &found)| {
                [0, 1].map(|half| {
                    let card_id = 10 * (pair as i64 + 1) + half;
                    PersonRow {
                        card_id,
                        code: format!("S-{card_id}"),
                        codeword_id: pair as i64 + 1,
                        word: format!("word {pair}"),
                        found,
                        name: format!("P{card_id}"),
                        stands_in: false,
                    }
                })
            })
            .collect();
        let pairs = pairs(rows);
        let mut checked = guesses
            .iter()
            .map(|(form, cards)| (*form, cards.iter().copied().collect()))
            .collect();
        let teams = teams(&pairs, &mut checked);
        assert!(checked.is_empty(), "a form of nobody: {checked:?}");
        Scoring {
            stage: Stage::Guessing,
            revealed: 0,
            pairs,
            teams,
        }
    }

    fn scores(scoring: &Scoring) -> Vec<(String, i64)> {
        let score = |team| scoring.parts(team).iter().map(|part| part.points).sum();
        let teams = scoring.teams.iter();
        teams
            .map(|team| (team.people[0].name.clone(), score(team)))
            .collect()
    }

    #[test]
    fn a_pair_adds_up_and_loses_points_for_each_of_them() {
        let scoring = scoring(
            &[true, false, true],
            &[
                // Both of the second pair, and one of the third.
                (10, &[20, 21, 30]),
                (20, &[10, 11]),
                (21, &[10]),
                (30, &[]),
            ],
        );
        let part = |kind, points| Part { kind, points };
        assert_eq!(
            scoring.parts(&scoring.teams[0]),
            [
                part(PartKind::Start, 20),
                part(PartKind::Soulmate, 10),
                part(PartKind::Codewords, 3),
                part(PartKind::Pairs, 2),
                part(PartKind::Guessed, -2),
                part(PartKind::Guessed, -2),
                part(PartKind::Guessed, -2),
            ]
        );
        let expected = [("P10", 29), ("P20", 12), ("P21", 9), ("P30", 28)];
        assert_eq!(
            scores(&scoring),
            expected.map(|(name, score)| (name.to_owned(), score))
        );
        assert!(scoring.all_checked());
    }

    #[test]
    fn a_score_can_go_below_zero() {
        let guesses: Vec<(i64, &[i64])> = (2..=7).map(|pair| (10 * pair, &[10][..])).collect();
        let scoring = scoring(&[false, true, true, true, true, true, true], &guesses);
        assert_eq!(scores(&scoring)[0], ("P10".to_owned(), -2));
        assert!(!scoring.all_checked());
    }

    #[test]
    fn a_codeword_that_only_a_helper_has_left_does_not_count() {
        let row = |card_id, codeword_id, stands_in| PersonRow {
            card_id,
            code: format!("S-{card_id}"),
            codeword_id,
            word: String::new(),
            found: true,
            name: format!("P{card_id}"),
            stands_in,
        };
        let pairs = pairs(vec![
            row(1, 1, true),
            row(2, 2, false),
            row(3, 3, false),
            row(4, 3, true),
        ]);
        let sizes: Vec<_> = pairs.iter().map(|p| (p.people.len(), p.found)).collect();
        // Nobody can have found a soulmate who isn't there.
        assert_eq!(sizes, [(1, false), (2, true)]);
    }

    /// Places with these numbers of teams, best first.
    fn places(sizes: &[usize]) -> Vec<Place> {
        let mut first = 0;
        sizes
            .iter()
            .enumerate()
            .map(|(index, &size)| {
                let teams = (first..first + size).collect();
                first += size;
                Place {
                    rank: first - size + 1,
                    score: -(index as i64),
                    teams,
                }
            })
            .collect()
    }

    /// The ranks that are visible after every step, and how many finalists.
    fn steps(sizes: &[usize]) -> Vec<(Vec<usize>, usize)> {
        let places = places(sizes);
        (0..=reveal_steps(&places))
            .map(|revealed| {
                let shown = reveal(&places, revealed);
                assert_eq!(shown.guesses, revealed == reveal_steps(&places));
                let ranks = shown.places.iter().map(|place| place.rank).collect();
                (ranks, shown.finalists.len())
            })
            .collect()
    }

    #[test]
    fn places_are_revealed_from_last_to_first_with_two_in_the_finale() {
        let expected = [
            (vec![], 0),
            (vec![5], 0),
            (vec![3, 5], 0),
            (vec![3, 5], 2),
            (vec![1, 2, 3, 5], 0),
            (vec![1, 2, 3, 5], 0),
        ];
        assert_eq!(steps(&[1, 1, 2, 1]), expected);
    }

    #[test]
    fn a_tie_decides_who_is_in_the_finale() {
        // Two winners, so nobody is second.
        assert_eq!(steps(&[2, 1])[1..3], [(vec![3], 0), (vec![3], 2)]);
        assert_eq!(steps(&[1, 3, 1])[2], (vec![5], 4));
        assert_eq!(
            steps(&[3]),
            [(vec![], 0), (vec![], 3), (vec![1], 0), (vec![1], 0)]
        );
    }

    #[test]
    fn equal_scores_share_a_place() {
        let forms: [(i64, &[i64]); 4] = [(10, &[40]), (20, &[]), (30, &[]), (40, &[])];
        let places = scoring(&[true, true, true, true], &forms).places();
        let found: Vec<_> = places
            .iter()
            .map(|p| (p.rank, p.score, p.teams.as_slice()))
            .collect();
        assert_eq!(found, [(1, 31, &[0][..]), (2, 30, &[1, 2]), (4, 28, &[3])]);
    }
}
