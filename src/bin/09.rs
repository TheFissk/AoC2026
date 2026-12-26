use std::{
    collections::{BTreeSet, HashMap},
    matches,
};

use aoc2026::{
    InputKind, run,
    utils::{Grid, Vec2, grid::GridCell},
};

use crate::EdgeStateChange::{ConnectedTrace, SetEdge};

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
            Trace::Damaged => "·",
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
    if v.len() == 0 {
        return Trace::Obstruction;
    }
    if v.len() > 2 || v.len() == 1 {
        return Trace::Damaged;
    }
    //so that we don't have to do the transpositions

    if v.len() == 2 {
        v.sort();
        return match (v[0], v[1]) {
            (North, South) => Trace::Vertical,
            (East, West) => Trace::Hortizontal,
            (North, East) => Trace::BottomLeft,
            (North, West) => Trace::BottomRight,
            (South, East) => Trace::TopLeft,
            (South, West) => Trace::TopRight,
            _ => unreachable!("This is actually exhaustive"),
        };
    }
    Trace::Damaged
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
    mainboard_to_time(&grid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EdgeState {
    Unknown,
    On,
    Off,
}

struct EdgeGrid {
    pub height: usize,
    pub width: usize,
    pub unknown: usize,
    pub edges: Vec<EdgeState>,
    pub changes: Vec<EdgeStateChange>,
    pub traces: HashMap<usize, usize>,
}

enum EdgeStateChange {
    SetEdge {
        idx: usize,
        guess: bool,
    },
    // first element is always the eliminated one
    ConnectedTrace {
        trace1: [usize; 2],
        trace2: [usize; 2],
    },
}

impl EdgeGrid {
    pub fn new(height: usize, width: usize) -> Self {
        EdgeGrid {
            height,
            width,
            unknown: 2 * width * height + width + height,
            edges: vec![EdgeState::Unknown; 2 * width * height + width + height],
            changes: Vec::new(),
            traces: HashMap::new(),
        }
    }
    // Lets say we do all of the North/South edges, then all of the East/West edges
    pub fn edge_from_pos_idx(&self, pos: &Vec2<usize>, dir: Direction) -> Option<usize> {
        if pos.x() >= self.width || pos.y() >= self.height {
            return None;
        }
        let horizontal_offset = self.width * (self.height + 1);
        let y_stride = self.width + 1;
        match dir {
            Direction::North => Some(pos.y() * self.width + pos.x()),
            Direction::South => Some((pos.y() + 1) * self.width + pos.x()),
            Direction::West => Some(horizontal_offset + pos.y() * y_stride + pos.x()),
            Direction::East => Some(horizontal_offset + pos.y() * y_stride + pos.x() + 1),
        }
    }
    pub fn cells_from_edge(&self, idx: usize) -> [Option<Vec2<usize>>; 2] {
        let side_offset = self.width * (self.height + 1);
        if idx < side_offset {
            // North edge of (x, y), South edge of (x, y - 1)
            let (x, y) = (idx % self.width, idx / self.width);
            [
                y.checked_sub(1).map(|y| Vec2::new(x, y)),
                (y < self.height).then(|| Vec2::new(x, y)),
            ]
        } else {
            // West edge of (x, y), East edge of (x - 1, y)
            let idx = idx - side_offset;
            let stride = self.width + 1;
            let (x, y) = (idx % stride, idx / stride);
            [
                x.checked_sub(1).map(|x| Vec2::new(x, y)),
                (x < self.width).then(|| Vec2::new(x, y)),
            ]
        }
    }

    pub fn edge_from_pos(&self, pos: &Vec2<usize>, dir: Direction) -> Option<EdgeState> {
        let idx = self.edge_from_pos_idx(pos, dir)?;
        Some(self.edges[idx])
    }

    pub fn get_all_edges(&self, pos: &Vec2<usize>) -> Option<[(Direction, EdgeState); 4]> {
        Some([
            (Direction::North, self.edge_from_pos(pos, Direction::North)?),
            (Direction::South, self.edge_from_pos(pos, Direction::South)?),
            (Direction::West, self.edge_from_pos(pos, Direction::West)?),
            (Direction::East, self.edge_from_pos(pos, Direction::East)?),
        ])
    }

    pub fn set_edge(&mut self, pos: &Vec2<usize>, dir: Direction, state: EdgeState, guess: bool) {
        let idx = self.edge_from_pos_idx(pos, dir).expect("cell out of range");
        if self.edges[idx] == EdgeState::Unknown {
            self.unknown -= 1;
            self.edges[idx] = state;
            self.changes.push(EdgeStateChange::SetEdge { idx, guess });
        } else {
            assert_eq!(self.edges[idx], state)
        }
    }

    pub fn set_edge_idx(
        &mut self,
        idx: usize,
        state: EdgeState,
        guess: bool,
    ) -> [Option<Vec2<usize>>; 2] {
        if self.edges[idx] == EdgeState::Unknown {
            self.unknown -= 1;
            self.edges[idx] = state;
            self.changes.push(EdgeStateChange::SetEdge { idx, guess });
            self.cells_from_edge(idx)
        } else {
            assert_eq!(self.edges[idx], state);
            [None, None]
        }
    }

    //returns true if the combination is valid (and a change was made)
    pub fn connect_trace(&mut self, pos: &Vec2<usize>, dirs: [Direction; 2]) -> bool {
        let e1 = self
            .edge_from_pos_idx(pos, dirs[0])
            .expect("cell not in grid");
        let e2 = self
            .edge_from_pos_idx(pos, dirs[1])
            .expect("cell not in grid");

        //get the trace
        let t1 = *self.traces.entry(e1).or_insert(e1);
        if t1 == e2 && self.unknown > 0 {
            return false;
        }

        self.traces.remove(&e1);
        let t2 = self.traces.remove(&e2).unwrap_or(e2);
        self.traces.insert(t1, t2);
        self.traces.insert(t2, t1);
        self.changes.push(EdgeStateChange::ConnectedTrace {
            trace1: [e1, t1],
            trace2: [e2, t2],
        });
        true
    }

    //returns None if the tile is in an illegal state, otherwise a list of new tiles to check
    pub fn check_tile(&mut self, pos: &Vec2<usize>) -> Option<Vec<Vec2<usize>>> {
        let mut new_todos: Vec<Vec2<usize>> = Vec::new();

        let edges: Vec<_> = self
            .get_all_edges(&pos)
            .expect("cell not in grid")
            .into_iter()
            .filter(|(_, e)| matches!(e, EdgeState::On | EdgeState::Unknown))
            .collect();
        //having only 1 edge is illegal
        if edges.len() < 2 {
            return None;
        }
        // if there are two set both to On
        if edges.len() == 2 {
            for &(dir, state) in &edges {
                if state == EdgeState::Unknown {
                    self.set_edge(&pos, dir, EdgeState::On, false);
                    //add it to the todos since it changed
                    if let Some(nt) = go_direction(&pos, dir) {
                        new_todos.push(nt);
                    }
                }
            }
            if !self.connect_trace(&pos, [edges[0].0, edges[1].0]) {
                return None;
            };
        } else if edges.len() > 2 {
            let enu: Vec<_> = edges
                .iter()
                .filter_map(|(d, s)| {
                    if *s != EdgeState::Unknown {
                        Some(d)
                    } else {
                        None
                    }
                })
                .collect();
            if enu.len() == 2 {
                //set all of the unknowns to Off
                for &(dir, state) in &edges {
                    if state != EdgeState::Unknown {
                        continue;
                    }
                    self.set_edge(pos, dir, EdgeState::Off, false);
                    if let Some(nt) = go_direction(&pos, dir) {
                        new_todos.push(nt);
                    }
                }
                //combine the edges
                if !self.connect_trace(&pos, [*enu[0], *enu[1]]) {
                    return None;
                }
            }
        }
        Some(new_todos)
    }

    fn to_trace(&self, pos: &Vec2<usize>) -> Trace {
        let dirs: Vec<_> = self
            .get_all_edges(pos)
            .expect("cell outside grid")
            .into_iter()
            .filter(|(_, s)| *s != EdgeState::Off)
            .map(|(d, _)| d)
            .collect();
        directions_to_trace(dirs)
    }

    pub fn to_grid(&self) -> Grid<Trace> {
        Grid::from_rows(
            (0..self.height).map(|y| (0..self.width).map(move |x| self.to_trace(&Vec2::new(x, y)))),
        )
    }

    //undoes until the last guess, and returns the edge_idx that was guessed (Note we always guess on first) or None if we undid the entire history
    pub fn undo_history(&mut self) -> Option<usize> {
        while let Some(change) = self.changes.pop() {
            match change {
                ConnectedTrace { trace1, trace2 } => {
                    self.traces.remove(&trace1[1]);
                    self.traces.remove(&trace2[1]);
                    if trace1[0] != trace1[1] {
                        //don't create a single edge trace
                        self.traces.insert(trace1[1], trace1[0]);
                        self.traces.insert(trace1[0], trace1[1]);
                    }
                    if trace2[0] != trace2[1] {
                        //don't create a single edge trace
                        self.traces.insert(trace2[1], trace2[0]);
                        self.traces.insert(trace2[0], trace2[1]);
                    }
                }
                SetEdge { idx, guess } => {
                    self.edges[idx] = EdgeState::Unknown;
                    self.unknown += 1;
                    if guess {
                        return Some(idx);
                    }
                }
            }
        }
        None
    }
}

fn go_direction(pos: &Vec2<usize>, dir: Direction) -> Option<Vec2<usize>> {
    let (x, y) = match dir {
        Direction::North => (pos.x(), pos.y().checked_add_signed(-1)?),
        Direction::South => (pos.x(), pos.y().checked_add_signed(1)?),
        Direction::West => (pos.x().checked_add_signed(-1)?, pos.y()),
        Direction::East => (pos.x().checked_add_signed(1)?, pos.y()),
    };
    Some(Vec2::new(x, y))
}

fn part2(input: &str, _: InputKind) -> u64 {
    let height = input.chars().filter(|f| f.is_whitespace()).count();
    let width = (input.len() - height) / height;
    let mut edge_grid = EdgeGrid::new(height, width);
    //maps one "loose" end to its other end, in edge indexes
    let mut todos: BTreeSet<Vec2<usize>> = BTreeSet::new();
    //set all of the trivially known edges and build the easy traces
    for (y, row) in input.lines().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let pos = Vec2::new(x, y);
            if y == 0 {
                edge_grid.set_edge(&pos, Direction::North, EdgeState::Off, false);
            } else if y + 1 == edge_grid.height {
                edge_grid.set_edge(&pos, Direction::South, EdgeState::Off, false);
            }
            if x == 0 {
                edge_grid.set_edge(&pos, Direction::West, EdgeState::Off, false);
            } else if x + 1 == edge_grid.width {
                edge_grid.set_edge(&pos, Direction::East, EdgeState::Off, false);
            }
            match c {
                '.' => {
                    todos.insert(pos);
                }
                '#' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::Off, false);
                }
                '|' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::Off, false);
                    edge_grid.connect_trace(&pos, [Direction::North, Direction::South]);
                }
                '-' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::On, false);
                    edge_grid.connect_trace(&pos, [Direction::East, Direction::West]);
                }
                'F' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::Off, false);
                    edge_grid.connect_trace(&pos, [Direction::East, Direction::South]);
                }
                '7' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::On, false);
                    edge_grid.connect_trace(&pos, [Direction::West, Direction::South]);
                }
                'L' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::Off, false);
                    edge_grid.connect_trace(&pos, [Direction::East, Direction::North]);
                }
                'J' => {
                    edge_grid.set_edge(&pos, Direction::North, EdgeState::On, false);
                    edge_grid.set_edge(&pos, Direction::South, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::East, EdgeState::Off, false);
                    edge_grid.set_edge(&pos, Direction::West, EdgeState::On, false);
                    edge_grid.connect_trace(&pos, [Direction::West, Direction::North]);
                }
                c => unreachable!("Unknown Character {c}"),
            }
        }
    }
    //go through all of the knowable unknowns
    while let Some(pos) = todos.pop_first() {
        //no guesses so far so we can ignore the changes
        let new_todos = edge_grid
            .check_tile(&pos)
            .expect("We shouldn't fail at this point");
        todos.extend(new_todos);
    }

    //START GUESSING
    let mut idx = 0;
    while idx < edge_grid.edges.len() {
        if edge_grid.edges[idx] != EdgeState::Unknown {
            idx += 1;
            continue;
        }
        //Set to On (as a guess)
        let new_todos = edge_grid.set_edge_idx(idx, EdgeState::On, true);

        //get the effected tiles
        todos.extend(new_todos.into_iter().flatten());

        while let Some(pos) = todos.pop_first() {
            if let Some(new_todos) = edge_grid.check_tile(&pos) {
                todos.extend(new_todos);
            } else {
                idx = edge_grid.undo_history().expect("No legal state?");
                todos.clear();
                todos.extend(
                    edge_grid
                        .set_edge_idx(idx, EdgeState::Off, false)
                        .into_iter()
                        .flatten(),
                );
            };
        }
        idx += 1
    }

    let grid = edge_grid.to_grid();
    eprint!("{}", grid.to_string());
    assert_eq!(edge_grid.unknown, 0);
    assert_eq!(edge_grid.traces.len(), 2);
    mainboard_to_time(&grid)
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
        let input = "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n";
        let cost = part2(&input, InputKind::Test);
        assert_eq!(cost, 662985)
    }

    #[test]
    fn test_cost() {
        let input = "F-7\n|#|\nL-J\n";
        let grid = input_to_grid(input);
        let cost = mainboard_to_time(&grid);
        assert_eq!(cost, 50104)
    }
}
