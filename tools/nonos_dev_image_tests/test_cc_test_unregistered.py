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

"""A cc-test that no registry entry starts holds neither LocalSign nor
ProcessSpawn (ADR 0006, the entry page of the plan). On a development image
built with nonos-dev-attest and without nonos-capsule-cc-test, the
development seal still signs cc-test, offering both bits, and the Terminal
starts it by the signed form: no holder token and a namespace with a tool
tree, so the mask of the install words takes both, with one line each, and
a call of MkLocalSign, outside the declared word, ends it with SIGSYS,
status 159. The serial log of that booted run is judged here when
NONOS_CC_TEST_UNREGISTERED_LOG names it; the judge itself is tested on
made-up logs on every run. Unit 6 makes that start EPERM (amendment A5)."""

import os
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LOCAL_SIGN, PROCESS_SPAWN = 1 << 33, 1 << 44
LOG = os.environ.get("NONOS_CC_TEST_UNREGISTERED_LOG", "")
KILL = re.compile(r"\[CAP-KILL\] pid=(\d+) capsule=(\S*cc-test) syscall=MkLocalSign\(0x[0-9a-f]+\) "
                  r"allowlist=manifest:(0x[0-9a-f]+)")


def judge(log: str) -> list:
    """What the serial log of the booted run lacks, or shows granted."""
    kills = KILL.findall(log)
    if len(kills) != 1:
        return [f"{len(kills)} ends of cc-test by MkLocalSign, not one"]
    pid, _, word = kills[0]
    out = []
    if int(word, 16) & (LOCAL_SIGN | PROCESS_SPAWN):
        out.append(f"the declared word {word} of pid {pid} holds LocalSign or ProcessSpawn")
    for bit in ("LocalSign", "ProcessSpawn"):
        if f"[CAP-DENY] install: pid={pid} loses {bit}" not in log:
            out.append(f"no line of the mask taking {bit} from pid {pid}")
    return out


def run_log(word="0x159", lines=("LocalSign", "ProcessSpawn"), kills=1):
    install = "".join(f"[CAP-DENY] install: pid=41 loses {b}\n" for b in lines)
    tag = hex(int.from_bytes(b"MLSG", "little"))
    kill = f"[CAP-KILL] pid=41 capsule=cc-test syscall=MkLocalSign({tag}) allowlist=manifest:{word}\n"
    return install + kill * kills


class Unregistered(unittest.TestCase):
    def test_the_entry_of_cc_test_needs_its_feature(self):
        text = re.sub(r"\s+", " ", (ROOT / "src/userspace/tool_capsules/lang_tests.rs").read_text())
        self.assertIn('#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"))] '
                      'tool_capsule!( "tool.cc-test",', text)

    def test_the_judge_passes_a_run_with_both_bits_taken(self):
        self.assertEqual(judge(run_log()), [])

    def test_the_judge_fails_a_run_that_kept_a_bit_or_was_not_ended(self):
        self.assertTrue(judge(run_log(word=hex(0x159 | LOCAL_SIGN))))
        self.assertTrue(judge(run_log(word=hex(0x159 | PROCESS_SPAWN))))
        self.assertTrue(judge(run_log(lines=("LocalSign",))))
        self.assertTrue(judge(run_log(lines=("ProcessSpawn",))))
        self.assertTrue(judge(run_log(kills=0)))
        self.assertTrue(judge(run_log(kills=2)))

    @unittest.skipUnless(LOG, "a guest job: NONOS_CC_TEST_UNREGISTERED_LOG names the serial log of the run")
    def test_the_booted_run(self):
        self.assertEqual(judge(Path(LOG).read_text(errors="replace")), [])


if __name__ == "__main__":
    unittest.main()
