use aoc::*;
use std::{cmp::Reverse, collections::HashMap};

const DAY: u8 = 1;

fn part_x(input: &str, reverse: bool) -> u64 {
    let mut map: HashMap<&str, u64> = HashMap::new();
    for line in input.lines() {
        *map.entry(line).or_insert(0) += 1;
    }

    let mut entries: Vec<(&&str, &u64)> = map.iter().collect();
    if reverse {
        entries.sort_by_key(|&(_, count)| Reverse(count));
    } else {
        entries.sort_by_key(|&(_, count)| count);
    }

    let answer: u64 = entries[0..3]
    .iter()
    .map(|&(number, _)| number.parse::<u64>().unwrap())
    .fold(1, |acc, number| acc * number);

    answer
}

fn part_one(input: &str) -> u64 {
    part_x(input, true)
}

fn part_two(input: &str) -> u64 {
    part_x(input, false)
}

fn main() {
    let input = read_input(DAY);
    // let input = read_example(DAY);
    run("Part one", || part_one(&input));
    run("Part two", || part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text into example_input/dayXX.txt and
    // replace the 0s with the answers given there.
    // If part two has its own example, use read_example_n(DAY, 2).

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(&read_example(DAY)), 0);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(&read_example(DAY)), 0);
    }
}
