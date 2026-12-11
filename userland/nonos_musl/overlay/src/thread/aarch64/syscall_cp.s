/*
 * NONOS: a cancellation point. If this thread has been cancelled, act on it;
 * otherwise make the call through __nonos_syscall.
 *
 *   long __syscall_cp_asm(volatile int *cancel, long nr,
 *                         long a, long b, long c, long d, long e, long f)
 *
 * __cp_begin, __cp_end and __cp_cancel are the labels musl cancellation
 * code compares the position of a thread against; the call itself is a tail call,
 * so __nonos_syscall returns straight to the caller of this function.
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
.type   __syscall_cp_asm,%function
__syscall_cp_asm:

__cp_begin:
	ldr w0, [x0]
	cbnz w0, __cp_cancel
	mov x0, x1
	mov x1, x2
	mov x2, x3
	mov x3, x4
	mov x4, x5
	mov x5, x6
	mov x6, x7
	b __nonos_syscall
__cp_end:
	ret
__cp_cancel:
	b __cancel
