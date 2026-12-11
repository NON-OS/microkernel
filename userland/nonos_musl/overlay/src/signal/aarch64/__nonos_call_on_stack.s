/*
 * __nonos_call_on_stack(top, fn, arg): fn(arg) with the stack moved to top
 * (rounded down to 16), then back. sig.c runs a SA_ONSTACK handler on the
 * thread alternate stack this way.
 */
.global __nonos_call_on_stack
.hidden __nonos_call_on_stack
.type __nonos_call_on_stack,%function
__nonos_call_on_stack:
	stp x29, x30, [sp, #-16]!
	mov x29, sp
	and x9, x0, #-16
	mov sp, x9
	mov x0, x2
	blr x1
	mov sp, x29
	ldp x29, x30, [sp], #16
	ret
.size __nonos_call_on_stack,.-__nonos_call_on_stack
.section .note.GNU-stack,"",%progbits
