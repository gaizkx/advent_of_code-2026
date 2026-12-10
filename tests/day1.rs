use advent_of_code_2026::exercises::day1::analise_id_list;

#[test]
fn day1_part1_test() {
    let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
    let ids: Vec<usize> = input.split('\n').map(|v| v.parse().unwrap()).collect();

    let common = analise_id_list(&ids, 3);

    assert_eq!(186276_usize, common.0);
    assert_eq!(193050_usize, common.1);
}
