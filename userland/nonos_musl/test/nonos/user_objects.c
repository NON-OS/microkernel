/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Capabilities as a program holds them: a notification made in a free slot
 * takes the bits signalled to it, a copy can only narrow its rights, a
 * badge goes on an endpoint once, a capability goes only with the grant
 * right and only to a receiver waiting, a handle out of range or empty is
 * refused, a revoke empties every copy at once and leaves the source, and
 * a slot used again starts with nothing pending. Each step is a call of the
 * kernel (KNEW, KSIG, KWAI, KCPY, KMNT, KIDN, KSND, KRVK, KDEL) through the
 * trap of the C library, so nothing stands between the test and its answer.
 * The name sorts after the other tests of NONOS itself, which a boot starts
 * the runner at by index (main-stack.steps). Elsewhere, as in the Linux
 * baseline, there are no such calls and it passes having checked nothing.
 */
#include <errno.h>
#include <stdint.h>
#include <string.h>
#include <sys/utsname.h>
#include "test.h"
#include "../../overlay/src/nonos/nonos.h"

#define NAME "nonos/user_objects"
#define K_ENDPOINT 3
#define K_NOTIFICATION 4
#define R_SIGNAL 1
#define R_WAIT 2
#define R_SEND 1
#define SLOTS 64

static long k(const char t[4], long a, long b, long c, long d)
{
	return __nonos_trap(NONOS_TAG(t[0], t[1], t[2], t[3]), a, b, c, d, 0, 0);
}

/* The kind, rights and badge of `slot`, or the refusal. */
static long identify(long slot, int *kind, unsigned *rights, uint64_t *badge)
{
	unsigned char b[11];
	long r = k("KIDN", slot, (long)b, 0, 0);
	if (r < 0) return r;
	*kind = b[0];
	*rights = b[1] | (unsigned)b[2] << 8;
	memcpy(badge, b + 3, 8);
	return 0;
}

/* The pending bits of notification `n`, taken without waiting. */
static long take(long n, uint64_t *bits)
{
	*bits = 0;
	return k("KWAI", n, 0, (long)bits, 0);
}

#define CHECK(c, ...) do { if (!(c)) { t_error("FAIL " NAME ": " __VA_ARGS__); return t_status; } } while (0)

int main(void)
{
	struct utsname u;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) return t_status;
	long free_[5];
	int found = 0, kind;
	unsigned rights;
	uint64_t badge, bits;
	for (long s = SLOTS - 1; s > 0 && found < 5; s--)
		if (identify(s, &kind, &rights, &badge) == -ENOENT) free_[found++] = s;
	CHECK(found == 5, "only %d free slots\n", found);
	long n = free_[0], copy = free_[1], ep = free_[2], minted = free_[3], spare = free_[4];

	CHECK(k("KNEW", K_NOTIFICATION, n, 0, 0) == 0, "no notification made\n");
	CHECK(identify(n, &kind, &rights, &badge) == 0 && kind == K_NOTIFICATION && rights == (R_SIGNAL | R_WAIT),
		"the new notification is kind %d rights %#x\n", kind, rights);
	CHECK(k("KSIG", n, 0x5, 0, 0) == 0 && take(n, &bits) >= 0 && bits == 0x5, "signalled 0x5, took %#llx\n",
		(unsigned long long)bits);

	CHECK(k("KCPY", n, copy, R_SIGNAL | R_WAIT | 0x8, 0) == -EPERM, "a copy widened its rights\n");
	CHECK(k("KCPY", n, copy, R_SIGNAL, 0) == 0, "no narrowed copy\n");
	CHECK(identify(copy, &kind, &rights, &badge) == 0 && rights == R_SIGNAL, "the copy holds rights %#x\n", rights);
	CHECK(k("KSIG", copy, 0x2, 0, 0) == 0 && take(n, &bits) >= 0 && bits == 0x2, "the copy did not reach its object\n");
	CHECK(take(copy, &bits) < 0, "a copy without the right to wait took bits\n");

	unsigned char out[11];
	CHECK(k("KIDN", 0, (long)out, 0, 0) == -EINVAL && k("KIDN", SLOTS, (long)out, 0, 0) == -EINVAL,
		"a handle out of range was not refused\n");
	CHECK(k("KNEW", K_ENDPOINT, n, 0, 0) == -EBUSY, "an occupied slot was made over\n");

	CHECK(k("KNEW", K_ENDPOINT, ep, 0, 0) == 0, "no endpoint made\n");
	CHECK(k("KMNT", ep, minted, R_SEND, 0x77) == 0 && identify(minted, &kind, &rights, &badge) == 0 && badge == 0x77,
		"the minted endpoint carries badge %#llx\n", (unsigned long long)badge);
	CHECK(k("KMNT", minted, spare, R_SEND, 0x78) == -EPERM, "a badge was set twice\n");
	CHECK(k("KSND", minted, (long)&bits, 0, n) == -EPERM, "a capability went through a copy without the grant right\n");
	CHECK(k("KSND", ep, (long)&bits, 0, n) == -EAGAIN, "a capability went with no receiver waiting\n");

	CHECK(k("KRVK", n, 0, 0, 0) == 0, "the revoke was refused\n");
	CHECK(identify(copy, &kind, &rights, &badge) == -ENOENT, "the copy outlived the revoke\n");
	CHECK(k("KSIG", copy, 0x1, 0, 0) < 0, "a signal went through a revoked copy\n");
	CHECK(identify(n, &kind, &rights, &badge) == 0, "the revoke took its source\n");

	CHECK(k("KDEL", n, 0, 0, 0) == 0 && k("KNEW", K_NOTIFICATION, n, 0, 0) == 0, "the slot was not used again\n");
	CHECK(take(n, &bits) == -EAGAIN, "a slot used again found bits %#llx pending\n", (unsigned long long)bits);

	k("KDEL", n, 0, 0, 0);
	k("KDEL", minted, 0, 0, 0);
	k("KDEL", ep, 0, 0, 0);
	return t_status;
}
