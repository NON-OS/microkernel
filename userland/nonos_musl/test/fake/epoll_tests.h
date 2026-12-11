/* Calls for the epoll tests: epoll first, then the layers sk reaches. */
#ifndef NONOS_EPOLL_TESTS_H
#define NONOS_EPOLL_TESTS_H

#include <stdint.h>
#include <sys/epoll.h>

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

long __nonos_epoll_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long sk(long n, long a, long b, long c, long d, long e, long f);

static inline long ep(long n, long a, long b, long c, long d, long e, long f)
{
	int handled = 0;
	long r = __nonos_epoll_syscall(n, a, b, c, d, e, f, &handled);
	return handled ? r : sk(n, a, b, c, d, e, f);
}

static inline long add(long e, long fd, unsigned events, uint64_t data)
{
	struct epoll_event ev = { .events = events, .data.u64 = data };
	return ep(SYS_epoll_ctl, e, EPOLL_CTL_ADD, fd, (long)&ev, 0, 0);
}

static inline long wait_ms(long e, struct epoll_event *out, int max, int ms)
{
	return ep(SYS_epoll_pwait, e, (long)out, max, ms, 0, 8);
}

#endif
