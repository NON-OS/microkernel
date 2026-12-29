# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A scene that does not go at the pace of a person fails: pasted text, a line typed past the top pace, a key before the line
was read or before a window came up, a jumping pointer, a long caption."""

import unittest

from nonos_media import pace, typist


class PaceTest(unittest.TestCase):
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
