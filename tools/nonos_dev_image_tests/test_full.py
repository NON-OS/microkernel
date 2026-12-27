# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""make full was the standard profile's twin alone: no City, no Tide, no
image viewer, no clock, no drives, no Linux box, no WebAssembly. It now
builds the list the Everything goal chooses (tools/nonos_config/full.py),
judges the store's loaded bound before the build from the measured sizes,
and names each driver it leaves out, with why, at its end."""

import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import nonos_test_image as ti  # noqa: E402
from nonos_config import catalogue, full  # noqa: E402
from nonos_dev_image import full as build  # noqa: E402
from nonos_dev_image import medium  # noqa: E402
from nonos_preflight import checks  # noqa: E402
from nonos_test_image import sizes  # noqa: E402
from nonos_test_image.rows import load  # noqa: E402

CAT = catalogue.read(ROOT)
STORE = {"demo": [{"path": "/a", "file": "a"}], "linux": [{"path": "/b", "file": "b"}],
         "spawn_proof": [{"path": "/c", "file": "c"}], "r_test": [{"path": "/toolchains/r/r.pack", "file": "r"}]}


class Build(unittest.TestCase):
    def test_it_adds_every_app_of_the_list_to_the_standard_twin(self):
        args = build.build_args(CAT)
        self.assertEqual(args[:2], ["--profile", "standard"])
        added = {args[i + 1] for i in range(2, len(args), 2) if args[i] == "--with-feature"}
        self.assertEqual(added, {CAT.metas[s].feature for s in full.APPS} - {CAT.metas[s].feature for s in CAT.seed("standard")})
        for f in ("nonos-capsule-tide", "nonos-capsule-city", "nonos-capsule-clock", "nonos-capsule-drives",
                  "nonos-capsule-linux-box", "nonos-capsule-wasm", "nonos-capsule-image-viewer"):
            self.assertIn(f, added)

    def test_no_test_runner_and_no_held_back_driver_is_added(self):
        args = set(build.build_args(CAT))
        for slug in CAT.metas:
            if CAT.metas[slug].kind == "test" or slug in full.LEFT_OUT:
                self.assertNotIn(CAT.metas[slug].feature, args, slug)

    def test_the_command_prints_what_it_would_run(self):
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-full"), "--print"], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(r.stdout.split(),
                         ["tools/nonos-dev-image"] + build.build_args(CAT) + ["--toolchain", medium.spec()])
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-full"), "--print", "--without-languages"],
                           capture_output=True, text=True)
        self.assertEqual(r.stdout.split(), ["tools/nonos-dev-image"] + build.build_args(CAT))

    def test_it_writes_where_make_full_boots(self):
        make = (ROOT / "mk/top/dev.mk").read_text()
        self.assertIn(f"FULL_IMAGE = {build.IMAGE}", make)
        self.assertIn("python3 tools/nonos-full", make)


class Room(unittest.TestCase):
    def test_the_groups_of_the_test_image_bound_the_store_from_above(self):
        rows = [(40, "/a"), (30, "/b"), (20, "/c"), (10 ** 9, "/toolchains/r/r.pack")]
        said, failed = build.judge(["demo", "linux"], ["demo", "linux", "spawn_proof", "r_test"], rows, 5, STORE)
        self.assertFalse(failed)
        self.assertEqual(said, [f"the store loads at most 75 of {checks.MAX_PAYLOAD} bytes, at least "
                                f"{checks.MAX_PAYLOAD - 75} left (the sizes in {sizes.SIZES})"])

    def test_a_group_nothing_measured_is_refused(self):
        said, failed = build.judge(["demo", "spawn_proof"], ["demo"], [(1, "/a")], 0, STORE)
        self.assertTrue(failed)
        self.assertIn("spawn_proof", said[0])
        self.assertIn(sizes.SIZES, said[0])

    def test_a_store_over_the_bound_names_its_largest(self):
        said, failed = build.judge(["demo", "linux"], ["demo", "linux"], [(checks.MAX_PAYLOAD, "/a"), (7, "/b")], 1, STORE)
        self.assertTrue(failed)
        self.assertIn("8 over", said[0])
        self.assertIn(f"/a ({checks.MAX_PAYLOAD})", said[0])

    def test_this_tree_fits_and_says_no_more_than_the_test_image_does(self):
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        said, failed = build.room(ROOT, CAT, ti.features(rows))
        self.assertFalse(failed, said)
        test_said, _ = sizes.check(ROOT)
        used = lambda line: int(line.split(" of ")[0].split()[-1])
        self.assertLessEqual(used(said[0]), used(test_said[0]))


class Left(unittest.TestCase):
    def test_each_held_back_driver_has_a_line_with_why(self):
        lines = build.held_back_lines(CAT)
        self.assertEqual(len(lines), len(full.held_back(CAT)))
        for (driver, why), line in zip(full.held_back(CAT), lines):
            self.assertTrue(line.startswith(f"left out: {driver}: {why}"), line)
            self.assertIn(full.INVENTORY, line)
        self.assertIn("driver-spi", " ".join(lines))
        self.assertIn("driver-intel-display", " ".join(lines))


if __name__ == "__main__":
    unittest.main()
