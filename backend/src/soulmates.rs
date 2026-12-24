//! The rules of Soulmates: who shares a codeword with whom.
//!
//! Like `draft.rs`, everything here is pure and takes its randomness as an
//! argument.

use std::collections::{HashMap, HashSet};

use rand::{Rng, seq::SliceRandom};

use crate::draft;

/// With fewer players there is nothing to find out.
pub const MIN_PLAYERS: usize = 4;

/// Sets these codes apart from those of the missions: everybody gets an
/// envelope for both games.
const CODE_PREFIX: &str = "S-";

/// Two players who share a codeword.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    pub codeword_id: i64,
    pub players: [i64; 2],
}

/// A card that somebody holds or held.
#[derive(Debug, Clone, Copy)]
pub struct HeldCard {
    pub codeword_id: i64,
    pub holder_id: i64,
    /// The holder has a newer card.
    pub replaced: bool,
}

/// Everybody needs a soulmate, and every pair a codeword.
pub fn is_ready(players: usize, codewords: usize) -> bool {
    players >= MIN_PLAYERS && players.is_multiple_of(2) && codewords >= players / 2
}

/// Gives every player a random soulmate and every pair a random codeword.
/// Returns `None` when that is not possible yet.
pub fn draw<R: Rng>(players: &[i64], codewords: &[i64], rng: &mut R) -> Option<Vec<Pair>> {
    is_ready(players.len(), codewords.len()).then(|| pair_up(players, codewords, rng))
}

/// Makes as many random pairs as there are players and codewords for.
pub fn pair_up<R: Rng>(players: &[i64], codewords: &[i64], rng: &mut R) -> Vec<Pair> {
    let mut players = players.to_vec();
    let mut codewords = codewords.to_vec();
    players.shuffle(rng);
    codewords.shuffle(rng);
    players
        .as_chunks::<2>()
        .0
        .iter()
        .zip(codewords)
        .map(|(&players, codeword_id)| Pair {
            codeword_id,
            players,
        })
        .collect()
}

/// Gives spare pairs to players without a soulmate, as far as possible. Those
/// without a card go first: whoever is left over then has a card, so that a
/// helper can still stand in as their soulmate.
pub fn pair_up_alone<R: Rng>(
    alone: &[i64],
    cards: &[HeldCard],
    spares: &[i64],
    rng: &mut R,
) -> Vec<Pair> {
    let mut players = alone.to_vec();
    players.shuffle(rng);
    players.sort_by_key(|id| cards.iter().any(|card| card.holder_id == *id));
    players.truncate(2 * spares.len().min(players.len() / 2));
    pair_up(&players, spares, rng)
}

/// Those of the players who are present that have nobody to find: their soulmate
/// is absent or has a new card, or they were absent during the draw themselves.
/// `stand_ins` are the codewords that a helper plays with.
pub fn without_soulmate(present: &[i64], cards: &[HeldCard], stand_ins: &HashSet<i64>) -> Vec<i64> {
    let current: HashMap<i64, i64> = cards
        .iter()
        .filter(|card| !card.replaced && present.contains(&card.holder_id))
        .map(|card| (card.holder_id, card.codeword_id))
        .collect();
    let mut holders: HashMap<i64, usize> = HashMap::new();
    for codeword_id in current.values() {
        *holders.entry(*codeword_id).or_default() += 1;
    }
    present
        .iter()
        .copied()
        .filter(|id| {
            current
                .get(id)
                .is_none_or(|word| holders[word] == 1 && !stand_ins.contains(word))
        })
        .collect()
}

