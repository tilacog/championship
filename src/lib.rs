//! A single-elimination championship.

use std::collections::VecDeque;
use std::fmt;

/// The winner of a single match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    /// The first participant wins.
    First,
    /// The second participant wins.
    Second,
}

/// Resolves a single match between two participants.
pub trait MatchResolver<P> {
    /// Return the winner of the match.
    fn resolve(&self, first: &P, second: &P) -> Winner;
}

/// The name of a standard tournament round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundName {
    RoundOf32,
    RoundOf16,
    QuarterFinals,
    SemiFinals,
    Final,
}

impl fmt::Display for RoundName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RoundName::RoundOf32 => write!(f, "Round of 32"),
            RoundName::RoundOf16 => write!(f, "Round of 16"),
            RoundName::QuarterFinals => write!(f, "Quarter-finals"),
            RoundName::SemiFinals => write!(f, "Semi-finals"),
            RoundName::Final => write!(f, "Final"),
        }
    }
}

/// The result of one bracket match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match<'a, P> {
    /// A real contest between two participants.
    Contest {
        winner: &'a P,
        loser: &'a P,
        round_name: Option<RoundName>,
    },
    /// A participant advances automatically (a bye).
    Bye {
        winner: &'a P,
        round_name: Option<RoundName>,
    },
}

impl<'a, P> Match<'a, P> {
    /// The participant that advanced.
    #[must_use]
    pub fn winner(&self) -> &'a P {
        match self {
            Match::Contest { winner, .. } | Match::Bye { winner, .. } => winner,
        }
    }

    /// The name of the round this match belongs to, if known.
    #[must_use]
    pub fn round_name(&self) -> Option<RoundName> {
        match self {
            Match::Contest { round_name, .. } | Match::Bye { round_name, .. } => *round_name,
        }
    }

    /// `true` if this match was a bye rather than a real contest.
    #[must_use]
    pub fn is_bye(&self) -> bool {
        matches!(self, Match::Bye { .. })
    }
}

/// A validated list of at least two participants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participants<P>(Vec<P>);

impl<P> Participants<P> {
    /// Create a participant list.
    ///
    /// Returns `None` if fewer than two participants are supplied.
    #[must_use]
    pub fn new(participants: Vec<P>) -> Option<Self> {
        if participants.len() >= 2 {
            Some(Self(participants))
        } else {
            None
        }
    }

    /// Borrow the underlying slice.
    #[must_use]
    pub fn as_slice(&self) -> &[P] {
        &self.0
    }

    /// Unwrap into the underlying vector.
    #[must_use]
    pub fn into_vec(self) -> Vec<P> {
        self.0
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn get(&self, index: ParticipantIndex) -> &P {
        &self.0[index.0]
    }
}

impl<P> TryFrom<Vec<P>> for Participants<P> {
    type Error = ();

