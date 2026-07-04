//! A single-elimination championship.

use std::collections::VecDeque;

/// Resolves a single match between two participants.
pub trait MatchResolver<P> {
    /// Return `true` if `first` wins, `false` if `second` wins.
    fn resolve(&self, first: &P, second: &P) -> bool;
}

/// One match and its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match<'a, P> {
    pub winner: &'a P,
    pub loser: Option<&'a P>,
    pub round_name: Option<&'static str>,
}

/// Single-elimination tournament.
///
/// `resolver` receives the two competitors and returns `true` if the first one
/// wins, `false` if the second one wins. Participant count need not be a power
/// of two; the bracket is padded with byes for the first `byes` participants
/// (assumed to be the highest seeds).
pub struct Championship<P> {
    participants: Vec<P>,
    active: VecDeque<Option<usize>>,
    resolver: Box<dyn MatchResolver<P>>,
    round_size: usize,
}

impl<P> Championship<P> {
    pub fn new(participants: Vec<P>, resolver: Box<dyn MatchResolver<P>>) -> Self {
        let n = participants.len();
        assert!(n >= 2, "need at least two participants");

        let bracket_size = n.next_power_of_two();
        let byes = bracket_size - n;

        let mut active = VecDeque::with_capacity(bracket_size);
        for i in 0..byes {
            active.push_back(None);
            active.push_back(Some(i));
        }
        for i in byes..n {
            active.push_back(Some(i));
        }
        debug_assert_eq!(active.len(), bracket_size);

        Self {
            participants,
            active,
            resolver,
            round_size: bracket_size,
        }
    }

    /// Plays the next match.
    pub fn advance(&mut self) -> Option<Match<'_, P>> {
        if self.active.len() < 2 {
            return None;
        }

        let round_name = self.round_name();
        let first = self.active.pop_front().unwrap();
        let second = self.active.pop_front().unwrap();

        let (winner, loser) = match (first, second) {
            (Some(a), Some(b)) => {
                if self.resolver.resolve(&self.participants[a], &self.participants[b]) {
                    (a, Some(b))
                } else {
                    (b, Some(a))
                }
            }
            (Some(a), None) | (None, Some(a)) => (a, None),
            (None, None) => panic!("two byes should never be paired"),
        };

        self.active.push_back(Some(winner));

        if self.active.len() * 2 == self.round_size {
            self.round_size = self.active.len();
        }

