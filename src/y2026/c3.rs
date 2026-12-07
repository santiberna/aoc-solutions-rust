use std::{collections::HashMap, dbg, ops::AddAssign};

use crate::utility::directions::{IVec2, SVec2};
use crate::utility::matrix::MatrixVec;
use crate::{check_result2, utility};

fn rotate(vec: &IVec2) -> IVec2 {
    IVec2::new(-vec.y, vec.x)
}

fn is_positive(vec: &IVec2) -> bool {
    vec.x >= 0 && vec.y >= 0
}

fn check_tile(map: &MatrixVec<char>, pos: &IVec2) -> bool {
    if is_positive(pos) {
        map.get(pos.x as usize, pos.y as usize)
            .is_some_and(|v| *v == '#')
    } else {
        false
    }
}

fn check_square(map: &MatrixVec<char>, pos: &IVec2, vec: &IVec2) -> bool {
    let pa = pos + vec;

    let r1 = rotate(&vec);
    let pb = pa + r1;

    let r2 = rotate(&r1);
    let pc = pb + r2;

    let r3 = rotate(&r2);
    let pd = pc + r3;

    assert!(&rotate(&r3) == vec);
    assert!(&pd == pos);

    return check_tile(map, &pa)
        && check_tile(map, &pb)
        && check_tile(map, &pc)
        && check_tile(map, &pd);
}

// fn count_squares(map: &MatrixVec<char>, pos: &SVec2) -> usize {
//     let mut nextPos = SVec2::new(0, 0);
//     let mut side = 0;
//     for x in pos.x..(map.cols()) {
//         if let Some(v) = map.get(nextPos.x, nextPos.y) {
//             if (*v == '#') {
//                 nextPos.x = pos;
//             }
//         }
//     }
//     if nextPos.x == -1 {
//         return 0;
//     }
// }

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 3).unwrap();
    let matrix = MatrixVec::from_string(&input);

    let mut count = 0;
    for y in 0..matrix.rows() {
        for x in 0..matrix.cols() {
            if check_tile(&matrix, &IVec2::new(x as i64, y as i64)) {
                for dx in 1..matrix.cols() - x {
                    if check_square(
                        &matrix,
                        &IVec2::new(x as i64, y as i64),
                        &IVec2::new(dx as i64, 0 as i64),
                    ) {
                        count += 1;
                    }
                }
            }
        }
    }

    let mut count2 = 0;

    for y in 0..matrix.rows() {
        dbg!(y, matrix.rows());
        for x in 0..matrix.cols() {
            if check_tile(&matrix, &IVec2::new(x as i64, y as i64)) {
                for dy in 0..matrix.rows() - y {
                    for dx in 1..matrix.cols() - x {
                        if check_square(
                            &matrix,
                            &IVec2::new(x as i64, y as i64),
                            &IVec2::new(dx as i64, dy as i64),
                        ) {
                            count2 += 1;
                        }
                    }
                }
            }
        }
    }

    (count, count2)
}

check_result2!(303, 0);
