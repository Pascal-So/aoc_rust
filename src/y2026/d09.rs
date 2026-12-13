use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

use anyhow::Result;

use crate::{
    coords::Coords,
    direction::{self, Direction},
    union_find::{SetIndex, UnionFind},
};

#[derive(PartialEq, Eq, Clone, Copy, Hash, Debug)]
enum Tile {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Unknown,
    Vertical,
    Horizontal,
    Blocked,
}

#[derive(PartialEq, Eq)]
enum Attachment {
    Yes,
    No,
    Maybe,
}

impl From<bool> for Attachment {
    fn from(value: bool) -> Self {
        if value {
            Attachment::Yes
        } else {
            Attachment::No
        }
    }
}

type Board = Vec<Vec<Tile>>;

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'L' => Self::BottomLeft,
            'J' => Self::BottomRight,
            '.' => Self::Unknown,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            '#' => Self::Blocked,
            _ => panic!("unknown tile '{c}'"),
        }
    }

    fn to_char(self) -> char {
        match self {
            Tile::TopLeft => 'F',
            Tile::TopRight => '7',
            Tile::BottomLeft => 'L',
            Tile::BottomRight => 'J',
            Tile::Unknown => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::Blocked => '#',
        }
    }

    /// Does a trace flow from this tile towards the given direction?
    fn attaches(self, direction: Direction) -> Attachment {
        match self {
            Tile::TopLeft => matches!(direction, Direction::Right | Direction::Down).into(),
            Tile::TopRight => matches!(direction, Direction::Left | Direction::Down).into(),
            Tile::BottomLeft => matches!(direction, Direction::Right | Direction::Up).into(),
            Tile::BottomRight => matches!(direction, Direction::Left | Direction::Up).into(),
            Tile::Unknown => Attachment::Maybe,
            Tile::Vertical => matches!(direction, Direction::Up | Direction::Down).into(),
            Tile::Horizontal => matches!(direction, Direction::Right | Direction::Left).into(),
            Tile::Blocked => Attachment::No,
        }
    }

    fn cost(self) -> i64 {
        match self {
            Tile::TopLeft => 5,
            Tile::TopRight => 7,
            Tile::BottomLeft => 11,
            Tile::BottomRight => 13,
            Tile::Unknown => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::Blocked => 0,
        }
    }

    fn from_directions(a: Direction, b: Direction) -> Self {
        assert_ne!(a, b, "cannot create tile from two equal directions");
        match (a, b) {
            (Direction::Right, Direction::Up) => Self::BottomLeft,
            (Direction::Right, Direction::Left) => Self::Horizontal,
            (Direction::Right, Direction::Down) => Self::TopLeft,
            (Direction::Up, Direction::Left) => Self::BottomRight,
            (Direction::Up, Direction::Down) => Self::Vertical,
            (Direction::Left, Direction::Down) => Self::TopRight,
            _ => Self::from_directions(b, a),
        }
    }
}

fn parse(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| line.chars().map(Tile::from_char).collect())
        .collect()
}

