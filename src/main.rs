use championship::Championship;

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

    // Resolver: the participant with the lexicographically smaller name wins.
    // Return 0 if `first` wins, 1 if `second` wins.
    fn resolver(first: &&str, second: &&str) -> u8 {
        if first < second { 0 } else { 1 }
    }

    let mut world_cup = Championship::new(teams, resolver).unwrap();

    while !world_cup.is_finished() {
        let round_name = world_cup.round_name().unwrap_or("Round");
        let outcome = world_cup.advance_one_match().unwrap();
        println!(
            "{:8} | {:12} vs {:12} => winner: {} (bit {})",
            round_name, outcome.first, outcome.second, outcome.winner, outcome.winner_bit
        );
    }

    println!("\nChampion: {}", world_cup.winner().unwrap());
}
