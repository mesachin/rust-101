// 03_errors.rs
// Goal: Handle potential division by zero using Option.

fn safe_divide(numerator: f64, denominator: f64) -> Option<f64> {
    // TODO: if denominator is 0.0, return None. Else return Some(result).
    None
}

fn main() {
    let result = safe_divide(10.0, 2.0);
    // TODO: Use `match` to handle the result. Print the value if Some, or "Cannot divide by zero" if None.
    
    let result_err = safe_divide(10.0, 0.0);
    // Handle this too.
}
