// 01_threads.rs
// Goal: Spawn 10 threads and have each print "Hello from thread X".

use std::thread;

fn main() {
    let mut handles = vec![];

    for i in 0..10 {
        // TODO: spawn a thread that prints "Hello from thread {}".
        // Note: You might need the `move` keyword to move `i` into the closure.
        // let handle = thread::spawn(...)
        // handles.push(handle);
    }

    // TODO: Wait for all threads to finish using `join()`.
    // for handle in handles ...
}
