# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The files an inline directory mount builds, and path dependencies. Run with
python3 -m unittest discover -s tools/extraction -p 'test_*.py'."""

import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_changed as cc  # noqa: E402

MOUNT = '#[path = "../../src/d"]\npub mod d {\n%s\n}\n'


class InlineMount(unittest.TestCase):
    def walk(self, body, files, manifest=None):
        root = Path(tempfile.mkdtemp(prefix="nonos-tree-"))
        self.addCleanup(shutil.rmtree, root)
        files = dict(files, **{"crate/src/lib.rs": MOUNT % body})
        if manifest:
            files["crate/Cargo.toml"] = manifest
        for rel, text in files.items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
        return cc.mount_walk.mounts(root / "crate", root)

    LAYOUT = {"src/d/a.rs": "mod x;\n", "src/d/a/x.rs": "", "src/d/b/c/mod.rs": "",
              "src/d/other.rs": "", "src/d/b/other.rs": ""}

    def test_the_body_takes_what_it_declares_and_their_children(self):
        ms = self.walk("pub mod a;\nmod b { mod c; }", self.LAYOUT)
        self.assertEqual(ms, {"src/d/a.rs", "src/d/a/x.rs", "src/d/b/c/mod.rs"})
        self.assertTrue(cc.reaches(ms, "src/d/b/c/mod.rs"))
        for f in ("src/d/other.rs", "src/d/b/other.rs"):
            self.assertFalse(cc.reaches(ms, f), f)

    def test_comments_and_literals_declare_nothing(self):
        body = 'pub mod a;\n// mod other;\n/* mod other; */\nconst S: &str = "mod other;";\nconst C: char = \'{\';'
        ms = self.walk(body, self.LAYOUT)
        self.assertNotIn("src/d/", ms)
        self.assertFalse(cc.reaches(ms, "src/d/other.rs"))

    def test_what_it_cannot_read_takes_the_whole_directory(self):
        both = dict(self.LAYOUT, **{"src/d/a/mod.rs": ""})
        for why, body, files in (
                ("a path in the body", 'mod a;\n#[path = "far.rs"]\nmod f;', self.LAYOUT),
                ("an include in the body", 'mod a;\ninclude!("other.rs");', self.LAYOUT),
                ("a mod inside a macro", "mod a;\nm! { mod other; }", self.LAYOUT),
                ("a mod inside parens", "mod a;\nm!(mod other;);", self.LAYOUT),
                ("unbalanced braces", "mod a;\nmod b { mod c;", self.LAYOUT),
                ("no file", "mod a;\nmod gone;", self.LAYOUT),
                ("two files", "mod a;", both)):
            ms = self.walk(body, files)
            self.assertIn("src/d/", ms, why)
            self.assertTrue(cc.reaches(ms, "src/d/other.rs"), why)

    def test_a_child_file_with_a_macro_mod_takes_the_whole_directory(self):
        for text in ("mod x;\nm! { mod y; }\n", "mod x;\nmacro_rules! m { ($n:ident) => { mod $n; } }\n"):
            files = dict(self.LAYOUT, **{"src/d/a.rs": text})
            self.assertIn("src/d/", self.walk("mod a;", files), text)

    def test_a_path_module_in_a_child_file_takes_the_whole_directory(self):
        files = dict(self.LAYOUT, **{"src/d/a.rs": '#[path = "../far.rs"]\nmod f;\n', "src/far.rs": ""})
        ms = self.walk("mod a;", files)
        self.assertIn("src/d/", ms)
        self.assertTrue(cc.reaches(ms, "src/far.rs"))

    def test_a_path_dependency_is_mounted_whole_with_its_own(self):
        files = dict(self.LAYOUT, **{
            "dep/src/lib.rs": "", "dep/src/deep/x.rs": "",
            "dep/Cargo.toml": '[dependencies]\nnext = { path = "../next" }\n',
            "next/src/lib.rs": "", "other/src/lib.rs": ""})
        manifest = ('[dependencies]\ndep = { path = "../dep" }\nfar = { path = "/nowhere" }\n'
                    'plain = "1"\n[target.x.build-dependencies]\nother = { path = "../other" }\n')
        ms = self.walk("mod a;", files, manifest)
        for f in ("dep/src/deep/x.rs", "next/src/lib.rs", "other/src/lib.rs"):
            self.assertTrue(cc.reaches(ms, f), f)
        self.assertFalse(any(m.startswith("/") or m.startswith("..") for m in ms))


class RealCrates(unittest.TestCase):
    def test_the_sweep_crates_take_their_declared_syscall_files_alone(self):
        for name in ("cap_table", "allowlist"):
            ms = cc.mounts(cc.ROOT / "verification/extraction/sweep" / name)
            self.assertNotIn("src/syscall/", ms, name)
            self.assertTrue(cc.reaches(ms, "src/syscall/numbers/defs.rs"), name)
            self.assertFalse(cc.reaches(ms, "src/syscall/microkernel/proc_spawn/form.rs"), name)

    def test_box_rules_takes_its_path_dependency(self):
        ms = cc.mounts(cc.ROOT / "verification/extraction/sweep/box_rules")
        self.assertTrue(cc.reaches(ms, "userland/nonos_linux_policy/src/policy.rs"))


if __name__ == "__main__":
    unittest.main()
