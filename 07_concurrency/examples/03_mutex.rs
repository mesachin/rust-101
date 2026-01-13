// 03_mutex.rs
// Goal: Share a counter between 10 threads using Arc and Mutex.

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // A counter protected by a Mutex, wrapped in Arc for shared ownership.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for i in 0..10 {
        // TODO: Clone the Arc so we can pass a reference to the thread.
        // let counter_clone = ...
        let handle = thread::spawn(move || {
             // TODO: Lock the mutex and increment the value.
             // let mut num = ...
             // *num += 1;
        });
        handles.push(handle);
    }

    // Wait for all threads.
    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
