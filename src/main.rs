use std::fs::File;
use std::env;
use std::io::prelude::*;
use std::collections::HashSet;

use sexp::*;
use sexp::Atom::*;
use im::HashMap;

#[derive(Debug, Clone)]
enum UnOp {
    Add1, Sub1, Negate, IsNum, IsBool, Print,
}

#[derive(Debug, Clone)]
enum BinOp {
    Plus, Minus, Times,
    Less, Greater, LessEq, GreaterEq, Equal,
}

#[derive(Debug, Clone)]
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
    Call(String, Vec<Expr>),
}

#[derive(Debug)]
struct Definition {
    name: String,
    params: Vec<String>,
    body: Expr,
}

#[derive(Debug)]
struct Program {
    defns: Vec<Definition>,
    main: Expr,
}

fn parse_program(s: &Sexp) -> Program {
    match s {
        Sexp::List(items) => {
            let mut defns = vec![];
            let mut main_expr = None;
            
            for item in items {
                if let Some(defn) = try_parse_defn(item) {
                    if main_expr.is_some() {
                        panic!("Definition after main expression");
                    }
                    defns.push(defn);
                } else if main_expr.is_none() {
                    main_expr = Some(parse_expr(item));
                } else {
                    panic!("Multiple main expressions");
                }
            }
            
            Program {
                defns,
                main: main_expr.expect("No main expression"),
            }
        }
        _ => panic!("Invalid program"),
    }
}

