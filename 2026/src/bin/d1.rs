use aoc2026::{fetch_input, read_input};
use std::cmp::Reverse;
use std::collections::HashMap;

fn part1(input: &str) -> i64 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        *counts
            .entry(str::parse::<i64>(line.trim()).unwrap())
            .or_insert(0) += 1
    }
    let mut v = counts.into_iter().collect::<Vec<_>>();
    v.sort_by_key(|k| Reverse(k.1));

    v.iter().take(3).map(|(id, _)| id).product()
}

fn part2(input: &str) -> i64 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        *counts
            .entry(str::parse::<i64>(line.trim()).unwrap())
            .or_insert(0) += 1
    }
    let mut v = counts.into_iter().collect::<Vec<_>>();
    v.sort_by_key(|k| k.1);

    v.iter().take(3).map(|(id, _)| id).product()
}

fn main() {
    fetch_input(1);
    let input = read_input("d1");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&read_input("d1test")), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&read_input("d1test")), 193050);
    }
}
