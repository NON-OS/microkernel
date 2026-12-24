# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The completeness check of the bill of materials (closure.py): a fetch
the tree pins and the bill lacks fails, by hash, URL or a git crate's tree;
a fetch only an input pins is the input's; the known gaps only shrink."""

import json
import os
import re
import subprocess
import unittest

from nonos_sbom import closure

EMPTY = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
H = [f"{i:x}" * 64 for i in range(1, 7)]


def fetch(name, h, url):
    return {"name": name, "outputs": {"out": {"path": f"/nix/store/x-{name}", "hash": h, "method": "flat"}},
            "env": {"urls": url}}


def graph(components, *fetches):
    sbom = {"name": "nonos.cdx.json", "outputs": {"out": {"path": "/nix/store/x-bom"}},
            "env": {"bom": json.dumps({"components": components})}}
    return {f"/nix/store/{i}.drv": d for i, d in enumerate([sbom, *fetches])}


class Hashes(unittest.TestCase):
    def test_hex_sri_and_nix32_read_alike(self):
        self.assertEqual(closure.hex_of(EMPTY), EMPTY)
        self.assertEqual(closure.hex_of("sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU="), EMPTY)
        self.assertEqual(closure.hex_of("0mdqa9w1p6cmli6976v4wi0sw9r4p5prkj7lzfd1877wk11c9c73"), EMPTY)

    def test_what_is_no_sha256_is_none(self):
        for h in ("", None, "sha512-AAAA", "sha256-AAAA", "xyz", EMPTY[:-1]):
            self.assertIsNone(closure.hex_of(h))


class Missing(unittest.TestCase):
    def gaps(self, components, *fetches, pinned=None):
        return [g[0] for g in closure.missing(graph(components, *fetches), pinned or (lambda h: True))]

    def test_a_fetch_the_bill_names_by_hash_or_url_is_in(self):
        bill = [{"name": "a", "hashes": [{"alg": "SHA-256", "content": H[0]}]},
                {"name": "b", "externalReferences": [{"type": "distribution", "url": "https://b.example/b.tar.gz"}]},
                {"name": "c", "properties": [{"name": "nix:narHash", "value": "sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU="}]}]
        self.assertEqual(self.gaps(bill, fetch("a", H[0], "https://a.example/a"),
                                   fetch("b", H[1], "https://b.example/b.tar.gz"), fetch("c", EMPTY, "x")), [])

    def test_a_git_crate_is_in_by_its_tree(self):
        bill = [{"name": "swash", "externalReferences": [{"type": "vcs", "url": "git+https://github.com/o/swash?rev=1#2884db1"}]}]
        self.assertEqual(self.gaps(bill, fetch("swash-2884db1", H[2], "https://github.com/o/swash.git")), [])

    def test_a_pinned_fetch_the_bill_lacks_fails_and_an_unpinned_one_is_the_inputs(self):
        gaps = self.gaps([], fetch("zlib", H[3], "https://z.example/zlib.tar.gz"),
                         fetch("gcc", H[4], "https://gnu.example/gcc.tar.xz"), pinned=lambda h: h == H[3])
        self.assertEqual(gaps, ["zlib"])

    def test_a_build_with_no_bill_is_refused(self):
        with self.assertRaises(SystemExit):
            closure.missing({"/nix/store/a.drv": fetch("a", H[0], "u")}, lambda h: True)


class Known(unittest.TestCase):
    def test_a_new_gap_and_a_stale_known_one_both_fail(self):
        known = [{"name": "old", "sha256": H[5], "why": "x"}]
        lines = closure.compare([("new", "u", H[3])], known)
        self.assertEqual(len(lines), 2)
        self.assertTrue(lines[0].startswith("not in the bill: new"))
        self.assertIn("take it out", lines[1])
        self.assertEqual(closure.compare([("old", "u", H[5])], known), [])

    def test_each_known_gap_says_why(self):
        with open(closure.KNOWN) as f:
            known = json.load(f)
        self.assertEqual(len({k["sha256"] for k in known}), len(known))
        for k in known:
            self.assertRegex(k["sha256"], r"^[0-9a-f]{64}$")
            self.assertTrue(k["name"] and k["why"], k)

    def test_the_tree_pins_are_read_from_tracked_files(self):
        root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        pins = closure.tree_hashes(root)
        with open(os.path.join(root, "tools/nix/firmware.json")) as f:
            fw = json.load(f)
        self.assertTrue(all(f["sha256"] in pins for f in fw["files"]))


@unittest.skipUnless(os.environ.get("NONOS_SBOM_CLOSURE"), "set NONOS_SBOM_CLOSURE=1 to evaluate the standard release")
class Release(unittest.TestCase):
    def test_every_fetch_the_standard_release_pins_is_in_its_bill(self):
        root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        self.assertEqual(closure.main(["--root", root]), 0)


if __name__ == "__main__":
    unittest.main()
