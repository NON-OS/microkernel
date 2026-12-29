# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The owner's step that makes a release ship python3, cc, cargo and go on
the stick: the four listings the Terminal's words run, their images made and
held to their pins before a bundle is laid, packed and recorded, and the
seal told the tree that was packed. A wrong pin, a short file, a make that
failed (no mirror of Alpine to build from) and a disk too full for it each
stop it before anything is laid or recorded. With records.bin empty a
release ships none."""

import importlib.machinery
import importlib.util
import io
import json
import re
import subprocess
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import medium, release_languages as rl  # noqa: E402
sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_medium import tree_with  # noqa: E402

LANGUAGE_RS = ROOT / "userland/capsule_terminal/src/command/builtin/language.rs"


def cli():
    loader = importlib.machinery.SourceFileLoader("release_languages_cli", str(ROOT / "tools/nonos-release-languages"))
    spec = importlib.util.spec_from_loader(loader.name, loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


class ReleaseLanguages(unittest.TestCase):
    def test_the_listings_are_those_the_terminal_runs_python3_cc_cargo_and_go_from(self):
        words = dict(re.findall(r'\(b"([a-z0-9]+)", b"linux\.nonos-image-([a-z0-9]+)"', LANGUAGE_RS.read_text()))
        for word in ("python3", "cc", "cargo", "go"):
            self.assertIn(words[word], rl.LISTINGS, word)
        self.assertEqual(sorted({words[w] for w in ("python3", "cc", "cargo", "go")}), sorted(rl.LISTINGS))
        self.assertTrue(set(rl.LISTINGS) <= set(medium.LISTINGS))

    def test_the_images_are_held_before_the_bundle_is_laid_packed_and_recorded(self):
        steps = rl.plan()
        order = [what for what, _ in steps]
        self.assertEqual(order, ["make", "hold", "lay", "budget", "pack", "records", "seal"])
        make = dict(steps)["make"]
        self.assertNotIn("--check", make, "--check makes nothing: the images are made, then held")
        self.assertEqual(sorted(make[i + 1] for i, w in enumerate(make) if w == "--only"), sorted(rl.LISTINGS))
        self.assertEqual(dict(steps)["hold"][1], sorted(rl.LISTINGS))
        lay, pack, records, seal = (dict(steps)[k] for k in ("lay", "pack", "records", "seal"))
        self.assertEqual(lay[1], pack[3], "the tree laid is the one packed")
        self.assertEqual(pack[4], records[3], "the bundle packed is the one recorded")
        self.assertEqual(records[2], "nonos-data/toolchains/records.bin")
        self.assertIn(f"--toolchain linux={lay[1]}", seal[-1], "and the seal packs the same tree")

    def test_the_sizes_are_the_pins(self):
        rows, stick = rl.sizes(ROOT)
        self.assertEqual([r[0] for r in rows], sorted(rl.LISTINGS))
        self.assertEqual(stick, sum(r[1] + r[2] for r in rows))
        self.assertTrue(all(r[1] > 0 and r[3] > r[1] for r in rows))

    def run_on(self, root, fail=None, room=1 << 40, lay=None):
        """main on `root` with nonos_toolchain and the mirror folder faked:
        (status, argv run, stderr, whether the tree was laid)."""
        ran, err = [], io.StringIO()

        def run(argv, **_):
            ran.append(argv)
            code = 1 if fail and fail in argv else 0
            return subprocess.CompletedProcess(argv, code, "4096\n" if "budget" in argv else "", "")
        mod = cli()
        patches = [mock.patch.object(mod.subprocess, "run", side_effect=run),
                   mock.patch.object(mod, "free", return_value=room)]
        if lay is not None:
            patches.append(mock.patch.object(mod.medium, "lay", side_effect=lay))
        for p in patches:
            p.start()
        try:
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                code = mod.main(["--toolchain-bin", "tc"], root=root)
        finally:
            for p in patches:
                p.stop()
        return code, ran, err.getvalue(), (root / rl.TREE).exists()

    def with_members(self, root):
        for p in rl.LISTINGS:
            f = root / f"nonos-data/market/images/linux.nonos-image-{p}.json"
            e = json.loads(f.read_text())
            e["members"] = [{"raw": 4 * e["image_size"]}]
            f.write_text(json.dumps(e))
        return root

    def test_a_folder_holding_every_pin_is_laid_packed_with_its_budget_and_recorded(self):
        root, _ = tree_with({})
        code, ran, err, laid = self.run_on(self.with_members(root))
        self.assertEqual(code, 0, err)
        self.assertTrue(laid)
        self.assertEqual([a[:2] for a in ran[1:]], [["tc", "budget"], ["tc", "pack"], ["tc", "records"]])
        self.assertEqual(ran[2][-1], "4096", "packed to the budget it was told")

    def test_a_wrong_pin_stops_before_anything_is_laid_or_recorded(self):
        root, names = tree_with({"go": (b"not the image go was pinned to", b"nor its list")})
        code, ran, err, laid = self.run_on(self.with_members(root))
        self.assertEqual(code, 1)
        self.assertIn("go: " + names["go"][0], err)
        self.assertEqual([a[0] for a in ran], ["tools/nonos-mirror-folder"])
        self.assertFalse(laid)

    def test_a_short_file_stops_before_anything_is_laid_or_recorded(self):
        root, names = tree_with({})
        img = root / medium.FOLDER / "linux" / names["python3"][0]
        img.write_bytes(img.read_bytes()[:-100])
        code, ran, err, laid = self.run_on(self.with_members(root))
        self.assertEqual(code, 1)
        self.assertIn("python3: " + names["python3"][0], err)
        self.assertEqual(len(ran), 1)
        self.assertFalse(laid)

    def test_a_make_that_failed_with_no_mirror_to_build_from_stops_there(self):
        root, _ = tree_with({})
        code, ran, err, laid = self.run_on(self.with_members(root), fail="tools/nonos-mirror-folder")
        self.assertEqual(code, 1)
        self.assertIn("make failed", err)
        self.assertEqual(len(ran), 1)
        self.assertFalse(laid)

    def test_a_disk_too_full_is_refused_before_anything_is_made(self):
        root, _ = tree_with({})
        root = self.with_members(root)
        code, ran, err, laid = self.run_on(root, room=rl.need(root) - 1)
        self.assertEqual(code, 1)
        self.assertIn("too little room", err)
        self.assertEqual(ran, [])
        self.assertFalse(laid)

    def test_a_disk_that_fills_while_the_bundle_is_laid_stops_before_it_is_packed(self):
        root, _ = tree_with({})
        full = OSError(28, "No space left on device")
        code, ran, err, laid = self.run_on(self.with_members(root), lay=full)
        self.assertEqual(code, 1)
        self.assertIn("No space left on device", err)
        self.assertEqual(len(ran), 1, "nothing is packed or recorded")

    def test_the_room_asked_is_what_making_keeps_and_the_bundle(self):
        _, stick = rl.sizes(ROOT)
        self.assertEqual(rl.need(ROOT), sum(medium.MAKING[p][1] for p in rl.LISTINGS) * rl.MB + stick)

    def test_print_does_nothing(self):
        mod = cli()
        with mock.patch.object(mod.subprocess, "run") as run, mock.patch.object(mod.medium, "lay") as lay, \
                redirect_stdout(io.StringIO()):
            self.assertEqual(mod.main(["--print"]), 0)
        run.assert_not_called()
        lay.assert_not_called()


if __name__ == "__main__":
    unittest.main()
