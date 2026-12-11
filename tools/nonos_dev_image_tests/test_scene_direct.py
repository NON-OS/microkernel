# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""--scene builds the desktop shell and the Terminal of the copy with
scene-direct, once each and keeping what they have; without the
switch nothing is changed, and each slug names a capsule the catalogue holds."""

import importlib
import importlib.machinery
import importlib.util
import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOL = ROOT / "tools/nonos-dev-image"


def load():
    for name in [m for m in sys.modules if m.split(".")[0] == "nonos_dev_image"]:
        del sys.modules[name]
    loader = importlib.machinery.SourceFileLoader("nonos_dev_image", str(TOOL))
    mod = importlib.util.module_from_spec(importlib.util.spec_from_loader(loader.name, loader))
    loader.exec_module(mod)
    return mod


class SceneDirect(unittest.TestCase):
    def setUp(self):
        self.t = load()
        self.c = importlib.import_module("nonos_dev_image.catalogue")

    def test_the_two_capsules_take_it_once(self):
        entries = [{"slug": "wm", "cargo_features": ""},
                   {"slug": "desktop-shell", "cargo_features": "desktop-dock"},
                   {"slug": "terminal", "cargo_features": ""},
                   {"slug": "linux", "cargo_features": ""}]
        add = self.c.with_cargo_feature
        once = add(json.loads(json.dumps(entries)), self.c.SCENE_SLUGS, "scene-direct")
        twice = add(json.loads(json.dumps(once)), self.c.SCENE_SLUGS, "scene-direct")
        self.assertEqual(once, twice)
        self.assertEqual([e["cargo_features"] for e in once],
                         ["", "desktop-dock,scene-direct", "scene-direct", ""])

    def test_each_slug_is_in_the_catalogue(self):
        slugs = {e["slug"]: e["dir"] for e in json.loads((ROOT / "tools/nix/capsules.json").read_text())}
        for slug in self.c.SCENE_SLUGS:
            self.assertIn(slug, slugs)
            self.assertIn("scene-direct = []", (ROOT / slugs[slug] / "Cargo.toml").read_text())

    def test_only_the_switch_turns_it_on(self):
        self.assertFalse(self.t.cli.parser("x").parse_args([]).scene)
        self.assertTrue(self.t.cli.parser("x").parse_args(["--scene"]).scene)
        self.assertEqual(TOOL.read_text().count("scene_direct()"), 1)


if __name__ == "__main__":
    unittest.main()
