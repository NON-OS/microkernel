/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * run.links, step L4 of the links of ADR 0006
 * (adr/0006-clang-lld-image-bound-links-tests.md): the links a rooted
 * tool makes and reads under the root of its run, and the ones the file
 * service refuses it. ld.lld reads out/libx.so, a link naming libx.so.1,
 * a linker script that names the object of the probe, so the probe exists
 * only if the link was read. A link out of the run, `../../..` or `/etc`,
 * is EPERM. A link the tool sets down in the root of a child is its own:
 * the tool reads it, and the probe, run in that child, gets EACCES. A link
 * the probe makes there is its own in turn: it reads it, and the tool gets
 * EACCES, tried while the probe lives, as the file service drops a link
 * soon after its maker ends (test/link_probe.c waits for done). The
 * refusals are rules of NONOS alone; the Linux reference (host set)
 * checks only that the same links work, each read through.
 * The step makes everything it reads, so `cc-test N` runs it alone.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#include "cc.h"

/* A file at path holding text, then a link at at naming name, if any; 0, or 1. */
static int laid(const char *path, const char *text, const char *name, const char *at, char *why, size_t len)
{
	int fd = open(path, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
	size_t n = strlen(text);
	int ok = fd >= 0 && write(fd, text, n) == (ssize_t)n, err = errno;
	if (fd >= 0 && close(fd) && ok) ok = 0, err = errno;
	if (!ok) return snprintf(why, len, "%s: %s", path, strerror(err)), CC_FAIL;
	if (name && symlink(name, at)) return snprintf(why, len, "link %s: %s", at, strerror(errno)), CC_FAIL;
	return CC_PASS;
}

/* path read through its link holds want; 0, or 1. */
static int reads(const char *path, const char *want, char *why, size_t len)
{
	char got[64] = { 0 };
	int fd = open(path, O_RDONLY | O_CLOEXEC);
	ssize_t n = fd < 0 ? -1 : read(fd, got, sizeof got - 1);
	int err = errno;
	if (fd >= 0) close(fd);
	if (n < 0) return snprintf(why, len, "read %s: %s", path, strerror(err)), CC_FAIL;
	return strcmp(got, want) ? (snprintf(why, len, "%s does not read as its target", path), CC_FAIL) : CC_PASS;
}

/* path, a link of another root, EACCES to the tool; 0, or 1. */
static int theirs(const char *path, char *why, size_t len)
{
	int fd = open(path, O_RDONLY | O_CLOEXEC);
	if (fd >= 0) return close(fd), snprintf(why, len, "%s of the child read by the tool", path), CC_FAIL;
	if (errno == EACCES) return CC_PASS;
	return snprintf(why, len, "read %s: %s, not EACCES", path, strerror(errno)), CC_FAIL;
}

/* A link at at naming target refused EPERM, never made; 0, or 1. */
static int refused(const char *target, const char *at, char *why, size_t len)
{
	if (!symlink(target, at)) return snprintf(why, len, "a link naming %s was made", target), CC_FAIL;
	if (errno == EPERM) return CC_PASS;
	return snprintf(why, len, "a link naming %s: %s, not EPERM", target, strerror(errno)), CC_FAIL;
}

/* path made within WAIT_MS, short of the wait of the probe; 0, or 1. */
enum { WAIT_MS = 120000, POLL_MS = 50 };
static int met(const char *path, char *why, size_t len)
{
	const struct timespec poll = { 0, POLL_MS * 1000000L };
	for (int ms = 0; ms < WAIT_MS; ms += POLL_MS) {
		if (!access(path, F_OK)) return CC_PASS;
		nanosleep(&poll, 0);
	}
	return snprintf(why, len, "no %s from the probe", path), CC_FAIL;
}

/* The probe compiled, and linked from out/libx.so alone; 0, or 1. */
static int probe(const char *clang, int host, char *why, size_t len)
{
	const char *tgt = host ? "-fPIE" : "--target=x86_64-nonos-user";
	const char *cc[] = { tgt, "-O2", "-c", "work/link_probe.c", "-o", "out/link_probe.o" };
	const char *ld[] = { tgt, "out/libx.so", "-o", "out/link_probe", "-static-pie", "-lm" };
	if (cc_test_drive(clang, 6, cc, why, len)) return CC_FAIL;
	if (laid("out/libx.so.1", "INPUT(out/link_probe.o)\n", "libx.so.1", "out/libx.so", why, len)) return CC_FAIL;
	return cc_test_drive(clang, host ? 6 : 4, ld, why, len);
}

/* A link of the tool in <run>/child/<k>, then one of the probe there, each tried by both. */
static int child(int k, int host, char *why, size_t len)
{
	static const char *const none[] = { 0 };
	static const char *const argv[] = { "out/link_probe", "l", "m", 0 };
	static char out[CC_OUT_MAX];
	char dir[CC_PATH_MAX], x[CC_PATH_MAX], l[CC_PATH_MAX], m[CC_PATH_MAX], at[CC_PATH_MAX], gone[256];
	size_t have = 0;
	pid_t pid;
	int fd;
	const char *want = host ? "x\nx\n" : "EACCES\nx\n";
	if (cc_test_child(k, none, dir, why, len)) return CC_FAIL;
	if (snprintf(x, sizeof x, "%s/x", dir) >= (int)sizeof x || snprintf(l, sizeof l, "%s/l", dir) >= (int)sizeof l ||
	    snprintf(m, sizeof m, "%s/m", dir) >= (int)sizeof m || snprintf(at, sizeof at, "%s/ready", dir) >= (int)sizeof at)
		return snprintf(why, len, "%s: name too long", dir), CC_FAIL;
	if (laid(x, "x\n", "x", l, why, len) || reads(l, "x\n", why, len)) return CC_FAIL;
	if (cc_test_start(argv, dir, &pid, &fd, why, len)) return CC_FAIL;
	int bad = met(at, why, len) || (host ? reads(m, "x\n", why, len) : theirs(m, why, len));
	memcpy(at + strlen(at) - 5, "done", 5);
	int fin = laid(at, "", 0, 0, gone, sizeof gone);
	if (cc_test_end(pid, fd, argv[0], out, &have, bad ? gone : why, bad ? sizeof gone : len) || bad) return CC_FAIL;
	if (fin) return snprintf(why, len, "%s", gone), CC_FAIL;
	if (have != strlen(want) || memcmp(out, want, have))
		return snprintf(why, len, "the probe in the child read %.*s", (int)(have > 32 ? 32 : have), out), CC_FAIL;
	return CC_PASS;
}

int cc_test_links(const char *clang, int k, int host, char *why, size_t len)
{
	if (laid("out/x", "x\n", "x", "out/l", why, len) || reads("out/l", "x\n", why, len)) return CC_FAIL;
	if (!host && (refused("../../..", "out/up", why, len) || refused("/etc", "out/etc", why, len))) return CC_FAIL;
	return probe(clang, host, why, len) || child(k, host, why, len) ? CC_FAIL : CC_PASS;
}
