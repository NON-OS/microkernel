/*
 * NONOS thread creation for pthread_create.
 *
 *   int __nonos_clone_raw(int (*func)(void *), void *stack, int flags, void *arg,
 *               int *ptid, void *tls, int *ctid)
 *
 * MkThreadSpawn (MTSP) starts a thread in this address space at an entry
 * point with a stack pointer and nothing else, so the four things the new
 * thread needs go on its stack first: func, arg, its thread pointer, and
 * where to store its id. The thread sets its own thread pointer (MSTB),
 * stores its own id (both it and the parent write the same id to *ptid, so
 * whichever runs first musl sees it), calls func, and leaves through
 * __nonos_exit_thread, which does what Linux's CLONE_CHILD_CLEARTID does.
 * flags are not read: musl always asks for a thread sharing everything,
 * which is the only thread MTSP makes. ctid is musl's &__thread_list_lock,
 * the same address set_tid_address registered (src/nonos/sys.c).
 */
.text
.global __nonos_clone_raw
.hidden __nonos_clone_raw
.type   __nonos_clone_raw,@function
__nonos_clone_raw:
	and $-16,%rsi
	sub $32,%rsi
	mov %rdi,(%rsi)
	mov %rcx,8(%rsi)
	mov %r9,16(%rsi)
	mov %r8,24(%rsi)
	push %rbx
	mov %r8,%rbx
	lea __nonos_clone_entry(%rip),%rdi
	mov $0x5053544d,%eax            /* MTSP (entry, stack) */
	syscall
	test %rax,%rax
	jle 1f
	test %rbx,%rbx
	jz 1f
	mov %eax,(%rbx)
1:	pop %rbx
	ret

.type   __nonos_clone_entry,@function
__nonos_clone_entry:
	mov 16(%rsp),%rdi
	mov $0x4254534d,%eax            /* MSTB (thread pointer) */
	syscall
	mov $0x4450474d,%eax            /* MGPD: this thread's id */
	syscall
	mov 24(%rsp),%rcx
	test %rcx,%rcx
	jz 2f
	mov %eax,(%rcx)
2:	mov (%rsp),%rax
	mov 8(%rsp),%rdi
	xor %ebp,%ebp
	call *%rax
	mov %eax,%edi
	jmp __nonos_exit_thread

/*
 * End this thread with the code in %edi. Its entry in the thread table goes
 * first (src/nonos/threads.c), as once the word below reads 0 its id may be
 * given to a new thread. If musl registered a clear-tid
 * address, store 0 there and wake its waiters first, as Linux does at a
 * CLONE_CHILD_CLEARTID thread's exit. Nothing after the store touches the
 * stack: a joiner may unmap it the moment the word reads 0.
 */
.global __nonos_exit_thread
.hidden __nonos_exit_thread
.type   __nonos_exit_thread,@function
__nonos_exit_thread:
	mov %edi,%r12d
	and $-16,%rsp
	call __nonos_thread_ended
	mov __nonos_clear_tid(%rip),%rdi
	test %rdi,%rdi
	jz 3f
	/* The library's futex wakes go through a count per word (sys.c,
	 * wake_slot): find this word's count while the stack is still ours. */
	call __nonos_wake_slot
	mov %rax,%r13
/* The rest, code in %r12d and the count in %r13: clear the word, count the
 * wake and wake the count with nothing but registers, so __unmapself.s,
 * whose stack is gone by then, ends here too. */
.global __nonos_exit_counted
.hidden __nonos_exit_counted
__nonos_exit_counted:
	mov __nonos_clear_tid(%rip),%rdi
	test %rdi,%rdi
	jz 3f
	movl $0,(%rdi)
	lock incl (%r13)
	mov %r13,%rdi
	xor %esi,%esi                   /* every waiter */
	mov $0x4b54464d,%eax            /* MFTK (word, count) */
	syscall
3:	mov %r12d,%edi
	mov $0x5458454d,%eax            /* MEXT (code) */
	syscall
	ud2
