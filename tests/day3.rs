use advent_of_code_2026::exercises::day3::{count_rotated_squares, count_squares};

#[test]
fn count_squares_test() {
    assert_eq!(1_usize, count_squares("#...#...............#...#", 5, 5));
    assert_eq!(1_usize, count_squares(".#..#...........#..#.....", 5, 5));
    assert_eq!(1_usize, count_squares("...........##...##.......", 5, 5));
    assert_eq!(1_usize, count_squares("#.###.##.###.##.#.#..##.#", 5, 5));

    assert_eq!(2_usize, count_squares("#..#.##..##.#..#", 4, 4));
    assert_eq!(2_usize, count_squares("#...#.......#.#.....#.#.#", 5, 5));
    assert_eq!(2_usize, count_squares("#...#...........#...#.......#...#...........#...#", 7, 7));
    assert_eq!(2_usize, count_squares(".##...##.#.....#.##...##.", 5, 5));

    assert_eq!(5_usize, count_squares("#.#.#.....#.#.#.....#.#.#", 5, 5));

    assert_eq!(30_usize, count_squares("#########################", 5, 5));
}

#[test]
fn count_rotated_squares_test() {
    assert_eq!(1_usize, count_rotated_squares("#...#...............#...#", 5, 5));
    assert_eq!(1_usize, count_rotated_squares(".#.......#.....#.......#.", 5, 5));
    assert_eq!(1_usize, count_rotated_squares("..#.......#...#.......#..", 5, 5));
    assert_eq!(1_usize, count_rotated_squares("....#.........#...................#.........#....", 7, 7));

    assert_eq!(6_usize, count_rotated_squares("#..#..#..............#..#..#..............#..#..#", 7, 7));
    assert_eq!(6_usize, count_rotated_squares("..#........#...#....#...#...#....#...#........#..", 7, 7));

    assert_eq!(5_usize, count_rotated_squares("#.###.##.###.##.#.#..##.#", 5, 5));

    assert_eq!(196_usize, count_rotated_squares("#################################################", 7, 7));
}
