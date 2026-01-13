# Module 0: Installation & Setup

Before we start coding, we need to ensure your Rust environment is ready.

## 1. Installing Rust with `rustup`
The recommended way to install Rust is via `rustup`, a tool for managing Rust versions and associated tools.

**On macOS / Linux/ Unix:**
Run the following in your terminal:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**On Windows:**
Download and run the [rustup-init.exe](https://rustup.rs/).

## 2. The Toolchain
Installing `rustup` gives you three critical tools:
1.  **`rustc`**: The compiler. It takes your code and turns it into binary.
2.  **`cargo`**: The package manager and build system. You will use this 99% of the time. It handles downloading dependencies (crates), compiling your project, and running tests.
3.  **`rustup`**: The manager for the above tools. Use it to update Rust (`rustup update`).

## 3. Editor Setup
We highly recommend **VS Code** with the **rust-analyzer** extension.
- **Install VS Code**: [code.visualstudio.com](https://code.visualstudio.com/)
- **Install rust-analyzer**: Search for "rust-analyzer" in the VS Code Extensions Marketplace. Do *not* use the "Rust" extension by Mozilla (it is deprecated).

## 4. Verification
To verify your installation, open a new terminal window and run:

```bash
cargo --version
```
You should see something like `cargo 1.x.x (xxxx-xx-xx)`.
