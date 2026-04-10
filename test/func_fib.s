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

fun_fib:
  push rbp
  mov rbp, rsp
  sub rsp, 32
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, 2
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  cmp rbx, rax
  jle cmp_true_2
  mov rax, 1
  jmp cmp_end_3
  cmp_true_2:
  mov rax, 3
  cmp_end_3:
  cmp rax, 1
  je if_else_0
  mov rax, [rbp+16]
  jmp if_end_1
  if_else_0:
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, 2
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
  sub rsp, 8
  mov rax, [rbp-8]
  push rax
  call fun_fib
  add rsp, 16
  mov [rbp-8], rax
  mov rax, [rbp+16]
  mov [rbp-16], rax
  mov rax, 4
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
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_fib
  add rsp, 16
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-8]
  jo snek_error_overflow
  if_end_1:
  add rsp, 32
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov [rbp-8], rdi
  mov rax, 12
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_fib
  add rsp, 16
  add rsp, 16
  pop rbp
  ret
