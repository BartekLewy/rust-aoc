use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let inputs = fs::read_to_string("inputs/006.txt")?;

    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in inputs.lines() {
        for (x, y) in extract_points(line)? {
            graph.entry(x).or_default().insert(y);
            graph.entry(y).or_default().insert(x);
        }
    }

    let corners = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id)
        .collect::<Vec<_>>();

    let mut queue: VecDeque<usize> = VecDeque::from(corners);
    let mut visited: HashSet<usize> = queue.iter().copied().collect();
    let mut center = None;

    while let Some(id) = queue.pop_front() {
        center = Some(id);
        for &neighbour in &graph[&id] {
            if visited.insert(neighbour) {
                queue.push_back(neighbour);
            }
        }
    }

    println!("Part 1: {}", center.ok_or("None")?);

    Ok(())
}

fn extract_points(line: &str) -> Result<Vec<(usize, usize)>, Box<dyn Error>> {
    let (x, y) = line.split_once("-").ok_or("Missing '-' separator")?;
    let from = x.parse::<usize>()?;

    y.split(',')
        .map(|value| {
            let to = value.parse::<usize>()?;
            Ok((from, to))
        })
        .collect()
}
