/*
 * A signal from another thread ends a pipe read or write, a datagram send
 * or a poll that waits, with EINTR within a slice (sig_wait.c), and runs
 * as the call returns. A pipe read goes on when the handler asked
 * SA_RESTART, as on Linux; poll ends all the same. A write a signal ends
 * after some bytes went in answers how many.
 */
#include <errno.h>
#include <poll.h>
#include <sys/socket.h>
#include <unistd.h>
#include "thread_sig_tests.h"
#include "../../overlay/src/nonos/fd.h"

enum { READ, WRITE, SEND, POLL };

static struct {
	int call, fd;
	volatile int ready, done;
	uint32_t tid;
	long result;
} pw;
static char big[65536 + 4096];

static void *caller(void *arg)
{
	(void)arg;
	pw.tid = join_table();
	mask_set(0);
	__atomic_store_n(&pw.ready, 1, __ATOMIC_SEQ_CST);
	struct pollfd p = { pw.fd, POLLIN, 0 };
	char c;
	if (pw.call == READ) pw.result = tsys(SYS_read, pw.fd, (long)&c, 1);
	else if (pw.call == WRITE) pw.result = tsys(SYS_write, pw.fd, (long)big, sizeof big);
	else if (pw.call == SEND) pw.result = __nonos_syscall(SYS_sendto, pw.fd, (long)big, 60000, 0, 0, 0);
	else pw.result = tsys(SYS_poll, (long)&p, 1, -1);
	__nonos_thread_ended();
	__atomic_store_n(&pw.done, 1, __ATOMIC_SEQ_CST);
	return 0;
}

static void handle_restart(int sig)
{
	struct k_sigaction k = { count_run, SA_RESTART, 0, { 0, 0 } };
	__nonos_syscall(SYS_rt_sigaction, sig, (long)&k, 0, 8, 0, 0);
}

/* Start call on fd, send sig once it waits, and give it within ms to end;
 * one that has not is ended by a byte into other (a read or poll) or from
 * it (a write), so a failure never hangs. How the call ended. */
static long call_sent(int call, int fd, int sig, int other, long ms)
{
	pw.call = call, pw.fd = fd, pw.ready = pw.done = 0;
	pthread_t th;
	pthread_create(&th, 0, caller, 0);
	while (!__atomic_load_n(&pw.ready, __ATOMIC_SEQ_CST)) sched_yield();
	usleep(300000);
	tsys(SYS_tkill, pw.tid, sig, 0);
	for (long i = 0; i < ms / 10 && !__atomic_load_n(&pw.done, __ATOMIC_SEQ_CST); i++) usleep(10000);
	int ended = __atomic_load_n(&pw.done, __ATOMIC_SEQ_CST);
	if (!ended && (call == READ || call == POLL)) tsys(SYS_write, other, (long)"x", 1);
	if (!ended && call != READ && call != POLL) tsys(SYS_read, other, (long)big, sizeof big);
	pthread_join(th, 0);
	return ended ? pw.result : -ETIME;
}

int pipe_signal_ends_read(void)
{
	int p[2];
	fresh_process();
	CHECK(tsys(SYS_pipe2, (long)p, 0, 0) == 0, "pipe2 failed");
	long r = call_sent(READ, p[0], SIGUSR1, p[1], 5000);
	CHECK(r == -EINTR, "the read ended with %ld", r);
	CHECK(runs == 1 && ran_on == pw.tid, "%d runs, last on %u", runs, ran_on);
	handle_restart(SIGUSR2);
	r = call_sent(READ, p[0], SIGUSR2, p[1], 3000);
	CHECK(r == -ETIME && pw.result == 1, "a signal caught with SA_RESTART ended the read: %ld", pw.result);
	CHECK(runs == 2, "the handler ran %d times, not twice", runs);
	return 0;
}

int pipe_signal_ends_write(void)
{
	int p[2], s[2];
	fresh_process();
	CHECK(tsys(SYS_pipe2, (long)p, 0, 0) == 0, "pipe2 failed");
	long r = call_sent(WRITE, p[1], SIGUSR1, p[0], 5000);
	CHECK(r == 65536, "a write ended after 65536 bytes answered %ld", r);
	r = call_sent(WRITE, p[1], SIGUSR1, p[0], 5000);
	CHECK(r == -EINTR, "a write ended before any byte answered %ld", r);
	CHECK(__nonos_syscall(SYS_socketpair, AF_UNIX, SOCK_DGRAM, 0, (long)s, 0, 0) == 0, "socketpair failed");
	CHECK(__nonos_syscall(SYS_sendto, s[0], (long)big, 60000, MSG_DONTWAIT, 0, 0) == 60000, "the first send");
	r = call_sent(SEND, s[0], SIGUSR1, s[1], 5000);
	CHECK(r == -EINTR, "a send ended with %ld", r);
	CHECK(runs == 3, "the handler ran %d times, not 3", runs);
	return 0;
}

int poll_signal_ends_wait(void)
{
	int p[2];
	fresh_process();
	handle_restart(SIGUSR2);
	CHECK(tsys(SYS_pipe2, (long)p, 0, 0) == 0, "pipe2 failed");
	long r = call_sent(POLL, p[0], SIGUSR2, p[1], 5000);
	CHECK(r == -EINTR && runs == 1, "the poll ended with %ld, %d runs", r, runs);
	return 0;
}

/* A read of a pipe a child feeds looks for its output in naps. */
int pipe_signal_ends_child_read(void)
{
	int p[2];
	fresh_process();
	CHECK(tsys(SYS_pipe2, (long)p, 0, 0) == 0, "pipe2 failed");
	fake_child = (struct fake_child){ .spawned = 1, .pid = 600, .alive = 1 };
	struct nonos_ofd *o = __nonos_fd_get(p[0]);
	__nonos_pipe_from_child(o->pipe, 600);
	__nonos_ofd_put(o);
	long r = call_sent(READ, p[0], SIGUSR1, p[1], 5000);
	fake_child.spawned = 0;
	CHECK(r == -EINTR, "the read ended with %ld", r);
	return 0;
}
