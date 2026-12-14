/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * cc-test mark: the two runs of the boot self-test (adr/0006, the probe
 * page). Each prints its name, makes one call of the development probe of
 * the C library ($NONOS_MUSL/dev/nonos_dev_probe.o, linked by cc-test
 * alone), then the answer. A tool the kernel starts holds neither bit the
 * call asks, so the kernel ends it at the call and no answer line follows.
 *
 *   cc-test mark form    MkProcSpawn with the tool form
 *   cc-test mark sign    MkLocalSign of 64 zero bytes, no tag written
 *
 * No run directory is made and nothing is unpacked: the mark comes before
 * the create of the run.
 */
#include <stdio.h>
#include <string.h>

#include "cc.h"
#include "nonos_dev_probe.h"

int cc_test_mark(FILE *records, int argc, char **argv)
{
	const char *what = argc == 3 ? argv[2] : "";
	long (*call)(void) = !strcmp(what, "form") ? nonos_dev_probe_tool_form
	                     : !strcmp(what, "sign") ? nonos_dev_probe_local_sign : 0;
	if (!call) {
		fprintf(records, "usage: cc-test mark form|sign\n");
		return 2;
	}
	fprintf(records, "MARK %s\n", what);
	fflush(records);
	long answer = call();
	fprintf(records, "MARK answer %ld\n", answer);
	fflush(records);
	return 0;
}
