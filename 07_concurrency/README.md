# Module 7: Concurrency
Rust makes it safe to write concurrent code! The same ownership rules that manage memory also manage thread safety.

## 1. Threads
We can spawn a new thread using `std::thread::spawn`.

**Key Concepts:**
- **1:1 Model**: Rust tries to map 1 Rust thread to 1 Operating System thread. This means they are heavy but truly parallel.
- **`move` Closures**: To transfer ownership of data *into* a thread, you often need the `move` keyword before the closure `||`.
- **Joining**: `spawn` returns a `JoinHandle`. Call `.join()` on it to wait for the thread to finish; otherwise, it might be killed prematurely when the main thread ends.

### Comparison: Rust vs Others
| Language | Model | Safety | Pros/Cons |
| :--- | :--- | :--- | :--- |
| **Rust** | **1:1** (System Threads) | **Compile-time** (Ownership) | ✅ No data races guaranteed.<br>❌ heavier per-thread cost than Go. |
| **Go** | **M:N** (Goroutines) | **Runtime** (Channels) | ✅ Ultra lightweight (100k+ threads).<br>❌ Data races still possible on shared structures. |
| **Java** | **1:1** (Mostly) | **Runtime** (Synchronized) | ✅ Familiar.<br>❌ VM overhead; locks checked at runtime (slow/buggy). |
| **C / C++**| **1:1** (pthreads) | **None** (Manual) | ✅ Fastest (no overhead).<br>❌ Extremely prone to race conditions and bugs. |

```rust
use std::thread;

let v = vec![1, 2, 3];

let handle = thread::spawn(move || {
    // We moved 'v' into this thread. main() can no longer use it.
    println!("Vector: {:?}", v);
});

handle.join().unwrap(); // Wait for thread to finish
```

### Why `.unwrap()`?
`join()` returns a `Result`.
- **Ok**: The thread finished successfully.
- **Err**: The thread **panicked**.
Calling `.unwrap()` panics the **current thread** if the result is `Err`.
In this case: "If the child thread panicked, I want the main thread to panic too!"

### Syntax Note: `||` vs `||`
Rust distinguishes the **Closure** syntax `||` from **Logical OR** `||` based on context:
- **Logical OR**: Appears between booleans (e.g., `if true || false`).
- **Closure**: Appears where a value/function is expected. It can also accept arguments (e.g., `|x| x + 1`), which logical OR cannot do.

### Deep Dive: Closures and `move`
- **Closure (`|| { ... }`)**: An anonymous function that can "capture" variables from its environment (like `v` above).
- **`move`**: Forces the closure to **take ownership** of the captured variables.
    - Without `move`, the closure might just borrow `v`.
    - But a new thread might outlive the current function! If it only borrowed `v`, and the main thread finished, `v` would be destroyed, leaving the new thread with a dangling reference.
    - `move` ensures the data travels *with* the thread.

## 2. Message Passing
Rust provides **Channels** for threads to communicate safe.
- **`mpsc`**: **M**ultiple **P**roducer, **S**ingle **C**onsumer. This is the standard library primitive.
    - *Multiple* threads can send to the same receiver.
    - Only *one* thread can receive.
    - **SPMC** or **MPMC**: The standard library does **not** provide these primitives out of the box. For those, the Rust community uses the **`crossbeam`** or **`flume`** crates.

```rust
use std::sync::mpsc;
let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    let val = String::from("hi");
    tx.send(val).unwrap(); 
    // val is MOVED to the receiver. We cannot use it here anymore!
});

let received = rx.recv().unwrap(); // Blocks until a message arrives.
```

### Why `.unwrap()` on channels?
Both `send` and `recv` return a `Result`.
- **`send` fails** if the receiver has been dropped (disconnected).
- **`recv` fails** if the sender has been dropped (all senders disconnected).
We `unwrap()` because if the channel is broken, our thread usually can't continue anyway.
This will panic (crash) the **current thread**.

### Deep Dive: Channels
1.  **Ownership Transfer**: The most important feature. When you `send(val)`, you give up ownership. The receiving thread now owns `val`. This prevents "race conditions" where two threads modify data at the same time.
2.  **Blocking**: `rx.recv()` puts the main thread to sleep until a message comes. It wakes up when data arrives.
3.  **Cloning Senders**: You can clone `tx` (`tx.clone()`) to give multiple threads their own sender. There is only ever one `rx`.
4.  **Direction**: Channels are **one-way**. `tx` can ONLY send, `rx` can ONLY receive.
    - To send data *back* (two-way), you need to create a **second** channel!

## 3. Shared State
To share memory, we use:
- **Mutex** (`Mutex<T>`): Mutual Exclusion. Allows only one thread to access data at a time.
- **Rc** (`Rc<T>`): Reference Counted. For **single-threaded** shared ownership. **NOT** thread-safe (compile-time error if sent between threads).
- **Arc** (`Arc<T>`): Atomic Reference Counted. A thread-safe version of `Rc` (shared ownership).

```rust
let counter = Arc::new(Mutex::new(0));
let c = Arc::clone(&counter);
// Inside thread:
let mut num = c.lock().unwrap();
*num += 1;
```

### Deep Dive: Arc (Atomic Reference Counting)
To share ownership across threads, we need `Arc`.
- **`Rc<T>`**: **Reference Counted**. A smart pointer that lets you have multiple owners for the same data (by keeping a count). When the count goes to 0, data is dropped.
    - *Limitation*: It is **NOT** thread-safe.
- **`Arc<T>`**: **A**tomic **R**eference **C**ounting.
    - Uses "Atomic" CPU instructions to increment/decrement the counter safely across threads.
    - Slightly slower than `Rc`, but essential for concurrency.
    - `Arc` gives you shared **read-only** access. To mutate, you must wrap the data in a `Mutex` (e.g., `Arc<Mutex<i32>>`).

### Deep Dive: Mutex Locking
1.  **Locking**: `lock()` blocks the thread until it can get exclusive access.
2.  **Unlocking**: There is **no explicit unlock function**!
    - The lock is automatically released when the `num` guard goes out of scope (at the end of the block `}`).
    - This pattern is called **RAII** (Resource Acquisition Is Initialization). It prevents "forgot to unlock" bugs.

## Exercises
```bash
cargo run --example 01_threads
cargo run --example 02_channels
cargo run --example 03_mutex
```
