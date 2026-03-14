// Import the s-expression parser library along with the standart library for command line arguments and file operations

use std::fs::File;
use std::env;
use std::io::prelude::*;
use std::collections::HashSet;

use sexp::*;
use sexp::Atom::*;
use im::HashMap;

// AST for Week 2 (Boa)
enum Op1 { Add1, Sub1 }
enum Op2 { Plus, Minus, Times }

enum Expr {
    Number(i32),
    Id(String),
    Let(Vec<(String, Expr)>, Box<Expr>),
    UnOp(Op1, Box<Expr>),
    BinOp(Op2, Box<Expr>, Box<Expr>),
}

fn parse_bind(s: &Sexp) -> (String, Expr) {
    match s {
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(name)), expr] => (name.clone(), parse_expr(expr)),
            _ => panic!("Invalid"),
        },
        _ => panic!("Invalid"),
    }
}

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => Expr::Number(i32::try_from(*n).unwrap()),
        Sexp::Atom(S(name)) => Expr::Id(name.clone()),
        Sexp::List(vec) => match &vec[..] {
            // let: (let ((x e) ...) body)
            [Sexp::Atom(S(op)), Sexp::List(binds), body] if op == "let" => {
                let mut parsed: Vec<(String, Expr)> = Vec::new();
                for b in binds.iter() {
                    parsed.push(parse_bind(b));
                }
                Expr::Let(parsed, Box::new(parse_expr(body)))
            }
            // unary: (add1 e) (sub1 e)
            [Sexp::Atom(S(op)), e] if op == "add1" => Expr::UnOp(Op1::Add1, Box::new(parse_expr(e))),
            [Sexp::Atom(S(op)), e] if op == "sub1" => Expr::UnOp(Op1::Sub1, Box::new(parse_expr(e))),
            // binary: (+ a b) (- a b) (* a b)
            [Sexp::Atom(S(op)), a, b] if op == "+" => Expr::BinOp(Op2::Plus, Box::new(parse_expr(a)), Box::new(parse_expr(b))),
            [Sexp::Atom(S(op)), a, b] if op == "-" => Expr::BinOp(Op2::Minus, Box::new(parse_expr(a)), Box::new(parse_expr(b))),
            [Sexp::Atom(S(op)), a, b] if op == "*" => Expr::BinOp(Op2::Times, Box::new(parse_expr(a)), Box::new(parse_expr(b))),
            _ => panic!("Invalid"),
        },
        _ => panic!("Invalid"),
    }
}

// compile_to_instrs: returns (instructions, next_si)
// env maps identifier -> slot index (si)
fn compile_to_instrs(e: &Expr, env: &HashMap<String, i32>, si: i32) -> (Vec<String>, i32) {
    let mut instrs: Vec<String> = Vec::new();
    match e {
        Expr::Number(n) => {
            instrs.push(format!("mov rax, {}", *n));
            (instrs, si)
        }
        Expr::Id(name) => {
            match env.get(name) {
                Some(slot) => {
                    instrs.push(format!("mov rax, [rsp-{}]", 8 * slot));
                    (instrs, si)
                }
                None => panic!("Unbound variable identifier {}", name),
            }
        }
        Expr::UnOp(op, sub) => {
            let (mut sub_instrs, si2) = compile_to_instrs(sub, env, si);
            instrs.append(&mut sub_instrs);
            match op {
                Op1::Add1 => instrs.push("add rax, 1".to_string()),
                Op1::Sub1 => instrs.push("sub rax, 1".to_string()),
            }
            (instrs, si2)
        }
        Expr::BinOp(op, left, right) => {
            // compile left
            let (mut left_instrs, si1) = compile_to_instrs(left, env, si);
            instrs.append(&mut left_instrs);
            // save left to stack slot si1
            instrs.push(format!("mov [rsp-{}], rax", 8 * si1));
            // compile right with si1+1 (slot reserved)
            let (mut right_instrs, si2) = compile_to_instrs(right, env, si1 + 1);
            instrs.append(&mut right_instrs);
            // perform operation: left is at [rsp - 8*si1], right is in rax
            instrs.push(format!("mov rcx, [rsp-{}]", 8 * si1));
            match op {
                Op2::Plus => instrs.push("add rax, rcx".to_string()),
                Op2::Minus => {
                    instrs.push("sub rcx, rax".to_string());
                    instrs.push("mov rax, rcx".to_string());
                }
                Op2::Times => instrs.push("imul rax, rcx".to_string()),
            }
            (instrs, si2)
        }
        Expr::Let(binds, body) => {
            let mut cur_env = env.clone();
            let mut cur_si = si;
            let mut locals = HashSet::new();
            for (name, expr) in binds.iter() {
                if locals.contains(name) { panic!("Duplicate binding"); }
                let (mut b_instrs, si2) = compile_to_instrs(expr, &cur_env, cur_si);
                instrs.append(&mut b_instrs);
                // store result into current slot
                instrs.push(format!("mov [rsp-{}], rax", 8 * cur_si));
                cur_env = cur_env.update(name.clone(), cur_si);
                locals.insert(name.clone());
                cur_si = si2.max(cur_si + 1);
            }
            // compile body with extended environment
            let (mut body_instrs, si_end) = compile_to_instrs(body, &cur_env, cur_si);
            instrs.append(&mut body_instrs);
            (instrs, si_end)
        }
    }
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        panic!("Usage: cargo run -- <input.snek> <output.s>");
    }
    let in_name = &args[1];
    let out_name = &args[2];

    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    let sexp = parse(&in_contents).unwrap();
    let expr = parse_expr(&sexp);

    let env: HashMap<String, i32> = HashMap::new();
    let (instrs, si_end) = compile_to_instrs(&expr, &env, 2);

    let used_slots = if si_end > 2 { (si_end - 2) } else { 0 };
    let bytes = 8 * used_slots;

    let mut asm_program = String::new();
    asm_program.push_str("section .text\n");
    asm_program.push_str("global our_code_starts_here\n");
    asm_program.push_str("our_code_starts_here:\n");
    if bytes > 0 {
        asm_program.push_str(&format!("  sub rsp, {}\n", bytes));
    }
    for i in instrs.iter() {
        asm_program.push_str("  ");
        asm_program.push_str(i);
        asm_program.push_str("\n");
    }
    if bytes > 0 {
        asm_program.push_str(&format!("  add rsp, {}\n", bytes));
    }
    asm_program.push_str("  ret\n");

    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}