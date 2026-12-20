/*
 * The end of a detached thread (overlay x86_64 __unmapself.s and the exit of
 * __nonos_clone_raw.s), run on this host. Its kernel calls trap to SIGSYS
 * (seccomp): the unmap turns the stack PROT_NONE, as a page the next thread
 * stack took, and the exit ends the child. A write to the stack after the
 * unmap faults, which is the crash of ruby-test: every Ruby thread is
 * detached, and the call that found the wake count pushed onto the page.
 */
#define _GNU_SOURCE
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/wait.h>
#include <ucontext.h>
#include <unistd.h>

#define MUMP 0x504d554d
#define MFTK 0x4b54464d
#define MEXT 0x5458454d
#define STACK (4 * 4096)

void __unmapself(void *base, size_t size);
void __nonos_call_on_stack(void *top, void (*fn)(void *), void *arg);

/* What the library around the two files gives them: the clear-tid word
 * (musl's __thread_list_lock), its wake count, the forget of the map and the
 * free of the thread table entry, which must come while the stack is there. */
volatile int *__nonos_clear_tid;
static volatile int list_lock = 1;
static unsigned count;
static char *stack;
static volatile int unmapped, woken, freed;

unsigned *__nonos_wake_slot(volatile int *uaddr) { return uaddr == &list_lock ? &count : 0; }
void __nonos_map_forget(uintptr_t addr, size_t len) { (void)addr; (void)len; }
void __nonos_thread_ended(void) { freed = !unmapped; }

static void on_sys(int sig, siginfo_t *si, void *p)
{
	(void)sig;
	greg_t *r = ((ucontext_t *)p)->uc_mcontext.gregs;
	if (si->si_syscall == MUMP) {
		if ((char *)r[REG_RDI] != stack || r[REG_RSI] != STACK) _exit(4);
		mprotect(stack, STACK, PROT_NONE);
		unmapped = 1;
	} else if (si->si_syscall == MFTK) {
		woken = (unsigned *)r[REG_RDI] == &count && count == 1 && !list_lock;
	} else if (si->si_syscall == MEXT) {
		_exit(!freed ? 8 : woken && r[REG_RDI] == 0 ? 0 : 3);
	}
	r[REG_RAX] = 0;
}

static void on_segv(int sig) { (void)sig; _exit(unmapped ? 2 : 5); }

static void leave(void *arg) { (void)arg; __unmapself(stack, STACK); }

static int child(void)
{
	static char alt[1 << 16];
	sigaltstack(&(stack_t){ .ss_sp = alt, .ss_size = sizeof alt }, 0);
	struct sigaction sa = { .sa_sigaction = on_sys, .sa_flags = SA_SIGINFO | SA_ONSTACK };
	sigaction(SIGSYS, &sa, 0);
	sa = (struct sigaction){ .sa_handler = on_segv, .sa_flags = SA_ONSTACK };
	sigaction(SIGSEGV, &sa, 0);
	sigaction(SIGBUS, &sa, 0);
	struct sock_filter f[] = {
		BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
		BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, MUMP, 3, 0),
		BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, MFTK, 2, 0),
		BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, MEXT, 1, 0),
		BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
		BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRAP),
	};
	struct sock_fprog prog = { sizeof f / sizeof f[0], f };
	if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) || prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog)) _exit(6);
	__nonos_clear_tid = &list_lock;
	__nonos_call_on_stack(stack + STACK, leave, 0);
	_exit(7);
}

int exit_stack_unmapped(void)
{
	stack = mmap(0, STACK, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
	if (stack == MAP_FAILED) return 1;
	pid_t pid = fork();
	if (!pid) child();
	int st = 0;
	waitpid(pid, &st, 0);
	static const char *why[] = { "", "", "the stack was written after its unmap",
		"the lock word was not cleared and woken", "the unmap was not of the stack",
		"a fault before the unmap", "seccomp refused", "the thread did not end",
		"the thread table entry was not freed before the unmap" };
	int code = WIFEXITED(st) ? WEXITSTATUS(st) : -1;
	if (code) printf("  %s (status %#x)\n", code > 0 && code < 9 ? why[code] : "killed", st);
	return code != 0;
}

int main(int argc, char **argv)
{
	if (argc == 2 && !strcmp(argv[1], "exit_stack_unmapped")) return exit_stack_unmapped();
	fprintf(stderr, "no test %s\n", argc > 1 ? argv[1] : "");
	return 2;
}
