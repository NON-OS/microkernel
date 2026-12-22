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

"""The screen of the menu as text, held to golden files at 80x24 and
160x48, in a search, under a question, and in ASCII for a terminal without
Unicode. NONOS_MENU_GOLDEN=write writes the files again from the screens."""

import os
import unittest

from nonos_menu import sample
from nonos_menu.model import SECTIONS
from nonos_menu.view import TextCanvas, render

GOLDEN = os.path.join(os.path.dirname(os.path.abspath(__file__)), "golden")


def screen(m, w, h, ascii=False):
    cv = TextCanvas(w, h, ascii=ascii)
    render(cv, m)
    return "\n".join(cv.lines()) + "\n"


def drivers_on_usb_hid():
    m = sample.model()
    m.section = SECTIONS.index("Drivers")
    m.cursor["Drivers"] = next(i for i, it in enumerate(m.items()) if it.key == "driver-usb-hid")
    return m


def searching():
    m = sample.model()
    for k in ["/", "u", "s", "b"]:
        m.key(k)
    return m


def asking():
    m = drivers_on_usb_hid()
    m.toggle("driver-xhci")
    return m


SCREENS = {
    "main-80x24": (sample.model, 80, 24, False),
    "main-160x48": (sample.model, 160, 48, False),
    "drivers-160x48": (drivers_on_usb_hid, 160, 48, False),
    "search-80x24": (searching, 80, 24, False),
    "ask-80x24": (asking, 80, 24, False),
    "ascii-80x24": (sample.model, 80, 24, True),
}


class Screens(unittest.TestCase):
    def test_each_screen_is_its_golden_file(self):
        write = os.environ.get("NONOS_MENU_GOLDEN") == "write"
        for name, (make, w, h, ascii) in SCREENS.items():
            got = screen(make(), w, h, ascii)
            path = os.path.join(GOLDEN, name + ".txt")
            if write:
                os.makedirs(GOLDEN, exist_ok=True)
                with open(path, "w", encoding="utf-8") as f:
                    f.write(got)
                continue
            with open(path, encoding="utf-8") as f:
                self.assertEqual(got, f.read(), f"{name}: NONOS_MENU_GOLDEN=write after a change meant")

    def test_every_screen_fills_its_size_and_no_more(self):
        for name, (make, w, h, ascii) in SCREENS.items():
            lines = screen(make(), w, h, ascii).splitlines()
            self.assertEqual(len(lines), h, name)
            self.assertTrue(all(len(line) <= w for line in lines), name)

    def test_the_header_carries_the_name_profile_and_summary(self):
        top = screen(sample.model(), 160, 48).splitlines()[0]
        for part in ("N\u00d8NOS 0.9.4", "profile custom", "6 of 11 capsules on", "saved"):
            self.assertIn(part, top)
        m = sample.model()
        m.toggle("clock")
        self.assertIn("1 unsaved change", screen(m, 160, 48).splitlines()[0])

    def test_the_help_pane_names_what_an_item_needs_and_its_source(self):
        text = screen(drivers_on_usb_hid(), 160, 48)
        for part in ("is the USB HID class", "Needs one of: driver-xhci,", "Bus: USB devices",
                     "Source: userland/capsule_driver_usb_hid/Capsule.mk"):
            self.assertIn(part, text)

    def test_ascii_draws_no_character_past_seven_bits(self):
        self.assertTrue(screen(sample.model(), 80, 24, ascii=True).isascii())


if __name__ == "__main__":
    unittest.main()
