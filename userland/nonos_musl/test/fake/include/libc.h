/* Host stand-in for musl's internal libc.h: what crt1.c uses, and the
 * can_do_threads sig_taken.h reads, which __init_tp sets once the thread
 * pointer is (fake_futex.c). */
#ifndef FAKE_LIBC_H
#define FAKE_LIBC_H
#define weak __attribute__((weak))
extern struct fake_libc_state { int can_do_threads; } fake_libc_state;
#define libc fake_libc_state
#endif
