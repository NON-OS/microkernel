/*
 * For check.sh alone: linked with -Wl,--wrap=clock_gettime, the runner sees
 * the monotonic clock refuse from call LUA_TEST_CLOCK_STOP on, so the check
 * holds what the runner does when the clock stops answering.
 */
#include <errno.h>
#include <stdlib.h>
#include <time.h>

int __real_clock_gettime(clockid_t clk, struct timespec *ts);
int __wrap_clock_gettime(clockid_t clk, struct timespec *ts);

int __wrap_clock_gettime(clockid_t clk, struct timespec *ts)
{
	static long calls;
	const char *stop = getenv("LUA_TEST_CLOCK_STOP");
	if (clk == CLOCK_MONOTONIC && stop && ++calls >= atol(stop)) return errno = EINVAL, -1;
	return __real_clock_gettime(clk, ts);
}
