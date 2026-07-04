# championship

Single-elimination tournament bracket in Rust.

```rust
use championship::{Championship, MatchResolver};

struct BetterSeed;
impl MatchResolver<u32> for BetterSeed {
    fn resolve(&self, a: &u32, b: &u32) -> bool { a < b }
}

let mut cup = Championship::new(vec![4u32, 2, 1, 3], Box::new(BetterSeed));
while let Some(m) = cup.advance() {
    println!("{}: {:?} beat {:?}", m.round_name.unwrap_or("Round"), m.winner, m.loser);
}
println!("Champion: {:?}", cup.winner().unwrap());
```

- Any participant count (`>= 2`); non-powers of two are padded with byes.
- Resolvers are trait objects, so they can carry state.
- `Match.loser` is `Option<&P>`; `None` means a bye.

## Examples

```sh
cargo run --example basic
cargo run --example fifa2026
```
