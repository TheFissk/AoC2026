use aoc2026::{InputKind, run};

const DAY: &str = "04";

fn part1(input: &str, _: InputKind) -> i64 {
    input
        .lines()
        .map(|l| {
            let codes = l.as_bytes();
            for size in 1..codes.len() {
                let mut pattern: Vec<u8> = vec![b'?'; size];
                let found = codes
                    .chunks(size)
                    .find(|chunk| {
                        chunk
                            .iter()
                            .enumerate()
                            .find(|&(idx, &c)| {
                                if c == b'?' || idx >= pattern.len() {
                                    //this is the equivalent of a free character
                                } else if pattern[idx] == b'?' {
                                    pattern[idx] = c;
                                } else if pattern[idx] != c {
                                    return true;
                                }
                                false
                            })
                            .is_some()
                    })
                    .is_none();
                if found {
                    eprintln!("{} for {}", String::from_utf8_lossy(&pattern), l);
                    return size as i64;
                }
            }
            codes.len() as i64
        })
        .reduce(|acc, a| acc + a)
        .unwrap()
}

fn part2(input: &str, _: InputKind) -> i64 {
    let codes: Vec<u8> = input
        .as_bytes()
        .iter()
        .filter(|f| !f.is_ascii_whitespace())
        .copied()
        .collect();

    for size in 1..codes.len() {
        let mut pattern: Vec<u8> = vec![b'?'; size];
        let found = codes
            .chunks(size)
            .find(|chunk| {
                chunk
                    .iter()
                    .enumerate()
                    .find(|&(idx, &c)| {
                        if c == b'?' || idx >= pattern.len() {
                            //this is the equivalent of a free character
                        } else if pattern[idx] == b'?' {
                            pattern[idx] = c;
                        } else if pattern[idx] != c {
                            return true;
                        }
                        false
                    })
                    .is_some()
            })
            .is_none();
        if found {
            eprintln!(
                "{} for {}",
                String::from_utf8_lossy(&pattern),
                String::from_utf8_lossy(&codes)
            );
            return size as i64;
        }
    }
    0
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
        assert_eq!(part1(&input, InputKind::Test), 16);
    }

    #[test]
    fn test_indiviual_strings() {
        assert_eq!(part1("rgbrgbrgbr", InputKind::Test), 3);
        assert_eq!(part1("?rv", InputKind::Test), 2);
    }

    #[test]
    fn part2_example() {
        let input = "rro??
          ?g
          ?g???
          ??r?????
          ??g?
          ??
          yy?v?o
          ???v
          b?g??
          ?y??v?or
          ????r?o
          ??
          ?????
          ?r??v?r";
        assert_eq!(part2(&input, InputKind::Test), 16);
    }
}
