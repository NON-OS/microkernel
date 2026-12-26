/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Timed waits on capability objects, as a program makes them. A wait on a
 * notification with nothing pending and a receive on an endpoint with
 * nothing to take end at their timeout, never more than a millisecond of
 * the kernel clock early and never more than the bound of late_bound.h
 * late: LATE_MS on hardware, and the bound a row measured on an emulated
 * machine when it names one, said on the line at the end. A wait woken by
 * a signal long before its deadline returns the bits at once, and the
 * timed wait after it still runs its whole time: the deadline of the one
 * before was not left to end it. Then two threads hand a signal back and
 * forth CYCLES times, each wait with a second to run and each ended by the
 * signal, and none times out; the kernel heap, read from MK_PROC_STAT
 * before and after, has not grown by more than other work on the machine
 * can account for. Each step is a call of the kernel (KNEW, KSIG, KWAI,
 * KRCV, KIDN, KDEL) through the trap of the C library. Elsewhere, as in
 * the Linux baseline, there are no such calls and it passes having
 * checked nothing.
 */
#include <errno.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/utsname.h>
#include <time.h>
#include "test.h"
#include "../../overlay/src/nonos/nonos.h"
#include "late_bound.h"

#define NAME "nonos/user_timeouts"
#define K_ENDPOINT 3
#define K_NOTIFICATION 4
#define SLOTS 64
#define MS 1000000L
#define SECOND 1000000000L
#define REPEATS 10
#define CYCLES 100000
/* How far the kernel heap may move while the cycles run, for the work of
 * every other process: a leak of even a few bytes a cycle is far more. */
#define HEAP_SLACK_KB 256
/* Words of the MkProcStat header (src/syscall/microkernel/procstat_header.rs). */
enum { H_VERSION = 1, H_HEAP_USED_KB = 8 };

static long k(const char t[4], long a, long b, long c, long d, long e)
{
	return __nonos_trap(NONOS_TAG(t[0], t[1], t[2], t[3]), a, b, c, d, e, 0);
}

static int empty(long slot)
{
	unsigned char b[11];
	return k("KIDN", slot, (long)b, 0, 0, 0) == -ENOENT;
}

