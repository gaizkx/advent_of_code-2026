use std::{collections::HashSet, str::FromStr};

use crate::utils::{exercise_result::ExResult, fancy_microwave::FAButton};

pub fn solve(input: &str) -> ExResult<usize> {
    let Some(buttons): Option<Vec<FAButton>> = input
        .split(' ')
        .filter(|b| !b.trim().is_empty())
        .map(|b| FAButton::from_str(b).ok())
        .collect()
    else {
        panic!("No se ha podido cargar el input");
    };

    ExResult {
        part1: solve_part1(&buttons),
        part2: solve_part2(&buttons),
    }
}

fn solve_part1(buttons: &[FAButton]) -> usize {
    let mut numbers = HashSet::new();

    for b1 in buttons.iter() {
        let b1_num = b1.press(0, false);

        numbers.insert(b1_num);

        for b2 in buttons.iter() {
            let b2_num = b2.press(b1_num, false);

            numbers.insert(b2_num);

            for b3 in buttons.iter() {
                numbers.insert(b3.press(b2_num, false));
            }
        }
    }

    numbers.iter().sum()
}

fn solve_part2(buttons: &[FAButton]) -> usize {
    let mut numbers = HashSet::new();
    let mut to_process = vec![0];

    while let Some(current) = to_process.pop() {
        for b in buttons.iter() {
            let next = b.press(current, true);

            if numbers.insert(next) {
                to_process.push(next);
            }
        }
    }

    numbers.iter().sum()
}
