use aoc2026::{InputKind, run, utils::Grid};

const DAY: &str = "03";

fn part1(input: &str, _: InputKind) -> i64 {
    let mut count = 0;
    let grid = Grid::parse(input.trim().lines(), |f| f == '#');
    let largest_dim = grid.width.max(grid.height);
    for grid_cell in grid.cells() {
        let x = grid_cell.pos.x();
        let y = grid_cell.pos.y();
        if !grid_cell.value || x >= grid.width - 1 || y >= grid.height - 1 {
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
    let grid = Grid::parse(input.trim().lines(), |f| f == '#');
    let mut candidates: Vec<(i64, i64)> = grid
        .cells()
        .filter_map(|grid_cell| {
            grid_cell
                .value
                .then_some((grid_cell.pos.x() as i64, grid_cell.pos.y() as i64))
        })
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
