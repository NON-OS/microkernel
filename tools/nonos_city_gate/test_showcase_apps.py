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
"""The showcase apps and text size are the desktop: every name it
types is one the shell launches, its chords are those of the input router, and
the keys that set the text size reach the row Settings draws it in and
wait for the line Settings says when it stores it."""

import os
import re
import unittest

from nonos_city_gate.showcase_apps import APPS, SIZES, screens, stored, text_size_steps

HERE = os.path.dirname(os.path.abspath(__file__))
USERLAND = os.path.join(HERE, "../../userland")


def read(path):
    with open(os.path.join(USERLAND, path)) as f:
        return f.read()


class Apps(unittest.TestCase):
    def test_the_terminal_is_brought_forward_by_the_routers_chord_over_focus(self):
        from nonos_city_gate.run import TERMINAL_CHORD
        from nonos_city_gate.showcase import SCREENS
        self.assertEqual(TERMINAL_CHORD, "ctrl+alt+t")
        chord = read("capsule_input_router/src/route/chord.rs")
        self.assertIn("let t = code == KEY_T || code == KEY_T_UP;", chord)
        self.assertIn("kind == KEY_DOWN && t && flags & MOD_CTRL != 0 && flags & MOD_ALT != 0", chord)
        self.assertIn("if escape::is_terminal_chord(kind, code, flags) {",
                      read("capsule_desktop_shell/src/server/input/chords.rs"))
        # Ctrl+` is the Terminal and the key of the City, which the app
        # with focus takes: no step may press it.
        steps = [s for _, st in list(APPS.values()) + SCREENS for s in st if s[0] == "key"]
        self.assertTrue(steps)
        self.assertFalse([s for s in steps if "grave" in s[1]])
        for name in ("run.py", "showcase_desk.py"):
            with open(os.path.join(HERE, name)) as f:
                self.assertNotIn("grave", f.read(), name)

    def test_every_typed_name_is_one_the_shell_launches(self):
        labels = {l.lower() for l in re.findall(r'tile\(LauncherIcon::\w+, b"([^"]+)"', read("capsule_desktop_shell/src/state/apps/table.rs"))}
        for _, steps in APPS.values():
            for s in steps:
                if s[0] == "open":
                    self.assertIn(s[1], labels)

    def test_the_chords_are_the_routers(self):
        chord = read("capsule_input_router/src/route/chord.rs")
        self.assertIn("const KEY_SPACE: u32 = 0x20;", chord)
        self.assertIn("pub fn is_launchpad_chord", chord)
        self.assertIn("const KEY_L: u32 = b'l' as u32;", chord)
        self.assertEqual(APPS["launchpad"][1], [("key", "meta_l+spc")])
        self.assertEqual(APPS["lock"][1], [("key", "meta_l+l")])

    def test_the_desktop_comes_first_and_the_lock_last(self):
        names = [n for n, _ in screens(["lock", "files", "city"])]
        self.assertEqual(names, ["desktop", "files", "city", "lock"])
        with self.assertRaises(ValueError):
            screens(["files", "nothing"])

    def test_the_text_size_keys_reach_its_row_and_wait_for_its_line(self):
        sections = re.findall(r"Section::(\w+),", read("capsule_settings/src/settings/section.rs").split("SECTIONS")[1])
        self.assertEqual(sections.index("Appearance"), 5)
        rows = re.findall(r"Row::Field\(Field::(\w+)\)", read("capsule_settings/src/settings/schema/blocks/appearance.rs"))
        self.assertEqual(rows.index("FontSize"), 3)
        keys = text_size_steps(SIZES["largest"])
        self.assertEqual(keys.count(("key", "tab")), 5)
        self.assertEqual(keys.count(("key", "down")), 3)
        self.assertEqual(keys.count(("key", "right")), 6)
        self.assertIn(("stored", 7), keys)
        said = read("capsule_settings/src/settings/event/adjust_u8.rs")
        self.assertIn('text(b"text size step ")', said)
        self.assertIn('text(b" of ")', said)
        self.assertTrue(stored("[SETTINGS] text size step 7 of 7\n", 7))
        self.assertFalse(stored("[SETTINGS] text size step 6 of 7\n", 7))


if __name__ == "__main__":
    unittest.main()
