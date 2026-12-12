/*
 * NONOS: a detached thread frees its own stack and ends. The C library
 * forgets the ranges of the stack (__nonos_map_forget, src/nonos/map.c)
 * while the stack is still there, then MkMunmap, then the same exit as
 * every thread, which clears and wakes the thread-list lock of musl.
 * Nothing after the unmap touches the stack.
 */
.text
.global __unmapself
.type   __unmapself,@function
__unmapself:
	push %rdi
	push %rsi
	sub $8,%rsp                     /* the call wants a 16-byte aligned stack */
	call __nonos_map_forget
	add $8,%rsp
	pop %rsi
	pop %rdi
	mov $0x504d554d,%eax            /* MUMP (base, size) */
	syscall
	xor %edi,%edi
	jmp __nonos_exit_thread
