//! A single-elimination championship for a power-of-two bracket.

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
    pub loser: &'a P,
    pub round_name: Option<&'static str>,
}

/// Single-elimination tournament.
///
/// `resolver` receives the two competitors and returns `true` if the first one
/// wins, `false` if the second one wins.
pub struct Championship<P> {
    participants: Vec<P>,
    active: VecDeque<usize>,
    resolver: Box<dyn MatchResolver<P>>,
    round_size: usize,
}

impl<P> Championship<P> {
    pub fn new(participants: Vec<P>, resolver: Box<dyn MatchResolver<P>>) -> Self {
        let n = participants.len();
        assert!(n >= 2, "need at least two participants");
        assert!(n.is_power_of_two(), "participant count must be a power of two");
        Self {
            participants,
            active: (0..n).collect(),
            resolver,
            round_size: n,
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
        let (winner, loser) = if self.resolver.resolve(&self.participants[first], &self.participants[second]) {
            (first, second)
        } else {
            (second, first)
        };
        self.active.push_back(winner);

        if self.active.len() * 2 == self.round_size {
            self.round_size = self.active.len();
        }

        Some(Match {
            winner: &self.participants[winner],
            loser: &self.participants[loser],
            round_name,
        })
    }

    pub fn is_finished(&self) -> bool {
        self.active.len() < 2
    }

    pub fn winner(&self) -> Option<&P> {
        self.active.front().map(|&i| &self.participants[i])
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_team_tournament_produces_champion() {
        struct AlwaysSecond;
        impl MatchResolver<&str> for AlwaysSecond {
            fn resolve(&self, _first: &&str, _second: &&str) -> bool {
                false
            }
        }

        let mut cup = Championship::new(
            vec!["Brazil", "France", "Argentina", "Germany"],
            Box::new(AlwaysSecond),
        );

        assert_eq!(cup.round_name(), Some("Semi-finals"));

        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner, &"France");
        assert_eq!(m1.loser, &"Brazil");
        assert_eq!(m1.round_name, Some("Semi-finals"));

        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner, &"Germany");
        assert_eq!(m2.loser, &"Argentina");
        assert_eq!(m2.round_name, Some("Semi-finals"));

        assert_eq!(cup.round_name(), Some("Final"));

        let m3 = cup.advance().unwrap();
        assert_eq!(m3.winner, &"Germany");
        assert_eq!(m3.loser, &"France");
        assert_eq!(m3.round_name, Some("Final"));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"Germany"));
        assert!(cup.advance().is_none());
    }

    #[test]
    fn resolver_true_favors_first() {
        struct AlwaysFirst;
        impl MatchResolver<&str> for AlwaysFirst {
            fn resolve(&self, _first: &&str, _second: &&str) -> bool {
                true
            }
        }

        let mut cup = Championship::new(vec!["A", "B"], Box::new(AlwaysFirst));
        let m = cup.advance().unwrap();
        assert_eq!(m.winner, &"A");
        assert_eq!(m.loser, &"B");
    }

    #[test]
    fn resolver_false_favors_second() {
        struct AlwaysSecond;
        impl MatchResolver<&str> for AlwaysSecond {
            fn resolve(&self, _first: &&str, _second: &&str) -> bool {
                false
            }
        }

        let mut cup = Championship::new(vec!["A", "B"], Box::new(AlwaysSecond));
        let m = cup.advance().unwrap();
        assert_eq!(m.winner, &"B");
        assert_eq!(m.loser, &"A");
    }
}
