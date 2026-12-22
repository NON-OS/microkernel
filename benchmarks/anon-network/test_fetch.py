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
"""What a run keeps when a fetch or the run itself is cut short: a body
that stops arriving is a failure that says how many bytes came, and the
summary written after a client run holds the table measured so far.

    python3 -m unittest benchmarks/anon-network/test_fetch.py"""

import os
import socket
import sys
import tempfile
import threading
import time
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import socks  # noqa: E402
import summary  # noqa: E402
from fetch import fetch  # noqa: E402


def stalling_proxy(sent):
    """A fake proxy with no authentication that answers the CONNECT, sends
    `sent` bytes of a body and then goes quiet; its port."""
    srv = socket.socket()
    srv.bind(("127.0.0.1", 0))
    srv.listen(1)

    def serve():
        c, _ = srv.accept()
        with c:
            socks.recv_exact(c, 3)
            c.sendall(b"\x05\x00")
            socks.recv_exact(c, 4)
            socks.recv_exact(c, socks.recv_exact(c, 1)[0] + 2)
            c.sendall(b"\x05\x00\x00\x01" + b"\x00" * 6)
            c.recv(4096)
            c.sendall(b"HTTP/1.0 200 OK\r\n\r\n" + b"x" * sent)
            time.sleep(3)
        srv.close()

    threading.Thread(target=serve, daemon=True).start()
    return srv.getsockname()[1]


class CutShort(unittest.TestCase):
    def test_a_stalled_body_says_how_much_came(self):
        with self.assertRaisesRegex(socks.Refused, r"after 1019 bytes"):
            fetch(stalling_proxy(1000), "http://example.test/f", None, timeout=1)

    def test_the_summary_holds_what_was_measured(self):
        with tempfile.TemporaryDirectory() as d:
            summary.write(d, "- date: today\n", ["NET tor bootstrap_s=2.00"], "through tor, repetition 1 of 5")
            with open(os.path.join(d, "summary.md")) as f:
                text = f.read()
        self.assertIn("- measured: through tor, repetition 1 of 5\n", text)
        self.assertIn("| tor | 2.0 (2.0-2.0) |", text)


if __name__ == "__main__":
    unittest.main()
