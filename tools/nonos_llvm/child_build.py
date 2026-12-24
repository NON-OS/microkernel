# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""cc-test (userland/nonos_llvm/cc) with its own steps.c, steps_run.c and
child.c, built on the build machine for test_child.py: a fake driver and
ELF check stand in for clang, ld.lld and elf.c, a mark that only
refuses for mark.c, whose probes exist on NONOS alone, and two steps that
pass for sqlite.c, which host.sh runs. A link writes, in place of
the program, a shell script that prints where it runs (child/<k>), what
that directory holds, and what the step hands it: a line appended to a
database under out/ and counted, or the file of a .read. run.links passes
as the sqlite steps do (links.c, booted alone). FAKE_TAKEN makes
<run>/child/7 before the step that runs there."""

import os
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CC_DIR = ROOT / "userland/nonos_llvm/cc"
DRIVE = r"""#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include "cc.h"
static const char *program =
	"#!/bin/sh\n"
	"d=$(pwd); echo \"${d#\"${d%/*/*}/\"}\"; ls -A\n"
	"case \"$1\" in out/*) echo row >> \"$1\"; wc -l < \"$1\";; esac\n"
	"case \"$2\" in '.read '*) cat \"${2#.read }\";; ?*) echo \"$2\";; esac\n";
int cc_test_drive(const char *clang, int argc, const char *const *args, char *why, size_t len)
{
	const char *out = 0;
	int link = 1;
	(void)clang;
	for (int i = 0; i < argc; i++) {
		if (!strcmp(args[i], "-c")) link = 0;
		if (!strcmp(args[i], "-o") && i + 1 < argc) out = args[i + 1];
	}
	FILE *f = out ? fopen(out, "w") : 0;
	if (!f || fputs(link ? program : "", f) < 0 || fclose(f) || chmod(out, 0755))
		return snprintf(why, len, "no %s", out ? out : "output"), CC_FAIL;
	if (link && getenv("FAKE_TAKEN") && mkdir("../child", 0700) + mkdir("../child/7", 0700))
		return snprintf(why, len, "child/7 not taken"), CC_FAIL;
	return CC_PASS;
}
int cc_test_elf(const char *path, int ifunc, long *relocs, char *why, size_t len)
{
	(void)path, (void)ifunc, (void)why, (void)len;
	*relocs = 0;
	return CC_PASS;
}
int cc_test_mark(FILE *records, int argc, char **argv)
{
	(void)records, (void)argc, (void)argv;
	return 2;
}
int cc_test_sqlite_build(const char *clang, int host, char *why, size_t len)
{
	(void)clang, (void)host, (void)why, (void)len;
	return CC_PASS;
}
int cc_test_sqlite_tests(int k, char *why, size_t len)
{
	(void)k, (void)why, (void)len;
	return CC_PASS;
}
int cc_test_links(const char *clang, int k, int host, char *why, size_t len)
{
	(void)clang, (void)k, (void)host, (void)why, (void)len;
	return CC_PASS;
}
"""
FILES = {
    "work/hello.expected": "child/7\nout\n",
    "work/memory.expected": "child/8\nout\nwork\nselect 1;\n",
    "work/file.expected": "child/9\nout\nwork\n1\nselect 1;\nchild/9\nout\nwork\n2\nSELECT count(*), max(name) FROM t;\n",
    "work/test.sql": "select 1;\n",
}


def pack(path, files):
    body = b""
    for name, data in files.items():
        name, data = name.encode(), data.encode()
        body += struct.pack("<I", len(name)) + name + struct.pack("<I", len(data)) + data
    path.write_bytes(b"NRTPACK1" + body + struct.pack("<I", 0))


def build(out, name, files):
    pack(out / f"{name}.pack", files)
    exe = out / name
    srcs = [CC_DIR / f for f in ("runner.c", "tree.c", "pack.c", "steps.c", "steps_run.c", "child.c")]
    subprocess.run([os.environ.get("CC", "cc"), "-O1", "-Wall", "-Wextra", "-Werror",
                    "-I", str(CC_DIR), "-I", str(ROOT / "userland/nonos_ruby/suite"),
                    f'-DCC_TEST_PACK="{out / (name + ".pack")}"', "-o", str(exe),
                    *map(str, srcs), str(out / "drive.c")], check=True, capture_output=True)
    return exe
