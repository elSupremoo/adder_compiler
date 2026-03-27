section .text
global our_code_starts_here
extern snek_error
snek_error_invalid_arg:
  mov rdi, 1
  push rbp
  call snek_error
  pop rbp
  ret
snek_error_overflow:
  mov rdi, 2
  push rbp
  call snek_error
  pop rbp
  ret
our_code_starts_here:
  sub rsp, 16
  mov [rsp-8], rdi
  mov rax, 10
  mov [rsp-16], rax
  mov rax, 10
  mov rbx, qword [rsp-16]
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
  mov rax, 200
  jmp if_end_1
  if_else_0:
  mov rax, 400
  if_end_1:
  add rsp, 16
  ret