    fn try_from(value: Vec<P>) -> Result<Self, Self::Error> {
        Self::new(value).ok_or(())
    }
}

/// Newtype for a valid index into [`Participants`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParticipantIndex(usize);

impl ParticipantIndex {
    fn new(index: usize) -> Self {
        Self(index)
    }
}

/// Single-elimination tournament.
///
/// `resolver` receives the two competitors and returns the winner. Participant
/// count need not be a power of two; the bracket is padded with byes for the
/// first `byes` participants (assumed to be the highest seeds).
pub struct Championship<P, R: MatchResolver<P>> {
    participants: Participants<P>,
    active: VecDeque<Option<ParticipantIndex>>,
    resolver: R,
    round_size: usize,
}

impl<P, R> Championship<P, R>
where
    R: MatchResolver<P>,
{
    /// Create a new tournament from a validated participant list.
    pub fn new(participants: Participants<P>, resolver: R) -> Self {
        let n = participants.len();
        let bracket_size = n.next_power_of_two();
        let byes = bracket_size - n;

        let mut active = VecDeque::with_capacity(bracket_size);
        for i in 0..byes {
            active.push_back(None);
            active.push_back(Some(ParticipantIndex::new(i)));
        }
        for i in byes..n {
            active.push_back(Some(ParticipantIndex::new(i)));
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
    ///
    /// # Panics
    ///
    /// Panics if two byes are ever paired against each other, which can only
    /// happen if the internal bracket state is corrupted.
    pub fn advance(&mut self) -> Option<Match<'_, P>> {
        if self.active.len() < 2 {
            return None;
        }

        let round_name = self.round_name();
        let first = self.active.pop_front().unwrap();
        let second = self.active.pop_front().unwrap();

        let (winner, loser) = match (first, second) {
            (Some(a), Some(b)) => {
                match self
                    .resolver
                    .resolve(self.participants.get(a), self.participants.get(b))
                {
                    Winner::First => (a, Some(b)),
                    Winner::Second => (b, Some(a)),
                }
            }
            (Some(a), None) | (None, Some(a)) => (a, None),
            (None, None) => panic!("two byes should never be paired"),
        };

        self.active.push_back(Some(winner));

        if self.active.len() * 2 == self.round_size {
            self.round_size = self.active.len();
        }

        let winner_ref = self.participants.get(winner);
        Some(match loser {
            Some(loser_index) => Match::Contest {
                winner: winner_ref,
                loser: self.participants.get(loser_index),
                round_name,
            },
            None => Match::Bye {
                winner: winner_ref,
                round_name,
            },
        })
    }

    pub fn is_finished(&self) -> bool {
        self.active.len() < 2
    }

    pub fn winner(&self) -> Option<&P> {
        self.active
            .front()
            .and_then(|opt| opt.map(|i| self.participants.get(i)))
    }

    pub fn round_name(&self) -> Option<RoundName> {
        match self.round_size {
            2 => Some(RoundName::Final),
            4 => Some(RoundName::SemiFinals),
            8 => Some(RoundName::QuarterFinals),
            16 => Some(RoundName::RoundOf16),
            32 => Some(RoundName::RoundOf32),
            _ => None,
        }
    }

    /// Returns the two participants that will compete in the next match,
    /// without advancing the tournament. Returns `None` if the next pairing
    /// involves a bye or the tournament is finished.
    pub fn next_match(&self) -> Option<(&P, &P)> {
        let first = self.active.front().copied().flatten()?;
        let second = self.active.get(1).copied().flatten()?;
        Some((self.participants.get(first), self.participants.get(second)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct AlwaysFirst;
    impl MatchResolver<&str> for AlwaysFirst {
        fn resolve(&self, _first: &&str, _second: &&str) -> Winner {
            Winner::First
        }
    }

    struct AlwaysSecond;
    impl MatchResolver<&str> for AlwaysSecond {
        fn resolve(&self, _first: &&str, _second: &&str) -> Winner {
            Winner::Second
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
        fn resolve(&self, _first: &&str, _second: &&str) -> Winner {
            let bit = self.next.get();
            self.next.set(1 - bit);
            if bit == 0 {
                Winner::First
            } else {
                Winner::Second
            }
        }
    }

    struct SeedAware;
    impl MatchResolver<u32> for SeedAware {
        fn resolve(&self, first: &u32, second: &u32) -> Winner {
            // lower seed wins
            if first < second {
                Winner::First
            } else {
                Winner::Second
            }
        }
    }

    #[test]
    fn rejects_too_few_participants() {
        assert!(Participants::new(vec!["only"]).is_none());
        assert!(Participants::<i32>::new(vec![]).is_none());
    }

    #[test]
    fn smallest_tournament_produces_champion() {
        let mut cup = Championship::new(Participants::new(vec!["A", "B"]).unwrap(), AlwaysSecond);
        let m = cup.advance().unwrap();
        assert!(matches!(
            m,
            Match::Contest {
                winner: &"B",
                loser: &"A",
                round_name: Some(RoundName::Final)
            }
        ));
        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"B"));
        assert!(cup.advance().is_none());
    }

    #[test]
    fn four_team_tournament_produces_champion() {
        let mut cup = Championship::new(
            Participants::new(vec!["Brazil", "France", "Argentina", "Germany"]).unwrap(),
            AlwaysSecond,
        );

        assert_eq!(cup.round_name(), Some(RoundName::SemiFinals));

        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner(), &"France");
        assert!(matches!(
            m1,
            Match::Contest {
                winner: &"France",
                loser: &"Brazil",
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner(), &"Germany");
        assert!(matches!(
            m2,
            Match::Contest {
                winner: &"Germany",
                loser: &"Argentina",
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        assert_eq!(cup.round_name(), Some(RoundName::Final));

        let m3 = cup.advance().unwrap();
        assert_eq!(m3.winner(), &"Germany");
        assert!(matches!(
            m3,
            Match::Contest {
                winner: &"Germany",
                loser: &"France",
                round_name: Some(RoundName::Final)
            }
        ));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"Germany"));
        assert!(cup.advance().is_none());
    }

    #[test]
    fn five_team_tournament_uses_byes() {
        let mut cup = Championship::new(
            Participants::new(vec!["A", "B", "C", "D", "E"]).unwrap(),
            AlwaysFirst,
        );

        // 5 participants -> bracket of 8, 3 byes for A, B, C.
        let mut byes = 0;
        let mut real = 0;
        let mut seen = Vec::new();
        while let Some(m) = cup.advance() {
            if m.is_bye() {
                byes += 1;
            } else {
                real += 1;
            }
            seen.push(m.round_name());
        }

        assert_eq!(byes, 3);
        assert_eq!(real, 4); // 4 real matches total: 1 in QF, 2 in SF, 1 in Final
        assert_eq!(
            seen,
            vec![
                Some(RoundName::QuarterFinals),
                Some(RoundName::QuarterFinals),
                Some(RoundName::QuarterFinals),
                Some(RoundName::QuarterFinals),
                Some(RoundName::SemiFinals),
                Some(RoundName::SemiFinals),
                Some(RoundName::Final),
            ]
        );
        assert_eq!(cup.winner(), Some(&"A"));
    }

    #[test]
    fn three_team_tournament_produces_champion() {
        // 3 participants -> bracket of 4, 1 bye.
        let mut cup = Championship::new(
            Participants::new(vec!["A", "B", "C"]).unwrap(),
            AlwaysSecond,
        );

        let m1 = cup.advance().unwrap();
        assert!(matches!(
            m1,
            Match::Bye {
                winner: &"A",
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m2 = cup.advance().unwrap();
        assert!(matches!(
            m2,
            Match::Contest {
                winner: &"C",
                loser: &"B",
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m3 = cup.advance().unwrap();
        assert!(matches!(
            m3,
            Match::Contest {
                winner: &"C",
                loser: &"A",
                round_name: Some(RoundName::Final)
            }
        ));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"C"));
    }

    #[test]
    fn eight_team_tournament_has_expected_round_names() {
        let mut cup = Championship::new(
            Participants::new(vec!["A", "B", "C", "D", "E", "F", "G", "H"]).unwrap(),
            AlwaysFirst,
        );

        let mut seen = Vec::new();
        while let Some(m) = cup.advance() {
            seen.push(m.round_name());
        }

        assert_eq!(
            seen,
            vec![
                Some(RoundName::QuarterFinals),
                Some(RoundName::QuarterFinals),
                Some(RoundName::QuarterFinals),
                Some(RoundName::QuarterFinals),
                Some(RoundName::SemiFinals),
                Some(RoundName::SemiFinals),
                Some(RoundName::Final),
            ]
        );
        assert_eq!(cup.winner(), Some(&"A"));
    }

    #[test]
    fn resolver_first_wins() {
        let mut cup = Championship::new(Participants::new(vec!["A", "B"]).unwrap(), AlwaysFirst);
        let m = cup.advance().unwrap();
        assert!(matches!(
            m,
            Match::Contest {
                winner: &"A",
                loser: &"B",
                round_name: Some(RoundName::Final)
            }
        ));
    }

    #[test]
    fn resolver_second_wins() {
        let mut cup = Championship::new(Participants::new(vec!["A", "B"]).unwrap(), AlwaysSecond);
        let m = cup.advance().unwrap();
        assert!(matches!(
            m,
            Match::Contest {
                winner: &"B",
                loser: &"A",
                round_name: Some(RoundName::Final)
            }
        ));
    }

    #[test]
    fn alternating_resolver_drives_bracket() {
        // 1st match: first wins, 2nd: second wins, 3rd: first wins, 4th: second wins
        // Bracket: A B C D with alternating bits produces A vs D final, A wins.
        let mut cup = Championship::new(
            Participants::new(vec!["A", "B", "C", "D"]).unwrap(),
            Alternating::new(0),
        );

        let m1 = cup.advance().unwrap();
        assert!(matches!(
            m1,
            Match::Contest {
                winner: &"A",
                loser: &"B",
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m2 = cup.advance().unwrap();
        assert!(matches!(
            m2,
            Match::Contest {
                winner: &"D",
                loser: &"C",
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m3 = cup.advance().unwrap();
        assert!(matches!(
            m3,
            Match::Contest {
                winner: &"A",
                loser: &"D",
                round_name: Some(RoundName::Final)
            }
        ));

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"A"));
    }

    #[test]
    fn stateful_resolver_drives_outcome() {
        struct Counter {
            calls: Cell<usize>,
        }
        impl MatchResolver<&str> for Counter {
            fn resolve(&self, _first: &&str, _second: &&str) -> Winner {
                let call = self.calls.get();
                self.calls.set(call + 1);
                if call.is_multiple_of(2) {
                    Winner::First
                } else {
                    Winner::Second
                }
            }
        }

        // 1st call returns first wins, 2nd call returns second wins.
        let mut cup = Championship::new(
            Participants::new(vec!["A", "B", "C", "D"]).unwrap(),
            Counter {
                calls: Cell::new(0),
            },
        );
        let m1 = cup.advance().unwrap();
        assert_eq!(m1.winner(), &"A"); // A beats B
        let m2 = cup.advance().unwrap();
        assert_eq!(m2.winner(), &"D"); // D beats C (second wins on even call #1)
    }

    #[test]
    fn generic_participant_type_works() {
        let mut cup = Championship::new(Participants::new(vec![4u32, 2, 1, 3]).unwrap(), SeedAware);

        let m1 = cup.advance().unwrap();
        assert!(matches!(
            m1,
            Match::Contest {
                winner: &2,
                loser: &4,
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m2 = cup.advance().unwrap();
        assert!(matches!(
            m2,
            Match::Contest {
                winner: &1,
                loser: &3,
                round_name: Some(RoundName::SemiFinals)
            }
        ));

        let m3 = cup.advance().unwrap();
        assert!(matches!(
            m3,
            Match::Contest {
                winner: &1,
                loser: &2,
                round_name: Some(RoundName::Final)
            }
        ));

        assert_eq!(cup.winner(), Some(&1));
    }

    #[test]
    fn round_names_for_known_sizes() {
        struct AlwaysFirstU8;
        impl MatchResolver<u8> for AlwaysFirstU8 {
            fn resolve(&self, _first: &u8, _second: &u8) -> Winner {
                Winner::First
            }
        }

        fn round_name_for(n: usize) -> Option<RoundName> {
            Championship::new(Participants::new(vec![0u8; n]).unwrap(), AlwaysFirstU8).round_name()
        }

        assert_eq!(round_name_for(32), Some(RoundName::RoundOf32));
        assert_eq!(round_name_for(16), Some(RoundName::RoundOf16));
        assert_eq!(round_name_for(8), Some(RoundName::QuarterFinals));
        assert_eq!(round_name_for(4), Some(RoundName::SemiFinals));
        assert_eq!(round_name_for(2), Some(RoundName::Final));

        // non-power-of-two counts pad up
        assert_eq!(round_name_for(5), Some(RoundName::QuarterFinals));
        assert_eq!(round_name_for(3), Some(RoundName::SemiFinals));
    }

    #[test]
    fn finished_championship_returns_no_matches() {
        let mut cup = Championship::new(Participants::new(vec!["A", "B"]).unwrap(), AlwaysFirst);
        cup.advance().unwrap();
        assert!(cup.is_finished());
        assert!(cup.advance().is_none());
        assert_eq!(cup.round_name(), None);
    }

    #[test]
    fn participants_try_from_vec() {
        let participants: Participants<&str> = vec!["A", "B"].try_into().unwrap();
        assert_eq!(participants.as_slice(), &["A", "B"]);
        let empty: Result<Participants<&str>, ()> = Vec::new().try_into();
        assert!(empty.is_err());
    }
}
