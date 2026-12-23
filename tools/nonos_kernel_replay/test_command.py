# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""tools/nonos-kernel-replay on made-up sealed images: the plan, the folder
it refuses, a whole run on a stand-in machine, the QEMU command of a boot,
and kernel.bin read from an image and swapped on the kept system partition."""

import contextlib
import importlib.machinery
import importlib.util
import io
import json
import tempfile
import unittest
from pathlib import Path

from nonos_kernel_replay import cases, esp, fixture

ROOT = Path(__file__).resolve().parents[2]


def load():
    path = str(ROOT / "tools/nonos-kernel-replay")
    loader = importlib.machinery.SourceFileLoader("kernel_replay", path)
    mod = importlib.util.module_from_spec(importlib.util.spec_from_loader("kernel_replay", loader))
    loader.exec_module(mod)
    return mod


class Command(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = Path(d.name)
        self.keys = fixture.Keys()
        self.base = self.keys.sign(fixture.kernel())
        self.img = fixture.image(self.d / "base.img", self.base)
        self.older = fixture.image(self.d / "older.img", self.keys.sign(fixture.kernel(body=b"OLD" * 99, rollback=6)))
        self.epoch = fixture.image(self.d / "epoch.img",
                                   self.keys.sign(fixture.kernel(body=b"NEW" * 99, rollback=7), attested=False))
        self.tool = load()

    def main(self, *argv, machine=None):
        out, err = io.StringIO(), io.StringIO()
        m = machine or fixture.Machine(self.base, self.keys)
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                code = self.tool.main([str(a) for a in argv], boot=m.boot, place=m.place)
            except SystemExit as e:
                code = e.code
        return code, out.getvalue(), err.getvalue(), m

    def test_the_plan_makes_every_kernel_and_boots_nothing(self):
        code, out, _, m = self.main("--image", self.img, "--older", self.older, "--plan")
        self.assertEqual(code, 0)
        self.assertEqual(m.boots, [])
        lines = out.splitlines()
        self.assertEqual([line.split(":")[0] for line in lines], [c.name for c in cases.CASES])
        self.assertIn("kernel sha256", lines[0])
        self.assertIn("cannot run: no --epoch image given", lines[-1])

    def test_a_whole_run_passes_only_with_every_case_refused(self):
        out = self.d / "run"
        code, said, _, m = self.main("--image", self.img, "--older", self.older, "--epoch", self.epoch, "--out", out)
        self.assertEqual(code, 0, said)
        head = json.loads((out / "replay.json").read_text())
        self.assertEqual((head["ok"], head["counts"], head["rollback_index"]), (True, {"refused": 6}, 7))
        self.assertEqual(len((out / "results.jsonl").read_text().splitlines()), 6)
        self.assertEqual(len(m.boots), 12)

    def test_without_the_given_images_the_run_fails(self):
        code, said, _, _ = self.main("--image", self.img, "--out", self.d / "run")
        self.assertEqual(code, 1)
        self.assertIn("older-index: blocked", said)

    def test_one_case_alone(self):
        code, _, _, m = self.main("--image", self.img, "--only", "cut-image", "--out", self.d / "run")
        self.assertEqual(code, 0)
        self.assertEqual(m.boots, [("cut-image-control", True), ("cut-image", False)])

    def test_an_out_folder_holding_files_or_a_file_is_refused_before_any_boot(self):
        (self.d / "used").mkdir()
        (self.d / "used" / "results.jsonl").write_text("{}\n")
        (self.d / "afile").write_text("")
        for out in (self.d / "used", self.d / "afile"):
            code, _, err, m = self.main("--image", self.img, "--out", out)
            self.assertNotEqual(code, 0)
            self.assertIn("not an empty folder", err)
            self.assertEqual(m.boots, [])
        code, _, err, _ = self.main("--image", self.img)
        self.assertNotEqual(code, 0)
        self.assertIn("--out is needed", err)

    def test_an_image_with_no_kernel_is_refused(self):
        (self.d / "blank.img").write_bytes(bytes(4096))
        for img in (self.d / "blank.img", self.d / "gone.img"):
            code, _, err, _ = self.main("--image", img, "--plan")
            self.assertEqual(code, 1)
            self.assertIn("kernel-replay:", err)
        nofooter = fixture.image(self.d / "nofooter.img", b"just bytes")
        self.assertEqual(self.main("--image", nofooter, "--plan")[0], 1)

    def test_a_boot_is_one_bounded_headless_qemu_with_a_tpm(self):
        seen = []

        def run(cmd, **kw):
            seen.append(cmd)
            Path(cmd[cmd.index("--serial") + 1]).write_text("line\r\n")
        boot = self.tool.booter(self.img, self.d, 90, run=run)
        self.assertEqual(boot("a-control", True), "line\r\n")
        boot("a", False)
        self.assertEqual(seen[0][:4], ["nix", "run", ".#qemu", "--"])
        for flag in ("--tpm", "--headless"):
            self.assertIn(flag, seen[0])
        self.assertEqual(seen[0][seen[0].index("--timeout") + 1], "90")
        self.assertEqual((seen[0][-1], seen[1][-1]), ("--fresh", "--keep-machine"))
        self.assertEqual(seen[1][seen[1].index("--image") + 1], str(self.img))


class Esp(unittest.TestCase):
    def test_kernel_bin_reads_from_the_image_and_is_swapped_on_the_kept_partition(self):
        with tempfile.TemporaryDirectory() as d:
            k = fixture.kernel()
            self.assertEqual(esp.kernel_of(fixture.image(Path(d) / "i.img", k)), k)
            with self.assertRaisesRegex(esp.EspError, "control boot lays"):
                esp.place(d, b"x")
            at = Path(d) / esp.ESP_DIR / "EFI" / "nonos"
            at.mkdir(parents=True)
            (at / "KERNEL.BIN").write_bytes(k)
            self.assertEqual(esp.place(d, b"new").read_bytes(), b"new")
            (at / "KERNEL.BIN").unlink()
            (at / "KERNEL.BIN").symlink_to(Path(d) / "i.img")
            with self.assertRaisesRegex(esp.EspError, "not a file"):
                esp.place(d, b"x")

    def test_a_partition_without_the_kernel_says_what_is_missing(self):
        with self.assertRaisesRegex(esp.EspError, "no EFI/nonos/kernel.bin"):
            esp.read(fixture.fat16({("EFI", "NONOS", "OTHER.BIN"): b"x"}))
        with self.assertRaisesRegex(esp.EspError, "no EFI on"):
            esp.read(fixture.fat16({("BOOT", "X"): b"x"}))
        with self.assertRaisesRegex(esp.EspError, "not a folder"):
            esp.read(fixture.fat16({("EFI",): b"x"}))
        with self.assertRaisesRegex(esp.EspError, "does not read"):
            esp.read(bytes(1024))


if __name__ == "__main__":
    unittest.main()
