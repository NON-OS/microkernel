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
"""The boot rows' pure parts: PV5 reading of the report, PV6 sector diff
and PV1/the two commands of PV2."""

import os
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from nonos_privacy import amnesic, capture, refusals  # noqa: E402

REPORT = """attempt cap-escape refused: a socket without Network, MkIpcSend EPERM (1)
  kernel: [KLOG WARN] [CAP-DENY] pid=85 ipc to pid 16 fails a gate it serves
attempt cap-escape refused: a device by name, MkIpcSend EPERM (1)
  kernel: no line; the refusal is the errno the call returned
attempt elf-reloc-straddle refused: r_offset 0xffc into the page
  kernel: (printed by the kernel's loader test)
row cap-escape: Network: proven""".splitlines()


class Refusals(unittest.TestCase):
    def test_a_refusal_with_no_kernel_line_is_unlogged(self):
        found = refusals.attempts(REPORT)
        self.assertEqual(len(found), 3)
        self.assertEqual(list(refusals.findings(found)),
                         ["unlogged cap-escape: a device by name, MkIpcSend EPERM (1)"])

    def test_an_escape_fails_whatever_the_log_says(self):
        lines = ["attempt deputy ESCAPED: the clipboard", "  kernel: [CAP-DENY] seen"]
        self.assertEqual(list(refusals.findings(refusals.attempts(lines))), ["ESCAPED deputy: the clipboard"])

    def test_an_attempt_with_no_next_line_is_unlogged(self):
        self.assertEqual(len(list(refusals.findings(refusals.attempts(["attempt x refused: y"])))), 1)


class SectorDiff(unittest.TestCase):
    def disks(self, before, after):
        d = tempfile.mkdtemp()
        a, b = os.path.join(d, "a"), os.path.join(d, "b")
        Path(a).write_bytes(before)
        Path(b).write_bytes(after)
        return a, b

    def test_equal_disks_have_no_change(self):
        self.assertEqual(amnesic.changed(*self.disks(b"\1" * 4096, b"\1" * 4096)), [])

    def test_changed_sectors_are_named_and_joined(self):
        before = bytes(3 * 1024 * 1024)
        after = bytearray(before)
        after[512 * 7] = 1
        after[512 * 8 + 3] = 1
        after[amnesic.CHUNK + 512 * 2] = 1
        ranges = amnesic.changed(*self.disks(before, bytes(after)))
        self.assertEqual(ranges, [(7, 8), (amnesic.CHUNK // 512 + 2, amnesic.CHUNK // 512 + 2)])

    def test_a_grown_disk_counts_as_changed(self):
        self.assertEqual(amnesic.changed(*self.disks(bytes(512), bytes(512) + b"\1" * 512)), [(1, 1)])

    def test_only_writes_outside_the_allowed_ranges_fail(self):
        self.assertEqual(amnesic.outside([(1, 1), (5, 9)], [(0, 3)]), [(5, 9)])
        self.assertEqual(amnesic.span("12:20"), (12, 20))
        self.assertEqual(amnesic.span("7"), (7, 7))


class Capture(unittest.TestCase):
    def test_idle_expects_silence_and_active_does_not(self):
        self.assertIn("--expect-silence", capture.judge_cmd("/o", idle=True))
        self.assertNotIn("--expect-silence", capture.judge_cmd("/o", idle=False))

    def test_the_boot_captures_the_nic_for_the_whole_run(self):
        cmd = capture.boot_cmd("/i.img", "/o", 86400)
        self.assertEqual(cmd[cmd.index("--capture") + 1], "/o/egress.pcap")
        self.assertEqual(cmd[cmd.index("--timeout") + 1], "86400")
        self.assertEqual(cmd[cmd.index("--net") + 1], "nat")

    def test_failed_boot_cannot_pass_even_if_it_left_a_capture(self):
        with tempfile.TemporaryDirectory() as work:
            out = Path(work)
            image = out / "image.img"
            image.touch()
            (out / "egress.pcap").touch()
            opts = SimpleNamespace(image=str(image), out=work, hours=24,
                                   dry_run=False, row="PV1", idle=True)
            exits = [SimpleNamespace(returncode=1), SimpleNamespace(returncode=0)]
            with patch.object(capture.subprocess, "run", side_effect=exits) as run, \
                    patch.object(capture.evidence, "record") as record:
                self.assertEqual(capture.run(opts), 1)
                run.assert_called_once()
                self.assertEqual(record.call_args.args[2], "FAIL")
                self.assertEqual(record.call_args.kwargs["boot_exit"], 1)


if __name__ == "__main__":
    unittest.main()
