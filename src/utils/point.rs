use std::ops::{Add, Mul, Sub};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Point<T = usize> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    pub fn invert(self) -> Self {
        Point {
            x: self.y,
            y: self.x,
        }
    }
}

impl<T: Mul<Output = T>> Mul for Point<T> {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        Point {
            x: self.x * other.x,
            y: self.y * other.y,
        }
    }
}

impl Point<usize> {
    // Convierte el punto en un index gracias al `width`
    pub fn as_index(&self, width: usize) -> usize {
        self.x + self.y * width
    }
}

impl<T: Add<Output = T>> Add for Point<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl<T: Sub<Output = T>> Sub for Point<T> {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}
