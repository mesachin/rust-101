// 02_hashmaps.rs
// Goal: Count the frequency of words.

use std::collections::HashMap;

fn word_frequency(text: &str) -> HashMap<String, u32> {
    // HashMap::new() creates an empty map.
    // Rust infers the type `HashMap<String, u32>` because of the function return type above!
    let mut map = HashMap::new();
    
    // split_whitespace() returns an iterator over slices of the string,
    // separated by any amount of whitespace.
    for word in text.split_whitespace() {
        // TODO: Insert word into map and increment count.
        // Hint: look up `entry` and `or_insert`.
        // let count = map.entry(word.to_string()).or_insert(0);
        // *count += 1;
    }
    
    map
}

fn main() {
    let text = "hello world hello rust";
    let freqs = word_frequency(text);
    
    println!("Frequencies: {:?}", freqs);
    // Should be hello: 2, world: 1, rust: 1
}
