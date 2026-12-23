/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The STAT refusal of a rooted process (fake_stat_root.h), as the root gate
 * of capsule_vfs refuses it (fs_gate.rs refusal, fs_gate/rooted.rs inside):
 * a path that is not the root or below it is EACCES, whether it exists or
 * not, so the answer tells nothing of the folders above the root.
 */
#include <string.h>
#include "fake.h"
#include "fake_stat_root.h"

const char *fake_stat_root;
long fake_stat_above;

int fake_stat_refused(const char *path)
{
	if (!fake_stat_root) return 0;
	size_t rl = strlen(fake_stat_root);
	if (!strncmp(path, fake_stat_root, rl) && (!path[rl] || path[rl] == '/')) return 0;
	fake_stat_above++;
	return 1;
}
