/*
 * NONOS: a cancellation point. If this thread has been cancelled, act on it;
 * otherwise make the call through __nonos_syscall.
 *
 *   long __syscall_cp_asm(volatile int *cancel, long nr,
 *                         long u, long v, long w, long x, long y, long z)
 *
 * On Linux a blocked call is also interrupted by the cancel signal, which
 * reads __cp_begin..__cp_end. NONOS delivers no signals, so cancellation
 * takes effect only when a thread reaches a cancellation point, never in the
 * middle of a blocking call. The labels stay because musl's cancel code
 * names them.
 */
.text
.global __cp_begin
.hidden __cp_begin
.global __cp_end
.hidden __cp_end
.global __cp_cancel
.hidden __cp_cancel
.hidden __cancel
.global __syscall_cp_asm
.hidden __syscall_cp_asm
.type   __syscall_cp_asm,@function
__syscall_cp_asm:

__cp_begin:
	mov (%rdi),%eax
	test %eax,%eax
	jnz __cp_cancel
	mov %rsi,%rdi
	mov %rdx,%rsi
	mov %rcx,%rdx
	mov %r8,%rcx
	mov %r9,%r8
	mov 8(%rsp),%r9
	mov 16(%rsp),%rax
	mov %rax,8(%rsp)
	jmp __nonos_syscall
__cp_end:
	ret
__cp_cancel:
	jmp __cancel
