/*
 * NONOS: a detached thread frees its own stack and ends. The C library
 * forgets the ranges of the stack (__nonos_map_forget, src/nonos/map.c)
 * while the stack is still there, then MkMunmap, then the same exit as
 * every thread, which clears and wakes the thread-list lock of musl.
 * Nothing after the unmap touches the stack.
 */
.text
.global __unmapself
.type   __unmapself,%function
__unmapself:
	stp x0, x1, [sp, #-16]!
	bl __nonos_map_forget
	ldp x0, x1, [sp], #16
	movz x8, #0x554d                /* MUMP (base, size) */
	movk x8, #0x504d, lsl #16
	svc #0
	mov w0, #0
	b __nonos_exit_thread
