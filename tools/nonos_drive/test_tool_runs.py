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
# along with this program. If not, see <https:#www.gnu.org/licenses/>.

"""The two booting tools, nonos-input-burst and nonos-key-latency, run on
the host with QEMU and its monitor played: the walk to the console takes a
shot: step, which names its picture under the run's folder (a folder given
as text made that a TypeError, and no burst was sent), and a run whose walk
stops makes the tool exit non-zero (it exited 0 with nothing measured)."""

import contextlib
import importlib.machinery
import importlib.util
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]


def tool(name):
    """The script tools/NAME as a module."""
    loader = importlib.machinery.SourceFileLoader(name.replace("-", "_"), str(ROOT / "tools" / name))
    spec = importlib.util.spec_from_loader(loader.name, loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class Monitor:
    """QEMU's monitor: a screendump writes a picture where it is asked to."""

    def __init__(self, path, wait=0):
        self.calls = []

    def shot(self, path):
        Path(path).write_bytes(b"P6 1 1 255 xyz")
        return {"return": {}}

    def cmd(self, name, **args):
        self.calls.append(name)
        if name == "screendump":
            Path(args["filename"]).write_bytes(b"P6 1 1 255 xyz")
        return {"return": {}}

    def key(self, *names, **kw):
        return {"return": {}}

    def type_text(self, text):
        self.calls.append("type")

    def quit(self):
        pass


def run(name, walk, argv):
    """Run tool NAME's main with the walk to the console `walk`, the
    machine played; its exit code and what it printed."""
    t = tool(name)
    out = io.StringIO()
    with tempfile.TemporaryDirectory() as d,             mock.patch.object(t, "Qmp", Monitor),             mock.patch.object(t.machine, "start", lambda *a, **k: None),             mock.patch.object(t.machine, "stop", lambda *a: None),             mock.patch.object(t.burst, "prelude_steps", lambda text: list(walk)),             mock.patch.object(sys, "argv", [name, "--image", "a.img", "--out", d, *argv]),             contextlib.redirect_stdout(out):
        if hasattr(t, "play"):
            t.play = lambda q, plan: (len(plan), 1.0)
        if hasattr(t, "phase"):
            t.phase = lambda *a: ([10.0], 0)
        code = t.main()
    return code, out.getvalue()


class Burst(unittest.TestCase):
    def test_a_shot_on_the_walk_is_taken_and_the_burst_sent(self):
        code, said = run("nonos-input-burst", ["shot:review"], ["--secs", "1"])
        self.assertNotIn("TypeError", said)
        self.assertIn("shot review.png", said)
        self.assertIn("QMP input events", said, "the burst went")
        self.assertEqual(code, 0)

    def test_a_walk_that_stops_exits_non_zero(self):
        code, said = run("nonos-input-burst", ["shot:review", "until:never said:0"], ["--secs", "1"])
        self.assertIn("the walk to the console stopped at step 2", said)
        self.assertEqual(code, 1)


class KeyLatency(unittest.TestCase):
    def test_a_shot_on_the_walk_is_taken_and_keys_timed(self):
        walk = ["then:[SETUP] screen 6 of 14: mode:300", "shot:review"]
        with mock.patch("nonos_drive.step.then", lambda *a: True):
            code, said = run("nonos-key-latency", walk, ["--writes", "1"])
        self.assertNotIn("TypeError", said)
        self.assertIn("idle desktop: 1 keys", said)
        self.assertEqual(code, 0)

    def test_a_walk_that_stops_exits_non_zero(self):
        walk = ["then:[SETUP] screen 6 of 14: mode:300", "until:never said:0"]
        with mock.patch("nonos_drive.step.then", lambda serial, start, text, secs: text != "never said"):
            code, said = run("nonos-key-latency", walk, [])
        self.assertIn("the walk to the console stopped", said)
        self.assertEqual(code, 1)


if __name__ == "__main__":
    unittest.main()
