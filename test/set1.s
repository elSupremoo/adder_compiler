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
  mov rax, 2
  mov [rbp-16], rax
  mov rax, [rbp-16]
  mov [rbp-24], rax
  mov rax, 2
  mov rbx, qword [rbp-24]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-24]
  jo snek_error_overflow
  mov [rbp-16], rax
  mov rax, [rbp-16]
  add rsp, 32
  pop rbp
  ret
