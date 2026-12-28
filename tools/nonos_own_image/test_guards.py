# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The kernel's refusals read before a build: the cfg reader on known,
random and broken predicates, the comment stripper, the module walk on
made-up trees, and the walk of this tree against its own guards and
profiles."""

import json
import os
import random
import re
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_own_image import guards as g  # noqa: E402


class Cfg(unittest.TestCase):
    def test_predicates_read_into_trees(self):
        self.assertEqual(g.parse('feature = "a"'), ("is", "feature", "a"))
        self.assertEqual(g.parse("test"), ("is", "test", None))
        self.assertEqual(g.parse('all(feature = "a", not(feature = "b"),)'),
                         ("all", [("is", "feature", "a"), ("not", ("is", "feature", "b"))]))
        self.assertEqual(g.parse("any()"), ("any", []))

    def test_broken_predicates_are_refused(self):
        for bad in ('feature = a', 'not(test, test)', 'all(test', 'all(test test)', 'feature =', ')',
                    'all(test))', '"x"', 'feature = "a" x', '', 'all(,)'):
            with self.assertRaises(g.CfgError, msg=bad):
                g.parse(bad)

    def test_three_values(self):
        f = {"a"}
        self.assertIs(g.holds(g.parse('feature = "a"'), f), True)
        self.assertIs(g.holds(g.parse('feature = "b"'), f), False)
        self.assertIs(g.holds(g.parse('target_arch = "x86_64"'), f), True)
        self.assertIs(g.holds(g.parse('target_arch = "aarch64"'), f), False)
        self.assertIs(g.holds(g.parse('target_os = "none"'), f), True)
        self.assertIs(g.holds(g.parse("test"), f), False)
        self.assertIs(g.holds(g.parse("debug_assertions"), f), False)
        self.assertIsNone(g.holds(g.parse('panic = "abort"'), f))
        self.assertIsNone(g.holds(g.parse("not(miri)"), f))
        self.assertIs(g.holds(g.parse('all(feature = "b", miri)'), f), False)
        self.assertIsNone(g.holds(g.parse('all(feature = "a", miri)'), f))
        self.assertIs(g.holds(g.parse('any(feature = "a", miri)'), f), True)
        self.assertIsNone(g.holds(g.parse('any(feature = "b", miri)'), f))
        self.assertIs(g.holds(g.parse("all()"), f), True)
        self.assertIs(g.holds(g.parse("any()"), f), False)

    def random_tree(self, rnd, depth=0):
        r = rnd.random()
        if depth > 3 or r < .4:
            return ("is", "feature", rnd.choice("abcd"))
        if r < .55:
            return ("not", self.random_tree(rnd, depth + 1))
        return (rnd.choice(["all", "any"]), [self.random_tree(rnd, depth + 1) for _ in range(rnd.randrange(0, 4))])

    def render(self, t):
        if t[0] == "is":
            return f'{t[1]} = "{t[2]}"'
        if t[0] == "not":
            return f"not({self.render(t[1])})"
        return f"{t[0]}({', '.join(self.render(x) for x in t[1])})"

    def python(self, t, f):
        if t[0] == "is":
            return t[2] in f
        if t[0] == "not":
            return not self.python(t[1], f)
        vals = [self.python(x, f) for x in t[1]]
        return all(vals) if t[0] == "all" else any(vals)

    def test_random_predicates_read_back_and_hold_as_python_says(self):
        rnd = random.Random(8)
        for _ in range(1500):
            t = self.random_tree(rnd)
            self.assertEqual(g.parse(self.render(t)), t)
            f = set(rnd.sample("abcd", rnd.randrange(5)))
            self.assertIs(g.holds(t, f), self.python(t, f))

    def test_fuzzed_predicates_read_or_are_refused(self):
        rnd = random.Random(9)
        alphabet = list('(),= "') + ["all", "any", "not", "feature", '"a"', "test", "x"]
        for _ in range(4000):
            text = "".join(rnd.choice(alphabet) for _ in range(rnd.randrange(0, 12)))
            try:
                t = g.parse(text)
            except g.CfgError:
                continue
            self.assertIn(g.holds(t, {"a"}), (True, False, None))


class Strip(unittest.TestCase):
    def test_comments_go_and_strings_and_offsets_stay(self):
        src = 'a // compile_error!("x")\n/* b /* nested */ c */ "// not a comment" \'"\' \'a x\nr#"/* raw */"# e'
        out = g.strip(src)
        self.assertEqual(len(out), len(src))
        self.assertEqual(out.count("\n"), src.count("\n"))
        self.assertNotIn("compile_error", out)
        self.assertNotIn("nested", out)
        self.assertIn('"// not a comment"', out)
        self.assertIn('r#"/* raw */"#', out)
        self.assertTrue(out.rstrip().endswith("e"))

    def test_the_code_view_blanks_inside_strings_and_chars_only(self):
        src = 'x("a(b") r#"c)"# \'(\' y\n"two\nlines" z'
        code = g.strip(src, keep_strings=False)
        self.assertEqual(len(code), len(src))
        self.assertEqual(code.count("\n"), src.count("\n"))
        self.assertEqual(code, 'x("   ") r#"  "# \' \' y\n"   \n     " z')

    def test_fuzzed_text_keeps_its_length(self):
        rnd = random.Random(10)
        alphabet = list("ab/*\"'#r\n\\ {}") + ["//", "/*", "*/", 'r#"', '"#']
        for _ in range(3000):
            text = "".join(rnd.choice(alphabet) for _ in range(rnd.randrange(0, 40)))
            self.assertEqual(len(g.strip(text)), len(text))


def tree(files):
    d = Path(tempfile.mkdtemp())
    for rel, text in files.items():
        (d / rel).parent.mkdir(parents=True, exist_ok=True)
        (d / rel).write_text(text)
    return d


class Walk(unittest.TestCase):
    def found(self, files):
        return {(s.file, s.message): s.conditions for s in g.sites(tree(files))}

    def test_a_guard_carries_the_cfg_of_every_mod_on_its_way(self):
        got = self.found({
            "src/lib.rs": '#[cfg(feature = "a")]\npub mod m;\nmod n;\n',
            "src/m.rs": '#[cfg(feature = "b")]\nmod deep;\n#[cfg(feature = "c")]\ncompile_error!("in m");\n',
            "src/m/deep.rs": 'compile_error!(\n    "deep \\\n     down");\n',
            "src/n/mod.rs": "mod leaf;\n", "src/n/leaf.rs": '#![cfg(feature = "x")]\ncompile_error!("leaf");\n',
        })
        a, b, c, x = (("is", "feature", k) for k in "abcx")
        self.assertEqual(got, {("src/m.rs", "in m"): (a, c), ("src/m/deep.rs", "deep down"): (a, b),
                               ("src/n/leaf.rs", "leaf"): (x,)})

    def test_path_attributes_inline_mods_comments_and_strings(self):
        got = self.found({
            "src/lib.rs": ('#[path = "elsewhere.rs"]\nmod p;\n'
                           '#[cfg(feature = "i")]\nmod inline {\n    #[cfg(feature = "j")]\n    compile_error!("inner");\n}\n'
                           '// compile_error!("commented");\n'
                           'const S: &str = "compile_error!(\\"quoted\\")";\n'
                           'fn f() { let x = 1; }\ncompile_error!("bare");\n'),
            "src/elsewhere.rs": 'compile_error!("via path");\n',
            "src/stray.rs": 'compile_error!("never declared");\n',
        })
        i, j = ("is", "feature", "i"), ("is", "feature", "j")
        self.assertEqual(got, {("src/elsewhere.rs", "via path"): (), ("src/lib.rs", "inner"): (i, j),
                               ("src/lib.rs", "bare"): ()})

    def test_an_attribute_belongs_to_the_next_item_only(self):
        got = self.found({"src/lib.rs": '#[cfg(feature = "a")]\nfn f() {}\ncompile_error!("free");\n'})
        self.assertEqual(got, {("src/lib.rs", "free"): ()})

    def test_refusals_need_every_condition_surely_true(self):
        s = [g.Site("x.rs", 1, (("is", "feature", "a"), ("is", "miri", None)), "m"),
             g.Site("y.rs", 2, (("is", "feature", "a"),), "n")]
        self.assertEqual([x.message for x in g.refusals(s, {"a"})], ["n"])
        self.assertEqual(g.refusals(s, set()), [])


class ThisTree(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.sites = g.sites(ROOT)

    def test_every_compile_error_of_the_kernel_is_found_with_its_words(self):
        count = 0
        for p in (ROOT / "src").rglob("*.rs"):
            count += len(re.findall(r"compile_error!", g.strip(p.read_text(encoding="utf-8"))))
        self.assertEqual(len(self.sites), count)
        self.assertTrue(all(s.message for s in self.sites))

    def test_what_the_kernel_refuses_is_refused_in_its_words(self):
        base = ["microkernel-core", "nonos-production", "capsule-serial-debug", "nonos-smp"]
        cases = {"nonos-capsule-nsh-front": "nsh.front signs and attests through nsh.attest",
                 "nonos-dev-unconfined-dma": "nonos-dev-unconfined-dma lets a device",
                 "nonos-smp-shootdown-proof": "nonos-smp-shootdown-proof is a boot proof"}
        for feature, words in cases.items():
            got = [s.message for s in g.refusals(self.sites, g.closure(ROOT, base + [feature]))]
            self.assertTrue(any(words in m for m in got), (feature, got))
        self.assertEqual(g.refusals(self.sites, g.closure(ROOT, base)), [])
        release = ["microkernel-core", "nonos-release", "nonos-matrix-usb-probe"]
        got = [s.message for s in g.refusals(self.sites, g.closure(ROOT, release))]
        self.assertTrue(any("is a boot-matrix probe" in m for m in got), got)
        matrix = ["microkernel-desktop-gui", "nonos-smp", "nonos-matrix-usb-probe"]
        got = [s.message for s in g.refusals(self.sites, g.closure(ROOT, matrix))]
        self.assertFalse([m for m in got if "boot-matrix probe" in m], "the matrix kernel builds")
        got = g.refusals(self.sites, g.closure(ROOT, base + ["nonos-capsule-attack", "nonos-release"]))
        self.assertTrue(any("attack suite" in s.message for s in got))
        self.assertFalse(g.refusals(self.sites, g.closure(ROOT, base + ["nonos-capsule-attack"])))

    def test_every_profile_the_tree_builds_passes(self):
        profiles = json.loads((ROOT / "tools/nix/profiles.json").read_text())
        n = 0
        for name, kinds in profiles.items():
            for kind, res in kinds.items():
                if isinstance(res, dict) and "enabled" in res:
                    n += 1
                    self.assertEqual(g.refusals(self.sites, set(res["enabled"])), [], (name, kind))
        self.assertGreater(n, 10)

    def test_features_close_over_cargo_toml_and_unknown_ones_are_named(self):
        on = g.closure(ROOT, ["microkernel-full-gui"])
        self.assertIn("microkernel-desktop-gui", on)
        self.assertIn("nonos-capsule-acpi", on)
        self.assertEqual(g.unknown(ROOT, ["microkernel-core", "no-such-feature"]), ["no-such-feature"])


if __name__ == "__main__":
    unittest.main()
