/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The table of swift-embedded-test, written by tools/nonos_swift/gen.py
 * into cases.c: for each run line of cases.txt its name, the entry point
 * of its module (the main of the test, renamed by the frontend flag
 * -entry-point-function-name) and its CHECK directives in the format of
 * check.h; for each skip line its name and reason.
 */
#ifndef NONOS_SWIFT_CASES_H
#define NONOS_SWIFT_CASES_H

struct swift_case {
	const char *name;
	int (*entry)(int, char **);
	const char *checks;
};
struct swift_skip {
	const char *name, *why;
};

extern const struct swift_case swift_cases[];
extern const struct swift_skip swift_skips[];
extern const int swift_n_cases, swift_n_skips;

#endif
