use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

fn main() {
    let inputs = fs::read_to_string("inputs/006.txt").expect("File not found");

    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();

    let wires = inputs.lines().map(extract_points).collect::<Vec<_>>();

    for wire in wires {
        for (x, y) in wire {
            graph.entry(x).or_default().insert(y);
            graph.entry(y).or_default().insert(x);
        }
    }

    let corners = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id)
        .collect::<Vec<_>>();

    let mut queue: VecDeque<usize> = VecDeque::from(corners.clone());
    let mut visited: HashSet<usize> = HashSet::from_iter(corners);
    let mut center = 0;

    while let Some(id) = queue.pop_front() {
        center = id;
        for &neighbour in &graph[&id] {
            if visited.insert(neighbour) {
                queue.push_back(neighbour);
            }
        }
    }

    println!("Part 1: {}", center);
}

fn extract_points(line: &str) -> Vec<(usize, usize)> {
    let mut points: Vec<(usize, usize)> = Vec::new();
    let parsed_line = line.split("-").collect::<Vec<&str>>();
    let from = parsed_line[0].parse::<usize>().unwrap();
    let to = parsed_line[1]
        .split(',')
        .collect::<Vec<&str>>()
        .iter()
        .map(|&x| x.parse::<usize>().unwrap())
        .collect::<Vec<usize>>();

    for i in to {
        points.push((from, i));
    }

    points
}
