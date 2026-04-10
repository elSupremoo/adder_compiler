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

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 32
  mov [rbp-8], rdi
  mov rax, 10
  mov [rbp-16], rax
  mov rax, 2
  mov [rbp-24], rax
  loop_start_0:
  mov rax, [rbp-16]
  mov [rbp-32], rax
  mov rax, 0
  mov rbx, qword [rbp-32]
  mov rcx, rbx
  xor rcx, rax
  test rcx, 1
  jnz snek_error_invalid_arg
  cmp rbx, rax
  je eq_true_4
  mov rax, 1
  jmp eq_end_5
  eq_true_4:
  mov rax, 3
  eq_end_5:
  cmp rax, 1
  je if_else_2
  mov rax, [rbp-24]
  jmp loop_end_1
  jmp if_end_3
  if_else_2:
  mov rax, [rbp-24]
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
  mov [rbp-24], rax
  mov rax, [rbp-16]
  mov [rbp-32], rax
  mov rax, 2
  mov rbx, qword [rbp-32]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  mov rcx, rax
  mov rax, qword [rbp-32]
  sub rax, rcx
  jo snek_error_overflow
  mov [rbp-16], rax
  if_end_3:
  jmp loop_start_0
  loop_end_1:
  add rsp, 32
  pop rbp
  ret
