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

"""A cc-test that no registry entry starts is not started at all (ADR 0006,
amendment A5 of the plan). On a development image built with
nonos-dev-attest and without nonos-capsule-cc-test, the development seal
still signs cc-test, and the Terminal asks to start it by the signed form.
Its service name, tool.cc-test, is a name of a tool tree, so the names check
of the kernel refuses the start, EPERM, with one line, before any process
is made: no line of the mask of the install words and no end by SIGSYS
follow, as they did before unit 6. The serial log of that booted run is
judged here when NONOS_CC_TEST_UNREGISTERED_LOG names it; the judge itself
is tested on made-up logs on every run. The bits a started tool would lose
are held by mask_tests.rs of kernel_proofs."""

import os
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LOG = os.environ.get("NONOS_CC_TEST_UNREGISTERED_LOG", "")
REFUSED = "[CAP-DENY] names: child=tool.cc-test holds a name of a tool tree"
NAMES = ROOT / "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/names.rs"
STARTED = re.compile(r"\[CAP-KILL\] pid=\d+ capsule=\S*cc-test |\[CAP-DENY\] install: pid=\d+ loses ")


def judge(log: str) -> list:
    """What the serial log of the booted run lacks, or shows started."""
    out = []
    refused = log.count(REFUSED)
    if refused != 1:
        out.append(f"{refused} refusals of the names of cc-test, not one")
    out.extend(f"a process of cc-test was made: {m.group(0)}" for m in STARTED.finditer(log))
    return out


def run_log(refusals=1, started=""):
    return "[TERM] start\n" + f"{REFUSED}\n" * refusals + started


class Unregistered(unittest.TestCase):
    def test_the_entry_of_cc_test_needs_its_feature(self):
        text = re.sub(r"\s+", " ", (ROOT / "src/userspace/tool_capsules/lang_tests.rs").read_text())
        self.assertIn('#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"))] '
                      'tool_capsule!( "tool.cc-test",', text)

    def test_the_kernel_writes_the_line_the_judge_reads(self):
        text = NAMES.read_text()
        self.assertIn('"[CAP-DENY] names: child={service} holds a name of a tool tree"', text)
        self.assertIn("return Err(LoadError::ReservedName);", text)

    def test_the_judge_passes_a_run_refused_once_with_no_process(self):
        self.assertEqual(judge(run_log()), [])

    def test_the_judge_fails_a_run_that_started_cc_test_or_was_not_refused_once(self):
        self.assertTrue(judge(run_log(refusals=0)))
        self.assertTrue(judge(run_log(refusals=2)))
        tag = hex(int.from_bytes(b"MLSG", "little"))
        kill = f"[CAP-KILL] pid=41 capsule=cc-test syscall=MkLocalSign({tag}) allowlist=manifest:0x159\n"
        self.assertTrue(judge(run_log(started=kill)))
        self.assertTrue(judge(run_log(started="[CAP-DENY] install: pid=41 loses LocalSign\n")))
        self.assertTrue(judge(run_log(refusals=0, started=kill)))

    @unittest.skipUnless(LOG, "a guest job: NONOS_CC_TEST_UNREGISTERED_LOG names the serial log of the run")
    def test_the_booted_run(self):
        self.assertEqual(judge(Path(LOG).read_text(errors="replace")), [])


if __name__ == "__main__":
    unittest.main()
