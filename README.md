# Adder Compiler

Adder is a simple expression compiler written in Rust that translates a subset of Lisp-like S-expressions into executable x86-64 assembly code. 

This project demonstrates the fundamental stages of compilation: parsing an abstract syntax tree (AST), generating machine-level instructions, assembling, and linking against a custom C-interface runtime.

## Supported Operations
The compiler supports 32-bit signed integers and the following unary operations:
* `<number>`: Evaluates to itself.
* `(add1 <expr>)`: Adds 1 to the result of the expression.
* `(sub1 <expr>)`: Subtracts 1 from the result of the expression.
* `(negate <expr>)`: Performs a two's complement negation on the expression.

## Prerequisites
To build and run this compiler, you need the following installed:
* **Rust and Cargo** (via `rustup`)
* **NASM** (Netwide Assembler)
* **Make**
* **GCC / Clang** (for linking)

*Note for Apple Silicon (M1/M2/M3) users:* This project compiles to x86-64 assembly. The `Makefile` is configured to use Rosetta 2 by cross-compiling the runtime with `rustc --target x86_64-apple-darwin`. Make sure you have added the target via `rustup target add x86_64-apple-darwin`.

## Project Structure
* `src/main.rs`: The core compiler containing the AST definition, parser, and x86-64 code generator.
* `runtime/start.rs`: The Rust-based runtime that acts as the entry point, calls the compiled assembly, and prints the result from the `rax` register.
* `test/`: Directory containing `.snek` files used for testing the compiler.
* `Makefile`: Automates the compilation, assembly, and linking pipeline.

## Usage and Testing

To compile and run a specific test file (e.g., `test/add1.snek`), use the `make` command followed by the target `.run` file:

```bash
make test/add1.run
./test/add1.run