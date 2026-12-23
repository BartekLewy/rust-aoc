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
                    ((y + 1)..width)
                        .filter(|&next_y| grid[x][next_y] == '#')
                        .map(|next_y| (next_y, x + next_y - y))
                        .take_while(|&(_, next_x)| next_x < height)
                        .filter(|&(_, next_x)| grid[next_x][y] == '#')
                        .filter(|&(next_y, next_x)| grid[next_x][next_y] == '#')
                        .count()
                })
                .sum::<usize>()
        })
        .sum::<usize>();

    println!("Total squares: {}", total_squares);
}
