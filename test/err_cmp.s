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
  sub rsp, 16
  mov [rbp-8], rdi
  mov rax, 10
  mov [rbp-16], rax
  mov rax, 3
  mov rbx, qword [rbp-16]
  mov rcx, rbx
  xor rcx, rax
  test rcx, 1
  jnz snek_error_invalid_arg
  cmp rbx, rax
  je eq_true_0
  mov rax, 1
  jmp eq_end_1
  eq_true_0:
  mov rax, 3
  eq_end_1:
  add rsp, 16
  pop rbp
  ret
