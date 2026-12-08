use std::dbg;

use regex::Replacer;

use crate::{check_result2, utility};

fn extend(mut s: Vec<u8>, iter: usize) -> Vec<u8> {
    let substr = &s[iter..iter * 2 + 1];
    s.append(&mut substr.iter().rev().cloned().collect());
    s
}

fn find_sum_sequence(offset: usize) -> (usize, usize) {
    // lhs = 2 * n + 1
    let rhs = 1 + 8 * (offset);
    let lowest_square = rhs.isqrt() + 1;
    let n = lowest_square / 2;
    let seq_off = ((n - 1) * (n)) / 2;
    (n, offset - seq_off)
}

fn find_sum_offset(n: usize, off: usize) -> usize {
    off - (((n) * (n + 1)) / 2)
}

fn calc_sequence(seq: &[u8], offset: usize) -> u8 {
    if offset < seq.len() {
        return seq[offset];
    }

    let (expansion_iter, expansion_offset) = find_sum_sequence(offset - seq.len());
    assert!(expansion_iter > expansion_offset);

    let sample_start = expansion_iter - 1;
    let sample_end = sample_start + expansion_iter;

    let next_offset = sample_end - expansion_offset - 1;
    calc_sequence(seq, next_offset)
}

fn challenge() -> (usize, usize) {
    let sequence = b"hwsvcdtg";
    let start = 1510 - 1;
    let len = 16;
    // let sequence = "abcde";
    // let start = 60;
    // let len = 8;

    let mut pass = sequence.to_vec();
    let mut c = 0;
    while pass.len() < start + len {
        pass = extend(pass, c);
        c += 1;
    }

    let res = String::from_utf8(pass[start..start + len].to_vec()).unwrap();
    dbg!(res);

    // Part 2
    let mut start = 100000000000000 + start;
    let end = start + len;

    let test: Vec<u8> = (start..end).map(|a| calc_sequence(sequence, a)).collect();

    let res2 = String::from_utf8(test).unwrap();
    dbg!(res2);

    (0, 0)
}

check_result2!(0, 0);
