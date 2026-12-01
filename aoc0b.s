.intel_syntax noprefix

.section .data
numscan: .asciz "%llu"
numprint: .asciz "%llu\n"

.section .text
.global main
.extern scanf
.extern printf

main:
    push rbx
    push r12
    push r13
    push r14
    push r15
    push rbp
    mov rbp, rsp

    sub rsp, 16
    and rsp, -16

    // [rbp - 8] temporary scanf input
    // r12 - count ptr
    // r13 - len (represented in positive, however end ptr is (r13 - 1) * 8)
    // r15 - stack allocation end ptr (convenience method, makes it easier to align rsp and allocate further)
    mov r12, rsp
    mov r13, 0

    .inputloop:
        lea rdi, [rip + numscan]
        lea rsi, [rbp - 8]
        mov eax, 0
        call scanf

        cmp eax, -1
        je .inputloop_end

        .lenrealloc:
            mov rax, qword ptr [rbp - 8]
            cmp r13, rax
            // skip over if length is greater
            jg .lenrealloc_end

            // save old length temporarily
            mov rdi, r13

            // perform stack allocation by setting r15 and rsp
            mov rax, qword ptr [rbp - 8]
            inc rax
            mov r13, rax

            // r15 = r12 - r13 * 8
            mov r15, r13
            shl r15, 3
            neg r15
            add r15, r12

            // set rsp to same, with alignment
            mov rsp, r15
            and rsp, -16

            // do memset to zero-initialize from old_len to len
            // difference between new and old length with multiplication of 8
            mov rdx, r13
            sub rdx, rdi
            shl rdx, 3

            // use new length to calculate offset
            mov rdi, r13
            shl rdi, 3
            neg rdi
            add rdi, r12

            mov rsi, 0

            mov eax, 0
            call memset
        .lenrealloc_end:

        // using the scanf results, index count ptr and increment the memory
        mov rax, qword ptr [rbp - 8]
        // *(count - rax * 8) ++
        shl rax, 3
        neg rax
        add rax, r12
        mov rdi, qword ptr [rax]
        inc rdi
        mov qword ptr [rax], rdi

        jmp .inputloop

    .inputloop_end:

    // r15 - i
    // r14 - j
    // rbx - smallest
    // [rbp - 8] - product
    // product = 1
    mov qword ptr [rbp - 8], 1

    // for (i = 0; i < 3; i++)
    mov r15, 0
    .sortloop0:
        cmp r15, 3
        jge .sortloop0_end

        // smallest = 0
        mov rbx, 0

        // for (j = 0; j < len; j++)
        mov r14, 0
        .sortloop1:
            cmp r14, r13
            jge .sortloop1_end

            // if (count[-j * 8] == 0) continue;
            mov rdi, r14
            shl rdi, 3
            neg rdi
            add rdi, r12
            mov rdi, qword ptr [rdi]
            cmp rdi, 0
            je .sortloop1_continue

            // if (count[- smallest * 8] == 0 || count[- smallest * 8] > count[- j * 8])
            .sortif:
                mov rax, rbx
                shl rax, 3
                neg rax
                add rax, r12
                mov rax, qword ptr [rax]
                cmp rax, 0
                je .sortif_in

                cmp rax, rdi
                jle .sortif_end

            .sortif_in:
                // smallest = j
                mov rbx, r14
            .sortif_end:

        .sortloop1_continue:
            inc r14
            jmp .sortloop1
        .sortloop1_end:

        // count[-smallest * 8] = 0
        mov rax, rbx
        shl rax, 3
        neg rax
        add rax, r12
        mov qword ptr [rax], 0

        // prod *= smallest
        mov rax, qword ptr [rbp - 8]
        mul rbx
        mov qword ptr [rbp - 8], rax

        inc r15
        jmp .sortloop0

    .sortloop0_end:

    lea rdi, [rip + numprint]
    mov rsi, qword ptr [rbp - 8]
    mov eax, 0
    call printf

    mov rsp, rbp
    pop rbp
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret
