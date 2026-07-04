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

    // Lexicographically smaller name wins.
    let mut world_cup = Championship::new(teams, |a, b| a < b);

    while let Some(m) = world_cup.advance() {
        println!(
            "{:8} | {:12} beat {:12}",
            m.round_name.unwrap_or("Round"),
            m.winner,
            m.loser,
        );
    }

    println!("\nChampion: {}", world_cup.winner().unwrap());
}
