use std::ops::{Add, Neg, Sub};

use aoc2026::{InputKind, run};

const DAY: &str = "11";

fn parse_instruction(acc: i64, line: &str) -> Result<i64, String> {
    let tokens: Vec<_> = line.split_whitespace().collect();
    let ["acc", "=", lhs, op, rhs, rest @ ..] = tokens.as_slice() else {
        return Err(format!("malformed line {line}"));
    };

    let parse = |s: &str| s.parse::<i64>().map_err(|e| e.to_string());

    let execute = match rest {
        [] => true,
        ["if", "acc", "<", n] => acc < parse(n)?,
        ["if", "acc", ">", n] => acc > parse(n)?,
        _ => return Err(format!("Invalid Condition {line}")),
    };

    if !execute {
        return Ok(acc);
    }

    match (*lhs, *op, *rhs) {
        ("acc", "+", n) => Ok(acc + parse(n)?),
        (n, "-", "acc") => Ok(parse(n)? - acc),
        _ => Err(format!("Invalid Operation {line}")),
    }
}

fn part1(input: &str, _: InputKind) -> i64 {
    input
        .trim()
        .lines()
        .try_fold(2026, parse_instruction)
        .unwrap()
}

#[derive(Debug)]
struct Operation {
    addor: (bool, i64),
    test: Option<(bool, i64)>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct Range {
    lo: i64,
    hi: i64,
}

impl Add<i64> for Range {
    type Output = Self;
    fn add(self, rhs: i64) -> Self {
        Range {
            lo: self.lo + rhs,
            hi: self.hi + rhs,
        }
    }
}

impl Sub<i64> for Range {
    type Output = Self;
    fn sub(self, rhs: i64) -> Self::Output {
        Range {
            lo: self.lo - rhs,
            hi: self.hi - rhs,
        }
    }
}

impl Neg for Range {
    type Output = Self;
    fn neg(self) -> Self {
        Range {
            lo: -self.hi,
            hi: -self.lo,
        }
    }
}

//assume we are sorted smallest lo -> highest
fn combine_ranges(mut v: Vec<Range>, r: &Range) -> Vec<Range> {
    match v.last_mut() {
        Some(l) if (l.hi + 1) >= r.lo => l.hi = l.hi.max(r.hi),
        _ => v.push(*r),
    }
    v
}

fn parse_line(line: &str) -> Option<Operation> {
    let mut out = Operation {
        addor: (false, 0),
        test: None,
    };
    let tokens: Vec<_> = line.split_whitespace().collect();
    let ["acc", "=", lhs, op, rhs, rest @ ..] = tokens.as_slice() else {
        return None;
    };
    match (*lhs, *op, *rhs) {
        ("acc", "+", n) => out.addor = (false, n.parse().ok()?),
        (n, "-", "acc") => out.addor = (true, n.parse().ok()?),
        _ => return None,
    };

    match rest {
        [] => (),
        ["if", "acc", "<", n] => out.test = Some((true, n.parse().ok()?)),
        ["if", "acc", ">", n] => out.test = Some((false, n.parse().ok()?)),
        _ => return None,
    };
    Some(out)
}

fn apply_test(range: &Range, lo: i64, hi: i64) -> Option<Range> {
    if range.lo <= hi && range.hi >= lo {
        Some(Range {
            lo: range.lo.max(lo),
            hi: range.hi.min(hi),
        })
    } else {
        None
    }
}

fn apply_line(result: &Range, op: &Operation) -> Vec<Range> {
    let input = match op.addor {
        // acc + n
        (false, n) => *result - n,
        // n - acc
        (true, n) => -*result + n,
    };

    // We always apply the change to get the input number (if there is one)
    // If the input number passes the test we add it, if it doesn't we don't
    // we also check the output number. if it fails the test (would not be operated on) then we add it as well
    let mut out: Vec<Range> = Vec::new();

    match op.test {
        None => Vec::from([input]),
        // acc < n
        Some((true, n)) => {
            if let Some(i) = apply_test(&input, i64::MIN, n - 1) {
                out.push(i);
            }
            if let Some(i) = apply_test(&result, n, i64::MAX) {
                out.push(i);
            }
            out
        }
        // acc < n
        Some((false, n)) => {
            if let Some(i) = apply_test(&input, n + 1, i64::MAX) {
                out.push(i);
            }
            if let Some(i) = apply_test(&result, i64::MIN, n) {
                out.push(i);
            }
            out
        }
    }
}

fn part2(input: &str, _: InputKind) -> i64 {
    let mut answers: Vec<Range> = Vec::from([Range { lo: 2026, hi: 2026 }]);
    for op in input.trim().lines().rev().map(parse_line).flatten() {
        answers = answers
            .iter()
            .map(|i| apply_line(i, &op))
            .flatten()
            .collect();
        answers.sort();
        answers = answers.iter().fold(Vec::new(), combine_ranges);
    }
    answers.iter().map(|answer| answer.hi - answer.lo + 1).sum()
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
        assert_eq!(part1(&input, InputKind::Test), 3545);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 40);
    }
}
