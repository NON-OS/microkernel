# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""doc_inventory.py on made-up pages: numbers, mermaid and citations.

  python3 -m unittest discover -s tools/doc_inventory -p 'test_*.py'
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import doc_inventory as inv  # noqa: E402

SOURCE = ("A1: 498 of 504 booted; SUMMARY total 343 pass 305 fail 27; "
          "links 1521 tests; batches 1-3 of 22")


class Numbers(unittest.TestCase):
    def setUp(self):
        self.known = inv.facts(SOURCE)

    def test_source_parsed(self):
        self.assertEqual(self.known["rust-std"], ("498", "504"))
        self.assertEqual(self.known["libc-test-of"], ("305", "343"))
        self.assertEqual(self.known["go-batches"], ("1", "3", "22"))

    def test_agreeing_page(self):
        page = "Rust std: 498 of 504 booted. libc-test: 305 of 343. Go batches 1 to 3 of 22."
        self.assertEqual(inv.disagree(page, self.known), [])

    def test_disagreeing_page(self):
        page = "Rust std: 500 of 504 booted. The C++ suite of 1600 tests."
        self.assertEqual(inv.disagree(page, self.known),
                         ["rust-std 500/504!=498/504", "cxx-runner 1600!=1521"])

    def test_live_source_has_every_fact(self):
        live = inv.facts((inv.ROOT / inv.OS_APPS).read_text())
        self.assertEqual(set(live), set(inv.FACTS))


class Mermaid(unittest.TestCase):
    def test_bare_and_themed(self):
        page = ("```mermaid\nflowchart LR\n a --> b\n```\n"
                "```mermaid\n%%{init: {'theme':'neutral'}}%%\nflowchart LR\n a --> b\n```\n")
        self.assertEqual(inv.mermaid_bare(page), (2, 1))


class Cites(unittest.TestCase):
    def test_dead_and_live(self):
        tops = inv.cites.top_dirs(str(inv.ROOT))
        page = "See `tools/doc_inventory/doc_inventory.py:1` and `tools/doc_inventory/gone.py`.\n"
        self.assertEqual(inv.dead("docs/x.md", page, tops), ["tools/doc_inventory/gone.py"])


if __name__ == "__main__":
    unittest.main()
