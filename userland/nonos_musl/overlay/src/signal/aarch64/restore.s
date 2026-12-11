/*
 * NONOS delivers no signals to a native process, so no handler ever returns
 * through a signal frame and this is never reached. sigaction still names it
 * when it fills a kernel sigaction, which src/nonos/signal.c records and
 * never passes to the kernel. Reaching it would be a fault, and it faults.
 */
.global __restore
.hidden __restore
.type __restore,%function
__restore:
.global __restore_rt
.hidden __restore_rt
.type __restore_rt,%function
__restore_rt:
	udf #0
.size __restore_rt,.-__restore_rt
