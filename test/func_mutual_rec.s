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

fun_iseven:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, 0
  mov rbx, qword [rbp-8]
  mov rcx, rbx
  xor rcx, rax
  test rcx, 1
  jnz snek_error_invalid_arg
  cmp rbx, rax
  je eq_true_2
  mov rax, 1
  jmp eq_end_3
  eq_true_2:
  mov rax, 3
  eq_end_3:
  cmp rax, 1
  je if_else_0
  mov rax, 3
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
  call fun_isodd
  add rsp, 16
  if_end_1:
  add rsp, 16
  pop rbp
  ret

fun_isodd:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov [rbp-8], rax
  mov rax, 0
  mov rbx, qword [rbp-8]
  mov rcx, rbx
  xor rcx, rax
  test rcx, 1
  jnz snek_error_invalid_arg
  cmp rbx, rax
  je eq_true_6
  mov rax, 1
  jmp eq_end_7
  eq_true_6:
  mov rax, 3
  eq_end_7:
  cmp rax, 1
  je if_else_4
  mov rax, 1
  jmp if_end_5
  if_else_4:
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
  call fun_iseven
  add rsp, 16
  if_end_5:
  add rsp, 16
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov [rbp-8], rdi
  mov rax, 8
  mov [rbp-16], rax
  sub rsp, 8
  mov rax, [rbp-16]
  push rax
  call fun_iseven
  add rsp, 16
  add rsp, 16
  pop rbp
  ret
