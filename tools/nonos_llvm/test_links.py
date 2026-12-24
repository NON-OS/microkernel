# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""run.links of cc-test (userland/nonos_llvm/cc/links.c) against a model of
the rules of NONOS: a link out of the run is EPERM, the link the tool lays
in the child is EACCES to the probe, and the link of the probe is EACCES to
the tool while the probe lives and gone once it ends (the probe of the
model writes `ended` as it exits), as the file service drops a link soon
after its maker. The step must try that link while the probe waits for
`done` (test/link_probe.c). FAKE_STAMP makes the link of the probe
readable, a broken stamp rule, which the step must fail."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.links_model import build


class Links(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        cls.out = build(Path(cls.tmp.name))

    def run_step(self, exe, probe, *args, **fake):
        with tempfile.TemporaryDirectory() as run:
            tool = Path(run) / "tool"
            (tool / "out").mkdir(parents=True)
            env = {"PATH": os.environ.get("PATH", ""), "PROBE": str(self.out / probe), "LC_ALL": "C"}
            env.update({f"FAKE_{k.upper()}": "1" for k in fake})
            ran = subprocess.run([str(self.out / exe), *args], cwd=tool, env=env, capture_output=True, text=True,
                                 timeout=60)
            shutil.rmtree(Path(run) / "child", ignore_errors=True)
        return ran.returncode, ran.stdout

    def test_the_link_of_the_probe_is_tried_while_the_probe_lives(self):
        self.assertEqual(self.run_step("links", "probe"), (0, "PASS \n"))

    def test_a_broken_stamp_rule_fails_the_step(self):
        rc, out = self.run_step("links", "probe", stamp=1)
        self.assertEqual(rc, 1, out)
        self.assertRegex(out, r"^FAIL \S*/child/9/m of the child read by the tool\n$")

    def test_the_linux_reference_reads_every_link(self):
        self.assertEqual(self.run_step("links-host", "probe-host", "host"), (0, "PASS \n"))


if __name__ == "__main__":
    unittest.main()
