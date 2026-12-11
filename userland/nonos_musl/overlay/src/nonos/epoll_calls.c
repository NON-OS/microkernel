/*
 * The epoll calls as the system call reaches them (epoll.c keeps the set,
 * epoll_wait.c waits on it). A timeout in ms becomes a deadline on the
 * monotonic clock, -1 for none. No signal is delivered to a wait here, so
 * the mask of the pwait forms changes nothing; its size is still checked,
 * as Linux checks it.
 */
#include <errno.h>
#include <time.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "epoll_set.h"

/* The monotonic ms a timeout in ms ends at, -1 for none. */
static long until_ms(long ms)
{
	return ms < 0 ? -1 : __nonos_now_mono_ms() + ms;
}

static long ep_pwait_check(const void *mask, size_t size)
{
	return mask && size != 8 ? -EINVAL : 0;
}

hidden long __nonos_epoll_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	*handled = 1;
	switch (n) {
#ifdef SYS_epoll_create
	case SYS_epoll_create: return (int)a <= 0 ? -EINVAL : __nonos_ep_create(0);
#endif
	case SYS_epoll_create1: return __nonos_ep_create(a);
	case SYS_epoll_ctl: return __nonos_ep_ctl(a, b, c, (const struct epoll_event *)d);
#ifdef SYS_epoll_wait
	case SYS_epoll_wait: return __nonos_epoll_wait(a, (struct epoll_event *)b, c, until_ms((int)d));
#endif
	case SYS_epoll_pwait: {
		long rc = ep_pwait_check((const void *)e, f);
		return rc ? rc : __nonos_epoll_wait(a, (struct epoll_event *)b, c, until_ms((int)d));
	}
#ifdef SYS_epoll_pwait2
	case SYS_epoll_pwait2: {
		const struct timespec *ts = (const struct timespec *)d;
		long rc = ep_pwait_check((const void *)e, f);
		if (!rc && ts && (ts->tv_sec < 0 || ts->tv_nsec < 0 || ts->tv_nsec >= 1000000000)) rc = -EINVAL;
		if (rc) return rc;
		long ms = !ts ? -1 : ts->tv_sec > 1000000000L ? 1000000000L * 1000 : ts->tv_sec * 1000 + (ts->tv_nsec + 999999) / 1000000;
		return __nonos_epoll_wait(a, (struct epoll_event *)b, c, until_ms(ms));
	}
#endif
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
