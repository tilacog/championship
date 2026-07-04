//! A generic, single-elimination championship in the FIFA World Cup knockout style.

use std::fmt;

/// Error returned when a championship cannot be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampionshipError {
    /// There must be at least two participants.
    TooFewParticipants,
    /// The number of participants must be a power of two for a balanced knockout bracket.
    NotPowerOfTwo,
}

impl fmt::Display for ChampionshipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChampionshipError::TooFewParticipants => {
                write!(f, "a championship needs at least two participants")
            }
            ChampionshipError::NotPowerOfTwo => write!(
                f,
                "participant count must be a power of two (e.g. 2, 4, 8, 16, 32)"
            ),
        }
    }
}

impl std::error::Error for ChampionshipError {}

/// Outcome of a single match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchOutcome<'a, P> {
    /// Round number, starting at 1.
    pub round: u32,
    /// Index of the match inside the current round, starting at 0.
    pub match_in_round: usize,
    /// First competitor.
    pub first: &'a P,
    /// Second competitor.
    pub second: &'a P,
    /// The match winner.
    pub winner: &'a P,
    /// 0 if `first` won, 1 if `second` won.
    pub winner_bit: u8,
}

/// A generic, single-elimination championship.
///
/// The championship is generic over the participant type `P`. Match results are
/// produced by a function pointer `resolver` that receives two participants by
/// reference and returns a bit: `0` means the first participant wins, anything
/// else means the second participant wins.
///
/// The bracket requires a power-of-two number of participants so every round is
/// perfectly balanced, just like the FIFA World Cup knockout phase.
pub struct Championship<P> {
    participants: Vec<P>,
    current_round: Vec<usize>,
    next_round: Vec<usize>,
    match_index: usize,
    round_number: u32,
    finished: bool,
    resolver: fn(&P, &P) -> u8,
}

impl<P> Championship<P> {
    /// Creates a new championship.
    ///
    /// # Errors
    /// - `ChampionshipError::TooFewParticipants` if fewer than two participants are given.
    /// - `ChampionshipError::NotPowerOfTwo` if the participant count is not a power of two.
    pub fn new(
        participants: Vec<P>,
        resolver: fn(&P, &P) -> u8,
    ) -> Result<Self, ChampionshipError> {
        let len = participants.len();
        if len < 2 {
            return Err(ChampionshipError::TooFewParticipants);
        }
        if !len.is_power_of_two() {
            return Err(ChampionshipError::NotPowerOfTwo);
        }

        Ok(Self {
            participants,
            current_round: (0..len).collect(),
            next_round: Vec::with_capacity(len / 2),
            match_index: 0,
            round_number: 1,
            finished: false,
            resolver,
        })
    }

    /// Plays the next scheduled match and returns its outcome.
    ///
    /// Returns `None` when the championship is finished.
    pub fn advance_one_match(&mut self) -> Option<MatchOutcome<'_, P>> {
        if self.finished {
            return None;
        }

        let match_in_round = self.match_index;
        let idx1 = self.current_round[self.match_index * 2];
        let idx2 = self.current_round[self.match_index * 2 + 1];

        let first = &self.participants[idx1];
        let second = &self.participants[idx2];

        let winner_bit = (self.resolver)(first, second);
        let winner_idx = if winner_bit == 0 { idx1 } else { idx2 };

        self.next_round.push(winner_idx);
        self.match_index += 1;

        // If we have completed the current round, prepare the next one or finish.
        if self.match_index == self.current_round.len() / 2 {
            if self.next_round.len() == 1 {
                self.finished = true;
            } else {
                self.current_round = std::mem::take(&mut self.next_round);
                self.next_round = Vec::with_capacity(self.current_round.len() / 2);
                self.match_index = 0;
                self.round_number += 1;
            }
        }

        Some(MatchOutcome {
            round: self.round_number,
            match_in_round,
            first,
            second,
            winner: &self.participants[winner_idx],
            winner_bit,
        })
    }

    /// Returns `true` if the championship has finished.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Returns the champion if the championship has finished.
    pub fn winner(&self) -> Option<&P> {
        if self.finished {
            self.next_round.first().map(|&idx| &self.participants[idx])
        } else {
            None
        }
    }

    /// Returns the current round number.
    pub fn round(&self) -> u32 {
        self.round_number
    }

    /// Returns the number of matches left in the current round.
    pub fn matches_remaining_in_round(&self) -> usize {
        self.current_round.len() / 2 - self.match_index
    }

    /// Returns a friendly name for the current round (FIFA World Cup style).
    pub fn round_name(&self) -> Option<&'static str> {
        let alive = self.current_round.len();
        Some(match alive {
            2 => "Final",
            4 => "Semi-finals",
            8 => "Quarter-finals",
            16 => "Round of 16",
            32 => "Round of 32",
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn always_first<T>(_: &T, _: &T) -> u8 {
        0
    }

    fn always_second<T>(_: &T, _: &T) -> u8 {
        1
    }

    #[test]
    fn rejects_too_few_participants() {
        let result = Championship::new(vec!["only"], |_: &&str, _: &&str| 0);
        assert!(matches!(result, Err(ChampionshipError::TooFewParticipants)));
    }

    #[test]
    fn rejects_unbalanced_bracket() {
        let result = Championship::new(vec!["a", "b", "c"], |_: &&str, _: &&str| 0);
        assert!(matches!(result, Err(ChampionshipError::NotPowerOfTwo)));
    }

    #[test]
    fn four_team_tournament_produces_champion() {
        let mut cup = Championship::new(
            vec!["Brazil", "France", "Argentina", "Germany"],
            |_first, _second| 1, // second participant always wins
        )
        .unwrap();

        assert!(!cup.is_finished());
        assert_eq!(cup.round_name(), Some("Semi-finals"));

        let m1 = cup.advance_one_match().unwrap();
        assert_eq!(m1.first, &"Brazil");
        assert_eq!(m1.second, &"France");
        assert_eq!(m1.winner, &"France");
        assert_eq!(m1.winner_bit, 1);

        let m2 = cup.advance_one_match().unwrap();
        assert_eq!(m2.first, &"Argentina");
        assert_eq!(m2.second, &"Germany");
        assert_eq!(m2.winner, &"Germany");

        assert_eq!(cup.round(), 2);
        assert_eq!(cup.round_name(), Some("Final"));

        let m3 = cup.advance_one_match().unwrap();
        assert_eq!(m3.first, &"France");
        assert_eq!(m3.second, &"Germany");
        assert_eq!(m3.winner, &"Germany");

        assert!(cup.is_finished());
        assert_eq!(cup.winner(), Some(&"Germany"));
        assert!(cup.advance_one_match().is_none());
    }

    #[test]
    fn resolver_bit_zero_favors_first() {
        let mut cup = Championship::new(vec!["A", "B"], always_first).unwrap();
        let outcome = cup.advance_one_match().unwrap();
        assert_eq!(outcome.winner, &"A");
        assert_eq!(outcome.winner_bit, 0);
    }

    #[test]
    fn resolver_bit_one_favors_second() {
        let mut cup = Championship::new(vec!["A", "B"], always_second).unwrap();
        let outcome = cup.advance_one_match().unwrap();
        assert_eq!(outcome.winner, &"B");
        assert_eq!(outcome.winner_bit, 1);
    }
}
