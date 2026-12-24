# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The first-minute judgement of the test image's store, from the sizes the
build machine measured: the image as pinned fits, with the room left said;
one byte over fails with the largest five named; the packs under
/toolchains/ never count against the loaded bound, and must be exactly what
the store groups send to NONOS-TOOLS; a broken sizes file is refused."""

import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))

from nonos_preflight import checks  # noqa: E402
from nonos_test_image import sizes  # noqa: E402

R_PACK, J_PACK = "/toolchains/r-test/r-test.pack", "/toolchains/java-test/java-test.pack"
REGION = sorted([R_PACK, J_PACK])


def pinned():
    return sizes.read((ROOT / sizes.SIZES).read_text())


class Sizes(unittest.TestCase):
    def test_the_measured_image_fits_and_says_the_room_left(self):
        said, failed = sizes.check(ROOT)
        self.assertFalse(failed, said)
        self.assertEqual(said, ["the store loads 98408298 of 100663296 bytes, 2254998 left "
                                f"(the sizes in {sizes.SIZES})"])

    def test_the_packs_are_pinned_at_their_measured_sizes(self):
        rows, rest = pinned()
        self.assertEqual(dict((p, s) for s, p in rows if checks.in_region(p)),
                         {R_PACK: 28315687, J_PACK: 18376218})
        self.assertEqual(sum(s for s, _ in rows) + rest, 145100203, "what the seal counted with the packs loaded")

    def test_the_store_groups_send_exactly_the_pinned_packs_to_the_region(self):
        store_json = json.loads((ROOT / sizes.STORE_JSON).read_text())
        self.assertEqual(sizes.region_paths(store_json), REGION)

    def test_one_byte_over_fails_naming_the_largest_five(self):
        rows, rest = pinned()
        said, failed = sizes.judge(rows, rest + 2254999, REGION)
        self.assertTrue(failed)
        self.assertEqual(said, ["the store loads 100663297 bytes, 1 over 100663296; the largest: "
                                "/linux/usr/bin/python3 (13794320), /usr/lib/python314.zip (7580177), "
                                "/linux/usr/lib/python312.zip (6921259), /linux/bin/qwenchat (6420080), "
                                "/linux/usr/bin/openssl (6137312)"])
        self.assertFalse(sizes.judge(rows, rest + 2254998, REGION)[1], "exactly the bound fits")

    def test_a_pack_back_in_the_store_is_counted_and_overflows(self):
        rows, rest = pinned()
        moved = [(s, "/usr/lib/r-test.pack" if p == R_PACK else p) for s, p in rows]
        said, failed = sizes.judge(moved, rest, [J_PACK])
        self.assertTrue(failed)
        self.assertIn("the largest: /usr/lib/r-test.pack (28315687)", said[0])

    def test_streamed_entries_are_not_loaded(self):
        said, failed = sizes.judge([(90 << 20, "/Wallpapers/collection"), (1, "/a")], 0, [])
        self.assertFalse(failed, said)
        self.assertIn("loads 1 of", said[0])

    def test_pinned_packs_that_differ_from_the_store_groups_stop_it(self):
        rows, rest = pinned()
        for region in ([R_PACK], REGION + ["/toolchains/x/x.pack"], []):
            with self.subTest(region=region):
                said, failed = sizes.judge(rows, rest, region)
                self.assertTrue(failed)
                self.assertIn("pins the region entries", said[0])

    def test_a_broken_sizes_file_is_refused(self):
        for text in ("12 /a\n", "x /a\n1 rest\n", "1 /a\n2 /a\n3 rest\n", "1 a\n2 rest\n", "1 rest\n2 rest\n",
                     "1\n2 rest\n"):
            with self.subTest(text=text), self.assertRaises(sizes.SizesError):
                sizes.read(text)
        self.assertEqual(sizes.read("# c\n\n5 /a\n7 rest\n"), ([(5, "/a")], 7))


if __name__ == "__main__":
    unittest.main()
