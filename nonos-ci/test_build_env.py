# NONOS Operating System (AGPL-3.0-or-later)
"""nonos-ci/build_env.py on small trees made for each case, and on this
tree with the linux_box recipe of 24 December put back."""

import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import build_env  # noqa: E402

ROOT = os.path.dirname(HERE)

POLICY_BUILD = """
#[path = "build/guard.rs"]
mod guard;
fn main() {
    if std::env::var_os("CARGO_FEATURE_VENDOR").is_none() { return; }
    let set = std::env::var_os("NEED_X").is_some();
    guard::may(set);
}
"""
GUARD = """
pub fn may(set: bool) {
    if !set { panic!("NEED_X is not set, so the table would be empty"); }
}
"""


def crate(name, deps="", features="", build=None):
    text = f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
    if build:
        text += f'build = "{build}"\n'
    if features:
        text += "[features]\n" + features + "\n"
    if deps:
        text += "[dependencies]\n" + deps + "\n"
    return text


def capsule_mk(slug, d):
    return f"CAPSULE_SLUG := {slug}\nCAPSULE_DIR := {d}\n"


def nix(blocks):
    return ("{ lib }:\nlet\n  compiled =\n    e:\n    build {\n      script = ''\n        export PATH=x:$PATH\n"
            + blocks + "        cd ${e.dir}\n      '';\n    };\n\n  one = e: compiled e;\nin { }\n")


class Case(unittest.TestCase):
    def tree(self, files, slugs):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        base = {
            "userland/policy/Cargo.toml": crate("policy", features='default = ["vendor"]\nvendor = []'),
            "userland/policy/build.rs": POLICY_BUILD,
            "userland/policy/build/guard.rs": GUARD,
            "tools/nix/capsules.json": json.dumps([{"slug": s, "dir": f"userland/capsule_{s}", "prebuilt": "",
                                                     "cargo_features": ""} for s in slugs]),
        }
        for s in slugs:
            base[f"userland/capsule_{s}/Capsule.mk"] = capsule_mk(s, f"userland/capsule_{s}")
        base.update(files)
        for path, text in base.items():
            full = os.path.join(d.name, path)
            os.makedirs(os.path.dirname(full), exist_ok=True)
            with open(full, "w") as f:
                f.write(text)
        return build_env.check(d.name)[1]


class Refusals(Case):
    def test_a_capsule_set_in_make_alone_is_named_for_the_flake(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy" }'),
            "mk/x.mk": "$(a_BIN): export NEED_X := y\n",
            "tools/nix/capsules.nix": nix(""),
        }, ["a"])
        self.assertEqual(problems, [
            "capsule a (userland/capsule_a) runs userland/policy/build.rs, which refuses to build without "
            "NEED_X; the flake does not set it for a (tools/nix/capsules.nix)"])

    def test_set_in_both_is_clean_and_set_in_neither_names_both(self):
        files = {"userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy" }')}
        both = self.tree({**files, "mk/x.mk": "$(b_BIN) $(a_BIN): export NEED_X := y\n",
                          "tools/nix/capsules.nix": nix(
                              "        ${lib.optionalString (e.slug == \"b\" || e.slug == \"a\") ''\n"
                              "          export NEED_X=${y}\n        ''}\n")}, ["a"])
        self.assertEqual(both, [])
        neither = self.tree({**files, "tools/nix/capsules.nix": nix("")}, ["a"])
        self.assertEqual(len(neither), 2, neither)
        self.assertIn("make does not set it for a", neither[0])

    def test_an_export_for_every_build_counts_on_both_sides(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy" }'),
            "mk/x.mk": "export NEED_X OTHER\n",
            "tools/nix/capsules.nix": nix("        export NEED_X=1\n"),
        }, ["a"])
        self.assertEqual(problems, [])

    def test_an_export_for_another_capsule_does_not_count(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy" }'),
            "mk/x.mk": "$(b_BIN): export NEED_X := y\n",
            "tools/nix/capsules.nix": nix("        ${lib.optionalString (e.slug == \"b\") ''\n"
                                          "          export NEED_X=1\n        ''}\n"),
        }, ["a"])
        self.assertEqual(len(problems), 2, problems)


