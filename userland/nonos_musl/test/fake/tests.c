/*
 * Tests of the C library file and socket layers against fake services
 * that lie (fake.h). Each names the finding it covers (a review of fd.c and
 * sock.c, and the vfs_pool LIST trap)
 * and fails on the code before its fix: run.sh proves that by building each
 * test again with its fix taken back out.
 *
 *     tests NAME     runs one test; exit 0 is a pass
 */
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/ioctl.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/timerfd.h>
#include <sys/un.h>
#include <termios.h>
#include <time.h>
#include <unistd.h>
#include <spawn.h>
#include "call_tests.h"
#include "fake.h"
#include "../../overlay/src/nonos/spawn_nonos.h"

/* Into the layer under test, as the dispatch of sys.c does. */
long fs(long n, long a, long b, long c, long d)
{
	int handled = 0;
	return __nonos_file_syscall(n, a, b, c, d, 0, 0, &handled);
}

long sk(long n, long a, long b, long c, long d, long e, long f)
{
	int handled = 0;
	long r = __nonos_sock_syscall(n, a, b, c, d, e, f, &handled);
	if (!handled) r = __nonos_file_syscall(n, a, b, c, d, e, f, &handled);
	if (!handled) r = __nonos_poll_syscall(n, a, b, c, d, e, f, &handled);
	if (!handled) r = __nonos_timer_syscall(n, a, b, c, d, e, f, &handled);
	return r;
}

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static long open_file(const char *p, int flags)
{
	return fs(SYS_openat, AT_FDCWD, (long)p, flags, 0644);
}

/* L1: a vfs status above zero is no errno and no count. */
static int l1_status_positive(void)
{
	char buf[16];
	long fd = open_file("/f", O_RDWR | O_CREAT);
	CHECK(fd >= 0, "open: %ld", fd);
	fake_lie((struct fake_lie){ .op = 3, .status = 70000, .set_status = 1 });
	long r = fs(SYS_read, fd, (long)buf, sizeof buf, 0);
	CHECK(r <= (long)sizeof buf, "read returned %ld for a %zu-byte buffer", r, sizeof buf);
	CHECK(r == -EIO, "read returned %ld, not -EIO", r);
	return 0;
}

/* L2: a WRITE reply that claims more than was sent. */
static int l2_write_count(void)
{
	char buf[100];
	memset(buf, 'w', sizeof buf);
	long fd = open_file("/f", O_RDWR | O_CREAT);
	CHECK(fd >= 0, "open: %ld", fd);
	fake_lie((struct fake_lie){ .op = 4, .count_delta = 1 });
	long r = fs(SYS_write, fd, (long)buf, sizeof buf, 0);
	CHECK(r <= (long)sizeof buf, "write returned %ld for %zu bytes", r, sizeof buf);
	CHECK(r == -EIO, "write returned %ld, not -EIO", r);
	return 0;
}

/* L3: pwrite from two threads at their own offsets, on one description. */
#define ROUNDS 2000
#define SLOT 64
static long l3_fd;

static void *l3_writer(void *arg)
{
	long id = (long)arg;
	char pat[SLOT];
	memset(pat, 'A' + id, sizeof pat);
	for (int i = 0; i < ROUNDS; i++)
		if (fs(SYS_pwrite64, l3_fd, (long)pat, sizeof pat, (id * ROUNDS + i) * SLOT) != SLOT)
			return (void *)1;
	return 0;
}

static int l3_pwrite_race(void)
{
	pthread_t t[2];
	void *r0, *r1;
	/* This is about the offset lock, not about who may use a handle: the
	 * caller rule a shared description needs (cross_thread below). */
	fake_identity = FAKE_BY_PROCESS;
	l3_fd = open_file("/f", O_RDWR | O_CREAT);
	CHECK(l3_fd >= 0, "open: %ld", l3_fd);
	for (long i = 0; i < 2; i++) pthread_create(&t[i], 0, l3_writer, (void *)i);
	pthread_join(t[0], &r0);
	pthread_join(t[1], &r1);
	CHECK(!r0 && !r1, "a pwrite came back short");
	static char got[2 * ROUNDS * SLOT];
	/* A read returns at most what one vfs READ carries (64 KiB). */
	for (long at = 0, n; at < (long)sizeof got; at += n) {
		n = fs(SYS_pread64, l3_fd, (long)got + at, sizeof got - at, at);
		CHECK(n > 0, "pread at %ld returned %ld", at, n);
	}
	for (long i = 0; i < (long)sizeof got; i++)
		CHECK(got[i] == (i < ROUNDS * SLOT ? 'A' : 'B'),
		      "byte %ld is '%c': one thread wrote at the other's offset", i, got[i]);
	return 0;
}

/* L4 and the LIST trap: the listing is every stored path under the prefix,
 * and a lying one adds names that are no single component. Only the
 * the children of directory reach readdir, once each, plus "." and "..". */
static int l4_listing(void)
{
	static const char *names[] = {
		"/d/", "/d/ok", "/d/.", "/d/..", "/d/", "/d/sub/x", "/d/sub/y/",
		"/dx", "/d/ok", "/d/c\0d", 0
	};
	static const size_t lens[] = { 3, 5, 4, 5, 3, 8, 9, 3, 5, 6 };
	unsigned char body[512];
	size_t at = 0;
	for (int i = 0; names[i]; i++) {
		body[at] = lens[i];
		memcpy(body + at + 1, names[i], lens[i]);
		at += 1 + lens[i];
	}
	fake_dir("/d");
	/* Asked as "/d/"; "/dx", which only a lying service would add to that,
	 * stays in to show it is left out. */
	fake_listing("/d/", body, at);
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/d", O_RDONLY | O_DIRECTORY, 0);
	CHECK(fd >= 0, "opendir: %ld", fd);
	char out[4096], seen[256] = "";
	long n = fs(SYS_getdents64, fd, (long)out, sizeof out, 0);
	CHECK(n > 0, "getdents: %ld", n);
	for (long p = 0; p < n;) {
		struct dirent *d = (void *)(out + p);
		CHECK(strlen(d->d_name) < 64, "a name of %zu bytes", strlen(d->d_name));
		strcat(seen, d->d_name);
		if (d->d_type == DT_DIR) strcat(seen, "/");
		strcat(seen, " ");
		p += d->d_reclen;
	}
	CHECK(!strcmp(seen, "./ ../ ok sub/ "), "readdir gave \"%s\", not \"./ ../ ok sub/ \"", seen);
	return 0;
}

/* A file opened on one thread is used, and another opened, from a second
 * thread, under vfs/handles-per-process: each request carries the sending
 * the pid of thread, and the service maps it to the process that owns the
 * handle. A library that sent the pid of the opener would be refused from the
 * second thread as one thread posing as another. Under the current per-thread
 * service the write of the second thread still fails (the handle is the first
 those of * thread); that is the rule of the service, not those of the library. */
static long xt_fd;

static void *xt_thread(void *arg)
{
	(void)arg;
	if (fs(SYS_write, xt_fd, (long)"two", 3, 0) != 3) return (void *)1;
	long g = fs(SYS_openat, AT_FDCWD, (long)"/g", O_RDWR | O_CREAT, 0644);
	if (g < 0) return (void *)2;
	if (fs(SYS_write, g, (long)"three", 5, 0) != 5) return (void *)3;
	return 0;
}

static int cross_thread(void)
{
	pthread_t t;
	void *r;
	fake_identity = FAKE_BY_PROCESS;
	xt_fd = open_file("/f", O_RDWR | O_CREAT);
	CHECK(xt_fd >= 0, "open: %ld", xt_fd);
	CHECK(fs(SYS_write, xt_fd, (long)"one", 3, 0) == 3, "write on the opening thread");
	pthread_create(&t, 0, xt_thread, 0);
	pthread_join(t, &r);
	CHECK(r != (void *)1, "a write from a second thread to the first thread's file failed");
	CHECK(r != (void *)2, "an open on a second thread failed");
	CHECK(!r, "a write on a second thread's own file failed");
	return 0;
}

/* A connect that ran out of time or was lost is ENOTCONN: net.sockets
 * answers the handshake deadline and a lost connection with one status (6),
 * and a route refusal (15) and a reset (19) with their own. */
static int connect_status6(void)
{
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(80) };
	a.sin_addr.s_addr = htonl(0x0a000001);
	fake_lie((struct fake_lie){ .sockets = 1, .op = 6, .status = 6, .set_status = 1 });
	long r = sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0);
	CHECK(r == -ENOTCONN, "connect returned %ld, not -ENOTCONN (%d)", r, -ENOTCONN);
	return 0;
}

/* An address the library gave a name off Direct (names.c) is connected by
 * that name: CONNECT_HOST when the socket waits, CONNECT_HOST_NB and
 * EINPROGRESS when it does not; any other address goes as CONNECT. */
static int connect_by_name(void)
{
	unsigned char ip[4], again[4];
	CHECK(__nonos_stand_in("Example.ORG", 11, ip) == 0, "no address for the name");
	CHECK(ip[0] == 240, "address %u.%u.%u.%u is outside 240.0.0.0/8", ip[0], ip[1], ip[2], ip[3]);
	CHECK(__nonos_stand_in("example.org", 11, again) == 0 && !memcmp(ip, again, 4),
	      "the name in another case got another address");
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(443) };
	memcpy(&a.sin_addr, ip, 4);
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	long r = sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0);
	CHECK(r == 0, "connect returned %ld", r);
	CHECK(fake_host_op == 12, "op %d, not CONNECT_HOST", fake_host_op);
	CHECK(!strcmp(fake_host_name, "Example.ORG"), "name \"%s\"", fake_host_name);
	long n = sk(SYS_socket, AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0, 0, 0, 0);
	CHECK(n >= 0, "socket: %ld", n);
	r = sk(SYS_connect, n, (long)&a, sizeof a, 0, 0, 0);
	CHECK(r == -EINPROGRESS, "non-blocking connect returned %ld", r);
	CHECK(fake_host_op == 20, "op %d, not CONNECT_HOST_NB", fake_host_op);
	fake_host_op = 0;
	long d = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	a.sin_addr.s_addr = htonl(0x0a000001);
	CHECK(sk(SYS_connect, d, (long)&a, sizeof a, 0, 0, 0) == 0, "plain connect");
	CHECK(fake_host_op == 0, "a plain address went by name (op %d)", fake_host_op);
	return 0;
}

/* getsockname on a socket bound to port 0 gives back its address and the
 * port the library chose (libc-test functional/socket on boot 8). */
static int getsockname_bound(void)
{
	struct sockaddr_in sa = { .sin_family = AF_INET };
	socklen_t l = sizeof sa;
	long s = sk(SYS_socket, AF_INET, SOCK_DGRAM, IPPROTO_UDP, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	CHECK(sk(SYS_bind, s, (long)&sa, sizeof sa, 0, 0, 0) == 0, "bind");
	long r = sk(SYS_getsockname, s, (long)&sa, (long)&l, 0, 0, 0);
	CHECK(r == 0, "getsockname returned %ld", r);
	CHECK(ntohs(sa.sin_port) >= 49152, "port %d, not the one bind chose", ntohs(sa.sin_port));
	return 0;
}

/* SO_RCVTIMEO bounds a receive that nothing answers: it ends with EAGAIN
 * after about the time set, instead of waiting for ever. */
static int rcvtimeo(void)
{
	struct sockaddr_in sa = { .sin_family = AF_INET };
	struct timeval tv = { 0, 200 * 1000 }, got;
	socklen_t gl = sizeof got;
	char buf[8];
	long s = sk(SYS_socket, AF_INET, SOCK_DGRAM, IPPROTO_UDP, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	CHECK(sk(SYS_bind, s, (long)&sa, sizeof sa, 0, 0, 0) == 0, "bind");
	long r = sk(SYS_setsockopt, s, SOL_SOCKET, SO_RCVTIMEO, (long)&tv, sizeof tv, 0);
	CHECK(r == 0, "setsockopt SO_RCVTIMEO returned %ld", r);
	CHECK(sk(SYS_getsockopt, s, SOL_SOCKET, SO_RCVTIMEO, (long)&got, (long)&gl, 0) == 0
	      && got.tv_sec == 0 && got.tv_usec == 200000, "getsockopt gave a different time");
	struct timespec a, b;
	clock_gettime(CLOCK_MONOTONIC, &a);
	r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, 0, 0, 0);
	clock_gettime(CLOCK_MONOTONIC, &b);
	long ms = (b.tv_sec - a.tv_sec) * 1000 + (b.tv_nsec - a.tv_nsec) / 1000000;
	CHECK(r == -EAGAIN, "recvfrom returned %ld, not -EAGAIN", r);
	CHECK(ms >= 190 && ms < 2000, "it waited %ld ms for a 200 ms timeout", ms);
	return 0;
}

/* A TCP read while the peer is slow: the service answers "nothing yet" (an
 * empty success, or NO_TRANSPORT) and then the data. The read waits and gets
 * the data; it is neither an end of file nor a reset. */
static long stream_connected(void)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(80) };
	a.sin_addr.s_addr = htonl(0x0a000001);
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	if (s < 0 || sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0)) return -1;
	return s;
}

static int stream_after(int status)
{
	static const unsigned char hello[] = "hello";
	char buf[16];
	long s = stream_connected();
	CHECK(s >= 0, "socket and connect");
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .status = status, .set_status = 1,
	                            .set_body = 1, .body_len = 0 });
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .status = 0, .set_status = 1,
	                            .set_body = 1, .body = hello, .body_len = 5 });
	long r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, 0, 0, 0);
	CHECK(r == 5 && !memcmp(buf, "hello", 5), "read returned %ld, not the 5 bytes that came next", r);
	return 0;
}

/* The peer has closed: RECV still says "nothing yet", and POLL, where it is
 * served, says FINISHED. The read is the end of file, 0. */
static int stream_fin(void)
{
	static const unsigned char finished[] = { 4 };
	struct timeval tv = { 0, 300 * 1000 };
	char buf[16];
	long s = stream_connected();
	CHECK(s >= 0, "socket and connect");
	sk(SYS_setsockopt, s, SOL_SOCKET, SO_RCVTIMEO, (long)&tv, sizeof tv, 0);
	fake_lie((struct fake_lie){ .sockets = 1, .op = 13, .status = 0, .set_status = 1,
	                            .set_body = 1, .body = finished, .body_len = 1, .sticky = 1 });
	long r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, 0, 0, 0);
	CHECK(r == 0, "read returned %ld, not 0 for the peer's end of stream", r);
	return 0;
}

static int stream_empty_then_data(void) { return stream_after(0); }
static int stream_slow_then_data(void) { return stream_after(6); }

/* Two threads change the state of one socket at once, one binding it and one
 * connecting it, many times over: every bit each sets must stay set, and
 * under ThreadSanitizer (run.sh) no access may race. */
static long race_fd;

static void *race_bind(void *arg)
{
	struct sockaddr_in a = { .sin_family = AF_INET };
	(void)arg;
	sk(SYS_bind, race_fd, (long)&a, sizeof a, 0, 0, 0);
	return 0;
}

static void *race_connect(void *arg)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(80) };
	(void)arg;
	a.sin_addr.s_addr = htonl(0x0a000001);
	sk(SYS_connect, race_fd, (long)&a, sizeof a, 0, 0, 0);
	return 0;
}

