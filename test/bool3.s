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
  mov rax, 3
  and rax, 1
  cmp rax, 1
  je isbool_true_0
  mov rax, 1
  jmp isbool_end_1
  isbool_true_0:
  mov rax, 3
  isbool_end_1:
  add rsp, 16
  ret
