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

fun_echoprint:
  push rbp
  mov rbp, rsp
  mov rax, [rbp+16]
  mov rdi, rax
  call snek_print
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov [rbp-8], rdi
  mov rax, 200
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_echoprint
  add rsp, 16
  add rsp, 16
  pop rbp
  ret
