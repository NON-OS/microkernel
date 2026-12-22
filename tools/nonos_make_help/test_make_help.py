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

"""make help and its page come from the ## lines over the targets: every
top-level target has one, each in a known group, and the committed page is
what the generator gives for the tree."""

import os
import tempfile
import unittest

from nonos_make_help import BEGIN, DOC, END, entries, markdown, page_with_block, text

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def tree(makefile, top=""):
    d = tempfile.mkdtemp()
    os.makedirs(os.path.join(d, "mk", "top"))
    with open(os.path.join(d, "Makefile"), "w") as f:
        f.write(makefile)
    with open(os.path.join(d, "mk", "top", "a.mk"), "w") as f:
        f.write(top)
    return d


class Tree(unittest.TestCase):
    def test_every_top_level_target_is_annotated(self):
        rows, bad = entries(ROOT)
        self.assertEqual(bad, [])
        self.assertIn("help", [n for _, n, _ in rows])

    def test_the_page_holds_what_the_generator_gives(self):
        with open(os.path.join(ROOT, DOC), encoding="utf-8") as f:
            page = f.read()
        self.assertEqual(page_with_block(page, markdown(ROOT)), page)


class Rules(unittest.TestCase):
    def test_a_target_with_no_note_is_named(self):
        _, bad = entries(tree("## Build: it\nbuild:\n\ttrue\n\nloose:\n\ttrue\n"))
        self.assertEqual(len(bad), 1)
        self.assertIn("loose has no ## note", bad[0])

    def test_an_unknown_group_is_refused(self):
        _, bad = entries(tree("## Misc: it\nbuild:\n\ttrue\n"))
        self.assertIn("group Misc", bad[0])

    def test_a_variable_target_needs_its_names(self):
        _, bad = entries(tree("## Test: lanes\n$(LANES):\n\ttrue\n"))
        self.assertIn("name the targets", bad[0])
        rows, bad = entries(tree("## Test [a b]: lanes\n$(LANES):\n\ttrue\n"))
        self.assertEqual((bad, [n for _, n, _ in rows]), ([], ["a", "b"]))

    def test_patterns_assignments_and_recipes_are_not_targets(self):
        mk = "X := 1\nY ?= 2\nnonos-mk-%:\n\ttrue\n## Tools: h\nhelp:\n\techo a: b\n"
        rows, bad = entries(tree(mk))
        self.assertEqual((bad, [n for _, n, _ in rows]), ([], ["help"]))

    def test_the_block_replaces_only_what_is_between_its_markers(self):
        page = f"# T\n\nprose\n\n{BEGIN}\nold\n{END}\n\nmore\n"
        self.assertEqual(page_with_block(page, f"{BEGIN}\nnew\n{END}"), f"# T\n\nprose\n\n{BEGIN}\nnew\n{END}\n\nmore\n")
        self.assertIsNone(page_with_block("# T\n", "x"))
        self.assertIsNone(page_with_block(f"{END}\n{BEGIN}\n", "x"))

    def test_help_is_grouped_in_order(self):
        d = tree("## Tools: h\nhelp:\n\ttrue\n## Build: b\nbuild:\n\ttrue\n", "## Boot: q\nboot:\n\ttrue\n")
        out = text(d)
        self.assertLess(out.index("Build:"), out.index("Boot:"))
        self.assertLess(out.index("Boot:"), out.index("Tools:"))
        self.assertIn("make boot   q", out)


if __name__ == "__main__":
    unittest.main()
