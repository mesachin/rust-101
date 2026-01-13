// 03_lifetimes.rs
// Goal: Fix the lifetime issue.
//
// EXPLANATION:
// The function `longest` takes two references: `x` and `y`.
// It returns a reference to one of them.
//
// The problem is: Rust cannot verify that the returned reference is valid without help.
// - What if `x` is dropped before the return value is used?
// - What if `y` is dropped?
//
// We need to tell Rust: "The returned reference is valid as long as BOTH x and y are valid."
// We do this by assigning them the same generic lifetime 'a.

// TODO: Add lifetime annotations `<'a>` to the function signature.
// This tells Rust that the returned reference is valid as long as both inputs are valid.
fn longest<(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {}", result);
    }
}
