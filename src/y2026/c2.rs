use core::panic;
use std::{collections::HashMap, dbg, ops::AddAssign};

use crate::{check_result2, utility};

fn char_num(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

fn char_to_dist(current: char, next: char) -> usize {
    let a = char_num(current);
    let b = char_num(next);

    if a == b {
        6
    } else if a > b {
        6 - a + b
    } else {
        b - a
    }
}

fn sort_order(c: char) -> usize {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!(),
    }
}

fn run(input: &[char]) -> usize {
    let mut current = 'r';
    let mut count = 0;

    for c in input {
        let val = char_to_dist(current, *c);

        count += val;
        current = *c;
    }

    count
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 2).unwrap();

    let chars: Vec<char> = input.trim().chars().collect();
    let mut sorted = chars.clone();

    sorted.sort_by(|c, c2| sort_order(*c).cmp(&sort_order(*c2)));

    let mut colours = [0; 6];
    for c in &chars {
        colours[sort_order(*c)] += 1;
    }

    let sort_order = b"rvbgyo";
    let mut current = 'r';
    let mut count = 0;
    for i in 0..6 {
        let index = 6 - i;
        if colours[i] > 0 {
            count += char_to_dist(current, sort_order[i] as char);
            count += 6 * (colours[i] - 1);
            current = sort_order[i] as char;
        }
    }

    (run(&chars), count)
}

check_result2!(3790, 6409);
