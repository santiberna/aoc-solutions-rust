use core::panic;
use std::{
    collections::{BTreeSet, HashSet},
    dbg,
    fs::File,
    println, write,
};

use nalgebra::Matrix;

use crate::{
    check_result2,
    utility::{self, directions::IVec2, matrix::MatrixVec},
};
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

const HORIZONTAL: u8 = 0;
const VERTICAL: u8 = 1;
const DOWN_RIGHT: u8 = 2;
const DOWN_LEFT: u8 = 3;
const UP_RIGHT: u8 = 4;
const UP_LEFT: u8 = 5;
const WALL: u8 = 6;

const fn bit(t: u8) -> u8 {
    1 << t
}

const HAS: [u8; 4] = [
    bit(HORIZONTAL) | bit(UP_LEFT) | bit(DOWN_LEFT), // left
    bit(VERTICAL) | bit(UP_LEFT) | bit(UP_RIGHT),    // up
    bit(HORIZONTAL) | bit(UP_RIGHT) | bit(DOWN_RIGHT), // right
    bit(VERTICAL) | bit(DOWN_LEFT) | bit(DOWN_RIGHT), // down
];

// left, up, right, down
fn allowed_conns(c: u8) -> [bool; 4] {
    match c {
        WALL => [false, false, false, false],
        DOWN_RIGHT => [false, false, true, true],
        DOWN_LEFT => [true, false, false, true],
        UP_RIGHT => [false, true, true, false],
        UP_LEFT => [true, true, false, false],
        VERTICAL => [false, true, false, true],
        HORIZONTAL => [true, false, true, false],
        _ => panic!(),
    }
}

fn map_tile(c: &char) -> Tile {
    match c {
        '#' => Tile {
            possible: bit(WALL),
        },
        'F' => Tile {
            possible: bit(DOWN_RIGHT),
        },
        '7' => Tile {
            possible: bit(DOWN_LEFT),
        },
        'L' => Tile {
            possible: bit(UP_RIGHT),
        },
        'J' => Tile {
            possible: bit(UP_LEFT),
        },
        '|' => Tile {
            possible: bit(VERTICAL),
        },
        '-' => Tile {
            possible: bit(HORIZONTAL),
        },
        '.' => Tile {
            possible: bit(HORIZONTAL)
                | bit(VERTICAL)
                | bit(DOWN_RIGHT)
                | bit(DOWN_LEFT)
                | bit(UP_RIGHT)
                | bit(UP_LEFT),
        },
        _ => panic!(),
    }
}

fn to_char(v: u8) -> char {
    match v {
        WALL => '#',
        DOWN_RIGHT => 'F',
        DOWN_LEFT => '7',
        UP_RIGHT => 'L',
        UP_LEFT => 'J',
        VERTICAL => '|',
        HORIZONTAL => '-',
        _ => panic!(),
    }
}

