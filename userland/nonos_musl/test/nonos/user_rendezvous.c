/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Endpoint calls that block, as a program makes them: a call waits for the
 * one reply a server thread answers it with, a receive with nothing to take
 * ends at its timeout, and a send blocked through a copy of an endpoint is
 * woken with EPIPE the moment the endpoint is revoked, its copy gone. Each
 * step is a call of the kernel (KNEW, KCPY, KCAL, KRCV, KRPY, KSND, KRVK,
 * KIDN, KDEL) through the trap of the C library. The name sorts after the
 * other tests of NONOS itself, which a boot starts the runner at by index.
 * Elsewhere, as in the Linux baseline, there are no such calls and it
 * passes having checked nothing.
 */
#include <errno.h>
#include <pthread.h>
#include <stdint.h>
#include <string.h>
#include <sys/utsname.h>
#include <time.h>
#include "test.h"
#include "../../overlay/src/nonos/nonos.h"

#define NAME "nonos/user_rendezvous"
#define K_ENDPOINT 3
#define SLOTS 64
#define SECOND 1000000000L

static long k(const char t[4], long a, long b, long c, long d, long e)
{
	return __nonos_trap(NONOS_TAG(t[0], t[1], t[2], t[3]), a, b, c, d, e, 0);
}

static int empty(long slot)
{
	unsigned char b[11];
	return k("KIDN", slot, (long)b, 0, 0, 0) == -ENOENT;
}

static void nap(long ns)
{
	struct timespec t = { ns / SECOND, ns % SECOND };
	nanosleep(&t, 0);
}

static long ep, copy;
static volatile int about_to_send;
static long served, sent;

/* The server: take one call on `ep` and answer it "pong". */
static void *serve(void *arg)
{
	(void)arg;
	char buf[16];
	uint64_t info[2] = { 0, 0 };
	long n = k("KRCV", ep, (long)buf, sizeof buf, (long)info, 5 * SECOND);
	if (n != 4 || memcmp(buf, "ping", 4)) { served = n < 0 ? n : -1000; return 0; }
	served = k("KRPY", 0, (long)"pong", 4, 0, 0);
	return 0;
}

/* A sender through `copy` that no one receives from. */
static void *send_blocked(void *arg)
{
	(void)arg;
	about_to_send = 1;
	sent = k("KSND", copy, (long)"lost", 4, 0, 0);
	return 0;
}

#define CHECK(c, ...) do { if (!(c)) { t_error("FAIL " NAME ": " __VA_ARGS__); goto out; } } while (0)

int main(void)
{
	struct utsname u;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) return t_status;
	long free_[2];
	int found = 0;
	for (long s = SLOTS - 1; s > 0 && found < 2; s--)
		if (empty(s)) free_[found++] = s;
	if (found < 2) { t_error("FAIL " NAME ": only %d free slots\n", found); return t_status; }
	ep = free_[0];
	copy = free_[1];
	pthread_t t;
	char reply[16];
	uint64_t info[2] = { 0, 0 };

	CHECK(k("KNEW", K_ENDPOINT, ep, 0, 0, 0) == 0, "no endpoint made\n");
	CHECK(pthread_create(&t, 0, serve, 0) == 0, "no server thread\n");
	long r = k("KCAL", ep, (long)"ping", 4, (long)reply, sizeof reply);
	pthread_join(t, 0);
	CHECK(served == 0, "the server took the call with %ld\n", served);
	CHECK(r == 4 && !memcmp(reply, "pong", 4), "the call got %ld, not the reply \"pong\"\n", r);

	CHECK(k("KRCV", ep, (long)reply, sizeof reply, (long)info, SECOND / 100) == -ETIMEDOUT,
		"a receive with nothing to take did not time out\n");

	int tries = 0;
	do {
		CHECK(k("KCPY", ep, copy, 1, 0, 0) == 0, "no copy to send through\n");
		about_to_send = 0;
		sent = 1;
		CHECK(pthread_create(&t, 0, send_blocked, 0) == 0, "no sender thread\n");
		while (!about_to_send) nap(SECOND / 1000);
		nap(SECOND / 10);
		CHECK(k("KRVK", ep, 0, 0, 0, 0) == 0, "the revoke was refused\n");
		pthread_join(t, 0);
	} while (sent == -ENOENT && ++tries < 5);
	CHECK(sent == -EPIPE, "the blocked send ended with %ld, not EPIPE\n", sent);
	CHECK(empty(copy), "the copy outlived the revoke\n");
	CHECK(!empty(ep), "the revoke took its source\n");
out:
	k("KDEL", copy, 0, 0, 0, 0);
	k("KDEL", ep, 0, 0, 0, 0);
	return t_status;
}
