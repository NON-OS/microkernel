/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The two probe calls of nonos_dev_probe.h. Every argument is built on the
 * stack from immediates and never read from data, so the object holds no
 * relocation in either function: nonos-native-check --dev refuses one
 * that does, and any symbol past these two. Built with -fno-stack-protector,
 * so no guard is read, and -ffunction-sections.
 */
#include <stdint.h>

#include "nonos_dev_probe.h"
#include "../src/nonos/nonos.h"

#define MK_LOCAL_SIGN NONOS_TAG('M','L','S','G')
/* The tool form bit of the word MkProcSpawn reads
 * (src/syscall/microkernel/proc_spawn/form.rs). */
#define PROBE_TOOL_FORM (1u << 9)

/* The request of MkProcSpawn, as spawn.c lays it out. */
struct probe_request {
	uint64_t elf_ptr, cert_ptr, manifest_ptr, trailer_ptr, requested_caps, args_ptr;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, args_len, reserved;
};

long nonos_dev_probe_tool_form(void)
{
	/* "NOPE": four bytes, no ELF magic. */
	volatile uint32_t image = 0x45504f4eu;
	volatile char root = '/';
	/* Field by field through volatile: an initializer may be folded into a
	 * constant read from data, a relocation the check refuses. */
	volatile struct probe_request req;
	req.elf_ptr = (uintptr_t)&image;
	req.cert_ptr = 0;
	req.manifest_ptr = (uintptr_t)&root;
	req.trailer_ptr = 0;
	req.requested_caps = 0;
	req.args_ptr = 0;
	req.elf_len = 4;
	req.cert_len = 0;
	req.manifest_len = 1;
	req.trailer_len = 0;
	req.args_len = 0;
	req.reserved = PROBE_TOOL_FORM;
	return __nonos_trap(MK_PROC_SPAWN, (long)&req, 0, 0, 0, 0, 0);
}

long nonos_dev_probe_local_sign(void)
{
	volatile uint64_t image[8];
	for (int i = 0; i < 8; i++) image[i] = 0;
	return __nonos_trap(MK_LOCAL_SIGN, (long)image, sizeof image, 0, 0, 0, 0);
}
