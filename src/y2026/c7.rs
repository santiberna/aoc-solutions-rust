use core::panic;
use std::io::Write;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    dbg,
    fs::File,
    println,
    rc::Rc,
    str::FromStr,
    vec,
};

use crate::{
    check_result2,
    utility::{self, directions::IVec2},
};
use lazy_static::lazy_static;
use num::Zero;
use regex::Regex;

lazy_static! {
    static ref PARSE_REGEX: Regex = Regex::new(r"(?m)^(?:(?P<name>\w+) is at (?P<x>-?\d+),(?P<y>-?\d+)|(?P<relative_name>\w+) is (?P<dx>[+-]?\d+),(?P<dy>[+-]?\d+) from (?P<reference>\w+)|(?P<between_name>\w+) is between (?P<first>\w+) and (?P<second>\w+))$").unwrap();
}

#[derive(Debug, Clone)]
enum Instruction {
    AT(IVec2),
    BETWEEN(String, String), // (a + b) / 2
    RELATIVE(String, IVec2),
}

#[derive(Debug)]
struct Item {
    name: String,
    op: Instruction,
}

fn parse_item(s: &str) -> Result<Item, ()> {
    if let Some(caps) = PARSE_REGEX.captures(s) {
        if let Some(name) = caps.name("name") {
            let i = Item {
                name: name.as_str().to_string(),
                op: Instruction::AT(IVec2::new(
                    caps["x"].parse().unwrap(),
                    caps["y"].parse().unwrap(),
                )),
            };
            return Ok(i);
        } else if let Some(name) = caps.name("relative_name") {
            let dp = IVec2::new(caps["dx"].parse().unwrap(), caps["dy"].parse().unwrap());
            let i1 = Item {
                name: name.as_str().to_string(),
                op: Instruction::RELATIVE(caps["reference"].to_string(), dp),
            };
            return Ok(i1);
        } else if let Some(name) = caps.name("between_name") {
            let a = caps["first"].to_string();
            let c = caps["second"].to_string();

            let i2 = Item {
                name: name.as_str().to_string(),
                op: Instruction::BETWEEN(a, c),
            };

            return Ok(i2);
        }
    }
    return Err(());
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 7).unwrap();

    let parsed: Vec<Item> = input
        .trim()
        .lines()
        .map(|str| parse_item(str).unwrap())
        .collect();

    let mut variables = HashSet::new();

    for p in &parsed {
        variables.insert(p.name.clone());
        match &p.op {
            Instruction::AT(a) => {}
            Instruction::RELATIVE(a, b) => {
                variables.insert(a.clone());
            }
            Instruction::BETWEEN(a, b) => {
                variables.insert(b.clone());
                variables.insert(a.clone());
            }
        }
    }

    let variables = variables
        .into_iter()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect::<HashMap<String, usize>>();

    // coefficients
    let equation_row = vec![0i64; variables.len()];

    let mut equations = Vec::new();
    for item in parsed {
        match item.op {
            Instruction::AT(a) => {
                let mut row = equation_row.clone();
                let index = *variables.get(&item.name).unwrap();
                row[index] = 1;
                equations.push((row, a));
            }
            Instruction::RELATIVE(b, c) => {
                let mut row = equation_row.clone();
                let a_index = *variables.get(&item.name).unwrap();
                let b_index = *variables.get(&b).unwrap();

                row[a_index] = 1;
                row[b_index] = -1;

                equations.push((row, c));
            }
            Instruction::BETWEEN(a, b) => {
                let mut row = equation_row.clone();
                let c_index = *variables.get(&item.name).unwrap();
                let a_index = *variables.get(&a).unwrap();
                let b_index = *variables.get(&b).unwrap();

                row[c_index] = -2;
                row[a_index] = 1;
                row[b_index] = 1;

                equations.push((row, IVec2::new(0, 0)));
            }
        }
    }

    (0, 0)
}

check_result2!(0, 0);
