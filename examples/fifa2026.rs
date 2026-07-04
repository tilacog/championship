use championship::{Championship, MatchResolver};
use rand::Rng;

struct RandomResolver;

impl MatchResolver<&str> for RandomResolver {
    fn resolve(&self, _first: &&str, _second: &&str) -> bool {
        rand::rng().random_bool(0.5)
    }
}

fn main() {
    // FIFA 2026 World Cup projected participants (48-team expanded format, realigned to a bracket).
    // For the example we model the knockout bracket participants.
    let teams = vec![
        // Pot 1 / group winners
        "Argentina", "France", "Spain", "England", "Brazil", "Germany", "Netherlands", "Portugal",
        "Belgium", "Italy", "Uruguay", "Croatia",
        // Pot 2 / runners-up
        "Denmark", "Mexico", "USA", "Switzerland", "Colombia", "Japan", "Morocco", "Senegal",
        "Iran", "Ukraine", "Australia", "Serbia",
        // Pot 3 / third-place qualifiers (knockout stage)
        "Ecuador", "Canada", "South Korea", "Cameroon", "Ghana", "Poland", "Turkey", "Saudi Arabia",
    ];

    let mut cup = Championship::new(teams, Box::new(RandomResolver));

    println!("=== FIFA 2026 Knockout Simulation ===\n");
    while let Some(m) = cup.advance() {
        match m.loser {
            Some(loser) => println!(
                "{:8} | {:16} beat {:16}",
                m.round_name.unwrap_or("Round"),
                m.winner,
                loser,
            ),
            None => println!(
                "{:8} | {:16} gets a bye",
                m.round_name.unwrap_or("Round"),
                m.winner,
            ),
        }
    }

    println!("\nFIFA 2026 Champion: {}", cup.winner().unwrap());
}
