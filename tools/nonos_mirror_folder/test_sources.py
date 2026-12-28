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

"""OUT/sources holds each file of a source cache by its sha256, a file
whose bytes are not its name is named and left out, and the pages laid
from it are what tools/nonos_source_fetch asks: a build gets its source
from them when every upstream host is down."""

import hashlib
import tempfile
import unittest
from pathlib import Path

import nonos_source_fetch as sf
from nonos_mirror_folder import pages, sources

GOOD = b"a pinned source"
WANT = hashlib.sha256(GOOD).hexdigest()


class Sources(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.cache = self.dir / "cache"
        (self.cache / "by-sha256").mkdir(parents=True)

    def test_each_cached_file_is_copied_by_its_sha256(self):
        (self.cache / "by-sha256" / WANT).write_bytes(GOOD)
        (self.cache / "by-sha256" / "notes.txt").write_text("not a source")
        held, bad = sources.copied(self.cache, self.dir / "out")
        self.assertEqual((held, bad), (1, []))
        self.assertEqual(sorted(p.name for p in (self.dir / "out/sources").iterdir()), [WANT])

    def test_a_file_that_is_not_its_name_is_left_out_and_named(self):
        wrong = "0" * 64
        (self.cache / "by-sha256" / wrong).write_bytes(GOOD)
        held, bad = sources.copied(self.cache, self.dir / "out")
        self.assertEqual(held, 0)
        self.assertEqual(len(bad), 1)
        self.assertIn(wrong, bad[0])
        self.assertFalse((self.dir / "out/sources" / wrong).exists())

    def test_the_folder_serves_a_build_whose_hosts_are_down(self):
        (self.dir / "up").mkdir()
        (self.dir / "up/f.tar").write_bytes(GOOD)
        sf.fetch(self.dir / "first/f.tar", WANT, [f"file://{self.dir}/up/f.tar"], mirror="",
                 cache=self.cache, tries=1, delay=0, tell=lambda _: None)
        sources.copied(self.cache, self.dir / "out")
        items, _ = pages.plan(self.dir / "out/linux", [], self.dir / "out/sources")
        pages.lay(self.dir / "out/pages", items)
        later = self.dir / "later"
        sf.fetch(later / "f.tar", WANT, [f"file://{self.dir}/gone/f.tar"], mirror=f"file://{self.dir}/out/pages",
                 cache=self.dir / "empty", tries=1, delay=0, tell=lambda _: None)
        self.assertEqual((later / "f.tar").read_bytes(), GOOD)


if __name__ == "__main__":
    unittest.main()
