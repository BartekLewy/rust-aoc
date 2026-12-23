use std::fs;

fn main() {
    let lines =
        fs::read_to_string("inputs/003.txt").expect("Something went wrong reading the file");

    let grid: Vec<Vec<char>> = lines.lines().map(|line| line.chars().collect()).collect();

    let width = grid[0].len();
    let height = grid.len();
    let mut total_squares = 0usize;

    for x in 0..height {
        for y in 0..width {
            if grid[x][y] == '#' {
                for next_y in (y + 1)..width {
                    if grid[x][next_y] == '#' {
                        let distance = next_y - y;
                        let next_x = x + distance;

                        if next_x >= height {
                            break;
                        }
                        if (grid[next_x][y] == '#') && (grid[next_x][next_y] == '#') {
                            total_squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Total squares: {}", total_squares);
}
