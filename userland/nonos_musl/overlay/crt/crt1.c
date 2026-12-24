/*
 * NONOS start code. The kernel enters _start (crt_arch.h) with nothing on
 * the stack: no argc, argv, environment or auxiliary vector. This builds the
 * block musl expects there from what NONOS does provide, then starts libc.
 *
 * Arguments come from MKAR as NUL-separated strings. A program started by
 * MkProcSpawn finds a start header first:
 *     "\x01nonos-start/1", "cwd=<path>", "env=K=V"..., "\x01", argv...
 * (the same header Rust std args/nonos.rs reads). Without the header every
 * string is an argument. The auxiliary vector carries the page size, 16
 * kernel-random bytes for AT_RANDOM, which seed the stack protector, and
 * the headers of the program (AT_PHDR, AT_PHENT, AT_PHNUM): musl finds the
 * thread-local storage template in them (PT_TLS), and without it every
 * thread TLS would start zeroed, its initial values and alignment lost.
 * It carries AT_HWCAP and AT_HWCAP2 from the header hwcap= and hwcap2=
 * words (start_hwcap.h), 0 without them. A header with no cwd= starts a
 * process in its file root, when it has one (start_root.h).
 */
#include <features.h>
#include <elf.h>
#include <stddef.h>
#include <string.h>
#include "libc.h"
#include "../src/nonos/nonos.h"

#define START "_start"

#include "crt_arch.h"

int main();
weak void _init();
weak void _fini();
int __libc_start_main(int (*)(), int, char **,
	void (*)(), void(*)(), void(*)());

hidden char __nonos_start_cwd[256];

#define ARGS_INLINE 4096
/* The kernel bounds an argv at 1024 words (ARGV_WORDS_MAX, argv_bound.rs),
 * header words among them: 1025 slots, with the terminator, never truncate
 * argv or the environment. A blob past ARGS_INLINE is read into pages. */
#define MAX_SLOTS 1025
#define HEADER "\x01nonos-start/1"

#include "start_args.h"
#include "start_hwcap.h"
#include "start_root.h"
static long block[2 * MAX_SLOTS + 24];

/* The ELF header of the program, which the linker names: a NONOS program is a
 * static PIE whose first loaded segment starts at the first byte of the file,
 * so the header and the program headers after it are in memory there. */
extern const Elf64_Ehdr __ehdr_start __attribute__((__weak__, __visibility__("hidden")));
static unsigned char at_random[16];

/* The thread pointer until musl sets its own (__init_tp). The kernel starts
 * the process with none, and code that runs before that may be built with
 * the stack protector, which reads its canary at %fs:0x28: a TLS template
 * larger than the builtin area of musl is mapped (SYS_mmap, through the library
 * own system calls) before the thread pointer is set. This gives such code
 * a canary to read; musl replaces it before main. */
static long early_tp[8] __attribute__((__aligned__(64)));

hidden void _start_c(long *unused)
{
	__nonos_trap(MK_SET_TLS, (long)early_tp, 0, 0, 0, 0, 0);
	long len, n = 0, at = 0;
	char *buf = fetch_args(&len);
	char *argv[MAX_SLOTS], *envp[MAX_SLOTS];
	long argc = 0, envc = 0;
	int in_header = 0, named_cwd = 0;
	unsigned long hwcap = 0, hwcap2 = 0;
	(void)unused;

	while (at < len) {
		char *s = buf + at;
		size_t l = strnlen(s, len - at);
		at += l + 1;
		if (n == 0 && l == sizeof HEADER - 1 && !memcmp(s, HEADER, l)) {
			in_header = 1;
		} else if (in_header) {
			if (l == 1 && s[0] == '\x01') in_header = 0;
			else if (!strncmp(s, "cwd=", 4)) {
				named_cwd = 1;
				if (l - 4 < sizeof __nonos_start_cwd) memcpy(__nonos_start_cwd, s + 4, l - 4 + 1);
			}
			else if (!strncmp(s, "env=", 4) && envc < MAX_SLOTS - 1)
				envp[envc++] = s + 4;
			else if (!strncmp(s, "hwcap=", 6)) hex_word(s + 6, l - 6, &hwcap);
			else if (!strncmp(s, "hwcap2=", 7)) hex_word(s + 7, l - 7, &hwcap2);
		} else if (argc < MAX_SLOTS - 1) {
			argv[argc++] = s;
		}
		n++;
	}

	/* The pid of the main thread is that of the process: the MGPD of a thread is its own. */
	__nonos_pid = __nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
	if (!named_cwd) start_root();
	__nonos_trap(CRYPTO_RANDOM, (long)at_random, sizeof at_random, 0, 0, 0, 0);

	long *p = block;
	*p++ = argc;
	for (long i = 0; i < argc; i++) *p++ = (long)argv[i];
	*p++ = 0;
	for (long i = 0; i < envc; i++) *p++ = (long)envp[i];
	*p++ = 0;
	*p++ = AT_PAGESZ; *p++ = 4096;
	*p++ = AT_RANDOM; *p++ = (long)at_random;
	*p++ = AT_SECURE; *p++ = 0;
	*p++ = AT_HWCAP;  *p++ = (long)hwcap;
	*p++ = AT_HWCAP2; *p++ = (long)hwcap2;
	if (&__ehdr_start) {
		*p++ = AT_PHDR;  *p++ = (long)((const char *)&__ehdr_start + __ehdr_start.e_phoff);
		*p++ = AT_PHENT; *p++ = __ehdr_start.e_phentsize;
		*p++ = AT_PHNUM; *p++ = __ehdr_start.e_phnum;
	}
	*p++ = AT_NULL;   *p++ = 0;

	__libc_start_main(main, block[0], (char **)(block + 1), _init, _fini, 0);
}
