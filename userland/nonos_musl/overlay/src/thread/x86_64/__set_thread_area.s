/*
 * NONOS: the thread pointer is set with MkSetTls (MSTB), which validates the
 * address and writes the FS base; the scheduler restores it on every switch.
 * Returns 0, or a negative errno as Linux's arch_prctl would.
 */
.text
.global __set_thread_area
.hidden __set_thread_area
.type __set_thread_area,@function
__set_thread_area:
	mov $0x4254534d,%eax            /* MSTB (base) */
	syscall
	ret
