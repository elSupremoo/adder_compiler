// Import the s-expression parser library along with the standart library for command line arguments and file operations

use std::fs::File;
use std::env;
use std::io::prelude::*;
use sexp::*;
use sexp::Atom::*;


// Abstract Syntax Tree
// This enum represents the logical structure of our program after it has been parsed.
enum Expr {
    // Represents a literal 32-bit integer (e.g., 42)
    Num(i32),
    // Represents the add1 operation. 
    // We use Box<Expr> because this is a recursive data structure, also hinted in the assignment; 
    // Rust needs to know the exact size of the enum at compile time, and Box puts the nested Expr on the heap.
    Add1(Box<Expr>),
    // Represents the sub1 operation.
    Sub1(Box<Expr>),
    // Represents the negate operation.
    Negate(Box<Expr>),
}

// The Parser: Converts raw S-expressions into our custom AST (Expr enum).
fn parse_expr(s: &Sexp) -> Expr {
    match s {
        // Base case: If the expression is just a number (Atom), extract it and wrap it in our Expr::Num variant.
        Sexp::Atom(I(n)) => Expr::Num(i32::try_from(*n).unwrap()),
        
        // Recursive case: If the expression is a list (like "(add1 5)")...
        Sexp::List(vec) => {
            match &vec[..] {
                // If the list has exactly two items, and the first is the string "add1"
                [Sexp::Atom(S(op)), e] if op == "add1" => 
                    // ...recursively parse the second item and wrap it in Expr::Add1.
                    Expr::Add1(Box::new(parse_expr(e))),
                    
                // If the list has exactly two items, and the first is the string "sub1"
                [Sexp::Atom(S(op)), e] if op == "sub1" => 
                    Expr::Sub1(Box::new(parse_expr(e))),
                    
                // If the list has exactly two items, and the first is the string "negate"
                [Sexp::Atom(S(op)), e] if op == "negate" => 
                    Expr::Negate(Box::new(parse_expr(e))),
                    
                // If the list doesn't match any of our known operations, crash the compiler.
                _ => panic!("Invalid expression"),
            }
        },
        // If it's something else entirely (like a floating point number or just a string), crash.
        _ => panic!("Invalid expression"),
    }
}

// The Code Generator: Recursively walks the AST and emits x86-64 assembly instructions.
// The standard convention here is that every evaluated expression must leave its final result in the `rax` register.
fn compile_expr(e: &Expr) -> String {
    match e {
        // To evaluate a number, just move it directly into the rax register.
        Expr::Num(n) => format!("mov rax, {}", *n),
        
        // To evaluate (add1 expr): first compile the inner expression (which will put its result in rax),
        // then add 1 to whatever is currently sitting in rax.
        Expr::Add1(subexpr) => compile_expr(subexpr) + "\n  add rax, 1",
        
        // To evaluate (sub1 expr): compile the inner expression, then subtract 1 from rax.
        Expr::Sub1(subexpr) => compile_expr(subexpr) + "\n  sub rax, 1",
        
        // To evaluate (negate expr): compile the inner expression, then use the 'neg' instruction 
        // which performs a two's complement negation on the value in rax.
        Expr::Negate(subexpr) => compile_expr(subexpr) + "\n  neg rax",
    }
}

/// The main entry point of the compiler application.
fn main() -> std::io::Result<()> {
    // 1. Collect command line arguments (e.g., "cargo run -- input.snek output.s")
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        panic!("Usage: cargo run -- <input.snek> <output.s>");
    }
    
    let in_name = &args[1];
    let out_name = &args[2];

    // 2. Read the source code from the input .snek file into a String.
    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    // 3. The Compilation Pipeline:
    //    a. `parse(&in_contents)` turns the raw text string into a generic S-expression.
    //    b. `parse_expr(...)` validates that S-expression and turns it into our typed AST.
    let expr = parse_expr(&parse(&in_contents).unwrap());
    
    //    c. `compile_expr(...)` walks the AST and generates the raw assembly instructions.
    let result = compile_expr(&expr);
    
    // 4. Wrap the generated instructions in the boilerplate required by the x86-64 architecture and linker.
    //    - `section .text`: Tells the assembler this is executable code.
    //    - `global our_code_starts_here`: Makes our function visible to the Rust runtime file.
    //    - `ret`: Returns control back to the Rust runtime, leaving the final answer in `rax`.
    let asm_program = format!(
        "section .text\nglobal our_code_starts_here\nour_code_starts_here:\n  {}\n  ret\n", 
        result
    );

    // 5. Write the final assembly string out to the target .s file.
    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}