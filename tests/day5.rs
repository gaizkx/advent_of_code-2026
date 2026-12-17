use advent_of_code_2026::exercises::day5::solve;

#[test]
fn solve_example_test() {
    let result = solve("[9] [*9] [/2] [1->9] [oct] [bksp]");

    assert_eq!(4268, result.part1);
    assert_eq!(35332647, result.part2);
}