static long now_us(void)
{
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

static void nap(long ns)
{
	struct timespec t = { ns / SECOND, ns % SECOND };
	nanosleep(&t, 0);
}

/* The kernel heap in use, in KB; -1 when the kernel does not show it to
 * this program. */
static long heap_kb(void)
{
	uint64_t h[128];
	long r = __nonos_trap(MK_PROC_STAT, (long)h, 1, 0, 0, 0, 0);
	if (r < 0 || (h[H_VERSION] >> 32) < 4 || h[H_HEAP_USED_KB] == 0) return -1;
	return (long)h[H_HEAP_USED_KB];
}

static long note, ep, ping, pong;

/* A wait woken by a signal: its result and how long it took. */
static long woken_r, woken_us;
static uint64_t woken_bits;

static void *wait_long(void *arg)
{
	(void)arg;
	long t0 = now_us();
	woken_r = k("KWAI", note, SECOND, (long)&woken_bits, 0, 0);
	woken_us = now_us() - t0;
	return 0;
}

/* The other side of the cycles: take each signal on `ping`, answer on `pong`. */
static long echo_fail = 0;

static void *echo(void *arg)
{
	long n = (long)arg;
	uint64_t bits;
	for (long i = 0; i < n; i++) {
		long r = k("KWAI", ping, SECOND, (long)&bits, 0, 0);
		if (r < 0 || bits != 1) { echo_fail = r < 0 ? r : -1000; return 0; }
		if (k("KSIG", pong, 1, 0, 0, 0) != 0) { echo_fail = -2000; return 0; }
	}
	return 0;
}

/* `n` signals handed back and forth; the first that failed, or 0. */
static long cycles(long n)
{
	pthread_t t;
	uint64_t bits;
	echo_fail = 0;
	if (pthread_create(&t, 0, echo, (void *)n)) return -3000;
	long fail = 0;
	for (long i = 0; i < n && !fail; i++) {
		if (k("KSIG", ping, 1, 0, 0, 0) != 0) fail = -4000;
		else if (k("KWAI", pong, SECOND, (long)&bits, 0, 0) < 0 || bits != 1) fail = -(5000 + i);
	}
	if (fail) k("KSIG", ping, 1, 0, 0, 0);
	pthread_join(t, 0);
	return fail ? fail : echo_fail;
}

#define CHECK(c, ...) do { if (!(c)) { t_error("FAIL " NAME ": " __VA_ARGS__); goto out; } } while (0)

int main(void)
{
	struct utsname u;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) return t_status;
	long free_[4];
	int found = 0;
	for (long s = SLOTS - 1; s > 0 && found < 4; s--)
		if (empty(s)) free_[found++] = s;
	if (found < 4) { t_error("FAIL " NAME ": only %d free slots\n", found); return t_status; }
	note = free_[0];
	ep = free_[1];
	ping = free_[2];
	pong = free_[3];
	static const long timeouts_ms[] = { 1, 2, 5, 10, 20, 50 };
	long late = 0, bound_ms = late_bound_ms();
	uint64_t bits;
	char buf[16];
	uint64_t info[2] = { 0, 0 };
	pthread_t t;

	CHECK(k("KNEW", K_NOTIFICATION, note, 0, 0, 0) == 0, "no notification made\n");
	CHECK(k("KNEW", K_ENDPOINT, ep, 0, 0, 0) == 0, "no endpoint made\n");
	CHECK(k("KNEW", K_NOTIFICATION, ping, 0, 0, 0) == 0 && k("KNEW", K_NOTIFICATION, pong, 0, 0, 0) == 0,
		"no notifications for the cycles\n");

	/* Each timeout, by a wait and by a receive: ends at its time. */
	for (unsigned i = 0; i < sizeof timeouts_ms / sizeof *timeouts_ms; i++) {
		long want = timeouts_ms[i] * 1000;
		for (int r = 0; r < 2 * REPEATS; r++) {
			int receive = r % 2;
			long t0 = now_us();
			long got = receive ? k("KRCV", ep, (long)buf, sizeof buf, (long)info, timeouts_ms[i] * MS)
				: k("KWAI", note, timeouts_ms[i] * MS, (long)&bits, 0, 0);
			long took = now_us() - t0;
			const char *what = receive ? "a receive" : "a wait";
			CHECK(got == -ETIMEDOUT, "%s of %ld ms with nothing to take ended with %ld\n", what, timeouts_ms[i], got);
			CHECK(took >= want - 1000, "%s of %ld ms ended %ld us early\n", what, timeouts_ms[i], want - took);
			CHECK(took <= want + bound_ms * 1000, "%s of %ld ms ended %ld us late, past the bound of %ld ms\n",
				what, timeouts_ms[i], took - want, bound_ms);
			if (took - want > late) late = took - want;
		}
	}

	/* A wait a signal ends long before its deadline, then a timed wait. */
	for (int r = 0; r < REPEATS; r++) {
		woken_r = 1;
		CHECK(pthread_create(&t, 0, wait_long, 0) == 0, "no waiting thread\n");
		nap((r % 3) * MS);
		CHECK(k("KSIG", note, 1, 0, 0, 0) == 0, "the signal was refused\n");
		pthread_join(t, 0);
		CHECK(woken_r >= 0 && woken_bits == 1, "the woken wait ended with %ld, bits %#llx\n", woken_r,
			(unsigned long long)woken_bits);
		CHECK(woken_us < 500000, "the woken wait took %ld us of its second\n", woken_us);
		long t0 = now_us();
		long got = k("KWAI", note, 200 * MS, (long)&bits, 0, 0);
		long took = now_us() - t0;
		CHECK(got == -ETIMEDOUT && took >= 199000, "the wait after a woken one ended with %ld after %ld us\n", got,
			took);
	}

	/* The cycles: none times out, and the kernel heap is where it was. */
	long fail = cycles(1000);
	CHECK(fail == 0, "the first cycles ended with %ld\n", fail);
	long before = heap_kb();
	long t0 = now_us();
	fail = cycles(CYCLES);
	long took = now_us() - t0;
	long after = heap_kb();
	CHECK(fail == 0, "the cycles ended with %ld\n", fail);
	printf(NAME ": %d cycles in %ld ms, a timed wait at most %ld us late of a bound of %ld ms\n", CYCLES,
		took / 1000, late, bound_ms);
	if (before < 0 || after < 0)
		printf(NAME ": the kernel heap is not shown to this program\n");
	else
		CHECK(after - before <= HEAP_SLACK_KB, "the kernel heap grew %ld KB over the cycles\n", after - before);
out:
	k("KDEL", pong, 0, 0, 0, 0);
	k("KDEL", ping, 0, 0, 0, 0);
	k("KDEL", ep, 0, 0, 0, 0);
	k("KDEL", note, 0, 0, 0, 0);
	return t_status;
}
