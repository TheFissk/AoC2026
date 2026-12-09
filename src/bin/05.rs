use std::collections::HashSet;

use aoc2026::{InputKind, run};

const DAY: &str = "05";

fn append(input: i64, num: i64) -> i64 {
    input * 10 + num
}

fn mult(input: i64, num: i64) -> i64 {
    input * num
}

fn div(input: i64, num: i64) -> i64 {
    input / num
}

fn replace(input: i64, from: &str, to: &str) -> i64 {
    input.to_string().replace(from, to).parse().unwrap_or(0)
}

fn octal(input: i64) -> i64 {
    format!("{input:o}").parse().unwrap_or(0)
}

fn to_i64(input: &[u8]) -> i64 {
    std::str::from_utf8(input)
        .unwrap_or("0")
        .parse()
        .unwrap_or(0)
}

fn backspace(input: i64) -> i64 {
    div(input, 10)
}

fn get_ops(input: &str) -> Vec<Box<dyn Fn(i64) -> i64>> {
    input
        .replace(['[', ']'], "")
        .split_whitespace()
        .map(|s| -> Box<dyn Fn(i64) -> i64> {
            match s.as_bytes() {
                [b'o', ..] => Box::new(octal),
                [b'b', ..] => Box::new(backspace),
                [b'*', rest @ ..] => {
                    let n = to_i64(rest);
                    Box::new(move |x| mult(x, n))
                }
                [b'/', rest @ ..] => {
                    let n = to_i64(rest);
                    Box::new(move |x| div(x, n))
                }
                _ => {
                    if s.contains("->") {
                        let z = s.split_once("->").unwrap();
                        let (a, b) = (z.0.to_owned(), z.1.to_owned());
                        Box::new(move |x| replace(x, &a, &b))
                    } else {
                        let a = s.parse().unwrap_or(0i64);
                        Box::new(move |x| append(x, a))
                    }
                }
            }
        })
        .collect()
}

fn part1(input: &str, _: InputKind) -> i64 {
    let ops: Vec<Box<dyn Fn(i64) -> i64>> = get_ops(input);
    let mut nums: HashSet<i64> = HashSet::new();

    for op1 in &ops {
        for op2 in &ops {
            for op3 in &ops {
                let n = op3(op2(op1(0)));
                nums.insert(n);
            }
        }
    }
    nums.iter().fold(0, |acc, num| acc + num)
}

fn part2(input: &str, _: InputKind) -> i64 {
    let ops: Vec<Box<dyn Fn(i64) -> i64>> = get_ops(input);
    let mut nums: HashSet<i64> = HashSet::from([0]);
    let mut todos: Vec<i64> = vec![0];

    while let Some(todo) = todos.pop() {
        for op in &ops {
            let x = op(todo);
            if x > 9999 {
                continue;
            }
            if nums.insert(x) {
                todos.push(x);
            }
        }
    }

    nums.iter().fold(0, |acc, num| acc + num)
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
        assert_eq!(part1(&input, InputKind::Test), 4268);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 35332647);
    }
}
