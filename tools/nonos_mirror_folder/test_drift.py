# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The daily comparison of every pinned Alpine package with today's
signed index (drift.py, tools/nonos-mirror-folder --drift): an image whose
pins all hold says so, one that drifted names each package with its pin
and what Alpine lists now, an index that can not be read is not taken as
holding, and the run is red unless every pin of every image holds."""

import contextlib
import io
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from . import drift, main, make, pins


class Listed:
    def __init__(self, versions):
        self.versions = versions

    def listed(self, name):
        v = self.versions.get(name)
        return SimpleNamespace(version=v) if v else None


def every_pin(but=()):
    """An index of each release that lists every pin of the entries built
    from it, but those of `but`."""
    out = {}
    for p in drift.images(pins.ROOT):
        for pinned in drift.entry(pins.ROOT, p)["packages"]:
            name, version = drift.split(pinned)
            if pinned not in but:
                out.setdefault(make.release_of(p), {})[name] = version
    return lambda mirror, cache, release: Listed(out.get(release, {}))


class Report(unittest.TestCase):
    def test_every_image_an_entry_pins_and_a_recipe_builds(self):
        self.assertIn("gcc", drift.images(pins.ROOT))
        self.assertTrue(set(drift.images(pins.ROOT)) <= set(make.IMAGES))

    def test_every_pin_listed_is_green(self):
        with tempfile.TemporaryDirectory() as d:
            lines, ok = drift.report(pins.ROOT, Path(d), index=every_pin())
        self.assertTrue(ok)
        n = len(drift.images(pins.ROOT))
        self.assertEqual(lines[-1], f"{n} of {n} images have every pin in Alpine today")

    def test_a_drifted_pin_is_named_and_red(self):
        musl = next(p for p in drift.entry(pins.ROOT, "gcc")["packages"] if p.startswith("musl-"))
        with tempfile.TemporaryDirectory() as d:
            lines, ok = drift.report(pins.ROOT, Path(d), index=every_pin([musl]))
        self.assertFalse(ok)
        gcc = next(line for line in lines if line.startswith("gcc "))
        self.assertIn(f"musl pinned {drift.split(musl)[1]}, Alpine has no such package now", gcc)
        self.assertIn("gcc", lines[-1].split("drifted: ")[1])

    def test_an_index_not_read_is_red(self):
        def gone(mirror, cache, release):
            raise ValueError("refused")
        with tempfile.TemporaryDirectory() as d:
            lines, ok = drift.report(pins.ROOT, Path(d), index=gone)
        self.assertFalse(ok)
        self.assertTrue(all("unknown" in line for line in lines[:-1]))

    def test_the_folder_says_it_and_ends_red_on_drift(self):
        from nonos_linux_pack import image_build
        for index, code in ((every_pin(), 0), (every_pin(drift.entry(pins.ROOT, "gcc")["packages"][:1]), 1)):
            out = io.StringIO()
            def made(*args, **kwargs):
                raise AssertionError("--drift made a file")
            with tempfile.TemporaryDirectory() as d, mock.patch.object(image_build, "index", index), \
                    mock.patch.object(main, "made", made), contextlib.redirect_stdout(out):
                self.assertEqual(main.main(["--out", d, "--drift"]), code)
                self.assertFalse((Path(d) / "linux").exists() and any((Path(d) / "linux").iterdir()))
            self.assertIn("images have every pin in Alpine today", out.getvalue())


if __name__ == "__main__":
    unittest.main()
