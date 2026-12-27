# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The list make full builds and Everything chooses (full.py): every
component of the tree is in it, left out with why, or a test, and the goal
and the build take the same components."""

import copy
import re
import unittest
from pathlib import Path

from nonos_config import catalogue, full, prompts
from nonos_config.choice import of_seed
from nonos_config.goals import GOALS, choice_of

ROOT = Path(__file__).resolve().parents[2]
CAT = catalogue.read(ROOT)
EVERYTHING = next(g for g in GOALS if g.name == "Everything")


def with_component(slug, **meta):
    """CAT with one component more, a copy of an app's entry."""
    cat = copy.copy(CAT)
    cat.metas = dict(CAT.metas)
    m = copy.copy(CAT.metas["clock"])
    for k, v in meta.items():
        setattr(m, k, v)
    cat.metas[slug] = m
    return cat


class Listed(unittest.TestCase):
    def test_every_component_of_this_tree_is_listed_left_out_or_a_test(self):
        self.assertEqual(full.unlisted(CAT), [])

    def test_a_new_app_in_neither_list_is_named(self):
        self.assertEqual(full.unlisted(with_component("sundial")),
                         ["sundial: in neither APPS nor LEFT_OUT of tools/nonos_config/full.py"])

    def test_a_new_test_needs_no_line(self):
        self.assertEqual(full.unlisted(with_component("sundial-test", kind="test")), [])

    def test_a_name_the_tree_has_not_or_one_in_both_lists_is_named(self):
        cat = copy.copy(CAT)
        cat.metas = {s: m for s, m in CAT.metas.items() if s != "net-raw"}
        self.assertEqual(full.unlisted(cat), ["net-raw: named in tools/nonos_config/full.py, and the tree has no such component"])
        apps, left = dict(full.APPS), dict(full.LEFT_OUT)
        try:
            full.LEFT_OUT["tide"] = "x"
            full.APPS["records"] = "x"
            said = full.unlisted(CAT)
        finally:
            full.APPS.clear(), full.APPS.update(apps), full.LEFT_OUT.clear(), full.LEFT_OUT.update(left)
        self.assertIn("tide: both in APPS and in LEFT_OUT", said)
        self.assertIn(f"records: {full.TEST}, in APPS", said)

    def test_no_test_is_in_the_full_set(self):
        self.assertEqual({s for s in full.components(CAT) if CAT.metas[s].kind == "test"}, set())

    def test_each_says_why_in_words_a_line_can_carry(self):
        for slug, why in {**full.APPS, **full.LEFT_OUT}.items():
            with self.subTest(slug):
                self.assertTrue(why.strip() and not why.endswith(".") and "\n" not in why, why)


class Same(unittest.TestCase):
    def test_everything_chooses_what_make_full_builds(self):
        on = choice_of(EVERYTHING, CAT).on
        self.assertLessEqual(full.components(CAT), on)
        self.assertEqual({s for s in on - full.components(CAT) if s in full.LEFT_OUT or CAT.metas[s].kind == "test"}, set())

    def test_the_apps_the_owner_asked_for_are_in_it(self):
        self.assertLessEqual({"tide", "city", "image-viewer", "clock", "drives", "linux_box", "wasm"},
                             full.components(CAT))

    def test_every_held_back_driver_has_a_row_in_the_inventory(self):
        text = (ROOT / full.INVENTORY).read_text()
        for driver, _ in full.held_back(CAT):
            with self.subTest(driver):
                self.assertRegex(text, r"`nonos-capsule-" + re.escape(driver) + r"`")

    def test_a_held_back_driver_is_not_in_the_base(self):
        self.assertEqual({d for d, _ in full.held_back(CAT)} & CAT.seed(full.BASE), set())

    def test_the_plain_prompts_offer_it_as_their_last_start(self):
        said, replies = [], iter([str(len(prompts.STARTS))])
        got = prompts.start(prompts.Asker(lambda _q: next(replies), said.append), CAT, None)
        self.assertEqual(got, of_seed(CAT, "everything"))
        self.assertIn("Every app", said[-1])


if __name__ == "__main__":
    unittest.main()
