use crate::utils::exercise_result::ExResult;

const ALPHABET: &str = "roygbv";
const START: char = 'r';

pub fn solve(robot_program: &str) -> ExResult<usize> {
    let robot_program = robot_program.trim();

    let part1 = calc_robot_linear_distance(robot_program);

    let rearranged = rearrange_robot_program(robot_program);
    let part2 = calc_robot_linear_distance(&rearranged);

    ExResult { part1, part2 }
}

fn distance_between(a: char, b: char) -> usize {
    let ai = ALPHABET.find(a).unwrap();
    let bi = ALPHABET.find(b).unwrap();

    if ai == bi {
        return ALPHABET.len();
    }

    let distance = bi as isize - ai as isize;

    distance.rem_euclid(ALPHABET.len() as isize) as usize
}

pub fn calc_robot_linear_distance(program: &str) -> usize {
    let chars = program.chars();
    let mut from: char = START;

    let mut total: usize = 0;

    for to in chars {
        total += distance_between(from, to);
        from = to;
    }

    total
}

pub fn rearrange_robot_program(program: &str) -> String {
    let mut chars: Vec<char> = program.chars().collect();

    chars.sort_by(|a, b| {
        let ad = distance_between(START, *a);
        let bd = distance_between(START, *b);

        bd.cmp(&ad)
    });

    String::from_iter(chars)
}
