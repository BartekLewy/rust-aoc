use std::fs;

fn main() {
    let total_instructions = fs::read_to_string("inputs/004.txt")
        .expect("File could not be read.")
        .lines()
        .map(calculate_cost)
        .sum::<usize>();

    println!("{}", total_instructions);
}

fn calculate_cost(line: &str) -> usize {
    for cost in 1..=line.len() {
        let mut pattern = vec![None; cost];
        let is_valid = line
            .chars()
            .enumerate()
            .filter(|(_, color)| *color != '?')
            .all(|(index, color)| {
                let position = index % cost;

                if pattern[position].is_none() {
                    pattern[position] = Some(color);
                }

                pattern[position] == Some(color)
            });

        if is_valid {
            return cost;
        }
    }
    0usize
}
