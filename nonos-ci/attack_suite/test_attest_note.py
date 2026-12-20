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

"""An attest case the kernel refused before its attestation gate: the
probe writes an [ATTACK-NOTE] and no verdict (src/userspace/attest_refusal/
attack_line.rs), and the row fails as never attempted, with the note in the
report. Counted as refused, the extra-cap fixture the peer gate turned away
(NoPeerList) once stood as a proven row."""

import re
import unittest
from pathlib import Path

from .attempts import NOTE
from .judge import judge
from .rules import BOOTS

KERNEL = Path(__file__).resolve().parents[2] / "src/userspace/attest_refusal/attack_line.rs"
PEER_GATE = ("[ATTACK-NOTE] trailer-extra-cap not tried: the spawn was refused before the "
             "attestation gate: NoPeerList\n")


def attest(skip):
    return "".join(f"[ATTACK] {a} refused: the proof does not verify code 3\n"
                   for a in BOOTS["attest"] if a != skip)


class RefusedBeforeTheGate(unittest.TestCase):
    def test_the_row_fails_as_never_attempted_and_the_note_is_kept(self):
        r = judge([attest("trailer-extra-cap") + PEER_GATE], ["attest"])
        self.assertEqual(r.bad, ["trailer-extra-cap: never attempted"])
        self.assertEqual(r.notes, [PEER_GATE.strip()])

    def test_the_note_is_no_stray_attack_line(self):
        r = judge([attest(None) + PEER_GATE], ["attest"])
        self.assertEqual(r.bad, [])

    def test_the_kernel_writes_the_prefix_the_judge_reads(self):
        body = KERNEL.read_text()
        self.assertIn('b"[ATTACK-NOTE] "', body)
        self.assertIn('b" not tried: the spawn was refused before the attestation gate: "', body)
        self.assertTrue(re.fullmatch(NOTE, PEER_GATE.strip()))


if __name__ == "__main__":
    unittest.main()