fn try_parse_defn(s: &Sexp) -> Option<Definition> {
    match s {
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(fun)), Sexp::List(signature), body] if fun == "fun" => {
                match &signature[..] {
                    [Sexp::Atom(S(name)), params @ ..] => {
                        let param_names: Vec<String> = params.iter().map(|p| {
                            match p {
                                Sexp::Atom(S(name)) => name.clone(),
                                _ => panic!("Invalid parameter"),
                            }
                        }).collect();
                        
                        let mut set = HashSet::new();
                        for p in &param_names {
                            if !set.insert(p) {
                                panic!("Duplicate parameter");
                            }
                        }
                        
                        Some(Definition {
                            name: name.clone(),
                            params: param_names,
                            body: parse_expr(body),
                        })
                    }
                    _ => None,
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn parse_bind(s: &Sexp) -> (String, Expr) {
    match s {
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(name)), expr] => {
                let reserved = ["true", "false", "input", "let", "set!", "if", "block", "loop", "break", "print"];
                if reserved.contains(&name.as_str()) {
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
                Sexp::Atom(S(op)) if op == "print" => Expr::UnOp(UnOp::Print, Box::new(parse_expr(&vec[1]))),
                Sexp::Atom(S(op)) if op == "+" => Expr::BinOp(BinOp::Plus, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "-" => Expr::BinOp(BinOp::Minus, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "*" => Expr::BinOp(BinOp::Times, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "<" => Expr::BinOp(BinOp::Less, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == ">" => Expr::BinOp(BinOp::Greater, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "<=" => Expr::BinOp(BinOp::LessEq, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == ">=" => Expr::BinOp(BinOp::GreaterEq, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(op)) if op == "=" => Expr::BinOp(BinOp::Equal, Box::new(parse_expr(&vec[1])), Box::new(parse_expr(&vec[2]))),
                Sexp::Atom(S(name)) => {
                    let mut args = Vec::new();
                    for e in vec[1..].iter() {
                        args.push(parse_expr(e));
                    }
                    Expr::Call(name.clone(), args)
                }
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
    fn_env: &std::collections::HashMap<String, usize>,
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
            instrs.push("mov rax, [rbp-8]".to_string());
            (instrs, si)
        }
        Expr::Id(name) => {
            match env.get(name) {
                Some(slot) => {
                    if *slot < 0 {
                        instrs.push(format!("mov rax, [rbp+{}]", 8 * -slot));
                    } else {
                        instrs.push(format!("mov rax, [rbp-{}]", 8 * slot));
                    }
                    (instrs, si)
                }
                None => panic!("Unbound variable identifier {}", name),
            }
        }
        Expr::Set(name, val) => {
            match env.get(name) {
                Some(slot) => {
                    let (mut val_instrs, si2) = compile_to_instrs(val, env, fn_env, si, l_counter, b_target);
                    instrs.append(&mut val_instrs);
                    if *slot < 0 {
                        instrs.push(format!("mov [rbp+{}], rax", 8 * -slot));
                    } else {
                        instrs.push(format!("mov [rbp-{}], rax", 8 * slot));
                    }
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
                let (mut b_instrs, si2) = compile_to_instrs(expr, &cur_env, fn_env, cur_si, l_counter, b_target);
                instrs.append(&mut b_instrs);
                instrs.push(format!("mov [rbp-{}], rax", 8 * cur_si));
                cur_env = cur_env.update(name.clone(), cur_si);
                locals.insert(name.clone());
                cur_si += 1;
                max_si = max_si.max(si2).max(cur_si);
            }
            let (mut body_instrs, si_end) = compile_to_instrs(body, &cur_env, fn_env, cur_si, l_counter, b_target);
            instrs.append(&mut body_instrs);
            max_si = max_si.max(si_end);
            (instrs, max_si)
        }
        Expr::Block(exprs) => {
            let mut max_si = si;
            for expr in exprs {
                let (mut e_instrs, si2) = compile_to_instrs(expr, env, fn_env, si, l_counter, b_target);
                instrs.append(&mut e_instrs);
                max_si = max_si.max(si2);
            }
            (instrs, max_si)
        }
        Expr::If(cond, thn, els) => {
            let else_label = new_label(l_counter, "if_else");
            let end_label = new_label(l_counter, "if_end");
            let (mut cond_instrs, cond_si) = compile_to_instrs(cond, env, fn_env, si, l_counter, b_target);
            instrs.append(&mut cond_instrs);
            instrs.push("cmp rax, 1".to_string()); // check if false
            instrs.push(format!("je {}", else_label));
            
            let (mut thn_instrs, thn_si) = compile_to_instrs(thn, env, fn_env, si, l_counter, b_target);
            instrs.append(&mut thn_instrs);
            instrs.push(format!("jmp {}", end_label));
            
            instrs.push(format!("{}:", else_label));
            let (mut els_instrs, els_si) = compile_to_instrs(els, env, fn_env, si, l_counter, b_target);
            instrs.append(&mut els_instrs);
            instrs.push(format!("{}:", end_label));
            
            (instrs, cond_si.max(thn_si).max(els_si))
        }
        Expr::Loop(body) => {
            let loop_start = new_label(l_counter, "loop_start");
            let loop_end = new_label(l_counter, "loop_end");
            instrs.push(format!("{}:", loop_start));
            let (mut body_instrs, b_si) = compile_to_instrs(body, env, fn_env, si, l_counter, &Some(loop_end.clone()));
            instrs.append(&mut body_instrs);
            instrs.push(format!("jmp {}", loop_start));
            instrs.push(format!("{}:", loop_end));
            (instrs, b_si)
        }
        Expr::Break(e) => {
            match b_target {
                Some(label) => {
                    let (mut e_instrs, e_si) = compile_to_instrs(e, env, fn_env, si, l_counter, b_target);
                    instrs.append(&mut e_instrs);
                    instrs.push(format!("jmp {}", label));
                    (instrs, e_si)
                }
                None => panic!("break outside of loop"),
            }
        }
        Expr::UnOp(op, sub) => {
            let (mut sub_instrs, si2) = compile_to_instrs(sub, env, fn_env, si, l_counter, b_target);
            instrs.append(&mut sub_instrs);
            match op {
                UnOp::Print => {
                    instrs.push("mov rdi, rax".to_string());
                    instrs.push("call snek_print".to_string());
                }
                UnOp::Add1 | UnOp::Sub1 | UnOp::Negate => {
                    instrs.push("test rax, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string());
                    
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
            let (mut left_instrs, si1) = compile_to_instrs(left, env, fn_env, si, l_counter, b_target);
            instrs.append(&mut left_instrs);
            instrs.push(format!("mov [rbp-{}], rax", 8 * si)); // push left
            let (mut right_instrs, si2) = compile_to_instrs(right, env, fn_env, si + 1, l_counter, b_target);
            instrs.append(&mut right_instrs);
            let left_op = format!("qword [rbp-{}]", 8 * si);
            
            match op {
                BinOp::Plus | BinOp::Minus | BinOp::Times => {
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
                            instrs.push("sar rax, 1".to_string());
                            instrs.push(format!("imul rax, {}", left_op));
                            instrs.push("jo snek_error_overflow".to_string());
                        }
                        _ => unreachable!(),
                    }
                }
                BinOp::Equal => {
                    let true_label = new_label(l_counter, "eq_true");
                    let end_label = new_label(l_counter, "eq_end");
                    instrs.push(format!("mov rbx, {}", left_op));
                    
                    instrs.push("mov rcx, rbx".to_string());
                    instrs.push("xor rcx, rax".to_string());
                    instrs.push("test rcx, 1".to_string());
                    instrs.push("jnz snek_error_invalid_arg".to_string());
                    
                    instrs.push("cmp rbx, rax".to_string());
                    instrs.push(format!("je {}", true_label));
                    instrs.push("mov rax, 1".to_string());
                    instrs.push(format!("jmp {}", end_label));
                    instrs.push(format!("{}:", true_label));
                    instrs.push("mov rax, 3".to_string());
                    instrs.push(format!("{}:", end_label));
                }
                BinOp::Less | BinOp::Greater | BinOp::LessEq | BinOp::GreaterEq => {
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
            (instrs, si1.max(si2))
        }
        Expr::Call(name, args) => {
            match fn_env.get(name) {
                Some(arity) => {
                    if *arity != args.len() {
                        panic!("Wrong number of arguments");
                    }
                }
                None => panic!("Function {} undefined", name),
            }

            let mut max_si = si;
            let mut args_sis = Vec::new();
            
            for arg in args.iter() {
                let (mut arg_instrs, arg_si) = compile_to_instrs(arg, env, fn_env, max_si, l_counter, b_target);
                instrs.append(&mut arg_instrs);
                instrs.push(format!("mov [rbp-{}], rax", 8 * max_si));
                args_sis.push(max_si);
                max_si = max_si.max(arg_si) + 1;
            }
            
            let padding = if args.len() % 2 != 0 { 8 } else { 0 };
            if padding > 0 {
                instrs.push(format!("sub rsp, {}", padding));
            }
            
            for slot in args_sis.iter().rev() {
                instrs.push(format!("mov rax, [rbp-{}]", 8 * slot));
                instrs.push("push rax".to_string());
            }
            
            instrs.push(format!("call fun_{}", name));
            
            let total_cleanup = args.len() * 8 + padding;
            if total_cleanup > 0 {
                instrs.push(format!("add rsp, {}", total_cleanup));
            }
            
            (instrs, max_si)
        }
    }
}

fn compile_defn(defn: &Definition, fn_env: &std::collections::HashMap<String, usize>, label_counter: &mut i32) -> String {
    let mut instrs = vec![];
    instrs.push(format!("fun_{}:", defn.name));
    instrs.push("  push rbp".to_string());
    instrs.push("  mov rbp, rsp".to_string());
    
    let mut env = HashMap::new();
    for (i, param) in defn.params.iter().enumerate() {
        env.insert(param.clone(), -(2 + i as i32));
    }
    
    let (body_instrs, si_end) = compile_to_instrs(&defn.body, &env, fn_env, 1, label_counter, &None);
    
    let used_slots = si_end.max(1) - 1;
    let mut bytes = 8 * used_slots;
    if bytes % 16 != 0 {
        bytes += 8;
    }
    
    if bytes > 0 {
        instrs.push(format!("  sub rsp, {}", bytes));
    }
    
    for ins in body_instrs {
        instrs.push(format!("  {}", ins));
    }
    
    if bytes > 0 {
        instrs.push(format!("  add rsp, {}", bytes));
    }
    
    instrs.push("  pop rbp".to_string());
    instrs.push("  ret".to_string());
    
    instrs.join("\n")
}

fn compile_program(prog: &Program) -> String {
    let mut label_counter = 0;
    let mut asm = vec![];

    let mut fn_env = std::collections::HashMap::new();
    for defn in &prog.defns {
        if fn_env.contains_key(&defn.name) {
            panic!("Duplicate function");
        }
        fn_env.insert(defn.name.clone(), defn.params.len());
    }
    
    asm.push("section .text".to_string());
    asm.push("global our_code_starts_here".to_string());
    asm.push("extern snek_error".to_string());
    asm.push("extern snek_print".to_string());
    
    asm.push("snek_error_invalid_arg:".to_string());
    asm.push("  mov rdi, 1".to_string());
    asm.push("  call snek_error".to_string());
    asm.push("  ret".to_string());
    
    asm.push("snek_error_overflow:".to_string());
    asm.push("  mov rdi, 2".to_string());
    asm.push("  call snek_error".to_string());
    asm.push("  ret\n".to_string());

    for defn in &prog.defns {
        asm.push(compile_defn(defn, &fn_env, &mut label_counter));
        asm.push("".to_string());
    }
    
    asm.push("our_code_starts_here:".to_string());
    asm.push("  push rbp".to_string());
    asm.push("  mov rbp, rsp".to_string());
    
    let empty_env = HashMap::new();
    let (body_instrs, si_end) = compile_to_instrs(&prog.main, &empty_env, &fn_env, 2, &mut label_counter, &None);
    
    let used_slots = si_end.max(2) - 1; 
    let mut bytes = 8 * used_slots;
    if bytes % 16 != 0 {
        bytes += 8;
    }
    
    if bytes > 0 {
        asm.push(format!("  sub rsp, {}", bytes));
    }
    
    asm.push("  mov [rbp-8], rdi".to_string());
    
    for ins in body_instrs {
        asm.push(format!("  {}", ins));
    }
    
    if bytes > 0 {
        asm.push(format!("  add rsp, {}", bytes));
    }
    
    asm.push("  pop rbp".to_string());
    asm.push("  ret\n".to_string());
    
    asm.join("\n")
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

    let in_contents = format!("({})", in_contents);
    let sexp = parse(&in_contents).unwrap();
    let prog = parse_program(&sexp);

    let asm_program = compile_program(&prog);

    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}