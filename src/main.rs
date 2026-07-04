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
    println!("\n=== {} ===", name);
    let mut cup = Championship::new(teams, resolver);

    while let Some(m) = cup.advance() {
        match m.loser {
            Some(loser) => println!(
                "{:8} | {:12} beat {:12}",
                m.round_name.unwrap_or("Round"),
                m.winner,
                loser,
            ),
            None => println!(
                "{:8} | {:12} gets a bye",
                m.round_name.unwrap_or("Round"),
                m.winner,
            ),
        }
    }

    println!("Champion: {}", cup.winner().unwrap());
}

fn main() {
    let teams = vec![
        "Brazil",
        "France",
        "Argentina",
        "Germany",
        "Spain",
        "Portugal",
        "England",
        "Netherlands",
    ];
    run_tournament("World Cup (power of two)", teams, Box::new(LexicographicResolver));

    // 6 teams: bracket of 8, top 2 seeds get byes.
    run_tournament(
        "Odd-sized bracket (6 teams)",
        vec!["A", "B", "C", "D", "E", "F"],
        Box::new(CoinFlipResolver {
            next: std::cell::Cell::new(0),
        }),
    );
}
