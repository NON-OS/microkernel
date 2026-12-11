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
"""The records of the Zig std runner (userland/nonos_zig/std/runner.zig) read as
libc-test records do: a name with its spaces as underscores, a CRASH from a
resume, BATCH lines left out, the serial label [zig-std], and the Linux
summary held to the verdicts under --suite zig-std."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse

LINUX = """
RUN 0 std.math.test.sqrt_of_four
PASS std.math.test.sqrt_of_four
RUN 1 std.fs.test.open_a_file
PASS std.fs.test.open_a_file
RUN 2 std.os.linux.IoUring.test.nop
SKIP std.os.linux.IoUring.test.nop
SUMMARY total 3 pass 2 fail 0 crash 0 timeout 0 skip 1
"""

NONOS = """[serial] [zig-std] RUN 0 std.math.test.sqrt_of_four
[serial] [zig-std] PASS std.math.test.sqrt_of_four
[serial] [zig-std] RUN 1 std.fs.test.open_a_file
[serial] [zig-std] BATCH stops before 1 std.fs.test.open_a_file: run zig-std resume
[serial] [zig-std] RUN 1 std.fs.test.open_a_file
[serial] [zig-std] CRASH std.fs.test.open_a_file (it ended the process or was stopped)
[serial] [zig-std] RUN 2 std.os.linux.IoUring.test.nop
[serial] [zig-std] SKIP std.os.linux.IoUring.test.nop
"""


class ZigStd(unittest.TestCase):
    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "std.math.test.sqrt_of_four": "pass",
            "std.fs.test.open_a_file": "crash",
            "std.os.linux.IoUring.test.nop": "skip",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "zig-std"]), 0)
            self.assertTrue(out.getvalue().startswith("zig-std: NONOS 1 pass of 3"), out.getvalue())
            lin.write_text(LINUX.replace("pass 2 fail 0", "pass 3 fail 0"))
            with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "zig-std"]), 1)


if __name__ == "__main__":
    unittest.main()
