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

"""Each rule of what a target needs, on made-up facts; then every set of
facts at once, against the rules stated a second time as a table, so a rule
dropped or added in one place and not the other shows; then the command."""

import itertools
import os
import subprocess
import sys
import tempfile
import unittest
from dataclasses import replace

from nonos_need import FULL_IMAGE, GATE_FREE_GB, TARGETS, TEST_STAMP, Facts, found, gather, needs

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GOOD = Facts(nix=True, git=True, kvm=True, free_gb=500, clean=True, config=True, full_image=True, test_image=True)


def missing(target, f, **kw):
    return [l for l in needs(target, f, **kw) if l.startswith("missing")]


class Rules(unittest.TestCase):
    def test_a_machine_with_everything_lacks_nothing(self):
        for t in TARGETS:
            self.assertEqual(needs(t, GOOD), [], t)

    def test_every_target_needs_nix(self):
        for t in TARGETS:
            self.assertEqual(len(missing(t, replace(GOOD, nix=False))), 1, t)
            self.assertIn("missing nix", missing(t, replace(GOOD, nix=False))[0])

    def test_image_needs_the_saved_choice_and_names_it(self):
        lines = missing("image", replace(GOOD, config=False), config_name="cfg/x")
        self.assertEqual(lines, ["missing cfg/x: make image builds what it describes; run make menu first"])
        self.assertEqual(missing("full", replace(GOOD, config=False)), [], "make full does not read it")

    def test_boot_full_needs_the_image_and_only_notes_kvm(self):
        self.assertIn(FULL_IMAGE, missing("boot-full", replace(GOOD, full_image=False))[0])
        lines = needs("boot-full", replace(GOOD, kvm=False))
        self.assertEqual(missing("boot-full", replace(GOOD, kvm=False)), [])
        self.assertEqual(len(lines), 1)
        self.assertTrue(lines[0].startswith("note"), lines)

    def test_the_gate_needs_kvm_git_a_clean_tree_and_its_disk(self):
        self.assertIn("/dev/kvm", missing("gate", replace(GOOD, kvm=False))[0])
        self.assertIn("missing git", missing("gate", replace(GOOD, git=False))[0])
        self.assertIn("clean checkout", missing("gate", replace(GOOD, clean=False))[0])
        self.assertEqual(missing("gate", replace(GOOD, free_gb=GATE_FREE_GB)), [], "the floor itself is enough")
        self.assertEqual(missing("gate", replace(GOOD, free_gb=GATE_FREE_GB - 1)),
                         [f"missing disk: {GATE_FREE_GB - 1} GB free, the gate needs {GATE_FREE_GB} GB"])
        self.assertEqual(missing("gate", replace(GOOD, free_gb=10), min_free_gb=5), [])

    def test_the_test_rows_need_the_stamped_test_image_and_only_note_kvm(self):
        self.assertEqual(missing("test-rows", replace(GOOD, test_image=False)),
                         [f"missing {TEST_STAMP}: run make test-image first"])
        self.assertEqual(missing("test-rows", replace(GOOD, kvm=False)), [])
        self.assertTrue(needs("test-rows", replace(GOOD, kvm=False))[0].startswith("note"))
        self.assertEqual(missing("test-image", replace(GOOD, test_image=False, full_image=False)), [])

    def test_missing_lines_come_before_notes(self):
        lines = needs("boot-full", replace(GOOD, kvm=False, full_image=False, nix=False))
        kinds = [l.split()[0] for l in lines]
        self.assertEqual(kinds, sorted(kinds, key=lambda k: k != "missing"))

    def test_an_unknown_target_is_refused(self):
        with self.assertRaises(ValueError):
            needs("seal", GOOD)


# The same rules once more, as a table: target -> the facts whose absence stops it.
STOPS = {
    "image": {"nix", "config"},
    "full": {"nix"},
    "boot-full": {"nix", "full_image"},
    "gate": {"nix", "kvm", "git", "clean", "disk"},
    "test-image": {"nix"},
    "test-rows": {"nix", "test_image"},
    "twice": {"nix"},
}


class EveryFact(unittest.TestCase):
    def test_every_combination_stops_exactly_when_the_table_says(self):
        bools = ("nix", "git", "kvm", "clean", "config", "full_image", "test_image")
        for values in itertools.product((True, False), repeat=len(bools)):
            for free in (0, GATE_FREE_GB - 1, GATE_FREE_GB, 10_000):
                f = Facts(free_gb=free, **dict(zip(bools, values)))
                absent = {b for b, v in zip(bools, values) if not v} | ({"disk"} if free < GATE_FREE_GB else set())
                for t in TARGETS:
                    lines = needs(t, f)
                    want = absent & STOPS[t]
                    self.assertEqual(len([l for l in lines if l.startswith("missing")]), len(want), (t, f))
                    self.assertTrue(all(l.startswith(("missing ", "note ")) for l in lines), lines)
                    self.assertEqual(len(lines), len(set(lines)), "no line twice")


