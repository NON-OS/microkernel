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
"""The framing relay.py speaks with vt-session, against a stand-in that
answers in its format: data in, replies out, the screen read back, and an
answer in any other frame refused rather than read as a screen.

    python3 -m unittest benchmarks/terminal-vttest/test_relay.py"""

import os
import stat
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import relay  # noqa: E402

# Answers D with the bytes it was fed, upper-cased, and S with SCREEN; a
# second S gets a frame of the wrong kind.
STAND_IN = r'''
import sys
i, o, asked = sys.stdin.buffer, sys.stdout.buffer, 0
for line in iter(i.readline, b""):
    kind, *n = line.split()
    if kind == b"D":
        data = i.read(int(n[0])).upper()
        o.write(b"R %d\n" % len(data) + data)
    else:
        asked += 1
        o.write(b"T 6\nSCREEN" if asked == 1 else b"X 0\n")
    o.flush()
'''


class Relay(unittest.TestCase):
    def test_session_frames_data_and_screens(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "vt-session")
            with open(path, "w") as f:
                f.write(f"#!{sys.executable}\n{STAND_IN}")
            os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
            s = relay.Session(path)
            try:
                self.assertEqual(s.feed(b"\x1b[c"), b"\x1b[C")
                self.assertEqual(s.screen(), "SCREEN")
                with self.assertRaisesRegex(RuntimeError, "not T"):
                    s.screen()
            finally:
                s.close()


if __name__ == "__main__":
    unittest.main()
