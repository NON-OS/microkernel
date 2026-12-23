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
"""The rules of the showcase judge, on P6 frames made here and logs as the
kernel and app_skeleton write them."""

import os
import tempfile
import unittest

from nonos_city_gate.showcase_apps import APPS, WINDOWS, waited
from nonos_city_gate.showcase_judge import against, exited, own, said, up

HERE = os.path.dirname(os.path.abspath(__file__))
W, H = 64, 32
FILES = ("File Manager", "app.file_manager")
SHOWN = "[APP] File Manager: first frame at 1916x994\n"


def frame(box):
    """A P6 frame: a gradient, with rows [box) painted white."""
    px = bytearray()
    for y in range(H):
        for x in range(W):
            px += b"\xff\xff\xff" if box[0] <= y < box[1] else bytes((x * 4, y * 8, 90))
    return b"P6\n%d %d\n255\n" % (W, H) + bytes(px)


def shot(screen, verdict="passed: shows a picture"):
    return {"screen": screen, "file": f"{screen}.ppm", "verdict": verdict}


class Judge(unittest.TestCase):
    def test_the_line_waited_for_is_the_one_app_skeleton_says(self):
        with open(os.path.join(HERE, "../../userland/app_skeleton/src/log_line.rs")) as f:
            self.assertIn('Line::new(b"APP").text(title).text(b": first frame at ")', f.read())
        with open(os.path.join(HERE, "../../src/process/exit/end_note.rs")) as f:
            self.assertIn('"[EXIT] {} status {}: {}{}"', f.read())

    def test_an_app_is_up_from_its_first_frame_until_it_exits(self):
        self.assertFalse(up("", *FILES))
        self.assertTrue(up(SHOWN, *FILES))
        gone = SHOWN + "[EXIT] app.file_manager status 11: killed by a fault\n"
        self.assertFalse(up(gone, *FILES))
        self.assertTrue(up(gone + SHOWN, *FILES), "opened again after it ended")
        self.assertTrue(up(SHOWN + "[EXIT] code=1 app.file_manager_helper\n", *FILES))

    def test_an_exit_names_the_service_whole(self):
        self.assertTrue(exited("[EXIT] code=3 app.city\n", "app.city"))
        self.assertFalse(exited("[EXIT] code=3 app.city_neon\n", "app.city"))
        self.assertFalse(exited("app.city said nothing\n", "app.city"))

    def test_every_app_shot_waits_for_its_own_window_by_its_title(self):
        for name, (screen, steps) in APPS.items():
            got = waited(screen, steps)
            if screen in WINDOWS:
                self.assertEqual(got[-1], ("shown",) + WINDOWS[screen], name)
            else:
                self.assertEqual(got, steps, name)
        self.assertEqual(WINDOWS["settings"][0], "NØNOS Settings".encode().decode("latin1"))

    def test_a_shot_of_an_exited_app_fails_naming_the_rule(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "files.ppm")
            with open(path, "wb") as f:
                f.write(frame((0, 4)))
            self.assertEqual(own(path, SHOWN, FILES)[1], None)
            passed, fail = own(path, SHOWN + "[EXIT] code=1 app.file_manager\n", FILES)
            self.assertEqual(passed, ["shows a picture"])
            self.assertIn("app.file_manager exited before the shot", fail)
            self.assertTrue(said(passed, fail).startswith("FAILED: app.file_manager exited"))

    def test_an_app_shot_equal_to_the_desktop_fails(self):
        frames = {"desktop.ppm": frame((0, 0)), "files.ppm": frame((0, 0)), "browser.ppm": frame((0, 16))}
        shots = [shot("desktop"), shot("files"), shot("browser")]
        against(shots, frames.__getitem__)
        self.assertEqual(shots[0]["verdict"], "passed: shows a picture")
        self.assertTrue(shots[1]["verdict"].startswith("FAILED: equal to the desktop but for 0.0%"))
        self.assertTrue(shots[2]["verdict"].startswith("passed: shows a picture; differs from the desktop over"))
        self.assertIn("differs from every other screen, least", shots[2]["verdict"])

    def test_identical_shots_of_two_screens_fail(self):
        frames = {"desktop.ppm": frame((0, 0)), "files.ppm": frame((0, 8)), "browser.ppm": frame((0, 8))}
        shots = [shot("desktop"), shot("files"), shot("browser")]
        against(shots, frames.__getitem__)
        self.assertIn("FAILED: the same picture as browser", shots[1]["verdict"])
        self.assertIn("FAILED: the same picture as files", shots[2]["verdict"])

    def test_a_failed_shot_is_left_out_of_the_comparisons(self):
        frames = {"desktop.ppm": frame((0, 0)), "files.ppm": frame((0, 8))}
        shots = [shot("desktop"), shot("files"), shot("browser", "FAILED: step shown: not reached")]
        against(shots, frames.__getitem__)
        self.assertEqual(shots[2]["verdict"], "FAILED: step shown: not reached")
        self.assertTrue(shots[1]["verdict"].startswith("passed: "))


if __name__ == "__main__":
    unittest.main()
