// 02_channels.rs
// Goal: Send a message from a spawned thread to the main thread.

use std::sync::mpsc;
use std::thread;

fn main() {
    // TODO: Create a channel (tx, rx).

    thread::spawn(move || {
        // TODO: send `val` down the channel `tx`.
    });

    // TODO: receive the message from `rx` and print it.
}
