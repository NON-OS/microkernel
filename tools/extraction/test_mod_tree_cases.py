# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Sources that build a module the plain text hides: each file rustc compiles
for them is reached. Run with
python3 -m unittest discover -s tools/extraction -p 'test_*.py'."""

import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_changed as cc  # noqa: E402
import rust_macros  # noqa: E402
import rust_mask  # noqa: E402

LIB = '#[path = "../../k"]\nmod k {\n%s\n}\n'
DECL_MACRO = "macro_rules! decl { ($n:ident) => { mod $n; } }\n"
ITEMS = "macro_rules! items { ($($i:item)*) => { $($i)* } }\n"

# (why, mount body, files, a file rustc compiles that a wrong reader misses)
CASES = (
    ("a path in an inline module of a file", "mod a;",
     {"k/a.rs": 'mod inner { #[path = "x.rs"] mod m; }', "k/a/inner/x.rs": ""}, "k/a/inner/x.rs"),
    ("cfg_attr path in the body", '#[cfg_attr(all(), path = "other.rs")] mod a;',
     {"k/a.rs": "", "k/other.rs": ""}, "k/other.rs"),
    ("cfg_attr path in a file", "mod a;",
     {"k/a.rs": '#[cfg_attr(all(), path="other.rs")] mod b;', "k/a/b.rs": "", "k/other.rs": ""}, "k/other.rs"),
    ("a spaced path in a file", "mod a;",
     {"k/a.rs": '#[ path = "y.rs" ]\nmod b;', "k/y.rs": ""}, "k/y.rs"),
    ("a module macro from elsewhere", "mod a;",
     {"k/a.rs": "decl!(q);", "k/a/q.rs": "", "c/src/decl.rs": DECL_MACRO}, "k/a/q.rs"),
    ("a nested block comment", "mod a;",
     {"k/a.rs": '/* /* */ " */\nmod q;\n/* " */', "k/a/q.rs": ""}, "k/a/q.rs"),
    ("a module in an included file", "mod a;",
     {"k/a.rs": 'include!("inc.rs");', "k/inc.rs": "mod q;", "k/q.rs": ""}, "k/q.rs"),
    ("an included module beside a namesake of the includer", "mod a;",
     {"k/a.rs": 'include!("inc.rs");', "k/inc.rs": "mod q;", "k/q.rs": "", "k/a/q.rs": ""}, "k/q.rs"),
    ("a macro calling a module macro", "mod a;",
     {"k/a.rs": "outer!(q);", "k/a/q.rs": "", "c/src/m.rs": "macro_rules! inner { ($n:ident) => { mod $n; } }\n"
      "macro_rules! outer { ($n:ident) => { inner!($n); } }\n"}, "k/a/q.rs"),
    ("the mod keyword as a token", "mod a;",
     {"k/a.rs": "pass!(mod q);", "k/a/q.rs": "", "c/src/m.rs": "macro_rules! pass { ($k:tt $n:ident) => { $k $n; } }\n"},
     "k/a/q.rs"),
    ("a macro from outside the tree", "mod a;",
     {"k/a.rs": "elsewhere!(q);", "k/a/q.rs": ""}, "k/a/q.rs"),
    ("a standard macro name redefined", "mod a;",
     {"k/a.rs": "assert!(q);", "k/a/q.rs": "", "c/src/m.rs": "macro_rules! assert { ($n:ident) => { mod $n; } }\n"},
     "k/a/q.rs"),
    ("a module macro inside a safe call", "mod a;",
     {"k/a.rs": "items! { decl!(q); }", "k/a/q.rs": "", "c/src/m.rs": ITEMS + DECL_MACRO}, "k/a/q.rs"),
    ("an include inside a safe call", "mod a;",
     {"k/a.rs": 'items! { include!("inc.rs"); }', "k/inc.rs": "mod q;", "k/q.rs": "", "c/src/m.rs": ITEMS}, "k/q.rs"),
    ("an attribute inside a safe call", "mod a;",
     {"k/a.rs": "items! { #[emit(q)] fn f() {} }", "k/a/q.rs": "", "c/src/m.rs": ITEMS}, "k/a/q.rs"),
    ("a call through a metavariable", "mod a;",
     {"k/a.rs": "apply!(decl, q);", "k/a/q.rs": "", "c/src/m.rs": DECL_MACRO + "macro_rules! m { () => {} }\n"
      "macro_rules! apply { ($m:ident, $n:ident) => { $m!($n); } }\n"}, "k/a/q.rs"),
    ("a spaced bang", "mod a;", {"k/a.rs": "decl !(q);", "k/a/q.rs": "", "c/src/m.rs": DECL_MACRO}, "k/a/q.rs"),
    ("an attribute from outside", "mod a;", {"k/a.rs": "#[emit(q)]\nfn f() {}", "k/a/q.rs": ""}, "k/a/q.rs"),
    ("a custom derive", "mod a;",
     {"k/a.rs": "#[derive(Clone, Emit)]\nstruct S;", "k/a/q.rs": ""}, "k/a/q.rs"),
    ("a C string", "mod a;",
     {"k/a.rs": 'pub const X: &core::ffi::CStr = c"";\nmod q;\n', "k/a/q.rs": ""}, "k/a/q.rs"),
    ("a raw C string", "mod a;",
     {"k/a.rs": 'pub const X: &core::ffi::CStr = cr#"x"#;\nmod q;\n', "k/a/q.rs": ""}, "k/a/q.rs"),
    ("a string left open", "mod a;",
     {"k/a.rs": 'mod q;\nconst S: &str = "open;\n', "k/a/q.rs": "", "k/z.rs": ""}, "k/z.rs"),
    ("a module of a path file", "mod a;",
     {"k/a.rs": '#[path="p.rs"] mod b;', "k/p.rs": "mod q;", "k/q.rs": ""}, "k/q.rs"),
)


class HiddenModules(unittest.TestCase):
    def walk(self, body, files):
        root = Path(tempfile.mkdtemp(prefix="nonos-cases-"))
        self.addCleanup(shutil.rmtree, root)
        for rel, text in dict(files, **{"src/lib.rs": "", "c/src/lib.rs": LIB % body}).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
        rust_macros.crate_rules.cache_clear()
        self.addCleanup(rust_macros.crate_rules.cache_clear)
        return cc.mount_walk.mounts(root / "c", root)

    def test_every_hidden_module_file_is_reached(self):
        for why, body, files, built in CASES:
            self.assertTrue(cc.reaches(self.walk(body, files), built), why)

    def test_a_module_in_an_included_file_is_read_without_the_whole_directory(self):
        ms = self.walk("mod a;", dict(CASES[6][2], **{"k/z.rs": ""}))
        self.assertEqual(ms, {"k/a.rs", "k/inc.rs", "k/q.rs"})

    def test_a_macro_that_declares_nothing_keeps_the_narrowing(self):
        plain = "macro_rules! plain { ($($t:tt)*) => { more! { $($t)* } } }\nmacro_rules! more { ($($t:tt)*) => {} }\n"
        for call in ("plain!(q);", "plain! { x = 1 }", "assert!(true);", "#[inline]\n#[derive(Clone, Debug)]\nstruct S;",
                     "plain!(assert!(a != b));"):
            files = {"k/a.rs": call, "k/z.rs": "", "c/src/plain.rs": plain}
            self.assertEqual(self.walk("mod a;", files), {"k/a.rs"}, call)

    def test_c_strings_keep_the_narrowing(self):
        for lit in ('c"}"', 'cr"}"', 'cr#"}"#', 'b"}"', "b'}'"):
            files = {"k/a.rs": "pub const X: u8 = %s;\nmod q;\n" % lit, "k/a/q.rs": "", "k/z.rs": ""}
            self.assertEqual(self.walk("mod a;", files), {"k/a.rs", "k/a/q.rs"}, lit)

    def test_the_mask_blanks_literals_and_keeps_lifetimes(self):
        src = "fn f<'a>(x: &'a u8) { let c = '}'; let b = b'{'; let s = r#\"}\"#; let e = '\\u{7d}'; }"
        m = rust_mask.mask(src)
        self.assertEqual(len(m), len(src))
        self.assertEqual(m.count("{"), m.count("}"))
        self.assertIn("<'a>", m)


if __name__ == "__main__":
    unittest.main()
