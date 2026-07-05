# championship

Single-elimination tournament bracket in Rust.

```rust
use championship::{Championship, Match, MatchResolver, Participants, Winner};

#[derive(Debug, Clone)]
struct Team {
    name: &'static str,
    seed: u32,
}

struct LowerSeedWins;

impl MatchResolver<Team> for LowerSeedWins {
    fn resolve(&self, a: &Team, b: &Team) -> Winner {
        if a.seed < b.seed { Winner::First } else { Winner::Second }
    }
}

let teams = vec![
    Team { name: "Brazil", seed: 4 },
    Team { name: "France", seed: 2 },
    Team { name: "Argentina", seed: 1 },
    Team { name: "Germany", seed: 3 },
];

let mut cup = Championship::new(Participants::new(teams).unwrap(), LowerSeedWins);

while let Some(m) = cup.advance() {
    let round = m
        .round_name()
        .map(|r| r.to_string())
        .unwrap_or_else(|| "Round".into());

    match m {
        Match::Contest { winner, loser, .. } => {
            println!("{round}: {} beats {}", winner.name, loser.name);
        }
        Match::Bye { winner, .. } => {
            println!("{round}: {} gets a bye", winner.name);
        }
    }
}

let champion = cup.winner().unwrap();
println!("Champion: {} (seed {})", champion.name, champion.seed);
```

- Any participant count (`>= 2`); non-powers of two are padded with byes.
- `Participants::new` validates that at least two competitors are supplied.
- Resolvers return a typed [`Winner`] instead of a bare `bool`.
- A match is either [`Match::Contest`] or [`Match::Bye`], so a bye can never be
  confused with a missing loser.
- Resolvers are generic and monomorphized by default; stateful resolvers can
  simply own their state.
- Peek at the next real match with [`Championship::next_match`].

## Examples

```sh
cargo run --example basic
cargo run --example fifa2026
```
