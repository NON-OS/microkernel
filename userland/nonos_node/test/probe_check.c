/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What a program sees on the probe C library, one line per call: a call
 * the NONOS C library works for is made (a thread, a pipe, anonymous
 * memory), a fixed answer is given (the user id), a refusal comes back with
 * its errno, and a call with no case is ENOSYS. run.sh compares the output
 * with probe_check.expected and looks for the names of the refused and
 * unanswered calls on stderr.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <netinet/in.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/un.h>
#include <unistd.h>

static void *thread(void *arg)
{
	*(int *)arg = 1;
	return 0;
}

static void say(const char *what, long r)
{
	printf("%s: %s\n", what, r == -1 ? strerror(errno) : "done");
}

int main(void)
{
	int ran = 0, fds[2];
	pthread_t t;
	struct sockaddr_un name = { AF_UNIX, "nonos-probe-check.sock" };
	pthread_create(&t, 0, thread, &ran);
	pthread_join(t, 0);
	printf("thread: %s\n", ran ? "done" : "not run");
	say("pipe", pipe(fds));
	printf("euid: %d\n", (int)geteuid());
	say("fork", fork());
	say("anonymous map", (long)mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0));
	say("file map", (long)mmap(0, 4096, PROT_READ, MAP_PRIVATE, fds[0], 0));
	say("writable and executable map",
	    (long)mmap(0, 4096, PROT_READ | PROT_WRITE | PROT_EXEC, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0));
	say("unix socket", socket(AF_UNIX, SOCK_STREAM, 0));
	say("unix bind", bind(socket(AF_UNIX, SOCK_STREAM, 0), (void *)&name, sizeof name));
	say("inet6 socket", socket(AF_INET6, SOCK_STREAM, 0));
	say("tcp socket", socket(AF_INET, SOCK_STREAM, IPPROTO_TCP));
	say("mptcp socket", socket(AF_INET, SOCK_STREAM, IPPROTO_MPTCP));
	say("no case (acct)", syscall(SYS_acct, 0));
	return 0;
}
