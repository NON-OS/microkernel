/*
 * Included first in every file under test (-include). It brings in the real
 * nonos.h with its kernel trap renamed out of the way, and declares the trap
 * the fake kernel in fake.c answers instead. Everything else in nonos.h (the
 * call tags, the service call) is the real declaration.
 */
#define _GNU_SOURCE
#define hidden __attribute__((visibility("hidden")))
#define __nonos_trap __nonos_trap_unused_on_host
#include "../../overlay/src/nonos/nonos.h"
#undef __nonos_trap
long __nonos_trap(long n, long a, long b, long c, long d, long e, long f);
/* The clock calls of the fake kernel (fake_clock.c): the MK_CPU_TIME selector
 * last asked, and what every MK_CPU_TIME answers while it is not 0. */
long fake_clock(long n, long a);
extern long fake_cpu_asked, fake_cpu_answer;

/* ThreadSanitizer sees neither glibc's strcpy nor its strcmp (no
 * interceptor, and the library's own are uninstrumented), so a race on a
 * string the library keeps (a description's path) would go unseen. Under
 * TSan, the library's copies go through these, which it instruments. */
#if defined(__SANITIZE_THREAD__)
#include <string.h>
static inline char *tsan_strcpy(char *d, const char *s)
{
	size_t i = 0;
	while ((d[i] = s[i])) i++;
	return d;
}
static inline int tsan_strcmp(const char *a, const char *b)
{
	size_t i = 0;
	while (a[i] && a[i] == b[i]) i++;
	return (unsigned char)a[i] - (unsigned char)b[i];
}
#define strcpy tsan_strcpy
#define strcmp tsan_strcmp
#endif
