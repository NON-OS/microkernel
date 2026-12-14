# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the walk reaches past a #[path] file: the modules it declares, a
spaced or cfg_attr path, a spaced include!, a module or a path a macro
declares, and a #[path] inside an inline module. Run with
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

    def test_a_module_a_macro_declares_is_reached(self):
        lib = ('macro_rules! decl { ($n:ident) => { #[macro_use] mod $n; } }\n'
               '#[macro_use] #[path = "../../src/m.rs"] mod m;\n#[path = "../../src/k"] mod k { mod a; }\n')
        ms = self.walk(lib, {"src/m.rs": "decl!(sub);\n", "src/k/a.rs": "helper!(q);\n", "src/k/a/q.rs": "",
                             "src/sub.rs": "macro_rules! helper { ($n:ident) => { mod $n; } }\n"})
        for f in ("src/sub.rs", "src/k/a/q.rs"):
            self.assertTrue(cc.reaches(ms, f), f)

    def test_a_path_a_macro_is_handed_is_reached(self):
        lib = ('macro_rules! at { ($m:ident = $p:literal) => { #[path = $p] mod $m; } }\n'
               '#[path = "../../src/m.rs"] mod m;\n')
        ms = self.walk(lib, {"src/m.rs": 'at!(x = "../far/x.rs");\n', "far/x.rs": ""})
        self.assertTrue(cc.reaches(ms, "far/x.rs"))

    def test_a_path_inside_an_inline_module_resolves_below_it(self):
        ms = self.walk('mod inner { #[path = "../../../src/x.rs"] pub mod m; }\n',
                       {"c/src/inner/keep.rs": "", "src/x.rs": ""})
        self.assertTrue(cc.reaches(ms, "src/x.rs"))
        ms = self.walk('#[path = "../../src/m.rs"] mod m;\n',
                       {"src/m.rs": 'mod i { #[path = "../../far/y.rs"] mod y; }\n', "far/y.rs": ""})
        self.assertTrue(cc.reaches(ms, "far/y.rs"))
        ms = self.walk("mod a;\n", {"c/src/a.rs": 'mod i { #[path = "../../../../far/z.rs"] mod z; }\n',
                                    "far/z.rs": ""})
        self.assertTrue(cc.reaches(ms, "far/z.rs"))

    def test_a_negation_or_inline_asm_widens_nothing(self):
        ms = self.walk('#[path = "../../src/m.rs"] mod m;\n',
                       {"src/m.rs": "fn f(a: bool) -> bool { if !(a) { return !a } a }\n"
                                   'fn g() { unsafe { core::arch::asm!("nop") } }\n', "src/other.rs": ""})
        self.assertFalse(cc.reaches(ms, "src/other.rs"))


if __name__ == "__main__":
    unittest.main()
