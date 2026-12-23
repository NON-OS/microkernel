# NONOS Operating System (AGPL-3.0-or-later)
"""Check that the boot partition fits the selected kernel before live imports."""

from hashlib import file_digest
from pathlib import Path
from shutil import which
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch

from nonos_seal import media
from nonos_release_tests.test_media_fat import LocalStep, esp_tree


class MediaCapacity(unittest.TestCase):
    @unittest.skipUnless(all(which(name) for name in ("sgdisk", "mformat", "mcopy", "mmd")),
                         "requires gptfdisk and mtools")
    def test_large_kernel_is_readable_from_the_finished_partition(self):
        with TemporaryDirectory() as work, patch.object(media, "stick_tier") as append_tier:
            out = Path(work)
            esp = esp_tree(out)
            kernel = esp / "EFI/BOOT/kernel.bin"
            with kernel.open("wb") as stream:
                stream.seek(257 << 20)
                stream.write(b"kernel end")
            image = media.usb(LocalStep("2"), out, esp, [])
            with subprocess.Popen(["mcopy", "-i", f"{image}@@{media.ESP_MB}M",
                                   "::/EFI/BOOT/kernel.bin", "-"], stdout=subprocess.PIPE) as reader:
                with kernel.open("rb") as source:
                    self.assertEqual(file_digest(reader.stdout, "sha256").digest(),
                                     file_digest(source, "sha256").digest())
                self.assertEqual(reader.wait(), 0)
            append_tier.assert_called_once()
            self.assertGreater(Path(image).stat().st_size, (media.ESP_MB << 20) + kernel.stat().st_size)

    def test_import_starts_at_the_end_of_the_sized_disk(self):
        with TemporaryDirectory() as work:
            disk = Path(work) / "stick"
            with disk.open("wb") as stream:
                stream.truncate(400 << 20)
            step = Mock()
            media.stick_tier(step, str(disk))
            plan, = [call.args for call in step.run.call_args_list if "--live-at" in call.args]
            self.assertEqual(plan[plan.index("--live-at") + 1], str(400 * 2048))

    def test_small_input_keeps_the_existing_disk_size(self):
        with TemporaryDirectory() as work:
            self.assertEqual(media.usb_size_mb(esp_tree(Path(work))), media.USB_MB)

    def test_the_make_lane_sizes_its_stick_the_same_way(self):
        """mk/21-usb-image.mk with a dd that says what it was asked for."""
        root = Path(__file__).resolve().parents[2]
        for kernel_mb, least in ((70, 384), (300, 384), (70, 512)):
            with TemporaryDirectory() as work:
                esp = esp_tree(Path(work))
                with (esp / "EFI/BOOT/kernel.bin").open("wb") as stream:
                    stream.truncate(kernel_mb << 20)
                bare = Path(work) / "bin"
                bare.mkdir()
                for name, does in (("dd", 'echo "$@"'), ("sgdisk", "exit 1")):
                    (bare / name).write_text(f"#!/bin/sh\n{does}\n")
                    (bare / name).chmod(0o755)
                lane = Path(work) / "Makefile"
                lane.write_text(f"PATH := {bare}:$(PATH)\nexport PATH\nnonos-mk-usb-img:\nnonos-mk-esp:\ninclude mk/21-usb-image.mk\n")
                said = subprocess.run(["make", "-f", lane, "nonos-mk-usb-img", f"ESP_DIR={esp}", f"USB_IMG={work}/img", f"USB_IMG_MB={least}",
                                       f"NONOS_PYTHON={sys.executable}"], cwd=root, capture_output=True, text=True).stdout
                self.assertIn(f"count={max(least, media.usb_size_mb(esp))}\n", said)
                self.assertEqual(media.usb_size_mb(esp) > 384, kernel_mb == 300)
