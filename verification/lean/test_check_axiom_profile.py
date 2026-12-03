# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
"""check_axiom_profile.py on `#print axioms` output in Lean 4.15's format,
including the probe of NKA-2026-014: a theorem resting on `axiom Evil : False`
in the Nonos namespace and one outside it.

Run: python3 -m unittest test_check_axiom_profile (from verification/lean).
"""

import unittest

from check_axiom_profile import census, check

PROFILE = """import Nonos

#print axioms Nonos.A.one
#print axioms Nonos.B.two
"""

CLEAN = """'Nonos.A.one' depends on axioms: [propext, Classical.choice, Quot.sound]
'Nonos.B.two' does not depend on any axioms
"""


class Closure(unittest.TestCase):
    def test_standard_axioms_only_pass(self):
        self.assertEqual(check(PROFILE, CLEAN), [])

    def test_an_axiom_in_the_nonos_namespace_fails(self):
        out = "'Nonos.A.one' depends on axioms: [Nonos.Evil]\n'Nonos.B.two' does not depend on any axioms\n"
        self.assertEqual(check(PROFILE, out), ["Nonos.A.one depends on Nonos.Evil"])

    def test_an_axiom_outside_the_namespace_fails(self):
        out = "'Nonos.A.one' depends on axioms: [propext, OutsideEvil]\n'Nonos.B.two' does not depend on any axioms\n"
        self.assertEqual(check(PROFILE, out), ["Nonos.A.one depends on OutsideEvil"])

    def test_sorry_fails(self):
        out = CLEAN.replace("[propext, Classical.choice, Quot.sound]", "[sorryAx]")
        self.assertEqual(check(PROFILE, out), ["Nonos.A.one depends on sorryAx"])

    def test_a_list_wrapped_over_lines_is_read_whole(self):
        out = "'Nonos.A.one' depends on axioms: [propext,\n  Classical.choice,\n  Nonos.Evil]\n'Nonos.B.two' does not depend on any axioms\n"
        self.assertEqual(check(PROFILE, out), ["Nonos.A.one depends on Nonos.Evil"])

    def test_a_theorem_without_a_record_fails(self):
        out = "'Nonos.A.one' does not depend on any axioms\n"
        self.assertEqual(check(PROFILE, out), ["Nonos.B.two: 0 records, expected 1"])

    def test_a_record_the_profile_does_not_name_fails(self):
        out = CLEAN + "'Nonos.C.three' does not depend on any axioms\n"
        self.assertEqual(check(PROFILE, out), ["Nonos.C.three has a record but is not in the profile"])

    def test_an_error_line_fails(self):
        out = CLEAN + "AxiomProfile.lean:4:15: error: unknown constant 'Nonos.Gone'\n"
        self.assertEqual(len(check(PROFILE, out)), 1)

    def test_an_unclosed_list_fails(self):
        out = "'Nonos.A.one' depends on axioms: [propext,\n'Nonos.B.two' does not depend on any axioms\n"
        self.assertTrue(check(PROFILE, out))

    def test_an_empty_profile_fails(self):
        self.assertEqual(check("import Nonos\n", ""), ["the profile names no theorem"])


class Census(unittest.TestCase):
    def test_a_clean_census_passes(self):
        self.assertEqual(census(CLEAN, 2), [])

    def test_an_axiom_anywhere_in_the_corpus_fails(self):
        out = CLEAN + "'Nonos.Unlisted.thm' depends on axioms: [Nonos.Evil]\n"
        self.assertEqual(census(out, 2), ["Nonos.Unlisted.thm depends on Nonos.Evil"])

    def test_fewer_records_than_declared_theorems_fails(self):
        self.assertEqual(census(CLEAN, 3), ["2 records for 3 declared theorems"])

    def test_an_empty_census_fails(self):
        self.assertEqual(census("", 1), ["0 records for 1 declared theorems"])

    def test_a_repeated_record_fails(self):
        out = CLEAN + "'Nonos.B.two' does not depend on any axioms\n"
        self.assertEqual(census(out, 2), ["Nonos.B.two has more than one record"])


if __name__ == "__main__":
    unittest.main()
