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
"""The SOAK load and its steps without a guest: an until: step of a cycle
waits for a line of its own, not one an earlier cycle left; every line of
setup.steps and load.steps is a step nonos-drive takes; the setup is the
walk to the console that the rows of the one test image share, its last
keys Esc and Ctrl+` after the Terminal opens, so the load types into the
console and not the WORLD intro; the Terminal is never sent its chord
again before a command was typed into it, and gets the 6 s the media
scenes give it after the chord; and the app the
load opens and kills is the one the desktop launcher lists under that
label and service, so a rename there fails here first.

    python3 -m unittest benchmarks/soak/test_load.py"""

import collections
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import fresh  # noqa: E402

WAITS = ("until", "then", "logged")
KINDS = {"key", "type", "wait", "shot", *WAITS}
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
TABLE = os.path.join(HERE, "..", "..", "userland", "capsule_desktop_shell", "src", "state", "apps", "table.rs")


def steps(name):
    with open(os.path.join(HERE, name)) as f:
        return [l.strip() for l in f if l.strip() and not l.startswith("#")]


class Clock:
    def __init__(self):
        self.t = 0.0

    def now(self):
        return self.t

    def sleep(self, s):
        self.t += s


class Load(unittest.TestCase):
    def test_an_until_waits_for_a_line_of_its_own_cycle(self):
        log, c = ["[TERM-OPEN] Calculator opened: x\n"], Clock()
        serial = lambda: "".join(log)
        self.assertFalse(fresh.until(serial, "Calculator opened", 3, c.now, c.sleep))
        c = Clock()
        later = lambda: "".join(log) + ("[TERM-OPEN] Calculator opened: y\n" if c.t >= 2 else "")
        self.assertTrue(fresh.until(later, "Calculator opened", 10, c.now, c.sleep))

    def test_other_steps_go_to_nonos_drive(self):
        sent = []
        run = fresh.step(lambda q, s: sent.append(s) or True, lambda: "")
        self.assertTrue(run(None, "key:ctrl+alt+t"))
        self.assertEqual(sent, ["key:ctrl+alt+t"])

    def test_every_line_is_a_step_and_every_until_has_its_seconds(self):
        for name in ("setup.steps", "load.steps"):
            for s in steps(name):
                kind, _, arg = s.partition(":")
                self.assertIn(kind, KINDS, (name, s))
                if kind in WAITS:
                    self.assertRegex(arg, r".+:\d+$", (name, s))

    def test_the_setup_is_the_walk_the_rows_of_the_test_image_share(self):
        sys.path.insert(0, os.path.join(ROOT, "tools"))
        from nonos_test_image.rows import load

        with open(os.path.join(ROOT, "tools", "nonos_test_image", "rows.toml")) as f:
            rows, _ = load(ROOT, f.read())
        shared = collections.Counter(r.prelude for r in rows if r.body and not r.machine).most_common(1)
        self.assertEqual(tuple(steps("setup.steps")), shared[0][0])

    def test_the_load_types_into_the_console_not_the_world(self):
        # A Terminal just opened shows its WORLD intro, which takes every key
        # until Esc, then Ctrl+` brings the console forward.
        setup = steps("setup.steps")
        opened = max(i for i, s in enumerate(setup) if s == "key:ctrl+alt+t")
        after = [s for s in setup[opened + 1:] if s.startswith("key:")]
        self.assertEqual(after, ["key:esc", "key:ctrl+grave_accent"])
        self.assertIn("the shell in front", setup[-1])

    def test_a_chord_is_never_pressed_twice_and_is_given_its_seconds(self):
        run = steps("setup.steps") + steps("load.steps") * 2
        chord, waited = None, 0.0
        for i, s in enumerate(run):
            if s == "key:ctrl+alt+t":
                self.assertIsNone(chord, f"step {i}: the chord again before a command")
                chord, waited = i, 0.0
            elif s.startswith("wait:"):
                waited += float(s[5:])
            elif chord is not None and s.startswith(tuple(f"{w}:[APP] Terminal: window " for w in WAITS)):
                waited = 6.0  # the Terminal says itself that its window is up
            elif s.startswith("type:") and chord is not None:
                self.assertGreaterEqual(waited, 6, f"step {i}: typed {waited} s after the chord")
                chord = None

    def test_the_app_is_the_one_the_launcher_lists(self):
        load = steps("load.steps")
        with open(TABLE) as f:
            table = f.read()
        self.assertIn('b"Calculator", b"app.calculator"', table)
        self.assertIn("type:calculator", load)
        self.assertIn("type:kill calculator", load)
        self.assertEqual([s for s in load if s.startswith("until:")],
                         ["until:[TERM-OPEN] Calculator opened:60", "until:[WIN-CLOSE] Calculator closed:60"])


if __name__ == "__main__":
    unittest.main()
