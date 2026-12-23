# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The host make runs on: a machine the flake does not build for is told so
before any target starts, in the words that fit it, while the goals that build
nothing still run. Every other host is a stand-in: HOST on the command line,
or a uname and a sysctl on PATH."""

import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
WORK = "the work starts"


def make(*args, path=None):
    env = dict(os.environ)
    env.pop("NONOS_IN_FLAKE", None)
    if path is not None:
        env["PATH"] = path + os.pathsep + env["PATH"]
    return subprocess.run(["make", "--no-print-directory", f"NIX=echo {WORK}", *args], cwd=ROOT, env=env,
                          capture_output=True, text=True, timeout=60)


class StandIns(unittest.TestCase):
    def setUp(self):
        self.bin = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.bin)

    def program(self, name, body):
        path = os.path.join(self.bin, name)
        with open(path, "w") as f:
            f.write("#!/bin/sh\n" + body + "\n")
        os.chmod(path, 0o755)


@unittest.skipUnless(shutil.which("make"), "the host is asked by make")
class Hosts(StandIns):
    def test_each_supported_host_goes_on(self):
        for host in ("Linux-x86_64", "Linux-aarch64", "Darwin-arm64"):
            self.assertIn(WORK, make("shell", f"HOST={host}").stdout, host)

    def test_any_other_host_is_told_what_to_use_before_any_work(self):
        for host, say in (("Darwin-x86_64", "Intel Mac"), ("MINGW64_NT-10.0-x86_64", "WSL2 distribution"),
                          ("CYGWIN_NT-10.0-x86_64", "WSL2 distribution"), ("Linux-riscv64", "Linux-riscv64"),
                          ("FreeBSD-amd64", "It builds on Linux")):
            for goal in ((), ("shell",), ("help", "shell"), ("nonos-mk-core",)):
                r = make(f"HOST={host}", *goal)
                self.assertEqual(r.returncode, 2, (host, goal))
                self.assertIn(say, r.stderr, (host, goal))
                self.assertNotIn(WORK, r.stdout, (host, goal))

    def test_the_goals_that_build_nothing_run_on_any_host(self):
        r = make("HOST=Darwin-x86_64", "help")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("make doctor", r.stdout)

    def test_the_host_is_read_from_uname_and_rosetta_is_seen_through(self):
        self.program("uname", '[ "$1" = -s ] && echo Darwin || echo x86_64')
        self.program("sysctl", '[ "$*" = "-n hw.optional.arm64" ] && echo 0')
        self.assertIn("Intel Mac", make("shell", path=self.bin).stderr)
        self.program("sysctl", '[ "$*" = "-n hw.optional.arm64" ] && echo 1')
        self.assertIn(WORK, make("shell", path=self.bin).stdout)


if __name__ == "__main__":
    unittest.main()
