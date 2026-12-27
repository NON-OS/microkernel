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

"""keep: what makes each mode pass, read from the logs and the disk count;
the steps of both modes are steps the runner knows, set the marker only in
the file, walk setup as the zero-state walk does, and differ in the mode
alone; the second boot prints the words the check reads."""

import argparse
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_zero_state import keep  # noqa: E402

KNOWN = ("wait", "shot", "key", "type", "until")


def steps(name):
    text = (keep.STEPS / name).read_text()
    return [s.strip() for s in text.splitlines() if s.strip() and not s.startswith("#")]


class Verdicts(unittest.TestCase):
    def result(self, kept, serial1, hits, serial2):
        return {what: bool(got) == want for what, got, want in
                keep.verdicts(kept, serial1, hits, serial2, "zqabc")}

    def test_an_amnesic_boot_passes_on_refusal_no_copy_and_no_file(self):
        r = self.result(False, keep.REFUSED + " (pid 9)", 0, "[KEEP-CHECK] absent")
        self.assertTrue(all(r.values()), r)

    def test_a_boot_that_keeps_passes_on_a_copy_read_back(self):
        r = self.result(True, "[VFSD] packages staged", 1, "[KEEP-CHECK] zqabc")
        self.assertTrue(all(r.values()), r)

    def test_each_thing_that_can_go_wrong_fails(self):
        self.assertFalse(all(self.result(False, "", 0, "[KEEP-CHECK] absent").values()),
                         "an amnesic keep not refused")
        self.assertFalse(all(self.result(False, keep.REFUSED, 2, "[KEEP-CHECK] absent").values()),
                         "an amnesic boot that left the file on the disk")
        self.assertFalse(all(self.result(False, keep.REFUSED, 0, "[KEEP-CHECK] zqabc").values()),
                         "an amnesic boot whose next boot reads the file")
        self.assertFalse(all(self.result(True, keep.REFUSED, 1, "[KEEP-CHECK] zqabc").values()),
                         "a keeping boot that refused the keep")
        self.assertFalse(all(self.result(True, "", 0, "[KEEP-CHECK] zqabc").values()),
                         "a keeping boot that left no copy")
        self.assertFalse(all(self.result(True, "", 1, "Traceback").values()),
                         "a next boot that could not read the file")


class Steps(unittest.TestCase):
    def test_every_step_is_one_the_runner_knows(self):
        for a, b, _ in keep.MODES.values():
            for name in (a, b, "off.steps", keep.INSTALL):
                for s in steps(name):
                    self.assertIn(s.partition(":")[0], KNOWN, f"{name}: {s}")

    def test_the_marker_is_set_only_in_the_file(self):
        for a, b, _ in keep.MODES.values():
            marked = [s for s in steps(a) if "{secret}" in s]
            self.assertEqual(marked, ["type:echo {secret} > /docs/keep-check"], a)
            self.assertFalse([s for s in steps(b) if "{secret}" in s], b)
            self.assertIn("type:nox keep /docs/keep-check", steps(a))

    def test_the_install_boot_walks_setup_in_install_mode_to_the_installer(self):
        amnesic, install = steps("keep-amnesic-a.steps"), steps(keep.INSTALL)
        # Setup, to the Enter on its review; the installer's first wait follows.
        setup = install[:install.index("shot:welcome") - 1]
        # The amnesic walk but for the lock passphrase, which Install takes
        # none of, and End on the mode screen, the last row: Install.
        lock = amnesic.index("type:zqkeeppass")
        without = amnesic[:lock] + ["key:ret"] + amnesic[lock + 5:]
        self.assertEqual([s for s in setup if s not in ("key:end", "wait:10")],
                         without[:without.index("until:name=desktop_shell:1800")])
        self.assertLess(setup.index("key:end"), setup.index("shot:mode"))
        self.assertNotIn("type:zqkeeppass", install)
        self.assertEqual(install[-2], "until:[INSTALL] done::1800")
        self.assertEqual(install.count("type:rget"), 1)

    def test_the_installed_first_start_sets_the_passphrase_then_keeps(self):
        first, amnesic = steps("keep-kept-a.steps"), steps("keep-amnesic-a.steps")
        self.assertEqual(first[0], "until:[SHELL] lock passphrase: asked:2700")
        kept = first.index("until:[SHELL] lock passphrase: kept on disk:300")
        self.assertEqual(first[1:kept].count("type:zqkeeppass"), 2)
        self.assertEqual(first[first.index("key:ctrl+alt+t"):], amnesic[amnesic.index("key:ctrl+alt+t"):])
        self.assertEqual(steps("keep-kept-b.steps")[0], "until:[SHELL] lock screen up:2700")

    def test_setup_is_walked_with_the_enters_of_the_zero_state_walk(self):
        zs = [s for s in steps("setup.steps") if s == "key:ret"]
        for name in ("keep-amnesic-a.steps", "keep-amnesic-b.steps"):
            walk = steps(name)
            before_desktop = walk[:walk.index("until:name=desktop_shell:1800")]
            self.assertEqual(len([s for s in before_desktop if s == "key:ret"]), len(zs) - 1, name)


