# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The closure a recipe holds (asset_debs.py): each .deb comes from the
dated pool by its path and its pinned sha256, with no index read; one
missing or changed is refused by its name and version; a cached file is
used only while it holds its pin; the same pins give the same files on any
later day; and a recipe whose pool or debs do not hold is refused. Run:
python3 -m unittest discover -s tools/nonos_market_catalogue -t tools"""

import hashlib
import tempfile
import unittest
from pathlib import Path

from . import asset_debs
from .asset_needs import lines

GMP, ZLIB = b"libgmp10's .deb", b"zlib1g's .deb"
POOL = "https://old.kali.org/kali"
PINS = [("libgmp10", "2:6.3.0+dfsg-5+b2", "pool/main/g/gmp/libgmp10_6.3.0+dfsg-5+b2_amd64.deb",
         hashlib.sha256(GMP).hexdigest()),
        ("zlib1g", "1:1.3.2-3", "pool/main/z/zlib/zlib1g_1.3.2-3_amd64.deb", hashlib.sha256(ZLIB).hexdigest())]


class Pool:
    """The dated pool: its files by URL, and every URL asked."""

    def __init__(self, files=None):
        self.files = {asset_debs.url(POOL, PINS[0][2]): GMP, asset_debs.url(POOL, PINS[1][2]): ZLIB}
        self.files.update(files or {})
        self.asked = []

    def __call__(self, url):
        self.asked.append(url)
        if url not in self.files:
            raise OSError("HTTP Error 404: Not Found")
        return self.files[url]


class Fetched(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.cache = Path(self.d.name)

    def tearDown(self):
        self.d.cleanup()

    def test_each_deb_comes_from_the_pool_by_its_path_and_pin(self):
        pool = Pool()
        self.assertEqual(asset_debs.fetched(PINS, POOL, self.cache, pool), {"libgmp10": GMP, "zlib1g": ZLIB})
        self.assertEqual(pool.asked, [f"{POOL}/pool/main/g/gmp/libgmp10_6.3.0%2Bdfsg-5%2Bb2_amd64.deb",
                                      f"{POOL}/pool/main/z/zlib/zlib1g_1.3.2-3_amd64.deb"])
        self.assertFalse(any("dists" in u or "Packages" in u for u in pool.asked), "no index is read")

    def test_two_runs_from_empty_caches_give_the_same_files(self):
        with tempfile.TemporaryDirectory() as other:
            self.assertEqual(asset_debs.fetched(PINS, POOL, self.cache, Pool()),
                             asset_debs.fetched(PINS, POOL, Path(other), Pool()))

    def test_a_changed_deb_is_refused_by_name(self):
        changed = Pool({asset_debs.url(POOL, PINS[1][2]): ZLIB + b"!"})
        with self.assertRaisesRegex(ValueError, r"^zlib1g 1:1\.3\.2-3: .* has sha256 [0-9a-f]{64}, the recipe pins "):
            asset_debs.fetched(PINS, POOL, self.cache, changed)
        self.assertFalse((self.cache / f"{PINS[1][3]}.deb").exists(), "a changed file is not kept")

    def test_a_missing_deb_is_refused_by_name(self):
        pool = Pool()
        del pool.files[asset_debs.url(POOL, PINS[0][2])]
        with self.assertRaisesRegex(ValueError, r"^libgmp10 2:6\.3\.0\+dfsg-5\+b2: .* is missing \(HTTP Error 404"):
            asset_debs.fetched(PINS, POOL, self.cache, pool)

    def test_a_cached_deb_is_used_only_while_it_holds_its_pin(self):
        asset_debs.fetched(PINS, POOL, self.cache, Pool())
        again = Pool()
        asset_debs.fetched(PINS, POOL, self.cache, again)
        self.assertEqual(again.asked, [], "both came from the cache")
        (self.cache / f"{PINS[0][3]}.deb").write_bytes(b"spoiled")
        asset_debs.fetched(PINS, POOL, self.cache, again)
        self.assertEqual(len(again.asked), 1, "the spoiled one was fetched again")
        self.assertEqual((self.cache / f"{PINS[0][3]}.deb").read_bytes(), GMP)


class Checked(unittest.TestCase):
    def test_needs_are_debian_names(self):
        from .asset_needs import names
        self.assertEqual(names("libgmp10 zlib1g"), ["libgmp10", "zlib1g"])
        for bad in ("Libgmp10", "-gmp", "g", "libgmp10,zlib1g", " ".join(f"lib{i}" for i in range(257))):
            with self.assertRaises(ValueError, msg=bad):
                names(bad)

    def recipe(self, **kw):
        return dict({"needs": "libgmp10 zlib1g", "pool": POOL, "debs": lines(PINS)}, **kw)

    def test_a_recipe_holds_a_pool_and_debs_with_every_need(self):
        self.assertEqual(asset_debs.checked(self.recipe(), "x"), [tuple(p) for p in PINS])
        for bad in (self.recipe(pool="http://old.kali.org/kali"), self.recipe(pool="https://old.kali.org/../x"),
                    self.recipe(pool=""), self.recipe(debs=""), self.recipe(debs="libgmp10 1 x.deb ab\n"),
                    self.recipe(needs="libgmp10 zlib1g libc6")):
            with self.assertRaises(ValueError, msg=bad):
                asset_debs.checked(bad, "x")


if __name__ == "__main__":
    unittest.main()
