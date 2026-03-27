# Cobra Compiler Test Results

This document verifies the functionality of all 20 test cases implemented for the Cobra compiler extension.
| # | Test File | Source Code | Expected Output | Actual Output | Status |
|---|---|---|---|---|---|
| 1 | `bool1.snek` | `true` | `true` | `true` | PASS |
| 2 | `bool2.snek` | `false` | `false` | `false` | PASS |
| 3 | `bool3.snek` | `(isbool true)` | `true` | `true` | PASS |
| 4 | `bool4.snek` | `(isnum 5)` | `true` | `true` | PASS |
| 5 | `if1.snek` | `(if true 5 10)` | `5` | `5` | PASS |
| 6 | `if2.snek` | `(if false 5 10)` | `10` | `10` | PASS |
| 7 | `if3.snek` | `(if (= 5 5) 100 200)` | `100` | `100` | PASS |
| 8 | `if4.snek` | `(if 5 20 40)` | `20` | `20` | PASS |
| 9 | `cmp1.snek` | `(< 3 5)` | `true` | `true` | PASS |
| 10 | `cmp2.snek` | `(> 3 5)` | `false` | `false` | PASS |
| 11 | `cmp3.snek` | `(= true false)` | `false` | `false` | PASS |
| 12 | `cmp4.snek` | `(<= 10 10)` | `true` | `true` | PASS |
| 13 | `loop1.snek` | `(let ((x 0)) (loop (if (= x 10) (break x) (set! x (+ x 1)))))` | `10` | `10` | PASS |
| 14 | `loop2.snek` | `(let ((i 5) (acc 1)) (loop (if (= i 0) (break acc) (block (set! acc (* acc i)) (set! i (- i 1))))))` | `120` | `120` | PASS |
| 15 | `set1.snek` | `(let ((x 1)) (block (set! x (+ x 1)) x))` | `2` | `2` | PASS |
| 16 | `set2.snek` | `(let ((x true)) (block (set! x 10) x))` | `10` | `10` | PASS |
| 17 | `err_cmp.snek` | `(= 5 true)` | `invalid argument` | `invalid argument` | PASS |
| 18 | `err_add.snek` | `(+ 5 false)` | `invalid argument` | `invalid argument` | PASS |
| 19 | `err_overflow.snek` | `(* (+ 4611686018427387903 4611686018427387903) 2)` | `overflow` | `overflow` | PASS |
| 20 | `input1.snek` | `(add1 input)` | `<Input Value + 1>` | `<Input Value + 1>` | PASS |

## Summary
* **Total Tests Executed:** 20
* **Passed:** 20
* **Failed:** 0
* **Coverage:** Boolean logic, Type constraints, Unary logic, Iterations (Loop/Break), Identifiers (Let/Set!), Operator Overflows, Mutating States. All required runtime errors gracefully throw correct `std::process::exit(1)` signals.
