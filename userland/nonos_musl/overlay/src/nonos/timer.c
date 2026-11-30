/*
 * timerfd: a timer read as a descriptor, kept in this process. NONOS has
 * no kernel timer object for it; the library counts the expirations from
 * the clock when the descriptor is read or polled, and poll sleeps no later
 * than the next expiry of a timer it waits on (poll.c).
 *
 * The clocks are the ones clock_gettime keeps (sys.c), to the millisecond:
 * CLOCK_REALTIME, and CLOCK_MONOTONIC with CLOCK_BOOTTIME the same clock
 * (NONOS does not suspend). The _ALARM clocks wake a suspended system,
 * which needs CAP_WAKE_ALARM on Linux: EPERM, as there. Times are kept in
 * nanoseconds as given, and an expiry is due once the clock reaches it.
 * TFD_TIMER_CANCEL_ON_SET asks to learn of a step of the wall clock; NONOS
 * tells a process of none, so a timer cannot honour it: EOPNOTSUPP.
 */
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <pthread.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
#include <sys/syscall.h>
#include <sys/timerfd.h>
#include "nonos.h"
#include "fd.h"

/* One lock for every timer: a settime wakes the readers waiting on any. */
static pthread_mutex_t timer_m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t timer_c = PTHREAD_COND_INITIALIZER;

#define NS 1000000000LL
/* Further off than this is never: the sum stays inside int64_t. */
#define FAR_NS (INT64_MAX / 4)

static int64_t clock_ns(int clk)
{
	long ms = clk == CLOCK_REALTIME ? __nonos_now_wall_ms() : __nonos_now_mono_ms();
	return (int64_t)ms * 1000000;
}

static int ts_valid(const struct timespec *t)
{
	return t->tv_sec >= 0 && t->tv_nsec >= 0 && t->tv_nsec < NS;
}

static int64_t ts_ns(const struct timespec *t)
{
	if (t->tv_sec >= FAR_NS / NS) return FAR_NS;
	return (int64_t)t->tv_sec * NS + t->tv_nsec;
}

static struct timespec ns_ts(int64_t ns)
{
	struct timespec t = { ns / NS, ns % NS };
	return t;
}

/* Count the expirations up to now. Under timer_m. */
static void advance(struct nonos_ofd *o, int64_t now)
{
	if (!o->t_armed || now < o->t_next) return;
	if (o->t_interval) {
		uint64_t n = 1 + (uint64_t)(now - o->t_next) / (uint64_t)o->t_interval;
		o->t_ticks += n;
		o->t_next += (int64_t)(n * (uint64_t)o->t_interval);
	} else {
		o->t_ticks++;
		o->t_armed = 0;
	}
}

/* For poll: 0 when expirations wait to be read, the milliseconds until the
 * next one otherwise (rounded up), -1 for a timer not armed. */
hidden long __nonos_timer_due(struct nonos_ofd *o)
{
	long r;
	pthread_mutex_lock(&timer_m);
	int64_t now = clock_ns(o->t_clock);
	advance(o, now);
	if (o->t_ticks) r = 0;
	else if (!o->t_armed) r = -1;
	else r = (long)((o->t_next - now + 999999) / 1000000);
	pthread_mutex_unlock(&timer_m);
	return r;
}

/* read(2): the expirations since the last read, as a u64, waiting for the
 * first unless the descriptor is non-blocking (EAGAIN). */
hidden long __nonos_timer_read(struct nonos_ofd *o, void *buf, size_t len)
{
	if (len < sizeof(uint64_t)) return -EINVAL;
	pthread_mutex_lock(&timer_m);
	for (;;) {
		int64_t now = clock_ns(o->t_clock);
		advance(o, now);
		if (o->t_ticks) break;
		if (ofd_flags(o) & O_NONBLOCK) {
			pthread_mutex_unlock(&timer_m);
			return -EAGAIN;
		}
		if (!o->t_armed) {
			__nonos_cond_wait(&timer_c, &timer_m, 0);
			continue;
		}
		/* Until the next expiry, or a settime. The condition variable
		 * counts in CLOCK_REALTIME; the loop looks at the timer's own
		 * clock again on waking. */
		int64_t wait = o->t_next - now;
		struct timespec until;
		clock_gettime(CLOCK_REALTIME, &until);
		int64_t at = (int64_t)until.tv_sec * NS + until.tv_nsec + wait;
		until = ns_ts(at);
		__nonos_cond_wait(&timer_c, &timer_m, &until);
	}
	uint64_t ticks = o->t_ticks;
	o->t_ticks = 0;
	pthread_mutex_unlock(&timer_m);
	memcpy(buf, &ticks, sizeof ticks);
	return sizeof ticks;
}

