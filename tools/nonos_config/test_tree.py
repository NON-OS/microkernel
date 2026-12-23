# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The catalogue of this tree: every profile the flake builds is a choice
the kernel takes, and the tool runs from any directory."""

import json
import os
import subprocess
import sys
import tempfile
import unittest

from nonos_config.catalogue import HIDDEN, MANDATORY, NOT_IN_FULL, read
from nonos_config.choice import Choice, notes
from nonos_config.verdict import refused
from nonos_own_image import guards

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Tree(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cat = read(ROOT)
        cls.sites = guards.sites(ROOT)

    def test_the_lists_of_the_tool_name_capsules_of_the_tree(self):
        self.assertEqual(self.cat.mandatory, frozenset(MANDATORY))
        self.assertLessEqual(set(NOT_IN_FULL), set(self.cat.metas))
        self.assertFalse(set(HIDDEN) & set(self.cat.metas))

    def test_the_kernel_takes_every_seed_but_the_lab_one(self):
        for name, _ in self.cat.seeds():
            c = Choice(self.cat.seed(name))
            lines = refused(ROOT, c, self.cat, self.sites)
            self.assertEqual(bool(lines), name == "lab", (name, lines))
        self.assertEqual(notes(Choice(self.cat.seed("full")), self.cat), [])

    def test_the_airgapped_profile_starts_a_choice_with_no_network(self):
        on = self.cat.seed("airgapped")
        self.assertFalse([s for s in on if self.cat.metas[s].group == "network"])
        self.assertNotIn("driver-virtio-net", on)
        self.assertIn("terminal", on)

    def test_what_full_leaves_out_is_refused(self):
        full = self.cat.seed("full")
        for slug in NOT_IN_FULL:
            self.assertTrue(refused(ROOT, Choice(full | {slug}), self.cat, self.sites), slug)

    def test_the_command_runs_from_any_directory(self):
        tool = os.path.join(ROOT, "tools/nonos-config")
        with tempfile.TemporaryDirectory() as d:
            env = dict(os.environ, NONOS_CONFIG_FILE=os.path.join(d, "cfg"))

            def run(*argv):
                return subprocess.run([sys.executable, tool, *argv], cwd=d, env=env, capture_output=True, text=True,
                                      stdin=subprocess.DEVNULL, check=False)
            self.assertEqual(run("--seed", "minimal").returncode, 0)
            self.assertEqual(run("--check").returncode, 0)
            self.assertEqual(len(json.loads(run("--list", "--json").stdout)["components"]), len(self.cat.metas))
            r = run()
            self.assertEqual(r.returncode, 1)
            self.assertIn("no answers", r.stderr)


if __name__ == "__main__":
    unittest.main()
