use std::fs;

fn main() {
    let lines =
        fs::read_to_string("./inputs/002.txt").expect("Something went wrong reading the file");

    let positions = lines.trim().chars().map(position);
    let mut frequencies = [0usize; 6];

    for position in positions {
        frequencies[position] += 1;
    }

    let order = [0, 5, 4, 3, 2, 1];
    let initial_state = (0usize, position('r'));
    let (total_distance, _) = order
        .into_iter()
        .filter(|&index| frequencies[index] > 0)
        .fold(
            initial_state,
            |(total_distance, current_position), next_position| {
                (
                    total_distance
                        + distance(current_position, next_position)
                        + (frequencies[next_position] - 1) * 6,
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
        _ => panic!("Unknown color: {color}"),
    }
}

fn distance(from: usize, to: usize) -> usize {
    const CYCLE_LENGTH: usize = 6;
    (to + CYCLE_LENGTH - 1 - from) % CYCLE_LENGTH + 1
}
