# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A catalogue content on the install medium: its tar beside the images,
and each Debian package it pins laid by its pool file's name, held to its
sha256, fetched once and kept; one that does not hold its pin is named
and never laid."""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import medium, medium_debs  # noqa: E402

GMP, ZLIB = b"gmp deb bytes", b"zlib deb bytes"
POOL = "https://pool.example/kali"


def line(name, file, body):
    return f"{name} 1.0 {file} {hashlib.sha256(body).hexdigest()}"


def root_with(debs, package="simplex-core"):
    """A root whose catalogue holds one source recipe pinning `debs`."""
    root = Path(tempfile.mkdtemp())
    (root / "userland/capsule_market").mkdir(parents=True)
    recipe = {"kind": "source", "package": package, "pool": POOL, "debs": "\n".join(debs) + "\n"}
    (root / medium_debs.CATALOGUE).write_text(json.dumps({"apps": [recipe, {"kind": "image", "package": "x"}]}))
    return root


class Pool:
    def __init__(self, files):
        self.files, self.asked = files, []

    def __call__(self, url):
        self.asked.append(url)
        if url not in self.files:
            raise OSError("404")
        return self.files[url]


TWO = [line("libgmp10", "pool/main/g/gmp/libgmp10_1.0_amd64.deb", GMP),
       line("zlib1g", "pool/main/z/zlib/zlib1g_1.0_amd64.deb", ZLIB)]
FILES = {f"{POOL}/pool/main/g/gmp/libgmp10_1.0_amd64.deb": GMP,
         f"{POOL}/pool/main/z/zlib/zlib1g_1.0_amd64.deb": ZLIB}


class MediumDebs(unittest.TestCase):
    def test_the_simplex_core_pins_its_closure_and_a_language_pins_none(self):
        got = medium_debs.pins(ROOT, ["simplex-core"])
        self.assertTrue(got)
        names = [p[2].rsplit("/", 1)[-1] for _, p in got]
        self.assertEqual(len(names), len(set(names)))
        self.assertTrue(all(len(p[3]) == 64 for _, p in got))
        self.assertEqual(medium_debs.pins(ROOT, list(medium.LISTINGS)), [])

    def test_each_package_is_laid_by_its_name_and_fetched_once(self):
        root, tree = root_with(TWO), Path(tempfile.mkdtemp())
        pool = Pool(FILES)
        self.assertEqual(medium_debs.lay(root, ["simplex-core"], tree, fetch=pool), [])
        self.assertEqual((tree / "libgmp10_1.0_amd64.deb").read_bytes(), GMP)
        self.assertEqual((tree / "zlib1g_1.0_amd64.deb").read_bytes(), ZLIB)
        self.assertEqual(len(pool.asked), 2)
        again = Pool({})
        self.assertEqual(medium_debs.lay(root, ["simplex-core"], Path(tempfile.mkdtemp()), fetch=again), [])
        self.assertEqual(again.asked, [])

    def test_a_package_not_its_pin_is_named_and_not_laid(self):
        root, tree = root_with(TWO), Path(tempfile.mkdtemp())
        changed = dict(FILES)
        changed[f"{POOL}/pool/main/z/zlib/zlib1g_1.0_amd64.deb"] = b"other bytes"
        said = medium_debs.lay(root, ["simplex-core"], tree, fetch=Pool(changed))
        self.assertEqual(len(said), 1)
        self.assertIn("zlib1g", said[0])
        self.assertFalse((tree / "zlib1g_1.0_amd64.deb").exists())
        self.assertEqual((tree / "libgmp10_1.0_amd64.deb").read_bytes(), GMP)

    def test_a_recipe_not_asked_for_lays_nothing(self):
        root, tree = root_with(TWO), Path(tempfile.mkdtemp())
        pool = Pool(FILES)
        self.assertEqual(medium_debs.lay(root, ["simplex-chat"], tree, fetch=pool), [])
        self.assertEqual((list(tree.iterdir()), pool.asked), ([], []))

    def test_two_packages_under_one_name_are_refused(self):
        other = line("zlib1g-other", "pool/other/zlib1g_1.0_amd64.deb", b"else")
        root, tree = root_with(TWO + [other]), Path(tempfile.mkdtemp())
        pool = Pool(dict(FILES, **{f"{POOL}/pool/other/zlib1g_1.0_amd64.deb": b"else"}))
        said = medium_debs.lay(root, ["simplex-core"], tree, fetch=pool)
        self.assertEqual(said, ["zlib1g_1.0_amd64.deb: two pinned packages have this name on the medium"])
        self.assertEqual((list(tree.iterdir()), pool.asked), ([], []))

    def test_the_content_of_a_recipe_is_wanted_on_the_medium(self):
        files = medium.wanted(ROOT, ("simplex-core",))
        self.assertEqual([f.kind for f in files], ["content"])
        self.assertEqual(files[0].name, f"{files[0].pin}.tar")


if __name__ == "__main__":
    unittest.main()
