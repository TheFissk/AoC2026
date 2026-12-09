use aoc2026::{InputKind, run, utils::Grid};

const DAY: &str = "03";

fn part1(input: &str, _: InputKind) -> i64 {
    let mut count = 0;
    let grid = Grid::parse(input.trim().lines(), |f| f == b'#');
    let largest_dim = grid.width.max(grid.height);
    for ((x, y), v) in grid.iter_coords() {
        if !v || x >= grid.width - 1 || y >= grid.height - 1 {
            continue;
        }
        let largest = x.max(y);
        for offset in 1..largest_dim - largest {
            if x + offset >= grid.width || y + offset >= grid.height {
                continue;
            }
            if grid[(x, y + offset)] && grid[(x + offset, y)] && grid[(x + offset, y + offset)] {
                count += 1
            }
        }
    }
    count
}

fn part2(input: &str, _: InputKind) -> i64 {
    let mut count = 0;
    eprint!("{input}");
    let grid = Grid::parse(input.trim().lines(), |f| f == b'#');
    let mut candidates: Vec<(i64, i64)> = grid
        .iter_coords()
        .filter_map(|(c, &v)| v.then_some((c.0 as i64, c.1 as i64)))
        .rev()
        .collect();
    while let Some((fx, fy)) = candidates.pop() {
        for &(sx, sy) in &candidates {
            let (dx, dy) = (fx - sx, sy - fy);
            //only look in the bottom right coordinate
            if dx < 0 || dy < 1 {
                continue;
            }
            if *grid.get(fx + dy, fy + dx).unwrap_or(&false)
                && *grid.get(sx + dy, sy + dx).unwrap_or(&false)
            {
                count += 1;
            }
        }
    }
    count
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
        assert_eq!(part1(&input, InputKind::Test), 1);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 5);
    }
}
