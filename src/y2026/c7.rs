use core::panic;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::{format, print, writeln};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    dbg,
    fs::File,
    println,
    rc::Rc,
    str::FromStr,
    vec,
};
use std::write;
use crate::{
    check_result2,
    utility::{self, directions::IVec2},
};
use lazy_static::lazy_static;
use num::integer::lcm;
use num::{Integer, Zero};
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

#[derive(Clone, Debug, PartialEq, Eq)]
struct Equation
{
    lhs: Vec<i64>,
    rhs: IVec2,
}

impl Equation {
    fn sub(&self, other: &Self) -> Self
    {
        assert!(self.lhs.len() == other.lhs.len());
        let lhs = self.lhs.iter().zip(other.lhs.iter()).map(|(a, b)| a - b).collect();
        let rhs = self.rhs - other.rhs;
        Equation { lhs, rhs }
    }

    fn mul(&self, scale: i64) -> Self
    {
        assert!(scale != 0);
        let lhs = self.lhs.iter().map(|a| a * scale).collect();
        let rhs = self.rhs * scale;
        Equation { lhs, rhs }
    }
}

// fn find_trivials(equations: &[Equation]) -> Vec<(usize, IVec2)>
// {
//     equations.iter().filter_map(|e|
//     {
//         let mut iter = e.lhs.iter().enumerate().filter(|(_, x)| **x != 0);
//         let next = iter.next();
//         let next2 = iter.next();
//         if next.is_some() && next2.is_none()
//         {
//             let trivial = next.unwrap();

//             assert!(e.rhs.x % trivial.1 == 0);
//             assert!(e.rhs.y % trivial.1 == 0);

//             let rhs = IVec2::new(e.rhs.x / trivial.1,e.rhs.y / trivial.1);
//             Some((trivial.0, rhs))
//         }
//         else {
//             None
//         }
//     }).collect()
// }

// fn add_solution(v: &mut Vec<Option<IVec2>>, sol: (usize, IVec2))
// {
//     let option = v.get_mut(sol.0).unwrap();
//     assert!(option.is_none());
//     *option = Some(sol.1);
// }

// fn substitute(equations: &mut Vec<Equation>, sol: (usize, IVec2))
// {
//     for eq in equations.iter_mut()
//     {
//         let factor = eq.lhs[sol.0];
//         eq.lhs[sol.0] = 0;
//         eq.rhs -= sol.1 * factor;
//     }
// }

fn simplify(equations: Vec<Equation>) -> Vec<Equation>
{
    equations.iter().filter(|e|
    {
        let any_scale = e.lhs.iter().any(|v| *v != 0);
        if (any_scale == false && e.rhs != IVec2::new(0, 0))
        {
            dbg!(&e);
            panic!();
        }
        any_scale
    }).cloned().collect()
}

// fn trivial_solve_loop(solutions: &mut Vec<Option<IVec2>>, mut equations: Vec<Equation>) -> Vec<Equation>
// {
//     while equations.len() > 0 {
//         let mut trivials = find_trivials(&equations);
//         if (trivials.len() == 0)
//         {
//             break;
//         }

//         for trivial in trivials
//         {
//             substitute(&mut equations, trivial);
//             add_solution(solutions, trivial);
//         }
//         equations = simplify(equations);
//     }
//     return equations;
// }

fn print_eq(eq: &Equation, names: &HashMap<usize, String>) -> String
{
    let coefficients: Vec<(i64, String)> = eq.lhs.iter().enumerate().filter_map(|(i, x)|
        if *x != 0
        {
            Some((*x, names.get(&i).unwrap().clone()))
        }
        else
        {
            None
        }
    ).collect();

    if coefficients.len() == 0
    {
        return "0 = 0".to_string();
    }

    let first = &coefficients[0];
    let mut out = format!("({} * \"{}\")", first.0, first.1);
    for (s, x) in &coefficients[1..coefficients.len()]
    {
        out += &format!(" + ({} * \"{}\")", s, x);
    }
    out += &format!(" = ({}, {})", eq.rhs.x, eq.rhs.y);
    out
}