/* The time to the next expiry and the interval, as timerfd_gettime gives
 * them. Under timer_m. */
static void current(struct nonos_ofd *o, struct itimerspec *cur)
{
	int64_t now = clock_ns(o->t_clock);
	advance(o, now);
	cur->it_value = ns_ts(o->t_armed ? (o->t_next > now ? o->t_next - now : 0) : 0);
	cur->it_interval = ns_ts(o->t_interval);
}

static struct nonos_ofd *timer_get(int fd, long *rc)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) { *rc = -EBADF; return 0; }
	if (o->kind != K_TIMER) { __nonos_ofd_put(o); *rc = -EINVAL; return 0; }
	return o;
}

static long tfd_create(int clk, int flags)
{
	if (flags & ~(TFD_NONBLOCK | TFD_CLOEXEC)) return -EINVAL;
	switch (clk) {
	case CLOCK_REALTIME: case CLOCK_MONOTONIC: case CLOCK_BOOTTIME:
		break;
	case CLOCK_REALTIME_ALARM: case CLOCK_BOOTTIME_ALARM:
		return -EPERM;
	default:
		return -EINVAL;
	}
	struct nonos_ofd *o = __nonos_ofd_new(K_TIMER);
	if (!o) return -ENOMEM;
	o->flags = O_RDWR | (flags & TFD_NONBLOCK ? O_NONBLOCK : 0);
	o->t_clock = clk == CLOCK_REALTIME ? CLOCK_REALTIME : CLOCK_MONOTONIC;
	long rc = __nonos_fd_install(o, 0, flags & TFD_CLOEXEC);
	if (rc < 0) __nonos_ofd_put(o);
	return rc;
}

static long tfd_settime(int fd, int flags, const struct itimerspec *nv, struct itimerspec *old)
{
	long rc = 0;
	if (flags & ~(TFD_TIMER_ABSTIME | TFD_TIMER_CANCEL_ON_SET)) return -EINVAL;
	if (!nv) return -EFAULT;
	if (!ts_valid(&nv->it_value) || !ts_valid(&nv->it_interval)) return -EINVAL;
	struct nonos_ofd *o = timer_get(fd, &rc);
	if (!o) return rc;
	if (flags & TFD_TIMER_CANCEL_ON_SET) {
		__nonos_ofd_put(o);
		return -EOPNOTSUPP;
	}
	pthread_mutex_lock(&timer_m);
	if (old) current(o, old);
	int64_t value = ts_ns(&nv->it_value);
	o->t_interval = ts_ns(&nv->it_interval);
	o->t_ticks = 0;
	o->t_armed = value != 0;
	if (o->t_armed) o->t_next = flags & TFD_TIMER_ABSTIME ? value : clock_ns(o->t_clock) + value;
	pthread_cond_broadcast(&timer_c);
	pthread_mutex_unlock(&timer_m);
	__nonos_ofd_put(o);
	/* A poll already asleep works out its wake-up again. */
	__nonos_ready_changed();
	return 0;
}

static long tfd_gettime(int fd, struct itimerspec *cur)
{
	long rc = 0;
	if (!cur) return -EFAULT;
	struct nonos_ofd *o = timer_get(fd, &rc);
	if (!o) return rc;
	pthread_mutex_lock(&timer_m);
	current(o, cur);
	pthread_mutex_unlock(&timer_m);
	__nonos_ofd_put(o);
	return 0;
}

hidden long __nonos_timer_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	(void)e; (void)f;
	*handled = 1;
	switch (n) {
	case SYS_timerfd_create:  return tfd_create(a, b);
	case SYS_timerfd_settime: return tfd_settime(a, b, (const struct itimerspec *)c, (struct itimerspec *)d);
	case SYS_timerfd_gettime: return tfd_gettime(a, (struct itimerspec *)b);
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
