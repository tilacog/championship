use rand::Rng;
use tiny_tourney::{Championship, Match, MatchResolver, Participants, Winner};

struct RandomResolver;

impl MatchResolver<&str> for RandomResolver {
    fn resolve(&self, _first: &&str, _second: &&str) -> Winner {
        if rand::rng().random_bool(0.5) {
            Winner::First
        } else {
            Winner::Second
        }
    }
}

fn main() {
    // FIFA 2026 World Cup projected knockout participants (48-team expanded format).
    let teams = vec![
        // Group winners
        "Argentina",
        "France",
        "Spain",
        "England",
        "Brazil",
        "Germany",
        "Netherlands",
        "Portugal",
        "Belgium",
        "Italy",
        "Uruguay",
        "Croatia",
        // Runners-up
        "Denmark",
        "Mexico",
        "USA",
        "Switzerland",
        "Colombia",
        "Japan",
        "Morocco",
        "Senegal",
        "Iran",
        "Ukraine",
        "Australia",
        "Serbia",
        // Third-place qualifiers
        "Ecuador",
        "Canada",
        "South Korea",
        "Cameroon",
        "Ghana",
        "Poland",
        "Turkey",
        "Saudi Arabia",
    ];

    let mut cup = Championship::new(Participants::new(teams).unwrap(), RandomResolver);
    let mut last_round = String::new();

    println!("╔═══════════════════════════════════════════╗");
    println!("║   FIFA 2026 World Cup Knockout Simulation ║");
    println!("╚═══════════════════════════════════════════╝\n");

    while let Some(m) = cup.advance() {
        let round = m
            .round_name()
            .map_or_else(|| "Round".to_string(), |r| r.to_string());
        if round != last_round {
            if !last_round.is_empty() {
                println!();
            }
            println!("{round}");
            println!("{}", "═".repeat(round.len()));
            last_round = round;
        }

        match m {
            Match::Contest { winner, loser, .. } => {
                println!("  {winner:16} beats {loser}");
            }
            Match::Bye { winner, .. } => {
                println!("  {winner:16} gets a bye");
            }
        }
    }

    println!("\n🏆 FIFA 2026 Champion: {}\n", cup.winner().unwrap());
}
