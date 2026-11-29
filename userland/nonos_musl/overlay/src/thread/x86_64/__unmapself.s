/*
 * NONOS: a detached thread frees its own stack and ends. MkMunmap, then the
 * same exit as every thread, which clears and wakes musl's thread-list lock.
 * Nothing after the unmap touches the stack.
 */
.text
.global __unmapself
.type   __unmapself,@function
__unmapself:
	mov $0x504d554d,%eax            /* MUMP (base, size) */
	syscall
	xor %edi,%edi
	jmp __nonos_exit_thread
