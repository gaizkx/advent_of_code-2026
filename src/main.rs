use std::path::Path;

use advent_of_code_2026::{day1, day2, day3};

fn run_day1() {
    let day1_file = Path::new("./inputs/day1.txt");
    if !day1_file.exists() {
        eprintln!("ERROR: {} does not exist, could not run Day 1", day1_file.to_str().unwrap_or("FILE"));
        return;
    }

    println!("=== DAY 1 ===");

    let ids: Vec<usize> = std::fs::read_to_string(day1_file).unwrap()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    let common = day1::analise_id_list(&ids, 3);
    println!("[PART 1] Result is: {}", common.0);
    println!("[PART 2] Result is: {}", common.1);
}

fn run_day2() {
    let day2_file = Path::new("./inputs/day2.txt");
    if !day2_file.exists() {
        eprintln!("ERROR: {} does not exist, could not run Day 2", day2_file.to_str().unwrap_or("FILE"));
        return;
    }

    println!("=== DAY 2 ===");
    let robot_program = std::fs::read_to_string(day2_file).unwrap()
        .to_string();

    let distance = day2::calc_robot_linear_distance(robot_program.trim());
    println!("[PART 1] Result is: {}", distance);

    let rearranged = day2::rearrange_robot_program(robot_program.trim());
    let distance = day2::calc_robot_linear_distance(&rearranged);
    println!("[PART 2] Result is: {}", distance);
}

fn run_day3() {
    let day2_file = Path::new("./inputs/day3.txt");
    if !day2_file.exists() {
        eprintln!("ERROR: {} does not exist, could not run Day 3", day2_file.to_str().unwrap_or("FILE"));
        return;
    }

    println!("=== DAY 3 ===");
    let mut map = std::fs::read_to_string(day2_file).unwrap()
        .to_string();

    let height = map.lines().count();
    let width = map.lines().nth(0).unwrap().trim().len();

    // Eliminar los saltos de línea
    map.retain(|c| !c.is_whitespace());

    let squares = day3::count_squares(&map, width, height);
    println!("[PART 1] Result is: {}", squares);
    let squares_rotated = day3::count_rotated_squares(&map, width, height);
    println!("[PART 2] Result is: {}", squares_rotated);
}

fn main() {
    println!("Hello, Advent of Code!");

    run_day1();
    run_day2();
    run_day3();
}
