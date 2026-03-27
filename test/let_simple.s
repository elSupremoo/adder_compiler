section .text
global our_code_starts_here
our_code_starts_here:
  sub rsp, 16
  mov rax, 5
  mov [rsp-16], rax
  mov rax, [rsp-16]
  mov [rsp-24], rax
  mov rax, [rsp-16]
  mov rcx, [rsp-24]
  add rax, rcx
  add rsp, 16
  ret
