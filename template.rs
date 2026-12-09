use aoc2026::{InputKind, run};

const DAY: &str = "{{DAY}}";

fn part1(input: &str, _: InputKind) -> i64 {
    _ = input;
    0
}

fn part2(input: &str, _: InputKind) -> i64 {
    _ = input;
    0
}

fn main() {
    run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_input;

    #[test]
    fn part1_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part1(&input, InputKind::Test), 0);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 0);
    }
}
