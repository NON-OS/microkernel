/* libFuzzer target: writes to stdout while the parent's output is full.
 * The input is a run of steps, three bytes each: how many EAGAIN answers
 * come before there is room (0 to 7; 255 means the parent has gone), whether
 * the descriptor is non-blocking, and the length of the write (1 to 1000).
 * Under ASan and UBSan any memory error is a crash; so is a blocking write
 * that does not go through whole, a wait that yields rather than sleeps,
 * a sleep longer than 10 ms, a sleep more than one per EAGAIN, a
 * non-blocking write to a full output that is not EAGAIN, or a write once
 * the parent has gone that is not EPIPE.
 *
 * Built from the library and fake sources of the tests binary of run.sh
 * (its *_tests.c, tests.c, tool_form_fake.c and pthread_getattr_np.c left
 * out), with
 * -DVFS_MAX_FILE=1048576UL -include shim.h -Iinclude -I. and
 *     clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
 *         ... fuzz_stdout_full.c -lpthread -o fuzz_stdout_full
 *     ./fuzz_stdout_full -max_total_time=600 -max_len=96 -timeout=10 corpus/ */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>
#include "fake.h"

/* sig.c ends the process this way; a signal is no part of this target. */
_Noreturn void __nonos_exit_group(int code) { _exit(code); }

long fs(long n, long a, long b, long c, long d)
{ int h = 0; return __nonos_file_syscall(n, a, b, c, d, 0, 0, &h); }

static unsigned char src[1000];

int LLVMFuzzerTestOneInput(const uint8_t *d, size_t n)
{
	fake_reset();
	fake_console(0, "", 0);
	for (size_t i = 0; i < sizeof src; i++) src[i] = (unsigned char)i;
	for (size_t at = 0; at + 3 <= n; at += 3) {
		int full = d[at] == 255 ? -1 : d[at] & 7;
		int nonblock = d[at + 1] & 1;
		size_t len = 1 + (d[at + 2] * 999) / 255;
		if (fs(SYS_fcntl, 1, F_SETFL, nonblock ? O_NONBLOCK : 0, 0) != 0) abort();
		fake_con_full = full;
		fake_yields = fake_sleeps = 0;
		fake_slept_ms = 0;
		fake_stdout_len = 0;
		long r = fs(SYS_write, 1, (long)src, len, 0);
		if (full < 0) {
			if (r != -EPIPE) abort();
			continue;
		}
		if (fake_yields) abort();
		if ((unsigned long)fake_sleeps * 10 < fake_slept_ms) abort();
		if (nonblock && full) {
			if (r != -EAGAIN || fake_sleeps) abort();
			continue;
		}
		if (r != (long)len || fake_sleeps != full || fake_con_full != 0) abort();
		size_t kept = len < sizeof fake_stdout ? len : sizeof fake_stdout;
		if (fake_stdout_len < kept || memcmp(fake_stdout, src, kept)) abort();
	}
	fake_con_full = 0;
	return 0;
}
