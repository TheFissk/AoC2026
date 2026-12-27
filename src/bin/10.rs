use aoc2026::{
    InputKind, run,
    utils::{Grid, Vec2, pathfinding::simple_dijkstra},
};

const DAY: &str = "10";

fn part1(input: &str, _: InputKind) -> u64 {
    let mut answer: u64 = 1;
    for region in input.split("\n\n") {
        let mut robot_pos: Vec<Vec2<usize>> = Vec::new();
        let mut shelter_pos: Vec<Vec2<usize>> = Vec::new();
        let mut robot_distances: Vec<Option<u64>> = Vec::new();
        let grid = Grid::parse_cells(region.lines(), |cell, v| match v {
            '#' => false,
            '.' => true,
            '@' => {
                robot_pos.push(cell);
                true
            }
            'S' => {
                shelter_pos.push(cell);
                true
            }
            _ => panic!("unknown char {v}"),
        });
        for robot in robot_pos {
            let distances = simple_dijkstra(&grid, &robot, &shelter_pos);
            robot_distances.extend(distances);
        }
        answer *= robot_distances.into_iter().flatten().sum::<u64>();
    }
    answer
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
        assert_eq!(part1(&input, InputKind::Test), 48384);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 0);
    }
}
