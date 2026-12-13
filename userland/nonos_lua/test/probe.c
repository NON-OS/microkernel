/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The call probe: probe LOG PROGRAM [ARGS]. PROGRAM runs on this Linux
 * host with every Linux call it makes looked at before the kernel takes
 * it. A call the NONOS C library refuses (rules.h) is not made and returns
 * the errno the library gives, and LOG gets a line `refused NUMBER ERRNO`.
 * A call it has no case for is not made and returns ENOSYS, and LOG gets
 * a line `unanswered NUMBER`. Any other call goes through. The first
 * execve is the probe starting PROGRAM and is let through. x86_64 only.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <sys/ptrace.h>
#include <sys/syscall.h>
#include <sys/user.h>
#include <sys/wait.h>
#include <unistd.h>
/* After sys/ptrace.h, whose names it then leaves alone. */
#include <linux/ptrace.h>

#include "answered.h"
#include "rules.h"

/* The threads with a refused call under way, and the errno each gets. */
static struct { pid_t pid; int err; } owed[64];

/* The call about to be made is not made: no call has number -1. The
 * kernel answers ENOSYS itself, and the stop that ends the call puts the
 * errno of the refusal in its place (answer). 0 once that is set up. */
static int refuse(pid_t pid, int err)
{
	struct user_regs_struct regs;
	for (unsigned i = 0; i < sizeof owed / sizeof *owed; i++) {
		if (owed[i].pid) continue;
		if (ptrace(PTRACE_GETREGS, pid, 0, &regs)) return -1;
		regs.orig_rax = (unsigned long long)-1;
		if (ptrace(PTRACE_SETREGS, pid, 0, &regs)) return -1;
		owed[i].pid = pid;
		owed[i].err = err;
		return 0;
	}
	return -1;
}

static void answer(pid_t pid)
{
	struct user_regs_struct regs;
	for (unsigned i = 0; i < sizeof owed / sizeof *owed; i++) {
		if (owed[i].pid != pid) continue;
		owed[i].pid = 0;
		if (ptrace(PTRACE_GETREGS, pid, 0, &regs)) return;
		regs.rax = (unsigned long long)-(long long)owed[i].err;
		ptrace(PTRACE_SETREGS, pid, 0, &regs);
	}
}

int main(int argc, char **argv)
{
	if (argc < 3) {
		fprintf(stderr, "usage: probe LOG PROGRAM [ARGS]\n");
		return 2;
	}
	FILE *log = fopen(argv[1], "w");
	if (!log) {
		perror(argv[1]);
		return 2;
	}
	pid_t root = fork();
	if (root < 0) return 2;
	if (root == 0) {
		ptrace(PTRACE_TRACEME, 0, 0, 0);
		raise(SIGSTOP);
		execv(argv[2], argv + 2);
		perror(argv[2]);
		_exit(127);
	}
	int status, started = 0, code = 2;
	if (waitpid(root, &status, 0) != root || !WIFSTOPPED(status)) return 2;
	ptrace(PTRACE_SETOPTIONS, root, 0, PTRACE_O_TRACESYSGOOD | PTRACE_O_EXITKILL | PTRACE_O_TRACEFORK
		| PTRACE_O_TRACEVFORK | PTRACE_O_TRACECLONE | PTRACE_O_TRACEEXEC);
	ptrace(PTRACE_SYSCALL, root, 0, 0);
	for (;;) {
		pid_t pid = waitpid(-1, &status, __WALL);
		if (pid < 0) break;
		if (WIFEXITED(status) || WIFSIGNALED(status)) {
			if (pid == root) code = WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
			continue;
		}
		long deliver = 0;
		if (WSTOPSIG(status) == (SIGTRAP | 0x80)) {
			struct ptrace_syscall_info info;
			long got = ptrace(PTRACE_GET_SYSCALL_INFO, pid, sizeof info, &info);
			if (got > 0 && info.op == PTRACE_SYSCALL_INFO_EXIT) answer(pid);
			if (got > 0 && info.op == PTRACE_SYSCALL_INFO_ENTRY) {
				long n = (long)info.entry.nr;
				const char *name = 0;
				int err = started || n != SYS_execve ? verdict(pid, n, info.entry.args, &name) : 0;
				if (n == SYS_execve) started = 1;
				if (err) {
					if (name) fprintf(log, "refused %ld %s\n", n, name);
					else fprintf(log, "unanswered %ld\n", n);
					fflush(log);
					if (refuse(pid, err)) {
						fprintf(stderr, "probe: call %ld could not be refused\n", n);
						return 2;
					}
				}
			}
		} else if (status >> 16 == 0 && WSTOPSIG(status) != SIGTRAP) {
			/* A signal of the program itself: handed on. A new child stops
			 * with SIGSTOP once, which is the tracing and is not. */
			deliver = WSTOPSIG(status) == SIGSTOP ? 0 : WSTOPSIG(status);
		}
		ptrace(PTRACE_SYSCALL, pid, 0, deliver);
	}
	fclose(log);
	return code;
}
