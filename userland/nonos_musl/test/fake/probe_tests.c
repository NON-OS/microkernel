/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The development probe (overlay/dev/probe.c), run against a trap that
 * records each call: the tool form is one MkProcSpawn with bit 9 of the
 * reserved word, a four-byte image that is no ELF, the root "/" and
 * nothing else; MkLocalSign is 64 zero bytes, caps 0 and no output
 * buffer. Each answer is the one the trap gave. The request is read as
 * the kernel reads it (src/syscall/microkernel/proc_spawn), not through
 * the struct of probe.c.
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "../../overlay/dev/nonos_dev_probe.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define ANSWER (-1L)

struct kernel_request {
	uint64_t elf_ptr, cert_ptr, manifest_ptr, trailer_ptr, requested_caps, args_ptr;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, args_len, reserved;
};

static int calls;
static long number, arg[6];
static struct kernel_request req;
static unsigned char image[64], root[8];

/* The trap: what the kernel would copy in, copied while the call lasts. */
long __nonos_trap(long n, long a, long b, long c, long d, long e, long f)
{
	calls++, number = n;
	arg[0] = a, arg[1] = b, arg[2] = c, arg[3] = d, arg[4] = e, arg[5] = f;
	if (n == MK_PROC_SPAWN) {
		memcpy(&req, (const void *)a, sizeof req);
		if (req.elf_ptr && req.elf_len <= sizeof image) memcpy(image, (const void *)req.elf_ptr, req.elf_len);
		if (req.manifest_ptr && req.manifest_len <= sizeof root)
			memcpy(root, (const void *)req.manifest_ptr, req.manifest_len);
	} else if (n == NONOS_TAG('M','L','S','G') && b > 0 && (unsigned long)b <= sizeof image) {
		memcpy(image, (const void *)a, (size_t)b);
	}
	return ANSWER;
}

static void clear(void)
{
	calls = 0, number = 0;
	memset(arg, 0x5a, sizeof arg);
	memset(&req, 0x5a, sizeof req);
	memset(image, 0x5a, sizeof image);
	memset(root, 0x5a, sizeof root);
}

int probe_tool_form(void)
{
	clear();
	long r = nonos_dev_probe_tool_form();
	CHECK(calls == 1 && number == MK_PROC_SPAWN, "%d calls, the last %#lx, not one MkProcSpawn", calls, number);
	CHECK(r == ANSWER, "answered %ld, not the answer of the trap", r);
	CHECK(!arg[1] && !arg[2] && !arg[3] && !arg[4] && !arg[5], "an argument past the request is not 0");
	CHECK(req.reserved == 1u << 9, "reserved %#x, not the tool form bit alone", req.reserved);
	CHECK(req.elf_ptr && req.elf_len == 4, "an image of %u bytes", req.elf_len);
	CHECK(!memcmp(image, "NOPE", 4) && memcmp(image, "\x7f" "ELF", 4), "the image is not the four bytes NOPE");
	CHECK(req.manifest_ptr && req.manifest_len == 1 && root[0] == '/', "the root is not \"/\"");
	CHECK(!req.cert_ptr && !req.cert_len && !req.trailer_ptr && !req.trailer_len, "a certificate or a trailer");
	CHECK(!req.requested_caps && !req.args_ptr && !req.args_len, "caps %#llx or arguments asked",
	      (unsigned long long)req.requested_caps);
	return 0;
}

int probe_local_sign(void)
{
	static const unsigned char zero[64];
	clear();
	long r = nonos_dev_probe_local_sign();
	CHECK(calls == 1 && number == NONOS_TAG('M','L','S','G'), "%d calls, the last %#lx, not one MkLocalSign",
	      calls, number);
	CHECK(r == ANSWER, "answered %ld, not the answer of the trap", r);
	CHECK(arg[0] && arg[1] == 64 && !memcmp(image, zero, 64), "the image is not 64 zero bytes (%ld)", arg[1]);
	CHECK(!arg[2], "caps %#lx", arg[2]);
	CHECK(!arg[3] && !arg[4] && !arg[5], "an output buffer (%#lx, %ld) or a sixth argument", arg[3], arg[4]);
	return 0;
}

int main(int argc, char **argv)
{
	if (argc < 2) return 2;
	int r = !strcmp(argv[1], "probe_tool_form") ? probe_tool_form()
	      : !strcmp(argv[1], "probe_local_sign") ? probe_local_sign() : 2;
	printf("%s %s\n", r ? "FAIL" : "PASS", argv[1]);
	return r;
}
