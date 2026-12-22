use std::fs;

fn main() {
    let lines =
        fs::read_to_string("./inputs/002.txt").expect("Something went wrong reading the file");

    let positions = lines.trim().chars().map(position);
    let initial_state = (0usize, position('r'));
    let (total_distance, _) = positions.fold(
        initial_state,
        |(total_distance, current_position), next_position| {
            (
                total_distance + distance(current_position, next_position),
                next_position,
            )
        },
    );

    println!("{:?}", total_distance);
}

fn position(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Something went wrong reading the file"),
    }
}

fn distance(from: usize, to: usize) -> usize {
    const CYCLE_LENGTH: usize = 6;
    (to + CYCLE_LENGTH - 1 - from) % CYCLE_LENGTH + 1
}
