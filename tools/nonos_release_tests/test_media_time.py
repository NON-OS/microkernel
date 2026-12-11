# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Check the release ISO packing clock and host metadata."""

from hashlib import file_digest
import os
from pathlib import Path
from shutil import which
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock

from nonos_seal import media


class LocalStep:
    def run(self, *args, env=None):
        subprocess.run(args, env=dict(os.environ, **(env or {})), check=True, capture_output=True)


def iso_digest(out, esp, mask):
    out.mkdir()
    previous = os.umask(mask)
    try:
        image = media.iso(LocalStep(), out, esp)
    finally:
        os.umask(previous)
    with open(image, "rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


class IsoTimeTests(unittest.TestCase):
    def test_all_iso_commands_receive_the_same_utc_epoch(self):
        with TemporaryDirectory() as work:
            esp = Path(work) / "esp"
            (esp / "EFI").mkdir(parents=True)
            step = Mock()
            media.iso(step, work, esp)

        calls = step.run.call_args_list
        self.assertEqual([call.args[0] for call in calls],
                         ["find", "mformat", "python3", "touch", "xorriso"])
        for call in calls:
            with self.subTest(command=call.args[0]):
                self.assertEqual(call.kwargs.get("env"),
                                 {"SOURCE_DATE_EPOCH": "1767225600", "TZ": "UTC"})

    def test_xorriso_normalizes_rock_ridge_metadata(self):
        with TemporaryDirectory() as work:
            esp = Path(work) / "esp"
            (esp / "EFI").mkdir(parents=True)
            step = Mock()
            media.iso(step, work, esp)

        args = step.run.call_args.args
        self.assertIn("-r", args)
        self.assertNotIn("-R", args)

    @unittest.skipUnless(all(which(tool) for tool in ("mformat", "mmd", "mcopy", "xorriso")),
                         "requires mtools and xorriso")
    def test_iso_bytes_are_independent_of_umask(self):
        with TemporaryDirectory() as work:
            root = Path(work)
            esp = root / "esp"
            boot = esp / "EFI" / "BOOT"
            boot.mkdir(parents=True)
            boot.joinpath("BOOTX64.EFI").write_bytes(b"EFI image fixture\n")
            self.assertEqual(iso_digest(root / "public", esp, 0o022),
                             iso_digest(root / "owner", esp, 0o077))
