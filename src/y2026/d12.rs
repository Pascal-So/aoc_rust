use std::collections::{HashMap, VecDeque};

use crate::{
    coords::{Coords, Number},
    direction,
};

const MAIN_ROOM: char = 'T';

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<bool>>,
}
impl Room {
    fn new() -> Self {
        Room {
            recursive: vec![],
            mundane: vec![],
        }
    }

    /// Compute the 4-node graph of the mundane pattern for this room.
    fn mundane_graph(&self) -> Graph {
        let half_side_len = self.mundane.len() as i64 / 2;
        let left = Coords::new(0, half_side_len);
        let top = Coords::new(half_side_len, 0);
        let right = Coords::new(half_side_len * 2, half_side_len);
        let bottom = Coords::new(half_side_len, half_side_len * 2);
        let d_left = bfs(&self.mundane, left);
        let d_top = bfs(&self.mundane, top);
        let d_right = bfs(&self.mundane, right);

        let d_lt = get(&d_left, top).unwrap();
        let d_lr = get(&d_left, right).unwrap();
        let d_lb = get(&d_left, bottom).unwrap();
        let d_tr = get(&d_top, right).unwrap();
        let d_tb = get(&d_top, bottom).unwrap();
        let d_rb = get(&d_right, bottom).unwrap();

        let distances = vec![
            vec![0, d_lt, d_lr, d_lb],
            vec![d_lt, 0, d_tr, d_tb],
            vec![d_lr, d_tr, 0, d_rb],
            vec![d_lb, d_tb, d_rb, 0],
        ];
        Graph {
            nodes: vec![left, top, right, bottom],
            distances,
            ignored: vec![false; 4],
        }
    }
}

#[derive(Clone, Debug)]
struct Graph {
    nodes: Vec<Coords<i64>>,
    distances: Vec<Vec<i64>>,
    ignored: Vec<bool>,
}

impl Graph {
    fn floyd_warshall(&mut self) {
        let n = self.len();
        for k in 0..n {
            if self.ignored[k] {
                continue;
            }
            for i in 0..n {
                if self.ignored[i] {
                    continue;
                }
                for j in 0..n {
                    if self.ignored[j] {
                        continue;
                    }

                    let a = self.distances[i][k];
                    let b = self.distances[k][j];
                    if a == -1 || b == -1 {
                        continue;
                    }

                    let c = self.distances[i][j];
                    let sum = a + b;
                    if c == -1 || sum < c {
                        self.distances[i][j] = sum;
                        self.distances[j][i] = sum;
                    }
                }
            }
        }
    }

    fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Add a second graph into the first graph. This does not yet connect nodes
    /// that end up in adjacent positions.
    fn append_shifted(&mut self, other: &Graph, shift: Coords<i64>) {
        let n = self.len();

        self.nodes
            .extend(other.nodes.iter().map(|coord| *coord + shift));
        let total_n = self.nodes.len();

        for row in &mut self.distances {
            row.resize(total_n, -1);
        }
        let mut other_dists = other.distances.iter();
        self.distances.resize_with(total_n, move || {
            let mut new_row = vec![-1; n];
            new_row.extend_from_slice(other_dists.next().unwrap());
            new_row
        });

        self.ignored.resize(total_n, false);
    }

