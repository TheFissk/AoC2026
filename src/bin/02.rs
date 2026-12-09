use aoc2026::{InputKind, run};

const DAY: &str = "02";

fn to_index(c: u8) -> i64 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn part1(input: &str, _: InputKind) -> i64 {
    let mut steps = 0;
    let mut position = 0;
    let instructions = input.trim().as_bytes();
    for &i in instructions {
        let instruction = to_index(i);
        let m = if instruction == position {
            6
        } else if instruction > position {
            instruction - position
        } else {
            6 - (position - instruction)
        };
        // eprintln!("{position} -> {instruction} ({}) - {m}", i as char);
        position = instruction;
        steps += m;
    }

    steps
}

fn part2(input: &str, _: InputKind) -> i64 {
    //I'm going to assume at least one of each instruction
    input.trim().as_bytes().len() as i64 * 6 - 5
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
        assert_eq!(part1(&input, InputKind::Test), 23);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 103);
    }
}
