/* libFuzzer target: accepts on a listener before a connection has come. The
 * input is a run of steps, two bytes each: how many accepts find nothing
 * waiting (0 to 7) and whether the listener is non-blocking. Under ASan and
 * UBSan any memory error is a crash; so is a blocking accept that does not
 * hand out the connection once it comes, a wait that yields rather than
 * sleeps, a sleep longer than 10 ms, a sleep more than one per empty
 * accept, or a non-blocking accept with nothing waiting that is not EAGAIN
 * at the first ask.
 *
 * Built from the library and fake sources of the tests binary of run.sh
 * (its *_tests.c, tests.c, tool_form_fake.c and pthread_getattr_np.c left
 * out), with -DVFS_MAX_FILE=1048576UL -include shim.h -Iinclude -I. and
 *     clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
 *         ... fuzz_accept_empty.c -lpthread -o fuzz_accept_empty
 *     ./fuzz_accept_empty -max_total_time=600 -max_len=64 -timeout=10 corpus/ */
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <unistd.h>
#include "fake.h"

/* sig.c ends the process this way; a signal is no part of this target. */
_Noreturn void __nonos_exit_group(int code) { _exit(code); }

long fs(long n, long a, long b, long c, long d)
{ int h = 0; return __nonos_file_syscall(n, a, b, c, d, 0, 0, &h); }

long sk(long n, long a, long b, long c, long d, long e, long f)
{ int h = 0; long r = __nonos_sock_syscall(n, a, b, c, d, e, f, &h);
  if (!h) r = __nonos_file_syscall(n, a, b, c, d, e, f, &h); return r; }

int LLVMFuzzerTestOneInput(const uint8_t *d, size_t n)
{
	fake_reset();
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(8081) };
	long l = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	if (l < 0 || sk(SYS_bind, l, (long)&a, sizeof a, 0, 0, 0) || sk(SYS_listen, l, 4, 0, 0, 0, 0)) abort();
	for (size_t at = 0; at + 2 <= n; at += 2) {
		int empty = d[at] & 7;
		int nonblock = d[at + 1] & 1;
		if (fs(SYS_fcntl, l, F_SETFL, nonblock ? O_NONBLOCK : 0, 0) != 0) abort();
		fake_accept_empty = empty;
		fake_accept_child = 9;
		fake_yields = fake_sleeps = 0;
		fake_slept_ms = 0;
		long c = sk(SYS_accept4, l, 0, 0, 0, 0, 0);
		int left = fake_accept_empty;
		fake_accept_empty = 0;
		if (fake_yields) abort();
		if ((unsigned long)fake_sleeps * 10 < fake_slept_ms) abort();
		if (nonblock && empty) {
			if (c != -EAGAIN || fake_sleeps || left != empty - 1) abort();
			continue;
		}
		if (c < 0 || left || fake_sleeps != empty) abort();
		fs(SYS_close, c, 0, 0, 0);
	}
	fs(SYS_close, l, 0, 0, 0);
	fake_accept_child = 0;
	return 0;
}
