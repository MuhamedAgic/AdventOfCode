use aoc::*;

const DAY: u8 = {{DAY}};

fn part_one(input: &str) -> u64 {
    todo!()
}

fn part_two(input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = read_input(DAY);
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
