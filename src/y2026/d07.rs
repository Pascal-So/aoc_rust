use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

use anyhow::{Context as _, Result, bail};
use nalgebra::DMatrix;

use crate::coords::Coords;

const SHOVEL: Node = Node { name: *b"SHOVEL" };
const X: Node = Node { name: *b"X_____" };

#[derive(PartialEq, Eq, Clone)]
enum Location {
    Known(Coords),
    Offset(Node, Coords),
    Between(Node, Node),
}

impl FromStr for Location {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(known) = s.strip_prefix("at ") {
            return Ok(Location::Known(known.trim().parse()?));
        }

        if let Some((offset, reference)) = s.split_once(" from ") {
            let offset: Coords = offset.trim().parse()?;
            let reference = reference.parse().unwrap();
            return Ok(Location::Offset(reference, offset));
        }

        let (a, b) = s
            .strip_prefix("between ")
            .context("location is not one of the three known types")?
            .split_once(" and ")
            .unwrap();

        Ok(Location::Between(a.parse().unwrap(), b.parse().unwrap()))
    }
}

#[derive(Debug, Clone, Copy)]
enum Edge {
    Offset {
        from: Node,
        to: Node,
        offset: Coords,
    },
    Between {
        a: Node,
        b: Node,
        mid: Node,
    },
}

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
struct Node {
    name: [u8; 6],
}

impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node(\"{}\")", str::from_utf8(&self.name).unwrap())
    }
}

impl FromStr for Node {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() > 6 {
            bail!("node name too long! {} > 6", s.len());
        }
        let mut name = [b'_'; 6];
        for (i, b) in s.bytes().enumerate() {
            name[i] = b;
        }
        Ok(Node { name })
    }
}

