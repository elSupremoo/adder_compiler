section .text
global our_code_starts_here
extern snek_error
extern snek_print
snek_error_invalid_arg:
  mov rdi, 1
  call snek_error
  ret
snek_error_overflow:
  mov rdi, 2
  call snek_error
  ret

fun_negate_num:
  push rbp
  mov rbp, rsp
  mov rax, [rbp+16]
  test rax, 1
  jnz snek_error_invalid_arg
  neg rax
  jo snek_error_overflow
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov [rbp-8], rdi
  mov rax, 14
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_negate_num
  add rsp, 16
  add rsp, 16
  pop rbp
  ret
