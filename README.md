# Diamondback Compiler

Diamondback is a compiler written in Rust that translates a subset of Lisp-like S-expressions into executable x86-64 assembly code. Evolving over iterations from Adder and Cobra, this full version now supports functions, proper execution flow, tagging mechanisms tracking primitives, and dynamically managed stack frames.

## Language Features
- **Data Types**: Tagged 63-bit signed integers (even tags) and booleans `true` / `false` (tag `1`/`3`).
- **Control Flow**: `if` conditionals, `loop` and `break` loops.
- **Variables**: Let-bindings, mutation via `set!`, and lexical scope tracking.
- **Function Definitions**: Top-level function definitions scoped dynamically.
- **Foreign Exports**: A native `print` extension executing internal display directives via C bindings.

## Calling Convention and Stack Layout
Diamondback adheres to strict standard x86-64 stack structure alignments. Every user-defined function translates into a dedicated labeled assembly segment (`fun_<name>`). 

1. **Parameters**:
   When invoking a function, the compiler iterates through arguments, caching them to ensure stack alignment integrity (`sub rsp, padding`). Before calling, arguments are dynamically evaluated and consecutively pushed onto the stack from right to left (`push rax`).
   Inside the function, they are extracted relative to the `rbp` Base Pointer via dynamic positive offsets (`[rbp + 16]`, `[rbp + 24]`, etc.).

2. **Stack Alignment / macOS Stability**:
   Functions universally enforce AMD64 ABI 16-byte alignment bounds. The compiler natively detects whenever pushing arguments breaks `rsp` parity against 16 bytes and pads dynamically `8 bytes` upward prior to execution, neutralizing segfaults on OS builds requiring perfect alignment (like macOS).

3. **Locals**: 
   Standard local environments are loaded dynamically tracking downward below the stack sequence via `[rbp - 8]`, `[rbp - 16]`, and so forth. `rbp` and `rsp` dynamically tear down safely upon `ret`.

## Interesting Programs
As part of the assignment deliverables, several interesting examples testing recursive limits have been documented under the `test/` directory, notably:
- `test/func_factorial.snek` - A recursive calculation of Factorial thresholds relying entirely on the internal scope parameter offsets.
- `test/func_fib.snek` - A Fibonacci sequence generator verifying both negative logic logic breaks and mutual recursive tree resolution.

## Usage and Testing
To execute all test configurations:
```bash
./run_all_tests.sh
```

To run a specific test file explicitly:
```bash
make test/func_factorial.run
./test/func_factorial.run
```