class Machine(unittest.TestCase):
    def test_gather_reads_the_files_it_is_pointed_at(self):
        with tempfile.TemporaryDirectory() as d:
            cfg = os.path.join(d, "cfg")
            f = gather(d, cfg, kvm_dev=os.path.join(d, "kvm"))
            self.assertEqual((f.config, f.kvm, f.full_image, f.test_image, f.clean), (False, False, False, False, True))
            open(cfg, "w").close()
            open(os.path.join(d, "kvm"), "w").close()
            os.makedirs(os.path.dirname(os.path.join(d, FULL_IMAGE)))
            open(os.path.join(d, FULL_IMAGE), "w").close()
            os.makedirs(os.path.dirname(os.path.join(d, TEST_STAMP)), exist_ok=True)
            open(os.path.join(d, TEST_STAMP), "w").close()
            f = gather(d, cfg, kvm_dev=os.path.join(d, "kvm"))
            self.assertEqual((f.config, f.kvm, f.full_image, f.test_image), (True, True, True, True))
            self.assertGreaterEqual(f.free_gb, 0)

    def test_the_nix_looked_for_is_the_one_make_runs(self):
        self.assertTrue(found(sys.executable + " -c pass"))
        self.assertTrue(found("sh -c 'echo handed over: nix'"))
        for command in ("/no/such/nix", "", "   ", "'unclosed"):
            self.assertFalse(found(command), command)
        with tempfile.TemporaryDirectory() as d:
            self.assertFalse(gather(d, os.path.join(d, "cfg"), nix="/no/such/nix").nix)
            self.assertTrue(gather(d, os.path.join(d, "cfg"), nix=f"{sys.executable} -c pass").nix)

    def test_the_command_reads_nix_from_make(self):
        with tempfile.TemporaryDirectory() as d:
            r = self.run_need("full", d, NIX="/no/such/nix")
            self.assertEqual(r.returncode, 2)
            self.assertIn("make full: missing nix", r.stdout)
            r = self.run_need("full", d, NIX=f"{sys.executable} -c pass")
            self.assertEqual((r.returncode, r.stdout), (0, ""))

    def run_need(self, target, cwd, **env):
        e = dict(os.environ, **env)
        return subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-need"), target], cwd=cwd,
                              env=e, capture_output=True, text=True, timeout=60)

    def test_the_command_names_each_line_and_exits_two_on_a_missing_one(self):
        with tempfile.TemporaryDirectory() as d:
            r = self.run_need("image", d, NONOS_CONFIG_FILE="nowhere.cfg")
            self.assertEqual(r.returncode, 2)
            self.assertIn("make image: missing nowhere.cfg", r.stdout)
            open(os.path.join(d, "here.cfg"), "w").close()
            r = self.run_need("image", d, NONOS_CONFIG_FILE="here.cfg")
            self.assertNotIn("missing here.cfg", r.stdout)
            r = self.run_need("gate", d, NONOS_GATE_MIN_FREE_GB="999999999", KVM_DEV=os.path.join(d, "here.cfg"))
            self.assertIn("the gate needs 999999999 GB", r.stdout)
            self.assertEqual(r.returncode, 2)

    def test_a_note_alone_lets_the_target_run(self):
        with tempfile.TemporaryDirectory() as d:
            bin_dir = os.path.join(d, "bin")
            os.makedirs(bin_dir)
            for tool in ("nix", "git"):
                path = os.path.join(bin_dir, tool)
                with open(path, "w") as f:
                    f.write("#!/bin/sh\nexit 0\n")
                os.chmod(path, 0o755)
            os.makedirs(os.path.dirname(os.path.join(d, FULL_IMAGE)))
            open(os.path.join(d, FULL_IMAGE), "w").close()
            r = self.run_need("boot-full", d, PATH=bin_dir + os.pathsep + os.environ["PATH"],
                              KVM_DEV=os.path.join(d, "no-kvm"))
            self.assertEqual(r.stdout.splitlines(), [f"make boot-full: note {os.path.join(d, 'no-kvm')} is not usable "
                                                     "here: the boot runs under TCG, many times slower"])
            self.assertEqual(r.returncode, 0)

    def test_a_target_it_has_no_rules_for_is_a_usage_error(self):
        self.assertEqual(self.run_need("seal", ROOT).returncode, 64)


if __name__ == "__main__":
    unittest.main()
