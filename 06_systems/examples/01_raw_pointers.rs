// 01_raw_pointers.rs
// Goal: Dereference raw pointers safely (well, unsafe-ly).

fn main() {
    let mut num = 5;

    // Creating raw pointers is SAFE.
    let r1 = &num as *const i32;
    let r2: *mut i32;

    r2 = r1;

    // TODO: Create an unsafe block to dereference and print the values of r1 and r2.
    // unsafe { ... }
}
