# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The trees tools/nonos_toolchain_trees lays for the packer: a link, a path
vfs could not open where it is served, and a file the toolchain needs that
is missing are each named before a bundle is packed; go, llvm and rust are
laid whole, and a laid tree is never merged into."""

import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_toolchain_trees import __main__ as cli, go, llvm, rules, rust  # noqa: E402


def tree(top, files):
    """`files` under `top`, a program when its name ends in .elf or has no dot."""
    for rel in files:
        p = Path(top, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(rel.encode())
        p.chmod(0o755 if rel.endswith(".elf") or "." not in p.name else 0o644)
    return top


class Trees(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)

    def at(self, name):
        return os.path.join(self.dir.name, name)

    def test_a_served_path_is_held_to_the_byte_vfs_gives_its_length(self):
        above = len("/toolchains/go/")
        top = tree(self.at("t"), [f"src/{'a' * (255 - above - 4)}"])
        self.assertEqual(rules.check("go", top, ())[2], 255)
        tree(top, [f"pkg/{'b' * (256 - above - 4)}"])
        with self.assertRaisesRegex(rules.Refused, "past the 255 bytes"):
            rules.check("go", top, ())

    def test_a_link_is_refused_and_never_followed(self):
        top = tree(self.at("t"), ["bin/clang"])
        os.symlink("clang", os.path.join(top, "bin", "cc"))
        with self.assertRaisesRegex(rules.Refused, "bin/cc: a link"):
            rules.walk(top)
        os.unlink(os.path.join(top, "bin", "cc"))
        os.symlink(self.dir.name, os.path.join(top, "up"))
        with self.assertRaisesRegex(rules.Refused, "up: a link"):
            rules.walk(top)

    def test_a_missing_file_is_named_with_its_toolchain(self):
        top = tree(self.at("t"), [f for f in llvm.NEEDS if not f.endswith("builtins.a")])
        with self.assertRaisesRegex(rules.Refused, "libclang_rt.builtins.a, which the llvm"):
            llvm.lay(top, self.at("out"))
        self.assertFalse(os.path.exists(self.at("out")), "nothing laid")

    def test_each_toolchain_is_laid_whole_with_its_modes(self):
        for kind, extra in ((go, "src/vendor/x.go"), (llvm, "lib/clang/21/include/x.h"),
                            (rust, "lib/rustlib/x86_64-nonos-user/lib/libstd.rlib")):
            with self.subTest(kind=kind.NAME):
                src = tree(self.at(f"{kind.NAME}-src"), kind.NEEDS + (extra,))
                kind.lay(src, self.at(kind.NAME))
                self.assertEqual(rules.walk(src), rules.walk(self.at(kind.NAME)))
        self.assertEqual(os.stat(self.at("go/bin/go.elf")).st_mode & 0o777, 0o755)
        self.assertEqual(os.stat(self.at("go/go.env")).st_mode & 0o777, 0o644)

    def test_a_laid_tree_is_never_merged_into(self):
        src = tree(self.at("src"), rust.NEEDS)
        tree(self.at("out"), ["stale"])
        with self.assertRaisesRegex(rules.Refused, "already there"):
            rust.lay(src, self.at("out"))
        self.assertEqual(os.listdir(self.at("out")), ["stale"])

    def test_go_of_two_machines_is_refused(self):
        src = tree(self.at("src"), go.NEEDS + ("pkg/tool/nonos_arm64/compile.elf",))
        with self.assertRaisesRegex(rules.Refused, "pkg/tool/nonos_arm64, tools of another"):
            go.lay(src, self.at("out"))

    def test_the_command_prints_the_tree_or_the_fault(self):
        src = tree(self.at("src"), go.NEEDS)
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            self.assertEqual(cli.main(["lay", "go", src, self.at("go")]), 0)
            self.assertEqual(cli.main(["check", "go", self.at("nothing")]), 1)
        size = sum(len(f) for f in go.NEEDS)
        longest = len("/toolchains/go/pkg/tool/nonos_amd64/compile.elf")
        self.assertEqual(out.getvalue(), f"tree go files {len(go.NEEDS)} bytes {size} longest {longest}\n")
        self.assertIn("nonos_toolchain_trees: go:", err.getvalue())


if __name__ == "__main__":
    unittest.main()
