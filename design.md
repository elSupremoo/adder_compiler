# Cobra Compiler Extension Documentation

This document explicitly outlines the technical details and examples of the extended Cobra language features implemented in this compiler, including the dynamic type tagging scheme, control flow algorithms, and testing outputs.

## 1. Documentation of Tagging Scheme

In order to support dynamic typing at runtime while maintaining performance within 64-bit registers (like `rax`), we use the Least Significant Bit (LSB) to tag and identify types. This runtime tag distinguishes values representing Numbers from values representing Booleans.

### Tag Allocation
*   **Numbers:** Use an LSB of `0`. 
    *   To encode an integer `n` at compile time, we shift the 64-bit value to the left by 1 (`n << 1`). 
    *   For example, `5` (binary `0b0101`) becomes `10` (binary `0b1010`) when moving into the register.
*   **Booleans:** Use an LSB of `1`. 
    *   Specifically, `false` is perfectly represented by the value `1` (`0b01`).
    *   `true` is perfectly represented by the value `3` (`0b11`).

### Checking Types During Execution
When binary or unary operations occur in the assembly logic, the processor executes bitwise checks against the registers to validate types before attempting execution:
```nasm
test rax, 1
jnz snek_error_invalid_arg
```
*   `test rax, 1` checks the LSB. If it is non-zero (i.e. it is a Boolean type instead of a Number), the jump instruction executes, calling our runtime `snek_error` and aborting with `"invalid argument"`.
*   Operations like `(isnum x)` or `(isbool y)` isolate the LSB using `and rax, 1` and map the result to `3` (`true`) or `1` (`false`) dynamically.

### Arithmetic Math Logic (`+`, `-`, `*`)
Because numbers are physically shifted representation `(n << 1)`:
*   **Addition / Subtraction:** Two tagged numbers can safely be computed using `add rax, rcx` or `sub rax, rcx` without modifying tags. `(a << 1) + (b << 1) == (a + b) << 1`.
*   **Multiplication:** Requires an adjustment. Multiplying two shifted digits results in an extra shift magnitude `(a << 1) * (b << 1) == (a * b) << 2`. To correct this and retain the tag, we use arithmetic shifting (`sar rax, 1`) prior to running `imul`.

---

## 2. Examples Demonstrating All Features

The compiler supports an array of new syntactic keywords and logical operators. Below are examples written in `.snek` demonstrating the successful implementation of all requested features. 

### A. Booleans & Type Assertions
Cobra natively recognizes `true` and `false` values as well as checking types via `isbool` and `isnum`.

**Example:**
```lisp
(if (isnum 4) 
    (isbool false)
    true)
```
*   *(Outcome: Evaluates to `true`)*

### B. Control Flow (`if` handling truthy types)
The execution of an `if` expression looks strictly at whether the condition is `false` (i.e. exactly equal to `1`). Any other value (numbers or `true`) branch to the `then` expression.

**Example:**
```lisp
(if 5 
   (+ 10 10) 
   (+ 20 20))
```
*   *(Outcome: `20`, since `5` evaluates as truthy).*

### C. Mutation (`set!`)
Variables bound via `let` memory scopes can be reassigned on the stack during runtime utilizing `set!`.

**Example:**
```lisp
(let ((x 100))
  (block
    (set! x (+ x 50))
    x))
```
*   *(Outcome: `150`. First, `100` maps to `x`. Then it is overwritten with `150`, leaving `150` on the stack).*

### D. Iteration (`loop`, `break`)
The `loop` expression is unconditional, recursively leaping to the beginning of the labeled branch over and over until it is forced to jump via `break`. 

**Example (A factorial 5 decrement loop):**
```lisp
(let ((i 5) (acc 1)) 
  (loop 
    (if (= i 0) 
        (break acc) 
        (block 
          (set! acc (* acc i)) 
          (set! i (- i 1))))))
```
*   *(Outcome: `120`. `acc` collects factors, while `i` drives toward `0`. `break` returns `120`).*

### E. Runtime Error Handlers (System Panics)
Dynamic typing allows us to detect malformed programmatic execution (like type mismatching or size overflows). These automatically bridge to our `extern "C"` rust runtime function and securely abort execution cleanly.

**Example (Error on Binary Op Type Mismatch):**
```lisp
(+ 5 true)
```
*   *(Outcome: Console writes `invalid argument`, exits process)*

**Example (Error on Mismatched Equality Check):**
```lisp
(= 10 false)
```
*   *(Outcome: Console writes `invalid argument`, exits process)*

### F. Using CLI Arguments (`input`)
A designated programmatic `input` variable initializes using `RDI` via Standard arguments (`env::args`).

**Example (`add1.snek`):**
```lisp
(add1 input)
```
* **CLI execution**: `./add1.run 15`
* *(Outcome: Program captures `15`, increments, and returns `16`)*