fn leading_term(eq: &Equation) -> Option<usize>
{
    eq.lhs.iter().position(|&v| v != 0)
}

fn mul_simplify(eq: Equation) -> Equation
{
    let g = eq.lhs.iter().copied()
        .chain([eq.rhs.x as i64, eq.rhs.y as i64])
        .fold(0, |a, b| a.gcd(&b)); // gcd(0, x) = |x|

    if g <= 1 { return eq; }

    let lhs = eq.lhs.iter().map(|v| v / g).collect();
    let rhs = IVec2::new(eq.rhs.x / g, eq.rhs.y / g);

    let out = Equation { lhs, rhs };
    let lead = leading_term(&out).unwrap();

    if out.lhs[lead] < 0
    {
        out.mul(-1)
    }
    else {
        out
    }
}

fn substitute(pivot: &Equation, expr: &Equation) -> Equation
{
    let lead = leading_term(pivot).unwrap();

    let s1 = pivot.lhs[lead];
    let s2 = expr.lhs[lead];

    if s2 == 0
    {
        pivot.clone()
    }
    else
    {
        let s = lcm(s1, s2);
    
        let scaled_pivot = pivot.mul(s / s1);
        let scaled_expr = expr.mul(s / s2);
    
        mul_simplify(scaled_expr.sub(&scaled_pivot))
    }
}

fn to_echelon(mut eqs: Vec<Equation>) -> Vec<Equation> {
    let mut out = Vec::new();
    loop {
        eqs = simplify(eqs);
        let Some(i) = (0..eqs.len()).min_by_key(|&i| leading_term(&eqs[i])) else { break };
        let pivot = eqs.swap_remove(i);
        let var = leading_term(&pivot).unwrap();
        let s1 = pivot.lhs[var];

        for eq in eqs.iter_mut().filter(|e| e.lhs[var] != 0) {
            let s = s1.lcm(&eq.lhs[var]);
            *eq = mul_simplify(eq.mul(s / eq.lhs[var]).sub(&pivot.mul(s / s1)));
        }
        out.push(pivot);
    }
    out
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 7).unwrap();

//     let input =
// r"A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B";

    let parsed: Vec<Item> = input
        .trim()
        .lines()
        .map(|str| parse_item(str).unwrap())
        .collect();

    let mut variables = BTreeSet::new();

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

    let back_vars = variables.iter().map(|(a, b)| (b.clone(), a.clone())).collect::<HashMap<usize, String>>();

    // coefficients
    let num_variables = variables.len();
    let mut equations = Vec::new();

    for item in parsed {
        match item.op {
            Instruction::AT(a) => {
                let mut row = vec![0; num_variables];
                let index = *variables.get(&item.name).unwrap();
                row[index] = 1;

                equations.push(Equation { lhs: row, rhs: a });
            }
            Instruction::RELATIVE(b, c) => {
                let mut row = vec![0; num_variables];
                let a_index = *variables.get(&item.name).unwrap();
                let b_index = *variables.get(&b).unwrap();

                row[a_index] = 1;
                row[b_index] = -1;

                equations.push(Equation { lhs: row, rhs: c });
            }
            Instruction::BETWEEN(a, b) => {
                let mut row = vec![0; num_variables];
                let c_index = *variables.get(&item.name).unwrap();
                let a_index = *variables.get(&a).unwrap();
                let b_index = *variables.get(&b).unwrap();

                row[c_index] = -2;
                row[a_index] = 1;
                row[b_index] = 1;

                equations.push(Equation { lhs: row, rhs: IVec2::new(0, 0) });
            }
        }
    }

    equations = to_echelon(equations);
    let mut solved = Vec::new();

    while let Some(last) = equations.pop()
    {
        for i in 0..equations.len()
        {
            equations[i] = substitute(&last, &equations[i]);
        }
        solved.push(last);
        equations = to_echelon(equations);
    }

    let mut output = File::create("output.txt").unwrap();

    for eq in &solved
    {
        writeln!(output, "{}", &print_eq(eq, &back_vars));
    }

    for eq in &equations
    {
        writeln!(output, "{}", &print_eq(eq, &back_vars));
    }

    (0, 0)
}

check_result2!(0, 0);
