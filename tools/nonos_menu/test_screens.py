# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every page a person can reach, at every size, on the components of this
tree and with the longest texts: nothing cut, nothing over another text, and
each thing in its own column."""

import unittest

from nonos_config.goals import GOALS
from nonos_menu import sample as s
from nonos_menu.facts.index import GAP, RAIL
from nonos_menu.facts.steps import Steps
from nonos_menu.screens.frame import LIST, Grid


def busy(status=None, stopped=False):
    """The steps of a build with long names, in its middle or at an end."""
    b = Steps({"app.x": "A part with the longest name of the whole list there is here"}, now=lambda: 0)
    for line in ("Parts to build: 171", "Building app.x capsule...", "Signing app.x capsule manifest...", "x" * 400):
        b.feed(line)
    b.stopped = stopped
    if status is not None:
        b.end(status)
    return b


class Pages(unittest.TestCase):
    def faults(self, a, w, h, what, ascii_only=False):
        cv = s.drawn(a, w, h, ascii_only)
        cv.flat()
        self.assertEqual(cv.faults, [], (what, w, h))
        return cv.lines()

    def test_no_page_of_any_goal_cuts_or_covers_a_text(self):
        for g in GOALS:
            a = s.app(g.name, s.bare() if g.name == GOALS[0].name else s.ready())
            for path in s.reachable(a):
                s.go(a, path)
                n = len(a.page().rows) or 1
                part = path[-1].startswith("part:")
                for row in range(n) if path[-1] in dict(RAIL) and g is GOALS[0] else sorted({0, n - 1}):
                    a.at[a.name] = row
                    for w, h in s.SIZES[::4] if part else s.SIZES:
                        self.faults(a, w, h, (g.name, path, row))

    def test_the_pages_that_are_no_list(self):
        a = s.app()
        for i in range(8):
            a.at["start"] = i
            for w, h in s.SIZES:
                self.faults(a, w, h, ("start", i))
        a = s.app("Desktop")
        a.log = "target/make-image.log"
        for b in (busy(), busy(0), busy(2), busy(130, True)):
            a.build = b
            for a.stage in ("building", "log"):
                for w, h in s.SIZES:
                    self.faults(a, w, h, (a.stage, b.status))
        a.stage = "page"
        for name, _ in RAIL:
            a.open(name)
            a.help = True
            for w, h in s.SIZES:
                self.faults(a, w, h, ("help", name))
            a.help = False

    def test_what_would_not_work_has_room_with_every_part_turned_off(self):
        for slug in sorted(s.CAT.metas):
            a = s.app("Desktop")
            a.turn(slug)
            a.stage = "problem"
            from nonos_menu.facts.problem import found
            for i in range(len(found(a)[0].fixes) if found(a) else 0):
                a.at["problem"] = i
                for w, h in s.SIZES[::3]:
                    self.faults(a, w, h, ("problem", slug, i))

    def test_a_long_message_and_a_long_answer_stay_in_their_line(self):
        a = s.app("Desktop")
        for bad in (True, False):
            for w, h in s.SIZES:
                a.say(s.LONG * 2, bad)
                self.faults(a, w, h, "message")
        from nonos_menu import acts
        for field in acts.ASKS:
            a.say("")
            acts.typed(a, field)
            a.asking.text = "x" * 300
            for w, h in s.SIZES:
                self.faults(a, w, h, field)

    def test_each_thing_has_its_column(self):
        for w, h in s.SIZES:
            g = Grid(w, h)
            a = s.app("Desktop")
            for name, label in RAIL:
                a.open(name)
                lines = self.faults(a, w, h, name)
                for i, (_, entry) in enumerate(RAIL):
                    self.assertEqual(lines[g.rail(i, i >= GAP)][g.margin:].split("  ")[0], entry, (name, w, h))
                rows = a.page().rows
                for i, r in enumerate(rows[:g.rows]):
                    line = lines[g.first + i * g.step].ljust(w)
                    self.assertTrue(line[g.list:].startswith(r.name), (name, r, w))
                    self.assertTrue(line[:g.list + LIST].endswith(r.value), (name, r, w))
                    if not g.small and r.about:
                        self.assertEqual(lines[g.first + i * g.step + 1][g.list:g.list + LIST].rstrip(), r.about)
                self.assertIn(label, "\n".join(lines[:g.first]))

    def test_the_keys_end_with_help_at_every_size(self):
        a = s.app("Desktop")
        for w, h in s.SIZES:
            for name, _ in RAIL:
                a.open(name)
                self.assertIn("? Help", self.faults(a, w, h, name)[Grid(w, h).keys], (name, w))

    def test_a_small_window_says_so_and_ascii_is_ascii(self):
        a = s.app("Desktop")
        for w, h in ((79, 24), (80, 23), (20, 5), (1, 1)):
            cv = s.drawn(a, w, h)
            self.assertTrue(w < 20 or "larger" in " ".join(cv.lines()), (w, h))
        for name, _ in RAIL:
            a.open(name)
            text = "".join(self.faults(a, 120, 34, name, True))
            self.assertTrue(text.isascii(), name)

    def test_colour_is_never_the_only_sign(self):
        """A row that is on, off or a warning says so in a word of its own."""
        a = s.app("Desktop")
        for path in s.reachable(a):
            if not path[-1].startswith("part:"):
                s.go(a, path)
                for r in a.page().rows:
                    self.assertTrue(r.tone == "plain" or r.value, (path, r))


class Words(unittest.TestCase):
    """The texts themselves, whatever page shows them."""

    def test_the_sentences_are_plain(self):
        seen = {}
        for g in GOALS:
            a = s.app(g.name)
            for path in s.reachable(a):
                s.go(a, path)
                page = a.page()
                for r in page.rows:
                    seen[r.name], seen[r.about], seen[r.more] = path, path, path
                for t, _ in page.text:
                    seen[t] = path
        for text, path in seen.items():
            self.assertNotRegex(text, r"!|\bplease\b|simply|just |—|  |\s$|^\s", (path, text))
            self.assertNotRegex(text, r"NONOS\b(?!_)(?!-)", (path, text)) if "NONOS_" not in text else None
        for text, path in seen.items():
            if text and " " in text and not text.startswith(("tools/", "make ")):
                self.assertFalse(text[0].isalpha() and text[0].islower() and "sha256" not in text and "." not in text.split()[0], (path, text))


if __name__ == "__main__":
    unittest.main()
