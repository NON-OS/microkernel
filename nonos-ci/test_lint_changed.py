# NONOS Operating System (AGPL-3.0-or-later)
"""lint_changed.py lints the crates the flake checks that hold a changed
Rust file or mount it as their own source, once each, strictly over all targets on the host and on aarch64,
with the flake's lintNone and lintLib exceptions, and no other crate."""

import importlib.util
import os
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("lint_changed", os.path.join(HERE, "lint_changed.py"))
lc = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(lc)

CHECKS = '''
  lintLib = [
    "half_proofs" "other_proofs"
  ];
  lintNone = [ "dirty_proofs" ];
'''


class Lint(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = Path(d.name)
        for crate, lock in (("userland/a_proofs", True), ("userland/half_proofs", True), ("userland/dirty_proofs", True),
                            ("userland/nolock_proofs", False), ("userland/lib_x", True), ("userland/lane/rt", True),
                            ("userland/a_proofs/shim", True)):
            (self.root / crate / "src").mkdir(parents=True)
            (self.root / crate / "Cargo.toml").write_text("[package]\n")
            if lock:
                (self.root / crate / "Cargo.lock").write_text("")
        self.lanes = {"userland/lane/rt": ""}

    def picked(self, changed):
        return [d.relative_to(self.root).as_posix() for d in lc.crates(self.root, changed, self.lanes)]

    def test_the_crates_the_flake_checks_that_hold_a_change_once_each(self):
        changed = ["userland/a_proofs/src/x.rs", "userland/a_proofs/src/y.rs", "userland/lib_x/src/l.rs",
                   "userland/nolock_proofs/src/n.rs", "userland/lane/rt/src/r.rs", "userland/a_proofs/README.md",
                   "userland/a_proofs/shim/src/s.rs", "tools/t.rs"]
        self.assertEqual(self.picked(changed), ["userland/a_proofs", "userland/lane/rt"])

    def test_a_crate_that_mounts_a_change_is_linted_and_one_that_depends_on_it_is_not(self):
        (self.root / "src/net").mkdir(parents=True)
        (self.root / "src/net/frame.rs").write_text('#[path = "bits.rs"]\nmod bits;\n')
        (self.root / "src/net/bits.rs").write_text("")
        (self.root / "src/other.rs").write_text("")
        (self.root / "userland/a_proofs/src/lib.rs").write_text('#[path = "../../../src/net/frame.rs"]\nmod frame;\n')
        (self.root / "userland/half_proofs/Cargo.toml").write_text(
            '[package]\n[dependencies]\na = { path = "../a_proofs" }\n')
        self.assertEqual(self.picked(["src/net/frame.rs"]), ["userland/a_proofs"])
        self.assertEqual(self.picked(["src/net/bits.rs"]), ["userland/a_proofs"], "through a mounted file")
        self.assertEqual(self.picked(["src/other.rs"]), [])

    def test_the_flake_exceptions_and_both_machines(self):
        dirs = [self.root / "userland/a_proofs", self.root / "userland/half_proofs", self.root / "userland/dirty_proofs"]
        runs = [(d.name, args) for d, args in lc.commands(self.root, dirs, CHECKS, arm=True)]
        self.assertEqual([name for name, _ in runs], ["a_proofs", "a_proofs", "half_proofs", "half_proofs"])
        full, full_arm, half, half_arm = (args for _, args in runs)
        self.assertIn("--all-targets", full)
        self.assertNotIn("--all-targets", half)
        for args in runs:
            self.assertEqual(args[1][-3:], ["--", "-D", "warnings"])
            self.assertIn("--release", args[1])
        self.assertNotIn("--target", full)
        self.assertEqual(full_arm[full_arm.index("--target") + 1], "aarch64-unknown-linux-gnu")
        self.assertIn("--target", half_arm)
        self.assertEqual(len(lc.commands(self.root, dirs, CHECKS, arm=False)), 2)

    def test_the_lists_are_read_from_checks_nix(self):
        self.assertEqual(lc.nix_list(CHECKS, "lintNone"), ["dirty_proofs"])
        self.assertEqual(lc.nix_list(CHECKS, "lintLib"), ["half_proofs", "other_proofs"])
        real = (Path(HERE).parent / "tools/nix/checks.nix").read_text()
        self.assertTrue(lc.nix_list(real, "lintNone") and lc.nix_list(real, "lintLib"))
        self.assertIn("tools/nonos-install-mac", lc.nix_list(real, "needsReleaseKeys"))

    def test_the_stand_in_keys_have_the_form_of_the_release_keys(self):
        env = lc.key_env(self.root)
        ed25519, mldsa65 = (Path(env[k]).read_bytes() for k in ("NONOS_TRUST_ANCHOR_PUBKEY", "NONOS_MLDSA65_PUBKEY"))
        self.assertEqual(len(ed25519), 32)
        self.assertEqual((mldsa65[:11], len(mldsa65)), (b"NONOSPK1\x03\x07\xa0", 11 + 1952))


if __name__ == "__main__":
    unittest.main()
