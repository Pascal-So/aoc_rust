use std::{
    fmt::Display,
    ops::{Add, AddAssign, Div, Mul, Sub},
    str::FromStr,
};

use anyhow::Context as _;

use crate::direction::Direction;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub struct Coords {
    pub x: i32,
    pub y: i32,
}

impl Add for Coords {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Add for &Coords {
    type Output = Coords;

    fn add(self, rhs: Self) -> Self::Output {
        Coords {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Add<&Coords> for Coords {
    type Output = Self;

    fn add(self, rhs: &Coords) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Add<Direction> for Coords {
    type Output = Self;

    fn add(self, rhs: Direction) -> Self::Output {
        self.moved(rhs)
    }
}

impl AddAssign<Direction> for Coords {
    fn add_assign(&mut self, rhs: Direction) {
        *self = *self + rhs;
    }
}

impl Sub for Coords {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Sub<&Coords> for Coords {
    type Output = Self;

    fn sub(self, rhs: &Coords) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul<i32> for Coords {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<i32> for Coords {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl FromStr for Coords {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').context("missing coords delimiter")?;

        Ok(Self {
            x: x.parse().context("parsing x coord")?,
            y: y.parse().context("parsing y coord")?,
        })
    }
}

impl Coords {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn zero() -> Self {
        Self { x: 0, y: 0 }
    }

    pub fn rotate(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn mirror(self) -> Self {
        Self {
            x: -self.x,
            y: self.y,
        }
    }

    pub fn moved(self, direction: Direction) -> Self {
        self + Self::from(direction)
    }
}

impl From<Direction> for Coords {
    fn from(dir: Direction) -> Self {
        match dir {
            Direction::Right => Coords::new(1, 0),
            Direction::Up => Coords::new(0, -1),
            Direction::Left => Coords::new(-1, 0),
            Direction::Down => Coords::new(0, 1),
        }
    }
}
