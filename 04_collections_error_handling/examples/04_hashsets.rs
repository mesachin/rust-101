// 04_hashsets.rs
// Goal: Use a HashSet to filter unique elements.

use std::collections::HashSet;

fn main() {
    let numbers = vec![1, 2, 3, 2, 4, 1, 5];
    let mut unique_numbers = HashSet::new();

    // TODO: Insert elements into the HashSet.
    // Note: .insert() returns true if the element was new, false if it was present.
    for num in numbers {
        // unique_numbers.insert(...);
    }
    
    println!("Unique numbers: {:?}", unique_numbers);

    // TODO: Check if the set contains the number 3.
    // if unique_numbers.contains(&3) { ... }
}
