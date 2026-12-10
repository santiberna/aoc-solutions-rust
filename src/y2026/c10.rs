use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet, VecDeque}, dbg, iter::Product, ops::Index, println};

use nalgebra::SimdBool;

use crate::{check_result2, utility::{self, directions::{IVec2, ORTHOGONAL}, matrix::MatrixVec}, y2016::c13_generate_maze::DIRECTIONS, };

fn create_dist_field(map: &MatrixVec<bool>, start: IVec2) -> MatrixVec<i64>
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
                if *tile == i64::MAX && grid == false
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

// True -> there is a wall
fn create_simplified_maps(map: &MatrixVec<char>, starts: &[IVec2], ends: &[IVec2]) ->Vec<MatrixVec<bool>>
{
    let mut simplified = Vec::new();
    let size = ends[0] - starts[0];

    for (start, end) in starts.iter().zip(ends.iter())
    {
        assert!(end - start == size);
        let mut matrix = MatrixVec::new((size.y + 1) as usize, (size.x + 1) as usize);
        for y in 0..size.y + 1
        {
            for x in 0..size.x + 1
            {
                let dst = IVec2::new(x, y);
                let src = start + IVec2::new(x, y);
                *matrix.get_pos_mut(dst).unwrap() = *map.get_pos(src).unwrap() == '#';
            }
        }
        assert!(*matrix.get(0, 0).unwrap() == false && *matrix.get(size.y as usize, size.x as usize).unwrap() == false);
        simplified.push(matrix);
    }
    simplified
}

fn valid_moves(map: &MatrixVec<bool>, pos: IVec2) -> [bool; 4]
{
    [
        map.get_pos(pos + ORTHOGONAL[0]).is_some_and(|c| *c == false),
        map.get_pos(pos + ORTHOGONAL[1]).is_some_and(|c| *c == false),
        map.get_pos(pos + ORTHOGONAL[2]).is_some_and(|c| *c == false),
        map.get_pos(pos + ORTHOGONAL[3]).is_some_and(|c| *c == false),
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

fn move_robot(map: &MatrixVec<bool>, pos: IVec2, dir: usize) -> IVec2
{
    let new_pos = pos + ORTHOGONAL[dir];
    if map.get_pos(new_pos).is_some_and(|c| *c == false)
    {
        new_pos
    }
    else
    {
        pos
    }
}


struct NDimensionalMatrix<T>
{
    strides: Vec<usize>,
    data: Vec<T>
}

impl<T: Default + Clone> NDimensionalMatrix<T>
{
    // Dimensions from highest major to lowest
    fn new(dimensions: &[usize], default: T) -> Self
    {
        let size = dimensions.iter().copied().product();
        let mut strides = Vec::new();
        for i in 0..dimensions.len()
        {
            strides.push(dimensions[i + 1..].iter().product());
        }
        Self { strides, data: vec![default; size] }
    }

    // panics
    fn get(&self, indices: &[usize]) -> &T
    {
        assert!(indices.len() == self.strides.len());
        let index = indices.iter().zip(self.strides.iter()).map(|(a, b)| a * b).sum::<usize>();
        &self.data[index]
    }

    // panics
    fn get_mut(&mut self, indices: &[usize]) -> &mut T
    {
        assert!(indices.len() == self.strides.len());
        let index = indices.iter().zip(self.strides.iter()).map(|(a, b)| a * b).sum::<usize>();
        &mut self.data[index]
    }
}

fn solve_map_2(simplified_maps: &[MatrixVec<bool>]) -> Option<usize>
{
    let dimensions: Vec<usize> = (0..(simplified_maps.len() * 2)).map(|_| simplified_maps[0].rows()).collect();
    assert!(dimensions.len() == simplified_maps.len() * 2);
    dbg!(&dimensions);

    let mut visited: NDimensionalMatrix<usize> = NDimensionalMatrix::new(dimensions.as_slice(), usize::MAX);
    let mut open: VecDeque<(Vec<usize>, usize)> = VecDeque::new();

    let start: Vec<usize> = (0..(simplified_maps.len()*2)).into_iter().map(|_| 0usize).collect();

    *visited.get_mut(start.as_slice()) = 0;
    open.push_back((start, 0));

    while let Some((positions, steps)) = open.pop_front()
    {
        let new_steps = steps + 1;
        let mut useful_dirs = [false, false, false, false];

        for (i, pos) in positions.chunks(2).enumerate()
        {
            let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
            let valid_pos = valid_moves(&simplified_maps[i], pos);
            useful_dirs[0] |= valid_pos[0];
            useful_dirs[1] |= valid_pos[1];
            useful_dirs[2] |= valid_pos[2];
            useful_dirs[3] |= valid_pos[3];
        }

        for dir in useful_dirs.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i)
        {
            let mut new_positions = Vec::new();
            for (i, pos) in positions.chunks(2).enumerate()
            {
                let map = &simplified_maps[i];
                let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
                let new_pos = move_robot(map, pos, dir);
                new_positions.push(new_pos.x as usize);
                new_positions.push(new_pos.y as usize);
            }

            if new_positions.iter().all(|v| *v == dimensions[0] - 1)
            {
                return Some(new_steps);
            }

            let prev = visited.get_mut(&new_positions);
            if new_steps < *prev
            {
                *prev = new_steps;
                open.push_back((new_positions, new_steps));
            }
        }
    }
    None
}

fn pack_to_usize(slice: &[usize], bits_per_num: usize) -> usize
{
    assert!(slice.len() * bits_per_num <= usize::BITS as usize);
    slice.iter().fold(0, |acc, &v| {
        assert!(v < 1 << bits_per_num);
        acc << bits_per_num | v
    })
}

fn unpack_from_usize(packed: usize, count: usize, bits_per_num: usize) -> Vec<usize>
{
    let mask = (1 << bits_per_num) - 1;
    (0..count)
        .rev()
        .map(|i| (packed >> (i * bits_per_num)) & mask)
        .collect()
}

fn solve_map_2_hash(simplified_maps: &[MatrixVec<bool>]) -> Option<usize>
{
    let bits_per_num = simplified_maps[0].rows().next_power_of_two().trailing_zeros() as usize;
    let dimensions: Vec<usize> = (0..(simplified_maps.len() * 2)).map(|_| simplified_maps[0].rows()).collect();
    assert!(dimensions.len() == simplified_maps.len() * 2);
    dbg!(&dimensions);

    let mut visited: HashSet<usize> = HashSet::new();
    let mut open: VecDeque<(usize, usize)> = VecDeque::new();

    let start: Vec<usize> = (0..(simplified_maps.len()*2)).into_iter().map(|_| 0usize).collect();
    let start_packed = pack_to_usize(&start, bits_per_num);

    visited.insert(start_packed);
    open.push_back((start_packed, 0));

    while let Some((positions, steps)) = open.pop_front()
    {
        let new_steps = steps + 1;
        let positions = unpack_from_usize(positions, dimensions.len(), bits_per_num);
        let mut useful_dirs = [false, false, false, false];

        for (i, pos) in positions.chunks(2).enumerate()
        {
            let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
            let valid_pos = valid_moves(&simplified_maps[i], pos);
            useful_dirs[0] |= valid_pos[0];
            useful_dirs[1] |= valid_pos[1];
            useful_dirs[2] |= valid_pos[2];
            useful_dirs[3] |= valid_pos[3];
        }

        for dir in useful_dirs.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i)
        {
            let mut new_positions = Vec::new();
            for (i, pos) in positions.chunks(2).enumerate()
            {
                let map = &simplified_maps[i];
                let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
                let new_pos = move_robot(map, pos, dir);
                new_positions.push(new_pos.x as usize);
                new_positions.push(new_pos.y as usize);
            }

            if new_positions.iter().all(|v| *v == dimensions[0] - 1)
            {
                return Some(new_steps);
            }

            let packed = pack_to_usize(&new_positions, bits_per_num);

            if visited.insert(packed) {
                open.push_back((packed, new_steps));
            }
        }
    }
    None
}

