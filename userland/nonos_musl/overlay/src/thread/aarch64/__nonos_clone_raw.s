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
 * __nonos_exit_thread, which does what the CLONE_CHILD_CLEARTID of Linux does.
 * flags are not read: musl always asks for a thread sharing everything,
 * which is the only thread MTSP makes. ctid is musl &__thread_list_lock,
 * the same address set_tid_address registered (src/nonos/sys.c).
 */
.text
.global __nonos_clone_raw
.hidden __nonos_clone_raw
.type   __nonos_clone_raw,%function
__nonos_clone_raw:
	/* func x0, stack x1, flags w2, arg x3, ptid x4, tls x5, ctid x6 */
	and x1, x1, #-16
	sub x1, x1, #32
	stp x0, x3, [x1]
	stp x5, x4, [x1, #16]
	mov x9, x4
	adr x0, __nonos_clone_entry
	movz x8, #0x544d                /* MTSP (entry, stack) */
	movk x8, #0x5053, lsl #16
	svc #0
	cmp x0, #0
	b.le 1f
	cbz x9, 1f
	str w0, [x9]
1:	ret

.type   __nonos_clone_entry,%function
__nonos_clone_entry:
	ldr x0, [sp, #16]
	movz x8, #0x534d                /* MSTB (thread pointer) */
	movk x8, #0x4254, lsl #16
	svc #0
	movz x8, #0x474d                /* MGPD: this thread id */
	movk x8, #0x4450, lsl #16
	svc #0
	ldr x1, [sp, #24]
	cbz x1, 2f
	str w0, [x1]
2:	ldp x2, x0, [sp]
	mov x29, #0
	mov x30, #0
	blr x2
	b __nonos_exit_thread

/*
 * End this thread with the code in w0. Its entry in the thread table goes
 * first (src/nonos/threads.c), as once the word below reads 0 its id may be
 * given to a new thread. If musl registered a clear-tid
 * address, store 0 there and wake its waiters first, as Linux does at a
 * CLONE_CHILD_CLEARTID thread exit. Nothing after the store touches the
 * stack: a joiner may unmap it the moment the word reads 0.
 */
.global __nonos_exit_thread
.hidden __nonos_exit_thread
.type   __nonos_exit_thread,%function
__nonos_exit_thread:
	mov w19, w0
	bl __nonos_thread_ended
	adrp x0, __nonos_clear_tid
	ldr x0, [x0, #:lo12:__nonos_clear_tid]
	cbz x0, 3f
	/* The futex wakes of the library go through a count per word (sys.c,
	 * wake_slot): find the count of this word while the stack is still ours. */
	bl __nonos_wake_slot
	mov x20, x0
/* The rest, code in w19 and the count in x20: clear the word, count the
 * wake and wake the count with nothing but registers, so __unmapself.s,
 * whose stack is gone by then, ends here too. */
.global __nonos_exit_counted
.hidden __nonos_exit_counted
__nonos_exit_counted:
	adrp x0, __nonos_clear_tid
	ldr x0, [x0, #:lo12:__nonos_clear_tid]
	cbz x0, 3f
	str wzr, [x0]
4:	ldaxr w1, [x20]
	add w1, w1, #1
	stlxr w2, w1, [x20]
	cbnz w2, 4b
	mov x0, x20
	mov x1, #0                      /* every waiter */
	movz x8, #0x464d                /* MFTK (word, count) */
	movk x8, #0x4b54, lsl #16
	svc #0
3:	mov w0, w19
	movz x8, #0x454d                /* MEXT (code) */
	movk x8, #0x5458, lsl #16
	svc #0
	udf #0
