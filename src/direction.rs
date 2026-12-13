use anyhow::bail;

use crate::coords::Coords;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug, Hash)]
pub enum Direction {
    Right,
    Up,
    Left,
    Down,
}

impl Direction {
    /// Rotate the current direction by 90 degrees counter-clockwise.
    pub fn rotate(self) -> Self {
        match self {
            Direction::Right => Direction::Up,
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
        }
    }

    /// 180 degrees rotated
    pub fn opposite(self) -> Self {
        match self {
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down,
            Direction::Left => Direction::Right,
            Direction::Down => Direction::Up,
        }
    }
}

pub static ALL: [Direction; 4] = [
    Direction::Right,
    Direction::Up,
    Direction::Left,
    Direction::Down,
];

impl TryFrom<Coords> for Direction {
    type Error = anyhow::Error;

    fn try_from(value: Coords) -> Result<Self, Self::Error> {
        for d in ALL {
            if Coords::from(d) == value {
                return Ok(d);
            }
        }
        bail!("Cannot convert {value:?} to a direction")
    }
}
