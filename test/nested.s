section .text
global our_code_starts_here
our_code_starts_here:
  sub rsp, 24
  mov rax, 5
  mov [rsp-16], rax
  mov rax, [rsp-16]
  mov [rsp-24], rax
  mov rax, 10
  mov rcx, [rsp-24]
  add rax, rcx
  mov [rsp-24], rax
  mov rax, [rsp-16]
  mov [rsp-32], rax
  mov rax, [rsp-24]
  mov rcx, [rsp-32]
  imul rax, rcx
  add rsp, 24
  ret
