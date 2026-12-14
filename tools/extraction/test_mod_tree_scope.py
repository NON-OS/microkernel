# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Macros and derives a crate takes from its path dependencies, and a crate
with a dependency whose macros cannot be read: each file rustc compiles for
them is reached. Run with
python3 -m unittest discover -s tools/extraction -p 'test_*.py'."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_changed as cc  # noqa: E402
from test_mod_tree_cases import HiddenModules  # noqa: E402

DEP = '[dependencies]\nd = { path = "../%s" }\n'
DECL = "macro_rules! decl { ($n:ident) => { mod $n; } }\n"

# (why, mount body, files, a file rustc compiles that a wrong reader misses)
CASES = (
    ("a proc macro named as a standard one", "mod a;",
     {"k/a.rs": "use pm::panic;\npanic!();", "k/a/q.rs": "", "c/Cargo.toml": DEP % "pm",
      "pm/src/lib.rs": "#[proc_macro]\npub fn panic(_: TokenStream) -> TokenStream { x }\n"}, "k/a/q.rs"),
    ("a macro of a path dependency outside the trees", "mod a;",
     {"k/a.rs": "use dep::panic;\npanic!(q);", "k/a/q.rs": "", "c/Cargo.toml": DEP % "lib/dep",
      "lib/dep/src/lib.rs": "#[macro_export]\nmacro_rules! panic { ($n:ident) => { mod $n; } }\n"}, "k/a/q.rs"),
    ("a proc macro derive named as a standard one", "mod a;",
     {"k/a.rs": "#[derive(Debug)]\nstruct S;", "k/a/q.rs": "", "c/Cargo.toml": DEP % "pm",
      "pm/src/lib.rs": "#[proc_macro_derive(Debug)]\npub fn d(_: TokenStream) -> TokenStream { x }\n"}, "k/a/q.rs"),
    ("a module macro renamed to a standard name", "mod a;",
     {"k/a.rs": "use crate::decl as panic;\npanic!(q);", "k/a/q.rs": "", "c/src/m.rs": DECL}, "k/a/q.rs"),
    ("a rename in another file of the crate", "mod a;",
     {"k/a.rs": "use crate::panic;\npanic!(q);", "k/a/q.rs": "", "c/src/m.rs": DECL,
      "c/src/x.rs": "pub(crate) use crate::decl as panic;\n"}, "k/a/q.rs"),
    ("a proc macro after another attribute", "mod a;",
     {"k/a.rs": "use pm::panic;\npanic!();", "k/a/q.rs": "", "c/Cargo.toml": DEP % "pm",
      "pm/src/lib.rs": "#[proc_macro]\n#[allow(unused)]\npub fn panic(_: TokenStream) -> TokenStream { x }\n"},
     "k/a/q.rs"),
    ("a rename made inside a macro", "mod a;",
     {"k/a.rs": "use crate::panic;\npanic!(q);", "k/a/q.rs": "", "c/src/m.rs": DECL
      + "macro_rules! re { ($a:ident, $b:ident) => { pub(crate) use $a as $b; } }\nre!(decl, panic);\n"},
     "k/a/q.rs"),
    ("a macro named by a metavariable", "mod a;",
     {"k/a.rs": "helper!(q);", "k/a/q.rs": "", "c/src/m.rs": "macro_rules! mk { ($n:ident) => {"
      " macro_rules! $n { ($m:ident) => { mod $m; } } } }\nmk!(helper);\n",
      "c/src/other.rs": "macro_rules! helper { ($n:ident) => {} }\n"}, "k/a/q.rs"),
    ("a harmless namesake in another crate", "mod a;",
     {"k/a.rs": "helper!(q);", "k/a/q.rs": "", "other/src/lib.rs": "macro_rules! helper { () => {} }\n"},
     "k/a/q.rs"),
    ("a macro 2.0 item", "mod a;",
     {"k/a.rs": "use crate::panic;\npanic!(q);", "k/a/q.rs": "",
      "c/src/m.rs": "#![feature(decl_macro)]\npub macro panic($n:ident) { mod $n; }\n"}, "k/a/q.rs"),
    ("a macro in a child module of a path file", "mod a;",
     {"k/a.rs": "panic!(q);", "k/a/q.rs": "", "c/src/x.rs": '#[macro_use]\n#[path = "../../src/m.rs"]\nmod m;\n',
      "src/m.rs": "#[macro_use]\nmod sub;\n", "src/sub.rs": DECL.replace("decl", "panic")}, "k/a/q.rs"),
    ("a crate with a build script", "mod a;",
     {"k/a.rs": "", "k/z.rs": "", "c/Cargo.toml": '[package]\nname = "c"\n', "c/build.rs": "fn main() {}\n"},
     "k/z.rs"),
    ("an include of a path that is not a literal", "mod a;",
     {"k/a.rs": "", "k/z.rs": "", "c/src/x.rs": 'include!(concat!(env!("OUT_DIR"), "/m.rs"));\n'}, "k/z.rs"),
    ("a crate with a dependency it cannot read", "mod a;",
     {"k/a.rs": "", "k/z.rs": "", "c/Cargo.toml": '[dependencies]\nx = "1"\n'}, "k/z.rs"),
)


class Scope(unittest.TestCase):
    walk = HiddenModules.walk

    def test_every_hidden_module_file_is_reached(self):
        for why, body, files, built in CASES:
            self.assertTrue(cc.reaches(self.walk(body, files), built), why)

    def test_a_crate_of_path_dependencies_alone_keeps_the_narrowing(self):
        files = {"k/a.rs": "#[derive(Debug)]\nstruct S;\nassert!(true);", "k/z.rs": "",
                 "c/Cargo.toml": DEP % "pm", "pm/src/lib.rs": "pub fn f() {}\n"}
        self.assertEqual({m for m in self.walk("mod a;", files) if m.startswith("k/")}, {"k/a.rs"})

    def test_a_literal_include_keeps_the_narrowing(self):
        for inc in ('include!("y.rs");', 'include !( "y.rs" );'):
            files = {"k/a.rs": "", "k/z.rs": "", "c/src/x.rs": inc + "\n", "c/src/y.rs": ""}
            self.assertEqual({m for m in self.walk("mod a;", files) if m.startswith("k/")}, {"k/a.rs"}, inc)

    def test_a_rename_outside_the_crate_keeps_the_narrowing(self):
        files = {"k/a.rs": "panic!();", "k/z.rs": "", "src/other.rs": "use crate::decl as panic;\n"}
        self.assertEqual(self.walk("mod a;", files), {"k/a.rs"})


if __name__ == "__main__":
    unittest.main()
