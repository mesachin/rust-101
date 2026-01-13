# Module 2: Ownership

Ownership is Rust's most unique feature. It enables memory safety without a garbage collector.

## 1. Ownership Rules
1. Each value in Rust has a variable that’s called its **owner**.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be dropped (memory freed).

```rust
{
    let s = String::from("hello"); // s is valid from this point forward
    // do stuff with s
} // this scope is now over, and s is no longer valid. Memory is freed.
```

## 2. references and Borrowing
You can access data without taking ownership by creating a **reference** (`&`).
- **Immutable Entry** (`&T`): You can read, but not modify. You can have many immutable references.
- **Mutable References** (`&mut T`): You can read and modify. You can have **only one** mutable reference at a time.

```rust
let s1 = String::from("hello");
let len = calculate_length(&s1); // We pass a reference, s1 is NOT moved.
```

## 3. The Slice Type
Slices let you reference a contiguous sequence of elements in a collection rather than the whole collection.
- String slices: `&str` (part of a String)
- Array slices: `&[i32]` (part of an array)

## 4. Understanding the Build System
Since you asked, here is a quick overview of how `cargo` works behind the scenes.

### The "Director" and the "Worker"
Think of **Cargo** as the Manager and **rustc** (the compiler) as the Worker. You give orders to Cargo, and it ensures `rustc` receives the correct instructions to build your code.

### Key Components
1.  **`Cargo.toml` (The Manifest)**: This file lists your project's metadata (name, version) and its dependencies. It tells Cargo *what* to build.
2.  **`src/main.rs` (The Main Entry)**: By default, this is the file Cargo compiles when you run `cargo run`.
3.  **`examples/` (The Practice Area)**: Cargo treats every file in the `examples` directory as a separate executable. This is why we can run `cargo run --example 01_ownership`.

### What happens when you run `cargo run`?
1.  **Read**: Cargo reads `Cargo.toml`.
2.  **Fetch**: It downloads any libraries you need.
3.  **Compile**: It runs `rustc` on your code.
4.  **Run**: It executes the resulting binary.

## How to run exercises
In this module, we are using `cargo`. We have placed exercises in the `examples/` folder.
To run an exercise, use:

```bash
cargo run --example 01_ownership
cargo run --example 02_borrowing
cargo run --example 03_slices
```
