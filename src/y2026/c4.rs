use std::dbg;

use crate::{check_result2, utility};

fn unequal_comp(a: &[u8], b: &[u8]) -> bool {
    (0..a.len()).map(|i| a[i] == b[i]).all(|x| x)
}

fn find_repeat_sequence(seq: &[u8]) -> usize {
    for i in 1..seq.len() {
        if seq.chunks(i).all(|chunk| unequal_comp(chunk, &seq[0..i])) {
            return i;
        }
    }
    return seq.len();
}

fn find_lowest_repeat_with_wildcard(seq: &[u8]) -> usize {
    let mut index = seq.len();

    for i in 0..seq.len() {
        if seq[i] == b'?' {
            index = i;
            break;
        }
    }

    if index != seq.len() {
        let colours = b"roygbv";
        let mut lowest = seq.len();
        for b in colours {
            let mut clone = seq.to_vec();
            clone[index] = *b;
            //dbg!(&clone);
            lowest = lowest.min(find_lowest_repeat_with_wildcard(&clone));
        }
        return lowest;
    } else {
        find_repeat_sequence(seq)
    }
}

fn count_part1(seq: &[u8]) -> usize {
    if seq.iter().all(|c| *c == b'?') {
        return 1;
    } else if seq.iter().any(|c| *c != b'?') {
        return find_lowest_repeat_with_wildcard(seq);
    } else {
        return find_repeat_sequence(seq);
    }
}

pub struct Flags {}
impl Flags {
    const R: u32 = 0b00000001;
    const O: u32 = 0b00000010;
    const Y: u32 = 0b00000100;
    const G: u32 = 0b00001000;
    const B: u32 = 0b00010000;
    const V: u32 = 0b00100000;
    const ALL: u32 = Self::R | Self::O | Self::Y | Self::G | Self::B | Self::V;
}

fn byte_to_flag(v: &u8) -> u32 {
    match v {
        b'r' => Flags::R,
        b'o' => Flags::O,
        b'y' => Flags::Y,
        b'g' => Flags::G,
        b'b' => Flags::B,
        b'v' => Flags::V,
        b'?' => Flags::ALL,
        _ => panic!(),
    }
}

fn count_part2(seq: &[u8]) -> usize {
    let entire_seq: Vec<u32> = seq.iter().map(byte_to_flag).collect();

    'outerLoop: for i in 1..entire_seq.len() {
        let matched = &entire_seq[0..i];
        let mut possibilities: Vec<u32> = matched.to_vec();

        for chunk in entire_seq.chunks(i) {
            for (i, c) in chunk.iter().enumerate() {
                possibilities[i] = possibilities[i] & c;
                if possibilities[i] == 0 {
                    continue 'outerLoop;
                }
            }
        }

        return i;
    }
    return seq.len();
}

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 4).unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let mut count = 0;

    for (i, s) in lines.iter().enumerate() {
        dbg!((i, lines.len()));
        count += count_part2(s.as_bytes());
    }

    let full = lines.join("");
    (count, count_part2(full.as_bytes()))
}

check_result2!(7862, 0);
