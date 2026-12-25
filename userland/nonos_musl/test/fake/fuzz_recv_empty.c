/* libFuzzer target: stream reads before anything has come. The input is a
 * run of steps, two bytes each: how many reads find nothing (0 to 7) and
 * whether the read is non-blocking (MSG_DONTWAIT). Under ASan and UBSan any
 * memory error is a crash; so is a blocking read that does not return the
 * bytes once they come, a wait that yields rather than sleeps, a sleep
 * longer than 10 ms, a sleep more than one per empty read, or a
 * non-blocking read of nothing that is not EAGAIN at the first ask.
 *
 * Built from the library and fake sources of the tests binary of run.sh
 * (its *_tests.c, tests.c, tool_form_fake.c and pthread_getattr_np.c left
 * out), with -DVFS_MAX_FILE=1048576UL -include shim.h -Iinclude -I. and
 *     clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
 *         ... fuzz_recv_empty.c -lpthread -o fuzz_recv_empty
 *     ./fuzz_recv_empty -max_total_time=600 -max_len=64 -timeout=10 corpus/ */
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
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
	char buf[16];
	fake_reset();
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(8080) };
	a.sin_addr.s_addr = htonl(0x0a000001);
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	if (s < 0 || sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0)) abort();
	fake_recv_body = "hey";
	for (size_t at = 0; at + 2 <= n; at += 2) {
		int empty = d[at] & 7;
		int nonblock = d[at + 1] & 1;
		fake_recv_empty = empty;
		fake_yields = fake_sleeps = 0;
		fake_slept_ms = 0;
		long r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, nonblock ? MSG_DONTWAIT : 0, 0, 0);
		int left = fake_recv_empty;
		fake_recv_empty = 0;
		if (fake_yields) abort();
		if ((unsigned long)fake_sleeps * 10 < fake_slept_ms) abort();
		if (nonblock && empty) {
			if (r != -EAGAIN || fake_sleeps || left != empty - 1) abort();
			continue;
		}
		if (r != 3 || memcmp(buf, "hey", 3) || left || fake_sleeps != empty) abort();
	}
	fs(SYS_close, s, 0, 0, 0);
	fake_recv_body = 0;
	return 0;
}
