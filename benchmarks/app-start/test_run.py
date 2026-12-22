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
"""run.py end to end against a stand-in QEMU: a program that opens the
QMP socket it is given and answers each screendump with a screen of one
colour. A walk whose first wait is met and whose next never is records the
first figure, stops on the second with the frame it stopped on, leaves no
socket behind and ends non-zero.

    python3 -m unittest benchmarks/app-start/test_run.py"""

import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import run  # noqa: E402

QEMU = r'''import json, socket, sys
path = [a for a in sys.argv if a.startswith("unix:")][0][5:].split(",")[0]
srv = socket.socket(socket.AF_UNIX)
srv.bind(path)
srv.listen(8)
while True:
    c, _ = srv.accept()
    f = c.makefile("rw")
    f.write('{"QMP": {}}\n')
    f.flush()
    for line in f:
        cmd = json.loads(line)
        if cmd["execute"] == "screendump":
            with open(cmd["arguments"]["filename"], "wb") as out:
                out.write(b"P6\n1280 800\n255\n" + bytes.fromhex("fafafb") * (1280 * 800))
        f.write('{"return": {}}\n')
        f.flush()
    c.close()
'''


class Run(unittest.TestCase):
    def test_a_walk_that_stops_keeps_its_figures_and_frame(self):
        with tempfile.TemporaryDirectory() as d:
            fake = os.path.join(d, "qemu")
            with open(fake, "w") as f:
                f.write(f"#!{sys.executable}\n{QEMU}")
            os.chmod(fake, 0o755)
            steps = [{"wait": "pixel", "at": [640, 100], "rgb": "fafafb", "timeout": 30, "label": "boot"},
                     {"click": [1097, 55]},
                     {"wait": "change", "box": [0, 0, 1280, 800], "settle": 1, "timeout": 1, "label": "page"}]
            with open(os.path.join(d, "walk.json"), "w") as f:
                json.dump(steps, f)
            saved = dict(os.environ)
            os.environ["OVMF"], os.environ["OVMF_VARS"] = fake, fake
            try:
                with self.assertRaises(SystemExit):
                    run.main(["--pins", d, "--walk", os.path.join(d, "walk.json"), "--reps", "1", "--apps", "none",
                              "--qemu", fake, "--out", os.path.join(d, "out")])
            finally:
                os.environ.clear()
                os.environ.update(saved)
            out = os.path.join(d, "out")
            with open(os.path.join(out, "summary.md")) as f:
                summary = f.read()
            self.assertIn("| boot | 1 of 1 |", summary)
            self.assertIn("- repetition 1: setup stopped at step 2", summary)
            self.assertTrue(os.path.exists(os.path.join(out, "run-0", "stopped-at-2.png")))
            self.assertFalse(os.path.exists(os.path.join(out, "run-0", "qmp.sock")))


if __name__ == "__main__":
    unittest.main()
