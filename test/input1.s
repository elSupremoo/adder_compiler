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
  mov rax, [rsp-8]
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, 2
  jo snek_error_overflow
  add rsp, 16
  ret
