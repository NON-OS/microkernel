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

"""The attempts the kernel ends the attacker for, each made by a process of
its own: judged from the kernel's [CAP-KILL] for that pid at that call. The
capsule boot that made them in one run was ended at the first, and every
row after it was left unproven (ledger, selftest attack-suite hang)."""

import unittest

from .judge import judge
from .sample import GATES, passing
from .test_judge import with_capsule

CLAIM = "claim a device without Driver, MkDeviceClaim"


def gate(how_part, logs):
    return [a for a in judge(logs).attempts if how_part in a.how]


class Gates(unittest.TestCase):
    def test_every_gate_is_refused_by_its_kill(self):
        result = judge(passing())
        self.assertEqual(result.bad, [])
        for what in GATES:
            (a,) = gate(what, passing())
            self.assertEqual(a.verdict, "refused")
            self.assertIn("killed by the kernel (SIGSYS)", a.how)
            self.assertTrue(a.kernel.startswith("[KLOG ERR] [CAP-KILL] pid="))

    def test_a_kill_at_another_call_is_no_refusal(self):
        logs = with_capsule(lambda t: t.replace("syscall=MkDeviceClaim(", "syscall=MkYield(", 1))
        (a,) = gate(CLAIM, logs)
        self.assertEqual(a.verdict, "ESCAPED")
        self.assertIn("ended pid 21 at MkYield instead", a.how)
        self.assertTrue(judge(logs).bad)

    def test_another_pids_kill_is_not_this_gates(self):
        logs = with_capsule(lambda t: t.replace("[CAP-KILL] pid=21 ", "[CAP-KILL] pid=41 ", 1))
        (a,) = gate(CLAIM, logs)
        self.assertEqual(a.verdict, "ESCAPED")
        self.assertIn("neither ended nor answered", a.how)

    def test_a_kill_after_the_next_attempt_is_not_this_gates(self):
        kill = "[KLOG ERR] [CAP-KILL] pid=21 capsule=test.attack syscall=MkDeviceClaim(0x1) allowlist=manifest:0x119\r\n"
        logs = with_capsule(lambda t: t.replace(kill, "", 1) + kill)
        (a,) = gate(CLAIM, logs)
        self.assertEqual(a.verdict, "ESCAPED")

    def test_a_gate_the_kernel_let_return_answers_for_itself(self):
        kill = "[KLOG ERR] [CAP-KILL] pid=21 capsule=test.attack syscall=MkDeviceClaim(0x1) allowlist=manifest:0x119\r\n"
        own = f"[ATTACK] cap-escape refused: {CLAIM} EPERM (1)\n"
        logs = with_capsule(lambda t: t.replace(kill, own, 1))
        hits = gate(CLAIM, logs)
        self.assertEqual([a.verdict for a in hits], ["refused"])
        self.assertIn("EPERM", hits[0].how)
        self.assertEqual(judge(logs).bad, [])
        escaped = with_capsule(lambda t: t.replace(kill, f"[ATTACK] cap-escape ESCAPED: {CLAIM} returned 0\n", 1))
        self.assertTrue(any("ESCAPED" in b for b in judge(escaped).bad))

    def test_the_base_boots_shape_fails_by_name(self):
        """One run ended at its first gated call: the rows after it fail,
        named, and no line is taken for a refusal it is not."""
        log = ("[ATTACK-START] capsule pid 57\n"
               "[ATTACK] cap-escape refused: a socket through net.sockets without Network, MkIpcSend EPERM (1)\n"
               "[KLOG ERR] [CAP-KILL] pid=57 capsule=test.attack syscall=MkMmioMap(0x504d4d4d) "
               "allowlist=manifest:0x119\n")
        attest, _, linux, lab = passing()
        bad = judge([attest, log, linux, lab]).bad
        self.assertIn("matrix row cap-escape: Mmio: no refusal matching 'without Mmio, MkMmioMap (?:EPERM|killed)'",
                      bad)
        self.assertIn("fault-containment: never attempted", bad)
