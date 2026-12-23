# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""How a page becomes what a terminal takes: what the terminal says it can do,
its colours, the cells, the pictures, and the keys in the bytes it sends."""

import os
import re
import sys
import unittest

from nonos_menu import able, paint, pictures, sample
from nonos_menu.canvas import Canvas, wrapped
from nonos_menu.keys import decode
from nonos_menu.theme import DARK, LIGHT, Theme, ascii_only

KITTY = b"\x1b_Gi=7999;OK\x1b\\\x1b[6;18;9t\x1bP1$r0;48;2;1;2;3m\x1b\\\x1b]11;rgb:0a0a/0b0b/0d0d\x1b\\\x1b[?62;c"
PLAIN = b"\x1b[?62;c"
XTERM = {"TERM": "xterm-256color"}


def asked(answer, env=XTERM, plain=False):
    """(Able, what was sent to the terminal), for a terminal that answers so."""
    r, w = os.pipe()
    back, out = os.pipe()
    os.write(w, answer)
    got = able.ask(r, out, env, plain)
    os.close(out)
    sent = b""
    while True:
        some = os.read(back, 4096)
        if not some:
            break
        sent += some
    for fd in (r, w, back):
        os.close(fd)
    return got, sent


class Able(unittest.TestCase):
    def test_pictures_only_where_the_terminal_says_yes(self):
        for answer, way, colours in ((KITTY, "pictures", 24), (KITTY.replace(b";OK", b";ENOTSUPPORTED:no"), "plain", 24),
                                     (KITTY.replace(b"\x1b[6;18;9t", b""), "plain", 24), (PLAIN, "plain", 256), (b"", "plain", 256)):
            got, _ = asked(answer)
            self.assertEqual((got.way, got.colours), (way, colours), answer)

    def test_nothing_is_asked_of_a_terminal_that_is_to_stay_plain(self):
        for env, plain in ((dict(XTERM, NO_COLOR="1"), False), (XTERM, True), ({"TERM": "linux"}, False), ({"TERM": "vt100"}, False)):
            got, sent = asked(KITTY, env, plain)
            self.assertEqual((got.way, sent), ("bare", b""), env)

    def test_a_silent_terminal_costs_a_tenth_of_a_second(self):
        clock = iter([0, 0.05, 0.11, 0.2, 0.3])
        r, w = os.pipe()
        got = able.ask(r, w, {"TERM": "xterm"}, now=lambda: next(clock))
        self.assertEqual((got.way, got.colours), ("bare", 16))
        os.close(r)
        os.close(w)

    def test_what_was_typed_meanwhile_is_kept(self):
        self.assertEqual(asked(b"q" + KITTY + b"s")[0].typed, b"qs")

    def test_light_is_what_the_terminal_or_the_person_says(self):
        white = KITTY.replace(b"rgb:0a0a/0b0b/0d0d", b"rgb:ffff/ffff/ffff")
        for answer, env, light in ((KITTY, {}, False), (white, {}, True), (white, {"NONOS_MENU_THEME": "dark"}, False),
                                   (KITTY, {"NONOS_MENU_THEME": "light"}, True), (PLAIN, {"COLORFGBG": "0;15"}, True)):
            self.assertEqual(asked(answer, {**XTERM, **env})[0].light, light, (answer, env))


class Colours(unittest.TestCase):
    def test_text_can_be_read_on_its_page_its_band_and_its_panel(self):
        def light(rgb):
            part = [v / 255 / 12.92 if v <= 10 else ((v / 255 + 0.055) / 1.055) ** 2.4 for v in rgb]
            return 0.2126 * part[0] + 0.7152 * part[1] + 0.0722 * part[2]
        for theme in (Theme(24, False), Theme(24, True)):
            for tones in ((), ("band",), ("panel",)):
                back = light(theme.mix(theme.of["page"], tones))
                for role in ("paper", "soft", "dim", "on", "weak"):
                    a, b = sorted((light(theme.of[role]), back))
                    self.assertGreaterEqual((b + 0.05) / (a + 0.05), 4.5, (theme.light, tones, role))

    def test_a_warning_alone_is_amber(self):
        for of in (DARK, LIGHT):
            self.assertEqual([r for r, c in of.items() if isinstance(c[0], int) and r != "page" and c[0] > c[2] + 60], ["weak"])

    def test_few_colours_reverse_what_is_marked(self):
        for colours in (0, 16):
            t = Theme(colours)
            self.assertIn("7", t.few("paper", True, ["band"])[2:-1].split(";"))
            self.assertNotEqual(t.few("weak", False, []), t.few("soft", False, []))
        self.assertEqual(Theme(0).few("on", False, []), "\x1b[0m")

    def test_ascii_where_the_glyphs_are_not_there(self):
        for env, want in (({"LANG": "C.UTF-8"}, False), ({"LANG": "C"}, True), ({"LC_ALL": "en_US.utf8", "LANG": "C"}, False),
                          ({"LANG": "C.UTF-8", "TERM": "linux"}, True), ({"LANG": "C.UTF-8", "NONOS_MENU_ASCII": "1"}, True)):
            self.assertIs(ascii_only(env, "linux"), want, env)
        self.assertFalse(ascii_only({}, "darwin"))


class Cells(unittest.TestCase):
    def test_a_text_that_is_cut_or_over_another_is_a_fault(self):
        cv = Canvas(10, 2)
        cv.put(0, 0, "whole")
        self.assertEqual(cv.faults, [])
        cv.put(2, 0, "over")
        cv.put(6, 1, "too long")
        cv.put(0, 5, "below")
        self.assertEqual(len([f for f in cv.faults if f.startswith("cut")]), 2)
        self.assertTrue([f for f in cv.faults if f.startswith("over")])

    def test_wide_and_control_characters_take_one_cell(self):
        cv = Canvas(12, 1)
        cv.put(0, 0, "a\x1b漢e\u0301Ø")
        self.assertEqual(cv.lines(), ["a ?e?Ø"])

    def test_lines_break_between_words_and_long_paths_at_a_slash(self):
        self.assertEqual(wrapped("one two three", 7), ["one two", "three"])
        self.assertEqual(wrapped("at /usr/share/OVMF/CODE.fd", 14), ["at /usr/share/", "OVMF/CODE.fd"])
        for line in wrapped("x" * 50 + " y", 7):
            self.assertLessEqual(len(line), 7)


class Pictures(unittest.TestCase):
    def names(self):
        return [n[:-4] for n in os.listdir(pictures.HERE) if n.endswith(".png")]

    def test_the_files_are_plain_and_hold_nothing_but_the_picture(self):
        total = 0
        for name in self.names():
            data = pictures.read(name)
            total += len(data)
            self.assertLessEqual({n for n, _ in pictures.chunks(data)}, {b"IHDR", b"PLTE", b"tRNS", b"IDAT", b"IEND"}, name)
            w, h, rows = pictures.dots(data) if name != "letters" else pictures.plain(data)
            self.assertEqual({len(r) for r in rows}, {w}, name)
        self.assertLess(total, 1_000_000)

    def test_each_page_draws_with_every_way(self):
        a = sample.app("Desktop")
        for way, theme in (("plain", Theme(24)), ("plain", Theme(24, True)), ("bare", Theme(256)), ("bare", Theme(16)), ("bare", Theme(0)),
                           ("pictures", Theme(24)), ("pictures", Theme(24, True))):
            for a.stage in ("start", "page"):
                cv = sample.drawn(a, 100, 30)
                sent = paint.placements(cv, theme, (9, 18)) if way == "pictures" else []
                lines = paint.rows(cv, theme, way)
                self.assertEqual(len(lines), 30)
                plain = [re.sub(r"\x1b\[[0-9;]*m", "", line) for line in lines]
                self.assertTrue(all(len(p) <= 100 for p in plain), way)
                if way != "pictures":
                    self.assertIn("NØNOS", "".join(plain))
                self.assertEqual(bool(sent), way == "pictures")
                self.assertEqual(len({n for n, *_ in sent}), len({n for n, *_ in sent if n}))
                if theme.colours == 0:
                    self.assertLessEqual(set(re.findall(r"\x1b\[([0-9;]*)m", "".join(lines))), {"0", "0;1", "0;4", "0;1;4", "0;7", "0;1;7"})

    def test_a_page_with_a_list_can_be_copied_as_text(self):
        """No glyph of the light stands beside the words."""
        a = sample.app("Desktop")
        cv = sample.drawn(a, 100, 30)
        lines = [re.sub(r"\x1b\[[0-9;]*m", "", line) for line in paint.rows(cv, Theme(24), "plain")]
        self.assertFalse(set("".join(lines)) & set(pictures.QUARTERS[1:-1]))
        self.assertEqual([line.rstrip() for line in lines], cv.lines())

    def test_a_title_is_the_picture_of_its_letters_or_none(self):
        data = pictures.title("Security", 60, (1, 2, 3))
        self.assertGreater(pictures.size(data)[0], 100)
        self.assertGreater(pictures.title_cells("Security", 60, (9, 18)), 5)
        self.assertEqual(pictures.title("漢", 60, (1, 2, 3)), b"")
        for g in sample.GOALS:
            a = sample.app(g.name)
            for name in sample.index.PAGES:
                self.assertTrue(pictures.title_cells(sample.index.page(a, name).title, 60, (9, 18)), name)


class Keys(unittest.TestCase):
    def test_every_split_of_the_bytes_gives_the_same_keys(self):
        data = "\x1b[A\x1bOBq\x1b[5~é\t\x1b[<0;5;7M\x1b[<65;1;1M".encode() + KITTY + b"\x1b[Z"
        want = ["up", "down", "q", "pgup", "é", "tab", ("click", 4, 6), "down", "backtab"]
        for cut in range(len(data) + 1):
            first, rest = decode(data[:cut])
            self.assertEqual(first + decode(rest + data[cut:], final=True)[0], want, cut)

    def test_a_lone_escape_waits_for_its_end(self):
        self.assertEqual(decode(b"\x1b"), ([], b"\x1b"))
        self.assertEqual(decode(b"\x1b", final=True), (["esc"], b""))
        self.assertEqual(decode(b"\x1b[", final=True), ([], b""))

    def test_a_paste_is_one_thing_whatever_is_in_it(self):
        self.assertEqual(decode(b"\x1b[200~s\x1b[Aq\ty\x1b[201~q"), ([("paste", "s[Aqy"), "q"], b""))
        self.assertEqual(decode(b"\x1b[200~first\rsecond\x1b[201~"), ([("paste", "first")], b""), "one line, and no Enter")
        for cut in range(1, 13):
            data = b"\x1b[200~sq\x1b[201~"
            first, rest = decode(data[:cut])
            self.assertEqual(first + decode(rest + data[cut:])[0], [("paste", "sq")], cut)
        self.assertEqual(decode(b"\x1b[200~sq", final=True), ([], b"\x1b[200~sq"), "never keys, however slow it comes")
        self.assertEqual(decode(b"\x1b[200~sq\x03"), (["ctrl-c"], b""))


if __name__ == "__main__":
    unittest.main()
