use std::collections::HashMap;

use aoc2026::{InputKind, run};

const DAY: &str = "01";

fn part1(input: &str, _: InputKind) -> i64 {
    let nums: Vec<i64> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }
    let mut v: Vec<(i64, i64)> = counts.into_iter().collect();
    v.sort_by_key(|&(_, c)| std::cmp::Reverse(c));
    v[0].0 * v[1].0 * v[2].0
}

fn part2(input: &str, _: InputKind) -> i64 {
    let nums: Vec<i64> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for n in nums {
        *counts.entry(n).or_insert(0) += 1;
    }
    let mut v: Vec<(i64, i64)> = counts.into_iter().collect();
    v.sort_by_key(|&(_, c)| c);
    v[0].0 * v[1].0 * v[2].0
}

fn main() {
    run(DAY, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::{InputKind, read_input};

    #[test]
    fn part1_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part1(&input, InputKind::Test), 186276);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 193050);
    }
}
