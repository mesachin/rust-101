# Module 6: Systems Programming Essentials

Rust provides mechanisms to opt-out of some safety guarantees to do low-level systems programming. This is called **Unsafe Rust**.

## 1. Unsafe Superpowers
In an `unsafe` block, you can:
1. Dereference raw pointers (`*const T`, `*mut T`).
2. Call `unsafe` functions (including FFI).
3. Access or modify mutable static variables.
4. Implement an `unsafe` trait.

## 2. Raw Pointers
Unsafe pointers are similar to C pointers.
- They ignore borrowing rules (can have multiple mutable pointers!).
- They are not guaranteed to point to valid memory.
- You can't dereference them without `unsafe`.

```rust
let mut num = 5;
let r1 = &num as *const i32;
let r2 = &mut num as *mut i32;

unsafe {
    println!("r1 is: {}", *r1); // Dereferencing!
}
```

### Syntax Decoder
| Syntax | Name | Explanation |
| :--- | :--- | :--- |
| `const FOO` | **Constant** | A value computed at compile-time. Inlined everywhere. |
| `*const T` | **Raw Const Pointer** | A pointer to memory that we can read from. **Unsafe** to dereference. Nullable. |
| `let mut x` | **Mutable Binding** | Allows the variable `x` to be overwritten. |
| `&mut T` | **Mutable Reference** | A safe, exclusive borrow. Valid pointer guaranteed. |
| `*mut T` | **Raw Mut Pointer** | A pointer to memory we can write to. **Unsafe** to dereference. Nullable. |

## 3. Foreign Function Interface (FFI)
Calling C code is a common systems task.
```rust
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    unsafe {
        println!("Absolute value of -3 according to C: {}", abs(-3));
    }
}
```

## Exercises
```bash
cargo run --example 01_raw_pointers
cargo run --example 02_ffi
```
