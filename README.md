# championship

Single-elimination tournament bracket in Rust.

```rust
use championship::{Championship, Match, MatchResolver, Participants, Winner};

struct BetterSeed;
impl MatchResolver<u32> for BetterSeed {
    fn resolve(&self, a: &u32, b: &u32) -> Winner {
        if a < b { Winner::First } else { Winner::Second }
    }
}

let mut cup = Championship::new(
    Participants::new(vec![4u32, 2, 1, 3]).unwrap(),
    BetterSeed,
);
while let Some(m) = cup.advance() {
    match m {
        Match::Contest { winner, loser, round_name } => {
            println!(
                "{}: {:?} beat {:?}",
                round_name.map(|r| r.to_string()).unwrap_or_else(|| "Round".into()),
                winner,
                loser,
            );
        }
        Match::Bye { winner, round_name } => {
            println!(
                "{}: {:?} gets a bye",
                round_name.map(|r| r.to_string()).unwrap_or_else(|| "Round".into()),
                winner,
            );
        }
    }
}
println!("Champion: {:?}", cup.winner().unwrap());
```

- Any participant count (`>= 2`); non-powers of two are padded with byes. Use
  [`Participants::new`] to validate the participant list before creating a
  tournament.
- Resolvers return a typed [`Winner`] instead of a bare `bool`, and a match
  result is represented as [`Match::Contest`] or [`Match::Bye`], so a bye can
  never be confused with a missing loser.
- Resolvers are generic and monomorphized by default; stateful resolvers can
  simply own their state.

## Examples

```sh
cargo run --example basic
cargo run --example fifa2026
```
