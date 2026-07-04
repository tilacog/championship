use championship::{Championship, MatchResolver};

struct LexicographicResolver;

impl MatchResolver<&str> for LexicographicResolver {
    fn resolve(&self, first: &&str, second: &&str) -> bool {
        first < second
    }
}

struct CoinFlipResolver {
    next: std::cell::Cell<u8>,
}

impl MatchResolver<&str> for CoinFlipResolver {
    fn resolve(&self, _first: &&str, _second: &&str) -> bool {
        let bit = self.next.get();
        self.next.set(1 - bit);
        bit == 0
    }
}

fn run_tournament(
    name: &str,
    teams: Vec<&'static str>,
    resolver: Box<dyn MatchResolver<&'static str>>,
) {
    println!("┌────────────────────────────────────────┐");
    println!("│ {:38} │", name);
    println!("└────────────────────────────────────────┘");

    let mut cup = Championship::new(teams, resolver);
    let mut last_round = "";

    while let Some(m) = cup.advance() {
        let round = m.round_name.unwrap_or("Round");
        if round != last_round {
            println!("\n{}", round);
            println!("{}", "─".repeat(round.len()));
            last_round = round;
        }

        match m.loser {
            Some(loser) => println!("  {:12} beats {}", m.winner, loser),
            None => println!("  {:12} gets a bye", m.winner),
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
        Box::new(LexicographicResolver),
    );

    run_tournament(
        "Odd-sized bracket (6 teams)",
        vec!["A", "B", "C", "D", "E", "F"],
        Box::new(CoinFlipResolver {
            next: std::cell::Cell::new(0),
        }),
    );
}
