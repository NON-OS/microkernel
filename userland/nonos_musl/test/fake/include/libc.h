/* Host stand-in for musl's internal libc.h: only what crt1.c uses. */
#ifndef FAKE_LIBC_H
#define FAKE_LIBC_H
#define weak __attribute__((weak))
#endif