class Features(Case):
    def test_an_optional_dependency_no_feature_turns_on_is_not_built(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy", optional = true }',
                                                    features='tables = ["dep:policy"]'),
            "tools/nix/capsules.nix": nix(""),
        }, ["a"])
        self.assertEqual(problems, [])

    def test_a_feature_that_names_the_dependency_alone_turns_it_on(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy", optional = true }',
                                                    features='default = ["tables"]\ntables = ["dep:policy"]'),
            "tools/nix/capsules.nix": nix(""),
        }, ["a"])
        self.assertEqual(len(problems), 2, problems)

    def test_without_the_gating_feature_the_script_refuses_nothing(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'policy = { path = "../policy", default-features = false }'),
            "tools/nix/capsules.nix": nix(""),
        }, ["a"])
        self.assertEqual(problems, [])

    def test_the_feature_turned_on_through_a_feature_of_the_capsule(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate(
                "a", 'policy = { path = "../policy", default-features = false, optional = true }',
                features='default = ["tables"]\ntables = ["dep:policy", "policy/vendor"]'),
            "tools/nix/capsules.nix": nix(""),
        }, ["a"])
        self.assertEqual(len(problems), 2, problems)

    def test_reached_through_another_crate_and_a_build_script_of_its_own(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a", 'mid = { path = "../mid" }'),
            "userland/mid/Cargo.toml": crate("mid", 'policy = { path = "../policy" }'),
            "userland/capsule_b/Cargo.toml": crate("b", build="../shared/build.rs"),
            "userland/shared/build.rs": 'fn main() { let k = env!("KEY_FILE"); let o = env!("OUT_DIR"); }\n',
            "tools/nix/capsules.nix": nix(""),
        }, ["a", "b"])
        self.assertEqual(len(problems), 4, problems)
        self.assertTrue(any("capsule a" in p and "NEED_X" in p for p in problems))
        self.assertTrue(any("capsule b" in p and "userland/shared/build.rs" in p and "KEY_FILE" in p for p in problems))
        self.assertFalse(any("OUT_DIR" in p for p in problems))

    def test_an_unwrapped_read_refuses_and_an_optional_one_does_not(self):
        problems = self.tree({
            "userland/capsule_a/Cargo.toml": crate("a"),
            "userland/capsule_a/build.rs": 'fn main() { std::env::var("MUST").expect("set"); '
                                          'let _ = std::env::var_os("MAY"); '
                                          'eprintln!("ELSEWHERE is not set by this script"); }\n',
            "tools/nix/capsules.nix": nix(""),
        }, ["a"])
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(all("MUST" in p for p in problems))


class GuestPolicies(unittest.TestCase):
    """make binds the test guests of userland/linux_guests into the vendor table
    of linux and linux_box (GuestPolicies.mk); the flake, whose capsules can
    ship, binds none (tools/nix/capsules.nix says why)."""

    def test_make_alone_binds_the_test_guests(self):
        tree = build_env.src_closure.Tree(ROOT)
        every, per = build_env.make_sets(tree)
        self.assertNotIn("NONOS_LINUX_GUEST_POLICIES", every)
        self.assertEqual(sorted(s for s, v in per.items() if "NONOS_LINUX_GUEST_POLICIES" in v), ["linux", "linux_box"])
        every, per = build_env.flake_sets(tree)
        self.assertNotIn("NONOS_LINUX_GUEST_POLICIES", every)
        self.assertEqual([s for s, v in per.items() if "NONOS_LINUX_GUEST_POLICIES" in v], [])


class ThisTree(unittest.TestCase):
    def test_this_tree_is_clean(self):
        count, problems = build_env.check(ROOT)
        self.assertEqual(problems, [])
        self.assertGreater(count, 300)

    def test_the_linux_box_recipe_of_24_december_is_caught(self):
        nix_path = "tools/nix/capsules.nix"
        with open(os.path.join(ROOT, nix_path)) as f:
            text = f.read()
        start = text.index('${lib.optionalString (e.slug == "linux_box")')
        end = text.index("''}", start) + 3
        _, problems = build_env.check(ROOT, {nix_path: text[:start] + text[end:]})
        self.assertEqual(problems, [
            "capsule linux_box (userland/capsule_linux_box) runs userland/nonos_linux_policy/build.rs, which "
            "refuses to build without NONOS_LINUX_USERLAND; the flake does not set it for linux_box "
            "(tools/nix/capsules.nix)"])


if __name__ == "__main__":
    unittest.main()
