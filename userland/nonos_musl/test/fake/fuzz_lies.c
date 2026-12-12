/* libFuzzer target: every reply from vfs_pool and net.sockets may lie.
 * The input is up to 8 lies (service, op, status, body), then a fixed run
 * of file and socket calls through fd.c and sock.c against fake.c. Under
 * ASan and UBSan: any memory error, or a return the calls' contracts rule
 * out (a count past the buffer), is a crash.
 *
 *     clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
 *         -include shim.h -Iinclude -I. ../../overlay/src/nonos/fd.c \
 *         ../../overlay/src/nonos/sock.c ../../overlay/src/nonos/pipe.c \
 *         ../../overlay/src/nonos/unix.c ../../overlay/src/nonos/poll.c \
 *         ../../overlay/src/nonos/spawn.c ../../overlay/src/nonos/locks.c fake.c fake_mem.c fuzz_lies.c -lpthread -o fuzz_lies
 *     ./fuzz_lies -max_total_time=3600 -timeout=10 corpus/ fuzz-seeds/
 *
 * fuzz-seeds/ holds the inputs that found a bug, each named for it: the two
 * stat-size-int64-max inputs lie a STAT size of INT64_MAX, which overflowed
 * the block count before the fix (UBSan: fd.c, signed overflow). They run
 * clean now; a fuzzer started on them replays them first.
 *
 * Every call is non-blocking: the fake clock never advances, so a blocking
 * call that gets no data would wait for ever. A lie applies to one reply per
 * op, so sequences of replies (a stream of RECVs, a LIST read in pages) are
 * reached only thinly. */
#include <fcntl.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <dirent.h>
#include "fake.h"

long fs(long n, long a, long b, long c, long d)
{ int h = 0; return __nonos_file_syscall(n, a, b, c, d, 0, 0, &h); }
long sk(long n, long a, long b, long c, long d, long e, long f)
{ int h = 0; long r = __nonos_sock_syscall(n, a, b, c, d, e, f, &h);
  if (!h) r = __nonos_file_syscall(n, a, b, c, d, e, f, &h); return r; }

static unsigned char bodies[8][2048];

#define BOUND(r, cap) do { long _r = (r); if (_r > (long)(cap)) abort(); } while (0)

static void run_files(void)
{
	char buf[512];
	struct stat st;
	long fd = fs(SYS_open, (long)"/f", O_RDWR | O_CREAT, 0644, 0);
	if (fd >= 0) {
		BOUND(fs(SYS_write, fd, (long)"hello world", 11, 0), 11);
		BOUND(fs(SYS_pread64, fd, (long)buf, sizeof buf, 0), sizeof buf);
		BOUND(fs(SYS_read, fd, (long)buf, 7, 0), 7);
		struct iovec v[2] = { { buf, 3 }, { buf + 100, 5 } };
		BOUND(fs(SYS_readv, fd, (long)v, 2, 0), 8);
		BOUND(fs(SYS_pwrite64, fd, (long)buf, 16, 4), 16);
		fs(SYS_lseek, fd, 3, SEEK_SET, 0);
		fs(SYS_fstat, fd, (long)&st, 0, 0);
		fs(SYS_ftruncate, fd, 2, 0, 0);
		fs(SYS_close, fd, 0, 0, 0);
	}
	fs(SYS_stat, (long)"/f", (long)&st, 0, 0);
	fs(SYS_mkdir, (long)"/d", 0755, 0, 0);
	long dfd = fs(SYS_open, (long)"/", O_RDONLY | O_DIRECTORY, 0, 0);
	if (dfd >= 0) {
		char ents[1024];
		long n;
		int guard = 0;
		while ((n = fs(SYS_getdents64, dfd, (long)ents, sizeof ents, 0)) > 0 && guard++ < 64) {
			BOUND(n, sizeof ents);
			for (long at = 0; at < n;) {
				struct dirent *e = (struct dirent *)(ents + at);
				if (e->d_reclen == 0 || at + e->d_reclen > n) abort();
				if (!memchr(e->d_name, 0, e->d_reclen - offsetof(struct dirent, d_name))) abort();
				at += e->d_reclen;
			}
		}
		fs(SYS_close, dfd, 0, 0, 0);
	}
	fs(SYS_rename, (long)"/f", (long)"/g", 0, 0);
	fs(SYS_unlink, (long)"/g", 0, 0, 0);
	char cwd[64];
	fs(SYS_chdir, (long)"/d", 0, 0, 0);
	BOUND(fs(SYS_getcwd, (long)cwd, sizeof cwd, 0, 0), sizeof cwd);
	fs(SYS_chdir, (long)"/", 0, 0, 0);
}

