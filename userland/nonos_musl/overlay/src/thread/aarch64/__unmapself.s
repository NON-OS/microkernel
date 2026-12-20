/*
 * NONOS: a detached thread frees its own stack and ends. The C library
 * forgets its entry in the thread table and the ranges of the stack (__nonos_map_forget, src/nonos/map.c) and
 * finds the wake count of the thread-list lock of musl (__nonos_wake_slot,
 * src/nonos/sys.c) while the stack is still there, then MkMunmap, then the
 * register-only end of every exit, which clears and wakes that lock.
 * Nothing after the unmap touches the stack, not even a C function that
 * might spill: the page may be gone or the next thread stack already.
 */
.text
.global __unmapself
.type   __unmapself,%function
__unmapself:
	stp x0, x1, [sp, #-16]!
	bl __nonos_map_forget
	bl __nonos_thread_ended
	adrp x0, __nonos_clear_tid
	ldr x0, [x0, #:lo12:__nonos_clear_tid]
	cbz x0, 1f
	bl __nonos_wake_slot
	mov x20, x0                     /* kept by the calls below */
1:	ldp x0, x1, [sp], #16
	movz x8, #0x554d                /* MUMP (base, size) */
	movk x8, #0x504d, lsl #16
	svc #0
	mov w19, #0
	b __nonos_exit_counted
