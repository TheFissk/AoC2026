use std::collections::{HashMap, HashSet, VecDeque};

use aoc2026::{InputKind, run, utils::Vec2};

const DAY: &str = "06";

//disallowed are the two edges that are known to not be connected to the next corner, returns the corner + the two edges that it touches (next steps disallowed tehe)
fn find_next_corner(
    connections: &HashMap<i64, HashSet<i64>>,
    prev_corner: &i64,
    disallowed: &[i64; 2],
) -> Option<(i64, [i64; 2])> {
    // find the next two edges
    let edges: Vec<(i64, &HashSet<i64>)> = connections
        .get(prev_corner)
        .into_iter()
        .flatten()
        .filter(|p| !disallowed.contains(p))
        .map(|p| (*p, connections.get(p).unwrap()))
        .collect();

    // if edges != 2 then we are at an edge
    if edges.len() != 2 {
        return None;
    };

    // find the shared connection between them (that isn't the previous)
    let corner = edges[0]
        .1
        .iter()
        .find(|&p| p != prev_corner && edges[1].1.contains(p))
        .unwrap();
    Some((*corner, [edges[0].0, edges[1].0]))
}

fn part1(input: &str, _: InputKind) -> i64 {
    let mut connections: HashMap<i64, HashSet<i64>> = HashMap::new();
    for line in input.trim().lines() {
        let (id, conns) = line.split_once("-").unwrap();
        let id: i64 = id.parse().unwrap();
        for conn in conns.split(",").map(|c| c.parse().unwrap()) {
            connections.entry(id).or_default().insert(conn);
            connections.entry(conn).or_default().insert(id);
        }
    }
    assert_eq!(
        connections.len().isqrt().pow(2),
        connections.len(),
        "This algroithm assumes we are working with a square"
    );

    //pick a corner, any corner will do
    let mut corner = connections
        .iter()
        .find_map(|(&k, s)| (s.len() == 2).then_some(k))
        .unwrap();

    let mut disallowed = [0, 0];
    let steps = connections.len().isqrt() / 2;
    for _ in 0..steps {
        if let Some((c, d)) = find_next_corner(&connections, &corner, &disallowed) {
            corner = c;
            disallowed = d;
        } else {
            panic!("NO CORNER")
        }
    }
    corner
}

struct TodoPoint {
    pub position: Vec2<i64>,
    pub disallowed: [i64; 2],
    pub id: i64,
}

fn part2(input: &str, kind: InputKind) -> String {
    let mut connections: HashMap<i64, HashSet<i64>> = HashMap::new();
    for line in input.trim().lines() {
        let (id, conns) = line.split_once("-").unwrap();
        let id: i64 = id.parse().unwrap();
        for conn in conns.split(",").map(|c| c.parse().unwrap()) {
            connections.entry(id).or_default().insert(conn);
            connections.entry(conn).or_default().insert(id);
        }
    }

    let reference_points: [Vec2<i64>; 3] = if kind == InputKind::Test {
        [Vec2::new(11, 20), Vec2::new(10, 22), Vec2::new(12, 20)]
    } else {
        [Vec2::new(47, 30), Vec2::new(29, 59), Vec2::new(56, 35)]
    };

    //pick a corner, any corner will do
    let corner = connections
        .iter()
        .find_map(|(&k, s)| (s.len() == 2).then_some(k))
        .unwrap();

    let mut todos: VecDeque<TodoPoint> = VecDeque::from([TodoPoint {
        position: Vec2::new(0i64, 0i64),
        disallowed: [0, 0],
        id: corner,
    }]);

    let mut found_count = 0;
    let mut gsp: [Vec2<i64>; 3] = [Vec2::new(0, 0), Vec2::new(0, 0), Vec2::new(0, 0)];
    let mut p2026 = Vec2::new(0i64, 0i64);

    let mut update_pos = |id: usize, pos: Vec2<i64>| match id {
        1..=3 => {
            gsp[id - 1] = pos;
            found_count += 1;
            found_count
        }
        7 if kind == InputKind::Test => {
            p2026 = pos;
            found_count += 1;
            found_count
        }
        2026 if kind == InputKind::Input => {
            p2026 = pos;
            found_count += 1;
            found_count
        }
        _ => found_count,
    };
    update_pos(corner as usize, Vec2::new(0, 0));

    //add the edges
    let edges = connections.get(&corner).unwrap();

    for (ei, &edge) in edges.iter().enumerate() {
        let mut prev = corner;
        let mut cur = edge;

        for i in 1i64.. {
            //add myself to the todolist
            let pos = if ei == 0 {
                Vec2::new(0, i)
            } else {
                Vec2::new(i, 0)
            };
            update_pos(cur as usize, pos);

            //check if I'm a corner then break
            if connections.get(&cur).is_some_and(|s| s.len() == 2) {
                break;
            }

            todos.push_back(TodoPoint {
                position: pos,
                disallowed: [0, prev],
                id: cur,
            });

            //get the next edge/corner
            let c: Vec<i64> = connections
                .get(&cur)
                .unwrap()
                .iter()
                .filter(|&p| connections.get(p).is_some_and(|s| s.len() <= 3) && *p != prev)
                .copied()
                .collect();
            if c.len() != 1 {
                break;
            }
            prev = cur;
            cur = c[0];
        }
    }

    while let Some(todo) = todos.pop_front() {
        if let Some((id, disallowed)) = find_next_corner(&connections, &todo.id, &todo.disallowed) {
            let pos = Vec2::new(todo.position.x() + 1, todo.position.y() + 1);
            if update_pos(id as usize, pos) == 4 {
                break;
            }

            todos.push_back(TodoPoint {
                position: pos,
                disallowed,
                id,
            });
        } else {
            continue;
        }
    }

    //find the right transform
    for i in 0..8 {
        let do_mirror_and_swap = |input: Vec2<i64>| {
            let sx = if i & 0b010 != 0 { 1 } else { -1 };
            let sy = if i & 0b001 != 0 { 1 } else { -1 };
            if i & 0b100 != 0 {
                Vec2::new(input.y() * sx, input.x() * sy)
            } else {
                Vec2::new(input.x() * sx, input.y() * sy)
            }
        };

        let translate = reference_points[0] - do_mirror_and_swap(gsp[0]);

        let pt1 = do_mirror_and_swap(gsp[1]) + translate;
        if pt1 != reference_points[1] {
            eprintln!("1: {pt1:?} != {:?}", reference_points[1]);
            continue;
        }

        let pt2 = do_mirror_and_swap(gsp[2]) + translate;
        if pt2 != reference_points[2] {
            eprintln!("2: {pt2:?} != {:?}", reference_points[2]);
            continue;
        }

        let answer = do_mirror_and_swap(p2026) + translate;
        return format!("{},{}", answer.x(), answer.y());
    }
    "0,0".to_string()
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
        assert_eq!(part1(&input, InputKind::Test), 6);
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), "12,22");
    }
}

// 4--9--2
// |  |  |
// 1--6--5
// |  |  |
// 3--8--7
