use std::fs::File;
use std::env;
use std::io::prelude::*;
use std::collections::HashSet;

use sexp::*;
use sexp::Atom::*;
use im::HashMap;

enum UnOp {
    Add1, Sub1, Negate, IsNum, IsBool,
}

enum BinOp {
    Plus, Minus, Times,
    Less, Greater, LessEq, GreaterEq, Equal,
}

enum Expr {
    Number(i32),
    Bool(bool),
    Input,
    Id(String),
    Let(Vec<(String, Expr)>, Box<Expr>),
    UnOp(UnOp, Box<Expr>),
    BinOp(BinOp, Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Block(Vec<Expr>),
    Loop(Box<Expr>),
    Break(Box<Expr>),
    Set(String, Box<Expr>),
}

fn parse_bind(s: &Sexp) -> (String, Expr) {
    match s {
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(name)), expr] => {
                if name == "true" || name == "false" || name == "input" || name == "let" || name == "set!" || name == "if" || name == "block" || name == "loop" || name == "break" {
                    panic!("Invalid keyword inside bind: {}", name);
                }
                (name.clone(), parse_expr(expr))
            },
            _ => panic!("Invalid"),
        },
        _ => panic!("Invalid"),
    }
}

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => Expr::Number(i32::try_from(*n).unwrap()),
        Sexp::Atom(S(name)) => {
            if name == "true" {
                Expr::Bool(true)
            } else if name == "false" {
                Expr::Bool(false)
            } else if name == "input" {
                Expr::Input
            } else {
                Expr::Id(name.clone())
            }
        },
        Sexp::List(vec) => {
            if vec.is_empty() { return panic!("Invalid empty list"); }
            match &vec[0] {
                Sexp::Atom(S(op)) if op == "let" => {
                    match &vec[..] {
                        [_, Sexp::List(binds), body] => {
                            if binds.is_empty() {
                                panic!("Invalid syntax inside let: no bindings");
                            }
                            let mut parsed: Vec<(String, Expr)> = Vec::new();
                            for b in binds.iter() {
                                parsed.push(parse_bind(b));
                            }
                            Expr::Let(parsed, Box::new(parse_expr(body)))
                        }
                        _ => panic!("Invalid let"),
                    }
                }
                Sexp::Atom(S(op)) if op == "set!" => {
                    match &vec[..] {
                        [_, Sexp::Atom(S(name)), val] => {
                            Expr::Set(name.clone(), Box::new(parse_expr(val)))
                        }
                        _ => panic!("Invalid set! syntax"),
                    }
                }
                Sexp::Atom(S(op)) if op == "if" => {
                    match &vec[..] {
                        [_, cond, then_e, else_e] => {
                            Expr::If(Box::new(parse_expr(cond)), Box::new(parse_expr(then_e)), Box::new(parse_expr(else_e)))
                        }
                        _ => panic!("Invalid if syntax"),
                    }
                }
                Sexp::Atom(S(op)) if op == "block" => {
                    if vec.len() < 2 {
                        panic!("Invalid block syntax: needs at least one expression");
                    }
                    let mut exprs = Vec::new();
                    for e in vec[1..].iter() {
                        exprs.push(parse_expr(e));
                    }
                    Expr::Block(exprs)
                }
                Sexp::Atom(S(op)) if op == "loop" => {
                    match &vec[..] {
                        [_, body] => Expr::Loop(Box::new(parse_expr(body))),
                        _ => panic!("Invalid loop syntax"),
                    }
                }
                Sexp::Atom(S(op)) if op == "break" => {
                    match &vec[..] {
                        [_, body] => Expr::Break(Box::new(parse_expr(body))),
                        _ => panic!("Invalid break syntax"),
                    }
                }
                Sexp::Atom(S(op)) if op == "add1" => Expr::UnOp(UnOp::Add1, Box::new(parse_expr(&vec[1]))),
                Sexp::Atom(S(op)) if op == "sub1" => Expr::UnOp(UnOp::Sub1, Box::new(parse_expr(&vec[1]))),
                Sexp::Atom(S(op)) if op == "negate" => Expr::UnOp(UnOp::Negate, Box::new(parse_expr(&vec[1]))),
                Sexp::Atom(S(op)) if op == "isnum" => Expr::UnOp(UnOp::IsNum, Box::new(parse_expr(&vec[1]))),
                Sexp::Atom(S(op)) if op == "isbool" => Expr::UnOp(UnOp::IsBool, Box::new(parse_expr(&vec[1]))),
                Sexp::Atom(S(op)) if op == "+" => Expr::BinOp(BinOp::Plus, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "-" => Expr::BinOp(BinOp::Minus, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "*" => Expr::BinOp(BinOp::Times, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "<" => Expr::BinOp(BinOp::Less, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == ">" => Expr::BinOp(BinOp::Greater, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "<=" => Expr::BinOp(BinOp::LessEq, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == ">=" => Expr::BinOp(BinOp::GreaterEq, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "=" => Expr::BinOp(BinOp::Equal, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                _ => panic!("Invalid syntax: {:?}", s),
            }
        },
        _ => panic!("Invalid"),
    }
}

fn new_label(l_counter: &mut i32, name: &str) -> String {
    let current = *l_counter;
    *l_counter += 1;
    format!("{name}_{current}")
}

fn compile_to_instrs(
    e: &Expr,
    env: &HashMap<String, i32>,
    si: i32,
    l_counter: &mut i32,
    b_target: &Option<String>
) -> (Vec<String>, i32) {
    let mut instrs: Vec<String> = Vec::new();

    match e {
        Expr::Number(n) => {
            let tagged = (*n as i64) << 1;
            instrs.push(format!("mov rax, {}", tagged));
            (instrs, si)
        }
        Expr::Bool(b) => {
            if *b {
                instrs.push("mov rax, 3".to_string());
            } else {
                instrs.push("mov rax, 1".to_string());
            }
            (instrs, si)
        }
        Expr::Input => {
            // we will store input at the first reserved stack slot at start of program, e.g. [rsp - 8]
            instrs.push("mov rax, [rsp-8]".to_string());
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
        Expr::Set(name, val) => {
            match env.get(name) {
                Some(slot) => {
                    let (mut val_instrs, si2) = compile_to_instrs(val, env, si, l_counter, b_target);
                    instrs.append(&mut val_instrs);
                    instrs.push(format!("mov [rsp-{}], rax", 8 * slot));
                    (instrs, si2)
                }
                None => panic!("Unbound variable identifier {}", name),
            }
        }
        Expr::Let(binds, body) => {
            let mut cur_env = env.clone();
            let mut cur_si = si;
            let mut max_si = si;
            let mut locals = HashSet::new();
            for (name, expr) in binds.iter() {
                if locals.contains(name) { panic!("Duplicate binding"); }
                let (mut b_instrs, si2) = compile_to_instrs(expr, &cur_env, cur_si, l_counter, b_target);
                instrs.append(&mut b_instrs);
                instrs.push(format!("mov [rsp-{}], rax", 8 * cur_si));
                cur_env = cur_env.update(name.clone(), cur_si);
                locals.insert(name.clone());
                cur_si += 1;
                max_si = max_si.max(si2).max(cur_si);
            }
            let (mut body_instrs, si_end) = compile_to_instrs(body, &cur_env, cur_si, l_counter, b_target);
            instrs.append(&mut body_instrs);
            max_si = max_si.max(si_end);
            (instrs, max_si)
        }
        Expr::Block(exprs) => {
            let mut max_si = si;
            for expr in exprs {
                let (mut e_instrs, si2) = compile_to_instrs(expr, env, si, l_counter, b_target);
                instrs.append(&mut e_instrs);
                max_si = max_si.max(si2);
            }
            (instrs, max_si)
        }
        Expr::If(cond, thn, els) => {
            let else_label = new_label(l_counter, "if_else");
            let end_label = new_label(l_counter, "if_end");
            let (mut cond_instrs, cond_si) = compile_to_instrs(cond, env, si, l_counter, b_target);
            instrs.append(&mut cond_instrs);
            instrs.push("cmp rax, 1".to_string()); // check if false
            instrs.push(format!("je {}", else_label));
            
            let (mut thn_instrs, thn_si) = compile_to_instrs(thn, env, si, l_counter, b_target);
            instrs.append(&mut thn_instrs);
            instrs.push(format!("jmp {}", end_label));
            
            instrs.push(format!("{}:", else_label));
            let (mut els_instrs, els_si) = compile_to_instrs(els, env, si, l_counter, b_target);
            instrs.append(&mut els_instrs);
            instrs.push(format!("{}:", end_label));
            
            (instrs, cond_si.max(thn_si).max(els_si))
        }
        Expr::Loop(body) => {
            let loop_start = new_label(l_counter, "loop_start");
            let loop_end = new_label(l_counter, "loop_end");
            instrs.push(format!("{}:", loop_start));
            let (mut body_instrs, b_si) = compile_to_instrs(body, env, si, l_counter, &Some(loop_end.clone()));
            instrs.append(&mut body_instrs);
            instrs.push(format!("jmp {}", loop_start));
            instrs.push(format!("{}:", loop_end));
            (instrs, b_si)
        }
        Expr::Break(e) => {
            match b_target {
                Some(label) => {
                    let (mut e_instrs, e_si) = compile_to_instrs(e, env, si, l_counter, b_target);
                    instrs.append(&mut e_instrs);
                    instrs.push(format!("jmp {}", label));
                    (instrs, e_si)
                }
                None => panic!("break outside of loop"),
            }
        }
        Expr::UnOp(op, sub) => {
            let (mut sub_instrs, si2) = compile_to_instrs(sub, env, si, l_counter, b_target);
            instrs.append(&mut sub_instrs);
            match op {
                UnOp::Add1 | UnOp::Sub1 | UnOp::Negate => {
                    // Check if number
                    instrs.push("test rax, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string()); // Must be a number (0 LSB)
                    
                    match op {
                        UnOp::Add1 => {
                            instrs.push("add rax, 2".to_string());
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        UnOp::Sub1 => {
                            instrs.push("sub rax, 2".to_string());
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        UnOp::Negate => {
                            instrs.push("neg rax".to_string());
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        _ => unreachable!(),
                    }
                }
                UnOp::IsNum => {
                    instrs.push("and rax, 1".to_string());
                    // if rax == 0, it was a number. We need 3 (true).
                    // if rax == 1, it was a bool. We need 1 (false).
                    let true_label = new_label(l_counter, "isnum_true");
                    let end_label = new_label(l_counter, "isnum_end");
                    instrs.push("cmp rax, 0".to_string());
                    instrs.push(format!("je {}", true_label));
                    instrs.push("mov rax, 1".to_string());
                    instrs.push(format!("jmp {}", end_label));
                    instrs.push(format!("{}:", true_label));
                    instrs.push("mov rax, 3".to_string());
                    instrs.push(format!("{}:", end_label));
                }
                UnOp::IsBool => {
                    instrs.push("and rax, 1".to_string());
                    // if rax == 1, it was a bool. We need 3 (true).
                    // if rax == 0, it was a num. We need 1 (false).
                    let true_label = new_label(l_counter, "isbool_true");
                    let end_label = new_label(l_counter, "isbool_end");
                    instrs.push("cmp rax, 1".to_string());
                    instrs.push(format!("je {}", true_label));
                    instrs.push("mov rax, 1".to_string());
                    instrs.push(format!("jmp {}", end_label));
                    instrs.push(format!("{}:", true_label));
                    instrs.push("mov rax, 3".to_string());
                    instrs.push(format!("{}:", end_label));
                }
            }
            (instrs, si2)
        }
        Expr::BinOp(op, left, right) => {
            let (mut left_instrs, si1) = compile_to_instrs(left, env, si, l_counter, b_target);
            instrs.append(&mut left_instrs);
            instrs.push(format!("mov [rsp-{}], rax", 8 * si)); // push left
            let (mut right_instrs, si2) = compile_to_instrs(right, env, si + 1, l_counter, b_target);
            instrs.append(&mut right_instrs);
            // Result of right is in rax
            let left_op = format!("qword [rsp-{}]", 8 * si);
            
            match op {
                BinOp::Plus | BinOp::Minus | BinOp::Times => {
                    // check both operands are numbers!
                    instrs.push(format!("mov rbx, {}", left_op));
                    instrs.push("test rbx, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string());
                    instrs.push("test rax, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string());
                    
                    match op {
                        BinOp::Plus => {
                            instrs.push(format!("add rax, {}", left_op));
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        BinOp::Minus => {
                            instrs.push("mov rcx, rax".to_string());
                            instrs.push(format!("mov rax, {}", left_op));
                            instrs.push("sub rax, rcx".to_string());
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        BinOp::Times => {
                            // Because both are tagged (n<<1) and (m<<1), multiplying gives (n*m)<<2.
                            // To maintain tag, we want (n*m)<<1.
                            
                            instrs.push("sar rax, 1".to_string()); // Keep negative numbers valid!
                            instrs.push(format!("imul rax, {}", left_op));
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        _ => unreachable!(),
                    }
                }
                BinOp::Equal => {
                    // Types must match. If logic: rax and rbx must have same LSB tag.
                    let true_label = new_label(l_counter, "eq_true");
                    let end_label = new_label(l_counter, "eq_end");
                    instrs.push(format!("mov rbx, {}", left_op));
                    
                    // check tags match
                    instrs.push("mov rcx, rbx".to_string());
                    instrs.push("xor rcx, rax".to_string());
                    instrs.push("test rcx, 1".to_string()); // diff in tag -> not 0
                    instrs.push("jnz snek_error_invalid_arg".to_string()); // types differ
                    
                    instrs.push("cmp rbx, rax".to_string());
                    instrs.push(format!("je {}", true_label));
                    instrs.push("mov rax, 1".to_string()); // false
                    instrs.push(format!("jmp {}", end_label));
                    instrs.push(format!("{}:", true_label));
                    instrs.push("mov rax, 3".to_string()); // true
                    instrs.push(format!("{}:", end_label));
                }
                BinOp::Less | BinOp::Greater | BinOp::LessEq | BinOp::GreaterEq => {
                    // For comparison, both must be numbers
                    instrs.push(format!("mov rbx, {}", left_op));
                    instrs.push("test rbx, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string());
                    instrs.push("test rax, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string());
                    
                    let true_label = new_label(l_counter, "cmp_true");
                    let end_label = new_label(l_counter, "cmp_end");
                    instrs.push("cmp rbx, rax".to_string());
                    match op {
                        BinOp::Less => instrs.push(format!("jl {}", true_label)),
                        BinOp::Greater => instrs.push(format!("jg {}", true_label)),
                        BinOp::LessEq => instrs.push(format!("jle {}", true_label)),
                        BinOp::GreaterEq => instrs.push(format!("jge {}", true_label)),
                        _ => unreachable!(),
                    }
                    instrs.push("mov rax, 1".to_string()); // false
                    instrs.push(format!("jmp {}", end_label));
                    instrs.push(format!("{}:", true_label));
                    instrs.push("mov rax, 3".to_string()); // true
                    instrs.push(format!("{}:", end_label));
                }
            }
            (instrs, si2)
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
    let mut l_counter = 0;
    let b_target = None;
    // We start compiling at si=2 because 1 is reserved for input
    let (instrs, mut si_end) = compile_to_instrs(&expr, &env, 2, &mut l_counter, &b_target);

    si_end = si_end.max(2);
    // Align stack: if slots is odd, pad to even for 16-byte alignment, 
    // although our_code_starts_here handles alignment if necessary.
    let used_slots = si_end - 1;
    let mut bytes = 8 * used_slots;
    if bytes % 16 != 0 {
        bytes += 8;
    }

    let mut asm_program = String::new();
    asm_program.push_str("section .text\n");
    asm_program.push_str("global our_code_starts_here\n");
    asm_program.push_str("extern snek_error\n");

    // Implement error handlers cleanly
    asm_program.push_str("snek_error_invalid_arg:\n");
    asm_program.push_str("  mov rdi, 1\n");
    asm_program.push_str("  push rbp\n  call snek_error\n  pop rbp\n  ret\n");

    asm_program.push_str("snek_error_overflow:\n");
    asm_program.push_str("  mov rdi, 2\n");
    asm_program.push_str("  push rbp\n  call snek_error\n  pop rbp\n  ret\n");

    asm_program.push_str("our_code_starts_here:\n");
    // allocate stack
    if bytes > 0 {
        asm_program.push_str(&format!("  sub rsp, {}\n", bytes));
    }
    // save input arg (RDI) into stack slot 1
    asm_program.push_str("  mov [rsp-8], rdi\n");
    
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