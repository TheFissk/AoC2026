use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::utils::{Grid, Vec2};

#[rustfmt::skip]#[rustfmt::skip]
pub const ALL_AROUND: [Vec2<isize>; 8] = [
    Vec2::new(-1, -1), Vec2::new(0, -1), Vec2::new(1, -1),
    Vec2::new(-1,  0),                   Vec2::new(1,  0),
    Vec2::new(-1,  1), Vec2::new(0,  1), Vec2::new(1,  1),
];
const ORTHOGONAL: [Vec2<isize>; 4] = [
    Vec2::new(0, -1),
    Vec2::new(1, 0),
    Vec2::new(0, 1),
    Vec2::new(-1, 0),
];

pub fn astar<T>(
    grid: &Grid<T>,
    start: &Vec2<usize>,
    target: &Vec2<usize>,
    allow_diagnonal: bool,
    mut cost_fn: impl FnMut(&Grid<T>, &Vec2<usize>, &Vec2<usize>) -> Option<u64>,
    mut heuristic_fn: impl FnMut(&Grid<T>, &Vec2<usize>, &Vec2<usize>) -> u64,
) -> Option<u64> {
    if start == target {
        return Some(0);
    }
    let initial_estimate = heuristic_fn(grid, start, target);
    let mut todos = BinaryHeap::from([Reverse((initial_estimate, 0, *start))]);
    let mut best = HashMap::from([(*start, 0u64)]);

    while let Some(Reverse((_, cost, pos))) = todos.pop() {
        //check if we are at the target
        if pos == *target {
            return Some(cost);
        }
        // check if we'eve found a better way here
        if best.get(&pos).is_some_and(|&b| b < cost) {
            continue;
        }
        // add the neighbours to the list
        let neighbour: &[Vec2<isize>] = if allow_diagnonal {
            &ALL_AROUND
        } else {
            &ORTHOGONAL
        };
        for n in neighbour {
            let Some(new_pos) = pos.checked_add_signed(*n) else {
                continue;
            };
            // make sure we are still on the grid
            if grid.get(&new_pos).is_none() {
                continue;
            }
            let Some(move_cost) = cost_fn(grid, &pos, &new_pos) else {
                continue;
            };
            let new_cost = move_cost + cost;

            if best.get(&new_pos).is_some_and(|&b| b <= new_cost) {
                continue;
            } else {
                best.insert(new_pos, new_cost);
            };
            let new_est = heuristic_fn(grid, &new_pos, target) + new_cost;
            todos.push(Reverse((new_est, new_cost, new_pos)));
        }
    }

    None
}

// Common heuristic_fns

// Causes astar to fall back to a Dijkstra search
pub fn no_heuristic<T>(_: &Grid<T>, _: &Vec2<usize>, _: &Vec2<usize>) -> u64 {
    0
}
pub fn manhattan_heuristic<T>(_: &Grid<T>, from: &Vec2<usize>, to: &Vec2<usize>) -> u64 {
    (from.x().abs_diff(to.x()) + from.y().abs_diff(to.y())) as u64
}
pub fn direct_heuristic<T>(_: &Grid<T>, from: &Vec2<usize>, to: &Vec2<usize>) -> u64 {
    let xs = from.x().abs_diff(to.x()).pow(2) as u64;
    let ys = from.y().abs_diff(to.y()).pow(2) as u64;
    (xs + ys).isqrt()
}