fn check_connect(d: usize, a: &[bool; 4], b: &[bool; 4]) -> bool {
    assert!(d < 4);
    let d2 = (d + 2) % 4;
    a[d] == b[d2]
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Tile {
    possible: u8,
}

impl Tile {
    fn value(&self) -> Option<u8> {
        (self.possible.count_ones() == 1).then(|| self.possible.trailing_zeros() as u8)
    }

    fn collapse(&self, neighbors: [Option<&Tile>; 4]) -> Tile {
        let mut possible = self.possible;
        for (d, n) in neighbors.iter().enumerate() {
            let d2 = (d + 2) % 4;
            let constraint = if let Some(tile) = n {
                let mut ok = 0;
                if tile.possible & HAS[d2] != 0 {
                    ok |= HAS[d];
                }
                if tile.possible & !HAS[d2] != 0 {
                    ok |= !HAS[d];
                }
                ok
            } else {
                !HAS[d]
            };

            possible &= constraint;
        }
        Tile { possible }
    }

    fn impossible(&self) -> bool {
        self.possible == 0
    }
}

fn collapse_field(field: &mut MatrixVec<Tile>) -> Option<bool> {
    let mut reduced = true;

    for y in 0..field.rows() {
        for x in 0..field.cols() {
            let source = field.get(y, x).unwrap();
            if source.value().is_none() {
                let up = if y == 0 { None } else { field.get(y - 1, x) };
                let left = if x == 0 { None } else { field.get(y, x - 1) };
                let right = field.get(y, x + 1);
                let down = field.get(y + 1, x);
                let collapsed = source.collapse([left, up, right, down]);

                if collapsed.impossible() {
                    return None;
                }

                if source != &collapsed {
                    *field.get_mut(y, x).unwrap() = collapsed;
                    reduced = false;
                }
            };
        }
    }
    Some(reduced)
}

fn count_field(field: &MatrixVec<Tile>) -> usize {
    let mut sum = 0;
    for row in 0..field.rows() {
        for col in 0..field.cols() {
            if let Some(solved) = field.get(row, col).unwrap().value() {
                let val = match solved {
                    WALL => 0,
                    VERTICAL => 2,
                    HORIZONTAL => 3,
                    DOWN_RIGHT => 5,
                    DOWN_LEFT => 7,
                    UP_RIGHT => 11,
                    UP_LEFT => 13,
                    _ => panic!(),
                };
                sum += val * (1 + row + (col) * 1000)
            }
        }
    }
    sum
}

fn collapse_loop(mut field: MatrixVec<Tile>) -> Option<MatrixVec<Tile>> {
    while collapse_field(&mut field)? != true {}
    Some(field)
}

fn output_field(output: &mut dyn Write, field: &MatrixVec<Tile>) {
    let out_grid = MatrixVec::from_vec(
        field.rows(),
        field.cols(),
        field
            .iter()
            .map(|tile| tile.value().map(to_char).unwrap_or('.'))
            .collect(),
    );

    for row in 0..out_grid.rows() {
        for col in 0..out_grid.cols() {
            write!(output, "{}", *out_grid.get(row, col).unwrap()).unwrap()
        }
        write!(output, "\n").unwrap()
    }
}

fn least_possibilities(field: &MatrixVec<Tile>) -> Option<(usize, usize)> {
    for i in 2..7 {
        for row in 0..field.rows() {
            for col in 0..field.cols() {
                if field.get(row, col).unwrap().possible.count_ones() == i {
                    return Some((row, col));
                }
            }
        }
    }
    return None;
}

fn get_safe<T>(mat: &MatrixVec<T>, pos: IVec2) -> Option<&T> {
    if pos.x < 0 || pos.y < 0 {
        None
    } else {
        mat.get(pos.y as usize, pos.x as usize)
    }
}

// left, up, right, down
const DELTAS: [IVec2; 4] = [
    IVec2::new(-1, 0),
    IVec2::new(0, -1),
    IVec2::new(1, 0),
    IVec2::new(0, 1),
];

fn check_loop(
    grid: &MatrixVec<Tile>,
    start: IVec2,
    visited: &mut MatrixVec<bool>,
) -> Option<usize> {
    let mut steps = 0;
    let mut pos = start;
    *visited.get_mut(pos.y as usize, pos.x as usize).unwrap() = true;

    let start_tile = get_safe(grid, pos).unwrap().value()?;
    let mut dir = allowed_conns(start_tile).iter().position(|v| *v)?;

    loop {
        let vec = DELTAS[dir];
        pos += vec;
        steps += 1;
        if pos == start {
            break;
        }
        let came_from = (dir + 2) % 4;
        *visited.get_mut(pos.y as usize, pos.x as usize).unwrap() = true;

        let tile = get_safe(grid, pos).unwrap().value()?;

        dir = allowed_conns(tile)
            .iter()
            .enumerate()
            .position(|(i, v)| *v && i != came_from)
            .unwrap();
    }

    Some(steps)
}

const NO_LOOPS: u32 = 0;
const SUCCESS: u32 = 1;
const SUBLOOP: u32 = 2;

fn check_subloops(field: &MatrixVec<Tile>, path_len: usize) -> u32 {
    let mut visited = MatrixVec::new(field.rows(), field.cols());
    for row in 0..field.rows() {
        for col in 0..field.cols() {
            if !visited.get(row, col).unwrap() {
                let coords = IVec2::new(col as i64, row as i64);
                if let Some(path) = check_loop(field, coords, &mut visited) {
                    if path == path_len {
                        return SUCCESS;
                    } else {
                        return SUBLOOP;
                    }
                }
            }
        }
    }
    NO_LOOPS
}

fn sudoku_solver(
    field: &MatrixVec<Tile>,
    path_len: usize,
    depth: usize,
) -> Option<MatrixVec<Tile>> {
    dbg!(depth);
    let Some((row, col)) = least_possibilities(field) else {
        let subloops = check_subloops(&field, path_len);
        if subloops == SUCCESS {
            return Some(field.clone());
        } else {
            return None;
        }
    };

    let tile = field.get(row, col).unwrap();
    for possible in (0..7).filter(|&t| tile.possible & bit(t) != 0) {
        let mut cloned = field.clone();
        cloned.get_mut(row, col).unwrap().possible = bit(possible);

        let Some(next) = collapse_loop(cloned) else {
            continue;
        };
        let subloops = check_subloops(&field, path_len);
        if subloops == SUCCESS {
            return Some(next);
        }
        if subloops == SUBLOOP {
            continue;
        }
        let Some(complete) = sudoku_solver(&next, path_len, depth + 1) else {
            continue;
        };
        return Some(complete);
    }
    return None;
}

pub fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 9).unwrap();
    let grid = MatrixVec::from_string(&input);
    let final_path_len = grid.iter().filter(|&&c| c != '#').count();
    dbg!(final_path_len);

    let field = MatrixVec::from_vec(
        grid.rows(),
        grid.cols(),
        grid.iter().map(map_tile).collect(),
    );
    let collapsed = collapse_loop(field).unwrap();

    let solve = sudoku_solver(&collapsed, final_path_len, 0).unwrap();
    let mut output = File::create("out.txt").unwrap();
    output_field(&mut output, &solve);

    (count_field(&collapsed), count_field(&solve))
}

check_result2!(7917708420, 0);
