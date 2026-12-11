# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Verify that release media always use two FAT copies."""

from hashlib import file_digest
import os
from pathlib import Path
from shutil import which
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch

from nonos_seal import media


class LocalStep:
    def __init__(self, copies):
        self.copies = copies

    def run(self, *args, env=None):
        host = dict(os.environ, MTOOLS_NFATS=self.copies)
        subprocess.run(args, env=dict(host, **(env or {})), check=True, capture_output=True)


def esp_tree(root):
    esp = root / "esp"
    boot = esp / "EFI" / "BOOT"
    boot.mkdir(parents=True)
    (boot / "BOOTX64.EFI").write_bytes(b"EFI boot input\n")
    (esp / "startup.nsh").write_bytes(b"fs0:\\efi\\boot\\bootx64.efi\n")
    return esp


class MediaFatTests(unittest.TestCase):
    def test_both_release_formats_pin_two_fat_copies(self):
        with TemporaryDirectory() as work, patch.object(media, "stick_tier"):
            out = Path(work)
            esp = esp_tree(out)
            step = Mock()
            media.usb(step, out, esp, [])
            media.iso(step, out, esp)

        formats = [call.args for call in step.run.call_args_list if call.args[0] == "mformat"]
        self.assertEqual(len(formats), 2)
        for args in formats:
            self.assertIn("-d", args)
            self.assertEqual(args[args.index("-d") + 1], "2")

    @unittest.skipUnless(all(which(tool) for tool in ("sgdisk", "mformat", "mmd", "mcopy")),
                         "requires gptfdisk and mtools")
    def test_usb_bytes_ignore_host_fat_copy_count(self):
        with TemporaryDirectory() as work, patch.object(media, "stick_tier"):
            out = Path(work)
            esp = esp_tree(out)
            digests = []
            for copies in ("1", "2"):
                pack = out / copies
                pack.mkdir()
                image = media.usb(LocalStep(copies), pack, esp, [])
                with open(image, "rb") as stream:
                    digests.append(file_digest(stream, "sha256").hexdigest())
                    stream.seek((media.ESP_MB << 20) + 16)
                    self.assertEqual(stream.read(1), b"\x02")
            self.assertEqual(digests[0], digests[1])
