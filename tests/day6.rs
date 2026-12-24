use advent_of_code_2026::exercises::day6;

#[test]
fn exercise_example_test() {
    let input = "7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3";

    let result = day6::solve(input);

    assert_eq!(6, result.part1);
}
