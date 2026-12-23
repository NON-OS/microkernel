# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""cc-test (userland/nonos_llvm/cc/runner.c) built on the build machine for
test_runner.py and test_runner_ends.py: two steps of its own in place of
steps.c, one runner with a pack of one file and one with a pack that does
not read. A FAKE_ variable asks a step for one thing: FAIL fails step two,
MOVE moves the run away during step two, LINK links out/link to a directory
outside the run, DEEP makes a tree 40 levels deep under out. The two probe
calls of mark.c are stand-ins that answer -1 and -22, the EPERM and EINVAL
of the kernel, and count themselves in probe.calls of the working directory."""

import os
import struct
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CC_DIR = ROOT / "userland/nonos_llvm/cc"
STEPS = r"""#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include "cc.h"
#include "nonos_dev_probe.h"
const int cc_test_steps = 2;
const char *cc_test_step_name(int i) { return i ? "two" : "one"; }
static int deep(void)
{
	char p[256] = "out";
	for (int k = 0; k < 40; k++)
		if (strcat(p, "/d"), mkdir(p, 0700)) return -1;
	FILE *f = fopen(strcat(p, "/f"), "w");
	return f ? fclose(f) : -1;
}
static long probe(long answer)
{
	FILE *f = fopen("probe.calls", "a");
	return f && fputs("call\n", f) >= 0 && !fclose(f) ? answer : 0;
}
long nonos_dev_probe_tool_form(void) { return probe(-1); }
long nonos_dev_probe_local_sign(void) { return probe(-22); }
int cc_test_step(int i, char *why, size_t len)
{
	struct stat st;
	const char *move = getenv("FAKE_MOVE"), *link = getenv("FAKE_LINK");
	if (i && getenv("FAKE_FAIL")) return snprintf(why, len, "asked to fail"), CC_FAIL;
	if (stat("work/a.txt", &st) || stat("..", &st)) return snprintf(why, len, "no carried file"), CC_FAIL;
	if ((i && move && rename(getenv("CC_TEST_WORK"), move)) || (!i && link && symlink(link, "out/link"))
	    || (!i && getenv("FAKE_DEEP") && deep()))
		return snprintf(why, len, "the fake did not take"), CC_FAIL;
	return snprintf(why, len, "run mode %o", st.st_mode & 0777), CC_PASS;
}
"""


def pack(path, magic=b"NRTPACK1"):
    name, data = b"work/a.txt", b"carried\n"
    body = struct.pack("<I", len(name)) + name + struct.pack("<I", len(data)) + data
    path.write_bytes(magic + body + struct.pack("<I", 0))


def build(out, name, magic):
    pack(out / f"{name}.pack", magic)
    exe = out / name
    subprocess.run([os.environ.get("CC", "cc"), "-O1", "-Wall", "-Wextra", "-Werror",
                    "-I", str(CC_DIR), "-I", str(ROOT / "userland/nonos_ruby/suite"),
                    "-I", str(ROOT / "userland/nonos_musl/overlay/dev"),
                    f'-DCC_TEST_PACK="{out / (name + ".pack")}"', "-o", str(exe),
                    str(CC_DIR / "runner.c"), str(CC_DIR / "tree.c"), str(CC_DIR / "mark.c"), str(CC_DIR / "pack.c"), str(out / "steps.c")],
                   check=True, capture_output=True)
    return exe


class Harness:
    """The runners built once a test class; run_in starts one in `parent`,
    `preload` its LD_PRELOAD, and ends it after 60 seconds."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        out = Path(cls.tmp.name)
        (out / "steps.c").write_text(STEPS)
        cls.exe = build(out, "cc-test", b"NRTPACK1")
        cls.broken = build(out, "cc-test-broken", b"NRTPACK0")

    def run_in(self, parent, *args, work="run", preload=None, exe=None, **fake):
        env = {"PATH": os.environ.get("PATH", "")}
        if preload is not None:
            env["LD_PRELOAD"] = str(preload)
        if work is not None:
            env["CC_TEST_WORK"] = work
        env.update({f"FAKE_{k.upper()}": str(v) for k, v in fake.items()})
        ran = subprocess.run([str(exe or self.exe), *args], cwd=parent, env=env, capture_output=True, text=True,
                             timeout=60)
        return ran.returncode, ran.stdout
