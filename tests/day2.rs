use advent_of_code_2026::exercises::day2::{calc_robot_linear_distance, rearrange_robot_program};

#[test]
pub fn example_programs_test() {
    assert_eq!(11_usize, calc_robot_linear_distance("roygbv"));
    assert_eq!(30_usize, calc_robot_linear_distance("vbgyor"));
    assert_eq!(35_usize, calc_robot_linear_distance("vvvvvv"));
}

#[test]
fn rearrange_programs_test() {
    let first = rearrange_robot_program("vrvbvg");
    assert_eq!("rvvvbg", &first);
    assert_eq!(33_usize, calc_robot_linear_distance(&first));

    let second = rearrange_robot_program("groovyyoyo");
    assert_eq!(55_usize, calc_robot_linear_distance(&second));

    let third = rearrange_robot_program("roygbvroygbvroygbv");
    assert_eq!(103_usize, calc_robot_linear_distance(&third));
}
