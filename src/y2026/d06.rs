use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{Context as _, Result};

pub fn solve(input: &str) -> Result<(i32, String)> {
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
        let local_x = (d1 + d2 - side_length + 1) / 2;
        let local_y = (d1 - d2 + side_length - 1) / 2;

        if local_x == local_y && local_x == side_length / 2 {
            a = Some(*node);
        }

        if is_special {
            local_coords.insert(*node, (local_x, local_y));
        }
    }

    assert_eq!(local_coords.len(), 4);

    let mut global_coords = HashMap::new();
    if is_sample {
        global_coords.insert(1, (11, 20));
        global_coords.insert(2, (10, 22));
        global_coords.insert(3, (12, 20));
    } else {
        global_coords.insert(1, (47, 30));
        global_coords.insert(2, (29, 59));
        global_coords.insert(3, (56, 35));
    }

    let l1 = local_coords[&1];
    let g1 = global_coords[&1];

    let r2 = (local_coords[&2].0 - l1.0, local_coords[&2].1 - l1.1);
    let r3 = (local_coords[&3].0 - l1.0, local_coords[&3].1 - l1.1);
    let r_search = (
        local_coords[&search_node].0 - l1.0,
        local_coords[&search_node].1 - l1.1,
    );

    let mut b = None;

    for flip in [false, true] {
        let mut r2 = r2;
        let mut r3 = r3;
        let mut r_search = r_search;
        if flip {
            r2 = (r2.1, r2.0);
            r3 = (r3.1, r3.0);
            r_search = (r_search.1, r_search.0);
        }

        for rot in 0..4 {
            let r2 = rotate(r2, rot);
            let r3 = rotate(r3, rot);
            let r_search = rotate(r_search, rot);

            let match_2 = (r2.0 + g1.0, r2.1 + g1.1) == global_coords[&2];
            let match_3 = (r3.0 + g1.0, r3.1 + g1.1) == global_coords[&3];

            if match_2 && match_3 {
                b = Some(format!("{},{}", r_search.0 + g1.0, r_search.1 + g1.1));
                break;
            }
        }
    }

    Ok((a.context("no centre")?, b.context("no rotation match")?))
}

fn rotate(offset: (i32, i32), amount: i32) -> (i32, i32) {
    match amount {
        0 => offset,
        1 => (-offset.1, offset.0),
        2 => (-offset.0, -offset.1),
        3 => (offset.1, -offset.0),
        _ => panic!("invalid rotation"),
    }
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
