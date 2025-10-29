//! Tests for the calculator module

use crate::example::calculator;

#[test]
fn test_add() {
    assert_eq!(calculator::add(2, 3), 5);
}

#[test]
fn test_subtract() {
    assert_eq!(calculator::subtract(5, 3), 2);
}

#[test]
fn test_multiply() {
    assert_eq!(calculator::multiply(3, 4), 12);
}

#[test]
fn test_divide() {
    assert_eq!(calculator::divide(10, 2), Ok(5));
    assert_eq!(calculator::divide(10, 0), Err("Cannot divide by zero"));
}