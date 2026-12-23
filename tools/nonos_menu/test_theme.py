# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bytes that become keys, the colours of each kind of terminal, and the
cells a page is drawn in."""

import unittest

from nonos_menu import keys, theme
from nonos_menu.canvas import Canvas, clean


class Keys(unittest.TestCase):
    def test_every_split_of_the_bytes_gives_the_same_keys(self):
        data = b"a\x1b[A\x1bOB\x1b[5~\xc3\xa9\r\x7f\x1b[Z\x1b[200~\x03z"
        want = ["a", "up", "down", "pgup", "é", "enter", "backspace", "backtab", "ctrl-c", "z"]
        for cut in range(len(data) + 1):
            first, rest = keys.decode(data[:cut])
            second, rest = keys.decode(rest + data[cut:])
            self.assertEqual((first + second, rest), (want, b""), cut)

    def test_both_forms_of_an_arrow(self):
        for lead in (b"\x1b[", b"\x1bO"):
            self.assertEqual(keys.decode(b"".join(lead + bytes([c]) for c in b"ABCDHF"))[0],
                             ["up", "down", "right", "left", "home", "end"])

    def test_a_lone_escape_waits_for_its_end(self):
        self.assertEqual(keys.decode(b"\x1b"), ([], b"\x1b"))
        self.assertEqual(keys.decode(b"\x1b", final=True), (["esc"], b""))
        self.assertEqual(keys.decode(b"\x1bq"), (["esc", "q"], b""))
        self.assertEqual(keys.decode(b"\x1b[1", final=True), ([], b""))
        self.assertEqual(keys.decode(b"\x1b\x1b[A"), (["esc", "up"], b""))


class Colours(unittest.TestCase):
    def test_the_environment_picks_the_depth_and_the_theme(self):
        for env, depth in (({"TERM": "xterm-256color", "COLORTERM": "truecolor"}, 24), ({"TERM": "xterm-256color"}, 256),
                           ({"TERM": "xterm"}, 16), ({"TERM": "xterm-256color", "NO_COLOR": "1"}, 0), ({"TERM": "vt100"}, 0),
                           ({"TERM": "xterm-256color", "NO_COLOR": ""}, 256)):
            self.assertEqual(theme.depth(env), depth, env)
        for env, light in (({}, False), ({"COLORFGBG": "0;15"}, True), ({"COLORFGBG": "15;0"}, False),
                           ({"COLORFGBG": "0;15", "NONOS_MENU_THEME": "dark"}, False), ({"NONOS_MENU_THEME": "light"}, True)):
            self.assertEqual(theme.light(env), light, env)

    def test_ascii_where_the_glyphs_are_not_there(self):
        for env, platform, plain in (({"LANG": "en_US.UTF-8"}, "linux", False), ({"LANG": "C"}, "linux", True), ({}, "linux", True),
                                     ({}, "darwin", False), ({"LANG": "en_US.utf8", "TERM": "linux"}, "linux", True),
                                     ({"LC_ALL": "C", "LANG": "en_US.UTF-8"}, "linux", True),
                                     ({"LANG": "en_US.UTF-8", "NONOS_MENU_ASCII": "1"}, "linux", True)):
            self.assertEqual(theme.ascii_only(env, platform), plain, env)
        self.assertEqual(clean("NØNOS ● é 語\t…", True), "NONOS x ? ? ~")
        self.assertEqual(clean("語a\u0301\x1b"), "?a? ")

    def test_text_can_be_read_on_its_background(self):
        def light(rgb):
            part = [(c / 255 / 12.92) if c / 255 <= 0.03928 else ((c / 255 + 0.055) / 1.055) ** 2.4 for c in rgb]
            return 0.2126 * part[0] + 0.7152 * part[1] + 0.0722 * part[2]
        for is_light in (False, True):
            t = theme.Theme(24, is_light)
            for role in t.codes:
                fg, bg, _ = t.rgb(role)
                a, b = sorted((light(fg), light(bg)), reverse=True)
                if role != "rule":
                    self.assertGreaterEqual((a + 0.05) / (b + 0.05), 4.5, (role, is_light))

    def test_danger_alone_is_amber(self):
        for is_light in (False, True):
            t = theme.Theme(24, is_light)
            amber = theme.COLOURS["amber"][0]
            self.assertEqual({r for r in t.codes if amber in t.rgb(r)[:2]}, {"danger", "danger+"})

    def test_each_depth_has_a_code_for_each_role_and_the_selected_row_differs(self):
        for depth in (0, 16, 256, 24):
            for is_light in (False, True):
                codes = theme.Theme(depth, is_light).codes
                self.assertEqual(set(codes), set(theme.DARK))
                for role in ("text", "dim", "title", "accent", "key"):
                    self.assertNotEqual(codes[role], codes[role + "+"], (depth, role))
                self.assertNotEqual(codes["danger"], codes["text"], depth)


class Cells(unittest.TestCase):
    def test_text_is_cut_at_the_width_and_the_edge(self):
        cv = Canvas(10, 2)
        self.assertEqual(cv.put(0, 0, "twelve chars"), 10)
        self.assertEqual(cv.put(1, 0, "abcdef", width=4), 4)
        self.assertEqual(cv.put(5, 0, "below"), 0)
        self.assertEqual(cv.lines(), ["twelve ch…", "abc…"])


if __name__ == "__main__":
    unittest.main()
