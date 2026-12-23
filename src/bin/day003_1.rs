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
                    (0..(y + 1).min(height - x - 1))
                        .map(|dx| {
                            (1..(width - y).min(height - x - dx))
                                .filter(|&dy| grid[x + dx][y + dy] == '#') // B
                                .filter(|&dy| grid[x + dy][y - dx] == '#') // C
                                .filter(|&dy| grid[x + dx + dy][y + dy - dx] == '#') // D
                                .count()
                        })
                        .sum::<usize>()
                })
                .sum::<usize>()
        })
        .sum::<usize>();

    println!("Total squares: {}", total_squares);
}

// A (x, y)
// B (x + dx, y + dy)
// C (x + dy, y - dx)
// D (x + dx + dy, y + dy - dx)