static int sock_state_race(void)
{
	fake_identity = FAKE_BY_PROCESS;
	for (int i = 0; i < 200; i++) {
		pthread_t t[2];
		race_fd = sk(SYS_socket, AF_INET, SOCK_DGRAM, IPPROTO_UDP, 0, 0, 0);
		CHECK(race_fd >= 0, "socket: %ld", race_fd);
		pthread_create(&t[0], 0, race_bind, 0);
		pthread_create(&t[1], 0, race_connect, 0);
		pthread_join(t[0], 0);
		pthread_join(t[1], 0);
		struct sockaddr_in p;
		socklen_t l = sizeof p;
		long r = sk(SYS_getpeername, race_fd, (long)&p, (long)&l, 0, 0, 0);
		CHECK(r == 0 && ntohs(p.sin_port) == 80, "round %d: the connect was lost (getpeername %ld)", i, r);
		sk(SYS_close, race_fd, 0, 0, 0, 0, 0);
	}
	return 0;
}

/* The standard descriptors are set up by whichever thread first uses the
 * table: two threads doing so at once must both see them whole. */
static void *std_user(void *arg)
{
	(void)arg;
	return (void *)fs(SYS_fcntl, 1, F_GETFL, 0, 0);
}

static int std_from_threads(void)
{
	pthread_t t[2];
	void *r[2];
	for (int i = 0; i < 2; i++) pthread_create(&t[i], 0, std_user, 0);
	for (int i = 0; i < 2; i++) pthread_join(t[i], &r[i]);
	CHECK((long)r[0] >= 0 && (long)r[1] >= 0, "fcntl on stdout: %ld, %ld", (long)r[0], (long)r[1]);
	return 0;
}

/* A directory the store keeps no entry for, only files beneath it: stat
 * says it is a directory, as readdir of its parent does; a path with
 * nothing beneath it is still ENOENT. */
static int implicit_directory(void)
{
	static const char *names[] = { "/pkg/sub/README", 0 };
	unsigned char body[64];
	size_t at = 0;
	for (int i = 0; names[i]; i++) {
		size_t l = strlen(names[i]);
		body[at] = l;
		memcpy(body + at + 1, names[i], l);
		at += 1 + l;
	}
	fake_listing("/pkg/sub/", body, at);
	struct stat st;
	long r = fs(SYS_newfstatat, AT_FDCWD, (long)"/pkg/sub", (long)&st, 0);
	CHECK(r == 0, "stat of a directory with a file beneath it returned %ld", r);
	CHECK(S_ISDIR(st.st_mode), "mode %o is not a directory", st.st_mode);
	r = fs(SYS_newfstatat, AT_FDCWD, (long)"/pkg/none", (long)&st, 0);
	CHECK(r == -ENOENT, "stat of a path with nothing beneath it returned %ld, not -ENOENT", r);
	return 0;
}

/* The first calls of a process, on two threads at once, both look the
 * service up: the shared port must be filled without a race. */
static void *first_call(void *arg)
{
	struct stat st;
	(void)arg;
	return (void *)fs(SYS_newfstatat, AT_FDCWD, (long)"/nothing", (long)&st, 0);
}

static int port_race(void)
{
	pthread_t t[2];
	void *r[2];
	/* Path calls from a thread name the thread, as vfs_pool asks today. */
	for (int i = 0; i < 2; i++) pthread_create(&t[i], 0, first_call, 0);
	for (int i = 0; i < 2; i++) pthread_join(t[i], &r[i]);
	CHECK((long)r[0] == -ENOENT && (long)r[1] == -ENOENT, "stat: %ld, %ld", (long)r[0], (long)r[1]);
	return 0;
}

/* STAT answering a size off_t cannot hold, or one at its very edge: the
 * edge is described exactly, with no overflow in the block count, and
 * beyond it stat says EOVERFLOW rather than a negative size. */
static int stat_size_edges(void)
{
	unsigned char reply[20] = {0};
	struct stat st;
	long fd = open_file("/f", O_RDWR | O_CREAT);
	CHECK(fd >= 0, "open: %ld", fd);
	uint64_t big = INT64_MAX;
	memcpy(reply, &big, 8);
	fake_lie((struct fake_lie){ .op = 5, .set_body = 1, .body = reply, .body_len = 20 });
	long r = fs(SYS_newfstatat, AT_FDCWD, (long)"/f", (long)&st, 0);
	CHECK(r == 0, "stat of a %llu-byte file returned %ld", (unsigned long long)big, r);
	CHECK(st.st_size == INT64_MAX, "st_size %lld", (long long)st.st_size);
	CHECK(st.st_blocks == INT64_MAX / 512 + 1, "st_blocks %lld", (long long)st.st_blocks);
	big = UINT64_MAX;
	memcpy(reply, &big, 8);
	fake_lie((struct fake_lie){ .op = 5, .set_body = 1, .body = reply, .body_len = 20 });
	r = fs(SYS_newfstatat, AT_FDCWD, (long)"/f", (long)&st, 0);
	CHECK(r == -EOVERFLOW, "stat of a 2^64-1 byte file returned %ld, not -EOVERFLOW", r);
	return 0;
}

/* SEEK answering a position past what a long holds: lseek says EOVERFLOW,
 * never a negative number that reads as an errno. */
static int seek_position_edge(void)
{
	unsigned char reply[8];
	long fd = open_file("/f", O_RDWR | O_CREAT);
	CHECK(fd >= 0, "open: %ld", fd);
	uint64_t pos = UINT64_MAX - 4;
	memcpy(reply, &pos, 8);
	fake_lie((struct fake_lie){ .op = 16, .set_body = 1, .body = reply, .body_len = 8 });
	long r = fs(SYS_lseek, fd, 0, SEEK_END, 0);
	CHECK(r == -EOVERFLOW, "lseek returned %ld, not -EOVERFLOW", r);
	return 0;
}

/* tcgetattr and tcsetattr on the Terminal: the settings start as Linux
 * cooked defaults and come back as set, and a change of ICANON or ECHO is
 * written to the Terminal as the private mode that makes it (?7727 keys
 * raw, ?7728 no echo), once, and not again for a setting that did not
 * change. Before, TCGETS on the Terminal was ENOSYS, which isatty saying
 * yes made fatal to the test runner of CPython. */
static int termios_terminal(void)
{
	struct termios t, back;
	fake_console(7, "", 0);
	long r = fs(SYS_ioctl, 0, TCGETS, (long)&t, 0);
	CHECK(r == 0, "TCGETS on the terminal returned %ld", r);
	CHECK((t.c_lflag & (ICANON | ECHO | ISIG)) == (ICANON | ECHO | ISIG), "lflag %o is not cooked", t.c_lflag);
	CHECK(t.c_iflag & ICRNL, "iflag %o lacks ICRNL", t.c_iflag);
	CHECK(t.c_cc[VMIN] == 1 && t.c_cc[VINTR] == 3, "cc VMIN %d VINTR %d", t.c_cc[VMIN], t.c_cc[VINTR]);
	t.c_lflag &= ~(ICANON | ECHO);
	t.c_cc[VMIN] = 0;
	r = fs(SYS_ioctl, 0, TCSETS, (long)&t, 0);
	CHECK(r == 0, "TCSETS raw returned %ld", r);
	CHECK(fake_stdout_len == 16 && !memcmp(fake_stdout, "\33[?7727h\33[?7728h", 16),
	      "raw wrote %zu bytes, not ?7727h ?7728h", fake_stdout_len);
	memset(&back, 0x55, sizeof back);
	r = fs(SYS_ioctl, 1, TCGETS, (long)&back, 0);
	CHECK(r == 0 && !(back.c_lflag & (ICANON | ECHO)) && back.c_cc[VMIN] == 0,
	      "the settings did not come back as set (%ld, lflag %o)", r, back.c_lflag);
	r = fs(SYS_ioctl, 0, TCSETSW, (long)&t, 0);
	CHECK(r == 0 && fake_stdout_len == 16, "an unchanged setting wrote again (%ld, %zu)", r, fake_stdout_len);
	t.c_lflag |= ICANON | ECHO;
	r = fs(SYS_ioctl, 0, TCSETS, (long)&t, 0);
	CHECK(r == 0 && fake_stdout_len == 32 && !memcmp(fake_stdout + 16, "\33[?7727l\33[?7728l", 16),
	      "cooked again wrote %zu bytes, not ?7727l ?7728l", fake_stdout_len - 16);
	return 0;
}

/* Off the Terminal: a descriptor that is not one is ENOTTY; with stdin on
 * the Terminal but stdout elsewhere (`> f`), a change the Terminal must be
 * told of cannot reach it, so it is EIO and the setting stays as it was,
 * not a success that changes nothing. */
static int termios_elsewhere(void)
{
	struct termios t;
	fake_console(0, "", 0);
	long r = fs(SYS_ioctl, 0, TCGETS, (long)&t, 0);
	CHECK(r == -ENOTTY, "TCGETS off a terminal returned %ld", r);
	fake_console(1, "", 0);                       /* stdin only */
	CHECK(fs(SYS_ioctl, 0, TCGETS, (long)&t, 0) == 0, "TCGETS on stdin failed");
	t.c_lflag &= ~ECHO;
	r = fs(SYS_ioctl, 0, TCSETS, (long)&t, 0);
	CHECK(r == -EIO, "an echo change with stdout elsewhere returned %ld, not -EIO", r);
	CHECK(fake_stdout_len == 0, "it wrote %zu bytes elsewhere", fake_stdout_len);
	CHECK(fs(SYS_ioctl, 0, TCGETS, (long)&t, 0) == 0 && (t.c_lflag & ECHO), "the failed change was kept");
	return 0;
}

/* Keys raw: the Terminal sends Enter as a carriage return, which ICRNL
 * reads as a newline as on Linux; IGNCR drops it; TCSETSF and tcflush
 * discard input sent and not yet read. */
static int termios_input(void)
{
	struct termios t;
	char buf[16];
	fake_console(7, "ab\r\0old\0new\r", 13);
	CHECK(fs(SYS_ioctl, 0, TCGETS, (long)&t, 0) == 0, "TCGETS failed");
	t.c_lflag &= ~ICANON;
	CHECK(fs(SYS_ioctl, 0, TCSETS, (long)&t, 0) == 0, "TCSETS failed");
	long r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == 3 && !memcmp(buf, "ab\n", 3), "Enter read as %ld bytes '%.*s', not ab and a newline", r, (int)(r > 0 ? r : 0), buf);
	t.c_iflag = (t.c_iflag & ~ICRNL) | IGNCR;
	CHECK(fs(SYS_ioctl, 0, TCSETSF, (long)&t, 0) == 0, "TCSETSF failed");
	fake_console(7, "x\r", 2);
	r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == 1 && buf[0] == 'x', "under IGNCR read %ld bytes", r);
	/* What was sent and not read is gone after each discard: a
	 * non-blocking read finds nothing waiting. */
	CHECK(fs(SYS_fcntl, 0, F_SETFL, O_NONBLOCK, 0) == 0, "F_SETFL failed");
	fake_console(7, "old\0new", 7);
	CHECK(fs(SYS_ioctl, 0, TCFLSH, TCIFLUSH, 0) == 0, "TCFLSH failed");
	r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == -EAGAIN, "after tcflush a read returned %ld, not -EAGAIN", r);
	fake_console(7, "old\0new", 7);
	CHECK(fs(SYS_ioctl, 0, TCSETSF, (long)&t, 0) == 0, "TCSETSF failed");
	r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == -EAGAIN, "after TCSETSF a read returned %ld, not -EAGAIN", r);
	CHECK(fs(SYS_ioctl, 0, TCFLSH, 7, 0) == -EINVAL, "TCFLSH with a bad queue was not EINVAL");
	return 0;
}

/* A descriptor duplicated from the terminal is the terminal: tcgetattr
 * and the window size answer for dup(0) as for 0, and a file is not one. */
static int termios_dup(void)
{
	struct termios t;
	struct winsize w;
	fake_console(7, "", 0);
	long d = fs(SYS_dup, 0, 0, 0, 0);
	CHECK(d > 2, "dup(0) returned %ld", d);
	long r = fs(SYS_ioctl, d, TCGETS, (long)&t, 0);
	CHECK(r == 0, "TCGETS on dup(0) returned %ld, not 0", r);
	r = fs(SYS_ioctl, d, TIOCGWINSZ, (long)&w, 0);
	CHECK(r == 0 && w.ws_row == 24 && w.ws_col == 80, "TIOCGWINSZ on dup(0) returned %ld", r);
	long f = fs(SYS_open, (long)"/f", O_RDWR | O_CREAT, 0644, 0);
	CHECK(f >= 0, "open /f returned %ld", f);
	r = fs(SYS_ioctl, f, TCGETS, (long)&t, 0);
	CHECK(r == -ENOTTY, "TCGETS on a file returned %ld, not -ENOTTY", r);
	return 0;
}

/* Under IGNCR a key that is only a carriage return leaves nothing to read:
 * the read waits for the next key, and is never an end of file. */
static int termios_lone_cr(void)
{
	struct termios t;
	char buf[8];
	fake_console(7, "\r\0y", 3);
	CHECK(fs(SYS_ioctl, 0, TCGETS, (long)&t, 0) == 0, "TCGETS failed");
	t.c_lflag &= ~ICANON;
	t.c_iflag = (t.c_iflag & ~ICRNL) | IGNCR;
	CHECK(fs(SYS_ioctl, 0, TCSETS, (long)&t, 0) == 0, "TCSETS failed");
	long r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == 1 && buf[0] == 'y', "a lone CR then y read as %ld bytes, not y", r);
	return 0;
}

/* A pipe between descriptors of this process: what goes in comes out in
 * order, an empty pipe with its write end closed is end of file, a write
 * with its read end closed is EPIPE, and it is a FIFO that cannot seek. */
static int pipe_basic(void)
{
	int p[2];
	char buf[16];
	struct stat st;
	CHECK(fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "pipe2 failed");
	CHECK(p[0] > 2 && p[1] > 2 && p[0] != p[1], "pipe gave %d and %d", p[0], p[1]);
	CHECK(fs(SYS_write, p[1], (long)"hello", 5, 0) == 5, "write to the pipe");
	int unread = -1;
	CHECK(fs(SYS_ioctl, p[0], FIONREAD, (long)&unread, 0) == 0 && unread == 5, "FIONREAD says %d, not 5", unread);
	long r = fs(SYS_read, p[0], (long)buf, sizeof buf, 0);
	CHECK(r == 5 && !memcmp(buf, "hello", 5), "read back %ld bytes", r);
	CHECK(fs(SYS_fstat, p[0], (long)&st, 0, 0) == 0 && S_ISFIFO(st.st_mode), "fstat is not a FIFO");
	CHECK(fs(SYS_lseek, p[0], 0, SEEK_SET, 0) == -ESPIPE, "lseek on a pipe was not ESPIPE");
	CHECK(fs(SYS_read, p[1], (long)buf, 1, 0) == -EBADF, "a read of the write end was not EBADF");
	CHECK(fs(SYS_close, p[1], 0, 0, 0) == 0, "close of the write end");
	r = fs(SYS_read, p[0], (long)buf, sizeof buf, 0);
	CHECK(r == 0, "an empty pipe with no writer read %ld, not end of file", r);
	CHECK(fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "second pipe2 failed");
	CHECK(fs(SYS_close, p[0], 0, 0, 0) == 0, "close of the read end");
	r = fs(SYS_write, p[1], (long)"x", 1, 0);
	CHECK(r == -EPIPE, "a write with no reader returned %ld, not -EPIPE", r);
	return 0;
}

/* O_NONBLOCK: an empty pipe is EAGAIN, and a write of at most PIPE_BUF
 * bytes that does not fit whole is EAGAIN, never a part of it. */
