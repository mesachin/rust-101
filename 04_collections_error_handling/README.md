# Module 4: Common Collections and Error Handling

## 1. Collections
Rust's standard library includes useful data structures called **collections**. Unlike arrays, data in these collections is stored on the heap.

### The `use` Keyword
To use a type that is not in the "prelude" (the set of things Rust imports automatically), you must bring it into scope using `use`.
```rust
use std::collections::HashMap;
```
This tells Rust: "Look in the standard library (`std`), in the `collections` module, and bring `HashMap` into the current scope."

### Vector (`Vec<T>`)
A growable array. `Vec` is in the prelude, so no `use` is needed.
```rust
let mut v = Vec::new();
v.push(1);
v.push(2);
let third = &v[2]; // Indexing (panics if out of bounds)
let third_optimistic = v.get(2); // Returns Option<&T>
```

### HashMap (`HashMap<K, V>`)
Stores keys associated with values. It requires the `use` statement.
```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
```

### HashSet (`HashSet<T>`)
Stores unique values. Also requires `use`.
```rust
use std::collections::HashSet;

let mut uniques = HashSet::new();
uniques.insert("Blue");
uniques.insert("Blue"); // Duplicate, ignored!
```

## 2. Error Handling
Rust has two categories of errors:
1.  **Recoverable Errors**: `Result<T, E>`.
2.  **Unrecoverable Errors**: `panic!`.

### The `Result` Enum
```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

### The `?` Operator
A shortcut for propagating errors.
```rust
fn read_username_from_file() -> Result<String, io::Error> {
    let mut f = File::open("hello.txt")?; // If error, returns Err immediately
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}
```

## 3. The `Option` Enum
Rust doesn't have NULL. It has `Option`.
```rust
enum Option<T> {
    Some(T), // Variant that holds a value
    None,    // Variant that represents absence of value
}
```
`Some` is **not a keyword**; it is just a variant of the `Option` enum, just like `V4` was a variant of `IpAddrKind`.
Because `Option` is so important, `Some` and `None` are automatically imported for you.

`Option<f64>` means "This might contain a `f64` (float) value, or it might contain nothing (`None`)."
- If we succeed, we return `Some(1.5)`.
- If we fail, we return `None`.

## Exercises
```bash
cargo run --example 01_vectors
cargo run --example 02_hashmaps
cargo run --example 03_errors
cargo run --example 04_hashsets
```
