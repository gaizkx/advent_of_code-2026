use hashbrown::HashMap;
use petgraph::{
    algo::dijkstra,
    graph::{self, UnGraph},
    matrix_graph::NodeIndex,
};

use crate::utils::{exercise_result::ExResult, point::Point};

const P1_REAL_COORDS: Point<i32> = Point { x: 47, y: 30 };
const P2_REAL_COORDS: Point<i32> = Point { x: 29, y: 59 };
const P3_REAL_COORDS: Point<i32> = Point { x: 56, y: 35 };

pub fn solve(input: &str) -> ExResult<String> {
    let input: Vec<(u32, u32)> = input
        .lines()
        .map(|l| {
            let data: Vec<&str> = l.trim().split('-').collect();

            let a: u32 = data[0].parse().unwrap();
            data[1]
                .split(',')
                .map(|n| n.parse::<u32>().unwrap())
                .map(|n| (a, n))
                .collect::<Vec<(u32, u32)>>()
        })
        .flatten()
        .collect();

    ExResult {
        part1: format!("{}", solve_part1(&input)),
        part2: format!("{:?}", solve_part2(&input)),
    }
}

fn solve_part1(input: &[(u32, u32)]) -> usize {
    let graph = UnGraph::<usize, ()>::from_edges(input);

    let Some(index) = find_graph_centre_index(&graph) else {
        return 0;
    };

    index.index()
}

fn find_graph_centre_index<N, E>(g: &UnGraph<N, E>) -> Option<NodeIndex<u32>> {
    let mut centre = None;
    let mut min_eccentricity = i32::MAX;

    for node in g
        .node_indices()
        .filter(|&n| g.neighbors(n).next().is_some())
    {
        let res = dijkstra(&g, node, None, |_| 1);

        let eccentricity = *res.values().max().unwrap();

        if eccentricity < min_eccentricity {
            min_eccentricity = eccentricity;
            centre = Some(node);
        }
    }

    centre
}

fn solve_part2(input: &[(u32, u32)]) -> Point<i32> {
    let graph = UnGraph::<usize, ()>::from_edges(input);

    let corners: Vec<graph::NodeIndex> = graph
        .node_indices()
        .filter(|&n| graph.neighbors(n).count() == 2)
        .collect();

    // Asegurar que tenemos cuatro esquinas
    assert_eq!(4, corners.len());

    let a_index = corners[0];
    let a_distances = dijkstra(&graph, a_index, None, |_| 1);

    // Encontrar una esquina adyacente y la distancia hasta ella
    let (&b_index, &side_distance) = corners
        .iter()
        .filter(|node| **node != a_index)
        .map(|node| a_distances.get_key_value(node).unwrap())
        .min_by_key(|(_, distance)| **distance)
        .unwrap();
    let b_distances = dijkstra(&graph, b_index, None, |_| 1);

    // Coordenadas locales de los puntos 1, 2, 3 y 2026
    let p1_lc = calc_coordinates(&a_distances, &b_distances, side_distance, NodeIndex::new(1));
    // let p2_lc = calc_coordinates(&a_distances, &b_distances, side_distance, NodeIndex::new(2));
    // let p3_lc = calc_coordinates(&a_distances, &b_distances, side_distance, NodeIndex::new(3));
    let pt_lc = calc_coordinates(
        &a_distances,
        &b_distances,
        side_distance,
        NodeIndex::new(2026),
    );

    //     // Movimientos reales desde P1 hasta P2 y P3
    //     let rm_12 = P2_REAL_COORDS - P1_REAL_COORDS;
    //     let rm_13 = P3_REAL_COORDS - P1_REAL_COORDS;
    //
    //     // Movimientos locales desde P1 hasta P2 y P3
    //     let lm_12 = p2_lc - p1_lc;
    //     let lm_13 = p3_lc - p1_lc;
    //
    //     println!("{rm_12:?}\t{lm_12:?}");
    //     println!("{rm_13:?}\t{lm_13:?}");

    let traslation = Point { x: -1, y: 1 };

    let pt_rc = (pt_lc - p1_lc) * traslation + P1_REAL_COORDS;

    pt_rc
}

fn calc_coordinates(
    a_distances: &HashMap<NodeIndex<u32>, i32>,
    b_distances: &HashMap<NodeIndex<u32>, i32>,
    side_distance: i32,
    node: NodeIndex<u32>,
) -> Point<i32> {
    // Distancias desde A y B hasta Target
    let &d_at = a_distances.get(&node).unwrap();
    let &d_bt = b_distances.get(&node).unwrap();

    // Posición respecto al punto de origen A
    let y = (d_at + d_bt - side_distance) / 2;
    let x = d_at - y;

    Point { x, y }
}
