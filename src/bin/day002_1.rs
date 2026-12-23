use std::fs;

fn main() {
    let lines =
        fs::read_to_string("./inputs/002.txt").expect("Something went wrong reading the file");

    let positions = lines.trim().chars().map(position);
    let mut frequencies = [0usize; 6];

    for position in positions {
        frequencies[position] += 1;
    }

    let mut current_position = position('r');
    let mut total_distance = 0usize;

    while let Some((next_position, _)) = frequencies
        .iter()
        .enumerate()
        .filter(|&(_, &value)| value > 0)
        .max_by_key(|&(index, _)| distance(current_position, index))
    {
        total_distance += distance(current_position, next_position);
        current_position = next_position;
        frequencies[next_position] -= 1;
    }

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
        _ => panic!("Unknown color: {color}"),
    }
}

fn distance(from: usize, to: usize) -> usize {
    const CYCLE_LENGTH: usize = 6;
    (to + CYCLE_LENGTH - 1 - from) % CYCLE_LENGTH + 1
}
