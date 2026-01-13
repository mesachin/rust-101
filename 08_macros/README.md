# Module 8: Advanced Macros

Macros allow you to write code that writes other code (metaprogramming). This is powerful but can be complex.

## 1. Declarative Macros (`macro_rules!`)
These are the most common. They look like `match` expressions.
`vec!`, `println!`, and `format!` are all declarative macros.

```rust
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}
```

### Syntax Decoder: `=>`
Just like in a `match` statement, the `=>` arrow separates the **Pattern** from the **Code**.
- **Left side**: The pattern to match (e.g., `($name:expr)`).
- **Right side**: The code to generate if that pattern matches.


## 2. Procedural Macros
These are more complex and act like functions taking code as input and outputting code.
- **Derive Macros**: `#[derive(Debug)]`
- **Attribute Macros**: `#[route(GET, "/")]`
- **Function-like Macros**: `sql!("SELECT * FROM posts")`

*Note: Writing procedural macros requires a separate crate type, so for this exercise, we will focus on declarative macros.*

## Exercises
```bash
cargo run --example 01_macro_rules
```
