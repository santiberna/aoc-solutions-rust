use crate::{check_result2, utility};

fn challenge() -> (usize, usize) {
    let input = utility::input::get_input(2026, 1).unwrap();
    let numbers: Vec<usize> = input.lines().map(|str| str.parse().unwrap()).collect();

    const BOUNDS: usize = 1000;
    let mut frequency = [0usize; BOUNDS];
    for n in numbers {
        frequency[n] += 1;
    }

    let mut pair_array: Vec<(usize, usize)> = frequency
        .into_iter()
        .enumerate()
        .filter(|f| f.1 != 0)
        .collect();

    pair_array.sort_by(|a, b| a.1.cmp(&b.1));
    let len = pair_array.len();

    let first_three = &pair_array[0..3];
    let last_three = &pair_array[len - 3..len];

    (
        last_three.iter().map(|a| a.0).product(),
        first_three.iter().map(|a| a.0).product(),
    )
}

check_result2!(126865256, 22929900);
