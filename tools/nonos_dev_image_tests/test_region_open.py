# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The runners of java-test, its Kotlin suite and r-test open their pack
under /toolchains with userland/test_region/region_open.h: an EAGAIN from a
region the kernel has not listed yet is waited out for REGION_WAIT_S, one
that lasts past it says the machine was booted without the NONOS-TOOLS
partition, never a bare "Resource temporarily unavailable"; every other
errno comes back at once. Compiled here by the C compiler of the build
machine against a stand-in for open and nanosleep."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "userland/test_region/region_open.h"

PROGRAM = r"""
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
static int busy, opens, sleeps, err;
static int fake_open(const char *p, int f, ...) { (void)p; (void)f; opens++;
	if (busy) { busy--; errno = EAGAIN; return -1; }
	if (err) { errno = err; return -1; } return 7; }
static int fake_sleep(const struct timespec *t, struct timespec *r) { (void)t; (void)r; sleeps++; return 0; }
#define open fake_open
#define nanosleep fake_sleep
#define REGION_WAIT_S 2
#include "region_open.h"
int main(int argc, char **argv) {
	busy = atoi(argv[1]); err = atoi(argv[2]);
	int fd = region_open("/toolchains/r-test/r-test.pack", 0);
	int e = errno;
	const char *why = fd < 0 ? region_why(e) : 0;
	printf("%d %d %d %d %s\n", fd, e == EAGAIN, opens, sleeps, why ? why : "-");
	return 0;
}
"""


def cc():
    return shutil.which("cc") or shutil.which("gcc") or shutil.which("clang")


@unittest.skipUnless(cc(), "no C compiler on this machine")
class RegionOpen(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()
        src = Path(cls.dir.name) / "t.c"
        src.write_text(PROGRAM)
        cls.exe = Path(cls.dir.name) / "t"
        subprocess.run([cc(), "-std=c11", "-D_POSIX_C_SOURCE=200809L", "-Wall", "-Werror",
                        "-I", str(HEADER.parent), str(src), "-o", str(cls.exe)], check=True)

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def run_with(self, busy, err=0):
        out = subprocess.run([str(self.exe), str(busy), str(err)], capture_output=True, text=True, check=True)
        fd, again, opens, sleeps, why = out.stdout.strip().split(" ", 4)
        return int(fd), again == "1", int(opens), int(sleeps), why

    def test_a_region_listed_within_the_wait_is_opened(self):
        fd, _, opens, sleeps, _ = self.run_with(busy=5)
        self.assertEqual((fd, opens, sleeps), (7, 6, 5))

    def test_a_region_that_never_answers_names_the_missing_partition(self):
        fd, again, opens, sleeps, why = self.run_with(busy=1000)
        self.assertEqual((fd, again), (-1, True))
        self.assertEqual((opens, sleeps), (9, 8), "REGION_WAIT_S of 2 is 8 waits of 250 ms")
        self.assertIn("booted without the NONOS-TOOLS partition", why)
        self.assertIn("in 2 s", why)

    def test_other_errnos_come_back_at_once_with_their_own_line(self):
        for err, words in ((2, "lays no NONOS-TOOLS region"), (5, "region on this disk was changed")):
            fd, _, opens, sleeps, why = self.run_with(busy=0, err=err)
            self.assertEqual((fd, opens, sleeps), (-1, 1, 0))
            self.assertIn(words, why)
        self.assertEqual(self.run_with(busy=0, err=13)[4], "-", "EACCES is no fault of the region")


class Wired(unittest.TestCase):
    def test_both_runners_open_and_explain_through_the_header(self):
        for rel in ("userland/nonos_java/suite/runner.c", "userland/nonos_r/suite/pack.h"):
            text = (ROOT / rel).read_text()
            with self.subTest(rel):
                self.assertIn('#include "../../test_region/region_open.h"', text)
                self.assertIn("region_open(path, O_RDONLY", text)
                self.assertIn("region_why(", text)
                self.assertNotIn(" = open(path", text)
        for nix in ("tools/nix/java-test.nix", "tools/nix/r-test.nix"):
            self.assertIn('"userland/test_region"', (ROOT / nix).read_text(), nix)


if __name__ == "__main__":
    unittest.main()
