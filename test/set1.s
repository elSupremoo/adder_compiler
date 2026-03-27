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
  sub rsp, 32
  mov [rsp-8], rdi
  mov rax, 2
  mov [rsp-16], rax
  mov rax, [rsp-16]
  mov [rsp-24], rax
  mov rax, 2
  mov rbx, qword [rsp-24]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rsp-24]
  jo snek_error_overflow
  mov [rsp-16], rax
  mov rax, [rsp-16]
  add rsp, 32
  ret
