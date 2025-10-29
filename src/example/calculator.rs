//! A simple calculator module

/// Adds two numbers together
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Subtracts the second number from the first
pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

/// Multiplies two numbers together
pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

/// Divides the first number by the second
pub fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("Cannot divide by zero")
    } else {
        Ok(a / b)
    }
}