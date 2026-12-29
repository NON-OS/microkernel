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
"""The machine part of tools/nonos-drive-pair: a kept side is installed
first by the steps of the kept-install row, and a restart starts it again
on its disk only once it has powered off, each boot to a log of its own."""

import contextlib
import importlib.machinery
import importlib.util
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import nonos_test_image as ti  # noqa: E402


def script():
    loader = importlib.machinery.SourceFileLoader("drive_pair", str(ROOT / "tools/nonos-drive-pair"))
    spec = importlib.util.spec_from_loader("drive_pair", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


class Qemu:
    def __init__(self, ends):
        self.ends = ends

    def wait(self, timeout):
        if not self.ends:
            raise subprocess.TimeoutExpired("qemu", timeout)


class Machine(unittest.TestCase):
    def setUp(self):
        self.dp = script()
        self.booted = []

    def boot(self, side, args, name):
        self.booted.append((side, tuple(args), name))
        return (f"q-{name}", f"/{side}/{name}")

    def test_a_kept_side_starts_again_on_its_disk_in_a_log_of_its_own(self):
        boots, count = {"b": (Qemu(True), None)}, {"b": 1}
        got = self.dp.started_again("b", ["b"], boots, self.boot, count)
        self.assertEqual(got, ("q-serial-2.log", "/b/serial-2.log"))
        self.assertEqual(self.booted, [("b", (*ti.KEPT_MACHINE["second"], "--lane", "iommu=intel"), "serial-2.log")])
        self.assertEqual(self.dp.started_again("b", ["b"], boots, self.boot, count)[1], "/b/serial-3.log")

    def test_a_side_that_keeps_no_disk_is_not_started_again(self):
        got = self.dp.started_again("a", ["b"], {"a": (Qemu(True), None)}, self.boot, {"a": 1})
        self.assertEqual(got, "it keeps no disk to start again from (--kept)")
        self.assertEqual(self.booted, [])

    def test_a_machine_that_has_not_powered_off_is_not_started_again(self):
        got = self.dp.started_again("b", ["b"], {"b": (Qemu(False), None)}, self.boot, {"b": 1})
        self.assertEqual(got, f"it has not powered off in {self.dp.OFF_WAIT_S} s")
        self.assertEqual(self.booted, [])

    def test_the_kept_disk_is_written_by_the_steps_of_the_kept_install_row(self):
        walked = []
        self.dp.run = lambda q, step, out, serial: walked.append((q, step)) or True
        self.assertIsNone(self.dp.installed("b", self.boot, Path("/b")))
        self.assertEqual(self.booted, [("b", ti.KEPT_MACHINE["install"], "install.log")])
        steps = list(self.dp.lines((ROOT / "tools/nonos_test_image/kept/install.steps").read_text()))
        at = steps.index(self.dp.LOCAL_STEP) + 1
        self.assertEqual(steps[at], "key:ret", "the kept rows leave setup's choice as it is")
        allowed = [*steps[:at], "key:down", "wait:2", "key:ret", *steps[at + 1:]]
        self.assertEqual([s for _, s in walked], allowed, "the same walk, with local software switched on")
        rows = (ROOT / "tools/nonos_test_image/rows.toml").read_text()
        self.assertIn('steps = "tools/nonos_test_image/kept/install.steps"\nkept = "install"', rows)

    def test_an_install_that_stops_says_at_which_step(self):
        self.dp.run = lambda q, step, out, serial: not step.startswith("then:[SETUP] screen 2")
        why = self.dp.installed("b", self.boot, Path("/b"))
        self.assertRegex(why, r"\Ab: its kept disk was not written: install step \d+ 'then:\[SETUP\] screen 2")


    def test_local_software_is_switched_on_at_its_own_step_alone(self):
        local = self.dp.LOCAL_STEP
        got = self.dp.allowing(["key:ret", local, "key:ret", "then:x:1", "key:ret"])
        self.assertEqual(got, ["key:ret", local, "key:down", "wait:2", "key:ret", "then:x:1", "key:ret"])
        for wrong in ([local], [local, "key:down"], ["key:ret"], [local, "key:ret", local, "key:ret"]):
            with self.assertRaises(ValueError):
                self.dp.allowing(wrong)

    def test_an_install_walk_with_no_local_software_step_boots_nothing(self):
        self.dp.allowing = lambda steps: (_ for _ in ()).throw(ValueError("no step"))
        self.dp.run = lambda q, step, out, serial: True
        why = self.dp.installed("b", self.boot, Path("/b"))
        self.assertEqual(why, "b: its kept disk was not written: no step")
        self.assertEqual(self.booted, [])


class Sides(unittest.TestCase):
    def test_a_kept_side_the_steps_do_not_name_is_refused_before_any_machine(self):
        dp = script()
        d = Path(tempfile.mkdtemp())
        (d / "w.steps").write_text("until:desktop:60\na:key:ret\n")
        fetched = []
        dp.rig.fetched = lambda: fetched.append(1)
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            code = dp.main(["--image", "x", "--out", str(d / "o"), "--steps", str(d / "w.steps"), "--kept", "b"])
        self.assertEqual(code, 1)
        self.assertEqual(fetched, [], "nothing is fetched or booted")
        self.assertIn("--kept b: the steps name no such machine", said.getvalue())


if __name__ == "__main__":
    unittest.main()
