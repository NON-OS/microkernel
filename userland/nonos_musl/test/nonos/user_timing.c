/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What the hot system calls cost a program, each timed alone over ROUNDS
 * rounds after WARM untimed ones, as the median and the 99th percentile in
 * nanoseconds: an endpoint call and its reply between two threads (KCAL to
 * a server in KRCV and KRPY), a futex wake with no one waiting, a futex
 * wait whose word has already changed, which queues, reads and leaves, and
 * a map of one anonymous page with its unmap. A test program holds no
 * device claim, so MkMmioMap is out of its reach; the page map is the map
 * path it can time. The clock is the time stamp counter scaled against
 * CLOCK_MONOTONIC over 200 ms, where there is one; elsewhere the monotonic
 * clock itself. Every reply is held to its call, so a refused step is never
 * timed as a fast one. timing-compare.py sets the lines of two boots side
 * by side. The name sorts after nonos/user_timeouts, so a boot starts the
 * runner at it by index (timing.steps). Elsewhere, as in the Linux
 * baseline, there are no such calls and it passes having timed nothing.
 */
#include <errno.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/utsname.h>
#include <time.h>
#include "test.h"
#include "../../overlay/src/nonos/nonos.h"

#define NAME "nonos/user_timing"
#define K_ENDPOINT 3
#define SLOTS 64
#define SECOND 1000000000L
#define WARM 1000
#define ROUNDS 10000

static long k(const char t[4], long a, long b, long c, long d, long e)
{
	return __nonos_trap(NONOS_TAG(t[0], t[1], t[2], t[3]), a, b, c, d, e, 0);
}

static uint64_t mono_ns(void)
{
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return (uint64_t)t.tv_sec * SECOND + (uint64_t)t.tv_nsec;
}

#if defined(__x86_64__)
static uint64_t ticks(void) { return __builtin_ia32_rdtsc(); }
#elif defined(__aarch64__)
static uint64_t ticks(void) { uint64_t v; __asm__ volatile("isb; mrs %0, cntvct_el0" : "=r"(v)); return v; }
#else
static uint64_t ticks(void) { return mono_ns(); }
#endif

/* Nanoseconds per tick, times 2^20, from 200 ms of the monotonic clock. */
static uint64_t scale;
static void calibrate(void)
{
	uint64_t n0 = mono_ns(), t0 = ticks();
	while (mono_ns() - n0 < SECOND / 5) {}
	uint64_t n1 = mono_ns(), t1 = ticks();
	scale = t1 > t0 ? ((n1 - n0) << 20) / (t1 - t0) : 1u << 20;
}
static uint64_t ns(uint64_t dt) { return (dt * scale) >> 20; }

static int cmp(const void *a, const void *b)
{
	uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;
	return x < y ? -1 : x > y;
}

/* Sort `v` and say its median and 99th percentile. */
static void say(const char *what, uint64_t *v)
{
	qsort(v, ROUNDS, sizeof *v, cmp);
	printf(NAME ": %s median %llu ns p99 %llu ns over %d\n", what,
		(unsigned long long)ns(v[ROUNDS / 2]), (unsigned long long)ns(v[ROUNDS * 99 / 100]), ROUNDS);
}

static long ep;
static volatile long served;

/* The server: answer every call "pong" until it is told to stop. */
static void *serve(void *arg)
{
	(void)arg;
	for (;;) {
		char buf[8];
		uint64_t info[2] = { 0, 0 };
		long n = k("KRCV", ep, (long)buf, sizeof buf, (long)info, 5 * SECOND);
		if (n == 4 && !memcmp(buf, "stop", 4)) { k("KRPY", 0, (long)"done", 4, 0, 0); return 0; }
		if (n != 4 || memcmp(buf, "ping", 4)) { served = n < 0 ? n : -1000; return 0; }
		if ((served = k("KRPY", 0, (long)"pong", 4, 0, 0)) != 0) return 0;
	}
}

#define CHECK(c, ...) do { if (!(c)) { t_error("FAIL " NAME ": " __VA_ARGS__); goto out; } } while (0)

int main(void)
{
	struct utsname u;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) return t_status;
	uint64_t *v = malloc(ROUNDS * sizeof *v);
	int serving = 0;
	pthread_t t;
	char reply[8];
	ep = -1;
	CHECK(v, "no room for the samples\n");
	calibrate();
	for (long s = SLOTS - 1; s > 0 && ep < 0; s--) {
		unsigned char b[11];
		if (k("KIDN", s, (long)b, 0, 0, 0) == -ENOENT) ep = s;
	}
	CHECK(ep > 0, "no free slot\n");

	/* An endpoint call and its reply. */
	CHECK(k("KNEW", K_ENDPOINT, ep, 0, 0, 0) == 0, "no endpoint made\n");
	CHECK(pthread_create(&t, 0, serve, 0) == 0, "no server thread\n");
	serving = 1;
	for (int i = 0; i < WARM + ROUNDS; i++) {
		uint64_t t0 = ticks();
		long r = k("KCAL", ep, (long)"ping", 4, (long)reply, sizeof reply);
		uint64_t t1 = ticks();
		CHECK(r == 4 && !memcmp(reply, "pong", 4), "call %d got %ld, server %ld\n", i, r, served);
		if (i >= WARM) v[i - WARM] = t1 - t0;
	}
	k("KCAL", ep, (long)"stop", 4, (long)reply, sizeof reply);
	pthread_join(t, 0);
	serving = 0;
	say("ipc call and reply", v);

	/* A futex wake with no one waiting, and a wait whose word changed. */
	static volatile uint32_t word = 1;
	for (int i = 0; i < WARM + ROUNDS; i++) {
		uint64_t t0 = ticks();
		long r = __nonos_trap(MK_FUTEX_WAKE, (long)&word, 1, 0, 0, 0, 0);
		uint64_t t1 = ticks();
		CHECK(r == 0, "a wake with no waiter woke %ld\n", r);
		if (i >= WARM) v[i - WARM] = t1 - t0;
	}
	say("futex wake, no waiter", v);
	for (int i = 0; i < WARM + ROUNDS; i++) {
		uint64_t t0 = ticks();
		long r = __nonos_trap(MK_FUTEX_WAIT, (long)&word, 0, 1000, 0, 0, 0);
		uint64_t t1 = ticks();
		CHECK(r == 0, "a wait on a changed word gave %ld\n", r);
		if (i >= WARM) v[i - WARM] = t1 - t0;
	}
	say("futex wait, word changed", v);

	/* One anonymous page mapped and unmapped. */
	for (int i = 0; i < WARM + ROUNDS; i++) {
		uint64_t t0 = ticks();
		void *p = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
		int un = p == MAP_FAILED ? -1 : munmap(p, 4096);
		uint64_t t1 = ticks();
		CHECK(p != MAP_FAILED && un == 0, "map %d: %s\n", i, strerror(errno));
		if (i >= WARM) v[i - WARM] = t1 - t0;
	}
	say("map and unmap one page", v);
out:
	if (serving) {
		/* Still answering: told to stop. Gone already: only joined. */
		if (served == 0) k("KCAL", ep, (long)"stop", 4, (long)reply, sizeof reply);
		pthread_join(t, 0);
	}
	if (ep > 0) k("KDEL", ep, 0, 0, 0, 0);
	free(v);
	return t_status;
}
