use std::collections::HashMap;
use std::fs;

fn main() {

    println!("Read file with numbers");

    let contents = fs::read_to_string("./inputs/001.txt");
    let mut frequencies = HashMap::<i32, i32>::new();

    for x in contents.unwrap().lines() {
        frequencies.entry(x.parse::<i32>().unwrap())
            .and_modify(|e| *e += 1)
            .or_insert(1);
    }

    let mut vector = frequencies.into_iter().collect::<Vec<(i32, i32)>>();
    vector.sort_by(|(_, a), (_, b)| b.cmp(a));
    let result = vector
        .iter()
        .take(3)
        .map(|(key, _)| *key)
        .product::<i32>();

    println!("{}", result);
}