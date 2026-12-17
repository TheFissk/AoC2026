use std::collections::{HashMap, HashSet, VecDeque};

use aoc2026::{InputKind, run, utils::Vec2};

use crate::Relation::{At, Between, Offset};

const DAY: &str = "07";

enum Relation<'a> {
    At {
        name: &'a str,
        pos: Vec2<i64>,
    },
    Offset {
        name: &'a str,
        to: &'a str,
        offset: Vec2<i64>,
    },
    Between {
        name: &'a str,
        betwix: [&'a str; 2],
    },
}

fn get_name<'a>(p: &'a Relation<'a>) -> &'a str {
    match *p {
        At { name, .. } | Offset { name, .. } | Between { name, .. } => name,
    }
}

fn resolve<'a>(
    name: &'a str,
    defs: &Vec<Relation<'a>>,
    cache: &mut HashMap<&'a str, Vec2<i64>>,
    touched: &mut HashSet<&'a str>,
) -> Option<Vec2<i64>> {
    if let Some(p) = cache.get(name) {
        return Some(*p);
    }

    if !touched.insert(name) {
        //we've already visited this node and couldn't resolve the location
        return None;
    }
    // let d: Vec<&Position<'a>> =
    defs.iter()
        .filter(|d| name == get_name(d))
        .find_map(|d| match *d {
            Relation::At { pos, .. } => Some(pos),
            Relation::Offset { to, offset, .. } => {
                let p = resolve(to, defs, cache, touched)? + offset;
                cache.insert(name, p);
                Some(p)
            }
            Relation::Between {
                betwix: [p1, p2], ..
            } => {
                let p1 = resolve(p1, defs, cache, touched)?;
                let p2 = resolve(p2, defs, cache, touched)?;
                let p = p1 + (p2 - p1) / 2;
                cache.insert(name, p);
                Some(p)
            }
        })
}

fn parse_input<'a>(input: &'a str) -> (Vec<Relation<'a>>, HashSet<&'a str>) {
    let mut relations: Vec<Relation<'a>> = Vec::new();
    let mut names: HashSet<&str> = HashSet::new();

    for line in input.trim().lines() {
        let mut tokens = line.split_ascii_whitespace();
        let name = tokens.next().expect("every line needs a name: {line}");
        let kind = tokens.nth(1).unwrap_or("unknown");
        names.insert(name);
        match kind {
            "at" => {
                let Some((a, b)) = tokens.next().and_then(|t| t.split_once(",")) else {
                    unreachable!("unparsable 'at' line: {line}");
                };
                let x: i64 = a.parse().unwrap();
                let y: i64 = b.parse().unwrap();
                relations.push(At {
                    name,
                    pos: Vec2::new(x, y),
                });
            }
            "between" => {
                let a = tokens.next().unwrap();
                let b = tokens.nth(1).unwrap();

                //get the right index for the relation
                relations.push(Between {
                    name,
                    betwix: [a, b],
                });
                names.insert(a);
                names.insert(b);
            }
            token if token.starts_with(['+', '-']) => {
                let Some((a, b)) = token.split_once(",") else {
                    unreachable!("unparsable 'between' {token}: {line}")
                };
                let tx: i64 = a.parse().unwrap();
                let ty: i64 = b.parse().unwrap();
                let from = tokens.last().unwrap();
                //get the right index for the relation
                relations.push(Offset {
                    name,
                    to: from,
                    offset: Vec2::new(tx, ty),
                });
                names.insert(from);
            }
            token => unreachable!("unknown pattern '{token}' : {line}"),
        }
    }
    (relations, names)
}

fn locate(target: &str, input: &str) -> Vec2<i64> {
    let (relations, names) = parse_input(input);

    let idx_map: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(i, &name)| (name, i))
        .collect();
    let targeted_index = *idx_map.get(target).expect("target not in name list");

    let mut matrix = build_matrix(relations, idx_map);

    let pivot_row = guass_jordan(&mut matrix)[targeted_index];

    let r = &matrix[pivot_row];
    let n = r.len();
    let x = r[n - 2].round() as i64;
    let y = r[n - 1].round() as i64;
    Vec2::new(x, y)
}

