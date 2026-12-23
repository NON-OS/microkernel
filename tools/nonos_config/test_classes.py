# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every feature of Cargo.toml is one a person can choose, or says why not."""

import os
import unittest

from nonos_config import classes as C
from nonos_config.catalogue import read
from nonos_config.choice import Choice
from nonos_config.options import NAMES
from nonos_config.sample import catalogue
from nonos_config.verdict import refused
from nonos_own_image import guards

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Features(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cat = read(ROOT)
        cls.classes = C.by_class(cls.cat)

    def test_each_feature_has_a_class_and_a_reason(self):
        self.assertEqual([f for f, _ in self.classes.get(None, [])], [], "put it in a class: tools/nonos_config/classes.py")
        self.assertEqual(sum(map(len, self.classes.values())), len(self.cat.table))
        self.assertLessEqual(set(self.classes), set(C.SAID))
        for some in self.classes.values():
            self.assertFalse([f for f, why in some if not why])

    def test_the_lists_name_features_of_the_tree(self):
        self.assertEqual(sorted((set(C.BY_BUILD) | set(C.TESTS) | set(NAMES)) - set(self.cat.table)), [])

    def test_what_only_a_test_or_a_proof_turns_on_is_in_no_choice(self):
        full = self.cat.closure(m.feature for m in self.cat.metas.values() if m.kind != "test" and m.slug != "net-raw")
        for name in (C.TEST, C.PROOF):
            self.assertEqual([f for f, _ in self.classes[name] if f in full], [])

    def test_the_kernel_takes_each_option_beside_the_rest(self):
        sites = guards.sites(ROOT)
        for feature in NAMES:
            c = Choice(self.cat.mandatory, options=frozenset({feature}))
            self.assertEqual(refused(ROOT, c, self.cat, sites), [], feature)

    def test_a_new_feature_has_no_class(self):
        cat = catalogue()
        cat.table["nonos-something-new"] = []
        self.assertEqual(C.feature_class("nonos-something-new", cat), (None, ""))
        self.assertEqual(C.feature_class("nonos-capsule-vfs", cat), (C.CHOSEN, "component vfs"))


if __name__ == "__main__":
    unittest.main()