static void run_sockets(void)
{
	char buf[256];
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(80) };
	struct sockaddr_in got;
	socklen_t gl = sizeof got;
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0, 0, 0, 0);
	if (s >= 0) {
		sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0);
		BOUND(sk(SYS_sendto, s, (long)"GET /", 5, 0, 0, 0), 5);
		BOUND(sk(SYS_recvfrom, s, (long)buf, sizeof buf, 0, 0, 0), sizeof buf);
		gl = sizeof got;
		sk(SYS_getsockname, s, (long)&got, (long)&gl, 0, 0, 0);
		if (gl > sizeof got) abort();
		gl = sizeof got;
		sk(SYS_getpeername, s, (long)&got, (long)&gl, 0, 0, 0);
		int v = 0; socklen_t vl = sizeof v;
		sk(SYS_getsockopt, s, SOL_SOCKET, SO_ERROR, (long)&v, (long)&vl, 0);
		sk(SYS_shutdown, s, SHUT_RDWR, 0, 0, 0, 0);
		sk(SYS_close, s, 0, 0, 0, 0, 0);
	}
	long u = sk(SYS_socket, AF_INET, SOCK_DGRAM | SOCK_NONBLOCK, IPPROTO_UDP, 0, 0, 0);
	if (u >= 0) {
		sk(SYS_bind, u, (long)&a, sizeof a, 0, 0, 0);
		BOUND(sk(SYS_sendto, u, (long)"x", 1, 0, (long)&a, sizeof a), 1);
		gl = sizeof got;
		BOUND(sk(SYS_recvfrom, u, (long)buf, sizeof buf, MSG_DONTWAIT, (long)&got, (long)&gl), sizeof buf);
		if (gl > sizeof got) abort();
		sk(SYS_close, u, 0, 0, 0, 0, 0);
	}
	long l = sk(SYS_socket, AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0, 0, 0, 0);
	if (l >= 0) {
		sk(SYS_bind, l, (long)&a, sizeof a, 0, 0, 0);
		sk(SYS_listen, l, 4, 0, 0, 0, 0);
		gl = sizeof got;
		long c = sk(SYS_accept4, l, (long)&got, (long)&gl, SOCK_NONBLOCK, 0, 0);
		if (gl > sizeof got) abort();
		if (c >= 0) sk(SYS_close, c, 0, 0, 0, 0, 0);
		sk(SYS_close, l, 0, 0, 0, 0, 0);
	}
}

int LLVMFuzzerTestOneInput(const uint8_t *d, size_t n)
{
	fake_reset();
	size_t at = 0;
	for (int i = 0; i < 8 && at + 8 <= n; i++) {
		struct fake_lie l = {0};
		uint8_t flags = d[at];          /* bit 0 sockets, 1 sticky, 2 status, 3 body, 4 count */
		l.sockets = flags & 1;
		l.sticky = (flags >> 1) & 1;
		l.op = d[at + 1] % 17;
		memcpy(&l.status, d + at + 2, 4);
		l.set_status = flags & 4 ? 1 : 0;
		uint16_t bl; memcpy(&bl, d + at + 6, 2);
		at += 8;
		if (flags & 16) l.count_delta = (int8_t)d[at - 5];   /* the status word high byte */
		if (flags & 8) {
			size_t take = bl % sizeof bodies[i];
			size_t have = n - at < take ? n - at : take;
			memset(bodies[i], 0, sizeof bodies[i]);
			memcpy(bodies[i], d + at, have);
			at += have;
			l.set_body = 1; l.body = bodies[i]; l.body_len = take;
		}
		fake_lie(l);
	}
	run_files();
	run_sockets();
	return 0;
}
