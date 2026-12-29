use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use aoc2026::{
    InputKind, run,
    utils::{
        Grid, Vec2,
        pathfinding::{self},
    },
};

const DAY: &str = "10";

const ORTHOGONAL: [Vec2<isize>; 4] = [
    Vec2::new(0, -1),
    Vec2::new(1, 0),
    Vec2::new(0, 1),
    Vec2::new(-1, 0),
];

fn wall_char(grid: &Grid<bool>, pos: Vec2<usize>) -> char {
    // index bits: 1 = north, 2 = east, 4 = south, 8 = west (same order as ORTHOGONAL)
    const WALLS: [char; 16] = [
        '■', '╵', '╶', '└', '╷', '│', '┌', '├', '╴', '┘', '─', '┴', '┐', '┤', '┬', '┼',
    ];
    let mut joined = 0;
    for (bit, &offset) in ORTHOGONAL.iter().enumerate() {
        let is_wall = pos
            .checked_add_signed(offset)
            .and_then(|p| grid.get(&p))
            .is_some_and(|&open| !open);
        if is_wall {
            joined |= 1 << bit;
        }
    }
    WALLS[joined]
}

fn print_grid(grid: &Grid<bool>, robot_pos: &Vec<Vec2<usize>>, shelter_pos: &Vec<Vec2<usize>>) {
    let picture = grid.map_cells(|cell| {
        if robot_pos.contains(&cell.pos) {
            '●'
        } else if shelter_pos.contains(&cell.pos) {
            '◎'
        } else if *cell.value {
            ' '
        } else {
            wall_char(&grid, cell.pos)
        }
    });
    eprintln!("{picture}");
}

fn cost_fn(grid: &Grid<bool>, _: &Vec2<usize>, to: &Vec2<usize>) -> Option<u64> {
    grid.get(&to).is_some_and(|&v| v).then_some(1u64)
}

fn part1(input: &str, _: InputKind) -> u64 {
    let mut answer: u64 = 1;
    for region in input.split("\n\n") {
        let mut robot_pos: Vec<Vec2<usize>> = Vec::new();
        let mut shelter_pos: Vec<Vec2<usize>> = Vec::new();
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

        let mut acc = 0u64;
        for robot in &robot_pos {
            let Some((idx, distance)) =
                shelter_pos.iter().enumerate().find_map(|(idx, shelter)| {
                    pathfinding::astar(
                        &grid,
                        robot,
                        shelter,
                        false,
                        cost_fn,
                        pathfinding::manhattan_heuristic,
                    )
                    .and_then(|d| Some((idx, d)))
                })
            else {
                print_grid(&grid, &robot_pos, &shelter_pos);
                panic!("failed to find path for robot at position {:?}", robot)
            };
            shelter_pos.remove(idx);
            acc += distance;
        }
        answer *= acc
    }
    answer
}

fn build_distance_grid(
    grid: &Grid<bool>,
    targets: &[Vec2<usize>],
) -> HashMap<(Vec2<usize>, Vec2<usize>), u64> {
    let mut cache: HashMap<_, _> = targets.iter().map(|&f| ((f, f), 0)).collect();
    let mut todo: VecDeque<_> = targets.iter().map(|&f| (f, f, 0)).collect();
    while let Some((position, target, cost)) = todo.pop_front() {
        for d in ORTHOGONAL {
            let Some(np) = position.checked_add_signed(d) else {
                continue;
            };
            if !grid.get(&np).unwrap_or(&false) {
                continue;
            }
            let new_cost = cost + 1;
            if cache.get(&(np, target)).is_none_or(|c| *c > new_cost) {
                cache.insert((np, target), new_cost);
                todo.push_back((np, target, new_cost));
            }
        }
    }
    cache
}
fn calculate_heuristic(
    cache: &HashMap<(Vec2<usize>, Vec2<usize>), u64>,
    start: &[Vec2<usize>],
    target: &[Vec2<usize>],
) -> u64 {
    start
        .into_iter()
        .zip(target)
        .map(|(&s, &t)| *cache.get(&(s, t)).unwrap_or(&0))
        .max()
        .unwrap_or(0)
}

fn all_on_target(start: &[Vec2<usize>], target: &[Vec2<usize>]) -> bool {
    start.iter().zip(target).find(|(s, t)| s != t).is_none()
}

fn many_astar(grid: &Grid<bool>, starts: &Vec<Vec2<usize>>, targets: &[Vec2<usize>]) -> u64 {
    let cache = build_distance_grid(grid, targets);
    let intial_estimate = calculate_heuristic(&cache, starts, targets);
    let mut todos = BinaryHeap::from([Reverse((intial_estimate, 0u64, starts.clone()))]);
    let mut best = HashMap::from([(starts.clone(), 0u64)]);

    while let Some(Reverse((_, cost, positions))) = todos.pop() {
        if all_on_target(&positions, targets) {
            return cost;
        };

        //we've found a better way here
        if best.get(&positions).is_some_and(|&b| b < cost) {
            continue;
        }

        for n in ORTHOGONAL {
            let new_positions: Vec<_> = positions
                .iter()
                .map(|p| {
                    let np = p.checked_add_signed(n).unwrap_or(*p);
                    if *grid.get(&np).unwrap_or(&false) {
                        np
                    } else {
                        *p
                    }
                })
                .collect();
            let new_cost = cost + 1;
            if best.get(&new_positions).is_some_and(|&b| b <= new_cost) {
                continue;
            } else {
                best.insert(new_positions.clone(), new_cost);
            }
            let new_est = new_cost + calculate_heuristic(&cache, &new_positions, targets);
            todos.push(Reverse((new_est, new_cost, new_positions)));
        }
    }
    0
}

fn part2(input: &str, _: InputKind) -> u64 {
    let mut answer: u64 = 1;
    for region in input.split("\n\n") {
        let mut robot_pos: Vec<Vec2<usize>> = Vec::new();
        let mut shelter_pos: Vec<Vec2<usize>> = Vec::new();
        let mut robot_shelter_pair: Vec<(Vec2<usize>, Vec2<usize>)> = Vec::new();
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

        //find each robots shelter
        for robot in &robot_pos {
            let Some((idx, shelter)) = shelter_pos.iter().enumerate().find_map(|(idx, shelter)| {
                pathfinding::astar(
                    &grid,
                    robot,
                    shelter,
                    false,
                    cost_fn,
                    pathfinding::manhattan_heuristic,
                )
                .and_then(|_| Some((idx, shelter)))
            }) else {
                print_grid(&grid, &robot_pos, &shelter_pos);
                panic!("failed to find path for robot at position {:?}", robot)
            };
            robot_shelter_pair.push((*robot, *shelter));
            shelter_pos.remove(idx);
        }
        let (r, s): (Vec<_>, Vec<_>) = robot_shelter_pair.into_iter().unzip();
        answer *= many_astar(&grid, &r, &s);
    }
    answer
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
        assert_eq!(part2(&input, InputKind::Test), 21 * 16 * 34);
    }
}
