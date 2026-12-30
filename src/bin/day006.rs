use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fs;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    let inputs = fs::read_to_string("inputs/006.txt")?;

    let graph = inputs.parse::<Graph>()?;

    println!("Part 1: {}", graph.find_center().ok_or("None")?);

    Ok(())
}

#[derive(Default)]
struct Graph {
    nodes: HashMap<usize, HashSet<usize>>,
}

impl Graph {
    fn connect(&mut self, from: usize, to: usize) {
        self.nodes.entry(from).or_default().insert(to);
        self.nodes.entry(to).or_default().insert(from);
    }

    fn corners(&self) -> impl Iterator<Item = usize> {
        self.nodes
            .iter()
            .filter(|(_, neighbours)| neighbours.len() == 2)
            .map(|(&id, _)| id)
    }

    fn find_center(&self) -> Option<usize> {
        let mut queue: VecDeque<usize> = self.corners().collect();
        let mut visited: HashSet<usize> = queue.iter().copied().collect();
        let mut center = None;

        while let Some(id) = queue.pop_front() {
            center = Some(id);
            for &neighbour in &self.nodes[&id] {
                if visited.insert(neighbour) {
                    queue.push_back(neighbour);
                }
            }
        }

        center
    }
}

impl FromStr for Graph {
    type Err = Box<dyn Error>;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut graph = Self::default();

        for line in input.lines() {
            let (x, y) = line.split_once("-").ok_or("Missing '-' separator")?;
            let from = x.parse()?;

            for value in y.split(',') {
                graph.connect(from, value.parse()?);
            }
        }

        Ok(graph)
    }
}