pub fn solve(input: &str) -> Result<(i64, i64)> {
    let mut board = parse(input);

    let mut open = VecDeque::new();

    for (y, row) in board.iter().enumerate() {
        for (x, _) in row.iter().enumerate() {
            open.push_back(Coords::new(x as i32, y as i32));
        }
    }

    while let Some(current) = open.pop_front() {
        if get(&board, current) != Some(Tile::Unknown) {
            continue;
        }

        let [right, up, left, down] = direction::ALL.map(|d| {
            get(&board, current.moved(d)).map_or(Attachment::No, |tile| tile.attaches(d.opposite()))
        });
        let must_go_here = match (up, down, left, right) {
            (Attachment::Yes, Attachment::Yes, _, _) => Some(Tile::Vertical),
            (_, _, Attachment::No, Attachment::No) => Some(Tile::Vertical),
            (_, _, Attachment::Yes, Attachment::Yes) => Some(Tile::Horizontal),
            (Attachment::No, Attachment::No, _, _) => Some(Tile::Horizontal),
            (Attachment::Yes, _, _, Attachment::Yes) => Some(Tile::BottomLeft),
            (_, Attachment::No, Attachment::No, _) => Some(Tile::BottomLeft),
            (Attachment::Yes, _, Attachment::Yes, _) => Some(Tile::BottomRight),
            (_, Attachment::No, _, Attachment::No) => Some(Tile::BottomRight),
            (_, Attachment::Yes, _, Attachment::Yes) => Some(Tile::TopLeft),
            (Attachment::No, _, Attachment::No, _) => Some(Tile::TopLeft),
            (_, Attachment::Yes, Attachment::Yes, _) => Some(Tile::TopRight),
            (Attachment::No, _, _, Attachment::No) => Some(Tile::TopRight),
            _ => None,
        };

        if let Some(must_go_here) = must_go_here {
            *get_mut(&mut board, current).unwrap() = must_go_here;

            for d in direction::ALL {
                open.push_back(current.moved(d));
            }
        }
    }

    print(&board);

    let mut cost = 0;
    for (y, row) in board.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            cost += tile.cost() * position_factor(Coords::new(x as i32, y as i32));
        }
    }

    let mut patches: Vec<Patch> = vec![];
    let mut patch_idxs = HashMap::new();
    for (y, row) in board.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if *tile != Tile::Unknown {
                continue;
            }
            let coord = Coords::new(x as i32, y as i32);
            if patch_idxs.contains_key(&coord) {
                continue;
            }

            let patch_idx = patches.len();

            let mut queue = VecDeque::new();
            queue.push_back(coord);
            let mut patch_endpoints = HashMap::new();
            let mut patch_size = 0;
            while let Some(current) = queue.pop_front() {
                match patch_idxs.entry(current) {
                    Entry::Occupied(_) => continue,
                    Entry::Vacant(entry) => {
                        entry.insert_entry(patch_idx);
                        patch_size += 1;
                    }
                }

                for d in direction::ALL {
                    let moved = current.moved(d);
                    if let Some(t) = get(&board, moved) {
                        if t.attaches(d.opposite()) == Attachment::Yes {
                            patch_endpoints.insert(current, d);
                        } else if t == Tile::Unknown {
                            queue.push_back(moved);
                        }
                    }
                }
            }

            patches.push(Patch {
                endpoints: patch_endpoints,
                nr_tiles: patch_size,
            });
        }
    }

    if patches.is_empty() {
        return Ok((cost, cost));
    }

    assert_eq!(board[0][0], Tile::TopLeft, "I'm lazy");
    let mut paths = PathUnion::new();

    for patch in &patches {
        for (&endpoint, &outgoing) in &patch.endpoints {
            if !paths.has_endpoint(endpoint) {
                let other_endpoint = follow_trace(&board, endpoint.moved(outgoing), outgoing);
                paths.insert_path(endpoint, other_endpoint);
            }
        }
    }

    let patches_done = vec![false; patches.len()];
    let current_patch_idx = start_new_patch(&patches, &patches_done, &paths).unwrap();
    let visited_within_patch = HashSet::new();
    let (start, dir) =
        start_trace_within_patch(&patches, current_patch_idx, &visited_within_patch).unwrap();
    let cost_b = backtracking(
        &board,
        &patches,
        paths,
        current_patch_idx,
        vec![false; patches.len()],
        0,
        visited_within_patch,
        start,
        start,
        dir,
    )
    .expect("no solution found");

    Ok((cost, cost + cost_b))
}

fn position_factor(coord: Coords) -> i64 {
    (1 + coord.x * 1000 + coord.y) as i64
}

