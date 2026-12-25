/*
 * A write to stdout (overlay/src/nonos/console.c) when the parent of this
 * process reads its output (route Pipe): a full output is waited out and
 * the write goes through whole, a non-blocking descriptor is answered
 * EAGAIN instead, and a parent that has gone is a broken pipe. The wait
 * sleeps, a little longer each time, rather than yield: a yield on one core
 * with nothing else runnable comes straight back. A blocking read of stdin
 * before anything is typed waits the same way. Before, the
 * first write to a full output failed with EIO and its bytes were lost.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

int console_full_waits(void)
{
	fake_console(0, "", 0);
	fake_con_full = 3;
	fake_yields = fake_sleeps = 0;
	fake_slept_ms = 0;
	long r = fs(SYS_write, 1, (long)"hello", 5, 0);
	CHECK(r == 5, "a write to a full output gave %ld, not 5", r);
	CHECK(fake_con_full == 0, "%d EAGAIN answers left unasked", fake_con_full);
	CHECK(fake_yields == 0, "the wait yielded %d times instead of sleeping", fake_yields);
	CHECK(fake_sleeps == 3 && fake_slept_ms == 1 + 2 + 3,
	      "the wait slept %d times for %lu ms, not 3 for 6", fake_sleeps, fake_slept_ms);
	CHECK(fake_stdout_len == 5 && !memcmp(fake_stdout, "hello", 5), "stdout holds %zu bytes", fake_stdout_len);
	return 0;
}

int console_nonblock(void)
{
	fake_console(0, "", 0);
	CHECK(fs(SYS_fcntl, 1, F_SETFL, O_NONBLOCK, 0) == 0, "F_SETFL O_NONBLOCK on stdout failed");
	fake_con_full = 1;
	long r = fs(SYS_write, 1, (long)"hello", 5, 0);
	CHECK(r == -EAGAIN, "a non-blocking write to a full output gave %ld, not EAGAIN", r);
	r = fs(SYS_write, 1, (long)"hello", 5, 0);
	CHECK(r == 5, "the write once there is room gave %ld, not 5", r);
	return 0;
}

int console_broken(void)
{
	fake_console(0, "", 0);
	fake_con_full = -1;
	long r = fs(SYS_write, 1, (long)"hello", 5, 0);
	CHECK(r == -EPIPE, "a write once the parent has gone gave %ld, not EPIPE", r);
	return 0;
}

/* A blocking read of stdin before anything is typed sleeps between asks,
 * a little longer each time, rather than yield. */
int console_empty_waits(void)
{
	fake_console(0, "ab", 2);
	fake_con_empty = 3;
	fake_yields = fake_sleeps = 0;
	fake_slept_ms = 0;
	char buf[4];
	long r = fs(SYS_read, 0, (long)buf, sizeof buf, 0);
	CHECK(r == 2 && !memcmp(buf, "ab", 2), "the read once something is typed gave %ld", r);
	CHECK(fake_con_empty == 0, "%d empty answers left unasked", fake_con_empty);
	CHECK(fake_yields == 0, "the wait yielded %d times instead of sleeping", fake_yields);
	CHECK(fake_sleeps == 3 && fake_slept_ms == 1 + 2 + 3,
	      "the wait slept %d times for %lu ms, not 3 for 6", fake_sleeps, fake_slept_ms);
	return 0;
}
