# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each recipe of the Debian family and the content its sources lock pins
hold the same closure, read with no build: the lock row's D is the sha256
of the recipe's debs (source_asset.debs_digest), written with the row by
tools/nonos-source-asset --write-lock. A recipe whose closure changes
without its content locked again is red here, by name, and not at the
seal. Run: python3 -m unittest discover -s tools/nonos_market_catalogue -t tools"""

import json
import unittest
from pathlib import Path

from . import source_lock
from .source_asset import debs_digest
from .source_pins import checked

ROOT = Path(__file__).resolve().parents[2]
CATALOGUE = ROOT / "userland/capsule_market/linux-catalogue.json"


def family(doc) -> list:
    """The source recipes of the catalogue that carry a Debian closure."""
    return [r for r in doc.get("apps", []) if r.get("kind") == "source" and "family" in r]


def disagreeing(recipes: list, pins: dict) -> list:
    """Why each recipe and its locked content differ, one line a recipe."""
    out = []
    for r in recipes:
        pin = pins.get(r["package"], {})
        try:
            held = debs_digest(r)
        except (KeyError, ValueError) as why:
            out.append(f"{r['package']}: its recipe holds no readable debs: {why}")
            continue
        if pin.get("D") != held:
            out.append(f"{r['package']}: its recipe holds closure {held}, its locked content "
                       f"{pin.get('D') or 'none'}; tools/nonos-source-asset --package {r['package']} --write-lock")
    return out


class LockDebs(unittest.TestCase):
    def test_every_debian_recipe_and_its_locked_content_hold_one_closure(self):
        doc = json.loads(CATALOGUE.read_text())
        recipes = family(doc)
        self.assertTrue(recipes, "the catalogue has recipes of the Debian family")
        self.assertEqual(disagreeing(recipes, source_lock.read(source_lock.path_of(CATALOGUE))), [])

    def test_a_closure_changed_alone_is_named(self):
        doc = json.loads(CATALOGUE.read_text())
        (r, *_) = family(doc)
        pins = source_lock.read(source_lock.path_of(CATALOGUE))
        line = r["debs"].splitlines()[0].split(" ")
        moved = dict(r, debs=r["debs"].replace(line[3], "0" * 64, 1))
        (why,) = disagreeing([moved], pins)
        self.assertIn(r["package"] + ": its recipe holds closure", why)
        self.assertIn("--write-lock", why)
        for broken in (dict(r, debs=""), {k: v for k, v in r.items() if k != "debs"}):
            (why,) = disagreeing([broken], pins)
            self.assertIn("holds no readable debs", why)

    def test_a_row_pins_its_closure_digest_well_formed(self):
        row = {"asset": "https://example.org/a/b", "sha256": "a" * 64, "A": "b" * 64, "sums": "https://example.org/s",
               "B": "c" * 64, "S": "1", "G": "", "R": ""}
        checked("x", row)
        checked("x", dict(row, D="d" * 64))
        for bad in ("d" * 63, "z" * 64):
            with self.assertRaises(ValueError):
                checked("x", dict(row, D=bad))


if __name__ == "__main__":
    unittest.main()
