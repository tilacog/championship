use championship::{Championship, MatchResolver};

struct LexicographicResolver;

impl MatchResolver<&str> for LexicographicResolver {
    fn resolve(&self, first: &&str, second: &&str) -> bool {
        first < second
    }
}

struct CoinFlipResolver {
    /// 0 = first wins, 1 = second wins
    next: std::cell::Cell<u8>,
}

impl MatchResolver<&str> for CoinFlipResolver {
    fn resolve(&self, _first: &&str, _second: &&str) -> bool {
        let bit = self.next.get();
        self.next.set(1 - bit);
        bit == 0
    }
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

    let mut world_cup = Championship::new(teams, Box::new(LexicographicResolver));

    while let Some(m) = world_cup.advance() {
        println!(
            "{:8} | {:12} beat {:12}",
            m.round_name.unwrap_or("Round"),
            m.winner,
            m.loser,
        );
    }

    println!("\nChampion: {}", world_cup.winner().unwrap());

    // demo: stateful resolver
    let mut coin_cup = Championship::new(
        vec!["A", "B", "C", "D"],
        Box::new(CoinFlipResolver {
            next: std::cell::Cell::new(0),
        }),
    );

    println!("\nCoin-flip tournament:");
    while let Some(m) = coin_cup.advance() {
        println!("  {} beat {}", m.winner, m.loser);
    }
    println!("Coin champion: {}", coin_cup.winner().unwrap());
}
