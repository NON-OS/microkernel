/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The root of a rooted process and the prefixes of a path at or above it,
 * for realpath (src/misc/realpath.c), which asks no readlink of those. The
 * root gate of vfs_pool refuses any look above the root of its caller with
 * EACCES (capsule_vfs server/fs_gate.rs refusal, fs_gate/rooted.rs inside),
 * so the readlink of musl at "/tmp" failed every path inside a root. To that
 * process such a prefix is a folder: the gate serves its paths by their text
 * below the root, and no link above the root can be read. The store keeps
 * an unrooted link strictly below /tmp outside the tool trees (link_place),
 * and a rooted one strictly below the root of its maker (rooted_place).
 *
 * Below the root a READLINK is EACCES for a link the caller may not use
 * (capsule_vfs server/link_rules.rs refused_use), which only its unrooted
 * maker or a caller rooted at its stamp may, so realpath answers that with
 * a stat that does not follow: a link, or a refused stat, is the error.
 */
#include <stddef.h>
#include <string.h>
#include "nonos.h"

#define CAP_IPC (1UL << 3)

/* The root, asked as the crt asks it (crt/start_root.h) into root, which
 * holds cap bytes: its length, or 0 for no root, "/" or any failure. */
hidden size_t __nonos_file_root(char *root, size_t cap)
{
	if (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_IPC, 0, 0, 0, 0) != 1) return 0;
	long n = __nonos_trap(MK_FILE_ROOT, __nonos_pid, (long)root, cap - 1, 0, 0, 0);
	if (n <= 1 || n > (long)cap - 1 || root[0] != '/') return 0;
	root[n] = 0;
	return n;
}

/* Whether the absolute prefix p[0..q), a trailing slash aside, is the root
 * of rl bytes or a folder above it, by whole names. */
hidden int __nonos_root_holds(const char *p, size_t q, const char *root, size_t rl)
{
	if (q > 1 && p[q - 1] == '/') q--;
	if (!rl || !q || p[0] != '/' || q > rl || memcmp(p, root, q)) return 0;
	return q == 1 || q == rl || root[q] == '/';
}
