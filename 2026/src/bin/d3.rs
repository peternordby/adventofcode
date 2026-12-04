use aoc2026::{fetch_input, read_input};
use std::cmp::min;

fn part1(input: &str) -> i32 {
    let mut valid_squares = 0;
    let grid: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    for r in 0..grid.len() - 1 {
        for c in 0..grid[r].len() - 1 {
            let max_size = min(grid.len() - r, grid[r].len() - c);
            for size in 1..max_size {
                let upper_left = grid[r][c] == b'#';
                let upper_right = grid[r][c + size] == b'#';
                let lower_left = grid[r + size][c] == b'#';
                let lower_right = grid[r + size][c + size] == b'#';
                if upper_left && upper_right && lower_left && lower_right {
                    valid_squares += 1;
                }
            }
        }
    }
    valid_squares
}

fn part2(input: &str) -> i32 {
    let mut valid_squares = 0;
    let grid: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    for r in 0..grid.len() - 1 {
        for c in 0..grid[r].len() - 1 {
            let max_size = min(grid.len() - r, grid[r].len() - c);
            for size in 1..max_size {
                for rot in 0..size {
                    let upper_left = grid[r][c + rot] == b'#';
                    let upper_right = grid[r + rot][c + size] == b'#';
                    let lower_left = grid[r + size - rot][c] == b'#';
                    let lower_right = grid[r + size][c + size - rot] == b'#';
                    if upper_left && upper_right && lower_left && lower_right {
                        valid_squares += 1;
                    }
                }
            }
        }
    }
    valid_squares
}

fn main() {
    fetch_input(3);
    let input = read_input("d3");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&read_input("d3test")), 1);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&read_input("d3test")), 5);
    }
}
