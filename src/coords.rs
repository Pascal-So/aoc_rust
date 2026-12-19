use std::{
    fmt::Display,
    ops::{Add, AddAssign, Div, Mul, Neg, Sub},
    str::FromStr,
};

use anyhow::Context as _;

use crate::direction::Direction;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub struct Coords<T = i32> {
    pub x: T,
    pub y: T,
}

impl<T: Number> Add for Coords<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl<T: Number> Add for &Coords<T> {
    type Output = Coords<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Coords {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl<T: Number> Add<&Coords<T>> for Coords<T> {
    type Output = Self;

    fn add(self, rhs: &Coords<T>) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Number> Add<Direction> for Coords<T> {
    type Output = Self;

    fn add(self, rhs: Direction) -> Self::Output {
        self.moved(rhs)
    }
}

impl<T: Number> AddAssign<Direction> for Coords<T> {
    fn add_assign(&mut self, rhs: Direction) {
        *self = *self + rhs;
    }
}

impl<T: Number> Sub for Coords<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: Number> Sub<&Coords<T>> for Coords<T> {
    type Output = Self;

    fn sub(self, rhs: &Coords<T>) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: Number> Mul<T> for Coords<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl<T: Number> Div<T> for Coords<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl<T: Display> Display for Coords<T> {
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

impl<T> Coords<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Number> Coords<T> {
    pub fn zero() -> Self {
        Self {
            x: T::zero(),
            y: T::zero(),
        }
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
}

impl<T: Number> Coords<T> {
    pub fn moved(self, direction: Direction) -> Self {
        self + Self::from(direction)
    }

    pub fn manhattan(self) -> T {
        self.x.abs() + self.y.abs()
    }
}

impl<T: Number> From<Direction> for Coords<T> {
    fn from(dir: Direction) -> Self {
        match dir {
            Direction::Right => Coords::new(T::one(), T::zero()),
            Direction::Up => Coords::new(T::zero(), -T::one()),
            Direction::Left => Coords::new(-T::one(), T::zero()),
            Direction::Down => Coords::new(T::zero(), T::one()),
        }
    }
}

pub trait Number:
    Neg<Output = Self>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Copy
    + Sized
{
    fn zero() -> Self;
    fn one() -> Self;
    fn abs(self) -> Self;
    fn usize(self) -> usize;
}

impl Number for i32 {
    fn zero() -> Self {
        0
    }

    fn one() -> Self {
        1
    }

    fn abs(self) -> Self {
        self.abs()
    }

    fn usize(self) -> usize {
        self as usize
    }
}

impl Number for i64 {
    fn zero() -> Self {
        0
    }

    fn one() -> Self {
        1
    }

    fn abs(self) -> Self {
        self.abs()
    }

    fn usize(self) -> usize {
        self as usize
    }
}