pub fn solve(input: &str) -> Result<(Coords, Option<Coords>)> {
    let mut known = HashMap::new();
    let mut edges = vec![];
    let mut edge_adjacency = HashMap::<Node, Vec<usize>>::new();

    macro_rules! adj {
        ($node: expr) => {
            edge_adjacency.entry($node).or_default().push(edges.len());
        };
    }

    for line in input.lines() {
        let (node, loc) = line.split_once(" is ").unwrap();
        let node: Node = node.parse().unwrap();
        let loc: Location = loc.parse().unwrap();

        match loc {
            Location::Known(coords) => {
                known.insert(node, coords);
            }
            Location::Offset(from, offset) => {
                adj!(node);
                adj!(from);
                edges.push(Edge::Offset {
                    from,
                    to: node,
                    offset,
                });
            }
            Location::Between(a, b) => {
                adj!(node);
                adj!(a);
                adj!(b);
                edges.push(Edge::Between { a, b, mid: node });
            }
        }
    }

    let mut open: VecDeque<Node> = known.keys().cloned().collect();

    while let Some(current) = open.pop_front() {
        for edge in edge_adjacency.get(&current).map_or(&[][..], Vec::as_slice) {
            let edge = &edges[*edge];
            match edge {
                Edge::Offset { from, to, offset } => {
                    if from == &current {
                        if !known.contains_key(to) {
                            known.insert(*to, known[from] + offset);
                            open.push_back(*to);
                            assert_eq!(known[from] + offset, known[to]);
                        }
                    } else {
                        if !known.contains_key(from) {
                            known.insert(*from, known[to] - offset);
                            open.push_back(*from);
                            assert_eq!(known[from] + offset, known[to]);
                        }
                    }
                }
                Edge::Between { a, b, mid } => {
                    let (is_mid, others) = if a == &current {
                        (false, &[b, mid])
                    } else if b == &current {
                        (false, &[a, mid])
                    } else {
                        (true, &[a, b])
                    };

                    if known.contains_key(others[0]) && !known.contains_key(others[1]) {
                        let new_coord = if is_mid {
                            known[mid] * 2 - known[others[0]]
                        } else {
                            (known[others[0]] + known[&current]) / 2
                        };
                        known.insert(*others[1], new_coord);
                        open.push_back(*others[1]);

                        assert_eq!((known[a] + known[b]) / 2, known[mid]);
                    }
                    if known.contains_key(others[1]) && !known.contains_key(others[0]) {
                        let new_coord = if is_mid {
                            known[mid] * 2 - known[others[1]]
                        } else {
                            known[others[1]] * 2 - known[&current]
                        };
                        known.insert(*others[0], new_coord);
                        open.push_back(*others[0]);
                        assert_eq!((known[a] + known[b]) / 2, known[mid]);
                    }
                }
            }
        }
    }

    let shovel = known[&SHOVEL];
    if !edge_adjacency.contains_key(&X) {
        return Ok((shovel, None));
    }

    let mut backsearch_seen = HashSet::new();
    let mut open = VecDeque::<Node>::new();
    open.push_back(X);
    while let Some(current) = open.pop_front() {
        if backsearch_seen.contains(&current) {
            continue;
        }
        backsearch_seen.insert(current);

        for e in &edge_adjacency[&current] {
            let edge = &edges[*e];
            match edge {
                Edge::Offset { from, to, .. } => {
                    let next = if from == &current { to } else { from };
                    open.push_back(*next);
                }
                Edge::Between { a, b, mid } => {
                    if &current == a {
                        open.push_back(*b);
                        open.push_back(*mid);
                    } else if &current == b {
                        open.push_back(*a);
                        open.push_back(*mid);
                    } else {
                        open.push_back(*a);
                        open.push_back(*b);
                    }
                }
            }
        }
    }
    backsearch_seen.retain(|s| !known.contains_key(s));

    let unknowns: Vec<Node> = backsearch_seen.iter().copied().collect();
    let var_idx: HashMap<Node, usize> = unknowns
        .iter()
        .copied()
        .enumerate()
        .map(|(i, n)| (n, i))
        .collect();

    let used_equations: HashSet<usize> = unknowns
        .iter()
        .flat_map(|node| &edge_adjacency[node])
        .copied()
        .collect();
    dbg!(unknowns.len());
    dbg!(used_equations.len());

    let mut matrix = DMatrix::<f64>::zeros(used_equations.len(), unknowns.len());
    let mut rhs = DMatrix::<f64>::zeros(used_equations.len(), 2);

    for (i, eq) in used_equations.iter().enumerate() {
        let edge = &edges[*eq];
        match edge {
            Edge::Offset { from, to, offset } => {
                matrix[(i, var_idx[from])] = -1.;
                matrix[(i, var_idx[to])] = 1.;
                rhs[(i, 0)] = offset.x as f64;
                rhs[(i, 1)] = offset.y as f64;
            }
            Edge::Between { a, b, mid } => {
                let ia = var_idx.get(a);
                let ib = var_idx.get(b);
                let imid = var_idx.get(mid);

                if let Some(&ia) = ia {
                    matrix[(i, ia)] = 1.;
                } else {
                    let k = known[a];
                    rhs[(i, 0)] = -k.x as f64;
                    rhs[(i, 1)] = -k.y as f64;
                }
                if let Some(&ib) = ib {
                    matrix[(i, ib)] = 1.;
                } else {
                    let k = known[b];
                    rhs[(i, 0)] = -k.x as f64;
                    rhs[(i, 1)] = -k.y as f64;
                }
                if let Some(&imid) = imid {
                    matrix[(i, imid)] = -2.;
                } else {
                    let k = known[mid];
                    rhs[(i, 0)] = 2. * k.x as f64;
                    rhs[(i, 1)] = 2. * k.y as f64;
                }
            }
        }
    }

    let decomp = matrix.svd(true, true);
    let sol = decomp.solve(&rhs, 0.000001).unwrap();
    let idx = var_idx[&X];
    let x = Coords {
        x: sol[(idx, 0)].round() as i32,
        y: sol[(idx, 1)].round() as i32,
    };
    Ok((shovel, Some(x)))
}