static int pipe_nonblock(void)
{
	int p[2];
	static char big[65536 - 100], chunk[4096];
	CHECK(fs(SYS_pipe2, (long)p, O_NONBLOCK, 0, 0) == 0, "pipe2 O_NONBLOCK failed");
	char c;
	long r = fs(SYS_read, p[0], (long)&c, 1, 0);
	CHECK(r == -EAGAIN, "an empty non-blocking read returned %ld", r);
	r = fs(SYS_write, p[1], (long)big, sizeof big, 0);
	CHECK(r == (long)sizeof big, "filling the pipe wrote %ld", r);
	r = fs(SYS_write, p[1], (long)chunk, sizeof chunk, 0);
	CHECK(r == -EAGAIN, "a 4096-byte write into 100 bytes of room returned %ld, not -EAGAIN", r);
	r = fs(SYS_write, p[1], (long)chunk, 100, 0);
	CHECK(r == 100, "a write that fits returned %ld", r);
	CHECK(fs(SYS_pipe2, (long)p, O_DIRECT, 0, 0) == -EINVAL, "packet mode was not refused");
	return 0;
}

/* Two writers of PIPE_BUF-sized blocks and a reader on three threads: every
 * block arrives whole, never interleaved with those of the other writer. */
static int pt_fds[2];

static void *pt_writer(void *arg)
{
	char block[4096];
	memset(block, (int)(long)arg, sizeof block);
	for (int i = 0; i < 64; i++)
		if (fs(SYS_write, pt_fds[1], (long)block, sizeof block, 0) != (long)sizeof block) return (void *)1;
	return 0;
}

static int pipe_threads(void)
{
	pthread_t w[2];
	CHECK(fs(SYS_pipe2, (long)pt_fds, 0, 0, 0) == 0, "pipe2 failed");
	pthread_create(&w[0], 0, pt_writer, (void *)'a');
	pthread_create(&w[1], 0, pt_writer, (void *)'b');
	static char got[2 * 64 * 4096];
	size_t have = 0;
	while (have < sizeof got) {
		long r = fs(SYS_read, pt_fds[0], (long)got + have, sizeof got - have, 0);
		CHECK(r > 0, "read returned %ld after %zu bytes", r, have);
		have += r;
	}
	void *r0, *r1;
	pthread_join(w[0], &r0);
	pthread_join(w[1], &r1);
	CHECK(!r0 && !r1, "a writer's write came back short");
	for (size_t b = 0; b < sizeof got; b += 4096)
		for (size_t i = 1; i < 4096; i++)
			CHECK(got[b + i] == got[b], "block at %zu is interleaved at byte %zu", b, i);
	return 0;
}

/* /dev/null: reads end at once, writes are taken whole, and it stats as
 * Linux character device 1:3, which the store itself has no entry for. */
static int dev_null(void)
{
	char c;
	struct stat st;
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/dev/null", O_RDWR, 0);
	CHECK(fd >= 0, "open /dev/null returned %ld", fd);
	CHECK(fs(SYS_read, fd, (long)&c, 1, 0) == 0, "a read of /dev/null was not end of file");
	CHECK(fs(SYS_write, fd, (long)"abc", 3, 0) == 3, "a write to /dev/null was not taken");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0 && S_ISCHR(st.st_mode) && st.st_rdev == ((1 << 8) | 3),
	      "fstat of /dev/null is not the 1:3 character device");
	CHECK(fs(SYS_stat, (long)"/dev/null", (long)&st, 0, 0) == 0 && S_ISCHR(st.st_mode), "stat of /dev/null");
	CHECK(fs(SYS_openat, AT_FDCWD, (long)"/dev/null", O_RDONLY | O_DIRECTORY, 0) == -ENOTDIR, "O_DIRECTORY was not ENOTDIR");
	return 0;
}

/* The other memory devices, as Linux has them: /dev/zero reads zeros and
 * takes writes, /dev/full reads zeros and refuses writes (ENOSPC),
 * /dev/urandom reads the random bytes of the kernel; each stats as its own 1:minor.
 * A child can take only /dev/null as a stream: reading zeros needs a relay. */
static int store_program(const char *base);

static int dev_memory(void)
{
	unsigned char buf[64];
	struct stat st;
	long z = fs(SYS_openat, AT_FDCWD, (long)"/dev/zero", O_RDWR, 0);
	long f = fs(SYS_openat, AT_FDCWD, (long)"/dev/full", O_RDWR, 0);
	long u = fs(SYS_openat, AT_FDCWD, (long)"/dev/urandom", O_RDONLY, 0);
	CHECK(z >= 0 && f >= 0 && u >= 0, "open: %ld %ld %ld", z, f, u);
	memset(buf, 1, sizeof buf);
	CHECK(fs(SYS_read, z, (long)buf, sizeof buf, 0) == sizeof buf && !buf[0] && !buf[63], "/dev/zero read");
	CHECK(fs(SYS_write, z, (long)"abc", 3, 0) == 3, "a write to /dev/zero was not taken");
	memset(buf, 1, sizeof buf);
	CHECK(fs(SYS_read, f, (long)buf, 8, 0) == 8 && !buf[7], "/dev/full read");
	CHECK(fs(SYS_write, f, (long)"abc", 3, 0) == -ENOSPC, "a write to /dev/full was not ENOSPC");
	memset(buf, 0, sizeof buf);
	CHECK(fs(SYS_read, u, (long)buf, sizeof buf, 0) == sizeof buf && buf[0] == 0x5a && buf[63] == 0x5a,
	      "/dev/urandom did not give the kernel's bytes");
	CHECK(fs(SYS_fstat, z, (long)&st, 0, 0) == 0 && S_ISCHR(st.st_mode) && st.st_rdev == ((1 << 8) | 5), "/dev/zero is 1:5");
	CHECK(fs(SYS_stat, (long)"/dev/urandom", (long)&st, 0, 0) == 0 && st.st_rdev == ((1 << 8) | 9), "/dev/urandom is 1:9");
	pid_t pid;
	char *argv[] = { "prog", 0 }, *envp[] = { 0 };
	fake_spawn_cap = 1;
	CHECK(store_program("/capsules/prog") == 0, "storing the program");
	struct nonos_spawn_action zin[] = { { NONOS_SPAWN_DUP2, 0, (int)z, 0, 0, 0 } };
	CHECK(__nonos_spawn(&pid, "/capsules/prog", 0, zin, 1, 0, argv, envp) == ENOTSUP, "/dev/zero as a child's stdin");
	return 0;
}

/* A Unix stream socketpair: both ways, end of file after the peer shuts
 * its side for writing, EPIPE once the peer is gone, unnamed addresses,
 * and named sockets refused, since nothing names them on NONOS. */
static int socketpair_stream(void)
{
	int sv[2];
	char buf[16];
	CHECK(sk(SYS_socketpair, AF_UNIX, SOCK_STREAM, 0, (long)sv, 0, 0) == 0, "socketpair failed");
	CHECK(sk(SYS_sendto, sv[0], (long)"ping", 4, 0, 0, 0) == 4, "send one way");
	CHECK(fs(SYS_read, sv[1], (long)buf, sizeof buf, 0) == 4 && !memcmp(buf, "ping", 4), "read the other");
	CHECK(fs(SYS_write, sv[1], (long)"pong", 4, 0) == 4, "write back");
	CHECK(sk(SYS_recvfrom, sv[0], (long)buf, sizeof buf, 0, 0, 0) == 4 && !memcmp(buf, "pong", 4), "recv back");
	struct sockaddr_storage ss;
	socklen_t len = sizeof ss;
	CHECK(sk(SYS_getsockname, sv[0], (long)&ss, (long)&len, 0, 0, 0) == 0 && len == sizeof(sa_family_t)
	      && ss.ss_family == AF_UNIX, "getsockname is not an unnamed AF_UNIX address");
	int type = 0;
	len = sizeof type;
	CHECK(sk(SYS_getsockopt, sv[0], SOL_SOCKET, SO_TYPE, (long)&type, (long)&len, 0) == 0 && type == SOCK_STREAM,
	      "SO_TYPE is %d", type);
	CHECK(sk(SYS_shutdown, sv[1], SHUT_WR, 0, 0, 0, 0) == 0, "shutdown SHUT_WR");
	long r = sk(SYS_recvfrom, sv[0], (long)buf, sizeof buf, 0, 0, 0);
	CHECK(r == 0, "after the peer's SHUT_WR a read returned %ld, not end of file", r);
	CHECK(sk(SYS_sendto, sv[1], (long)"x", 1, 0, 0, 0) == -EPIPE, "a send after SHUT_WR was not EPIPE");
	CHECK(fs(SYS_close, sv[1], 0, 0, 0) == 0, "close the peer");
	CHECK(sk(SYS_sendto, sv[0], (long)"x", 1, 0, 0, 0) == -EPIPE, "a send to a closed peer was not EPIPE");
	struct sockaddr_un un = { .sun_family = AF_UNIX, .sun_path = "/tmp/s" };
	long s = sk(SYS_socket, AF_UNIX, SOCK_STREAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket(AF_UNIX) returned %ld", s);
	CHECK(sk(SYS_bind, s, (long)&un, sizeof un, 0, 0, 0) == -EOPNOTSUPP, "bind of a Unix path was not EOPNOTSUPP");
	CHECK(sk(SYS_connect, s, (long)&un, sizeof un, 0, 0, 0) == -EOPNOTSUPP, "connect to a Unix path was not EOPNOTSUPP");
	CHECK(sk(SYS_socketpair, AF_INET, SOCK_STREAM, 0, (long)sv, 0, 0) == -EOPNOTSUPP, "an AF_INET pair was not EOPNOTSUPP");
	return 0;
}

/* A Unix datagram pair keeps each message whole and apart; a read shorter
 * than the message cuts it and drops the rest, reporting MSG_TRUNC. */
static int socketpair_dgram(void)
{
	int sv[2];
	char buf[16];
	CHECK(sk(SYS_socketpair, AF_UNIX, SOCK_DGRAM, 0, (long)sv, 0, 0) == 0, "socketpair failed");
	CHECK(sk(SYS_sendto, sv[0], (long)"one", 3, 0, 0, 0) == 3, "send one");
	CHECK(sk(SYS_sendto, sv[0], (long)"second", 6, 0, 0, 0) == 6, "send second");
	long r = sk(SYS_recvfrom, sv[1], (long)buf, sizeof buf, 0, 0, 0);
	CHECK(r == 3 && !memcmp(buf, "one", 3), "the first datagram read as %ld bytes", r);
	struct iovec v = { buf, 3 };
	struct msghdr m = { .msg_iov = &v, .msg_iovlen = 1 };
	r = sk(SYS_recvmsg, sv[1], (long)&m, 0, 0, 0, 0);
	CHECK(r == 3 && !memcmp(buf, "sec", 3) && (m.msg_flags & MSG_TRUNC), "a cut datagram read %ld, flags %x", r, m.msg_flags);
	r = sk(SYS_recvfrom, sv[1], (long)buf, sizeof buf, MSG_DONTWAIT, 0, 0);
	CHECK(r == -EAGAIN, "the cut datagram's rest was not dropped (%ld)", r);
	return 0;
}

/* poll on a pipe: nothing ready at first, POLLIN once bytes are in, and a
 * poll asleep wakes as soon as another thread writes, not at its timeout. */
static int pp_fds[2];

static void *pp_late_writer(void *arg)
{
	(void)arg;
	struct timespec ts = { 0, 50 * 1000000 };
	nanosleep(&ts, 0);
	fs(SYS_write, pp_fds[1], (long)"x", 1, 0);
	return 0;
}

static int poll_pipe(void)
{
	CHECK(fs(SYS_pipe2, (long)pp_fds, 0, 0, 0) == 0, "pipe2 failed");
	struct pollfd p[2] = { { pp_fds[0], POLLIN, 0 }, { pp_fds[1], POLLOUT, 0 } };
	long r = sk(SYS_poll, (long)p, 1, 0, 0, 0, 0);
	CHECK(r == 0 && p[0].revents == 0, "an empty pipe polled ready (%ld, %x)", r, p[0].revents);
	r = sk(SYS_poll, (long)&p[1], 1, 0, 0, 0, 0);
	CHECK(r == 1 && (p[1].revents & POLLOUT), "an empty pipe's write end was not writable");
	pthread_t t;
	pthread_create(&t, 0, pp_late_writer, 0);
	struct timespec a, b;
	clock_gettime(CLOCK_MONOTONIC, &a);
	r = sk(SYS_poll, (long)p, 1, 3000, 0, 0, 0);
	clock_gettime(CLOCK_MONOTONIC, &b);
	pthread_join(t, 0);
	long ms = (b.tv_sec - a.tv_sec) * 1000 + (b.tv_nsec - a.tv_nsec) / 1000000;
	CHECK(r == 1 && (p[0].revents & POLLIN), "poll after the write returned %ld, %x", r, p[0].revents);
	CHECK(ms < 1000, "poll woke %ld ms after a write made 50 ms in", ms);
	CHECK(fs(SYS_close, pp_fds[1], 0, 0, 0) == 0, "close the write end");
	char c;
	fs(SYS_read, pp_fds[0], (long)&c, 1, 0);
	r = sk(SYS_poll, (long)p, 1, 0, 0, 0, 0);
	CHECK(r == 1 && (p[0].revents & POLLHUP), "a read end with no writer did not poll POLLHUP (%x)", p[0].revents);
	return 0;
}

/* Files and /dev/null are always ready, a closed descriptor is POLLNVAL,
 * a negative one is skipped; select agrees and fails EBADF on a bad one. */
static int poll_kinds(void)
{
	long f = fs(SYS_openat, AT_FDCWD, (long)"/f", O_RDWR | O_CREAT, 0644);
	long n = fs(SYS_openat, AT_FDCWD, (long)"/dev/null", O_RDWR, 0);
	CHECK(f >= 0 && n >= 0, "open failed");
	struct pollfd p[4] = { { f, POLLIN | POLLOUT, 0 }, { n, POLLIN, 0 }, { 900, POLLIN, 0 }, { -1, POLLIN, 0 } };
	long r = sk(SYS_poll, (long)p, 4, 0, 0, 0, 0);
	CHECK(r == 3, "poll counted %ld ready, not 3", r);
	CHECK(p[0].revents == (POLLIN | POLLOUT) && p[1].revents == POLLIN, "file %x, null %x", p[0].revents, p[1].revents);
	CHECK(p[2].revents == POLLNVAL && p[3].revents == 0, "bad %x, skipped %x", p[2].revents, p[3].revents);
	int pf[2];
	CHECK(fs(SYS_pipe2, (long)pf, 0, 0, 0) == 0, "pipe2");
	fd_set rd, wr;
	FD_ZERO(&rd); FD_ZERO(&wr);
	FD_SET(pf[0], &rd); FD_SET(pf[1], &wr); FD_SET(f, &rd);
	struct timeval tv = { 0, 0 };
	r = sk(SYS_select, pf[1] + 1 > f + 1 ? pf[1] + 1 : f + 1, (long)&rd, (long)&wr, 0, (long)&tv, 0);
	CHECK(r == 2 && FD_ISSET(f, &rd) && !FD_ISSET(pf[0], &rd) && FD_ISSET(pf[1], &wr), "select counted %ld", r);
	FD_ZERO(&rd); FD_SET(800, &rd);
	r = sk(SYS_select, 801, (long)&rd, 0, 0, (long)&tv, 0);
	CHECK(r == -EBADF, "select on a closed descriptor returned %ld, not -EBADF", r);
	return 0;
}

/* poll on stdin: input the Terminal sent is ready, and the read after the
 * poll still gets it: the check keeps what it took. */
static int poll_console(void)
{
	char buf[8];
	fake_console(7, "k", 1);
	struct pollfd p = { 0, POLLIN, 0 };
	long r = sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0);
	CHECK(r == 1 && (p.revents & POLLIN), "stdin with input did not poll ready (%ld, %x)", r, p.revents);
	r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == 1 && buf[0] == 'k', "the read after poll got %ld bytes, not the key", r);
	r = sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0);
	CHECK(r == 0, "stdin polled ready again with nothing left (%ld)", r);
	return 0;
}