/// Different for the two cards of a pair, or the envelopes would give it away.
pub fn unique_codes<R: Rng>(count: usize, rng: &mut R) -> Vec<String> {
    draft::unique_codes(count, rng)
        .into_iter()
        .map(|code| format!("{CODE_PREFIX}{code}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    fn everybody_gets_one_soulmate_and_every_pair_its_own_codeword() {
        for seed in 0..50 {
            let mut rng = StdRng::seed_from_u64(seed);
            let players: Vec<i64> = (1..=20).collect();
            let codewords: Vec<i64> = (101..=113).collect();
            let pairs = draw(&players, &codewords, &mut rng).unwrap();

            let mut paired: Vec<i64> = pairs.iter().flat_map(|pair| pair.players).collect();
            paired.sort_unstable();
            assert_eq!(paired, players);
            let used: HashSet<i64> = pairs.iter().map(|pair| pair.codeword_id).collect();
            assert_eq!(used.len(), 10);
            assert!(used.iter().all(|id| codewords.contains(id)));
        }
    }

    #[test]
    fn a_draw_needs_an_even_number_of_players_and_enough_codewords() {
        assert!(is_ready(4, 2));
        assert!(is_ready(6, 5));
        assert!(!is_ready(0, 5));
        assert!(!is_ready(2, 5));
        assert!(!is_ready(5, 5));
        assert!(!is_ready(6, 2));
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(draw(&[1, 2, 3, 4, 5], &[1, 2, 3], &mut rng), None);
    }

    #[test]
    fn pairs_are_limited_by_players_and_codewords() {
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(pair_up(&[1, 2, 3], &[7, 8], &mut rng).len(), 1);
        assert_eq!(pair_up(&[1, 2, 3, 4], &[7], &mut rng).len(), 1);
        assert!(pair_up(&[1], &[7], &mut rng).is_empty());
    }

    #[test]
    fn finds_who_is_left_without_a_soulmate() {
        let card = |codeword_id, holder_id, replaced| HeldCard {
            codeword_id,
            holder_id,
            replaced,
        };
        // 1 and 2 are a pair, just like 3 and 4, and 5 and 6.
        let mut cards: Vec<HeldCard> = (1..=6).map(|id| card((id + 1) / 2, id, false)).collect();
        let without = |cards: &[HeldCard], absent: &[i64]| {
            let present: Vec<i64> = (1..=6).filter(|id| !absent.contains(id)).collect();
            without_soulmate(&present, cards, &HashSet::new())
        };

        assert!(without(&cards, &[]).is_empty());
        assert_eq!(without(&cards, &[1, 3]), [2, 4]);
        // Nobody is left behind when both are absent.
        assert!(without(&cards, &[1, 2]).is_empty());

        // 2 and 4 got a spare pair.
        cards[1].replaced = true;
        cards[3].replaced = true;
        cards.extend([card(9, 2, false), card(9, 4, false)]);
        assert!(without(&cards, &[1, 3]).is_empty());
        // 1 turns up after all, but 2 is taken.
        assert_eq!(without(&cards, &[3]), [1]);
        // And now 4 leaves.
        assert_eq!(without(&cards, &[3, 4]), [1, 2]);

        // 7 was absent during the draw, so there is no card for them.
        assert_eq!(without_soulmate(&[5, 6, 7], &cards, &HashSet::new()), [7]);

        // A helper stands in for 1, but nobody does for 2.
        assert_eq!(without_soulmate(&[1, 2], &cards, &HashSet::from([1])), [2]);
    }

    #[test]
    fn players_without_a_card_are_never_left_over_if_somebody_else_can_be() {
        let cards = [1, 2, 3].map(|id| HeldCard {
            codeword_id: id,
            holder_id: id,
            replaced: false,
        });
        for seed in 0..50 {
            let mut rng = StdRng::seed_from_u64(seed);
            // 4 has no card, and there are fewer spare pairs than needed.
            for alone in [&[1, 2, 4][..], &[1, 2, 3, 4]] {
                let pairs = pair_up_alone(alone, &cards, &[9], &mut rng);
                assert_eq!(pairs.len(), 1);
                assert!(pairs[0].players.contains(&4));
            }
        }
    }

    #[test]
    fn codes_are_unique_and_recognisable() {
        let codes = unique_codes(500, &mut StdRng::seed_from_u64(1));
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), 500);
        assert!(codes.iter().all(|c| c.starts_with("S-") && c.len() == 6));
    }
}
