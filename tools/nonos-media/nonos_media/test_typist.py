# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The typist: a line types out exactly, Enter last; the speed sits
between 60 and 90 words a minute; the pause before Enter is longer than a
keystroke; a typo line holds one wrong key and one backspace and still
types out exactly; the same seed types the same way; and play() sends each
chord down then up, nothing pasted."""

import statistics
import unittest

from . import typist

LINE = 'redteam bitflip --proof transfer.proof --report "accepted=0"'


class FakeQmp:
    def __init__(self):
        self.events = []

    def _event(self, name, down):
        self.events.append((name, down))


class TypistTest(unittest.TestCase):
    def test_a_line_types_out_exactly(self):
        for seed in range(5):
            self.assertEqual(typist.typed(typist.schedule(LINE, seed)), LINE + "\n")

    def test_the_speed_is_a_typing_pace(self):
        for seed in range(20):
            s = typist.schedule(LINE, seed)
            gaps = [g for g, chord, _ in s[:-1]]
            wpm = 60 / (statistics.mean(gaps) * 5)
            self.assertGreater(wpm, 30, seed)
            self.assertLess(wpm, typist.TOP_WPM, f"{seed}: faster than a person types")
            self.assertGreater(min(gaps), 0.02)

    def test_a_pause_before_enter(self):
        s = typist.schedule(LINE, 3)
        self.assertEqual(s[-1][1], ("ret",))
        self.assertGreaterEqual(s[-1][0], typist.ENTER_PAUSE_S[0])

    def test_one_typo_corrected(self):
        found = 0
        for seed in range(10):
            s = typist.schedule(LINE, seed, typo=True)
            backs = [c for _, c, _ in s if c == ("backspace",)]
            self.assertLessEqual(len(backs), 1)
            found += len(backs)
            self.assertEqual(typist.typed(s), LINE + "\n")
        self.assertGreater(found, 5)
        self.assertFalse(any(c == ("backspace",) for _, c, _ in typist.schedule(LINE, 1)))

    def test_some_plain_lines_slip_once_and_most_do_not(self):
        slipped = [any(c == ("backspace",) for _, c, _ in typist.schedule(LINE, seed)) for seed in range(60)]
        self.assertTrue(3 <= sum(slipped) <= 25, sum(slipped))
        for seed in range(60):
            self.assertEqual(typist.typed(typist.schedule(LINE, seed)), LINE + "\n")

    def test_more_text_takes_longer_to_read(self):
        for seed in range(5):
            short, long = typist.reading(4, seed), typist.reading(80, seed)
            self.assertGreater(short, typist.READ_BASE_S * 0.9)
            self.assertGreater(long, 80 * 60 / typist.READ_WPM * 0.9)
            self.assertGreater(long, short * 4)

    def test_the_same_seed_types_the_same_way(self):
        self.assertEqual(typist.schedule(LINE, 7), typist.schedule(LINE, 7))
        self.assertNotEqual(typist.schedule(LINE, 7), typist.schedule(LINE, 8))

    def test_a_neighbour_is_next_to_the_key(self):
        rng = typist.rng_for(0, "x")
        for ch in "fjqpZ":
            n = typist.neighbour(ch, rng)
            self.assertNotEqual(n.lower(), ch.lower())
            self.assertEqual(n.isupper(), ch.isupper())

    def test_play_presses_and_releases(self):
        q = FakeQmp()
        typist.play(q, typist.schedule("A b", 0), sleep=lambda s: None)
        self.assertEqual(q.events[:4], [("shift", True), ("a", True), ("a", False), ("shift", False)])
        self.assertEqual(q.events[-2:], [("ret", True), ("ret", False)])


if __name__ == "__main__":
    unittest.main()
