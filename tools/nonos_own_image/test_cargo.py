# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The features table: each shape it may have, each line it refuses, and
tomllib's own reading of the Cargo.toml of the tree where there is a tomllib."""

import unittest
from pathlib import Path

from nonos_own_image.cargo import CargoError, features

ROOT = Path(__file__).resolve().parents[2]


class Table(unittest.TestCase):
    def test_every_shape_of_a_feature_is_read(self):
        text = ('[package]\nname = "x"\n[features]\n# a comment\nnone = []\none = ["a"] # why\n'
                'two = [ "a", \'b\' ]\nmany = [\n  "a", # "b",\n  "c/d",\n\n  "dep:e"\n]\n'
                '"quoted" = ["x#y",]\n[dependencies]\nf = "1"\n')
        self.assertEqual(features(text), {"none": [], "one": ["a"], "two": ["a", "b"], "many": ["a", "c/d", "dep:e"],
                                          "quoted": ["x#y"]})

    def test_what_it_cannot_read_is_refused_by_its_line(self):
        for body, line in (('a = "b"', 2), ("a = [b]", 2), ('a = ["b" "c"]', 2), ("a = []\na = []", 3),
                           ("a = [] b", 2), ('a = ["b"] c', 2)):
            with self.assertRaisesRegex(CargoError, f":{line}:", msg=body):
                features("[features]\n" + body + "\n")
        with self.assertRaisesRegex(CargoError, "never closes"):
            features('[features]\na = ["b",\n')

    def test_the_tree_reads_as_tomllib_reads_it(self):
        try:
            import tomllib
        except ImportError:
            self.skipTest("no tomllib before Python 3.11")
        text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        self.assertEqual(features(text), tomllib.loads(text)["features"])


if __name__ == "__main__":
    unittest.main()
