use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{Context as _, Result};

use crate::coords::Coords;

pub fn solve(input: &str) -> Result<(i32, Coords)> {
    let mut graph = HashMap::<i32, HashSet<i32>>::new();
    for line in input.lines() {
        let Some((node, connections)) = line.trim().split_once('-') else {
            continue;
        };
        graph.insert(
            node.parse().unwrap(),
            connections
                .split(',')
                .map(|c| c.parse::<i32>().unwrap())
                .collect(),
        );
    }

    // symmetrize
    let g2 = graph.clone();
    for (node, connections) in g2 {
        for c in connections {
            graph.entry(c).or_default().insert(node);
        }
    }

    let mut corners = vec![];

    for (node, connections) in &graph {
        if connections.len() == 2 {
            corners.push(*node);
        }
    }

    let side_length = graph.len().isqrt() as i32;

    let distances_first_corner = bfs_distances(&graph, corners[0]);

    let mut second_corner = corners[1];
    if distances_first_corner[&second_corner] > side_length {
        second_corner = corners[2];
    }

    let distances_second_corner = bfs_distances(&graph, second_corner);

    let mut a = None;

    let mut local_coords = HashMap::new();

    let is_sample = graph.len() == 9;
    let search_node = if is_sample { 7 } else { 2026 };

    for node in graph.keys() {
        let is_special = [search_node, 1, 2, 3].contains(node);
        if !is_special && a.is_some() {
            continue;
        }

        let d1 = distances_first_corner[node];
        let d2 = distances_second_corner[node];
        let local = Coords {
            x: (d1 + d2 - side_length + 1) / 2,
            y: (d1 - d2 + side_length - 1) / 2,
        };

        if local.x == local.y && local.x == side_length / 2 {
            a = Some(*node);
        }

        if is_special {
            local_coords.insert(*node, local);
        }
    }

    assert_eq!(local_coords.len(), 4);

    let mut global_coords = HashMap::new();
    if is_sample {
        global_coords.insert(1, Coords { x: 11, y: 20 });
        global_coords.insert(2, Coords { x: 10, y: 22 });
        global_coords.insert(3, Coords { x: 12, y: 20 });
    } else {
        global_coords.insert(1, Coords { x: 47, y: 30 });
        global_coords.insert(2, Coords { x: 29, y: 59 });
        global_coords.insert(3, Coords { x: 56, y: 35 });
    }

    let l1 = local_coords[&1];
    let g1 = global_coords[&1];

    let r2 = local_coords[&2] - l1;
    let r3 = local_coords[&3] - l1;
    let r_search = local_coords[&search_node] - l1;

    let mut b = None;

    for flip in [false, true] {
        let mut r2 = r2;
        let mut r3 = r3;
        let mut r_search = r_search;
        if flip {
            r2 = r2.mirror();
            r3 = r3.mirror();
            r_search = r_search.mirror();
        }

        for rot in 0..4 {
            let r2 = rotate(r2, rot);
            let r3 = rotate(r3, rot);
            let r_search = rotate(r_search, rot);

            let match_2 = r2 + g1 == global_coords[&2];
            let match_3 = r3 + g1 == global_coords[&3];

            if match_2 && match_3 {
                b = Some(r_search + g1);
                break;
            }
        }
    }

    Ok((a.context("no centre")?, b.context("no rotation match")?))
}

fn rotate(mut vec: Coords, amount: i32) -> Coords {
    for _ in 0..amount {
        vec = vec.rotate();
    }
    vec
}

fn bfs_distances(graph: &HashMap<i32, HashSet<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut distances = HashMap::new();

    let mut open = VecDeque::new();
    open.push_back((start, 0));

    while let Some((current, dist)) = open.pop_front() {
        if distances.contains_key(&current) {
            continue;
        }
        distances.insert(current, dist);

        for conn in graph.get(&current).unwrap() {
            open.push_back((*conn, dist + 1));
        }
    }

    distances
}
