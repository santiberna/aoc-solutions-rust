use std::{
    collections::{HashMap, HashSet, VecDeque},
    dbg,
};

use crate::{
    check_result2,
    utility::{self, directions::IVec2, matrix::MatrixVec, parsing::parse_all_numbers},
};

#[derive(Debug, Clone)]
struct Light {
    num: usize,
    conns: Vec<usize>,
}

fn manhattan(a: &IVec2, b: IVec2) -> i64 {
    return (a.x - b.x).abs() + (a.y - b.y).abs();
}

fn parse_light(str: &str) -> Light {
    let clone = str.to_string().replace("-", " ");
    let nums: Vec<usize> = parse_all_numbers(&clone);
    Light {
        num: nums[0],
        conns: nums[1..nums.len()].to_vec(),
    }
}

fn build_dist_table(matrix: &MatrixVec<bool>, start: usize) -> Vec<usize> {
    let mut dist_table: Vec<usize> = Vec::new();
    dist_table.resize(matrix.rows(), usize::MAX);
    dist_table[start] = 0;

    let mut open: VecDeque<usize> = VecDeque::new();
    open.reserve(dist_table.len());
    open.push_front(start);

    while let Some(n) = open.pop_front() {
        let next = dist_table[n] + 1;
        let row = matrix.get_row(n).unwrap();

        for (i, b) in row.iter().enumerate() {
            if *b && dist_table[i] == usize::MAX {
                dist_table[i] = next;
                open.push_back(i);
            }
        }
    }
    dist_table
}

fn all_conns(matrix: &MatrixVec<bool>, i: usize) -> Vec<usize> {
    matrix
        .get_row(i)
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(i, v)| **v)
        .map(|(i, v)| i)
        .collect()
}

fn find_elem(mat: &MatrixVec<usize>, i: usize) -> Option<(usize, usize)> {
    for y in 0..mat.rows() {
        for x in 0..mat.cols() {
            if *mat.get(x, y).unwrap() == i {
                return Some((x, y));
            }
        }
    }
    return None;
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 6).unwrap();
    let TEST = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    let lights: Vec<Light> = input.lines().map(parse_light).collect();
    let mut light_num = 0;
    for l in &lights {
        light_num = light_num.max(l.num);
        light_num = light_num.max(*l.conns.iter().max().unwrap());
    }

    let mut adjancency_matrix: MatrixVec<bool> = MatrixVec::new(light_num, light_num);

    for l in &lights {
        for n in &l.conns {
            *adjancency_matrix.get_mut(l.num - 1, *n - 1).unwrap() = true;
            *adjancency_matrix.get_mut(*n - 1, l.num - 1).unwrap() = true;
        }
    }

    let mut corners: Vec<usize> = Vec::new();
    for row in 0..adjancency_matrix.rows() {
        let sum: usize = adjancency_matrix.row_iter(row).fold(0, |mut acc, b| {
            acc += *b as usize;
            acc
        });
        if sum == 2 {
            corners.push(row);
        }
    }

    let dist_table = build_dist_table(&adjancency_matrix, corners[0]);
    let a = dist_table[corners[1]];
    let b = dist_table[corners[2]];

    let sidelength = a.min(b) + 1;
    dbg!(sidelength);

    let mut positions = MatrixVec::<usize>::new_with_default(sidelength, sidelength, usize::MAX);
    let mut decided = HashSet::new();

    //let corner_conns: Vec<usize> = all_conns(&adjancency_matrix, corners[0]);
    for i in 0..sidelength + sidelength - 1 {
        if i == 0 {
            *positions.get_mut(0, 0).unwrap() = corners[0];
            decided.insert(corners[0]);
        } else if i == 1 {
            let edges = all_conns(&adjancency_matrix, *positions.get(0, 0).unwrap());
            *positions.get_mut(1, 0).unwrap() = edges[0];
            *positions.get_mut(0, 1).unwrap() = edges[1];
            decided.insert(edges[0]);
            decided.insert(edges[1]);
        } else if i < sidelength {
            let mut inside = Vec::new();
            for x in 1..i {
                let y = i - x;
                inside.push((x, y));
            }

            for p in inside {
                let up = positions.get(p.0, p.1 - 1).unwrap();
                let left = positions.get(p.0 - 1, p.1).unwrap();
                assert!(*up != usize::MAX);
                assert!(*left != usize::MAX);

                let up_conns = all_conns(&adjancency_matrix, *up);
                let left_conns = all_conns(&adjancency_matrix, *left);

                let n = up_conns
                    .iter()
                    .filter(|n| !decided.contains(*n))
                    .filter(|v| left_conns.iter().find(|k| v == k).is_some())
                    .next()
                    .unwrap();

                *positions.get_mut(p.0, p.1).unwrap() = *n;
                decided.insert(*n);
            }

            let edges0 = all_conns(&adjancency_matrix, *positions.get(i - 1, 0).unwrap());
            let edges1 = all_conns(&adjancency_matrix, *positions.get(0, i - 1).unwrap());

            let right = edges0
                .iter()
                .filter(|n| !decided.contains(*n))
                .next()
                .unwrap();
            let down = edges1
                .iter()
                .filter(|n| !decided.contains(*n))
                .next()
                .unwrap();

            *positions.get_mut(i, 0).unwrap() = *right;
            *positions.get_mut(0, i).unwrap() = *down;
            decided.insert(*right);
            decided.insert(*down);
        } else {
            let mut inside = Vec::new();
            for x in 1..i {
                let y = i - x;
                if x < positions.cols() && y < positions.rows() {
                    inside.push((x, y));
                }
            }

            for p in inside {
                let up = positions.get(p.0, p.1 - 1).unwrap();
                let left = positions.get(p.0 - 1, p.1).unwrap();
                assert!(*up != usize::MAX);
                assert!(*left != usize::MAX);

                let up_conns = all_conns(&adjancency_matrix, *up);
                let left_conns = all_conns(&adjancency_matrix, *left);

                let n = up_conns
                    .iter()
                    .filter(|n| !decided.contains(*n))
                    .filter(|v| left_conns.iter().find(|k| v == k).is_some())
                    .next()
                    .unwrap();

                *positions.get_mut(p.0, p.1).unwrap() = *n;
                decided.insert(*n);
            }
        }
    }

    let to_ivec = |(x, y)| IVec2::new(x as i64, y as i64);

    let a = to_ivec((47, 30));
    let b = to_ivec((29, 59));
    let c = to_ivec((56, 35));
    let first = to_ivec(find_elem(&positions, 0).unwrap());
    let second = to_ivec(find_elem(&positions, 1).unwrap());
    let third = to_ivec(find_elem(&positions, 2).unwrap());
    let target = to_ivec(find_elem(&positions, 2025).unwrap());

    let a_to_b = b - a;
    let a_to_b2 = second - first;
    let a_to_c = c - a;
    let a_to_c2 = third - first;

    let transform = IVec2::new(a_to_b.x / a_to_b2.x, a_to_b.y / a_to_b2.y);

    let fake_diff = target - first;
    let real_diff = IVec2::new(fake_diff.x * transform.x, fake_diff.y * transform.y);
    let pos = real_diff + a;

    (
        *positions.get(sidelength / 2, sidelength / 2).unwrap() + 1,
        (pos.x * 100 + pos.y) as usize,
    )
}

check_result2!(535, 4137);