/* Network descriptors: a connected stream reports the bits of POLL; a listener
 * is ready when a connection is waiting, and accept then hands out that
 * very one; a datagram socket is ready when a datagram has come, and recv
 * then returns it. */
static int poll_net(void)
{
	/* A datagram as the UDP service hands it: its sender (10.0.0.2:53, the
	 * port little endian) ahead of the payload. */
	static const unsigned char writable[] = { 2 }, child[] = { 7, 0, 0, 0 },
		dgram[] = { 10, 0, 0, 2, 53, 0, 'd', 'g', 'r', 'a', 'm' };
	long s = stream_connected();
	CHECK(s >= 0, "socket and connect");
	fake_lie((struct fake_lie){ .sockets = 1, .op = 13, .status = 0, .set_status = 1,
	                            .set_body = 1, .body = writable, .body_len = 1 });
	struct pollfd p = { s, POLLIN | POLLOUT, 0 };
	long r = sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0);
	CHECK(r == 1 && p.revents == POLLOUT, "a writable stream polled %x", p.revents);

	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(8080) };
	long l = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	CHECK(l >= 0 && !sk(SYS_bind, l, (long)&a, sizeof a, 0, 0, 0) && !sk(SYS_listen, l, 4, 0, 0, 0, 0), "listen");
	fake_lie((struct fake_lie){ .sockets = 1, .op = 5, .status = 0, .set_status = 1,
	                            .set_body = 1, .body = child, .body_len = 4 });
	p = (struct pollfd){ l, POLLIN, 0 };
	r = sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0);
	CHECK(r == 1 && (p.revents & POLLIN), "a listener with a connection waiting polled %x", p.revents);
	fs(SYS_fcntl, l, F_SETFL, O_NONBLOCK, 0);
	long c = sk(SYS_accept4, l, 0, 0, 0, 0, 0);
	CHECK(c >= 0, "accept after poll returned %ld: the connection poll saw was lost", c);

	long u = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	a.sin_port = htons(5353);
	CHECK(u >= 0 && !sk(SYS_bind, u, (long)&a, sizeof a, 0, 0, 0), "udp bind");
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .status = 0, .set_status = 1,
	                            .set_body = 1, .body = dgram, .body_len = sizeof dgram });
	p = (struct pollfd){ u, POLLIN, 0 };
	r = sk(SYS_poll, (long)&p, 1, 0, 0, 0, 0);
	CHECK(r == 1 && (p.revents & POLLIN), "a udp socket with a datagram polled %x", p.revents);
	char buf[16];
	r = sk(SYS_recvfrom, u, (long)buf, sizeof buf, MSG_DONTWAIT, 0, 0);
	CHECK(r == 5 && !memcmp(buf, "dgram", 5), "recv after poll returned %ld: the datagram was lost", r);
	return 0;
}

static long ms_since(const struct timespec *a)
{
	struct timespec b;
	clock_gettime(CLOCK_MONOTONIC, &b);
	return (b.tv_sec - a->tv_sec) * 1000 + (b.tv_nsec - a->tv_nsec) / 1000000;
}

struct rise_later { uint32_t handle; unsigned bits; int after_ms; };

static void *rise_later(void *arg)
{
	struct rise_later *r = arg;
	struct timespec t = { 0, r->after_ms * 1000000L };
	nanosleep(&t, 0);
	fake_sock_level(r->handle, r->bits);
	return 0;
}

/* Where net.sockets has WATCH and ARM, a poll that waits on a socket sleeps
 * in the inbox of its thread until the doorbell, instead of asking every few
 * milliseconds; it wakes as the socket becomes readable, and its watch is
 * gone once it returns. */
static int poll_doorbell(void)
{
	fake_watch = 1;
	long s = stream_connected();                  /* handle 1 */
	CHECK(s >= 0, "socket and connect");
	fake_sock_level(1, 2);                        /* writable, nothing to read */
	struct pollfd p = { s, POLLIN, 0 };
	struct rise_later later = { 1, 3, 300 };
	pthread_t t;
	long calls = fake_calls;
	struct timespec a;
	clock_gettime(CLOCK_MONOTONIC, &a);
	pthread_create(&t, 0, rise_later, &later);
	long r = sk(SYS_poll, (long)&p, 1, 3000, 0, 0, 0);
	long ms = ms_since(&a);
	pthread_join(t, 0);
	CHECK(r == 1 && p.revents == POLLIN, "poll on a socket made readable returned %ld, %x", r, p.revents);
	CHECK(ms < 1500, "poll woke %ld ms after the socket became readable 300 ms in", ms);
	CHECK(fake_calls - calls < 12, "%ld service calls in a 300 ms wait: it asked on a slice instead of sleeping",
	      fake_calls - calls);
	/* Read until nothing is left (the service arms reading again for a
	 * socket it watches), and let more arrive: nobody is to be rung. */
	char buf[8];
	sk(SYS_recvfrom, s, (long)buf, sizeof buf, MSG_DONTWAIT, 0, 0);
	long bells = fake_doorbells;
	fake_sock_level(1, 0);
	fake_sock_level(1, 1);
	CHECK(fake_doorbells == bells, "the socket was still watched after poll returned");
	return 0;
}

/* A doorbell that lands while the thread waits on the reply of a call is lost
 * (the kernel drops it): one rung during the poll WATCH of a second
 * socket must still end the wait, from ARM(0) reply. */
static int poll_doorbell_lost(void)
{
	fake_watch = 1;
	long s1 = stream_connected(), s2 = stream_connected();   /* handles 1, 2 */
	CHECK(s1 >= 0 && s2 >= 0, "sockets");
	fake_rise = (struct fake_rise){ .at_watch = 2, .handle = 1, .bits = 1 };
	struct pollfd p[2] = { { s1, POLLIN, 0 }, { s2, POLLIN, 0 } };
	struct timespec a;
	clock_gettime(CLOCK_MONOTONIC, &a);
	long r = sk(SYS_poll, (long)p, 2, 2000, 0, 0, 0);
	long ms = ms_since(&a);
	CHECK(fake_dropped > 0, "the test lost no doorbell (%ld rung)", fake_doorbells);
	CHECK(r == 1 && p[0].revents == POLLIN && !p[1].revents,
	      "poll returned %ld (%x, %x) after %ld ms: the lost doorbell's news never came back", r,
	      p[0].revents, p[1].revents, ms);
	CHECK(ms < 1000, "poll took %ld ms to hear of a socket readable from the start of its wait", ms);
	return 0;
}

static int wake_fd;

static void *write_later(void *arg)
{
	(void)arg;
	struct timespec t = { 0, 100 * 1000000L };
	nanosleep(&t, 0);
	fs(SYS_write, wake_fd, (long)"x", 1, 0);
	return 0;
}

/* One wait of poll_doorbell_local on the socket and the pipe, which a
 * thread writes 100 ms in: it ends in time, and in round 2 sleeps without
 * looking again on a slice. */
static int local_round(int round, long s, int rfd)
{
	struct pollfd p[2] = { { s, POLLIN, 0 }, { rfd, POLLIN, 0 } };
	pthread_t t;
	long waits = fake_inbox_waits;
	struct timespec a;
	clock_gettime(CLOCK_MONOTONIC, &a);
	pthread_create(&t, 0, write_later, 0);
	long r = sk(SYS_poll, (long)p, 2, 3000, 0, 0, 0);
	long ms = ms_since(&a);
	pthread_join(t, 0);
	CHECK(r == 1 && p[1].revents == POLLIN, "round %d: poll returned %ld (%x, %x)", round, r,
	      p[0].revents, p[1].revents);
	CHECK(ms < 1000, "round %d: poll woke %ld ms after a pipe write made 100 ms in", round, ms);
	if (round == 2)
		CHECK(fake_inbox_waits - waits <= 3, "round 2: %ld sleeps in a 100 ms wait, after the wake was "
		      "seen to work: it still looked again on a slice", fake_inbox_waits - waits);
	char c;
	fs(SYS_read, rfd, (long)&c, 1, 0);
	return 0;
}

/* A poll asleep in its inbox on a socket and a pipe wakes as soon as the
 * pipe is written: the change is sent to its inbox. Where the kernel
 * refuses that send (a capsule held to a peer list), the wait looks again
 * on a slice and still ends in time (round 0); once a send has been seen to
 * work, it sleeps without looking again (round 2). A send is made only to a
 * poll asleep in its inbox when the change comes, so round 1 is waited
 * again until one was: a write that lands between two looks on a slice is
 * seen by the next look, and sends nothing. */
static int poll_doorbell_local(void)
{
	fake_watch = 1;
	long s = stream_connected();
	int pf[2];
	CHECK(s >= 0 && fs(SYS_pipe2, (long)pf, 0, 0, 0) == 0, "socket and pipe");
	wake_fd = pf[1];
	fake_wake_refused = 1;
	if (local_round(0, s, pf[0])) return 1;
	fake_wake_refused = 0;
	long sent = fake_wakes_sent;
	for (int tries = 0; fake_wakes_sent == sent; tries++) {
		CHECK(tries < 20, "round 1: no change was sent to the inbox of a poll asleep in it, in 20 waits");
		if (local_round(1, s, pf[0])) return 1;
	}
	return local_round(2, s, pf[0]);
}

struct poll_one { long fd, r, ms; short revents; };

static void *poll_one(void *arg)
{
	struct poll_one *o = arg;
	struct pollfd p = { o->fd, POLLIN, 0 };
	struct timespec a;
	clock_gettime(CLOCK_MONOTONIC, &a);
	o->r = sk(SYS_poll, (long)&p, 1, 3000, 0, 0, 0);
	o->ms = ms_since(&a);
	o->revents = p.revents;
	return 0;
}

/* The service rings one thread per socket. Two threads polling one socket
 * at once both wake when it becomes readable: the second does not take the
 * the watch of first away. */
static int poll_doorbell_shared(void)
{
	fake_watch = 1;
	long s = stream_connected();
	CHECK(s >= 0, "socket");
	struct poll_one one = { s, 0, 0, 0 }, two = { s, 0, 0, 0 };
	pthread_t a, b;
	pthread_create(&a, 0, poll_one, &one);
	struct timespec gap = { 0, 50 * 1000000L };
	nanosleep(&gap, 0);
	pthread_create(&b, 0, poll_one, &two);
	nanosleep(&gap, 0);
	fake_sock_level(1, 1);
	pthread_join(a, 0);
	pthread_join(b, 0);
	CHECK(one.r == 1 && one.revents == POLLIN && one.ms < 1500, "first poller: %ld, %x after %ld ms", one.r, one.revents, one.ms);
	CHECK(two.r == 1 && two.revents == POLLIN && two.ms < 1500, "second poller: %ld, %x after %ld ms", two.r, two.revents, two.ms);
	return 0;
}

/* A service with no WATCH (551bbd3470) answers it as an op it lacks: the
 * library asks once, and waits as before. */
static int poll_watch_absent(void)
{
	long s = stream_connected();
	CHECK(s >= 0, "socket");
	struct pollfd p = { s, POLLIN, 0 };
	for (int i = 0; i < 3; i++) {
		long r = sk(SYS_poll, (long)&p, 1, 20, 0, 0, 0);
		CHECK(r == 0 && !p.revents, "poll %d on a socket with nothing returned %ld, %x", i, r, p.revents);
	}
	CHECK(fake_watch_calls == 1, "a service with no WATCH was asked %ld times", fake_watch_calls);
	return 0;
}

/* Options net.sockets has no counterpart for are kept and given back,
 * checked as Linux checks them; an option nobody keeps is ENOPROTOOPT. */
static int sockopt_recorded(void)
{
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket");
	int one = 1, v = -1, zero = 0;
	socklen_t len = sizeof v;
	CHECK(sk(SYS_getsockopt, s, IPPROTO_TCP, TCP_NODELAY, (long)&v, (long)&len, 0) == 0 && v == 0, "TCP_NODELAY unset is %d", v);
	CHECK(sk(SYS_setsockopt, s, IPPROTO_TCP, TCP_NODELAY, (long)&one, sizeof one, 0) == 0, "set TCP_NODELAY");
	len = sizeof v;
	CHECK(sk(SYS_getsockopt, s, IPPROTO_TCP, TCP_NODELAY, (long)&v, (long)&len, 0) == 0 && v == 1, "TCP_NODELAY read back %d", v);
	len = sizeof v;
	CHECK(sk(SYS_getsockopt, s, SOL_SOCKET, SO_RCVBUF, (long)&v, (long)&len, 0) == 0 && v == 32768, "SO_RCVBUF unset is %d", v);
	CHECK(sk(SYS_setsockopt, s, IPPROTO_IP, IP_TTL, (long)&zero, sizeof zero, 0) == -EINVAL, "IP_TTL 0 was not EINVAL");
	CHECK(sk(SYS_setsockopt, s, SOL_SOCKET, SO_PRIORITY, (long)&one, sizeof one, 0) == -ENOPROTOOPT, "an unkept option was not ENOPROTOOPT");
	return 0;
}

/* The four signed files of a program in the store, for a spawn to read. */
static int store_program(const char *base)
{
	static const char *const ext[4] = { ".elf", ".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin" };
	for (int i = 0; i < 4; i++) {
		char p[128];
		snprintf(p, sizeof p, "%s%s", base, ext[i]);
		long fd = fs(SYS_openat, AT_FDCWD, (long)p, O_WRONLY | O_CREAT | O_TRUNC, 0644);
		if (fd < 0) return -1;
		char body[16];
		memset(body, 'a' + i, sizeof body);
		if (fs(SYS_write, fd, (long)body, 10 + i, 0) != 10 + i) return -1;
		fs(SYS_close, fd, 0, 0, 0);
	}
	return 0;
}

/* A child's stdin whose message the kernel heap cannot hold yet: the write
 * fails ENOMEM, not EPIPE, takes nothing, and once the heap has room the
 * same write goes in, so a caller that writes again loses nothing. */
static int spawn_stdin_nomem(void)
{
	int in[2];
	pid_t pid = 0;
	fake_spawn_cap = 1;
	CHECK(store_program("/capsules/prog") == 0, "storing the program");
	CHECK(fs(SYS_pipe2, (long)in, 0, 0, 0) == 0, "pipe");
	struct nonos_spawn_action acts[] = {
		{ NONOS_SPAWN_DUP2, 0, in[0], 0, 0, 0 },
		{ NONOS_SPAWN_CLOSE, in[0], 0, 0, 0, 0 },
		{ NONOS_SPAWN_CHDIR, 0, 0, 0, 0, "/" },
	};
	char *argv[] = { "prog", 0 }, *envp[] = { 0 };
	CHECK(__nonos_spawn(&pid, "/capsules/prog.elf", 0, acts, 3, 0, argv, envp) == 0 && pid == 600, "spawn");
	CHECK(fs(SYS_close, in[0], 0, 0, 0) == 0, "close the child's end");
	fake_child.alive = 1;
	fake_child.stdin_nomem = 1;
	long r = fs(SYS_write, in[1], (long)"data", 4, 0);
	CHECK(r == -ENOMEM, "a write the kernel heap could not hold answered %ld", r);
	CHECK(fake_child.stdin_len == 0, "a refused write gave the child %zu bytes", fake_child.stdin_len);
	fake_child.stdin_nomem = 0;
	r = fs(SYS_write, in[1], (long)"data", 4, 0);
	CHECK(r == 4 && fake_child.stdin_len == 4 && !memcmp(fake_child.stdin_got, "data", 4),
	      "the write again answered %ld and gave %zu bytes", r, fake_child.stdin_len);
	CHECK(fs(SYS_close, in[1], 0, 0, 0) == 0 && fake_child.stdin_closed, "closing the pipe ended the stdin");
	return 0;
}

