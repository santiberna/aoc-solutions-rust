use core::panic;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    dbg, matches, println,
    rc::Rc,
    str::FromStr,
    vec,
};

use crate::{
    check_result2,
    utility::{self, directions::IVec2},
};
use lazy_static::lazy_static;
use regex::Regex;

// MEMOIZATION!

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
            let i2 = Item {
                name: caps["reference"].to_string(),
                op: Instruction::RELATIVE(name.as_str().to_string(), -dp),
            };
            return Ok(i1);
        } else if let Some(name) = caps.name("between_name") {
            let a = caps["first"].to_string();
            let b = name.as_str().to_string();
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

fn calculate(
    cached: &mut HashMap<String, IVec2>,
    map: &HashMap<String, Instruction>,
    target: &str,
) -> Option<IVec2> {
    if let Some(c) = cached.get(target) {
        return Some(*c);
    }

    if let Some(i) = map.get(target) {
        match i {
            Instruction::AT(pos) => {
                cached.insert(target.to_string(), *pos);
                Some(*pos)
            }
            Instruction::BETWEEN(a, b) => {
                let pa = calculate(cached, map, a.as_str())?;
                let pb = calculate(cached, map, b.as_str())?;
                let middle = IVec2::new((pa.x + pb.x) / 2, (pa.y + pb.y) / 2);
                cached.insert(target.to_string(), middle);
                Some(middle)
            }
            Instruction::RELATIVE(a, pos) => {
                let pa = calculate(cached, map, a.as_str())?;
                cached.insert(target.to_string(), pa + pos);
                Some(pa + pos)
            }
        }
    } else {
        println!("Couldn't find {}", target);
        None
    }
}

#[derive(Debug)]
enum Operation {
    VALUE(IVec2),
    OFFSET(String, IVec2),
    MIDPOINT(String, String),
    OFFSHOT(String, String), // outer, mid
}

enum Var {
    NAME(String),
    VALUE(IVec2),
}

enum Expression {
    VALUE(IVec2),
    PLACEHOLDER(String),
    OFFSET(Rc<Expression>, IVec2),
    MIDPOINT(Rc<Expression>, Rc<Expression>),
    OFFSHOT(Rc<Expression>, Rc<Expression>),
}

impl Expression {
    fn solve(&self) -> Option<IVec2> {
        match self {
            Expression::PLACEHOLDER(_) => None,
            Expression::VALUE(v) => Some(*v),
            Expression::OFFSET(n, v) => Some(n.solve()? + v),
            Expression::MIDPOINT(a, b) => {
                let va = a.solve()?;
                let vb = b.solve()?;
                let res = IVec2::new((va.x + vb.x) / 2, (va.y + vb.y) / 2);
                Some(res)
            }
            Expression::OFFSHOT(a, b) => {
                let va = a.solve()?;
                let vb = b.solve()?;
                let res = IVec2::new(vb.x * 2 - va.x, vb.y * 2 - va.y);
                Some(res)
            }
        }
    }
}

// fn gen_expr(
//     visited: &HashSet<String>,
//     defs: &HashMap<String, Vec<Operation>>,
//     target: &str
// ) -> Expression
// {
//     for d in def {
//         match d {
//             Operation::VALUE(v) => {
//                 cache.insert(val.clone(), *v);
//                 break;
//             }
//             Operation::OFFSET(n, v) => {
//                 if let Some(p) = cache.get(n) {
//                     cache.insert(val.clone(), p + v);
//                     break;
//                 }
//             }
//             Operation::MIDPOINT(a, b) => {
//                 let pa = cache.get(a);
//                 let pb = cache.get(b);

//                 if pa.is_some() && pb.is_some() {
//                     let va = pa.unwrap();
//                     let vb = pb.unwrap();
//                     let res = IVec2::new((va.x + vb.x) / 2, (va.y + vb.y) / 2);
//                     cache.insert(val.clone(), res);
//                     break;
//                 }
//             }
//             Operation::OFFSHOT(a, b) => {
//                 let pa = cache.get(a);
//                 let pb = cache.get(b);

//                 if pa.is_some() && pb.is_some() {
//                     let va = pa.unwrap();
//                     let vb = pb.unwrap();
//                     let res = IVec2::new(vb.x * 2 - va.x, vb.y * 2 - va.y);
//                     cache.insert(val.clone(), res);
//                     break;
//                 }
//             }
//         }
//     }
// }

// fn create_expr(
//     cache: &mut HashMap<String, Rc<Expression>>,
//     defs: &HashMap<String, Vec<Operation>>,
//     target: &str,
// ) -> Expression {
//     let mut cache: HashMap<String, Rc<Expression>> = HashMap::new();
//     let mut current_expr = Expression::PLACEHOLDER("X".to_string());

//     while()
// }

fn solve_pass(cache: &mut HashMap<String, IVec2>, defs: &HashMap<String, Vec<Operation>>) {
    for (val, def) in defs {
        if cache.contains_key(val) {
            continue;
        }

        for d in def {
            match d {
                Operation::VALUE(v) => {
                    cache.insert(val.clone(), *v);
                    break;
                }
                Operation::OFFSET(n, v) => {
                    if let Some(p) = cache.get(n) {
                        cache.insert(val.clone(), p + v);
                        break;
                    }
                }
                Operation::MIDPOINT(a, b) => {
                    let pa = cache.get(a);
                    let pb = cache.get(b);

                    if pa.is_some() && pb.is_some() {
                        let va = pa.unwrap();
                        let vb = pb.unwrap();
                        let res = IVec2::new((va.x + vb.x) / 2, (va.y + vb.y) / 2);
                        cache.insert(val.clone(), res);
                        break;
                    }
                }
                Operation::OFFSHOT(a, b) => {
                    let pa = cache.get(a);
                    let pb = cache.get(b);

                    if pa.is_some() && pb.is_some() {
                        let va = pa.unwrap();
                        let vb = pb.unwrap();
                        let res = IVec2::new(vb.x * 2 - va.x, vb.y * 2 - va.y);
                        cache.insert(val.clone(), res);
                        break;
                    }
                }
            }
        }

        if cache.get(val).is_none() {
            dbg!(val.clone());
        }
    }
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 7).unwrap();

    //     let TEST = r#"
    // A is at 10606,13707
    // B is +17,-161 from A
    // C is -91,+60 from D
    // E is at 10379,13888
    // G is +0,-0 from H
    // SHOVEL is between F and C
    // F is at 9960,13817
    // D is between E and B
    // "#;

    let parsed: Vec<Item> = input
        .trim()
        .lines()
        .map(|str| parse_item(str).unwrap())
        .collect();

    let mut all_locations: HashSet<String> = HashSet::new();
    for i in parsed.iter() {
        all_locations.insert(i.name.clone());

        match &i.op {
            Instruction::AT(_) => {}
            Instruction::BETWEEN(a, b) => {
                all_locations.insert(a.clone());
                all_locations.insert(b.clone());
            }
            Instruction::RELATIVE(a, _) => {
                all_locations.insert(a.clone());
            }
        }
    }
    let total_items = all_locations.len();

    let mut map: HashMap<String, Instruction> = parsed
        .iter()
        .map(|i: &Item| (i.name.clone(), i.op.clone()))
        .collect();

    let mut cached: HashMap<String, IVec2> = HashMap::new();
    dbg!(calculate(&mut cached, &map, "SHOVEL"));
    dbg!(total_items, map.len());

    // PART 2
    let mut values: HashMap<String, Vec<Operation>> = HashMap::new();

    for line in parsed {
        match line.op {
            Instruction::AT(p) => values
                .entry(line.name)
                .or_default()
                .push(Operation::VALUE(p)),
            Instruction::BETWEEN(a, b) => {
                values
                    .entry(line.name.clone())
                    .or_default()
                    .push(Operation::MIDPOINT(a.clone(), b.clone()));
                values
                    .entry(b.clone())
                    .or_default()
                    .push(Operation::OFFSHOT(a.clone(), line.name.clone()));
                values
                    .entry(a.clone())
                    .or_default()
                    .push(Operation::OFFSHOT(b, line.name.clone()));
            }
            Instruction::RELATIVE(a, p) => {
                values
                    .entry(line.name.clone())
                    .or_default()
                    .push(Operation::OFFSET(a.clone(), p));
                values
                    .entry(a)
                    .or_default()
                    .push(Operation::OFFSET(line.name, -p));
            }
        }
    }

    dbg!(values.get("X"));
    let mut cached: HashMap<String, IVec2> = HashMap::new();

    while cached.get("X").is_none() {
        dbg!(cached.len(), total_items);
        let prev = cached.len();
        solve_pass(&mut cached, &values);
        let after = cached.len();
        if after == prev {
            dbg!("FAILED");
            dbg!(cached);
            break;
        }
    }

    // let s = solve(&mut cached, &mut HashSet::new(), &values, "SHOVEL");
    // dbg!(s);

    (0, 0)
}

check_result2!(0, 0);