    /// Any interior nodes that don't connect to a neighbouring room are marked
    /// as ignored. Here we also set the distances to 1 for nodes that do have
    /// a neighbour.
    fn discard_unused_after_assembly(&mut self, side_length: i64) {
        self.ignored.fill(true);
        'outer: for (i, &pos_a) in self.nodes.iter().enumerate() {
            if pos_a.x == 0
                || pos_a.y == 0
                || pos_a.x == side_length - 1
                || pos_a.y == side_length - 1
            {
                // node is on the outer border
                self.ignored[i] = false;
                continue;
            }

            // Node is on the interior, search for neighbours and mark as used
            // if we find one.
            for (j, &pos_b) in self.nodes.iter().enumerate().take(i) {
                if (pos_a - pos_b).manhattan() == 1 {
                    self.distances[i][j] = 1;
                    self.distances[j][i] = 1;
                    self.ignored[i] = false;
                    self.ignored[j] = false;
                    continue 'outer;
                }
            }
        }
    }

    /// Assuming that floyd-warshall has been executed, discard the nodes on the
    /// interior as well as the nodes that don't have a connection to any other
    /// outer node.
    fn compact_after_floyd_warshall(&self, side_length: i64) -> Graph {
        // nodes on the outer edge
        let mut outer_nodes = vec![];

        for i in 0..self.len() {
            if self.ignored[i] {
                continue;
            }

            let pos = self.nodes[i];
            let is_outer =
                pos.x == 0 || pos.y == 0 || pos.x == side_length - 1 || pos.y == side_length - 1;

            if !is_outer {
                continue;
            }

            outer_nodes.push((pos, i));
        }

        let idxs: Vec<_> = outer_nodes.iter().map(|n| n.1).collect();
        outer_nodes.retain(|&(_, i)| idxs.iter().any(|&j| self.distances[i][j] > 0));

        let mut distances = vec![];
        let new_n = outer_nodes.len();
        distances.resize_with(new_n, || vec![-1; new_n]);

        for i in 0..new_n {
            let old_i = outer_nodes[i].1;

            distances[i][i] = 0;
            for j in 0..i {
                let old_j = outer_nodes[j].1;
                let dist = self.distances[old_i][old_j];
                distances[i][j] = dist;
                distances[j][i] = dist;
            }
        }

        Graph {
            nodes: outer_nodes.iter().map(|n| n.0).collect(),
            distances,
            ignored: vec![false; new_n],
        }
    }

    /// Shortest path between any node on the left edge and any node on the
    /// right edge, if one exists.
    fn shortest_left_to_right(&self, side_length: i64) -> Option<i64> {
        let mut lefts = vec![];
        let mut rights = vec![];
        for (idx, node) in self.nodes.iter().enumerate() {
            if node.x == 0 {
                lefts.push(idx);
            } else if node.x == side_length - 1 {
                rights.push(idx);
            }
        }

        let mut min_dist = i64::MAX;
        for &left in &lefts {
            for &right in &rights {
                let dist = self.distances[left][right];
                if dist > 0 && dist < min_dist {
                    min_dist = dist;
                }
            }
        }

        if min_dist == i64::MAX {
            None
        } else {
            Some(min_dist)
        }
    }
}

fn bfs(mundane: &[Vec<bool>], start: Coords<i64>) -> Vec<Vec<i64>> {
    let mut queue = VecDeque::new();
    queue.push_back((start, Coords::<i64>::new(-1, -1), 0));

    let mut distances: Vec<_> = mundane.iter().map(|line| vec![-1i64; line.len()]).collect();

    while let Some((current_pos, last_pos, current_dist)) = queue.pop_front() {
        *get_mut(&mut distances, current_pos).unwrap() = current_dist;

        for d in direction::ALL {
            let next = current_pos + d;
            if next == last_pos {
                continue;
            }

            if get(mundane, next) == Some(true) {
                queue.push_back((next, current_pos, current_dist + 1));
            }
        }
    }

    distances
}

fn parse_room_title(line: &str) -> char {
    let rest = line.strip_prefix("Room \"").unwrap();
    rest.chars().next().unwrap()
}

fn parse(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();

    let mut current_room = Room::new();
    let mut lines = input.lines();
    let mut room_title = parse_room_title(lines.next().unwrap());

    #[derive(PartialEq, Eq, Clone, Copy, Debug)]
    enum ParserState {
        Title,
        Recursive,
        Mundane,
        Gap,
    }
    impl ParserState {
        fn next(self) -> Self {
            match self {
                ParserState::Title => ParserState::Recursive,
                ParserState::Recursive => ParserState::Mundane,
                ParserState::Mundane => ParserState::Gap,
                ParserState::Gap => ParserState::Title,
            }
        }
    }

    let mut state = ParserState::Title;

    for line in lines {
        if line.is_empty() {
            state = state.next();

            if state == ParserState::Gap {
                rooms.insert(
                    room_title,
                    std::mem::replace(&mut current_room, Room::new()),
                );
            }
            continue;
        }
        match state {
            ParserState::Title => {
                room_title = parse_room_title(line);
            }
            ParserState::Recursive => {
                current_room.recursive.push(line.chars().collect());
            }
            ParserState::Mundane => {
                current_room
                    .mundane
                    .push(line.chars().map(|c| c == '.').collect());
            }
            ParserState::Gap => {}
        }
    }

    if state == ParserState::Mundane {
        rooms.insert(
            room_title,
            std::mem::replace(&mut current_room, Room::new()),
        );
    }

    rooms
}

