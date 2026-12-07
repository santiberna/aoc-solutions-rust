use std::{
    collections::{BTreeSet, HashSet},
    format,
};

use crate::{check_result2, utility};

#[derive(Debug, Clone, Copy)]
enum Operation {
    App(u8),
    Mul(u8),
    Div(u8),
    Trans(u8, u8),
    Oct(),
    BKSP(),
}

fn parse_op(s: &str) -> Operation {
    if s.contains("*") {
        return Operation::Mul(s.as_bytes()[2] - b'0');
    } else if s.contains("/") {
        return Operation::Div(s.as_bytes()[2] - b'0');
    } else if s.contains("->") {
        let from = s.as_bytes()[1] - b'0';
        let to = s.as_bytes()[4] - b'0';
        return Operation::Trans(from, to);
    } else if s.contains("oct") {
        return Operation::Oct();
    } else if s.contains("bksp") {
        return Operation::BKSP();
    } else {
        return Operation::App(s.as_bytes()[1] - b'0');
    }
}

fn apply(init: usize, op: Operation) -> usize {
    match op {
        Operation::App(a) => init * 10 + (a as usize),
        Operation::Mul(a) => init * (a as usize),
        Operation::Div(a) => init / (a as usize),
        Operation::Trans(a, b) => {
            let str = init.to_string();
            let iter = str
                .chars()
                .map(|c| {
                    if c == (a + b'0') as char {
                        (b + b'0') as char
                    } else {
                        c
                    }
                })
                .collect::<String>();

            iter.parse().unwrap()
        }
        Operation::Oct() => {
            let str = format!("{:o}", init);
            str.parse().unwrap()
        }
        Operation::BKSP() => init / 10,
    }
}

fn recursive_collect(curr: usize, depth: usize, operations: &[Operation]) -> Vec<usize> {
    let mut vec = Vec::new();
    for op in operations {
        let new = apply(curr, *op);

        if depth != 0 {
            vec.append(&mut recursive_collect(new, depth - 1, operations));
        } else {
            vec.push(new);
        }
    }
    vec
}

fn recursive_collect2(set: &mut HashSet<usize>, curr: usize, operations: &[Operation]) {
    if set.contains(&curr) {
        return;
    }

    set.insert(curr);

    for op in operations {
        let new = apply(curr, *op);
        if new < 10000 {
            recursive_collect2(set, new, operations);
        }
    }
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 5).unwrap();
    let ops: Vec<Operation> = input.trim().split(" ").map(parse_op).collect();

    let vec = recursive_collect(0, 2, ops.as_slice());
    let set = vec.into_iter().collect::<BTreeSet<_>>();
    let sum = set.iter().sum();

    let mut col2 = HashSet::new();
    recursive_collect2(&mut col2, 0, ops.as_slice());

    (sum, col2.iter().sum())
}

check_result2!(19872, 38115539);
