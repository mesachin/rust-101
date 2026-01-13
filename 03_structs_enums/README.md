# Module 3: Structs and Enums

This module covers how to model data in Rust.

## 1. Structs
Structs are similar to objects or records.
```rust
struct User {
    username: String,
    email: String,
    active: bool,
}
```

## 2. Methods
We define methods on structs using `impl`.
```rust
impl User {
    fn new(name: String) -> User {
         User { username: name, email: String::new(), active: true }
    }

    fn is_active(&self) -> bool {
        self.active
    }
}
```

## 3. Enums
Enums allow you to define a type by enumerating its possible variants.
```rust
enum IpAddrKind {
    V4,
    V6,
}
```
Enums in Rust are powerful: they can hold data!
```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
```

## 4. The `match` operator
`match` allows you to compare a value against a series of patterns. It is exhaustive (you must cover all cases).
```rust
match coin {
    Coin::Penny => 1,
    Coin::Nickel => 5,
    // ...
}
```

## Exercises
Run them as usual:
```bash
cargo run --example 01_structs
cargo run --example 02_methods
cargo run --example 03_enums
```
