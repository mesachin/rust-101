// 03_slices.rs
// Goal: precise slicing

fn main() {
    let s = String::from("hello world");

    // TODO: Create a string slice `hello` containing "hello"
    let hello = &s[0..0]; // Fix the range
    
    // TODO: Create a string slice `world` containing "world"
    let world = &s[0..0]; // Fix the range

    println!("{} {}", hello, world);
    assert_eq!(hello, "hello");
    assert_eq!(world, "world");
}