class Boots(unittest.TestCase):
    """The machines each mode boots: the kept mode installs onto a blank disk
    from the stick first, then starts that disk alone twice."""

    def boots(self, mode):
        made, order, images = [], [], []

        class FakeBoot:
            def __init__(self, image, serial, log, mem, disks=keep.STICK):
                made.append(tuple(disks))
                images.append(Path(image).name)
                self.q = None

            def held(self, secs):
                return True

            def stop(self):
                pass

        with tempfile.TemporaryDirectory() as d, \
                mock.patch.object(keep, "Boot", FakeBoot), \
                mock.patch.object(keep, "drive", lambda q, path, *a: order.append(Path(path).name) or True), \
                mock.patch.object(keep.leftovers, "said", lambda *a: True), \
                mock.patch.object(keep.leftovers, "disk_holds", lambda *a: 1), \
                mock.patch.object(keep.shutil, "copyfile", lambda a, b: order.append(f"copy {Path(a).name}")), \
                mock.patch.object(Path, "unlink", lambda self, missing_ok=False: order.append(f"rm {self.name}")):
            out = Path(d)
            for n in (1, 2):
                (out / f"serial{n}.log").write_text("")
            a = argparse.Namespace(image=out / "nonos.img", out=out, mode=mode, mem="3G", off_secs=1)
            keep.run(a, "zqabc")
        self.images = images
        return made, order

    def test_the_kept_mode_installs_then_starts_the_installed_disk_twice(self):
        made, order = self.boots("kept")
        self.assertEqual(made, [keep.INSTALLING, keep.INSTALLED, keep.INSTALLED])
        self.assertIn("--install-target", keep.INSTALLING)
        self.assertIn("--fresh", keep.INSTALLING)
        self.assertEqual(order[:2], [f"rm {keep.TARGET}", keep.INSTALL])
        self.assertIn(f"copy {keep.TARGET}", order)
        # nonos-qemu reads no image with --installed; each boot names the sealed one.
        self.assertEqual(self.images, ["nonos.img"] * 3)

    def test_the_amnesic_mode_boots_the_stick_twice(self):
        made, order = self.boots("amnesic")
        self.assertEqual(made, [keep.STICK, keep.STICK])
        self.assertNotIn(keep.INSTALL, order)
        self.assertIn("copy stick.img", order)
        # The next boot starts from the stick the first one left.
        self.assertEqual(self.images, ["nonos.img", "boot1.img"])


class Next(unittest.TestCase):
    def test_the_next_boot_prints_the_words_the_check_reads(self):
        for _, b, _ in keep.MODES.values():
            read = [s for s in steps(b) if s.startswith("type:cpython")]
            self.assertEqual(len(read), 1, b)
            self.assertIn("print('[KEEP-CHECK]'", read[0])
            self.assertIn("'absent'", read[0])
        self.assertEqual(keep.READ, "[KEEP-CHECK] ")


if __name__ == "__main__":
    unittest.main()