fn heuristic(dist_fields: &[MatrixVec<i64>], positions: &[usize]) -> usize
{
    let mut max = 0;
    for (pos, field) in positions.chunks(2).zip(dist_fields.iter())
    {
        let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
        let val = *field.get_pos(pos).unwrap();
        assert!(val != i64::MAX);
        max = max.max(val)
    }
    max as usize
}

fn solve_map_2_astar(simplified_maps: &[MatrixVec<bool>]) -> Option<usize>
{
    let side = simplified_maps[0].rows();

    let end = IVec2::new((side - 1) as i64, (side - 1) as i64);
    let robot_distance_fields: Vec<MatrixVec<i64>> = simplified_maps.iter()
        .map(|m| create_dist_field(m, end)).collect();

    let mut visited: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut open: BinaryHeap<(Reverse<usize>, Vec<usize>, usize)> = BinaryHeap::new();

    let start: Vec<usize> = vec![0; simplified_maps.len()*2];
    visited.insert(start.clone(), 0);

    let h0 = heuristic(&robot_distance_fields, &start);
    open.push((Reverse(heuristic(&robot_distance_fields, &start)), s ));

    while let Some((positions, steps)) = open.pop_front()
    {
        let new_steps = steps + 1;
        let mut useful_dirs = [false, false, false, false];

        for (i, pos) in positions.chunks(2).enumerate()
        {
            let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
            let valid_pos = valid_moves(&simplified_maps[i], pos);
            useful_dirs[0] |= valid_pos[0];
            useful_dirs[1] |= valid_pos[1];
            useful_dirs[2] |= valid_pos[2];
            useful_dirs[3] |= valid_pos[3];
        }

        for dir in useful_dirs.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i)
        {
            let mut new_positions = Vec::new();
            for (i, pos) in positions.chunks(2).enumerate()
            {
                let map = &simplified_maps[i];
                let pos = IVec2::new(pos[0] as i64, pos[1] as i64);
                let new_pos = move_robot(map, pos, dir);
                new_positions.push(new_pos.x as usize);
                new_positions.push(new_pos.y as usize);
            }

            if new_positions.iter().all(|v| *v == dimensions[0] - 1)
            {
                return Some(new_steps);
            }

            if visited.insert(new_positions.clone()) {
                open.push_back((new_positions, new_steps));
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
        let simplified = create_simplified_maps(map, &starts, &ends);

        let mut map_sum = 0;
        for map in &simplified
        {
            let dist = create_dist_field(map, IVec2::new(0, 0));
            let min = *dist.get(dist.rows() - 1, dist.cols() - 1).unwrap();
            assert!(min != i64::MAX);
            map_sum += min;
            //dbg!(map.size());
        }

        dbg!(starts.len() * 2, simplified[0].rows().next_power_of_two().trailing_zeros());
        
        let found = solve_map_2_hash(&simplified);
        dbg!(found);

        part1 *= map_sum;
    }

    (part1 as usize, 0)
}

check_result2!(74370816000, 0);
