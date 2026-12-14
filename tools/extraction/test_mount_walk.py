# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the walk reaches past a #[path] file: the modules it declares, a
spaced or cfg_attr path, a spaced include!. Run with
python3 -m unittest discover -s tools/extraction -p 'test_*.py'."""

import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_changed as cc  # noqa: E402


class Reach(unittest.TestCase):
    def walk(self, lib, files):
        root = Path(tempfile.mkdtemp(prefix="nonos-reach-"))
        self.addCleanup(shutil.rmtree, root)
        for rel, text in dict(files, **{"c/src/lib.rs": lib}).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
        return cc.mount_walk.mounts(root / "c", root)

    def test_a_path_file_takes_the_modules_it_declares(self):
        ms = self.walk('#[path = "../../src/m.rs"]\nmod m;\n', {
            "src/m.rs": "mod sub;\nmod inner { mod deep; }\n", "src/sub.rs": "mod leaf;\n",
            "src/leaf.rs": "", "src/inner/deep.rs": "", "src/other.rs": ""})
        for f in ("src/m.rs", "src/sub.rs", "src/leaf.rs", "src/inner/deep.rs"):
            self.assertTrue(cc.reaches(ms, f), f)
        self.assertFalse(cc.reaches(ms, "src/other.rs"))

    def test_a_named_file_takes_the_modules_under_its_stem(self):
        ms = self.walk('#[path = "../../src/m/mod.rs"]\nmod m;\n', {
            "src/m/mod.rs": "mod a;\n", "src/m/a.rs": "mod b;\n", "src/m/a/b/mod.rs": "", "src/m/c.rs": ""})
        self.assertTrue(cc.reaches(ms, "src/m/a/b/mod.rs"))

    def test_spaced_and_cfg_attr_paths_and_spaced_includes_are_reached(self):
        lib = ('#[ path = "../../src/a.rs" ]\nmod a;\n#[cfg_attr(all(), path = "../../src/d")]\nmod d { mod e; }\n'
               'include !( "../../src/i.rs" );\n')
        ms = self.walk(lib, {"src/a.rs": "", "src/d/e.rs": "", "src/d/f.rs": "", "src/i.rs": ""})
        for f in ("src/a.rs", "src/d/e.rs", "src/d/f.rs", "src/i.rs"):
            self.assertTrue(cc.reaches(ms, f), f)


if __name__ == "__main__":
    unittest.main()
