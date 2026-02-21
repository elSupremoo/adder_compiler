// This tells the Rust compiler that it needs to link against an external C-style library.
// In our Makefile, we create `libour_code.a` from our assembled machine code, which satisfies this.
#[link(name = "our_code")]
extern "C" {
    // This defines the signature of the function we wrote in our assembly file.
    // The "\x01" is a MacOS specific requirement to prevent the linker from prepending an extra underscore.
    #[link_name = "\x01our_code_starts_here"]
    fn our_code_starts_here() -> i64;
}

/// This is the actual program that the user runs from their terminal.
fn main() {
    // Calling external assembly code is inherently unsafe in Rust because the Rust compiler 
    // cannot verify memory safety or types inside the assembly. We wrap it in an `unsafe` block.
    let i: i64 = unsafe {
        our_code_starts_here()
    };
    
    // The assembly function puts the final answer in the `rax` register and calls `ret`.
    // Rust automatically takes the value from `rax` and binds it to the variable `i`, which we then print!
    println!("{i}");
}