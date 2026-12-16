/*
 * The clocks of the fake kernel. MK_TIME_MONO and MK_TIME_MILLIS answer 0:
 * the library reads its clocks through __nonos_now_mono_ms and
 * __nonos_now_wall_ms, which fake.c answers from the host. MK_CPU_TIME
 * answers as src/syscall/microkernel/time/cpu_time.rs does: selector 0 the
 * CPU time of the calling thread, 1 that of the whole process, in
 * nanoseconds, here from the CPU clocks of the host; any other EINVAL.
 */
#include <errno.h>
#include <time.h>

long fake_cpu_asked = -1;
long fake_cpu_answer;

long fake_clock(long n, long a)
{
	struct timespec ts;
	if (n != MK_CPU_TIME) return 0;
	__atomic_store_n(&fake_cpu_asked, a, __ATOMIC_SEQ_CST);
	if (a != 0 && a != 1) return -EINVAL;
	if (fake_cpu_answer) return fake_cpu_answer;
	clock_gettime(a ? CLOCK_PROCESS_CPUTIME_ID : CLOCK_THREAD_CPUTIME_ID, &ts);
	return ts.tv_sec * 1000000000L + ts.tv_nsec;
}
