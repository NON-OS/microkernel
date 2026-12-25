# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each fetch the tree pins holds one hash wherever it is written (drift.py):
a crate across the locks and upstream-src.json, a file across sources.txt
and the .nix pins, a git tree across the pin files; a hash that is no
SHA-256 fails; a fetch unpacked is not compared with the file."""

import json
import os
import unittest

from nonos_sbom import drift

A = "a" * 64
B = "b" * 64
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def lock(*pkgs):
    return "".join(f'[[package]]\nname = "{n}"\nversion = "{v}"\n'
                   f'source = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "{h}"\n\n'
                   for n, v, h in pkgs)


def check(files):
    return drift.drift(drift.records(files))


class Tree(unittest.TestCase):
    def test_every_pin_of_the_tree_holds_one_hash(self):
        recs = drift.records(drift.tree(ROOT))
        self.assertGreater(len(recs), 1000)
        self.assertEqual(drift.drift(recs), [])


class Crates(unittest.TestCase):
    def test_one_crate_in_two_locks_with_two_checksums_fails(self):
        bad = check({"a/Cargo.lock": lock(("serde", "1.0.0", A)), "b/Cargo.lock": lock(("serde", "1.0.0", B))})
        self.assertEqual(len(bad), 1)
        self.assertIn("crate serde@1.0.0 has 2 hashes", bad[0])
        self.assertIn("a/Cargo.lock", bad[0])
        self.assertIn("b/Cargo.lock", bad[0])

    def test_the_same_checksum_and_other_versions_pass(self):
        self.assertEqual(check({"a/Cargo.lock": lock(("serde", "1.0.0", A)),
                                "b/Cargo.lock": lock(("serde", "1.0.0", A), ("serde", "1.0.1", B))}), [])

    def test_a_crate_url_and_upstream_src_are_the_crate(self):
        files = {"a/Cargo.lock": lock(("ripgrep", "15.2.0", A)),
                 "tools/nix/sources.txt": f"ripgrep https://static.crates.io/crates/ripgrep/ripgrep-15.2.0.crate {B} MIT\n",
                 "tools/nix/upstream-src.json": json.dumps({"trees": {"x": {"crate": "ripgrep", "version": "15.2.0", "sha256": A},
                                                                     "own": {"own": "NONOS code"}}})}
        bad = check(files)
        self.assertEqual(len(bad), 1)
        self.assertIn("crate ripgrep@15.2.0", bad[0])
        self.assertIn("tools/nix/sources.txt", bad[0])


class Files(unittest.TestCase):
    def test_a_file_pinned_in_sources_and_inline_with_two_hashes_fails(self):
        nix = f'tarball = pkgs.fetchurl {{ url = "https://x.org/bz-1.0.tar.gz"; sha256 = "{B}"; }};'
        bad = check({"tools/nix/sources.txt": f"bz https://x.org/bz-1.0.tar.gz {A} bzip2-1.0.6\n", "tools/nix/r.nix": nix})
        self.assertEqual(len(bad), 1)
        self.assertIn("file https://x.org/bz-1.0.tar.gz", bad[0])

    def test_a_named_pin_counts_and_an_unpacked_fetch_does_not(self):
        named = f'busyboxPin = {{ url = "https://x.org/bz-1.0.tar.gz"; sha256 = "{A}"; }};'
        unpacked = f'src = fetchzip {{ url = "https://x.org/bz-1.0.tar.gz"; hash = "sha256-{"A" * 43}="; }};'
        self.assertEqual(check({"tools/nix/sources.txt": f"bz https://x.org/bz-1.0.tar.gz {A} MIT\n",
                                "tools/nix/u.nix": named, "tools/nix/z.nix": unpacked}), [])
        self.assertEqual(len(check({"tools/nix/sources.txt": f"bz https://x.org/bz-1.0.tar.gz {B} MIT\n",
                                    "tools/nix/u.nix": named})), 1)

    def test_a_hash_that_is_no_sha256_fails(self):
        bad = check({"tools/nix/sources.txt": "bz https://x.org/bz.tar.gz abc123 MIT\n"})
        self.assertEqual(len(bad), 1)
        self.assertIn("no SHA-256", bad[0])


class Git(unittest.TestCase):
    def test_one_commit_in_two_pin_files_with_two_hashes_fails(self):
        rev = "e7bc24f073abb209d28832ce3ebd49b35d8aa7a3"
        sri = lambda c: "sha256-" + c * 43 + "="
        gs = json.dumps({"sources": {rev: {"url": "https://github.com/wasm3/suite", "hash": sri("A")}}})
        nix = f'x = fetchFromGitHub {{ owner = "wasm3"; repo = "suite"; rev = "{rev}"; hash = "{sri("B")}"; }};'
        bad = check({"tools/nix/git-sources.json": gs, "tools/nix/c.nix": nix})
        self.assertEqual(len(bad), 1)
        self.assertIn(f"git https://github.com/wasm3/suite@{rev}", bad[0])
        nix_same = nix.replace(sri("B"), sri("A"))
        self.assertEqual(check({"tools/nix/git-sources.json": gs, "tools/nix/c.nix": nix_same}), [])


if __name__ == "__main__":
    unittest.main()
