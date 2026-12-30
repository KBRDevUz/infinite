.intel_syntax noprefix
.text
.global print_int, print_bool, fail, flush
# r12 = output buffer, r13 = length, r14 = frames, r15 = steps.
# Private native ABI. Windows API calls use aligned shadow space.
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
# No return. Align stack, reserve shadow, extra argument and bytes-written.
flush:
    and rsp, -16
    sub rsp, 64
    mov ecx, -11
    # IAT patch marker: GetStdHandle
    call qword ptr [rip+0x13572461]
    test rax, rax
    jz fail
    cmp rax, -1
    je fail
    mov rbx, rax
.write:
    test r13, r13
    jz .done
    mov rcx, rbx
    mov rdx, r12
    mov r8d, r13d
    lea r9, [rsp+48]
    mov qword ptr [rsp+32], 0
    mov dword ptr [rsp+48], 0
    call qword ptr [rip+0x13572462]
    test eax, eax
    jz fail
    mov eax, [rsp+48]
    test eax, eax
    jz fail
    cmp rax, r13
    ja fail
    add r12, rax
    sub r13, rax
    jmp .write
.done:
    xor ecx, ecx
    call qword ptr [rip+0x13572463]
    ud2
fail:
    and rsp, -16
    sub rsp, 64
    mov ecx, -12
    call qword ptr [rip+0x13572461]
    test rax, rax
    jz .failure_exit
    cmp rax, -1
    je .failure_exit
    mov rcx, rax
    lea rdx, [rip+.error_text]
    mov r8d, .error_end-.error_text
    lea r9, [rsp+48]
    mov qword ptr [rsp+32], 0
    call qword ptr [rip+0x13572462]
.failure_exit:
    mov ecx, 1
    call qword ptr [rip+0x13572463]
    ud2
.true_text: .ascii "true\n"
.false_text: .ascii "false\n"
.error_text: .ascii "INFINITE native execution failed (arithmetic or resource limit)\n"
.error_end:
