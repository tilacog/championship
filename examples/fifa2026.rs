use championship::{Championship, MatchResolver};
use rand::Rng;

struct RandomResolver;

impl MatchResolver<&str> for RandomResolver {
    fn resolve(&self, _first: &&str, _second: &&str) -> bool {
        rand::rng().random_bool(0.5)
    }
}

fn main() {
    // FIFA 2026 World Cup projected knockout participants (48-team expanded format).
    let teams = vec![
        // Group winners
        "Argentina", "France", "Spain", "England", "Brazil", "Germany",
        "Netherlands", "Portugal", "Belgium", "Italy", "Uruguay", "Croatia",
        // Runners-up
        "Denmark", "Mexico", "USA", "Switzerland", "Colombia", "Japan",
        "Morocco", "Senegal", "Iran", "Ukraine", "Australia", "Serbia",
        // Third-place qualifiers
        "Ecuador", "Canada", "South Korea", "Cameroon", "Ghana", "Poland",
        "Turkey", "Saudi Arabia",
    ];

    let mut cup = Championship::new(teams, Box::new(RandomResolver));
    let mut last_round = "";

    println!("╔═══════════════════════════════════════════╗");
    println!("║   FIFA 2026 World Cup Knockout Simulation ║");
    println!("╚═══════════════════════════════════════════╝\n");

    while let Some(m) = cup.advance() {
        let round = m.round_name.unwrap_or("Round");
        if round != last_round {
            if !last_round.is_empty() {
                println!();
            }
            println!("{}", round);
            println!("{}", "═".repeat(round.len()));
            last_round = round;
        }

        match m.loser {
            Some(loser) => println!("  {:16} beats {}", m.winner, loser),
            None => println!("  {:16} gets a bye", m.winner),
        }
    }

    println!("\n🏆 FIFA 2026 Champion: {}\n", cup.winner().unwrap());
}