/* A child with pipes for stdin and stdout, as subprocess makes it: the four
 * files go to the kernel, the start blob carries cwd, environment and
 * arguments, what the parent writes reaches the child stdin and closing
 * it ends that input, and reading the other pipe reads what the child
 * wrote, then end of file once the child is gone. */
static int spawn_pipes(void)
{
	int in[2], out[2];
	pid_t pid = 0;
	char buf[32];
	fake_spawn_cap = 1;
	CHECK(store_program("/capsules/prog") == 0, "storing the program");
	CHECK(fs(SYS_pipe2, (long)in, 0, 0, 0) == 0 && fs(SYS_pipe2, (long)out, 0, 0, 0) == 0, "pipes");
	struct nonos_spawn_action acts[] = {
		{ NONOS_SPAWN_DUP2, 0, in[0], 0, 0, 0 },
		{ NONOS_SPAWN_DUP2, 1, out[1], 0, 0, 0 },
		{ NONOS_SPAWN_DUP2, 2, out[1], 0, 0, 0 },
		{ NONOS_SPAWN_CLOSE, in[0], 0, 0, 0, 0 },
		{ NONOS_SPAWN_CLOSE, out[1], 0, 0, 0, 0 },
		{ NONOS_SPAWN_CHDIR, 0, 0, 0, 0, "/" },
	};
	char *argv[] = { "prog", "-x", 0 }, *envp[] = { "A=1", 0 };
	int rc = __nonos_spawn(&pid, "/capsules/prog.elf", 0, acts, 6, 0, argv, envp);
	CHECK(rc == 0 && pid == 600, "spawn returned %d, pid %d", rc, (int)pid);
	CHECK(fake_child.lens[0] == 10 && fake_child.lens[1] == 11 && fake_child.lens[2] == 12 && fake_child.lens[3] == 13,
	      "the four files went to the kernel as %u %u %u %u bytes", fake_child.lens[0], fake_child.lens[1],
	      fake_child.lens[2], fake_child.lens[3]);
	static const char blob[] = "\001nonos-start/1\0cwd=/\0env=A=1\0\001\0prog\0-x";
	CHECK(fake_child.args_len == sizeof blob - 1 && !memcmp(fake_child.args, blob, sizeof blob - 1),
	      "the start blob is %zu bytes, not the %zu expected", fake_child.args_len, sizeof blob - 1);
	CHECK(fs(SYS_close, in[0], 0, 0, 0) == 0 && fs(SYS_close, out[1], 0, 0, 0) == 0, "close the child's ends");
	CHECK(fs(SYS_write, in[1], (long)"data", 4, 0) == 4, "write to the child's stdin");
	CHECK(fake_child.stdin_len == 4 && !memcmp(fake_child.stdin_got, "data", 4), "the child's stdin got %zu bytes", fake_child.stdin_len);
	CHECK(fs(SYS_close, in[1], 0, 0, 0) == 0 && fake_child.stdin_closed, "closing the pipe did not end the child's stdin");
	fake_child.output = "hello\0world";
	fake_child.out_len = 11;
	fake_child.alive = 1;
	long r = fs(SYS_read, out[0], (long)buf, sizeof buf, 0);
	CHECK(r == 5 && !memcmp(buf, "hello", 5), "the first read of the child's output got %ld bytes", r);
	r = fs(SYS_read, out[0], (long)buf, sizeof buf, 0);
	CHECK(r == 5 && !memcmp(buf, "world", 5), "the second read got %ld bytes", r);
	fake_child.alive = 0;
	r = fs(SYS_read, out[0], (long)buf, sizeof buf, 0);
	CHECK(r == 0, "the child is gone, yet a read returned %ld, not end of file", r);
	return 0;
}

/* What spawn refuses: without ProcessSpawn it fails EPERM and never makes
 * the call; a file as the stream of a child, a process group, a missing
 * program. A bare name with search is looked up under /capsules. */
static int spawn_refused(void)
{
	pid_t pid;
	char *argv[] = { "prog", 0 }, *envp[] = { 0 };
	CHECK(store_program("/capsules/prog") == 0, "storing the program");
	int rc = __nonos_spawn(&pid, "/capsules/prog", 0, 0, 0, 0, argv, envp);
	CHECK(rc == EPERM && !fake_child.called_without_cap, "without ProcessSpawn: %d, called %d", rc, fake_child.called_without_cap);
	fake_spawn_cap = 1;
	struct nonos_spawn_action file_in[] = { { NONOS_SPAWN_OPEN, 0, 0, O_RDONLY, 0, "/capsules/prog.elf" } };
	rc = __nonos_spawn(&pid, "/capsules/prog", 0, file_in, 1, 0, argv, envp);
	CHECK(rc == ENOTSUP && !fake_child.spawned, "a file as stdin: %d", rc);
	rc = __nonos_spawn(&pid, "/capsules/prog", 0, 0, 0, POSIX_SPAWN_SETPGROUP, argv, envp);
	CHECK(rc == ENOTSUP, "a process group: %d", rc);
	rc = __nonos_spawn(&pid, "/capsules/none", 0, 0, 0, 0, argv, envp);
	CHECK(rc == ENOENT, "a missing program: %d", rc);
	rc = __nonos_spawn(&pid, "prog", 1, 0, 0, 0, argv, envp);
	CHECK(rc == 0 && fake_child.spawned, "a bare name searched under /capsules: %d", rc);
	return 0;
}

/* On a kernel without the stdio routes (the spawn is refused with them and
 * made again without): a child that inherits the stdout of this process has its
 * output copied there while the parent waits, and one that inherits stdin
 * reads end of input at once, since the stdin of only the parent is fed. */
static int spawn_inherit(void)
{
	pid_t pid;
	char *argv[] = { "prog", 0 }, *envp[] = { 0 };
	fake_console(7, "", 0);
	fake_spawn_cap = 1;
	CHECK(store_program("/capsules/prog") == 0, "storing the program");
	int rc = __nonos_spawn(&pid, "/capsules/prog", 0, 0, 0, 0, argv, envp);
	CHECK(rc == 0, "spawn: %d", rc);
	CHECK(fake_child.stdin_closed, "an inherited stdin was not ended for the child");
	fake_child.output = "out";
	fake_child.out_len = 3;
	__nonos_spawn_reaped(pid);
	CHECK(fake_stdout_len == 3 && !memcmp(fake_stdout, "out", 3), "the child's output was not copied to stdout (%zu bytes)", fake_stdout_len);
	return 0;
}

/* With the stdio routes of the kernel: a child that inherits this process
 * streams shares them (route Parent both ways), so nothing ends its input
 * and nothing here copies its output; a pipe for stdout is route Pipe;
 * /dev/null as stdin is ended at once, and a closed stdout goes nowhere. */
static int spawn_routes(void)
{
	pid_t pid;
	int out[2];
	char *argv[] = { "prog", 0 }, *envp[] = { 0 };
	fake_console(7, "", 0);
	fake_spawn_cap = 1;
	fake_spawn_routes = 1;
	CHECK(store_program("/capsules/prog") == 0, "storing the program");
	int rc = __nonos_spawn(&pid, "/capsules/prog", 0, 0, 0, 0, argv, envp);
	CHECK(rc == 0 && fake_child.routes == 0x12, "inherited streams: %d, routes %#x", rc, fake_child.routes);
	CHECK(!fake_child.stdin_closed, "the stdin the child shares was ended");
	fake_child.output = "out";
	fake_child.out_len = 3;
	__nonos_spawn_reaped(pid);
	CHECK(fake_stdout_len == 0, "output the kernel routes was copied too (%zu bytes)", fake_stdout_len);
	long nul = fs(SYS_openat, AT_FDCWD, (long)"/dev/null", O_RDWR, 0);
	CHECK(nul >= 0 && fs(SYS_pipe2, (long)out, 0, 0, 0) == 0, "/dev/null and a pipe");
	struct nonos_spawn_action piped[] = {
		{ NONOS_SPAWN_DUP2, 0, (int)nul, 0, 0, 0 },
		{ NONOS_SPAWN_DUP2, 1, out[1], 0, 0, 0 },
		{ NONOS_SPAWN_DUP2, 2, out[1], 0, 0, 0 },
	};
	memset(&fake_child, 0, sizeof fake_child);
	rc = __nonos_spawn(&pid, "/capsules/prog", 0, piped, 3, 0, argv, envp);
	CHECK(rc == 0 && fake_child.routes == 0x01, "a pipe for stdout: %d, routes %#x", rc, fake_child.routes);
	CHECK(fake_child.stdin_closed, "/dev/null as stdin was not ended");
	struct nonos_spawn_action closed[] = {
		{ NONOS_SPAWN_CLOSE, 1, 0, 0, 0, 0 },
		{ NONOS_SPAWN_CLOSE, 2, 0, 0, 0, 0 },
	};
	memset(&fake_child, 0, sizeof fake_child);
	rc = __nonos_spawn(&pid, "/capsules/prog", 0, closed, 2, 0, argv, envp);
	CHECK(rc == 0 && fake_child.routes == 0x13, "a closed stdout: %d, routes %#x", rc, fake_child.routes);
	return 0;
}

/* sendfile and copy_file_range copy between descriptors: with no offset
 * the advances of the source; with one, *offset does and the stays of the source;
 * a file to a file at both offsets; a source that is not a file is EINVAL. */
static int sendfile_copy(void)
{
	char buf[16];
	long f = fs(SYS_openat, AT_FDCWD, (long)"/src", O_RDWR | O_CREAT | O_TRUNC, 0644);
	CHECK(f >= 0 && fs(SYS_write, f, (long)"0123456789", 10, 0) == 10, "write the source");
	CHECK(fs(SYS_lseek, f, 0, SEEK_SET, 0) == 0, "rewind");
	int p[2];
	CHECK(fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "pipe");
	long r = fs(SYS_sendfile, p[1], f, 0, 4);
	CHECK(r == 4, "sendfile with no offset returned %ld", r);
	CHECK(fs(SYS_read, p[0], (long)buf, sizeof buf, 0) == 4 && !memcmp(buf, "0123", 4), "the pipe got the first four");
	CHECK(fs(SYS_lseek, f, 0, SEEK_CUR, 0) == 4, "the source's offset did not advance to 4");
	long off = 6;
	r = fs(SYS_sendfile, p[1], f, (long)&off, 10);
	CHECK(r == 4 && off == 10, "sendfile at 6 returned %ld, offset %ld", r, off);
	CHECK(fs(SYS_read, p[0], (long)buf, sizeof buf, 0) == 4 && !memcmp(buf, "6789", 4), "the pipe got 6789");
	CHECK(fs(SYS_lseek, f, 0, SEEK_CUR, 0) == 4, "an offset sendfile moved the source's own offset");
	long g = fs(SYS_openat, AT_FDCWD, (long)"/dst", O_RDWR | O_CREAT | O_TRUNC, 0644);
	long in = 2, out = 0;
	r = __nonos_file_syscall(SYS_copy_file_range, f, (long)&in, g, (long)&out, 3, 0, &(int){0});
	CHECK(r == 3 && in == 5 && out == 3, "copy_file_range returned %ld, offsets %ld %ld", r, in, out);
	CHECK(fs(SYS_pread64, g, (long)buf, 3, 0) == 3 && !memcmp(buf, "234", 3), "the copy is not 234");
	CHECK(fs(SYS_sendfile, f, p[0], 0, 1) == -EINVAL, "a pipe as sendfile's source was not EINVAL");
	return 0;
}

/* A directory whose listing passes what one LIST carries: 400 packages of
 * eight files each, then a late one, about 86 KiB of names. The store
 * leaves out what does not fit; readdir still sees every child, once. */
static int big_listing(void)
{
	static char store[3300][48];
	static const char *names[3300];
	size_t n = 0;
	for (int p = 0; p < 400; p++)
		for (int f = 0; f < 8; f++) {
			snprintf(store[n], sizeof store[n], "/big/pkg_%04d/module_%02d.py", p, f);
			names[n] = store[n]; n++;
		}
	snprintf(store[n], sizeof store[n], "/big/zzz_late/__init__.py");
	names[n] = store[n]; n++;
	snprintf(store[n], sizeof store[n], "/big/top.py");
	names[n] = store[n]; n++;
	fake_names = names;
	fake_nnames = n;
	fake_dir("/big");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/big", O_RDONLY | O_DIRECTORY, 0);
	CHECK(fd >= 0, "opendir: %ld", fd);
	static char out[65536];
	int kids = 0, late = 0, top = 0, dirs = 0;
	long r;
	while ((r = fs(SYS_getdents64, fd, (long)out, sizeof out, 0)) > 0)
		for (long p = 0; p < r;) {
			struct dirent *d = (void *)(out + p);
			if (strcmp(d->d_name, ".") && strcmp(d->d_name, "..")) {
				kids++;
				if (!strcmp(d->d_name, "zzz_late")) late = 1;
				if (!strcmp(d->d_name, "top.py")) top = 1;
				if (d->d_type == DT_DIR) dirs++;
			}
			p += d->d_reclen;
		}
	CHECK(r == 0, "getdents ended with %ld", r);
	CHECK(kids == 402 && late && top && dirs == 401,
	      "readdir saw %d children (%d directories, late %d, top %d), not 402", kids, dirs, late, top);
	CHECK(fake_list_calls < 1000, "listing took %ld LIST calls", fake_list_calls);
	return 0;
}

static long put_file(const char *path, const char *text)
{
	long fd = fs(SYS_openat, AT_FDCWD, (long)path, O_RDWR | O_CREAT | O_TRUNC, 0644);
	if (fd < 0) return fd;
	if (fs(SYS_write, fd, (long)text, strlen(text), 0) != (long)strlen(text)) return -EIO;
	return fd;
}

static int has_child(const char *dir, const char *want)
{
	static char out[8192];
	long fd = fs(SYS_openat, AT_FDCWD, (long)dir, O_RDONLY | O_DIRECTORY, 0);
	int seen = 0;
	long r;
	if (fd < 0) return -1;
	while ((r = fs(SYS_getdents64, fd, (long)out, sizeof out, 0)) > 0)
		for (long p = 0; p < r;) {
			struct dirent *d = (void *)(out + p);
			if (want ? !strcmp(d->d_name, want) : d->d_name[0] == '.' && d->d_name[1] && d->d_name[1] != '.') seen = 1;
			p += d->d_reclen;
		}
	fs(SYS_close, fd, 0, 0, 0);
	return seen;
}

/* A file unlinked while open stays readable, writable and fstat-able
 * through what has it open, as POSIX keeps it, though the store forgets a
 * file the moment its name goes (Python tempfile.TemporaryFile unlinks
 * its file at once). Its name is gone from the directory at once, a new
 * file can take it, and the last close removes what was kept. */
/* A path through a file or a device is ENOTDIR, as Linux stops at the first
 * part that is not a directory; through nothing, ENOENT. Nothing is made
 * under a file, which the store, keeping paths whole, would do. */
