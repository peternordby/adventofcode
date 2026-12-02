use aoc2026::{fetch_input, read_input};

fn part1(input: &str) -> i64 {
    let order = "roygbv"; // order of colors
    let mut movement = 0;
    let mut position = 0;
    for c in input.trim().chars() {
        let next_position = order.find(c).expect("unknown color") as i64;
        let mut next_movement = next_position - position;
        if next_movement <= 0 {
            next_movement += 6
        }
        movement += next_movement;
        position = next_position;
    }
    movement
}

fn part2(input: &str) -> i64 {
    let order = "rvbgyo"; // order of colors for maximum distance
    let mut chars: Vec<char> = input.trim().chars().collect();
    chars.sort_by_key(|c| order.find(*c));
    let ordered = chars.iter().collect::<String>();
    part1(&ordered)
}

fn main() {
    fetch_input(2);
    let input = read_input("d2");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&read_input("d2test")), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&read_input("d2test")), 25);
    }
}
