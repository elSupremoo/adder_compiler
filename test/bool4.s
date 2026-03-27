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
  and rax, 1
  cmp rax, 0
  je isnum_true_0
  mov rax, 1
  jmp isnum_end_1
  isnum_true_0:
  mov rax, 3
  isnum_end_1:
  add rsp, 16
  ret
