use std::collections::{HashSet, VecDeque};

use crate::utils::{Grid, Vec2};

pub fn simple_dijkstra(
    grid: &Grid<bool>,
    start: &Vec2<usize>,
    targets: &[Vec2<usize>],
) -> Vec<Option<u64>> {
    let mut todos: VecDeque<(Vec2<usize>, u64)> = VecDeque::from([(*start, 0)]);
    let mut checked: HashSet<Vec2<usize>> = HashSet::from([*start]);
    let mut to_find = targets.len();
    let mut distances: Vec<Option<u64>> = vec![None; targets.len()];

    while let Some((pos, distance)) = todos.pop_front() {
        let x = pos.x();
        let y = pos.y();
        let next = [
            (Vec2::new(x + 1, y), grid.get(x + 1, y)),
            (Vec2::new(x - 1, y), grid.get(x - 1, y)),
            (Vec2::new(x, y + 1), grid.get(x, y + 1)),
            (Vec2::new(x, y - 1), grid.get(x, y - 1)),
        ]
        .into_iter()
        .filter_map(|(p, v)| v.and_then(|v| if *v { Some(p) } else { None }));
        for n in next {
            if checked.insert(n) {
                if let Some(idx) = targets.iter().position(|&t| t == n) {
                    distances[idx] = Some(distance + 1);
                    to_find -= 1;
                    if to_find == 0 {
                        break;
                    }
                }
                todos.push_back((n, distance + 1));
            }
        }
    }

    distances
}