static int enotdir_prefix(void)
{
	struct stat st;
	const struct timespec omit[2] = { { 0, UTIME_OMIT }, { 0, UTIME_OMIT } };
	fake_dir("/tmp");
	long fd = put_file("/tmp/f", "x");
	CHECK(fd >= 0, "create /tmp/f: %ld", fd);
	long r = fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/f/x", (long)&st, 0);
	CHECK(r == -ENOTDIR, "stat /tmp/f/x returned %ld", r);
	r = open_file("/tmp/f/x", O_RDONLY);
	CHECK(r == -ENOTDIR, "open /tmp/f/x returned %ld", r);
	r = open_file("/tmp/f/x", O_WRONLY | O_CREAT);
	CHECK(r == -ENOTDIR, "creating /tmp/f/x returned %ld", r);
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/f", (long)&st, 0) == 0 && S_ISREG(st.st_mode),
	      "/tmp/f is no longer the file");
	r = fs(SYS_utimensat, AT_FDCWD, (long)"/dev/null/invalid", (long)omit, 0);
	CHECK(r == -ENOTDIR, "utimensat /dev/null/invalid returned %ld", r);
	r = fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/none/x", (long)&st, 0);
	CHECK(r == -ENOENT, "stat /tmp/none/x returned %ld", r);
	return 0;
}

static int unlink_open(void)
{
	struct stat st;
	char buf[16];
	fake_dir("/tmp");
	long fd = put_file("/tmp/t", "kept");
	CHECK(fd >= 0, "create /tmp/t: %ld", fd);
	long dup = fs(SYS_dup, fd, 0, 0, 0);
	CHECK(fs(SYS_unlinkat, AT_FDCWD, (long)"/tmp/t", 0, 0) == 0, "unlink an open file");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/t", (long)&st, 0) == -ENOENT, "its name is still there");
	CHECK(has_child("/tmp", 0) == 0, "the listing shows a name the unlink took away");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0 && st.st_size == 4, "fstat of the unlinked file failed");
	CHECK(fs(SYS_lseek, fd, 0, SEEK_SET, 0) == 0, "seek in the unlinked file failed");
	long r = fs(SYS_read, fd, (long)buf, sizeof buf, 0);
	CHECK(r == 4 && !memcmp(buf, "kept", 4), "reading the unlinked file returned %ld", r);
	long other = put_file("/tmp/t", "new");
	CHECK(other >= 0, "a new file could not take the name: %ld", other);
	fs(SYS_close, fd, 0, 0, 0);
	CHECK(fs(SYS_pwrite64, dup, (long)"!", 1, 4) == 1, "the file went at the first of two closes");
	fs(SYS_close, dup, 0, 0, 0);
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/tmp/" ".nonos-unlinked.100.1", (long)&st, 0) == -ENOENT,
	      "the last close left the unlinked file in the store");
	CHECK(fs(SYS_pread64, other, (long)buf, sizeof buf, 0) == 3, "the new file under the name was touched");
	return 0;
}

/* rename replaces what the new name held, as POSIX says (the store itself
 * refuses: EEXIST); what is open under the old name follows it, and what
 * had the replaced file open keeps it. */
static int rename_replace(void)
{
	char buf[16];
	struct stat st;
	fake_dir("/w");
	long old = put_file("/w/target", "old");
	CHECK(old >= 0 && put_file("/w/tmp", "fresh") >= 0, "create");
	long tmp = fs(SYS_openat, AT_FDCWD, (long)"/w/tmp", O_RDWR, 0);
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/w/tmp", AT_FDCWD, (long)"/w/target") == 0,
	      "rename onto an existing file failed");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/w/target", O_RDONLY, 0);
	long r = fs(SYS_read, fd, (long)buf, sizeof buf, 0);
	CHECK(r == 5 && !memcmp(buf, "fresh", 5), "the new name reads %ld bytes", r);
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/w/tmp", (long)&st, 0) == -ENOENT, "the old name is still there");
	r = fs(SYS_pread64, old, (long)buf, sizeof buf, 0);
	CHECK(r == 3 && !memcmp(buf, "old", 3), "the replaced file, still open, reads %ld", r);
	CHECK(fs(SYS_fstat, tmp, (long)&st, 0, 0) == 0 && st.st_size == 5, "fstat after its rename failed");
	CHECK(fs(SYS_ftruncate, tmp, 2, 0, 0) == 0, "ftruncate after its rename failed");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0 && st.st_size == 2, "the truncate did not reach the file");
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/w/target", AT_FDCWD, (long)"/w/target") == 0,
	      "renaming a file to its own name failed");
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/w/none", AT_FDCWD, (long)"/w/target") == -ENOENT,
	      "renaming what is not there did not fail ENOENT");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/w/target", (long)&st, 0) == 0,
	      "a failed rename took the target away");
	/* Onto a file nothing has open, on a store that refuses a taken name. */
	long n1 = put_file("/w/next", "next"), n2 = put_file("/w/t2", "t2");
	CHECK(n1 >= 0 && n2 >= 0, "create");
	fs(SYS_close, n1, 0, 0, 0);
	fs(SYS_close, n2, 0, 0, 0);
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/w/next", AT_FDCWD, (long)"/w/t2") == 0,
	      "rename over a closed file on a store that refuses a taken name");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/w/t2", (long)&st, 0) == 0 && st.st_size == 4,
	      "the target is not the renamed file");
	return 0;
}

/* A file left by a process that ended with it unlinked and open is out of
 * the listing and removed when a listing finds it; one of a process still
 * running is left alone. */
static int unlinked_swept(void)
{
	struct stat st;
	fake_dir("/s");
	CHECK(put_file("/s/.nonos-unlinked.555.1", "x") >= 0, "create a dead process's file");
	CHECK(put_file("/s/.nonos-unlinked.100.9", "x") >= 0, "create this process's own");
	CHECK(put_file("/s/.hidden", "x") >= 0, "create a dot-file");
	CHECK(has_child("/s", ".nonos-unlinked.555.1") == 0 && has_child("/s", ".hidden") == 1,
	      "the listing is wrong about hidden files");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/s/.nonos-unlinked.555.1", (long)&st, 0) == -ENOENT,
	      "a dead process's unlinked file was not removed");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/s/.nonos-unlinked.100.9", (long)&st, 0) == 0,
	      "a running process's unlinked file was removed");
	return 0;
}

/* rmdir of a directory whose files were all unlinked, one of them still
 * open: Linux removes it, and the open file lives on until its last close.
 * A directory with a file in it is not empty; a dead process leftover
 * does not keep one. */
static int rmdir_unlinked_open(void)
{
	char buf[8];
	struct stat st;
	fake_dir("/rm");
	fake_dir("/rm/sub");
	fake_dir("/rm/old");
	long fd = put_file("/rm/sub/db", "data");
	long keep = put_file("/rm/sub/keep", "x");
	CHECK(fd >= 0 && keep >= 0, "create");
	fs(SYS_close, keep, 0, 0, 0);
	CHECK(fs(SYS_unlinkat, AT_FDCWD, (long)"/rm/sub/db", 0, 0) == 0, "unlink an open file");
	CHECK(fs(SYS_unlinkat, AT_FDCWD, (long)"/rm/sub", AT_REMOVEDIR, 0) == -ENOTEMPTY,
	      "a directory with a file in it was removed");
	CHECK(fs(SYS_unlinkat, AT_FDCWD, (long)"/rm/sub/keep", 0, 0) == 0, "unlink");
	long r = fs(SYS_rmdir, (long)"/rm/sub", 0, 0, 0);
	CHECK(r == 0, "rmdir of a directory holding only an unlinked open file: %ld", r);
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/rm/sub", (long)&st, 0) == -ENOENT, "the directory is still there");
	CHECK(has_child("/rm", 0) == 0, "the listing shows the unlinked file");
	CHECK(fs(SYS_unlinkat, AT_FDCWD, (long)"/rm", AT_REMOVEDIR, 0) == -ENOTEMPTY, "/rm/old was not counted");
	CHECK(fs(SYS_rmdir, (long)"/rm/old", 0, 0, 0) == 0, "rmdir an empty directory");
	CHECK(fs(SYS_rmdir, (long)"/rm", 0, 0, 0) == 0, "rmdir of the parent the file moved to");
	r = fs(SYS_pread64, fd, (long)buf, sizeof buf, 0);
	CHECK(r == 4 && !memcmp(buf, "data", 4), "the open file read back %ld", r);
	CHECK(fake_count(".nonos-unlinked.") == 1, "the unlinked file went before its last close");
	fs(SYS_close, fd, 0, 0, 0);
	CHECK(fake_count(".nonos-unlinked.") == 0, "the last close left the file in the store");
	fake_dir("/gone");
	CHECK(put_file("/gone/.nonos-unlinked.555.1", "x") >= 0, "create a dead process's file");
	CHECK(fs(SYS_rmdir, (long)"/gone", 0, 0, 0) == 0, "a dead process's leftover kept a directory");
	return 0;
}

/* Names a directory descriptor reads from where it is to the end; with
 * `first_off`, the d_off after the first name that is not "." or "..". */
static int dir_names(long fd, long *first_off)
{
	static char out[8192];
	int n = 0;
	long r;
	while ((r = fs(SYS_getdents64, fd, (long)out, sizeof out, 0)) > 0)
		for (long p = 0; p < r;) {
			struct dirent *d = (void *)(out + p);
			if (strcmp(d->d_name, ".") && strcmp(d->d_name, "..")) {
				if (!n && first_off) *first_off = d->d_off;
				n++;
			}
			p += d->d_reclen;
		}
	return r < 0 ? (int)r : n;
}

/* rewinddir and seekdir: lseek on a directory goes back to the start,
 * reading the directory afresh as Linux does, or to a position getdents
 * gave; any other position is EINVAL. Python scandir(fd) rewinds the
 * descriptor when it is done, for the next scan. */
static int dir_rewind(void)
{
	long off = -1;
	fake_dir("/dr");
	CHECK(put_file("/dr/a", "1") >= 0 && put_file("/dr/b", "2") >= 0, "create");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/dr", O_RDONLY | O_DIRECTORY, 0);
	CHECK(fd >= 0, "open the directory");
	CHECK(dir_names(fd, &off) == 2 && off > 2, "first read: off %ld", off);
	CHECK(dir_names(fd, 0) == 0, "a second read at the end found names");
	CHECK(put_file("/dr/c", "3") >= 0, "create c");
	long r = fs(SYS_lseek, fd, 0, SEEK_SET, 0);
	CHECK(r == 0, "rewind a directory: %ld", r);
	r = dir_names(fd, 0);
	CHECK(r == 3, "after the rewind %ld names, not the 3 there now", r);
	CHECK(fs(SYS_lseek, fd, 0, SEEK_CUR, 0) > 2, "telling the position");
	CHECK(fs(SYS_lseek, fd, off, SEEK_SET, 0) == off, "seek to a position getdents gave");
	CHECK(dir_names(fd, 0) == 2, "the names after the first");
	CHECK(fs(SYS_lseek, fd, off + 1, SEEK_SET, 0) == -EINVAL, "a position inside a name was taken");
	CHECK(fs(SYS_lseek, fd, 0, SEEK_END, 0) == -EINVAL, "SEEK_END on a directory");
	return 0;
}

/* F_GETPIPE_SZ and F_SETPIPE_SZ, as Linux has them: 64 KiB to start and at
 * most, a size rounded up to a power of two pages, never below what the
 * pipe holds; a write fills the pipe only to its size. Not on a file. */
static int pipe_size(void)
{
	int p[2];
	static char big[65536];
	CHECK(fs(SYS_pipe2, (long)p, 0, 0, 0) == 0, "pipe");
	CHECK(fs(SYS_fcntl, p[1], F_GETPIPE_SZ, 0, 0) == 65536, "the size to start");
	CHECK(fs(SYS_fcntl, p[0], F_SETPIPE_SZ, 5000, 0) == 8192, "5000 was not rounded to 8192");
	CHECK(fs(SYS_fcntl, p[1], F_GETPIPE_SZ, 0, 0) == 8192, "the write end sees another size");
	fs(SYS_fcntl, p[1], F_SETFL, O_NONBLOCK, 0);
	long r = fs(SYS_write, p[1], (long)big, sizeof big, 0);
	CHECK(r == 8192, "a write to an 8 KiB pipe took %ld", r);
	CHECK(fs(SYS_fcntl, p[1], F_SETPIPE_SZ, 4096, 0) == -EBUSY, "shrunk below what it holds");
	CHECK(fs(SYS_fcntl, p[1], F_SETPIPE_SZ, 65537, 0) == -EPERM, "grown past the most");
	CHECK(fs(SYS_fcntl, p[1], F_SETPIPE_SZ, 65536, 0) == 65536, "grow back");
	r = fs(SYS_write, p[1], (long)big, sizeof big, 0);
	CHECK(r == 65536 - 8192, "after growing the write took %ld", r);
	fake_dir("/ps");
	long f = put_file("/ps/f", "x");
	CHECK(fs(SYS_fcntl, f, F_GETPIPE_SZ, 0, 0) == -EBADF, "a file has a pipe size");
	return 0;
}

/* timerfd: a read waits for the first expiry and gives the count since the
 * last; poll sees a timer readable once it has expired and sleeps no later
 * than that; an interval counts every period missed; gettime gives the time
 * left and the interval; an absolute time already past is due at once. */
long __nonos_now_mono_ms(void);

static long tm(long n, long a, long b, long c, long d)
{
	return sk(n, a, b, c, d, 0, 0);
}

static int timer_fd(void)
{
	struct itimerspec its = { { 0, 0 }, { 0, 50 * 1000000 } }, cur;
	uint64_t ticks = 0;
	long t = tm(SYS_timerfd_create, CLOCK_MONOTONIC, TFD_NONBLOCK, 0, 0);
	CHECK(t >= 0, "timerfd_create: %ld", t);
	CHECK(tm(SYS_timerfd_create, CLOCK_BOOTTIME_ALARM, 0, 0, 0) == -EPERM, "an alarm clock without the right");
	CHECK(tm(SYS_timerfd_create, 99, 0, 0, 0) == -EINVAL, "an unknown clock");
	CHECK(fs(SYS_read, t, (long)&ticks, 8, 0) == -EAGAIN, "a timer not armed read");
	CHECK(tm(SYS_timerfd_settime, t, 0, (long)&its, 0) == 0, "settime 50 ms");
	CHECK(tm(SYS_timerfd_gettime, t, (long)&cur, 0, 0) == 0 && cur.it_value.tv_sec == 0
	      && cur.it_value.tv_nsec > 0 && cur.it_value.tv_nsec <= 50 * 1000000, "gettime left %ld ns",
	      (long)cur.it_value.tv_nsec);
	struct pollfd p = { (int)t, POLLIN, 0 };
	long t0 = __nonos_now_mono_ms();
	long r = tm(SYS_poll, (long)&p, 1, 5000, 0);
	long took = __nonos_now_mono_ms() - t0;
	CHECK(r == 1 && (p.revents & POLLIN), "poll on the timer returned %ld", r);
	CHECK(took >= 40 && took < 1000, "poll on a 50 ms timer took %ld ms", took);
	CHECK(fs(SYS_read, t, (long)&ticks, 4, 0) == -EINVAL, "a read shorter than 8 bytes");
	CHECK(fs(SYS_read, t, (long)&ticks, 8, 0) == 8 && ticks == 1, "read %lu expirations", (unsigned long)ticks);
	CHECK(fs(SYS_read, t, (long)&ticks, 8, 0) == -EAGAIN, "a one-shot timer expired twice");
	/* Every 20 ms from 20 ms on: 100 ms later, about five. */
	its.it_value.tv_nsec = its.it_interval.tv_nsec = 20 * 1000000;
	CHECK(tm(SYS_timerfd_settime, t, 0, (long)&its, (long)&cur) == 0 && cur.it_value.tv_nsec == 0,
	      "the old setting of an expired one-shot timer");
	struct timespec gap = { 0, 105 * 1000000 };
	nanosleep(&gap, 0);
	CHECK(fs(SYS_read, t, (long)&ticks, 8, 0) == 8 && ticks >= 4 && ticks <= 6, "%lu periods in 105 ms",
	      (unsigned long)ticks);
	CHECK(tm(SYS_timerfd_gettime, t, (long)&cur, 0, 0) == 0 && cur.it_interval.tv_nsec == 20 * 1000000,
	      "gettime lost the interval");
	/* A blocking read waits for the expiry. */
	fs(SYS_fcntl, t, F_SETFL, 0, 0);
	its.it_interval.tv_nsec = 0;
	its.it_value.tv_nsec = 30 * 1000000;
	tm(SYS_timerfd_settime, t, 0, (long)&its, 0);
	t0 = __nonos_now_mono_ms();
	CHECK(fs(SYS_read, t, (long)&ticks, 8, 0) == 8 && ticks == 1, "blocking read");
	took = __nonos_now_mono_ms() - t0;
	CHECK(took >= 25 && took < 1000, "a blocking read of a 30 ms timer took %ld ms", took);
	/* Absolute, already past: due at once. */
	struct timespec now;
	clock_gettime(CLOCK_MONOTONIC, &now);
	its.it_value = now;
	CHECK(tm(SYS_timerfd_settime, t, TFD_TIMER_ABSTIME, (long)&its, 0) == 0, "absolute settime");
	CHECK(fs(SYS_read, t, (long)&ticks, 8, 0) == 8 && ticks == 1, "a past absolute time did not expire");
	/* Disarmed: nothing, and gettime says so. */
	memset(&its, 0, sizeof its);
	tm(SYS_timerfd_settime, t, 0, (long)&its, 0);
	CHECK(tm(SYS_timerfd_gettime, t, (long)&cur, 0, 0) == 0 && !cur.it_value.tv_sec && !cur.it_value.tv_nsec,
	      "a disarmed timer has time left");
	CHECK(tm(SYS_timerfd_settime, t, TFD_TIMER_CANCEL_ON_SET | TFD_TIMER_ABSTIME, (long)&its, 0) == -EOPNOTSUPP,
	      "cancel-on-set was taken");
	CHECK(fs(SYS_write, t, (long)&ticks, 8, 0) == -EINVAL, "a write to a timer");
	CHECK(tm(SYS_timerfd_gettime, 1, (long)&cur, 0, 0) == -EINVAL, "gettime on stdout");
	return 0;
}

