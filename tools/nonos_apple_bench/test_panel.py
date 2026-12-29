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
"""The panel read back as text, drawn as both consoles draw it."""

import struct
import unittest
import zlib

from . import font, judge, panel

WIDTH, HEIGHT, STRIDE = 640, 200, 640 * 4 + 64
GLYPHS = font.glyphs()
ROWS = {char: rows for rows, char in GLYPHS.items()}
WHITE, BLUE = 0x3FFF_FFFF, 0x3FF
BAND = 0x24 << 22 | 0x2C << 12 | 0x48 << 2


class Screen:
    def __init__(self, ground=0):
        self.raw = bytearray(struct.pack("<I", ground) * (STRIDE * HEIGHT // 4))

    def draw(self, x, y, text, colour=WHITE):
        for i, char in enumerate(text):
            self.glyph(x + 16 * i, y, ROWS[char], colour)
        return self

    def glyph(self, x, y, rows, colour=WHITE):
        for dy in range(32):
            for dx in range(16):
                if rows[dy // 2] >> 7 - dx // 2 & 1:
                    struct.pack_into("<I", self.raw, (y + dy) * STRIDE + (x + dx) * 4, colour)

    def text(self):
        return panel.text(bytes(self.raw), WIDTH, HEIGHT, STRIDE, GLYPHS)


class Text(unittest.TestCase):
    def test_every_character_of_the_font_is_read(self):
        chars = "".join(sorted(set(ROWS) - {" "}))
        screen = Screen()
        for i in range(0, len(chars), 38):
            screen.draw(0, 32 * (i // 38), chars[i:i + 38])
        self.assertEqual("".join(screen.text()), chars)
        self.assertIn("\u00d8", chars)

    def test_rows_of_either_console_are_found_at_any_height(self):
        screen = Screen().draw(0, 0, "SoC t0x8142").draw(48, 37, "[INIT] Capsules spawned").draw(0, 73, "[OK] x", BLUE)
        self.assertEqual(screen.text(), ["SoC t0x8142", "   [INIT] Capsules spawned", "[OK] x"])

    def test_the_ground_of_the_stop_screen_is_not_ink(self):
        self.assertEqual(Screen(BAND).draw(48, 40, "refused").text(), ["   refused"])

    def test_a_glyph_that_is_not_in_the_font_is_marked_and_not_guessed(self):
        screen = Screen().draw(0, 10, "code 20 seen")
        screen.glyph(16 * 6, 10, bytes([0, 0x81] * 8))
        self.assertEqual(screen.text(), ["code 2\ufffd seen"])

    def test_a_picture_is_no_text_and_a_dark_panel_has_none(self):
        screen = Screen()
        for x in range(0, 320, 16):
            screen.glyph(x, 20, bytes([0xAA, 0x55] * 8))
        self.assertEqual((screen.text(), Screen().text()), ([], []))

    def test_the_picture_holds_each_channel_in_place(self):
        raw = struct.pack("<2I", 0xFF << 22 | 0x80 << 12 | 1 << 2, 0) + bytes(8)
        out = panel.png(raw, 1, 2, 8)
        body = zlib.decompress(out[out.index(b"IDAT") + 4:out.index(b"IEND") - 8])
        self.assertEqual(body, bytes([0, 0xFF, 0x80, 1, 0, 0, 0, 0]))


class Verdict(unittest.TestCase):
    KERNEL = [(0xFFFF8001094A20E4, 1)]
    GOOD = ["   [INIT] Capsules spawned", "[CENSUS] summary up=0"]

    def test_a_run_passes_only_past_the_spawns_and_still_running(self):
        self.assertEqual(judge.judge(self.GOOD, True, self.KERNEL), [])
        self.assertIn("ended before", judge.judge(self.GOOD, False, [])[0])
        self.assertIn("last line: [AIC] up", judge.judge(["[AIC] up"], True, self.KERNEL)[0])
        self.assertIn("last line: none", judge.judge([], True, self.KERNEL)[0])
        lit = panel.png(bytes(range(256)) * 64, 64, 64, 256)
        self.assertEqual(judge.judge([], True, self.KERNEL, lit), [])
        self.assertIn("one colour", judge.judge([], True, self.KERNEL, panel.png(bytes(16384), 64, 64, 256))[0])
        gradient = b"".join((i % 80 << 12).to_bytes(4, "little") for i in range(4096))
        self.assertIn("as under the boot splash", judge.judge([], True, self.KERNEL, panel.png(gradient, 64, 64, 256))[0])
        white = panel.png(b"\xff\xff\xff\x3f" * 4096, 64, 64, 256)
        self.assertIn("one colour", judge.judge([], True, self.KERNEL, white)[0])
        self.assertIn("no registers", judge.judge(self.GOOD, True, [])[0])

    def test_a_log_on_the_panel_is_not_a_desktop(self):
        lit = panel.png(bytes(range(256)) * 64, 64, 64, 256)
        said = judge.judge(["boot", *self.GOOD], True, self.KERNEL, lit)
        self.assertEqual(said, ["the panel shows the log and no desktop: [CENSUS] summary up=0"])
        self.assertEqual(judge.judge(["Trash [2]"], True, self.KERNEL, lit), [])

    def test_a_core_that_took_a_trap_to_el2_fails_a_panel_that_says_all_is_well(self):
        parked = [*self.KERNEL, (0x1010008EC, 2), (0x1010008EC, 2)]
        self.assertEqual(judge.judge(self.GOOD, True, parked), ["the core left the kernel for EL2, at 0x1010008ec"])
        self.assertEqual(judge.judge(self.GOOD, True, [(0x4000, 0)]), [])

    def test_a_refusal_or_a_stop_fails_a_run_that_says_it_ended_its_spawns(self):
        for line in ("[BOOT-ATTEST] bootloader refused, code 4",
                     "[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer",
                     "[INIT] capsule spawn incomplete: 1 failed",
                     "[TRAP] KERNEL FATAL TRAP: Unhandled Synchronous", "[FATAL] out of memory",
                     "no kernel is carried; stopped here (status 0x50)"):
            with self.subTest(line=line):
                self.assertEqual(judge.judge(self.GOOD + [line], True, self.KERNEL), [f"the panel says: {line}"])


if __name__ == "__main__":
    unittest.main()
