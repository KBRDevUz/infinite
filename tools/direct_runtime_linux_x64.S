.intel_syntax noprefix
.text
.global print_int, print_bool, fail, flush
# r12 = output buffer, r13 = length, r14 = remaining frames, r15 = steps
# rax = value. All helper scratch registers are caller-saved.
print_int:
    sub rsp, 32
    lea rsi, [rsp+31]
    mov byte ptr [rsi], 10
    mov r8, rsi
    xor r9d, r9d
    test rax, rax
    jns .magnitude
    mov r9d, 1
    neg rax
.magnitude:
    mov ecx, 10
.digit:
    xor edx, edx
    div rcx
    add dl, '0'
    dec rsi
    mov [rsi], dl
    test rax, rax
    jne .digit
    test r9d, r9d
    jz .append_int
    dec rsi
    mov byte ptr [rsi], '-'
.append_int:
    mov rdx, r8
    sub rdx, rsi
    inc rdx
    call append
    add rsp, 32
    ret
print_bool:
    test rax, rax
    je .false
    lea rsi, [rip+.true_text]
    mov edx, 5
    jmp append
.false:
    lea rsi, [rip+.false_text]
    mov edx, 6
append:
    lea rax, [r13+rdx]
    cmp rax, 1048576
    ja fail
    lea rdi, [r12+r13]
    mov r13, rax
    mov rcx, rdx
    cld
    rep movsb
    ret
flush:
    mov rsi, r12
    mov rdx, r13
.write:
    test rdx, rdx
    jz .done
    mov eax, 1
    mov edi, 1
    syscall
    cmp rax, -4
    je .write
    test rax, rax
    jle fail
    add rsi, rax
    sub rdx, rax
    jmp .write
.done:
    xor edi, edi
    mov eax, 60
    syscall
    ud2
fail:
    mov eax, 1
    mov edi, 2
    lea rsi, [rip+.error_text]
    mov edx, .error_end-.error_text
    syscall
    mov edi, 1
    mov eax, 60
    syscall
    ud2
.true_text: .ascii "true\n"
.false_text: .ascii "false\n"
.error_text: .ascii "INFINITE native execution failed (arithmetic or resource limit)\n"
.error_end:
