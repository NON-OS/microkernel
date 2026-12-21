# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""--replay over the sample logs of the attack suite: the whole self-test,
plan to verdict, with no build and no boot."""

import contextlib
import io
import os
import re
import shlex
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "nonos-ci"))

from attack_suite.sample import passing  # noqa: E402
from nonos_selftest import linux_lane  # noqa: E402
from nonos_selftest.__main__ import main  # noqa: E402


# The lines run.py prints for each step it starts: a build, or a boot.
BUILD = re.compile(r"^selftest: (?:\w+ )?build: ", re.M)
STARTED = re.compile(r"^selftest: (\w+): \(in [^)]*\) (.*)$", re.M)


def program(cmd):
    """What a started step runs: the module after `-m` of a Python, or the
    file name of its first word. Never a path: a nix sandbox puts every
    interpreter under /nix/store and every tree under /build."""
    argv = shlex.split(cmd)
    name = os.path.basename(argv[0])
    if name.startswith("python") and "-m" in argv[:-1]:
        return argv[argv.index("-m") + 1]
    return name


class Replay(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.base = d.name
        self.src, self.out = os.path.join(d.name, "src"), os.path.join(d.name, "out")
        os.makedirs(self.src)
        attest, capsule, linux, _ = passing()
        # A recorded suite ends each attack probe with its summary, which
        # the linux boot waits for.
        linux += "".join(f"[GUEST] {g} held: 1 tried, 0 escaped\n" for g in linux_lane.GUESTS)
        self.logs = {"attest": attest, "capsule": capsule, "linux": linux}
        cwd = os.getcwd()
        os.chdir(ROOT)
        self.addCleanup(os.chdir, cwd)

    def run_with(self, **change):
        for name, body in {**self.logs, **change}.items():
            if body is not None:
                with open(os.path.join(self.src, f"{name}.log"), "w") as f:
                    f.write(body)
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            rc = main(["--replay", self.src, "--out", self.out, "--timeout", "8"])
        report = os.path.join(self.out, "report.txt")
        return rc, said.getvalue(), open(report).read() if os.path.exists(report) else ""

    def test_the_sample_logs_pass_with_nothing_built_or_booted(self):
        # A tree under /build, as the nix sandbox puts it, prints that word
        # in every path; only the steps the run started say what it ran.
        # The sandbox shape in full: the tree under /build and the
        # interpreter under /nix/store, as a link to this one.
        store = os.path.join(self.base, "nix", "store", "0a1b-python3-env", "bin", "python3")
        os.makedirs(os.path.dirname(store))
        os.symlink(sys.executable, store)
        for base, python in ((self.base, sys.executable), (os.path.join(self.base, "build", "tree"), store)):
            with self.subTest(base=base, python=python), mock.patch.object(sys, "executable", python):
                self.src, self.out = os.path.join(base, "src"), os.path.join(base, "out")
                os.makedirs(self.src, exist_ok=True)
                rc, said, report = self.run_with()
                self.assertIn(python, said)
                self.assertEqual(rc, 0, said + report)
                self.assertEqual(BUILD.findall(said), [])
                ran = STARTED.findall(said)
                self.assertEqual(sorted(name for name, _ in ran), ["attest", "capsule", "linux"])
                self.assertEqual({program(cmd) for _, cmd in ran}, {"nonos_selftest.replay"}, said)
                self.assertIn("attack suite: PASS", report)

    def test_a_step_is_known_by_its_program_not_its_paths(self):
        store = "/nix/store/0a1b-python3-3.12.14-env/bin/python3"
        replay = f"{store} -m nonos_selftest.replay /build/tree/src/linux.log /build/tree/out/linux.log hold"
        self.assertEqual(program(replay), "nonos_selftest.replay")
        self.assertEqual(program("make --no-print-directory nonos-mk-run-serial-log-boot QEMU_SERIAL_LOG=/build/x"),
                         "make")
        self.assertEqual(program("/nix/store/9z-nix-2.24/bin/nix run .#qemu -- --image /build/tree/nonos.img"),
                         "nix")
        self.assertEqual(program(f"{store} tools/nonos-dev-image --profile selftest"), "python3")

    def test_a_linux_escape_never_shown_fails_by_name(self):
        linux = "".join(l for l in self.logs["linux"].splitlines(True) if "linux-raw-syscall" not in l)
        rc, said, report = self.run_with(linux=linux)
        self.assertEqual(rc, 1)
        self.assertIn("FAIL linux-raw-syscall: never attempted", report)

    def test_a_panic_stops_the_boot_with_its_reason(self):
        rc, said, _ = self.run_with(capsule="[INIT] Capsules spawned\nKERNEL PANIC at x\n" + "pad\n" * 2000)
        self.assertEqual(rc, 1)
        self.assertIn("selftest: capsule: failed: the kernel panicked", said)

    def test_a_boot_the_kernel_stopped_ends_at_once(self):
        rc, said, _ = self.run_with(linux="UEFI\n[FATAL] IOMMU: no IOMMU is confining device DMA\n")
        self.assertEqual(rc, 1)
        self.assertIn("selftest: linux: failed: the kernel stopped the boot", said)

    def test_a_missing_recording_is_a_boot_that_did_not_run(self):
        rc, said, report = self.run_with(linux=None)
        self.assertEqual(rc, 1)
        self.assertIn("selftest: linux: exited 1", said)
        self.assertIn("FAIL linux-fs-escape: never attempted", report)


if __name__ == "__main__":
    unittest.main()
