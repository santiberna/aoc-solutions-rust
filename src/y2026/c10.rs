use std::{collections::{HashMap, VecDeque}, dbg, println};

use nalgebra::SimdBool;

use crate::{check_result2, utility::{self, directions::{IVec2, ORTHOGONAL}, matrix::MatrixVec}, y2016::c13_generate_maze::DIRECTIONS, };

fn create_dist_field(map: &MatrixVec<char>, start: IVec2) -> MatrixVec<i64>
{
    let mut out = MatrixVec::new_with_default(map.rows(), map.cols(), i64::MAX);
    let mut open = VecDeque::new();
    *out.get_pos_mut(start).unwrap() = 0;
    open.push_back(start);

    while let Some(next) = open.pop_front()
    {
        for dir in ORTHOGONAL
        {
            let new_pos = next + dir;
            let current = *out.get_pos(next).unwrap();

            if let Some(tile) = out.get_pos_mut(new_pos)
            {
                let grid = *map.get_pos(new_pos).unwrap();
                if *tile == i64::MAX && grid != '#'
                {
                    *tile = current + 1;
                    open.push_back(new_pos);
                }
            }
        }
    }
    out
}

// (starts, ends)
fn find_special_spots(map: &MatrixVec<char>) -> (Vec<IVec2>, Vec<IVec2>)
{
    let mut vecs = (Vec::new(), Vec::new());
    for row in 0..map.rows()
    {
        for col in 0..map.cols()
        {
            let c = *map.get(row, col).unwrap();
            if c == '@'
            {
                vecs.0.push(IVec2::new(col as i64, row as i64));
            }
            else if c == 'S'
            {
                vecs.1.push(IVec2::new(col as i64, row as i64));
            }
        }
    }
    vecs
}

fn find_matching_spots(map: &MatrixVec<char>) -> (Vec<IVec2>, Vec<IVec2>)
{
    let (starts, finishes) = find_special_spots(map);

    let mut endings = Vec::new();
    for start in &starts
    {
        let dist = create_dist_field(&map, *start);
        let distances: Vec<i64> = finishes.iter().map(|pos| *dist.get_pos(*pos).unwrap()).collect();
        let reached= distances.iter().enumerate().filter(|(_, b)| **b != i64::MAX).map(|(a, _)| finishes[a]).collect::<Vec<IVec2>>();

        assert!(reached.len() == 1);
        endings.push(reached[0]);
    }
    (starts, endings)
}

// True -> there is a wall
fn create_simplified_maps(map: &MatrixVec<char>, starts: &[IVec2], ends: &[IVec2]) ->Vec<MatrixVec<bool>>
{
    let mut simplified = Vec::new();
    let size = ends[0] - starts[0];

    for (start, end) in starts.iter().zip(ends.iter())
    {
        assert!(end - start == size);
        let mut matrix = MatrixVec::new(size.y as usize, size.x as usize);
        for y in 0..size.y
        {
            for x in 0..size.x
            {
                let dst = IVec2::new(x, y);
                let src = start + IVec2::new(x, y);
                *matrix.get_pos_mut(dst).unwrap() = *map.get_pos(src).unwrap() == '#';
            }
        }
        simplified.push(matrix);
    }
    simplified
}

fn valid_positions(map: &MatrixVec<char>, pos: IVec2) -> [bool; 4]
{
    [
        map.get_pos(pos + ORTHOGONAL[0]).is_some_and(|c| *c != '#'),
        map.get_pos(pos + ORTHOGONAL[1]).is_some_and(|c| *c != '#'),
        map.get_pos(pos + ORTHOGONAL[2]).is_some_and(|c| *c != '#'),
        map.get_pos(pos + ORTHOGONAL[3]).is_some_and(|c| *c != '#'),
    ]
}

fn direction_or(a: [bool; 4], b: [bool; 4]) -> [bool; 4]
{
    [
        a[0] || b[0],
        a[1] || b[1],
        a[2] || b[2],
        a[3] || b[3]
    ]
}

fn move_robot(map: &MatrixVec<char>, pos: IVec2, dir: usize) -> IVec2
{
    let new_pos = pos + ORTHOGONAL[dir];
    if map.get_pos(new_pos).is_some_and(|c| *c != '#')
    {
        new_pos
    }
    else
    {
        pos
    }
}

fn solve_map_2(map: &MatrixVec<char>) -> Option<usize>
{
    let (start, finish) = find_matching_spots(map);
    let mut visited: HashMap<Vec<IVec2>, usize> = HashMap::new();
    let mut open: VecDeque<(Vec<IVec2>, usize)> = VecDeque::new();

    visited.insert(start.clone(), 0);
    open.push_back((start, 0));

    while let Some((positions, steps)) = open.pop_front()
    {
        let new_steps = steps + 1;
        let useful_dirs = positions.iter()
            .map(|pos| valid_positions(map, *pos))
            .fold([false, false, false, false], |acc, v| direction_or(acc, v));

        for dir in useful_dirs.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i)
        {
            let new_pos: Vec<IVec2> = positions.iter().map(|pos| move_robot(map, *pos, dir)).collect();

            if new_pos == finish
            {
                return Some(new_steps);
            }

            if let Some(prev) = visited.get_mut(&new_pos)
            {
                if new_steps < *prev
                {
                    *prev = new_steps;
                    open.push_back((new_pos, new_steps));
                }
            }
            else
            {
                visited.insert(new_pos.clone(), new_steps);
                open.push_back((new_pos, new_steps));
            }
        }
    }
    None
}

const TEST: &str = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

// TODO: simplify inputs (each maze can be collapsed to start (0, 0) to end)
// TODO: make n dimensional matrix to track visited nodes and record steps taken, instead of hashmap

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 10).unwrap();
    let input: Vec<String> = input.lines().map(|s| s.to_owned()).collect();
    let input: Vec<String> = input.split(|s| s.is_empty()).map(|s| s.join("\n")).collect();
    let input: Vec<MatrixVec<char>> = input.iter().map(|s| MatrixVec::from_string(&s)).collect();

    let mut part1 = 1;
    for map in input.iter()
    {
        let (starts, ends) = find_special_spots(&map);
        
        let mut map_sum = 0;
        for start in starts
        {
            let dist = create_dist_field(&map, start);
            let distances: Vec<i64> = ends.iter().map(|pos| *dist.get_pos(*pos).unwrap()).collect();
            let min = *distances.iter().min().unwrap();
            assert!(min != i64::MAX);
            map_sum += min;
        }

        part1 *= map_sum;
    }

    for map in input.iter()
    {
        let (starts, ends) = find_matching_spots(map);
        let v = solve_map_2(&map).unwrap();
        dbg!(v);
    }

    (part1 as usize, 0)
}

check_result2!(74370816000, 0);
