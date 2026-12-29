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
"""Every walk that waits for the shell of the Terminal to come in front waits only
where the code brings it there. Ctrl+` goes to the window in front and
steps the Terminal through its door only when the Terminal is that window;
the Terminal opens on the side it was left on by an earlier boot of the
same disk (capsule_terminal term/terminal/app_impl_on_tick.rs flush_prefs);
a key typed on the street steps into the shell unless the street keeps it
(world/typed.rs WORLD_LETTERS)."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

import nonos_test_image as ti  # noqa: E402
from nonos_drive import pair  # noqa: E402
from nonos_test_image import pairs  # noqa: E402
from nonos_test_image.rows import kept_chain, lines, load  # noqa: E402

STEP_KEY = "key:ctrl+grave_accent"
SHELL_IN_FRONT = "then:[WORLD] stepped: the shell in front"
OPENED = "[APP] Terminal: window open at"
RAISED = "[APP] Terminal: window raised"
WORLD_LETTERS = "wasde"


class Machine:
    """The Terminal of one disk as the steps walk it: which side it is on (None
    before its window opens this boot) and what is in front."""

    def __init__(self):
        self.left, self.side, self.front = None, None, None

    def restart(self):
        self.left = self.side or self.left
        self.side, self.front = None, None

    def take(self, s):
        """None, or why step `s` cannot happen as the walk means it."""
        kind, _, arg = s.partition(":")
        if kind in ("logged", "then", "until", "upto") and OPENED in arg:
            if self.side is None:
                self.side = self.left or "street"
            self.front = "terminal"
        elif kind in ("then", "until") and RAISED in arg:
            self.front = "terminal"
        elif kind in ("then", "until") and ("[TERM-OPEN]" in arg and arg.split(":")[0].endswith(" opened")
                                            or "first frame at" in arg):
            self.front = "other"
        elif s == STEP_KEY and self.front == "terminal":
            self.side = "shell" if self.side == "street" else "street"
        elif s.startswith(SHELL_IN_FRONT) and (self.front, self.side) != ("terminal", "shell"):
            where = "another window is in front" if self.front != "terminal" else f"the Terminal is on the {self.side}"
            return f"waits for the shell in front, but {where}"
        elif kind == "type" and arg and (self.front, self.side) == ("terminal", "street"):
            if arg[0].lower() in WORLD_LETTERS:
                return f"types {arg[:12]!r} on the street, which keeps {arg[0]!r} for walking"
            if arg[0].isascii() and arg[0].isprintable() and arg[0] != " ":
                self.side = "shell"
        return None


def walk(boots):
    """The faults of `boots`: per side, a list of boots of one disk, each
    a list of steps."""
    faults = []
    for side, chain in boots.items():
        m = Machine()
        for b, steps in enumerate(chain, 1):
            if b > 1:
                m.restart()
            for n, s in enumerate(steps, 1):
                why = m.take(s)
                if why:
                    faults.append(f"{side}: boot {b} step {n} {s!r}: {why}")
    return faults


def pair_boots(steps):
    prelude, body = pair.parse(steps)
    out = {}
    for side in pair.sides(steps):
        chain = [list(prelude)]
        for who, s in body:
            if who != side:
                continue
            if s == "restart":
                chain.append([])
            else:
                chain[-1].append(s)
        out[side] = chain
    return out


def kept_boots(root):
    reg = (root / ti.REGISTRY).read_text()
    rows, _ = load(root, reg)
    return {"kept": [lines((root / r.steps).read_text()) for r in kept_chain(rows)]}


def wallet_boots():
    """The boots of the wallet row (tools/wallet_e2e/row.py): the install,
    the first start and the cases it drives, a restart starting the next."""
    sys.path.insert(0, str(ROOT / "tools/wallet_e2e"))
    import row_steps
    chain = [lines((ROOT / "tools/nonos_test_image/kept/install.steps").read_text()), list(row_steps.FIRST)]
    for case in row_steps.STEPS.values():
        if case.get("cannot") or case.get("not_here"):
            continue
        for s in case["steps"]:
            if s == row_steps.RESTART:
                chain[-1] += row_steps.OFF
                chain.append([])
            elif not s.startswith("row:"):
                chain[-1].append(s)
    return {"wallet": chain}


class ShellInFront(unittest.TestCase):
    def test_every_pair_walk_waits_for_the_shell_only_where_it_comes(self):
        listed = pairs.load((ROOT / pairs.REGISTRY).read_text())
        self.assertTrue(listed)
        for p in listed:
            with self.subTest(p.id):
                self.assertEqual(walk(pair_boots(lines((ROOT / p.steps).read_text()))), [])

    def test_the_kept_disk_walks_wait_for_the_shell_only_where_it_comes(self):
        boots = kept_boots(ROOT)
        self.assertEqual(len(boots["kept"]), 3)
        self.assertEqual(walk(boots), [])

    def test_the_wallet_row_waits_for_the_shell_only_where_it_comes(self):
        boots = wallet_boots()
        self.assertGreaterEqual(len(boots["wallet"]), 3, "the install, the first start and a restart")
        self.assertEqual(walk(boots), [])

    def test_a_walk_of_one_machine_waits_for_the_shell_only_where_it_comes(self):
        for f in ("userland/capsule_linux/test/simplex-stick.steps",
                  "userland/capsule_linux/test/simplex-stick-refused.steps"):
            with self.subTest(f):
                self.assertEqual(walk({"one": [lines((ROOT / f).read_text())]}), [])

    def test_the_model_finds_each_way_the_wait_cannot_come(self):
        fresh = ["key:ctrl+alt+t", f"logged:{OPENED}:120", "key:esc", STEP_KEY, SHELL_IN_FRONT + ":60"]
        self.assertEqual(walk({"a": [fresh]}), [])
        # The next boot of the disk opens the Terminal in the shell: Ctrl+` steps out.
        self.assertIn("on the street", walk({"a": [fresh, fresh]})[0])
        raised = ["key:ctrl+alt+t", f"logged:{OPENED}:120", "key:ctrl+alt+t", f"then:{RAISED}:60", "type:simplex"]
        self.assertEqual(walk({"a": [fresh, raised]}), [])
        # Another window in front takes the Ctrl+`.
        other = fresh + ["type:simplex", "key:ret", "until:[TERM-OPEN] SimpleX opened:60", STEP_KEY,
                         SHELL_IN_FRONT + ":60"]
        self.assertIn("another window", walk({"a": [other]})[0])
        # That press reached the other window: raised again, the Terminal is in its shell still.
        back = other[:-1] + ["key:ctrl+alt+t", f"then:{RAISED}:60", "type:simplex"]
        self.assertEqual(walk({"a": [back]}), [])
        # A command typed on the street: s walks, c steps in.
        street = ["key:ctrl+alt+t", f"logged:{OPENED}:120"]
        self.assertIn("keeps 's'", walk({"a": [street + ["type:simplex"]]})[0])
        self.assertTrue(walk({"a": [street + ["type:cpython", STEP_KEY, SHELL_IN_FRONT]]})[0]
                        .endswith("the Terminal is on the street"))

    def test_a_pair_walk_restart_starts_a_new_boot_of_that_side_only(self):
        steps = ["key:ctrl+alt+t", f"logged:{OPENED}:120", STEP_KEY, SHELL_IN_FRONT, "a:restart",
                 f"a:logged:{OPENED}:120", f"a:{STEP_KEY}", f"a:{SHELL_IN_FRONT}", f"b:{STEP_KEY}"]
        boots = pair_boots(steps)
        self.assertEqual(len(boots["a"]), 2)
        self.assertEqual(len(boots["b"]), 1)
        self.assertEqual(len(walk(boots)), 1)


if __name__ == "__main__":
    unittest.main()