/* On a store that replaces in one step: a rename onto a file nothing here
 * has open is one RENAME, so the name is never missing; onto a file this
 * process has open, that file is hidden first and stays readable; onto an
 * empty directory, one RENAME; onto a directory with entries, ENOTEMPTY. */
static int rename_one_step(void)
{
	char buf[8];
	struct stat st;
	fake_store_replaces = 1;
	fake_dir("/o");
	long a = put_file("/o/a", "new"), b = put_file("/o/b", "old");
	CHECK(a >= 0 && b >= 0, "create");
	fs(SYS_close, a, 0, 0, 0);
	fs(SYS_close, b, 0, 0, 0);
	long before = fake_renames;
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/o/a", AT_FDCWD, (long)"/o/b") == 0, "rename over a closed file");
	CHECK(fake_renames == before + 1 && fake_unlinks == 0 && fake_count(".nonos-unlinked.") == 0,
	      "the replace took %ld RENAMEs and %ld UNLINKs", fake_renames - before, fake_unlinks);
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/o/b", O_RDONLY, 0);
	CHECK(fs(SYS_read, fd, (long)buf, sizeof buf, 0) == 3 && !memcmp(buf, "new", 3), "/o/b is not the renamed file");
	CHECK(put_file("/o/c", "c") >= 0, "create c");
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/o/c", AT_FDCWD, (long)"/o/b") == 0, "rename over an open file");
	CHECK(fs(SYS_pread64, fd, (long)buf, sizeof buf, 0) == 3 && !memcmp(buf, "new", 3),
	      "the replaced file this process had open was lost");
	fake_dir("/o/d1");
	fake_dir("/o/d2");
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/o/d1", AT_FDCWD, (long)"/o/d2") == 0, "rename over an empty directory");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/o/d1", (long)&st, 0) == -ENOENT, "/o/d1 is still there");
	fake_dir("/o/d3");
	CHECK(put_file("/o/d2/x", "x") >= 0, "fill d2");
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/o/d3", AT_FDCWD, (long)"/o/d2") == -ENOTEMPTY,
	      "a directory with entries was replaced");
	return 0;
}

/* A write that would carry a file past the store largest writes what
 * fits, then EFBIG, as Linux does past the largest file of a filesystem; the
 * store refuses such a write whole, as if full (ENOSPC). */
static int write_past_largest(void)
{
	static char buf[300];
	fake_max_file = 1048576;
	fake_dir("/big2");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/big2/f", O_RDWR | O_CREAT, 0644);
	CHECK(fd >= 0, "create");
	CHECK(fs(SYS_lseek, fd, 1048576 - 100, SEEK_SET, 0) == 1048576 - 100, "seek near the end");
	long r = fs(SYS_write, fd, (long)buf, sizeof buf, 0);
	CHECK(r == 100, "a write across the largest file wrote %ld, not the 100 that fit", r);
	r = fs(SYS_write, fd, (long)buf, sizeof buf, 0);
	CHECK(r == -EFBIG, "a write at the largest file returned %ld, not EFBIG", r);
	return 0;
}

static long race_fd;
static int race_stop;

static void *rename_back_and_forth(void *arg)
{
	(void)arg;
	for (int i = 0; i < 400; i++) {
		fs(SYS_renameat, AT_FDCWD, (long)"/r/a", AT_FDCWD, (long)"/r/b");
		fs(SYS_renameat, AT_FDCWD, (long)"/r/b", AT_FDCWD, (long)"/r/a");
	}
	__atomic_store_n(&race_stop, 1, __ATOMIC_RELEASE);
	return 0;
}

/* fstat by one thread while another renames the file to and fro: the
 * name the description goes by changes under the first (for TSan). */
static int path_race(void)
{
	struct stat st;
	fake_dir("/r");
	race_fd = put_file("/r/a", "abc");
	CHECK(race_fd >= 0, "create");
	pthread_t t;
	pthread_create(&t, 0, rename_back_and_forth, 0);
	long bad = 0;
	while (!__atomic_load_n(&race_stop, __ATOMIC_ACQUIRE))
		if (fs(SYS_fstat, race_fd, (long)&st, 0, 0) == 0 && st.st_size != 3) bad++;
	pthread_join(t, 0);
	CHECK(!bad, "fstat saw another file's size %ld times", bad);
	return 0;
}

/* The store keeps a file owner-write bit and refuses to open it for
 * writing without it; stat, access and chmod agree with it: 0444 is a file
 * that cannot be written, 0664 one that can. A mode that claims what the
 * store does not keep, a file the owner cannot read, is refused. */
static int chmod_write_bit(void)
{
	struct stat st;
	fake_dir("/m");
	long fd = put_file("/m/f", "x");
	CHECK(fd >= 0, "create");
	fs(SYS_close, fd, 0, 0, 0);
	CHECK(fs(SYS_fchmodat, AT_FDCWD, (long)"/m/f", 0444, 0) == 0, "chmod 0444 failed");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/m/f", (long)&st, 0) == 0 && (st.st_mode & 0777) == 0444,
	      "a read-only file stats as %o", st.st_mode & 0777);
	CHECK(fs(SYS_faccessat, AT_FDCWD, (long)"/m/f", W_OK, 0) == -EACCES, "access(W_OK) on a read-only file");
	CHECK(fs(SYS_openat, AT_FDCWD, (long)"/m/f", O_WRONLY, 0) == -EACCES, "a read-only file opened for writing");
	CHECK(fs(SYS_faccessat, AT_FDCWD, (long)"/m/f", R_OK, 0) == 0, "access(R_OK) on a read-only file");
	CHECK(fs(SYS_fchmodat, AT_FDCWD, (long)"/m/f", 0244, 0) == -EPERM, "a mode without owner read was kept");
	CHECK(fs(SYS_fchmodat, AT_FDCWD, (long)"/m/f", 0664, 0) == 0, "chmod 0664 failed");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/m/f", (long)&st, 0) == 0 && (st.st_mode & 0777) == 0664,
	      "a writable file stats as %o", st.st_mode & 0777);
	fd = fs(SYS_openat, AT_FDCWD, (long)"/m/f", O_WRONLY, 0);
	CHECK(fd >= 0, "a writable file could not be opened for writing: %ld", fd);
	CHECK(fs(SYS_fchmod, fd, 0444, 0, 0) == 0, "fchmod 0444 failed");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0 && (st.st_mode & 0777) == 0444, "fstat after fchmod: %o",
	      st.st_mode & 0777);
	return 0;
}

/* Executable metadata survives STAT without granting native execution. */
static int chmod_exec_metadata(void)
{
	struct stat st;
	fake_dir("/m");
	long fd = put_file("/m/f", "x");
	CHECK(fd >= 0, "create");
	unsigned char reply[48] = { [8] = 2, [44] = 0xa4, [45] = 1 }; /* mode 0644 */
	fake_lie((struct fake_lie){ .op = 5, .set_body = 1, .body = reply, .body_len = 44 });
	CHECK(fs(SYS_fchmod, fd, 0755, 0, 0) == -EPERM, "old STAT silently accepted execute bits");
	fake_lie((struct fake_lie){ .op = 5, .set_body = 1, .body = reply, .body_len = sizeof reply });
	CHECK(fs(SYS_fchmod, fd, 0755, 0, 0) == 0, "chmod 0755 failed");
	CHECK(fs(SYS_fstat, fd, (long)&st, 0, 0) == 0 && (st.st_mode & 0777) == 0755,
	      "executable metadata missing from fstat");
	CHECK(fs(SYS_fchmodat, AT_FDCWD, (long)"/m/f", 0555, 0) == 0, "chmod 0555 failed");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/m/f", (long)&st, 0) == 0 &&
	      (st.st_mode & 0777) == 0555, "executable metadata missing from stat");
	CHECK(fs(SYS_openat, AT_FDCWD, (long)"/m/f", O_WRONLY, 0) == -EACCES,
	      "execute bits made a read-only file writable");
	CHECK(fs(SYS_faccessat, AT_FDCWD, (long)"/m/f", X_OK, 0) == -EACCES,
	      "execute metadata authorised execution");
	CHECK(fs(SYS_fchmod, fd, 04755, 0, 0) == -EPERM, "set-ID mode accepted");
	CHECK(fs(SYS_fchmod, fd, 0311, 0, 0) == -EPERM, "a mode without owner read accepted");
	CHECK(fs(SYS_fchmodat, AT_FDCWD, (long)"/m", 0700, 0) == -EPERM,
	      "a directory mode on a store that gives none back accepted");
	fs(SYS_close, fd, 0, 0, 0);
	return 0;
}

static long setlk(long fd, int cmd, short type, long start, long len)
{
	struct flock fl = { .l_type = type, .l_whence = SEEK_SET, .l_start = start, .l_len = len };
	return fs(SYS_fcntl, fd, cmd, (long)&fl, 0);
}

/* the record locks of fcntl belong to the process: two of its descriptors never
 * conflict, and closing any descriptor of the file drops them all. Its
 * open-description locks belong to the description: they conflict with
 * the process and with those of each other. A read lock needs a descriptor open
 * for reading, a write lock one open for writing. (SQLite takes these.) */
static int lock_record(void)
{
	fake_dir("/l");
	long a = put_file("/l/db", "0123456789");
	long b = fs(SYS_openat, AT_FDCWD, (long)"/l/db", O_RDWR, 0);
	long ro = fs(SYS_openat, AT_FDCWD, (long)"/l/db", O_RDONLY, 0);
	CHECK(a >= 0 && b >= 0 && ro >= 0, "open");
	CHECK(setlk(a, F_SETLK, F_WRLCK, 0, 4) == 0, "a write lock failed");
	CHECK(setlk(b, F_SETLK, F_WRLCK, 2, 4) == 0, "the process's own lock conflicted with it");
	struct flock fl = { .l_type = F_WRLCK, .l_whence = SEEK_SET, .l_start = 0, .l_len = 0 };
	CHECK(fs(SYS_fcntl, b, F_GETLK, (long)&fl, 0) == 0 && fl.l_type == F_UNLCK,
	      "F_GETLK saw the process's own lock as in the way");
	CHECK(setlk(ro, F_SETLK, F_WRLCK, 0, 1) == -EBADF, "a write lock through a read-only descriptor");
	CHECK(setlk(b, F_OFD_SETLK, F_RDLCK, 3, 1) == -EAGAIN, "an OFD lock got past the process's write lock");
	fl = (struct flock){ .l_type = F_RDLCK, .l_whence = SEEK_SET, .l_start = 0, .l_len = 0 };
	CHECK(fs(SYS_fcntl, b, F_OFD_GETLK, (long)&fl, 0) == 0 && fl.l_type == F_WRLCK && fl.l_start == 0
	      && fl.l_len == 6 && fl.l_pid == 100, "F_OFD_GETLK reported %d at %ld+%ld by %d", fl.l_type,
	      (long)fl.l_start, (long)fl.l_len, fl.l_pid);
	CHECK(setlk(b, F_OFD_SETLK, F_RDLCK, 6, 2) == 0, "an OFD lock beside the process's failed");
	CHECK(setlk(a, F_OFD_SETLK, F_WRLCK, 7, 1) == -EAGAIN, "two descriptions' OFD locks did not conflict");
	fs(SYS_close, ro, 0, 0, 0);       /* any descriptor of the file: the locks of the process go */
	CHECK(setlk(a, F_OFD_SETLK, F_WRLCK, 0, 6) == 0, "the process's locks outlived a close of the file");
	return 0;
}

static long wait_fd;
static long wait_ms;

static void *lock_waiter(void *arg)
{
	(void)arg;
	struct timespec a;
	clock_gettime(CLOCK_MONOTONIC, &a);
	long r = setlk(wait_fd, F_OFD_SETLKW, F_WRLCK, 0, 0);
	wait_ms = r == 0 ? ms_since(&a) : -1;
	return 0;
}

/* F_OFD_SETLKW waits for the lock in its way to go, then takes it. */
static int lock_wait(void)
{
	fake_dir("/l");
	long a = put_file("/l/w", "x");
	wait_fd = fs(SYS_openat, AT_FDCWD, (long)"/l/w", O_RDWR, 0);
	CHECK(a >= 0 && wait_fd >= 0, "open");
	CHECK(setlk(a, F_OFD_SETLK, F_WRLCK, 0, 0) == 0, "first lock");
	pthread_t t;
	pthread_create(&t, 0, lock_waiter, 0);
	struct timespec gap = { 0, 150 * 1000000L };
	nanosleep(&gap, 0);
	CHECK(setlk(a, F_OFD_SETLK, F_UNLCK, 0, 0) == 0, "unlock");
	pthread_join(t, 0);
	CHECK(wait_ms >= 100 && wait_ms < 2000, "F_OFD_SETLKW returned after %ld ms (-1: failed)", wait_ms);
	CHECK(setlk(a, F_OFD_SETLK, F_RDLCK, 0, 1) == -EAGAIN, "the waiter does not hold the lock it waited for");
	return 0;
}

/* the locks of the flock belong to the description: a second open of the file is
 * kept out, a dup is not, and the lock lasts until the description last
 * descriptor closes. A lock follows its file through a rename. */
