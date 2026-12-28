# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The install medium of a full image: the images of the toolchain listings
held to their pins before any long step, each lacking one named with the
command that makes it, the tree of the bundle made of links, and the
records of the copy written from the bundles the seal packs again."""

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import medium, toolchain_records  # noqa: E402
from nonos_linux_pack import image_format  # noqa: E402

CHUNK = 1 << 16


def tree_with(folder_files):
    """A root with no source pins and an entry for each listing, its image
    `size` bytes; the files of `folder_files` (listing -> bytes or None) laid
    in its target/mirror/linux. (root, {listing: (image name, list name)})."""
    root = Path(tempfile.mkdtemp())
    (root / "userland/capsule_market").mkdir(parents=True)
    (root / medium.FOLDER / "linux").mkdir(parents=True)
    (root / "userland/capsule_market/linux-catalogue.sources.lock.json").write_text('{"sources": {}}')
    images = root / "nonos-data/market/images"
    images.mkdir(parents=True)
    names = {}
    for n, name in enumerate(medium.LISTINGS + ("libreoffice",)):
        img = bytes((i * (n + 3)) % 251 for i in range(3 * CHUNK + n))
        lst = image_format.chunk_list(img, CHUNK)
        m = image_format.measurement(lst).hex()
        (images / f"linux.nonos-image-{name}.json").write_text(json.dumps(
            {"name": name, "measurement": m, "image_size": len(img), "list_size": len(lst), "chunk": CHUNK}))
        names[name] = (f"{m}.image", f"{m}.chunks")
        given = folder_files.get(name, (img, lst))
        if given is not None:
            (root / medium.FOLDER / "linux" / names[name][0]).write_bytes(given[0])
            (root / medium.FOLDER / "linux" / names[name][1]).write_bytes(given[1])
    return root, names


class Medium(unittest.TestCase):
    def test_the_listings_are_the_languages_and_each_has_an_image_and_a_list(self):
        files = medium.wanted(ROOT)
        self.assertEqual(sorted({f.package for f in files}), sorted(medium.LISTINGS))
        self.assertEqual(len(files), 2 * len(medium.LISTINGS))

    def test_a_folder_holding_every_pin_says_nothing_and_lays_links(self):
        root, names = tree_with({})
        self.assertEqual(medium.lines(root), [])
        at = medium.lay(root)
        self.assertEqual(sorted(p.name for p in at.iterdir()),
                         sorted(n for k, pair in names.items() if k in medium.LISTINGS for n in pair))
        img = names["go"][0]
        self.assertEqual(os.stat(at / img).st_ino, os.stat(root / medium.FOLDER / "linux" / img).st_ino)

    def test_a_missing_or_changed_image_is_named_with_the_command_that_makes_it(self):
        root, names = tree_with({"go": None})
        bad = medium.lines(root)
        self.assertTrue(any(names["go"][0] in line and "missing" in line for line in bad), bad)
        self.assertIn("tools/nonos-mirror-folder --out target/mirror --only go", bad[-2])
        self.assertNotIn("--only rust", bad[-2])
        self.assertIn("--without-languages", bad[-1])
        img = (root / medium.FOLDER / "linux" / names["rust"][0])
        spoiled = bytearray(img.read_bytes())
        spoiled[5] ^= 1
        img.write_bytes(bytes(spoiled))
        bad = medium.lines(root)
        self.assertTrue(any("rust" in line and "not the pinned image" in line for line in bad), bad)
        self.assertIn("--only go --only rust", bad[-2])

    def test_an_image_no_language_lists_is_not_asked_for(self):
        root, _ = tree_with({"libreoffice": None})
        self.assertEqual(medium.lines(root), [])

    def test_a_replaced_image_the_signed_index_still_names_is_not_asked_for(self):
        root, _ = tree_with({})
        (root / "nonos-data/market/index.json").write_text(json.dumps({"entries": [{"releases": [{
            "release_id": "nonos-image-go@1-r0", "package_url": "http://m:80/linux/" + "ab" * 32 + ".chunks",
            "validation": {"note": "an app image, 8388609 bytes"}}]}]}))
        self.assertEqual(medium.lines(root), [])
        self.assertEqual(len(medium.wanted(root)), 2 * len(medium.LISTINGS))

    def test_the_bundle_is_the_linux_tree_the_personality_reads(self):
        self.assertEqual(medium.spec(), "linux=target/dev/medium-linux")
        self.assertEqual(medium.BUNDLE, "linux")


class Records(unittest.TestCase):
    def test_each_toolchain_is_packed_then_the_records_of_all_are_written(self):
        steps = toolchain_records.commands([("go", "/t/go", []), ("linux", "/t/l", []), ("std", "/t/s", ["go"])],
                                           "/w")
        self.assertEqual(steps, [
            ("pack", "go", "/t/go", "/w/go.tc", []),
            ("pack", "linux", "/t/l", "/w/linux.tc", []),
            ("pack", "std", "/t/s", "/w/std.tc", ["/w/go.tc"]),
            ("records", "nonos-data/toolchains/records.bin", ["/w/go.tc", "/w/linux.tc", "/w/std.tc"]),
        ])


if __name__ == "__main__":
    unittest.main()
