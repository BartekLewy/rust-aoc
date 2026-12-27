use std::fs;

fn main() {
    let barcode = fs::read_to_string("inputs/004.txt")
        .expect("File could not be read.")
        .lines()
        .collect::<String>();

    println!("{}", calculate_cost(&barcode));
}

fn calculate_cost(line: &str) -> usize {
    for cost in 1..=line.len() {
        let mut pattern = vec![None; cost];
        let is_valid = line
            .bytes()
            .enumerate()
            .filter(|(_, color)| *color != b'?')
            .all(|(index, color)| *pattern[index % cost].get_or_insert(color) == color);

        if is_valid {
            return cost;
        }
    }

    line.len()
}
