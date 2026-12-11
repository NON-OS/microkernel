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

"""The proof-hole scanner. Run with
python3 -m unittest discover -s tools/extraction -p 'test_*.py'."""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import holes  # noqa: E402

# The shape Aeneas writes for a body it could not translate.
GAVE_UP = '''/-- [m::secure_zero]:
    Source: 'src/crypto/core/api/memory.rs', lines 17:0-22:1 -/
def crypto.core.api.memory.secure_zero
''' + "  (data : Slice Std.U8) : Result (Slice Std.U8) := do\n  sorry\n"


class Holes(unittest.TestCase):
    def test_an_untranslated_body_is_a_hole(self):
        self.assertEqual(holes.holes(GAVE_UP), [(5, "sorry")])
        self.assertEqual(holes.refusal("Funs.lean", GAVE_UP),
                         "proof hole in Funs.lean: sorry at line 5")

    def test_admit_and_an_inline_sorry_are_holes(self):
        text = "theorem a : True := by admit\ntheorem b : True := (sorry)\n"
        self.assertEqual(holes.holes(text), [(1, "admit"), (2, "sorry")])

    def test_comments_and_strings_are_not_code(self):
        text = ('-- no sorry here\n'
                '/- a block that says sorry /- nested admit -/ still sorry -/\n'
                '/-- doc: admit -/\n'
                'def s := "sorry \\" admit"\n'
                'def t := 1\n')
        self.assertEqual(holes.holes(text), [])

    def test_a_dotted_or_primed_name_is_not_a_hole(self):
        text = ("def arch.Budget.admit (b : Budget) : Bool := true\n"
                "theorem t : arch.Budget.admit b = true := rfl\n"
                "def sorry' := 0\ndef admitted := 1\n")
        self.assertEqual(holes.holes(text), [])

    def test_code_after_a_comment_is_still_read(self):
        self.assertEqual(holes.holes("/- c -/ sorry\n"), [(1, "sorry")])
        self.assertEqual(holes.holes("x -- c\nsorry\n"), [(2, "sorry")])

    def test_many_holes_are_summarised(self):
        why = holes.refusal("F.lean", "sorry\n" * 8)
        self.assertTrue(why.endswith("sorry at line 5 and 3 more"), why)

    def test_the_script_fails_on_a_tree_with_a_hole(self):
        d = tempfile.mkdtemp()
        with open(os.path.join(d, "Ok.lean"), "w") as f:
            f.write("def a := 1\n")
        self.assertEqual(holes.main([d]), 0)
        with open(os.path.join(d, "Bad.lean"), "w") as f:
            f.write(GAVE_UP)
        self.assertEqual(holes.main([d]), 1)


    def test_each_hole_is_named_by_the_declaration_it_is_in(self):
        text = ("def a := 1\n"
                "def m.f (x : U8) : Result U8 := do\n  let y := 1\n  (sorry)\n"
                "theorem t : True := by\n  admit\n"
                "private def m.g := (sorry, sorry)\n")
        self.assertEqual(holes.holed_defs(text), ["m.f", "t", "m.g"])
        self.assertEqual(holes.holed_defs(GAVE_UP), ["crypto.core.api.memory.secure_zero"])


if __name__ == "__main__":
    unittest.main()