pub fn solve(input: &str) -> anyhow::Result<(i64, i64)> {
    let rooms = parse(input);

    let mut graphs = HashMap::new();
    for (&name, room) in rooms.iter() {
        let graph = room
            .mundane_graph()
            .compact_after_floyd_warshall(room.recursive.len() as i64);
        graphs.insert(name, graph);
    }

    let side_length_factor = rooms[&MAIN_ROOM].recursive.len() as i64;
    let mut side_length = side_length_factor;

    let mut new_map = HashMap::new();

    for _ in 0..8 {
        for (&name, room) in rooms.iter() {
            let mut assembled = assemble(&graphs, &room.recursive, side_length);
            assembled.floyd_warshall();
            let compacted =
                assembled.compact_after_floyd_warshall(side_length * side_length_factor);
            new_map.insert(name, compacted);
        }
        side_length *= side_length_factor;
        std::mem::swap(&mut graphs, &mut new_map);
        new_map.clear();
    }

    let mut assembled = assemble(&graphs, &rooms[&MAIN_ROOM].recursive, side_length);
    side_length *= side_length_factor;
    assembled.floyd_warshall();

    let min_dist = assembled.shortest_left_to_right(side_length).unwrap();

    Ok((min_dist, 0))
}

/// Combine multiple graphs into a grid.
fn assemble(
    graphs: &HashMap<char, Graph>,
    recursive: &[Vec<char>],
    inner_side_length: i64,
) -> Graph {
    let mut graph = Graph {
        nodes: vec![],
        distances: vec![],
        ignored: vec![],
    };
    for (grid_y, row) in recursive.iter().enumerate() {
        for (grid_x, room_name) in row.iter().enumerate() {
            let shift = Coords::new(grid_x as i64, grid_y as i64) * inner_side_length;
            graph.append_shifted(&graphs[room_name], shift);
        }
    }

    let grid_side_length = recursive.len() as i64;
    graph.discard_unused_after_assembly(inner_side_length * grid_side_length);

    graph
}

fn get<T, N: Number>(board: &[Vec<T>], coord: Coords<N>) -> Option<T>
where
    T: Copy,
{
    board
        .get(coord.y.usize())
        .and_then(|row| row.get(coord.x.usize()).copied())
}

fn get_mut<T, N: Number>(board: &mut [Vec<T>], coord: Coords<N>) -> Option<&mut T>
where
    T: Copy,
{
    board
        .get_mut(coord.y.usize())
        .and_then(|row| row.get_mut(coord.x.usize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_line_combine() {
        let mut graph_a = Graph {
            nodes: vec![Coords::new(0, 2), Coords::new(4, 2)],
            distances: vec![vec![0, 4], vec![4, 0]],
            ignored: vec![false, false],
        };
        let graph_b = graph_a.clone();

        graph_a.append_shifted(&graph_b, Coords::new(5, 0));
        graph_a.discard_unused_after_assembly(10);
        assert!(graph_a.distances.iter().any(|row| row.contains(&1)));
        graph_a.floyd_warshall();
        let graph = graph_a.compact_after_floyd_warshall(10);
        assert_eq!(graph.distances[0][1], 9);
    }

    #[test]
    fn small_assembled() {
        let rooms = parse(include_str!("../../data/y2026/d12_example.txt"));

        let mut graphs = HashMap::new();
        for (&name, room) in rooms.iter() {
            let graph = room
                .mundane_graph()
                .compact_after_floyd_warshall(room.recursive.len() as i64);
            graphs.insert(name, graph);
        }

        let recursive = [vec!['9', '2'], vec!['T', '2']];
        let mut assembled = assemble(&graphs, &recursive, 5);
        assembled.floyd_warshall();
        let assembled = assembled.compact_after_floyd_warshall(5 * 2);
        assert_eq!(assembled.shortest_left_to_right(5 * 2).unwrap(), 16);
    }
}
