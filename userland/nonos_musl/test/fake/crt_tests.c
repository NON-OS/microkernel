/*
 * Tests of the start code (overlay/crt/crt1.c) against a fake kernel
 * MKAR (fake.h): C1-C3, argument counts and vectors past what MKAR
 * hands back. crt1.c is built with its
 * hand-off to libc renamed to fake_libc_start_main, which records what it
 * was given. Each test runs in its own process; AddressSanitizer ends one
 * that reads or writes outside a buffer, which is a failure.
 *
 *     crt_tests NAME     exit 0 is a pass
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <elf.h>
#include <sys/auxv.h>
#include "fake.h"

void _start_c(long *p);

int got_argc;
char **got_argv;

int fake_libc_start_main(int (*m)(), int argc, char **argv, void (*i)(), void (*f)(), void (*l)())
{
	(void)m; (void)i; (void)f; (void)l;
	got_argc = argc;
	got_argv = argv;
	return 0;
}

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

/* C1: the arguments grow between the size query and the copy, so MKAR
 * copies nothing and returns the larger size: the program runs with no
 * arguments rather than parse a buffer the kernel never wrote. */
static int c1_args_grew(void)
{
	static const unsigned char blob[] = "prog\0arg";
	fake_args(blob, sizeof blob - 1, 6000);
	_start_c(0);
	CHECK(got_argc == 0, "argc %d from a buffer the kernel did not write", got_argc);
	return 0;
}

/* C2: an argument of ARGS_INLINE bytes, one past what the inline buffer
 * holds with its NUL, with no NUL after it (the blob has none after its
 * last string): read through the pages of start_args.h. */
static int c2_full_argv(void)
{
	static unsigned char blob[4096];
	memset(blob, 'x', sizeof blob);
	fake_args(blob, sizeof blob, 0);
	_start_c(0);
	CHECK(got_argc == 1, "argc %d", got_argc);
	CHECK(strlen(got_argv[0]) == 4096, "argv[0] is %zu bytes", strlen(got_argv[0]));
	return 0;
}

/* C3: 1024 one-byte arguments, the most words the kernel allows
 * (ARGV_WORDS_MAX): none may be dropped. */
static int c3_many_args(void)
{
	static unsigned char blob[2047];
	for (int i = 0; i < 1024; i++) {
		blob[2 * i] = 'a';
		if (i < 1023) blob[2 * i + 1] = 0;
	}
	fake_args(blob, sizeof blob, 0);
	_start_c(0);
	CHECK(got_argc == 1024, "argc %d of 1024", got_argc);
	CHECK(!strcmp(got_argv[1023], "a") && !got_argv[1024], "the last argument and the end");
	return 0;
}

/* The auxiliary vector names the headers of the program, so musl finds its
 * thread-local storage template (PT_TLS): the same headers the host kernel
 * names for this test program, which crt1.c is linked into. */
static int c4_program_headers(void)
{
	static const unsigned char blob[] = "prog";
	fake_args(blob, sizeof blob - 1, 0);
	_start_c(0);
	CHECK(got_argc == 1, "argc %d", got_argc);
	char **e = got_argv + got_argc + 1;
	while (*e) e++;
	unsigned long phdr = 0, phnum = 0, phent = 0;
	for (unsigned long *a = (unsigned long *)(e + 1); a[0] != AT_NULL; a += 2) {
		if (a[0] == AT_PHDR) phdr = a[1];
		if (a[0] == AT_PHNUM) phnum = a[1];
		if (a[0] == AT_PHENT) phent = a[1];
	}
	CHECK(phdr && phdr == getauxval(AT_PHDR), "AT_PHDR is %#lx, the program's headers are at %#lx", phdr,
	      getauxval(AT_PHDR));
	CHECK(phnum == getauxval(AT_PHNUM) && phent == sizeof(Elf64_Phdr), "AT_PHNUM %lu, AT_PHENT %lu", phnum, phent);
	return 0;
}

int c5_hwcap(void), c10_full_blob(void);
int c6_rooted_start(void), c7_cwd_wins(void), c8_no_ipc_no_ask(void), c9_root_failure(void);
int r1_file_root(void), r2_root_holds(void);

static const struct { const char *name; int (*fn)(void); } tests[] = {
	{ "c1_args_grew", c1_args_grew },
	{ "c2_full_argv", c2_full_argv },
	{ "c3_many_args", c3_many_args }, { "c10_full_blob", c10_full_blob },
	{ "c4_program_headers", c4_program_headers },
	{ "c5_hwcap", c5_hwcap },
	{ "c6_rooted_start", c6_rooted_start },
	{ "c7_cwd_wins", c7_cwd_wins },
	{ "c8_no_ipc_no_ask", c8_no_ipc_no_ask },
	{ "c9_root_failure", c9_root_failure },
	{ "r1_file_root", r1_file_root }, { "r2_root_holds", r2_root_holds },
	{ 0, 0 },
};

int main(int argc, char **argv)
{
	for (int i = 0; tests[i].name; i++) {
		if (argc < 2 || strcmp(argv[1], tests[i].name)) continue;
		int r = tests[i].fn();
		printf("%s %s\n", r ? "FAIL" : "PASS", tests[i].name);
		return r;
	}
	return 2;
}
