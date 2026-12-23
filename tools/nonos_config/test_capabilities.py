# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every capability of the kernel has words, and every component of the tree
a sentence that fits one row."""

import os
import re
import unittest

from nonos_config import capabilities as C
from nonos_config import capsules

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Words(unittest.TestCase):
    def test_every_capability_of_the_kernel_has_words_once(self):
        names = [name for name, _ in C.STRONG + C.PLAIN]
        self.assertEqual(sorted(names), sorted(C.bits(ROOT)))
        words = [w for _, w in C.STRONG + C.PLAIN]
        self.assertEqual(len(words), len(set(words)))
        self.assertFalse([w for w in words if len(w) > 56])

    def test_a_mask_is_read_with_the_strongest_first(self):
        table = C.bits(ROOT)
        strong, rest = C.held("0x4000059", table)
        self.assertEqual((strong, rest), (["write to disks, below the file system"], ["open files"]))
        self.assertEqual(C.held(hex(table["NETWORK"] | table["INPUT_CONSUMER"]), table)[0], ["read every key press", "use the network"])
        self.assertEqual(C.held("", table), ([], []))

    def test_a_bit_without_a_name_is_not_left_out(self):
        self.assertEqual(C.held(1 << 62, {"IPC": 8}), ([], ["bits no name stands for: 0x4000000000000000"]))

    def test_no_component_of_the_tree_holds_a_bit_without_a_name(self):
        table = C.bits(ROOT)
        for slug, m in capsules.read_capsules(ROOT).items():
            strong, rest = C.held(int(m.caps or "0", 16) | int(m.optional_caps or "0", 16), table)
            self.assertFalse([w for w in strong + rest if w.startswith("bits")], slug)


class Summaries(unittest.TestCase):
    def test_every_component_says_in_one_sentence_what_a_person_gets(self):
        seen = {}
        for slug, m in capsules.read_capsules(ROOT).items():
            with self.subTest(slug):
                self.assertRegex(m.about, r"\A[A-Z][^\n]*[A-Za-z0-9)]\.\Z", f"{m.source} has no CAPSULE_SUMMARY that is a sentence")
                self.assertLessEqual(len(m.about), 51, "the row of an 80-column terminal")
                self.assertNotRegex(m.about, re.compile(r"capsule|no_std|skeleton|README|\u2026|\.\.\.", re.I))
                self.assertNotIn(m.about, seen, f"the same words as {seen.get(m.about)}")
                self.assertIn(m.kind, ("", *capsules.KINDS))
            seen[m.about] = slug

    def test_every_capsule_has_a_name_of_its_own_that_fits(self):
        names = {}
        for m in capsules.read_capsules(ROOT).values():
            self.assertTrue(m.label and len(m.label) <= 34, m.slug)
            self.assertFalse(m.without.endswith("."), m.slug)
            names.setdefault(m.label.lower(), []).append(m.slug)
        self.assertEqual({n: s for n, s in names.items() if len(s) > 1}, {})


if __name__ == "__main__":
    unittest.main()
