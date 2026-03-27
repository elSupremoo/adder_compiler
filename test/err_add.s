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
  mov rax, 1
  mov rbx, qword [rsp-16]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rsp-16]
  jo snek_error_overflow
  add rsp, 16
  ret