        Some(Match {
            winner: &self.participants[winner],
            loser: loser.map(|i| &self.participants[i]),
            round_name,
        })
    }

    pub fn is_finished(&self) -> bool {
        self.active.len() < 2
    }

    pub fn winner(&self) -> Option<&P> {
        self.active.front().and_then(|opt| opt.map(|i| &self.participants[i]))
    }

    pub fn round_name(&self) -> Option<&'static str> {
        match self.round_size {
            2 => Some("Final"),
            4 => Some("Semi-finals"),
            8 => Some("Quarter-finals"),
            16 => Some("Round of 16"),
            32 => Some("Round of 32"),
            _ => None,
        }
    }

    /// Returns the two participants that will compete in the next match,
    /// without advancing the tournament. Returns `None` if the next pairing
    /// involves a bye or the tournament is finished.
    pub fn next_match(&self) -> Option<(&P, &P)> {
        let first = self.active.get(0).copied().flatten()?;
        let second = self.active.get(1).copied().flatten()?;
        Some((&self.participants[first], &self.participants[second]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct AlwaysFirst;
    impl MatchResolver<&str> for AlwaysFirst {
        fn resolve(&self, _first: &&str, _second: &&str) -> bool {
            true
        }
    }

    struct AlwaysSecond;
    impl MatchResolver<&str> for AlwaysSecond {
        fn resolve(&self, _first: &&str, _second: &&str) -> bool {
            false
        }
    }

    struct Alternating {
        next: Cell<u8>,
    }
    impl Alternating {
        fn new(start: u8) -> Self {
            Self {
                next: Cell::new(start),
            }
        }
    }
    impl MatchResolver<&str> for Alternating {
        fn resolve(&self, _first: &&str, _second: &&str) -> bool {
            let bit = self.next.get();
            self.next.set(1 - bit);
            bit == 0
        }
    }

    struct SeedAware;
    impl MatchResolver<u32> for SeedAware {
        fn resolve(&self, first: &u32, second: &u32) -> bool {
            // lower seed wins
            first < second
        }
    }

    #[test]
    fn rejects_too_few_participants() {
        let result = std::panic::catch_unwind(|| {
            Championship::new(vec!["only"], Box::new(AlwaysFirst))
        });
        assert!(result.is_err());
    }

    #[test]
    fn smallest_tournament_produces_champion() {
        let mut cup = Championship::new(vec!["A", "B"], Box::new(AlwaysSecond));
        let m = cup.advance().unwrap();
        assert_eq!(m.winner, &"B");
        assert_eq!(m.loser, Some(&"A"));
        assert_eq!(m.round_name, Some("Final"));
        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"B"));
        assert!(cup.advance().is_none());
    }

    #[test]
    fn four_team_tournament_produces_champion() {
        let mut cup = Championship::new(
            vec!["Brazil", "France", "Argentina", "Germany"],
            Box::new(AlwaysSecond),
        );

        assert_eq!(cup.round_name(), Some("Semi-finals"));

        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner, &"France");
        assert_eq!(m1.loser, Some(&"Brazil"));
        assert_eq!(m1.round_name, Some("Semi-finals"));

        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner, &"Germany");
        assert_eq!(m2.loser, Some(&"Argentina"));
        assert_eq!(m2.round_name, Some("Semi-finals"));

        assert_eq!(cup.round_name(), Some("Final"));

        let m3 = cup.advance().unwrap();
        assert_eq!(m3.winner, &"Germany");
        assert_eq!(m3.loser, Some(&"France"));
        assert_eq!(m3.round_name, Some("Final"));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"Germany"));
        assert!(cup.advance().is_none());
    }

    #[test]
    fn five_team_tournament_uses_byes() {
        let mut cup = Championship::new(
            vec!["A", "B", "C", "D", "E"],
            Box::new(AlwaysFirst),
        );

        // 5 participants -> bracket of 8, 3 byes for A, B, C.
        let mut byes = 0;
        let mut real = 0;
        let mut seen = Vec::new();
        while let Some(m) = cup.advance() {
            if m.loser.is_none() {
                byes += 1;
            } else {
                real += 1;
            }
            seen.push(m.round_name);
        }

        assert_eq!(byes, 3);
        assert_eq!(real, 4); // 4 real matches total: 1 in QF, 2 in SF, 1 in Final
        assert_eq!(
            seen,
            vec![
                Some("Quarter-finals"),
                Some("Quarter-finals"),
                Some("Quarter-finals"),
                Some("Quarter-finals"),
                Some("Semi-finals"),
                Some("Semi-finals"),
                Some("Final"),
            ]
        );
        assert_eq!(cup.winner(), Some(&"A"));
    }

    #[test]
    fn three_team_tournament_produces_champion() {
        // 3 participants -> bracket of 4, 1 bye.
        let mut cup = Championship::new(vec!["A", "B", "C"], Box::new(AlwaysSecond));

        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner, &"A"); // A gets the bye
        assert_eq!(m1.loser, None);
        assert_eq!(m1.round_name, Some("Semi-finals"));

        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner, &"C"); // C beats B
        assert_eq!(m2.loser, Some(&"B"));
        assert_eq!(m2.round_name, Some("Semi-finals"));

        let m3 = cup.advance().unwrap();
        assert_eq!(m3.winner, &"C"); // C beats A
        assert_eq!(m3.loser, Some(&"A"));
        assert_eq!(m3.round_name, Some("Final"));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"C"));
    }

    #[test]
    fn eight_team_tournament_has_expected_round_names() {
        let mut cup = Championship::new(
            vec!["A", "B", "C", "D", "E", "F", "G", "H"],
            Box::new(AlwaysFirst),
        );

        let mut seen = Vec::new();
        while let Some(m) = cup.advance() {
            seen.push(m.round_name);
        }

        assert_eq!(
            seen,
            vec![
                Some("Quarter-finals"),
                Some("Quarter-finals"),
                Some("Quarter-finals"),
                Some("Quarter-finals"),
                Some("Semi-finals"),
                Some("Semi-finals"),
                Some("Final"),
            ]
        );
        assert_eq!(cup.winner(), Some(&"A"));
    }

    #[test]
    fn resolver_true_favors_first() {
        let mut cup = Championship::new(vec!["A", "B"], Box::new(AlwaysFirst));
        let m = cup.advance().unwrap();
        assert_eq!(m.winner, &"A");
        assert_eq!(m.loser, Some(&"B"));
    }

    #[test]
    fn resolver_false_favors_second() {
        let mut cup = Championship::new(vec!["A", "B"], Box::new(AlwaysSecond));
        let m = cup.advance().unwrap();
        assert_eq!(m.winner, &"B");
        assert_eq!(m.loser, Some(&"A"));
    }

    #[test]
    fn alternating_resolver_drives_bracket() {
        // 1st match: first wins, 2nd: second wins, 3rd: first wins, 4th: second wins
        // Bracket: A B C D with alternating bits produces A vs D final, A wins.
        let mut cup = Championship::new(
            vec!["A", "B", "C", "D"],
            Box::new(Alternating::new(0)),
        );

        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner, &"A"); // A beats B
        assert_eq!(m1.loser, Some(&"B"));

        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner, &"D"); // D beats C
        assert_eq!(m2.loser, Some(&"C"));

        let m3 = cup.advance().unwrap();
        assert_eq!(m3.winner, &"A"); // A beats D
        assert_eq!(m3.loser, Some(&"D"));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"A"));
    }

    #[test]
    fn stateful_resolver_drives_outcome() {
        struct Counter {
            calls: Cell<usize>,
        }
        impl MatchResolver<&str> for Counter {
            fn resolve(&self, _first: &&str, _second: &&str) -> bool {
                let call = self.calls.get();
                self.calls.set(call + 1);
                call % 2 == 0
            }
        }

        // 1st call returns true (first wins), 2nd call returns false (second wins).
        let mut cup = Championship::new(
            vec!["A", "B", "C", "D"],
            Box::new(Counter { calls: Cell::new(0) }),
        );
        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner, &"A"); // A beats B
        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner, &"D"); // D beats C (second wins on even call #1)
    }

    #[test]
    fn generic_participant_type_works() {
        let mut cup = Championship::new(vec![4u32, 2, 1, 3], Box::new(SeedAware));

        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner, &2); // lower seed wins: 2 beats 4
        assert_eq!(m1.loser, Some(&4));

        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner, &1); // 1 beats 3
        assert_eq!(m2.loser, Some(&3));

        let m3 = cup.advance().unwrap();
        assert_eq!(m3.winner, &1); // 1 beats 2
        assert_eq!(m3.loser, Some(&2));

        assert_eq!(cup.winner(), Some(&1));
    }

    #[test]
    fn round_names_for_known_sizes() {
        struct AlwaysFirstU8;
        impl MatchResolver<u8> for AlwaysFirstU8 {
            fn resolve(&self, _first: &u8, _second: &u8) -> bool {
                true
            }
        }

        fn round_name_for(n: usize) -> Option<&'static str> {
            Championship::new(vec![0u8; n], Box::new(AlwaysFirstU8)).round_name()
        }

        assert_eq!(round_name_for(32), Some("Round of 32"));
        assert_eq!(round_name_for(16), Some("Round of 16"));
        assert_eq!(round_name_for(8), Some("Quarter-finals"));
        assert_eq!(round_name_for(4), Some("Semi-finals"));
        assert_eq!(round_name_for(2), Some("Final"));

        // non-power-of-two counts pad up
        assert_eq!(round_name_for(5), Some("Quarter-finals"));
        assert_eq!(round_name_for(3), Some("Semi-finals"));
    }

    #[test]
    fn finished_championship_returns_no_matches() {
        let mut cup = Championship::new(vec!["A", "B"], Box::new(AlwaysFirst));
        cup.advance().unwrap();
        assert!(cup.is_finished());
        assert!(cup.advance().is_none());
        assert_eq!(cup.round_name(), None);
    }
}
