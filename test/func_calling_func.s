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

fun_square:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, [rbp+16]
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  sar rax, 1
  imul rax, qword [rbp-8]
  jo snek_error_overflow
  add rsp, 16
  pop rbp
  ret

fun_quad:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  sub rsp, 8
  mov rax, [rbp-8]
  push rax
  call fun_square
  add rsp, 16
  mov [rbp-8], rax
  sub rsp, 8
  mov rax, [rbp-8]
  push rax
  call fun_square
  add rsp, 16
  add rsp, 16
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov [rbp-8], rdi
  mov rax, 6
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_quad
  add rsp, 16
  add rsp, 16
  pop rbp
  ret
