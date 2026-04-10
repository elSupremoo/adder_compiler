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

fun_dist:
  push rbp
  mov rbp, rsp
  sub rsp, 32
  mov rax, [rbp+32]
  mov [rbp-8], rax
  mov rax, [rbp+16]
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  mov rcx, rax
  mov rax, qword [rbp-8]
  sub rax, rcx
  jo snek_error_overflow
  mov [rbp-8], rax
  mov rax, [rbp+40]
  mov [rbp-16], rax
  mov rax, [rbp+24]
  mov rbx, qword [rbp-16]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  mov rcx, rax
  mov rax, qword [rbp-16]
  sub rax, rcx
  jo snek_error_overflow
  mov [rbp-16], rax
  mov rax, [rbp-8]
  mov [rbp-24], rax
  mov rax, [rbp-8]
  mov rbx, qword [rbp-24]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  sar rax, 1
  imul rax, qword [rbp-24]
  jo snek_error_overflow
  mov [rbp-24], rax
  mov rax, [rbp-16]
  mov [rbp-32], rax
  mov rax, [rbp-16]
  mov rbx, qword [rbp-32]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  sar rax, 1
  imul rax, qword [rbp-32]
  jo snek_error_overflow
  mov rbx, qword [rbp-24]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-24]
  jo snek_error_overflow
  add rsp, 32
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 48
  mov [rbp-8], rdi
  mov rax, 2
  mov [rbp-16], rax
  mov rax, 4
  mov [rbp-24], rax
  mov rax, 8
  mov [rbp-32], rax
  mov rax, 12
  mov [rbp-40], rax
  mov rax, [rbp-40]
  push rax
  mov rax, [rbp-32]
  push rax
  mov rax, [rbp-24]
  push rax
  mov rax, [rbp-16]
  push rax
  call fun_dist
  add rsp, 32
  add rsp, 48
  pop rbp
  ret
