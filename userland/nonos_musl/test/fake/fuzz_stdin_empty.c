/* libFuzzer target: reads of stdin before anything is typed. The input is
 * a run of steps, three bytes each: how many reads find nothing waiting
 * (0 to 7), whether the descriptor is non-blocking, and how many bytes are
 * typed after (1 to 200). Under ASan and UBSan any memory error is a crash;
 * so is a blocking read that does not return what was typed, a wait that
 * yields rather than sleeps, a sleep longer than 10 ms, a sleep more than
 * one per empty read, or a non-blocking read of nothing that is not EAGAIN
 * at the first ask.
 *
 * Built from the library and fake sources of the tests binary of run.sh
 * (its *_tests.c, tests.c, tool_form_fake.c and pthread_getattr_np.c left
 * out), with -DVFS_MAX_FILE=1048576UL -include shim.h -Iinclude -I. and
 *     clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
 *         ... fuzz_stdin_empty.c -lpthread -o fuzz_stdin_empty
 *     ./fuzz_stdin_empty -max_total_time=600 -max_len=96 -timeout=10 corpus/ */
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

int LLVMFuzzerTestOneInput(const uint8_t *d, size_t n)
{
	static char typed[200], got[256];
	fake_reset();
	for (size_t i = 0; i < sizeof typed; i++) typed[i] = (char)('a' + i % 26);
	for (size_t at = 0; at + 3 <= n; at += 3) {
		int empty = d[at] & 7;
		int nonblock = d[at + 1] & 1;
		size_t len = 1 + (d[at + 2] * 199) / 255;
		fake_console(0, typed, len);
		if (fs(SYS_fcntl, 0, F_SETFL, nonblock ? O_NONBLOCK : 0, 0) != 0) abort();
		fake_con_empty = empty;
		fake_yields = fake_sleeps = 0;
		fake_slept_ms = 0;
		long r = fs(SYS_read, 0, (long)got, sizeof got, 0);
		if (fake_yields) abort();
		if ((unsigned long)fake_sleeps * 10 < fake_slept_ms) abort();
		if (nonblock && empty) {
			if (r != -EAGAIN || fake_sleeps || fake_con_empty != empty - 1) abort();
			continue;
		}
		if (r != (long)len || memcmp(got, typed, len)) abort();
		if (fake_sleeps != empty || fake_con_empty) abort();
	}
	fake_con_empty = 0;
	return 0;
}
