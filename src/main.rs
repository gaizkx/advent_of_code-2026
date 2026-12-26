use std::{fmt::Display, path::Path};

use advent_of_code_2026::exercises::{day1, day2, day3, day4, day5, day6};
use advent_of_code_2026::utils::exercise_result::ExResult;

fn main() {
    println!("Hello, Advent of Code 2026!\n");

    solve_day(1, day1::solve);
    solve_day(2, day2::solve);
    solve_day(3, day3::solve);
    solve_day(4, day4::solve);
    solve_day(5, day5::solve);
    solve_day(6, day6::solve);
}

fn solve_day<T: Display>(day: usize, solver: fn(&str) -> ExResult<T>) {
    println!("=== DAY {day:02} ===");

    let Some(input) = load_input_file(day) else {
        return;
    };

    let result = solver(&input);

    println!("[PART 1] Result is: {}", result.part1);
    println!("[PART 2] Result is: {}", result.part2);
}

fn load_input_file(day: usize) -> Option<String> {
    let path = format!("./inputs/day{day}.txt");
    let path = Path::new(&path);

    let output = std::fs::read_to_string(path).ok();

    if output.is_none() {
        eprintln!(
            "ERROR: {} does not exist, could not run Day {day}",
            path.display()
        );
    }

    output
}
