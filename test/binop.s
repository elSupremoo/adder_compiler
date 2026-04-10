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
  mov rax, 4
  mov [rbp-16], rax
  mov rax, 6
  mov rbx, qword [rbp-16]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  sar rax, 1
  imul rax, qword [rbp-16]
  jo snek_error_overflow
  mov [rbp-16], rax
  mov rax, 6
  mov rbx, qword [rbp-16]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-16]
  jo snek_error_overflow
  add rsp, 16
  pop rbp
  ret
