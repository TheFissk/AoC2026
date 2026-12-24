use std::{collections::BTreeSet, eprint, matches};

use aoc2026::{
    InputKind, run,
    utils::{Grid, Vec2, grid::GridCell},
};

const DAY: &str = "09";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Hortizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn get_transform(&self) -> Vec2<isize> {
        match self {
            Direction::West => Vec2::new(-1, 0),
            Direction::East => Vec2::new(1, 0),
            Direction::North => Vec2::new(0, -1),
            Direction::South => Vec2::new(0, 1),
        }
    }
}

const DIRECTIONS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::West,
    Direction::South,
];

impl Trace {
    fn cost(self) -> u64 {
        match self {
            Trace::Obstruction => 0,
            Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Hortizontal => 3,
            Trace::TopLeft => 5,
            Trace::TopRight => 7,
            Trace::BottomLeft => 11,
            Trace::BottomRight => 13,
        }
    }
}
impl std::fmt::Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Trace::Obstruction => "▒",
            Trace::Damaged => ".",
            Trace::Vertical => "│",
            Trace::Hortizontal => "─",
            Trace::TopLeft => "┌",
            Trace::TopRight => "┐",
            Trace::BottomLeft => "└",
            Trace::BottomRight => "┘",
        })
    }
}

fn grid_point_to_cost(grid_cell: GridCell<Trace>) -> u64 {
    grid_cell.value.cost() * ((grid_cell.pos.y() as u64 + 1) + grid_cell.pos.x() as u64 * 1000)
}

fn mainboard_to_time(grid: &Grid<Trace>) -> u64 {
    grid.cells().map(grid_point_to_cost).sum()
}

fn input_to_grid(input: &str) -> Grid<Trace> {
    Grid::parse(input.lines(), |f| match f {
        '#' => Trace::Obstruction,
        '.' => Trace::Damaged,
        '|' => Trace::Vertical,
        '-' => Trace::Hortizontal,
        'F' => Trace::TopLeft,
        '7' => Trace::TopRight,
        'L' => Trace::BottomLeft,
        'J' => Trace::BottomRight,
        c => unreachable!("Unknown Character {c}"),
    })
}

