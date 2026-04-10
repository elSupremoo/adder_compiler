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

fun_foo:
  push rbp
  mov rbp, rsp
  sub rsp, 16
  mov rax, [rbp+16]
  mov rdi, rax
  call snek_print
  mov [rbp-8], rax
  mov rax, [rbp+24]
  mov rdi, rax
  call snek_print
  mov rbx, qword [rbp-8]
  test rbx, 1
  jnz snek_error_invalid_arg
  test rax, 1
  jnz snek_error_invalid_arg
  add rax, qword [rbp-8]
  jo snek_error_overflow
  add rsp, 16
  pop rbp
  ret

our_code_starts_here:
  push rbp
  mov rbp, rsp
  sub rsp, 32
  mov [rbp-8], rdi
  mov rax, 20
  mov [rbp-16], rax
  mov rax, 40
  mov [rbp-24], rax
  mov rax, [rbp-24]
  push rax
  mov rax, [rbp-16]
  push rax
  call fun_foo
  add rsp, 16
  add rsp, 32
  pop rbp
  ret
