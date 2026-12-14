use std::collections::VecDeque;

use anyhow::Result;
use pathfinding::directed::astar::astar;

use crate::{coords::Coords, direction};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Crystal,
    Path,
    Robot,
    Shelter,
}

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Self::Crystal,
            '.' => Self::Path,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => panic!("unknown char {c}"),
        }
    }
}

fn parse(input: &str) -> Vec<Vec<Vec<Tile>>> {
    let mut boards = vec![];

    let mut board = vec![];
    for line in input.lines() {
        if line.trim() == "" {
            boards.push(board);
            board = vec![];
            continue;
        }

        board.push(line.chars().map(Tile::from_char).collect());
    }

    boards.push(board);
    boards
}

fn calculate_bfs_distances(board: &[Vec<Tile>], distances: &mut [Vec<i32>], start: Coords) {
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    while let Some((current_pos, current_dist)) = queue.pop_front() {
        let dist = get_mut(distances, current_pos).unwrap();
        if *dist != -1 {
            continue;
        }
        *dist = current_dist;

        for d in direction::ALL {
            let new_dist = current_dist + 1;
            let new_pos = current_pos + d;

            let Some(tile) = get(board, new_pos) else {
                continue;
            };

            if tile != Tile::Crystal {
                queue.push_back((new_pos, new_dist));
            }
        }
    }
}

pub fn solve(input: &str) -> Result<(i64, i64)> {
    let boards = parse(input);
    let mut a = 1;
    let mut b = 1;

    for board in boards {
        let mut distances: Vec<Vec<i32>> = vec![];
        for row in &board {
            distances.push(vec![-1; row.len()]);
        }

        let mut robots = vec![];
        for (y, row) in board.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let pos = Coords::new(x as i32, y as i32);
                match *tile {
                    Tile::Robot => robots.push(pos),
                    Tile::Shelter => calculate_bfs_distances(&board, &mut distances, pos),
                    _ => {}
                }
            }
        }

        a *= robots
            .iter()
            .map(|robot| get(&distances, *robot).expect("unreachable robot") as i64)
            .sum::<i64>();

        let state = AStarState {
            robots,
            distances: &distances,
            board: &board,
        };

        let solution = astar(
            &state,
            AStarState::next,
            AStarState::min_cost,
            AStarState::is_done,
        )
        .unwrap();

        b *= solution.1 as i64;
    }

    Ok((a, b))
}

#[derive(Eq, Clone)]
struct AStarState<'boards> {
    robots: Vec<Coords>,
    distances: &'boards [Vec<i32>],
    board: &'boards [Vec<Tile>],
}

impl<'boards> std::hash::Hash for AStarState<'boards> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.robots.hash(state);
    }
}

impl<'boards> PartialEq for AStarState<'boards> {
    fn eq(&self, other: &Self) -> bool {
        self.robots == other.robots
    }
}

impl<'boards> AStarState<'boards> {
    fn next(&self) -> impl IntoIterator<Item = (Self, i32)> + use<'boards> {
        direction::ALL.map(|d| {
            let mut robots = self.robots.clone();
            for robot in &mut robots {
                let new_robot = *robot + d;
                if let Some(Tile::Path | Tile::Robot | Tile::Shelter) = get(self.board, new_robot) {
                    // can move in this direction
                    *robot = new_robot
                }
            }

            (
                Self {
                    robots,
                    distances: self.distances,
                    board: self.board,
                },
                1,
            )
        })
    }

    fn min_cost(&self) -> i32 {
        self.robots
            .iter()
            .map(|robot| get(self.distances, *robot).unwrap())
            .max()
            .unwrap()
    }

    fn is_done(&self) -> bool {
        self.min_cost() == 0
    }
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
