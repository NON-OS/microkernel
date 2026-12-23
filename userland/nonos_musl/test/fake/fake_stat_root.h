/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A rooted process for the STAT of fake.c (fake_stat_root.c). While
 * fake_stat_root names a root, a STAT of any path outside it is refused
 * EACCES and counted in fake_stat_above; 0, as fake_reset leaves it, is an
 * unrooted process, which every STAT reaches.
 */
#ifndef FAKE_STAT_ROOT_H
#define FAKE_STAT_ROOT_H

extern const char *fake_stat_root;
extern long fake_stat_above;
int fake_stat_refused(const char *path);

#endif
