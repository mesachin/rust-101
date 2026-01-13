// 01_ownership.rs
// Goal: Fix the compiler error without changing the line `println!("{}", s1);`.

fn main() {
    let s1 = String::from("hello");
    
    // Function `take_ownership` consumes s1.
    take_ownership(s1);

    // TODO: Fix the error below. 
    // Hint: Can we clone s1? Or can we change `take_ownership` to not take ownership?
    // For this exercise, try cloning `s1` when calling the function.
    println!("{}", s1); 
}

fn take_ownership(some_string: String) {
    println!("{}", some_string);
}
