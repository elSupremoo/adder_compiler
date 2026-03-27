section .text
global our_code_starts_here
our_code_starts_here:
  sub rsp, 16
  mov rax, 2
  mov [rsp-16], rax
  mov rax, 3
  mov rcx, [rsp-16]
  imul rax, rcx
  mov [rsp-24], rax
  mov rax, 3
  mov rcx, [rsp-24]
  add rax, rcx
  add rsp, 16
  ret
