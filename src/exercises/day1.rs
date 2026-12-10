use std::collections::HashMap;

use crate::utils::exercise_result::ExResult;

pub fn solve(input: &str) -> ExResult<usize> {
    let ids: Vec<usize> = input.lines()
        .map(|line| line.parse().unwrap())
        .collect();

    let (part1, part2) = analise_id_list(&ids, 3);

    ExResult { part1, part2 }
}

// Devuelve una tupla con la multiplicación de los valores más comunes en 0,
// y la multiplicación de los valores menos comunes en 1
pub fn analise_id_list(ids: &[usize], count: usize) -> (usize, usize) {
    let mut map: HashMap<usize, usize> = HashMap::new();

    for id in ids {
        *map.entry(*id).or_insert(0) += 1;
    }

    let mut map_as_array: Vec<(usize, usize)> = map.into_iter().collect();
    map_as_array.sort_by_key(|a| a.1);

    let least_common: usize = map_as_array.iter()
        .take(count)
        .map(|(id, _)| id)
        .product();

    let most_common: usize = map_as_array.iter()
        .rev()
        .take(count)
        .map(|(id, _)| id)
        .product();

    (most_common, least_common)
}