static int lock_flock(void)
{
	fake_dir("/l");
	long a = put_file("/l/f", "x");
	long b = fs(SYS_openat, AT_FDCWD, (long)"/l/f", O_RDONLY, 0);
	CHECK(a >= 0 && b >= 0, "open");
	CHECK(fs(SYS_flock, a, LOCK_EX, 0, 0) == 0, "LOCK_EX");
	CHECK(fs(SYS_flock, b, LOCK_SH | LOCK_NB, 0, 0) == -EWOULDBLOCK, "a second description got past LOCK_EX");
	long d = fs(SYS_dup, a, 0, 0, 0);
	CHECK(fs(SYS_flock, d, LOCK_EX | LOCK_NB, 0, 0) == 0, "a dup of the holder was kept out");
	CHECK(fs(SYS_renameat, AT_FDCWD, (long)"/l/f", AT_FDCWD, (long)"/l/g") == 0, "rename");
	long c = fs(SYS_openat, AT_FDCWD, (long)"/l/g", O_RDONLY, 0);
	CHECK(fs(SYS_flock, c, LOCK_SH | LOCK_NB, 0, 0) == -EWOULDBLOCK, "the lock did not follow its file's rename");
	fs(SYS_close, a, 0, 0, 0);
	CHECK(fs(SYS_flock, b, LOCK_SH | LOCK_NB, 0, 0) == -EWOULDBLOCK, "the lock went with one of two descriptors");
	fs(SYS_close, d, 0, 0, 0);
	CHECK(fs(SYS_flock, b, LOCK_SH | LOCK_NB, 0, 0) == 0, "the lock outlived its description");
	CHECK(fs(SYS_flock, b, 99, 0, 0) == -EINVAL, "an unknown operation");
	return 0;
}

/* /dev/tty is the Terminal the streams of the process are on: not a file in the
 * store, not seekable, a terminal; with no Terminal there is none (ENXIO). */
static int dev_tty(void)
{
	struct stat st;
	CHECK(fs(SYS_openat, AT_FDCWD, (long)"/dev/tty", O_WRONLY | O_CREAT | O_APPEND, 0666) == -ENXIO,
	      "/dev/tty opened with no Terminal");
	CHECK(fs(SYS_newfstatat, AT_FDCWD, (long)"/dev/tty", (long)&st, 0) == -ENOENT, "a store file was made");
	fake_console(3, "hi\n", 3);
	long t = fs(SYS_openat, AT_FDCWD, (long)"/dev/tty", O_RDWR, 0);
	CHECK(t >= 0, "open /dev/tty on a Terminal: %ld", t);
	struct termios tio;
	CHECK(fs(SYS_ioctl, t, TCGETS, (long)&tio, 0) == 0, "/dev/tty is not a terminal");
	CHECK(fs(SYS_lseek, t, 0, SEEK_CUR, 0) == -ESPIPE, "/dev/tty is seekable");
	CHECK(fs(SYS_write, t, (long)"ok", 2, 0) == 2 && fake_stdout_len >= 2
	      && !memcmp(fake_stdout + fake_stdout_len - 2, "ok", 2), "a write to /dev/tty did not reach the Terminal");
	char buf[8];
	long r = fs(SYS_read, t, (long)buf, sizeof buf, 0);
	CHECK(r == 3 && !memcmp(buf, "hi\n", 3), "a read of /dev/tty returned %ld", r);
	return 0;
}

/* A read of a regular file fills the buffer unless the file ends first,
 * though one store READ carries at most 64 KiB. */
static int read_whole(void)
{
	static char big[200000], back[200000];
	memset(big, 'z', sizeof big);
	fake_dir("/r");
	long fd = fs(SYS_openat, AT_FDCWD, (long)"/r/big", O_RDWR | O_CREAT, 0644);
	CHECK(fd >= 0 && fs(SYS_write, fd, (long)big, sizeof big, 0) == (long)sizeof big, "write");
	CHECK(fs(SYS_lseek, fd, 0, SEEK_SET, 0) == 0, "seek");
	long r = fs(SYS_read, fd, (long)back, 131072, 0);
	CHECK(r == 131072, "a 128 KiB read of a 200000-byte file returned %ld", r);
	r = fs(SYS_read, fd, (long)back, sizeof back, 0);
	CHECK(r == 200000 - 131072, "the read at the end returned %ld", r);
	CHECK(fs(SYS_read, fd, (long)back, sizeof back, 0) == 0, "no end of file");
	return 0;
}

static void udp_from(const unsigned char ip[4], uint16_t port, const char *text, unsigned char *frame, size_t *n)
{
	memcpy(frame, ip, 4);
	frame[4] = port & 0xff;
	frame[5] = port >> 8;
	*n = 6 + strlen(text);
	memcpy(frame + 6, text, strlen(text));
}

/* UDP as the service carries it: each datagram arrives behind six bytes
 * naming its sender. A read gets the payload alone, cut to the buffer as
 * UDP cuts it (MSG_TRUNC says how long it was), never the rest next time;
 * recvfrom names the sender. A connected socket takes its peer datagrams
 * only. sendto goes to its own address and leaves the peer as it was;
 * sendmsg and recvmsg move one datagram, whatever the iovecs. */
static int udp_datagrams(void)
{
	static const unsigned char other[4] = { 10, 0, 0, 9 }, server[4] = { 10, 0, 0, 1 };
	static unsigned char f1[64], f2[64], f3[64];
	size_t n1, n2, n3;
	char buf[32];
	struct sockaddr_in from;
	socklen_t fl = sizeof from;
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(5353) };
	long u = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	CHECK(u >= 0 && !sk(SYS_bind, u, (long)&a, sizeof a, 0, 0, 0), "udp bind");

	udp_from(other, 7000, "hello world", f1, &n1);
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .set_status = 1, .set_body = 1, .body = f1, .body_len = n1 });
	long r = sk(SYS_recvfrom, u, (long)buf, 5, 0, (long)&from, (long)&fl);
	CHECK(r == 5 && !memcmp(buf, "hello", 5), "recvfrom returned %ld: %.8s", r, buf);
	CHECK(from.sin_port == htons(7000) && !memcmp(&from.sin_addr, other, 4), "the sender was %08x:%d",
	      from.sin_addr.s_addr, ntohs(from.sin_port));
	CHECK(sk(SYS_recvfrom, u, (long)buf, sizeof buf, MSG_DONTWAIT, 0, 0) == -EAGAIN,
	      "the cut-off rest of a datagram came back as the next one");

	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .set_status = 1, .set_body = 1, .body = f1, .body_len = n1 });
	CHECK(sk(SYS_recvfrom, u, (long)buf, 5, MSG_TRUNC, 0, 0) == 11, "MSG_TRUNC did not give the whole length");

	struct sockaddr_in to = { .sin_family = AF_INET, .sin_port = htons(53) };
	memcpy(&to.sin_addr, server, 4);
	CHECK(!sk(SYS_connect, u, (long)&to, sizeof to, 0, 0, 0), "connect");
	udp_from(other, 7000, "stray", f2, &n2);
	udp_from(server, 53, "answer", f3, &n3);
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .set_status = 1, .set_body = 1, .body = f2, .body_len = n2 });
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .set_status = 1, .set_body = 1, .body = f3, .body_len = n3 });
	r = sk(SYS_recvfrom, u, (long)buf, sizeof buf, 0, 0, 0);
	CHECK(r == 6 && !memcmp(buf, "answer", 6), "a connected socket read %ld: a stranger's datagram got in", r);

	struct sockaddr_in elsewhere = { .sin_family = AF_INET, .sin_port = htons(9) };
	memcpy(&elsewhere.sin_addr, other, 4);
	r = sk(SYS_sendto, u, (long)"ping", 4, 0, (long)&elsewhere, sizeof elsewhere);
	CHECK(r == 4 && fake_last_send_dest.port == 9 && !memcmp(fake_last_send_dest.ip, other, 4),
	      "sendto sent %ld bytes to port %d", r, fake_last_send_dest.port);
	CHECK(sk(SYS_sendto, u, (long)"pong", 4, 0, 0, 0) == 4 && fake_last_send_dest.port == 53,
	      "after a sendto, send went to port %d, not the peer's 53", fake_last_send_dest.port);
	struct sockaddr_in peer;
	socklen_t pl = sizeof peer;
	CHECK(!sk(SYS_getpeername, u, (long)&peer, (long)&pl, 0, 0, 0) && peer.sin_port == htons(53), "the peer changed");

	long v = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	CHECK(sk(SYS_sendto, v, (long)"x", 1, 0, (long)&elsewhere, sizeof elsewhere) == 1, "sendto on a fresh socket");
	CHECK(sk(SYS_sendto, v, (long)"x", 1, 0, 0, 0) == -EDESTADDRREQ, "a socket with no peer took a send after sendto");

	struct iovec iv[2] = { { (void *)"ab", 2 }, { (void *)"cd", 2 } };
	struct msghdr mh = { .msg_iov = iv, .msg_iovlen = 2 };
	long sends = fake_sends;
	CHECK(sk(SYS_sendmsg, u, (long)&mh, 0, 0, 0, 0) == 4 && fake_sends == sends + 1 && fake_last_send_len == 4,
	      "sendmsg of two iovecs made %ld datagrams", fake_sends - sends);
	char p1[3], p2[3];
	struct iovec rv[2] = { { p1, 3 }, { p2, 3 } };
	struct msghdr rm = { .msg_iov = rv, .msg_iovlen = 2 };
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .set_status = 1, .set_body = 1, .body = f3, .body_len = n3 });
	r = sk(SYS_recvmsg, u, (long)&rm, 0, 0, 0, 0);
	CHECK(r == 6 && !memcmp(p1, "ans", 3) && !memcmp(p2, "wer", 3) && !(rm.msg_flags & MSG_TRUNC),
	      "recvmsg of one datagram across two iovecs returned %ld", r);
	return 0;
}

/* A non-blocking connect to 127.0.0.0/8 gets the answer of the service at once
 * (net.ip refuses loopback), where the background connect would stay in
 * progress for ever; one elsewhere is in progress, as on Linux. */
static int connect_loopback_nb(void)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(8080) };
	a.sin_addr.s_addr = htonl(0x7f000001);
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0, 0, 0, 0);
	CHECK(s >= 0, "socket");
	long r = sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0);
	CHECK(r == -EADDRNOTAVAIL, "a non-blocking connect to 127.0.0.1 returned %ld, not the service's refusal", r);
	a.sin_addr.s_addr = htonl(0x0a000001);
	long t = sk(SYS_socket, AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0, 0, 0, 0);
	r = sk(SYS_connect, t, (long)&a, sizeof a, 0, 0, 0);
	CHECK(r == -EINPROGRESS, "a non-blocking connect to 10.0.0.1 returned %ld", r);
	return 0;
}

int statfs_store(void), statfs_lies(void), utime_times(void), loop_rx_empty(void), loop_refused(void), bind_route_refused(void), accept_empty_waits(void), recv_empty_waits(void), poll_no_inbox_sleeps(void), bind_names_its_address(void), sendmsg_control_refused(void);
int statx_file(void), statx_dir_dev(void), statx_refusals(void), statx_fresh(void);
int sig_pending(void), sig_handler_mask(void), sig_alt_stack(void), sig_defaults(void);

static const struct { const char *name; int (*fn)(void); } tests[] = {
	{ "l1_status_positive", l1_status_positive },
	{ "l2_write_count", l2_write_count },
	{ "l3_pwrite_race", l3_pwrite_race },
	{ "l4_listing", l4_listing },
	{ "connect_status6", connect_status6 },
	{ "connect_by_name", connect_by_name },
	{ "cross_thread", cross_thread },
	{ "getsockname_bound", getsockname_bound },
	{ "rcvtimeo", rcvtimeo },
	{ "stream_empty_then_data", stream_empty_then_data },
	{ "stream_slow_then_data", stream_slow_then_data },
	{ "stream_fin", stream_fin },
	{ "sock_state_race", sock_state_race },
	{ "std_from_threads", std_from_threads },
	{ "implicit_directory", implicit_directory },
	{ "flags_race", flags_race },
	{ "port_race", port_race },
	{ "stat_size_edges", stat_size_edges },
	{ "seek_position_edge", seek_position_edge },
	{ "termios_terminal", termios_terminal },
	{ "termios_elsewhere", termios_elsewhere },
	{ "termios_input", termios_input },
	{ "tty_race", tty_race },
	{ "termios_dup", termios_dup },
	{ "termios_lone_cr", termios_lone_cr },
	{ "pipe_basic", pipe_basic },
	{ "pipe_nonblock", pipe_nonblock },
	{ "pipe_threads", pipe_threads },
	{ "dev_null", dev_null },
	{ "dev_memory", dev_memory },
	{ "socketpair_stream", socketpair_stream },
	{ "socketpair_dgram", socketpair_dgram },
	{ "poll_pipe", poll_pipe },
	{ "poll_kinds", poll_kinds },
	{ "poll_console", poll_console },
	{ "poll_net", poll_net },
	{ "poll_doorbell", poll_doorbell },
	{ "poll_doorbell_lost", poll_doorbell_lost },
	{ "poll_doorbell_local", poll_doorbell_local },
	{ "poll_doorbell_shared", poll_doorbell_shared },
	{ "poll_watch_absent", poll_watch_absent },
	{ "sockopt_recorded", sockopt_recorded },
	{ "spawn_pipes", spawn_pipes },
	{ "spawn_stdin_nomem", spawn_stdin_nomem },
	{ "spawn_refused", spawn_refused },
	{ "spawn_inherit", spawn_inherit },
	{ "spawn_routes", spawn_routes },
	{ "sendfile_copy", sendfile_copy },
	{ "big_listing", big_listing },
	{ "enotdir_prefix", enotdir_prefix },
	{ "unlink_open", unlink_open },
	{ "rename_replace", rename_replace },
	{ "unlinked_swept", unlinked_swept },
	{ "rmdir_unlinked_open", rmdir_unlinked_open },
	{ "rename_one_step", rename_one_step },
	{ "write_past_largest", write_past_largest },
	{ "dir_rewind", dir_rewind },
	{ "pipe_size", pipe_size },
	{ "timer_fd", timer_fd },
	{ "path_race", path_race },
	{ "chmod_write_bit", chmod_write_bit },
	{ "chmod_exec_metadata", chmod_exec_metadata },
	{ "lock_record", lock_record },
	{ "lock_wait", lock_wait },
	{ "lock_flock", lock_flock },
	{ "dev_tty", dev_tty },
	{ "read_whole", read_whole },
	{ "udp_datagrams", udp_datagrams },
	{ "connect_loopback_nb", connect_loopback_nb },
	{ "statfs_store", statfs_store }, { "statfs_lies", statfs_lies },
	{ "utime_times", utime_times }, { "loop_rx_empty", loop_rx_empty }, { "loop_refused", loop_refused }, { "bind_route_refused", bind_route_refused }, { "accept_empty_waits", accept_empty_waits }, { "recv_empty_waits", recv_empty_waits }, { "poll_no_inbox_sleeps", poll_no_inbox_sleeps }, { "bind_names_its_address", bind_names_its_address }, { "sendmsg_control_refused", sendmsg_control_refused },
	{ "statx_file", statx_file }, { "statx_dir_dev", statx_dir_dev }, { "statx_refusals", statx_refusals }, { "statx_fresh", statx_fresh },
	CALL_TESTS
	{ "sig_pending", sig_pending },
	{ "sig_handler_mask", sig_handler_mask },
	{ "sig_alt_stack", sig_alt_stack },
	{ "sig_defaults", sig_defaults },
	{ 0, 0 },
};

int main(int argc, char **argv)
{
	for (int i = 0; tests[i].name; i++) {
		if (argc > 1 && strcmp(argv[1], tests[i].name)) continue;
		fake_reset();
		int r = tests[i].fn();
		printf("%s %s\n", r ? "FAIL" : "PASS", tests[i].name);
		if (argc > 1) return r;
	}
	return argc > 1 ? 2 : 0;
}
