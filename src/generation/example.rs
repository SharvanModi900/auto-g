//! Example module demonstrating template-based test generation

/// A simple function that adds two numbers
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// A simple function that multiplies two numbers
pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

/// A struct representing a point in 2D space
#[derive(Debug, Clone)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// Create a new point
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// Calculate the distance from the origin
    pub fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(multiply(3, 4), 12);
        assert_eq!(multiply(0, 5), 0);
    }

    #[test]
    fn test_point_creation() {
        let point = Point::new(3.0, 4.0);
        assert_eq!(point.x, 3.0);
        assert_eq!(point.y, 4.0);
    }

    #[test]
    fn test_distance_from_origin() {
        let point = Point::new(3.0, 4.0);
        assert_eq!(point.distance_from_origin(), 5.0);
    }
}
