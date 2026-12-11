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

"""Hardware reports read into rows: the fixtures the Rust parser accepts give
their rows, and every unknown kind, unknown field, planted value and broken
count is refused by its line, with no text of the report in the refusal."""

import contextlib
import io
import os
import re
import unittest

from hwmatrix import __main__ as cli
from hwmatrix.report import Row, ReportRefused, read, rows

HERE = os.path.join(os.path.dirname(__file__), "fixtures")
FULL = os.path.join(HERE, "hwreport-full.txt")
PLANTED = {"hwreport-planted-mac.txt": "52:54:00:12:34:56", "hwreport-planted-serial.txt": "S4EWNX0R123456"}
IMAGE = "6105d6cc76af400325e94d588ce511be5bfdbb73b437dc51eca43917d7a43e3d"


def full():
    with open(FULL) as f:
        return f.read()


def refused(text):
    with unittest.TestCase().assertRaises(ReportRefused) as e:
        list(rows(text))
    return e.exception


class ReportRows(unittest.TestCase):
    def test_the_full_fixture_gives_a_row_a_driver_then_a_row_an_undriven_chip(self):
        common = dict(cpu="06/9e", census="red", build="1536ccef3a1b", image=IMAGE)
        self.assertEqual(read(FULL), [
            Row(chip="8086:15b8", cls="02.00.00", driver="e1000e", state="bound", reason="-", **common),
            Row(chip="1af4:1001", cls="01.00.00", driver="virtio_blk", state="failed", reason="timeout",
                **common),
            Row(chip="8086:2922", cls="01.06.01", driver="-", state="none", reason="-", **common),
        ])

    def test_a_report_with_no_function_gives_no_row(self):
        self.assertEqual(read(os.path.join(HERE, "hwreport-bare.txt")), [])

    def test_a_planted_value_in_an_unknown_line_is_refused_not_carried(self):
        for name, value in PLANTED.items():
            with self.assertRaises(ReportRefused) as e:
                read(os.path.join(HERE, name))
            self.assertEqual(e.exception.line, 20)
            self.assertIn("unknown line kind", str(e.exception))
            self.assertNotIn(value, str(e.exception))

    def test_a_planted_value_in_a_known_line_is_refused(self):
        mac = "52:54:00:12:34:56"
        for old, new in [
            ("log -", f"log nic {mac} up"),
            ("log -", "log serial 12"),
            ("log -", "log at 12:34:56"),
            ("log -", "log MIIBszCCAVmgAwIBAgIU"),
            ("census storage up 1 1", f"census network missing 1 0 {mac}"),
            ("driver e1000e 8086:15b8 bound", "driver e1000e 8086:15b8 failed 525400123456"),
            ("driver e1000e 8086:15b8 bound", f"driver {mac} 8086:15b8 bound"),
            ("claimed=0 external=0", f"claimed=0 external=0 mac={mac}"),
            ("driver e1000e 8086:15b8 bound", "driver e1000e 8086:15b8 bound serial=S4EWNX0R"),
            ("build 1536ccef3a1b standard", "build 1536ccef3a1b standard host"),
        ]:
            text = full().replace(old, new, 1)
            self.assertNotEqual(text, full(), old)
            e = refused(text)
            self.assertNotIn(mac, str(e))
            self.assertNotIn("S4EWNX0R", str(e))

    def test_every_line_removed_or_doubled_is_refused(self):
        lines = full().split("\n")[:-1]
        for i in range(len(lines)):
            refused("\n".join(lines[:i] + lines[i + 1:]) + "\n")
            doubled = lines[:i + 1] + lines[i:]
            if lines[i].split(" ")[0] not in ("pci", "acpi", "census", "bench", "driver", "log"):
                refused("\n".join(doubled) + "\n")

    def test_header_end_and_bytes_are_checked(self):
        for text in [full().replace("NONOS-HWREPORT 1", "NONOS-HWREPORT 2"), full().rstrip("\n"),
                     full().replace("end 20", "end 21"), full().replace("end 20", "end 020"),
                     full() + "log x\n", full().replace("bound", "Bound")]:
            refused(text)

    def test_no_row_field_holds_anything_outside_its_grammar(self):
        shapes = dict(cpu=r"[0-9a-f]{2,3}/[0-9a-f]{2}|-", chip=r"[0-9a-f]{4}:[0-9a-f]{4}",
                      cls=r"[0-9a-f]{2}\.[0-9a-f]{2}\.[0-9a-f]{2}|-", driver=r"[a-z0-9_.]{1,32}|-",
                      state="bound|failed|none", reason=r"[a-z-]+", census="green|red|-",
                      build=r"[A-Za-z0-9._-]{1,40}", image=r"[0-9a-f]{64}|-")
        for row in read(FULL):
            for field, value in row._asdict().items():
                self.assertRegex(value, f"^(?:{shapes[field]})$", field)

    def test_the_cli_prints_rows_and_counts_refused_files(self):
        out, err = io.StringIO(), io.StringIO()
        files = [FULL] + [os.path.join(HERE, n) for n in PLANTED]
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            self.assertEqual(cli.report_rows(files), 2)
        printed = out.getvalue().splitlines()
        self.assertEqual(printed[0], "\t".join(Row._fields))
        self.assertEqual(len(printed), 4)
        for value in PLANTED.values():
            self.assertNotIn(value, out.getvalue() + err.getvalue())
        self.assertEqual(len(re.findall("refused", err.getvalue())), 2)


if __name__ == "__main__":
    unittest.main()
