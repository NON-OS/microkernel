/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The suite the lua-test runner carries: every file of the pinned Lua test
 * suite, the driver and the case list, as tools/nonos_lua/embed.py writes
 * them. Each array ends with a NUL byte that `size` does not count.
 */
#ifndef NONOS_LUA_SUITE_H
#define NONOS_LUA_SUITE_H

struct suite_file {
	const char *name;
	const unsigned char *data;
	unsigned long size;
};

/* Ends with an entry whose name is null. */
extern const struct suite_file suite_files[];

#endif
