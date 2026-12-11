/*
 * NONOS: a detached thread frees its own stack and ends. MkMunmap, then the
 * same exit as every thread, which clears and wakes musl thread-list lock.
 * Nothing after the unmap touches the stack.
 */
.text
.global __unmapself
.type   __unmapself,%function
__unmapself:
	movz x8, #0x554d                /* MUMP (base, size) */
	movk x8, #0x504d, lsl #16
	svc #0
	mov w0, #0
	b __nonos_exit_thread
