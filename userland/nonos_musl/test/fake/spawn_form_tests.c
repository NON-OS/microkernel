/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The signed form of spawn_form.c, for the table of tests.c: refused
 * EINVAL with the stdio routes, it is asked once more without them, as a
 * kernel older than the routes takes it; refused EINVAL with no routes,
 * there is nothing to drop and it is not asked again. The tool form asked
 * with no routes keeps its bit. The kernel side is tool_form_fake.c.
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "tool_form_fake.h"
#include "../../overlay/src/nonos/spawn_nonos.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define SIGNED "/run/tool/signed"

/* MkProcSpawn asked for the signed program with routes, answered first
 * and then again; the pid or negative errno. */
static long send(uint32_t *routes, long first, long again)
{
	static const char *const ext[] = { ".nonos_id_cert.bin", ".elf", ".manifest.bin", ".zk_trailer.bin" };
	char path[64];
	for (int i = 0; i < 4; i++)
		if (snprintf(path, sizeof path, "%s%s", SIGNED, ext[i]), tool_put(path, 8)) return -1000;
	memset(&k, 0, sizeof k);
	k.on = 1, k.held = CEILING, k.root = -ERANGE, k.answer = first, k.again = again;
	long pid = __nonos_spawn_send(SIGNED, "/run", routes, "x", 1);
	k.on = 0;
	return pid;
}

int spawn_form_signed_resend(void)
{
	uint32_t routes = 0x12;
	long pid = send(&routes, -EINVAL, 600);
	CHECK(pid == 600 && k.spawns == 2 && k.words[0] == 0x12 && !k.words[1] && !routes,
	      "with routes: %ld after %ld requests, words %#x %#x", pid, k.spawns, k.words[0], k.words[1]);
	CHECK(k.cert_len == 8 && !k.asks, "the signed form: cert %u bytes, MkFileRoot asked %ld times", k.cert_len, k.asks);
	routes = 0;
	pid = send(&routes, -EINVAL, 600);
	CHECK(pid == -EINVAL && k.spawns == 1, "no routes: %ld after %ld requests", pid, k.spawns);
	routes = 0x12;
	pid = send(&routes, -EACCES, 600);
	CHECK(pid == -ENOEXEC && k.spawns == 1, "files that did not verify: %ld after %ld requests", pid, k.spawns);
	return 0;
}

/* The tool form asked with no routes still carries its bit: a word of 0
 * would ask the copy form. */
int spawn_form_tool_no_routes(void)
{
	uint32_t routes = 0;
	if (tool_put("/run/tool/cc.elf", 12)) return 1;
	memset(&k, 0, sizeof k);
	k.on = 1, k.held = CEILING, k.root = -ERANGE, k.answer = -EPERM;
	long pid = __nonos_spawn_send(CC, "/run/child/0", &routes, "x", 1);
	k.on = 0;
	CHECK(pid == -EPERM && k.spawns == 1 && k.reserved == TOOL_FORM && k.elf_len == 12,
	      "no routes: %ld after %ld requests, word %#x", pid, k.spawns, k.reserved);
	return 0;
}
