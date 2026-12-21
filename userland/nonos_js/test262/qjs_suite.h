/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The suite of QuickJS-ng the test262 tool carries, as
 * tools/nonos_test262/embed.py writes it. Each array ends with a NUL byte
 * that `size` does not count.
 */
#ifndef NONOS_QJS_SUITE_H
#define NONOS_QJS_SUITE_H

struct suite_file {
	const char *path;
	const unsigned char *data;
	unsigned long size;
};

/* Ends with an entry whose path is null. */
extern const struct suite_file suite_files[];

#endif
