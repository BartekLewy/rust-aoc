use std::collections::HashMap;
use std::fs;

fn main() {
    let contents =
        fs::read_to_string("./inputs/001.txt").expect("Something went wrong reading the file");
    let mut frequencies = HashMap::<i32, usize>::new();

    for line in contents.lines() {
        frequencies
            .entry(line.parse::<i32>().unwrap())
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }

    let mut ranked_ids = frequencies.into_iter().collect::<Vec<_>>();
    ranked_ids.sort_by(|(_, a), (_, b)| a.cmp(b));
    let product = ranked_ids
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .product::<i32>();

    println!("{}", product);
}
