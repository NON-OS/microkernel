# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""run.links of cc-test (userland/nonos_llvm/cc/links.c) built on the build
machine for test_links.py against a model of the rules of NONOS: open,
symlink and fopen of the step and its probe go through the model below,
whose verdicts are those of the file service for a rooted tool and its
child. A fake driver hands the step the probe, built here."""

import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CC_DIR = ROOT / "userland/nonos_llvm/cc"
MODEL = r"""#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static int ends(const char *s, const char *tail)
{
	size_t n = strlen(s), t = strlen(tail);
	return n >= t && !strcmp(s + n - t, tail);
}
int fake_symlink(const char *target, const char *at)
{
	if (!strcmp(target, "../../..") || !strcmp(target, "/etc")) return errno = EPERM, -1;
	return symlink(target, at);
}
int fake_open(const char *path, int flags, ...)
{
	char ended[4096];
	if (ends(path, "/m") && !getenv("FAKE_STAMP")) {
		snprintf(ended, sizeof ended, "%.*sended", (int)(strlen(path) - 1), path);
		return errno = access(ended, F_OK) ? EACCES : ENOENT, -1;
	}
	return open(path, flags, 0600);
}
FILE *fake_fopen(const char *path, const char *mode)
{
	if (!strcmp(path, "l")) return errno = EACCES, NULL;
	return fopen(path, mode);
}
"""
# Linked into the probe alone: its end, in its own directory.
REAPER = r"""#include <stdio.h>
#include <stdlib.h>
static void ended(void)
{
	FILE *f = fopen("ended", "w");
	if (f) fclose(f);
}
__attribute__((constructor)) static void reaper(void)
{
	atexit(ended);
}
"""
DRIVE = r"""#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "cc.h"
int cc_test_drive(const char *clang, int argc, const char *const *args, char *why, size_t len)
{
	char cmd[8192];
	(void)clang;
	for (int i = 0; i + 1 < argc; i++)
		if (!strcmp(args[i], "-o") && !strcmp(args[i + 1], "out/link_probe")) {
			snprintf(cmd, sizeof cmd, "cp '%s' out/link_probe", getenv("PROBE"));
			if (system(cmd)) return snprintf(why, len, "no probe"), CC_FAIL;
		}
	return CC_PASS;
}
int main(int argc, char **argv)
{
	(void)argv;
	char why[512] = "";
	int rc = cc_test_links("clang", 9, argc > 1, why, sizeof why);
	printf("%s %s\n", rc ? "FAIL" : "PASS", why);
	return rc;
}
"""


def build(out):
    """links and links-host with probe and probe-host, built in out."""
    for name, text in (("model.c", MODEL), ("drive.c", DRIVE), ("reaper.c", REAPER)):
        (out / name).write_text(text)
    cc = [os.environ.get("CC", "cc"), "-O1", "-Wall", "-Wextra", "-Werror", "-I", str(CC_DIR)]
    # The names change once the headers are read: a build that hardens open,
    # or that calls open64 for it, declares it there past any earlier macro.
    fake = ["-include", str(out / "fake.h")]
    (out / "fake.h").write_text("#include <fcntl.h>\n#include <stdio.h>\n#include <unistd.h>\n"
                                "int fake_open(const char *, int, ...);\n"
                                "int fake_symlink(const char *, const char *);\n"
                                "FILE *fake_fopen(const char *, const char *);\n"
                                "#define open fake_open\n#define symlink fake_symlink\n#define fopen fake_fopen\n")
    probe = str(ROOT / "userland/nonos_llvm/test/link_probe.c")
    subprocess.run([*cc, "-c", "-o", str(out / "model.o"), str(out / "model.c")], check=True)
    subprocess.run([*cc, *fake, "-o", str(out / "probe"), probe, str(out / "model.o"), str(out / "reaper.c")],
                   check=True)
    subprocess.run([*cc, "-o", str(out / "probe-host"), probe], check=True)
    steps = [str(CC_DIR / f) for f in ("steps_run.c", "child.c")]
    subprocess.run([*cc, *fake, "-c", "-o", str(out / "links.o"), str(CC_DIR / "links.c")], check=True)
    subprocess.run([*cc, "-o", str(out / "links"), str(out / "links.o"), *steps, str(out / "drive.c"),
                    str(out / "model.o")], check=True)
    subprocess.run([*cc, "-o", str(out / "links-host"), str(CC_DIR / "links.c"), *steps, str(out / "drive.c")],
                   check=True)
    return out
