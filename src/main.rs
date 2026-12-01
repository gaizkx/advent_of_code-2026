use std::path::Path;

use advent_of_code_2026::day1;

fn run_day1_part1() {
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

fn main() {
    println!("Hello, Advent of Code!");

    run_day1_part1();
}
