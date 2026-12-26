use crate::utils::exercise_result::ExResult;
use crate::utils::point::Point;

const TREE: u8 = b'#';

pub fn solve(map: &str) -> ExResult<usize> {
    let mut map = map.to_owned();

    let height = map.lines().count();
    let width = map.lines().next().unwrap().trim().len();

    // Eliminar los saltos de línea
    map.retain(|c| !c.is_whitespace());

    let part1 = count_squares(&map, width, height);
    let part2 = count_rotated_squares(&map, width, height);

    ExResult { part1, part2 }
}

pub fn count_squares(map: &str, width: usize, height: usize) -> usize {
    let map: Vec<u8> = map.bytes().collect();

    let mut squares = 0;

    for (i, item) in map.iter().enumerate() {
        if *item != TREE {
            continue;
        }

        let x = i % width;
        let y = i / width;

        let max_spacing = (width - x).min(height - y) - 1;

        for spacing in 1..=max_spacing {
            let tr = i + spacing;
            let bl = i + spacing * width;
            let br = i + spacing * (width + 1);

            if map[tr] == TREE && map[bl] == TREE && map[br] == TREE {
                squares += 1;
            }
        }
    }

    squares
}

pub fn count_rotated_squares(map: &str, width: usize, height: usize) -> usize {
    let map: Vec<u8> = map.bytes().collect();

    let mut squares = 0;

    for (i, item) in map.iter().enumerate() {
        if *item != TREE {
            continue;
        }

        let p = Point {
            x: i % width,
            y: i / width,
        };

        let max_h_spacing = (width - p.x).min(height - p.y) - 1;

        for h_spacing in 1..=max_h_spacing {
            let max_v_spacing = p.x.min(height - p.y - h_spacing - 1);

            for v_spacing in 0..=max_v_spacing {
                let step_h = Point {
                    x: h_spacing,
                    y: v_spacing,
                };

                // step_v separado en dos porque Point solo soporta naturales
                let step_v1 = Point { x: 0, y: h_spacing };
                let step_v2 = Point { x: v_spacing, y: 0 };

                let tr = (p + step_h).as_index(width);
                // tomar step_v1 - step_v2 como un único step_v
                let bl = (p + step_v1 - step_v2).as_index(width);
                // tomar step_v1 - step_v2 como un único step_v
                let br = (p + step_h + step_v1 - step_v2).as_index(width);

                if map[tr] == TREE && map[bl] == TREE && map[br] == TREE {
                    squares += 1;
                }
            }
        }
    }

    squares
}
