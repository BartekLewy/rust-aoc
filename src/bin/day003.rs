use std::fs;

fn main() {
    let lines =
        fs::read_to_string("inputs/003.txt").expect("Something went wrong reading the file");

    let grid: Vec<Vec<char>> = lines.lines().map(|line| line.chars().collect()).collect();

    let width = grid[0].len();
    let height = grid.len();

    let total_squares = (0..height)
        .map(|x| {
            (0..width)
                .filter(|&y| grid[x][y] == '#')
                .map(|y| {
                    (1..(width - y).min(height - x))
                        .filter(|&distance| grid[x][y + distance] == '#')
                        .filter(|&distance| grid[x + distance][y] == '#')
                        .filter(|&distance| grid[x + distance][y + distance] == '#')
                        .count()
                })
                .sum::<usize>()
        })
        .sum::<usize>();

    println!("Total squares: {}", total_squares);
}
