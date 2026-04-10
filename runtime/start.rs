use std::env;

#[link(name = "our_code")]
extern "C" {
    // The \x01 here prevents the Rust compiler from modifying the name.
    #[link_name = "\x01our_code_starts_here"]
    fn our_code_starts_here(input: i64) -> i64;
}

// We expose this specifically as snek_error to match the `call snek_error` instruction
#[export_name = "\x01snek_error"]
pub extern "C" fn snek_error(errcode: i64) {
    if errcode == 1 {
        eprintln!("invalid argument");
    } else if errcode == 2 {
        eprintln!("overflow");
    } else {
        eprintln!("an error occurred {}", errcode);
    }
    std::process::exit(1);
}

fn parse_input(input: &str) -> i64 {
    if input == "true" {
        3
    } else if input == "false" {
        1
    } else {
        let parsed = input.parse::<i64>().expect("invalid argument");
        // Tag numbers by shifting left by 1
        parsed << 1
    }
}

#[export_name = "\x01snek_print"]
pub extern "C" fn snek_print(val: i64) -> i64 {
    if val & 1 == 0 {
        // Tag ends with 0 -> Number
        println!("{}", val >> 1);
    } else if val == 3 {
        // Boolean true
        println!("true");
    } else if val == 1 {
        // Boolean false
        println!("false");
    } else {
        // Default failure case if we somehow corrupt the tag
        println!("unknown value: {}", val);
    }
    val
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let input = if args.len() == 2 {
        parse_input(&args[1])
    } else {
        // Default to 'false' if no input provided
        1 
    };

    let i: i64 = unsafe {
        our_code_starts_here(input)
    };
    
    snek_print(i);
}