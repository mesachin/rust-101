// 02_borrowing.rs
// Goal: Modify the code to use references so that data is not moved.

fn main() {
    let s1 = String::from("hello");

    // TODO: Pass a reference to `calculate_length` instead of moving `s1`.
    let len = calculate_length(s1);

    println!("The length of '{}' is {}.", s1, len);
}

// TODO: Update the function signature to take a reference (&String)
fn calculate_length(s: String) -> usize {
    s.len()
}
