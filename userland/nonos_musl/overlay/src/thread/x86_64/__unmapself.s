/*
 * NONOS: a detached thread frees its own stack and ends. The C library
 * forgets its entry in the thread table and the ranges of the stack (__nonos_map_forget, src/nonos/map.c) and
 * finds the wake count of the thread-list lock of musl (__nonos_wake_slot,
 * src/nonos/sys.c) while the stack is still there, then MkMunmap, then the
 * register-only end of every exit, which clears and wakes that lock.
 * Nothing after the unmap touches the stack: a call there would push onto a
 * page that is gone, demand-filled behind the allocator, or already part of
 * the next thread stack, mapped PROT_NONE until its mprotect, which faults.
 */
.text
.global __unmapself
.type   __unmapself,@function
__unmapself:
	push %rdi
	push %rsi
	sub $8,%rsp                     /* the call wants a 16-byte aligned stack */
	call __nonos_map_forget
	call __nonos_thread_ended
	mov __nonos_clear_tid(%rip),%rdi
	test %rdi,%rdi
	jz 1f
	call __nonos_wake_slot
	mov %rax,%r13                   /* kept by the calls below */
1:	add $8,%rsp
	pop %rsi
	pop %rdi
	mov $0x504d554d,%eax            /* MUMP (base, size) */
	syscall
	xor %r12d,%r12d
	jmp __nonos_exit_counted
