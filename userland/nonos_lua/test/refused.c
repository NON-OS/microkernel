/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A program that asks three things Linux gives and the NONOS C library
 * refuses: the CPU clock of another process (its parent), a shared
 * mapping of a file (this program) and mremap. test/host.sh runs it plain, where each
 * is answered, and under the call probe, where each must come back with
 * the errno of the C library: the proof that the probe holds a program to
 * the refusals of test/rules.h.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>

static void say(const char *what, int failed)
{
	const char *how = !failed ? "answered" : errno == EINVAL ? "EINVAL"
		: errno == ENODEV ? "ENODEV" : errno == ENOSYS ? "ENOSYS" : "another errno";
	printf("%s %s\n", what, how);
}

int main(int argc, char **argv)
{
	struct timespec ts;
	clockid_t by_pid;
	int fd = argc > 0 ? open(argv[0], O_RDONLY) : -1;
	void *anon = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
	if (fd < 0 || anon == MAP_FAILED || clock_getcpuclockid(getppid(), &by_pid)) return 2;
	say("clock by pid", clock_gettime(by_pid, &ts));
	say("file mapping", mmap(0, 4096, PROT_READ, MAP_SHARED, fd, 0) == MAP_FAILED);
	say("mremap", mremap(anon, 4096, 8192, MREMAP_MAYMOVE) == MAP_FAILED);
	return 0;
}
