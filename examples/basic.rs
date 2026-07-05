use championship::{Championship, Match, MatchResolver, Participants, Winner};

struct LexicographicResolver;

impl MatchResolver<&str> for LexicographicResolver {
    fn resolve(&self, first: &&str, second: &&str) -> Winner {
        if first < second {
            Winner::First
        } else {
            Winner::Second
        }
    }
}

struct CoinFlipResolver {
    next: std::cell::Cell<u8>,
}

impl MatchResolver<&str> for CoinFlipResolver {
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

fn run_tournament<R: MatchResolver<&'static str>>(
    name: &str,
    teams: Vec<&'static str>,
    resolver: R,
) {
    println!("┌────────────────────────────────────────┐");
    println!("│ {:38} │", name);
    println!("└────────────────────────────────────────┘");

    let mut cup = Championship::new(Participants::new(teams).unwrap(), resolver);
    let mut last_round = String::new();

    while let Some(m) = cup.advance() {
        let round = m
            .round_name()
            .map(|r| r.to_string())
            .unwrap_or_else(|| "Round".to_string());
        if round != last_round {
            if !last_round.is_empty() {
                println!();
            }
            println!("{}", round);
            println!("{}", "─".repeat(round.len()));
            last_round = round;
        }

        match m {
            Match::Contest { winner, loser, .. } => {
                println!("  {:12} beats {}", winner, loser);
            }
            Match::Bye { winner, .. } => {
                println!("  {:12} gets a bye", winner);
            }
        }
    }

    println!("\n🏆 Champion: {}\n", cup.winner().unwrap());
}

fn main() {
    run_tournament(
        "Power-of-two bracket",
        vec![
            "Brazil",
            "France",
            "Argentina",
            "Germany",
            "Spain",
            "Portugal",
            "England",
            "Netherlands",
        ],
        LexicographicResolver,
    );

    run_tournament(
        "Odd-sized bracket (6 teams)",
        vec!["A", "B", "C", "D", "E", "F"],
        CoinFlipResolver {
            next: std::cell::Cell::new(0),
        },
    );
}
