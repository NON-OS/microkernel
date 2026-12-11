/*
 * __nonos_call_on_stack(top, fn, arg): fn(arg) with the stack moved to top
 * (rounded down to 16), then back. sig.c runs a SA_ONSTACK handler on the
 * thread alternate stack this way.
 */
.global __nonos_call_on_stack
.hidden __nonos_call_on_stack
.type __nonos_call_on_stack,@function
__nonos_call_on_stack:
	push %rbp
	mov %rsp,%rbp
	and $-16,%rdi
	mov %rdi,%rsp
	mov %rdx,%rdi
	call *%rsi
	mov %rbp,%rsp
	pop %rbp
	ret
.size __nonos_call_on_stack,.-__nonos_call_on_stack
.section .note.GNU-stack,"",@progbits
