use core::panic;
use std::{collections::{BTreeSet, HashSet}, dbg, fs::File, println, write};

use crate::{check_result2, utility::{self, directions::IVec2, matrix::MatrixVec}};
use std::io::Write;

const TEST: &str = r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
// const TEST: &str = r"F-7
// |#|
// L-J";

const HORIZONTAL: u8 = 0;
const VERTICAL: u8 = 1;
const DOWN_RIGHT: u8 = 2;
const DOWN_LEFT: u8 = 3;
const UP_RIGHT: u8 = 4;
const UP_LEFT: u8 = 5;
const WALL: u8 = 6;

// left, up, right, down
fn allowed_conns(c: char) -> [bool; 4]
{
    match c {
        '#' => [false, false, false, false],
        'F' => [false, false, true, true],
        '7' => [true, false, false, true],
        'L' => [false, true, true, false],
        'J' => [true, true, false, false],
        '|' => [false, true, false, true],
        '-' => [true, false, true, false],
        _ => panic!()
    }
}

fn check_connect(d: usize, a: &[bool; 4], b: &[bool; 4]) -> bool
{
    assert!(d < 4);
    let d2 = (d + 2) % 4;
    a[d] == b[d2]
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Tile
{
    possible: BTreeSet<char>,
}

impl Tile {
    fn value(&self) -> Option<char>
    {
        (self.possible.len() == 1).then(|| self.possible.first().unwrap()).copied()
    }

    fn collapse(&self, neighbors: [Option<&Tile>; 4]) -> Tile
    {
        let mut allowed = self.possible.clone();
        allowed.retain(|c|
        {
            let me = allowed_conns(*c);
            neighbors.iter().enumerate().all(|(dir, tile)|
            {
                if let Some(tile) = tile
                {
                    tile.possible.iter().any(|v| check_connect(dir, &me, &allowed_conns(*v)))
                }
                else
                {
                    !me[dir]
                }
            })
        });
        Tile { possible: allowed }
    }

    fn impossible(&self) -> bool { self.possible.is_empty() }
}

fn collapse_field(field: &MatrixVec<Tile>) -> Option<MatrixVec<Tile>>
{
    let mut out = MatrixVec::new(field.rows(), field.cols());
    for y in 0..field.rows()
    {
        for x in 0..field.cols()
        {
            let tile = if field.get(y, x).unwrap().value().is_some()
            {
                field.get(y, x).unwrap().clone()
            }
            else
            {
                let up = if y == 0 { None } else { field.get(y - 1, x) };
                let left = if x == 0 { None } else { field.get(y, x - 1) };
                let right = field.get(y, x + 1);
                let down = field.get(y + 1, x);
                field.get(y, x).unwrap().collapse([left, up, right, down])
            };

            if tile.impossible() { return None; }
            *out.get_mut(y, x).unwrap() = tile;
        }
    }
    Some(out)
}

fn count_field(field: &MatrixVec<Tile>) -> usize
{
    let mut sum = 0;
    for row in 0..field.rows()
    {
        for col in 0..field.cols()
        {
            if let Some(solved) = field.get(row, col).unwrap().value()
            {
                let val = match solved {
                    '#' => 0,
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => panic!()
                };
                sum += val * (1 + row + (col) * 1000)
            }
        }
    }
    sum
}

fn collapse_loop(mut field: MatrixVec<Tile>) -> Option<MatrixVec<Tile>>
{
    loop
    {
        let collapsed = collapse_field(&field)?;
        if collapsed == field
        {
            return Some(field)
        }
        field = collapsed;
    }
}

fn output_field(output: &mut dyn Write, field: &MatrixVec<Tile>)
{
    let out_grid = MatrixVec::from_vec(field.rows(), field.cols(), 
    field.iter().map(|tile| tile.value().unwrap_or('.')).collect());

    for row in 0..out_grid.rows()
    {
        for col in 0..out_grid.cols() {
            write!(output, "{}", *out_grid.get(row, col).unwrap()).unwrap()
        }
        write!(output, "\n").unwrap()
    }
}

fn least_possibilities(field: &MatrixVec<Tile>) -> Option<(usize, usize)>
{
    for i in 2..7
    {
        for row in 0..field.rows()
        {
            for col in 0..field.cols()
            {
                if field.get(row, col).unwrap().possible.len() == i
                {
                    return Some((row, col))
                }
            }
        }
    }

    return None;
}

fn check_closed(field: &MatrixVec<Tile>) -> bool
{
    let solved_rows = field.iter_rows().filter(|r| r.iter().all(|t| t.possible.len() == 1));
    for row in solved_rows
    {
        let mut num_turns = 0;
        for v in row
        {
            let c = v.value().unwrap();
            num_turns += if ['F', '7', 'L', 'J'].contains(&c) { 1 } else { 0 };
        }

        if num_turns % 2 != 0
        {
            return false;
        }
    }

    for col in 0..field.cols()
    {
        for
    }

    let solved_rows = field.iter_rows().filter(|r| r.iter().all(|t| t.possible.len() == 1));

    true
}

fn get_safe<T>(mat: &MatrixVec<T>, pos: IVec2) -> Option<&T>
{
    if pos.x < 0 || pos.y < 0 {
        None
    }
    else {
        mat.get(pos.y as usize, pos.x as usize)
    }
}

// left, up, right, down
const DELTAS: [IVec2; 4] = [IVec2::new(-1, 0), IVec2::new(0, -1), IVec2::new(1, 0), IVec2::new(0, 1)];

fn is_single_loop(grid: &MatrixVec<Tile>, path_len: usize) -> bool
{
    let start = IVec2::new(0, 0);

    let mut steps = 0;
    let mut pos = start;
    let mut dir = 3;

    loop 
    {
        let vec = DELTAS[dir];
        pos += vec;
        steps += 1;
        if pos == start { break; }
        let came_from = (dir + 2) % 4;
        dir = allowed_conns(get_safe(grid, pos).unwrap().value().unwrap())
            .iter().enumerate()
            .position(|(d, &b)| b && d != came_from)
            .unwrap();
    }

    steps == path_len
}

fn sudoku_solver(field: &MatrixVec<Tile>, path_len: usize, depth: usize) -> Option<MatrixVec<Tile>>
{
    let Some((row, col)) = least_possibilities(field) else {
        return is_single_loop(field, path_len).then(|| field.clone())
    };

    //dbg!(depth);

    let tile = field.get(row, col).unwrap();
    for possible in tile.possible.iter()
    {
        let mut cloned = field.clone();
        cloned.get_mut(row, col).unwrap().possible = [*possible].into();
        
        let Some(next) = collapse_field(&cloned) else { continue };
        if !check_closed(&next) {
            dbg!(depth);
            continue;
        }
        let Some(complete) = sudoku_solver(&next, path_len, depth + 1) else { continue; };
        return Some(complete);
    }
    return None;
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 9).unwrap();
    let grid = MatrixVec::from_string(&input);
    let final_path_len = grid.iter().filter(|&&c| c != '#').count();

    let iter = grid.iter().map(|c| match c {
        '#' => Tile { possible: ['#'].into() },
        'F' => Tile { possible: ['F'].into() },
        '7' => Tile { possible: ['7'].into() },
        'L' => Tile { possible: ['L'].into() },
        'J' => Tile { possible: ['J'].into() },
        '|' => Tile { possible: ['|'].into() },
        '-' => Tile { possible: ['-'].into() },
        '.' => Tile { possible: ['|', '-', 'F', '7', 'L', 'J'].into() },
        _ => panic!()
    });

    let field = MatrixVec::from_vec(grid.rows(), grid.cols(), iter.collect());
    let collapsed = collapse_loop(field).unwrap();

    let solve = sudoku_solver(&collapsed, final_path_len, 0).unwrap();
    let mut output = File::create("out.txt").unwrap();
    output_field(&mut output, &solve);
    
    (count_field(&collapsed), 0)
}

check_result2!(7917708420, 0);
