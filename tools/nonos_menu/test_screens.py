# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every page at three sizes, cell for cell and role for role, against
golden/. After a change that is meant, write them anew and read the diff:

    python3 tools/nonos_menu/test_screens.py --write"""

import os
import sys
import tempfile
import unittest

if __name__ == "__main__":
    sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_menu.app import PAGES
from nonos_menu.canvas import Canvas
from nonos_menu.draw import LEAST, screen
from nonos_menu.loop import press
from nonos_menu.sample import START, app, machine

GOLDEN = os.path.join(os.path.dirname(os.path.abspath(__file__)), "golden")
SIZES = ((80, 24), (120, 36), (160, 48))
# name: (keys, the arguments of app(), the sizes)
SCENES = {
    "start": ("", {}, SIZES),
    "start-empty": ("", {"saved": None}, SIZES[:1]),
    "start-poor": ("", {"now": machine(nix=False, free_gb=9, kvm=False)}, SIZES[:1]),
    "profile": ("2", {"names": ["mine"]}, SIZES),
    "components": ("3 down space down down down space", {}, SIZES),
    "search": ("3 / u s b", {}, SIZES[:1]),
    "machine": ("4 down right", {}, SIZES),
    "security": ("5 down down down space", {}, SIZES),
    "review": ("3 down space 4 right 6", {}, SIZES),
    "refused": ("3 / n e t - r a w enter space 6", {}, SIZES[:1]),
    "run": ("7 down down", {}, SIZES),
    "help": ("?", {}, SIZES[:2]),
    "ask": ("3 down space q", {}, SIZES[:1]),
}
assert {p.lower() for p in PAGES} <= set(SCENES)


def shown(name, size, ascii_only=False):
    keys, how, _ = SCENES[name]
    with tempfile.TemporaryDirectory() as d:
        a = app(d, **how)
        for key in keys.split():
            press(a, " " if key == "space" else key)
        cv = Canvas(*size, ascii_only=ascii_only)
        screen(cv, a)
    return cv


def text(cv):
    return "\n".join(cv.lines() + ["-" * cv.w] + cv.roles()) + "\n"


class Screens(unittest.TestCase):
    def test_each_screen_is_the_golden_one(self):
        wanted = set()
        for name, (_, _, sizes) in SCENES.items():
            for size in sizes:
                file = f"{name}-{size[0]}x{size[1]}.txt"
                wanted.add(file)
                with self.subTest(file), open(os.path.join(GOLDEN, file), encoding="utf-8") as f:
                    self.assertEqual(text(shown(name, size)).splitlines(), f.read().splitlines())
        self.assertEqual(set(os.listdir(GOLDEN)), wanted, "a golden screen no scene draws")

    def test_ascii_has_the_same_layout_and_no_other_character(self):
        for name, (_, _, sizes) in SCENES.items():
            plain = shown(name, sizes[0], True)
            self.assertTrue(all(" " <= ch <= "~" for line in plain.lines() for ch in line), name)
            if name not in ("help",):
                full = shown(name, sizes[0])
                self.assertEqual([len(l) for l in plain.lines()[:-1]], [len(l) for l in full.lines()[:-1]], name)

    def test_every_size_draws_and_says_when_it_is_too_small(self):
        for name in SCENES:
            for size in ((1, 1), (LEAST[0] - 1, 40), LEAST, (109, 30), (110, 44), (131, 43), (132, 40), (300, 90)):
                cv = shown(name, size)
                small = size[0] < LEAST[0] or size[1] < LEAST[1]
                if size[0] > 30:
                    self.assertEqual(any("This window is" in l for l in cv.lines()), small, (name, size))

    def test_every_state_is_a_word_or_a_mark_and_never_a_colour_alone(self):
        cv = shown("components", (120, 36))
        self.assertTrue(any("●" in l for l in cv.lines()) and any("○" in l for l in cv.lines()))
        rows = [l for l in shown("run", (160, 48)).lines() if "make " in l]
        for state in ("ready", "not yet"):
            self.assertTrue(any(state in l for l in rows), state)

    def test_help_and_quit_are_always_on_the_last_line(self):
        for name in ("start", "profile", "components", "machine", "security", "review", "run"):
            last = shown(name, (80, 24)).lines()[-1]
            self.assertIn("? keys   q quit", last, name)


class Sample(unittest.TestCase):
    def test_the_scenes_start_from_a_saved_choice(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(app(d).saved, START)


if __name__ == "__main__":
    if sys.argv[1:] == ["--write"]:
        os.makedirs(GOLDEN, exist_ok=True)
        for old in os.listdir(GOLDEN):
            os.unlink(os.path.join(GOLDEN, old))
        for scene, (_, _, sizes_) in SCENES.items():
            for wh in sizes_:
                with open(os.path.join(GOLDEN, f"{scene}-{wh[0]}x{wh[1]}.txt"), "w", encoding="utf-8") as out:
                    out.write(text(shown(scene, wh)))
    else:
        unittest.main()
