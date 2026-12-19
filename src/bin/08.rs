use aoc2026::{InputKind, run};

const DAY: &str = "08";

#[derive(Debug)]
struct Input<'a> {
    seed: &'a str,
    start: usize,
    len: usize,
}

fn parse_input<'a>(input: &'a str) -> Input<'a> {
    let mut iter = input.lines();

    let seed = iter
        .next()
        .and_then(|l| l.rsplit(' ').next())
        .expect("no seed line");

    let start = iter
        .next()
        .and_then(|l| l.rsplit(' ').next())
        .and_then(|w| w.parse().ok())
        .expect("no start line");

    let len = iter
        .next()
        .and_then(|l| l.rsplit(' ').next())
        .and_then(|w| w.parse().ok())
        .expect("no len line");

    Input { seed, start, len }
}

fn brute_force(params: &Input) -> String {
    let mut answer = params.seed.as_bytes().to_vec();
    let mut step = 1;
    while answer.len() < params.start + params.len {
        let ol = answer.len();
        answer.extend_from_within(step - 1..step * 2 - 1);
        answer[ol..].reverse();
        step += 1
    }
    str::from_utf8(&answer[params.start - 1..params.start + params.len - 1])
        .expect("it should have all been ascii")
        .to_string()
}

fn fancy(params: &Input) -> String {
    let seed_len = params.seed.len();
    (params.start - 1..params.start - 1 + params.len)
        .map(|i| {
            let mut p = i;
            while p >= seed_len {
                let (step, offset) = previous_position(p, seed_len);
                p = (step * 2) - offset;
            }
            params.seed.as_bytes()[p] as char
        })
        .collect()
}

//takes in the current position and returns the position that this item came from
fn previous_position(cur: usize, off: usize) -> (usize, usize) {
    let d = cur - off;
    let step = ((8 * d + 1).isqrt() - 1) / 2;
    //where this step started
    let step_start = step * (step + 1) / 2;
    let offset = d - step_start;
    (step, offset)
}

fn part1(input: &str, _: InputKind) -> String {
    let params = parse_input(input);

    // fancy(&params)
    brute_force(&params)
}

fn part2(input: &str, _: InputKind) -> String {
    let mut params = parse_input(input);
    params.start += 100000000000000;

    fancy(&params)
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
        assert_eq!(part1(&input, InputKind::Test), "dceacbed");
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), "edebcaac");
    }

    #[test]
    fn fancy_tests() {
        let mut example = Input {
            seed: "01234",
            start: 6,
            len: 1,
        };
        assert_eq!("0", fancy(&example));

        example.start = 7;
        example.len = 2;
        assert_eq!("21", fancy(&example));

        example.start = 9;
        example.len = 3;
        assert_eq!("432", fancy(&example));

        example.start = 60;
        example.len = 8;
        assert_eq!("32402143", fancy(&example));
    }
}
