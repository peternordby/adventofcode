use aoc2026::{fetch_input, read_input};

fn part1(input: &str) -> i32 {
    let mut total = 0;
    for line in input.lines() {
        'outer: for i in 1..=line.len() {
            let mut pat = vec![b'x'; i];
            for (j, &c) in line.as_bytes().iter().enumerate() {
                if c == b'?' {
                    continue;
                }
                if pat[j % i] == b'x' {
                    pat[j % i] = c;
                } else if pat[j % i] != c {
                    continue 'outer;
                }
            }
            total += i as i32;
            break;
        }
    }
    total
}

fn part2(input: &str) -> i32 {
    let mut total = 0;
    let barcode = input.replace("\n", "");
    'outer: for i in 1..=barcode.len() {
        let mut pat = vec![b'x'; i];
        for (j, &c) in barcode.as_bytes().iter().enumerate() {
            if c == b'?' {
                continue;
            }
            if pat[j % i] == b'x' {
                pat[j % i] = c;
            } else if pat[j % i] != c {
                continue 'outer;
            }
        }
        total += i as i32;
        break;
    }
    total
}

fn main() {
    fetch_input(4);
    let input = read_input("d4");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&read_input("d4test")), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&read_input("d4test")), 29);
    }
}
