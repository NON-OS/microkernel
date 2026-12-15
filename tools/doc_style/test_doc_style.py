# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of doc_style.py on a page that breaks it, and on one that does not.

  python3 -m unittest discover -s tools/doc_style -p 'test_*.py'

The banned text is built from parts, so this file passes the scrub it tests.
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import doc_style  # noqa: E402

RULES, SMALL, ALLOW = doc_style.load()


def rules(text):
    return [r for _, r, _ in doc_style.check(text, RULES, SMALL, ALLOW)]


class Rules(unittest.TestCase):
    def test_each_list_rule_fires(self):
        cases = {
            "puffery": "The pager is " + "rob" + "ust.",
            "stock": "The loader " + "lever" + "ages the map.",
            "hedge": "It is " + "worth noting" + " that it runs.",
            "contrast": "It is " + "not only" + " fast.",
            "summary": "In " + "summary" + ", it runs.",
            "vague": "It is " + "widely regarded" + " as fast.",
            "preface": "This " + "section describes" + " the pager.",
            "trace": "Generat" + "ed by" + " a script.",
        }
        for rule, text in cases.items():
            self.assertIn(rule, rules(text), rule)

    def test_marks(self):
        self.assertIn("em-dash", rules("a " + chr(0x2014) + " b"))
        self.assertIn("curly-quote", rules(chr(0x201C) + "x" + chr(0x201D)))
        self.assertIn("apostrophe-s", rules("the kernel" + "'s check"))
        self.assertIn("emoji", rules("ok " + chr(0x1F680)))

    def test_first_person_plural(self):
        self.assertIn("first-person", rules("W" + "e boot it."))
        self.assertNotIn("first-person", rules("An LTR delay of 2500 u" + "s."))

    def test_title_case_heading(self):
        self.assertIn("title-case", rules("## How The Pager Works"))
        self.assertNotIn("title-case", rules("## How the pager works"))
        self.assertNotIn("title-case", rules("## Boot on QEMU and KVM"))
        self.assertNotIn("title-case", rules("### F8 (Note) Reentry"))
        self.assertNotIn("title-case", rules("# Install NONOS on the MacBook Air M5"))
        self.assertIn("title-case", rules("### F8 (Note) Reentry Of Calls"))
        self.assertIn("title-case", rules("## Using Copy-On-Write Pages"))
        self.assertNotIn("title-case", rules("## Intel AX210 (discrete) and Meteor Lake"))

    def test_code_is_not_read(self):
        page = "```\n" + "W" + "e " + "lever" + "age\n```\n`" + "rob" + "ust`\n"
        self.assertEqual(rules(page), [])

    def test_allow_list(self):
        self.assertNotIn("stock", rules("The test " + "harn" + "ess runs."))
        self.assertIn("stock", rules("It " + "harn" + "ess" + " the cores."))

    def test_technical_lock_words(self):
        self.assertNotIn("stock", rules("The keyring " + "unl" + "ocks the key."))
        self.assertNotIn("stock", rules("Lock and " + "unl" + "ock a bond."))
        self.assertIn("stock", rules("It " + "unl" + "ocks the " + "pot" + "ential of AI."))

    def test_clean_page(self):
        page = "# The pager\n\nThe pager maps 4 KiB pages (`src/mm/pager.rs:12`).\n"
        self.assertEqual(rules(page), [])


class Data(unittest.TestCase):
    def test_every_list_is_present(self):
        data = json.loads((Path(doc_style.HERE) / "words.json").read_text())
        for name in doc_style.LISTS + ("heading_small_words", "allow"):
            self.assertTrue(data[name], name)

    def test_fail_on_prefix(self):
        with tempfile.TemporaryDirectory() as d:
            page = Path(d) / "page.md"
            page.write_text("The pager is " + "rob" + "ust.\n")
            self.assertEqual(doc_style.main([str(page), "--summary"]), 0)
            self.assertEqual(doc_style.main([str(page), "--summary", "--fail-on", d]), 1)

    def test_missing_path(self):
        self.assertEqual(doc_style.main(["no/such/page.md"]), 2)


if __name__ == "__main__":
    unittest.main()
