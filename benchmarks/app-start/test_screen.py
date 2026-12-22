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
"""What the CMP-APP harness sends a guest, against a stand-in QMP socket: a
click is the pointer moved to the pixel on the tablet's 0 to 32767 axes,
then the left button down and up, each after the QMP handshake; and the
size of a screendump read from its header or refused.

    python3 -m unittest benchmarks/app-start/test_screen.py"""

import json
import os
import socket
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import screen  # noqa: E402


def stand_in(path, calls):
    """A QMP server on `path` that greets, answers every command and keeps
    each one in `calls`, for three connections in turn."""
    srv = socket.socket(socket.AF_UNIX)
    srv.bind(path)
    srv.listen(4)

    def serve():
        for _ in range(3):
            c, _ = srv.accept()
            with c, c.makefile("rw") as f:
                f.write('{"QMP": {}}\n')
                f.flush()
                for line in f:
                    calls.append(json.loads(line))
                    f.write('{"return": {}}\n')
                    f.flush()
        srv.close()

    threading.Thread(target=serve, daemon=True).start()


class Screen(unittest.TestCase):
    def test_a_click_moves_then_presses_and_releases(self):
        calls = []
        with tempfile.TemporaryDirectory() as d:
            sock = os.path.join(d, "q")
            stand_in(sock, calls)
            screen.click(sock, 1279, 0, 1280, 800)
        sent = [c for c in calls if c["execute"] == "input-send-event"]
        self.assertEqual(len(calls) - len(sent), 3)
        move, down, up = (c["arguments"]["events"] for c in sent)
        self.assertEqual([e["data"]["value"] for e in move], [32767, 0])
        self.assertEqual((down[0]["data"]["down"], up[0]["data"]["down"]), (True, False))

    def test_the_size_comes_from_the_header(self):
        self.assertEqual(screen.size(b"P6\n1280 800\n255\n"), (1280, 800))
        for bad in (b"", b"P5\n1 1\n255\n", b"P6\n0 1\n255\n", b"P6\n1 x\n255\n"):
            with self.assertRaises(ValueError):
                screen.size(bad)


if __name__ == "__main__":
    unittest.main()
