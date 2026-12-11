#!/usr/bin/env python3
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
"""The fixture check reading of the peer flags of mk/25-attest-refusal.mk."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import attest_refusal_fixture_check as fc  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RULE = ("$(ATTEST_REFUSAL_MANIFEST): $(ATTEST_REFUSAL_CERT)\n"
        "\t@$(CAPSULE_SIGN_BIN) sign-manifest --cert x \\\n"
        "\t\t%s--out $@\n\nnext: ;\n")


class PeerFlags(unittest.TestCase):
    def test_the_tree_signs_the_peer_list(self):
        with open(os.path.join(ROOT, fc.MK), encoding="utf-8") as f:
            self.assertEqual(list(fc.peer_problems(f.read())), [])

    def test_a_recipe_without_the_flags_is_refused(self):
        self.assertEqual(len(list(fc.peer_problems(RULE % ""))), 1)
        self.assertEqual(list(fc.peer_problems(RULE % (fc.PEER_FLAGS + " "))), [])

    def test_flags_in_another_rule_do_not_count(self):
        text = RULE % "" + "other:\n\t@echo " + fc.PEER_FLAGS + "\n"
        self.assertEqual(len(list(fc.peer_problems(text))), 1)

    def test_no_rule_is_refused(self):
        self.assertEqual(len(list(fc.peer_problems("all: ;\n"))), 1)


if __name__ == "__main__":
    unittest.main()
