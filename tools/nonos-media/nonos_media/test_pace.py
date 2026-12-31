# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The showcase goes at the pace of a person, and a scene that does not
fails: pasted text, a line typed past the top pace, a key before the line
was read or before a window came up, a jumping pointer, a long caption."""

import unittest
from pathlib import Path

from nonos_media import pace, typist

HERE = Path(__file__).resolve().parents[1]


def scene(name):
    lines = (HERE / "scenes" / f"{name}.steps").read_text(encoding="utf-8").splitlines()
    return [l.strip() for l in lines if l.strip() and not l.startswith("#")]


class PaceTest(unittest.TestCase):
    def test_the_showcase_goes_at_the_pace_of_a_person(self):
        self.assertEqual(pace.problems(scene("showcase")), [])

    def test_the_rough_cut_goes_at_the_pace_of_a_person(self):
        self.assertEqual(pace.problems(scene("showcase-cut")), [])

    def test_the_new_year_goes_at_the_pace_of_a_person(self):
        self.assertEqual(pace.problems(scene("new-year")), [])

    def test_pasted_text_fails(self):
        self.assertTrue(pace.problems(["type:ls /home", "key:ret"]))

    def test_a_line_typed_faster_than_a_person_fails(self):
        steps = ["typed:ls /home/nonos", "read:3"]
        self.assertEqual(pace.problems(steps), [])
        was = typist.WPM
        try:
            typist.WPM = (140, 160)
            self.assertTrue(any("words a minute" in p for p in pace.problems(steps)))
        finally:
            typist.WPM = was

    def test_a_key_before_the_output_was_read_fails(self):
        self.assertTrue(pace.problems(["typed:ps", "typed:caps"]))
        self.assertTrue(pace.problems(["typed:ps", "wait:0.1", "typed:caps"]))
        self.assertEqual(pace.problems(["typed:ps", "read:12", "typed:caps", "idle:1"]), [])

    def test_a_key_as_a_window_opens_fails(self):
        self.assertTrue(pace.problems(["key:ctrl+alt+t", "typed:ps", "read:4"]))
        self.assertTrue(pace.problems(["key:ctrl+alt+t", "wait:0.1", "typed:ps", "read:4"]))
        self.assertEqual(pace.problems(["key:ctrl+alt+t", "wait:0.4", "typed:ps", "read:4"]), [])
        self.assertTrue(pace.problems(["click:1", "key:ret"]))

    def test_a_jumping_pointer_and_a_long_caption_fail(self):
        self.assertTrue(pace.problems(["abs:100,100"]))
        self.assertEqual(pace.problems(["glide:100,100"]), [])
        self.assertTrue(pace.problems(["say:" + "x" * (pace.LABEL_MAX + 1)]))
        self.assertEqual(pace.problems(["say:Two windows"]), [])


if __name__ == "__main__":
    unittest.main()
