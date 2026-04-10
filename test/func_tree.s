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

fun_node:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, [rbp+24]
  mov [rbp-16], rax
  mov rax, [rbp+32]
  mov rbx, qword [rbp-16]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-16]
  jo snek_error_overflow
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
  sub rsp, 80
  mov [rbp-8], rdi
  mov rax, 2
  mov [rbp-16], rax
  mov rax, 4
  mov [rbp-24], rax
  mov rax, 0
  mov [rbp-32], rax
  mov rax, 0
  mov [rbp-40], rax
  sub rsp, 8
  mov rax, [rbp-40]
  push rax
  mov rax, [rbp-32]
  push rax
  mov rax, [rbp-24]
  push rax
  call fun_node
  add rsp, 32
  mov [rbp-24], rax
  mov rax, 6
  mov [rbp-56], rax
  mov rax, 0
  mov [rbp-64], rax
  mov rax, 0
  mov [rbp-72], rax
  sub rsp, 8
  mov rax, [rbp-72]
  push rax
  mov rax, [rbp-64]
  push rax
  mov rax, [rbp-56]
  push rax
  call fun_node
  add rsp, 32
  mov [rbp-56], rax
  sub rsp, 8
  mov rax, [rbp-56]
  push rax
  mov rax, [rbp-24]
  push rax
  mov rax, [rbp-16]
  push rax
  call fun_node
  add rsp, 32
  add rsp, 80
  pop rbp
  ret
