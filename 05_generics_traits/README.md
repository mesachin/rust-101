# Module 5: Generics, Traits, and Lifetimes

This module introduces powerful tools for writing flexible and reusable code.

## 1. Generics
Generics allow you to write code that works with multiple types.
```rust
struct Point<T> {
    x: T,
    y: T,
}
let integer = Point { x: 5, y: 10 };
let float = Point { x: 1.0, y: 4.0 };
```

## 2. Traits
Traits defined shared behavior. They are similar to **Interfaces** in other languages.
```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}", self.title)
    }
}
```

## 3. Lifetimes
Lifetimes ensure that references are valid as long as we need them.
Most of the time, Rust infers them. Sometimes, we must annotate them.
```rust
// Breakdown:
// 1. <'a>: We declare a generic lifetime parameter named 'a.
// 2. x: &'a str: x is a string slice that lives at least as long as 'a.
// 3. y: &'a str: y is also a string slice that lives at least as long as 'a.
// 4. -> &'a str: The return value will live at least as long as 'a.
//
// In practice, 'a becomes the *intersection* (the shorter) of the lifetimes of x and y.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

## Exercises
```bash
cargo run --example 01_generics
cargo run --example 02_traits
cargo run --example 03_lifetimes
```
