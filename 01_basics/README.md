# Module 1: The Basics

Welcome to Rust! In this module, we will cover the fundamental building blocks of the language.

## Why Rust?
Rust was created to solve the "memory safety vs performance" trade-off. Historically, you had to choose between:
- **Speed & Control** (C, C++): Manual memory management. Fast, but prone to crashes and security bugs.
- **Safety & Productivity** (Java, Python, Go): Garbage collection. Safe, but with runtime overhead.

Rust offers **both**: Memory safety *without* a Garbage Collector.

### Key Features
- **Memory Safety**: Guaranteed at compile-time via strict ownership rules.
- **Zero-Cost Abstractions**: High-level features compile down to efficient machine code.
- **Reliable Concurrency**: Prevents data races at compile-time.
- **Compiled Language**: Rust relies on `rustc` to compile code directly into machine code (binary). No Runtime/VM required.

### Rust vs Others
| Feature | Rust | C / C++ | Go | Java / Python |
| :--- | :--- | :--- | :--- | :--- |
| **Memory** | Ownership (Compile-time) | Manual | Garbage Collector | Garbage Collector |
| **Speed** | Native (Very High) | Native (Very High) | Native (High) | VM / Interpreted (Med) |
| **Safety** | High (Compiler type-checking) | Low (Manual checks) | High (GC) | High (GC) |

## 1. Hello, World!
Rust programs start execution in the `main` function.
```rust
fn main() {
    println!("Hello, World!");
}
```
- `fn`: Keyword to define a function.
- `println!`: A **macro** that prints text to the console. Note the `!` - this distinguishes macros from functions.

## 2. Variables and Mutability
By default, variables in Rust are **immutable**. This is a safety feature.
```rust
let x = 5;
// x = 6; // This would cause a compile-time error
```
To make a variable mutable, use `mut`:
```rust
let mut y = 5;
y = 6; // This is allowed
```

## 3. Basic Types
Rust is statically typed, but can often infer types.
- **Integers**: `i32` (default), `u32`, `i64`, `u8`, etc.
- **Floats**: `f64` (default), `f32`.
- **Boolean**: `bool` (`true` or `false`).
- **Character**: `char` (Unicode scalar value, enclosed in single quotes `'a'`).

## 4. Functions
Functions are declared with `fn`. Parameters must have types.
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b // No semicolon means this is an expression that returns a value
}
```

```

## 5. Control Flow
Rust supports standard control flow constructs.

### If / Else
Conditions *must* be booleans. Parentheses are optional.
```rust
let number = 3;
if number < 5 {
    println!("condition was true");
} else {
    println!("condition was false");
}
```

### Loops
- `loop`: Infinite loop. Use `break` to exit.
- `while`: Conditional loop.
- `for`: Iterator loop (most common).

```rust
// Infinite loop
loop {
    println!("I run forever until break!");
    break; 
}

// While loop
let mut n = 3;
while n > 0 {
    println!("{}...", n);
    n -= 1;
}

// For loop
for element in [10, 20, 30].iter() {
    println!("the value is: {}", element);
}
```

## 6. Operators
- **Logical**: `&&` (AND), `||` (OR), `!` (NOT). Used with booleans.
- **Bitwise**: `&` (AND), `|` (OR), `^` (XOR), `!` (NOT), `<<` (Left Shift), `>>` (Right Shift). Used with integers.

```rust
let a = true;
let b = false;
if a || b { println!("Logic OR"); }

let x = 0b0011;
let y = 0b0101;
let result = x | y; // 0b0111 (Bitwise OR)

// Complex Conditions
// You can combine multiple conditions using precedence and parentheses.
let age = 20;
let has_id = true;
if (age >= 18 && has_id) || age > 60 {
    println!("Entry allowed");
}
```

## How to run the exercises
Navigate to the `exercises` folder.
You can run a single file using `rustc` (the compiler) directly for simple files, or use `cargo` if we set up a project.
For these simple exercises, we will use `rustc`:

```bash
rustc 01_hello.rs && ./01_hello
```
*Note: In larger projects, we always use `cargo`. We will switch to `cargo` in the next module.*
