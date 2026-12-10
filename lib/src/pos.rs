use crate::Direction;
use crate::vector::Vector;
use core::fmt;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Sub, SubAssign};
use std::str::FromStr;

#[derive(Clone, Copy, Hash, Eq, PartialEq, Default, Debug, PartialOrd, Ord)]
pub struct Pos {
    pub x: isize,
    pub y: isize,
}

impl Pos {
    pub fn is_negative(&self) -> bool {
        self.x.is_negative() || self.y.is_negative()
    }

    pub fn is_null(&self) -> bool {
        self.x == 0 && self.y == 0
    }

    pub fn manhattan_distance(&self, to: Pos) -> usize {
        (to.y - self.y).unsigned_abs() + (to.x - self.x).unsigned_abs()
    }

    pub fn mv(self, dir: Direction) -> Self {
        self + dir.into()
    }

    pub fn turn_ccw(&self) -> Pos {
        Pos {
            x: -self.y,
            y: self.x,
        }
    }
}

impl Vector for Pos {
    type Output = Pos;

    fn len(&self) -> f64 {
        ((self.x.pow(2) + self.y.pow(2)) as f64).sqrt().abs()
    }

    fn flatten(&self) -> Self::Output {
        let (mut x, mut y) = (self.x, self.y);
        if x != 0 {
            x /= x.abs();
        }
        if y != 0 {
            y /= y.abs();
        }
        (x, y).into()
    }
}

impl Add for Pos {
    type Output = Pos;

    fn add(self, rhs: Self) -> Self::Output {
        (self.x + rhs.x, self.y + rhs.y).into()
    }
}

impl Sub for Pos {
    type Output = Pos;

    fn sub(self, rhs: Self) -> Self::Output {
        (self.x - rhs.x, self.y - rhs.y).into()
    }
}

impl Div<isize> for Pos {
    type Output = Self;

    fn div(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl AddAssign for Pos {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Pos {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Mul for Pos {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        (self.x * rhs.x, self.y * rhs.y).into()
    }
}

impl MulAssign for Pos {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl<T> From<(T, T)> for Pos
where
    T: Into<isize>,
{
    fn from((x, y): (T, T)) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }
}

impl FromStr for Pos {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x_str, y_str) = s
            .split_once([',', ' ', ';', ':'])
            .ok_or_else(|| "invalid format: missing delimiter".to_string())?;

        let x = x_str
            .parse()
            .map_err(|err| format!("failed parsing x: {err}"))?;
        let y = y_str
            .parse()
            .map_err(|err| format!("failed parsing y: {err}"))?;

        Ok(Self { x, y })
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(x: {}, y: {})", self.x, self.y)
    }
}