fn backtracking(
    board: &Board,
    patches: &[Patch],
    paths: PathUnion,
    current_patch_idx: usize,
    patches_done: Vec<bool>,
    nr_patches_done: usize,
    mut visited_within_patch: HashSet<Coords>,
    position: Coords,
    current_start: Coords,
    previous_direction: Direction,
) -> Option<i64> {
    let patch = &patches[current_patch_idx];
    visited_within_patch.insert(position);

    for d in direction::ALL {
        let mut next = position + d;
        if visited_within_patch.contains(&next) || get(board, next) != Some(Tile::Unknown) {
            continue;
        }

        let mut current_tile_cost = Tile::from_directions(previous_direction.opposite(), d).cost()
            * position_factor(position);
        let mut current_start = current_start;
        let mut previous_direction = d;
        let mut paths = paths.clone();
        let mut patches_done = patches_done.clone();
        let mut nr_patches_done = nr_patches_done;
        let mut visited_within_patch = visited_within_patch.clone();
        let mut current_patch_idx = current_patch_idx;

        // check if we're terminating the trace here
        if let Some(&outgoing) = patch.endpoints.get(&next) {
            visited_within_patch.insert(next);
            let finished_patch = visited_within_patch.len() == patch.nr_tiles;

            let next_tile_cost =
                Tile::from_directions(d.opposite(), outgoing).cost() * position_factor(next);

            // terminate the trace
            let closes_loop = paths.other_end(current_start) == Some(next);
            if closes_loop {
                if paths.nr_paths() == 1 && finished_patch {
                    // found the solution
                    return Some(current_tile_cost + next_tile_cost);
                } else {
                    // Not a valid solution, we're creating a loop while not
                    // everything is connected yet.
                    continue;
                }
            }

            paths.insert_path(current_start, next);

            if finished_patch {
                patches_done[current_patch_idx] = true;
                nr_patches_done += 1;

                current_patch_idx = match start_new_patch(patches, &patches_done, &paths) {
                    Some(idx) => idx,
                    None => continue,
                };
                visited_within_patch = HashSet::new();
            }

            let Some((start, dir)) =
                start_trace_within_patch(patches, current_patch_idx, &visited_within_patch)
            else {
                // no more endpoints available in patch but the patch is not yet completely filled in
                continue;
            };

            current_tile_cost += next_tile_cost;
            previous_direction = dir;
            current_start = start;
            next = start;
        }

        if let Some(cost) = backtracking(
            board,
            patches,
            paths.clone(),
            current_patch_idx,
            patches_done.clone(),
            nr_patches_done,
            visited_within_patch.clone(),
            next,
            current_start,
            previous_direction,
        ) {
            return Some(cost + current_tile_cost);
        }
    }

    None
}

fn start_new_patch(patches: &[Patch], patches_done: &[bool], paths: &PathUnion) -> Option<usize> {
    let mut best_score = 0;
    let mut best = None;
    for (i, done) in patches_done.iter().enumerate() {
        if *done {
            continue;
        }

        let paths: HashSet<_> = patches[i]
            .endpoints
            .keys()
            .filter_map(|pos| paths.endpoint_pair(*pos))
            .collect();

        let score = paths.len();
        if score == 3 {
            // Score 3 means that we connect to one loop and two independent
            // paths, which means we can solve it without ambiguity.
            return Some(i);
        }
        if score > best_score {
            best_score = score;
            best = Some(i);
        }
    }

    best
}

/// Returns the new start position within the patch and the incoming direction
/// into the patch
fn start_trace_within_patch(
    patches: &[Patch],
    current_patch_idx: usize,
    visited_within_patch: &HashSet<Coords>,
) -> Option<(Coords, Direction)> {
    let patch = &patches[current_patch_idx];
    patch
        .endpoints
        .iter()
        .find(|ep| !visited_within_patch.contains(ep.0))
        .map(|ep| (*ep.0, ep.1.opposite()))
}

fn follow_trace(board: &Board, start: Coords, mut previous_dir: Direction) -> Coords {
    let mut current = start;
    loop {
        let tile = get(board, current).unwrap();
        if tile == Tile::Unknown {
            return current;
        }

        let mut next_dir = None;
        for d in direction::ALL {
            if tile.attaches(d) == Attachment::Yes && d != previous_dir.opposite() {
                next_dir = Some(d);
                break;
            }
        }
        previous_dir = next_dir.unwrap();
        current += previous_dir;
    }
}

