use petgraph::{algo::dijkstra, graph::{self, UnGraph}, matrix_graph::NodeIndex};

use crate::utils::exercise_result::ExResult;

pub fn solve(input: &str) -> ExResult<usize> {
    let input: Vec<(u32, u32)> = input.lines()
        .map(|l| {
            let data: Vec<&str> = l.trim().split('-').collect();

            let a: u32 = data[0].parse().unwrap();
            data[1].split(',')
                .map(|n| n.parse::<u32>().unwrap())
                .map(|n| (a, n))
                .collect::<Vec<(u32, u32)>>()
        })
        .flatten()
        .collect();

    ExResult{
        part1: 0, //solve_part1(&input),
        part2: solve_part2(&input),
    }
}

fn solve_part1(input: &[(u32, u32)]) -> usize {
    let graph = UnGraph::<usize, ()>::from_edges(input);

   let Some(index) = find_graph_centre_index(&graph) else {
        return 0;
   };

   index.index()
}

fn solve_part2(input: &[(u32, u32)]) -> usize {
    let graph = UnGraph::<usize, ()>::from_edges(input);

    let corners: Vec<graph::NodeIndex> = graph.node_indices()
        .filter(|&n| graph.neighbors(n).count() == 2)
        .collect();

    // Asegurar que es una cuadrícula
    assert_eq!(4, corners.len());

    let a_node_distances = dijkstra(&graph, NodeIndex::new(1), None, |_| 1);
    let b_node_distances = dijkstra(&graph, NodeIndex::new(1), Some(NodeIndex::new(2026)), |_| 1);

    let z_node = NodeIndex::new(2026);
    let b_node = NodeIndex::new(2);

    let az = a_node_distances.get(&z_node).unwrap();
    let bz = b_node_distances.get(&z_node).unwrap();
    let w = a_node_distances.get(&b_node).unwrap();

    let y = (bz - w + az) / 2;
    let x = az - y;

    println!("{},{}", 47 + x, 36 + y);

    // x + y = Z        distancia del origen al nodo que sea desde A
    // (W - x) + y =    distancia al nodo que sea desde B

    // (W - (Z - y)) + y = distancia desde B
    // W - Z + y + y = bz
    // y = (bz - W + Z) / 2

    0
}

fn find_graph_centre_index<N, E>(g: &UnGraph<N, E>) -> Option<NodeIndex<u32>> {
    let mut centre = None;
    let mut min_eccentricity = i32::MAX;

    for node in g.node_indices().filter(|&n| g.neighbors(n).next().is_some()) {
        let res = dijkstra(&g, node, None, |_| 1);

        let eccentricity = *res.values().max().unwrap();

        if eccentricity < min_eccentricity {
            min_eccentricity = eccentricity;
            centre = Some(node);
        }
    }

    centre
}