fn build_matrix<'a>(
    relations: Vec<Relation<'a>>,
    idx_map: HashMap<&'a str, usize>,
) -> Vec<Vec<f64>> {
    let n = idx_map.len() + 2;
    let x = n - 2;
    let y = n - 1;
    relations
        .iter()
        .map(|relation| match relation {
            Relation::At { name, pos } => {
                let mut ret = vec![0f64; n];
                let ni = *idx_map.get(name).expect("We must find the name");
                ret[ni] += 1f64;
                ret[x] += pos.x() as f64;
                ret[y] += pos.y() as f64;
                ret
            }
            Relation::Offset { name, to, offset } => {
                let mut ret = vec![0f64; n];
                let name = *idx_map.get(name).expect("We must find the name");
                let to = *idx_map.get(to).expect("We must find the name");
                ret[name] += 1f64;
                ret[to] += -1f64;
                ret[x] += offset.x() as f64;
                ret[y] += offset.y() as f64;
                ret
            }
            Relation::Between { name, betwix } => {
                let mut ret = vec![0f64; n];
                let name = *idx_map.get(name).expect("We must find the name");
                let ba = *idx_map.get(betwix[0]).expect("We must find the name");
                let bb = *idx_map.get(betwix[1]).expect("We must find the name");
                ret[name] += 2f64;
                ret[ba] += -1f64;
                ret[bb] += -1f64;
                ret
            }
        })
        .collect()
}

fn guass_jordan(matrix: &mut Vec<Vec<f64>>) -> Vec<usize> {
    let mut pivot_map: Vec<usize> = vec![0; matrix[0].len() - 2];
    const THETA: f64 = 1e-9;
    let mut row = 0;

    for column in 0..matrix[0].len() - 2 {
        if row >= matrix.len() {
            break;
        }
        let (highest_row, value) =
            matrix
                .iter()
                .enumerate()
                .skip(row)
                .fold((row, 0.), |(rc, highest), (idx, cur)| {
                    if cur[column].abs() > highest {
                        (idx, cur[column].abs())
                    } else {
                        (rc, highest)
                    }
                });
        if value < THETA {
            continue;
        }

        matrix.swap(highest_row, row);
        let p = matrix[row][column];
        matrix[row] = matrix[row].iter().map(|v| v / p).collect();

        let pivot = matrix[row].clone();
        for (idx, r) in matrix.iter_mut().enumerate() {
            if idx == row {
                continue;
            }
            let factor = r[column];
            if factor.abs() < THETA {
                continue;
            }
            for (c, p) in r.iter_mut().zip(&pivot) {
                *c -= factor * p;
            }
        }

        pivot_map[column] = row;
        row += 1
    }
    pivot_map
}

fn part1(input: &str, _: InputKind) -> String {
    let (defs, _) = parse_input(input);
    let mut cache: HashMap<&str, Vec2<i64>> = HashMap::new();
    let mut touched: HashSet<&str> = HashSet::new();
    let p = resolve("SHOVEL", &defs, &mut cache, &mut touched).expect("Could not find SHOVEL");
    // these should be the same
    // let location = locate("SHOVEL", input);
    // assert!(location == p);
    format!("{},{}", p.x(), p.y())
}

fn part2(input: &str, _: InputKind) -> String {
    let location = locate("X", input);
    format!("{},{}", location.x(), location.y())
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
        assert_eq!(part1(&input, InputKind::Test), "10185,13797");
    }

    #[test]
    fn part2_example() {
        let input = read_input(DAY, InputKind::Test).unwrap();
        assert_eq!(part2(&input, InputKind::Test), "0,0");
    }

    #[test]
    fn guass_jordan_test() {
        let mut input = vec![vec![1., 1., 3., 5.], vec![1., -1., 1., 1.]];
        let expect = vec![vec![1., 0., 2., 3.], vec![0., 1., 1., 2.]];
        guass_jordan(&mut input);
        assert_eq!(expect, input);
    }
}