/// Union Find data structure specialized for non-branching graphs
#[derive(Clone, Debug)]
struct PathUnion {
    uf: UnionFind<[Coords; 2]>,
    idx: HashMap<Coords, SetIndex>,
}

impl PathUnion {
    pub fn new() -> Self {
        Self {
            uf: UnionFind::new(),
            idx: HashMap::new(),
        }
    }

    /// Does the data structure contain a path with this endpoint?
    pub fn has_endpoint(&self, coord: Coords) -> bool {
        self.idx.contains_key(&coord)
    }

    /// Add a new path.
    pub fn insert_path(&mut self, a: Coords, b: Coords) {
        assert_ne!(a, b);
        let idx_a = self.idx.get(&a).copied();
        let idx_b = self.idx.get(&b).copied();

        if idx_a.is_none() && idx_b.is_none() {
            let idx = self.uf.new_set([a, b]);
            self.idx.insert(a, idx);
            self.idx.insert(b, idx);
            return;
        }

        let idx_a = idx_a.unwrap_or_else(|| self.uf.new_set([a, a]));
        let idx_b = idx_b.unwrap_or_else(|| self.uf.new_set([b, b]));

        let other_a = self.other_end(a).unwrap();
        let other_b = self.other_end(b).unwrap();

        self.idx.remove(&a);
        self.idx.remove(&b);

        let idx = self
            .uf
            .merge_with(idx_a, idx_b, move |_, _| [other_a, other_b])
            .0;
        self.idx.insert(other_a, idx);
        self.idx.insert(other_b, idx);
    }

    /// Get the pair of endpoints making up this path, if the given point is
    /// one of the endpoints.
    pub fn endpoint_pair(&self, a: Coords) -> Option<[Coords; 2]> {
        let idx = *self.idx.get(&a)?;
        let pair = *self.uf.get(idx);
        Some(pair)
    }

    /// If there is a path in the set with this endpoint, return the other
    /// endpoint of the path.
    pub fn other_end(&self, a: Coords) -> Option<Coords> {
        let pair = self.endpoint_pair(a)?;

        if pair[0] == a {
            Some(pair[1])
        } else {
            Some(pair[0])
        }
    }

    pub fn nr_paths(&self) -> usize {
        self.uf.len()
    }
}

struct Patch {
    /// towards which direction does this endpoint leave the patch?
    endpoints: HashMap<Coords, Direction>,
    nr_tiles: usize,
}

fn get<T>(board: &[Vec<T>], coord: Coords) -> Option<T>
where
    T: Copy,
{
    board
        .get(coord.y as usize)
        .and_then(|row| row.get(coord.x as usize).copied())
}

fn get_mut<T>(board: &mut [Vec<T>], coord: Coords) -> Option<&mut T>
where
    T: Copy,
{
    board
        .get_mut(coord.y as usize)
        .and_then(|row| row.get_mut(coord.x as usize))
}

fn print(board: &Board) {
    for row in board {
        for tile in row {
            print!("{}", tile.to_char());
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal() {
        assert_eq!(solve("....\n....").unwrap(), (60060, 78078));
    }

    #[test]
    fn merge_paths() {
        let mut paths = PathUnion::new();
        let a = Coords::new(0, 0);
        let b = Coords::new(0, 1);
        let c = Coords::new(1, 0);
        let d = Coords::new(1, 1);
        paths.insert_path(a, b);
        paths.insert_path(c, d);
        assert_eq!(paths.nr_paths(), 2);
        assert_eq!(paths.other_end(a), Some(b));
        assert_eq!(paths.other_end(c), Some(d));

        paths.insert_path(a, c);
        assert_eq!(paths.nr_paths(), 1);
        assert_eq!(paths.other_end(a), None);
        assert_eq!(paths.other_end(c), None);
        assert_eq!(paths.other_end(b), Some(d));
    }
}
