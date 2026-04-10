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

fun_a:
  push rbp
  mov rbp, rsp
  mov rax, [rbp+16]
  pop rbp
  ret

fun_b:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, 2
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-8]
  jo snek_error_overflow
  add rsp, 16
  pop rbp
  ret

fun_c:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, 4
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-8]
  jo snek_error_overflow
  add rsp, 16
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 32
  mov [rbp-8], rdi
  mov rax, 10
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_a
  add rsp, 16
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_b
  add rsp, 16
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_c
  add rsp, 16
  add rsp, 32
  pop rbp
  ret
