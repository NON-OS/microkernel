/*
 * NONOS: the thread pointer is set with MkSetTls (MSTB), which validates the
 * address and writes TPIDR_EL0; the scheduler keeps it per thread across
 * every switch. Returns 0, or a negative errno.
 */
.text
.global __set_thread_area
.hidden __set_thread_area
.type __set_thread_area,%function
__set_thread_area:
	movz x8, #0x534d                /* MSTB (base) */
	movk x8, #0x4254, lsl #16
	svc #0
	ret