fn get_neighbours<'a>(
    grid: &'a Grid<Trace>,
    pos: &Vec2<usize>,
) -> Vec<(Direction, GridCell<'a, Trace>)> {
    let mut res = Vec::<(Direction, GridCell<'a, Trace>)>::new();
    for nd in DIRECTIONS {
        let neighbour_dir = nd.get_transform();
        let Some(nx) = pos.x().checked_add_signed(neighbour_dir.x()) else {
            continue;
        };
        let Some(ny) = pos.y().checked_add_signed(neighbour_dir.y()) else {
            continue;
        };
        let Some(value) = grid.get(nx, ny) else {
            continue;
        };
        res.push((
            nd,
            GridCell {
                pos: Vec2::new(nx, ny),
                value: value,
            },
        ));
    }
    res
}

fn directions_to_trace(mut v: Vec<Direction>) -> Trace {
    use Direction::*;
    //so that we don't have to do the transpositions
    v.sort();
    if v.len() <= 1 {
        return Trace::Obstruction;
    }
    if v.len() > 2 {
        return Trace::Damaged;
    }
    match (v[0], v[1]) {
        (North, South) => Trace::Vertical,
        (East, West) => Trace::Hortizontal,
        (North, East) => Trace::BottomLeft,
        (North, West) => Trace::BottomRight,
        (South, East) => Trace::TopLeft,
        (South, West) => Trace::TopRight,
        _ => unreachable!("This is actually exhaustive"),
    }
}

fn simple_deduce(grid: &mut Grid<Trace>) {
    let mut todos: BTreeSet<_> = grid
        .cells()
        .filter(|gc| *gc.value == Trace::Damaged)
        .map(|gc| gc.pos)
        .collect();

    while let Some(cell) = todos.pop_first() {
        if grid[(cell.x(), cell.y())] != Trace::Damaged {
            continue;
        }
        let neighbours: Vec<(Direction, GridCell<Trace>)> = get_neighbours(&grid, &cell)
            .into_iter()
            .filter(|(dir, grid_cell)| match grid_cell.value {
                Trace::Obstruction => false,
                Trace::Damaged => true,
                Trace::Vertical => matches!(dir, Direction::North | Direction::South),
                Trace::Hortizontal => matches!(dir, Direction::East | Direction::West),
                Trace::TopLeft => matches!(dir, Direction::North | Direction::West),
                Trace::TopRight => matches!(dir, Direction::North | Direction::East),
                Trace::BottomLeft => matches!(dir, Direction::South | Direction::West),
                Trace::BottomRight => matches!(dir, Direction::South | Direction::East),
            })
            .collect();
        let mut trace = Trace::Damaged;
        if neighbours.len() == 2 {
            let dirs: Vec<_> = neighbours.iter().map(|(d, _)| *d).collect();
            trace = directions_to_trace(dirs);
        } else {
            //remove the damaged and check again
            let nn: Vec<_> = neighbours
                .iter()
                .filter(|(_, grid_cell)| *grid_cell.value != Trace::Damaged)
                .collect();
            if nn.len() == 2 {
                let dirs: Vec<_> = nn.iter().map(|(d, _)| *d).collect();
                trace = directions_to_trace(dirs);
            }
        }
        if trace != Trace::Damaged {
            // if either of the dirs was a damaged trace then we  add it to the todo list
            for (_, gc) in neighbours {
                if *gc.value == Trace::Damaged {
                    todos.insert(gc.pos);
                }
            }
            grid[(cell.x(), cell.y())] = trace;
        }
    }
}

fn part1(input: &str, _: InputKind) -> u64 {
    let mut grid = input_to_grid(input);

    simple_deduce(&mut grid);
    eprint!("{}", grid.to_string());
    mainboard_to_time(&grid)
}

const OB: u8 = 0;
const VR: u8 = 1 << 0;
const HZ: u8 = 1 << 1;
const TL: u8 = 1 << 2;
const TR: u8 = 1 << 3;
const BL: u8 = 1 << 4;
const BR: u8 = 1 << 5;
const ALL: u8 = 0b111111;

fn p2_grid_to_p1(grid: Grid<u8>) -> Grid<Trace> {
    use Trace::*;
    grid.map(|g| match *g {
        OB => Obstruction,
        VR => Vertical,
        HZ => Hortizontal,
        TL => TopLeft,
        TR => TopRight,
        BL => BottomLeft,
        BR => BottomRight,
        _ => Damaged,
    })
}

fn input_to_grid_p2(input: &str) -> Grid<u8> {
    Grid::parse(input.lines(), |f| match f {
        '#' => OB,
        '.' => ALL,
        '|' => VR,
        '-' => HZ,
        'F' => TL,
        '7' => TR,
        'L' => BL,
        'J' => BR,
        c => unreachable!("Unknown Character {c}"),
    })
}

fn part2(input: &str, _: InputKind) -> u64 {
    let mut grid = input_to_grid_p2(input);

    let mut todos: BTreeSet<_> = grid
        .cells()
        .filter(|gc| gc.value.count_ones() > 1)
        .map(|gc| gc.pos)
        .collect();

    let out_grid = p2_grid_to_p1(grid);
    eprint!("{}", out_grid.to_string());
    mainboard_to_time(&out_grid)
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
        assert_eq!(part1(&input, InputKind::Test), 1853455);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), 2663193);
    }

    #[test]
    fn part2_other_example() {
        let input = "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ";
        let grid = input_to_grid(input);
        let cost = mainboard_to_time(&grid);
        assert_eq!(cost, 50104)
    }

    #[test]
    fn test_cost() {
        let input = "F-7\n|#|\nL-J";
        let grid = input_to_grid(input);
        let cost = mainboard_to_time(&grid);
        assert_eq!(cost, 50104)
    }
}
