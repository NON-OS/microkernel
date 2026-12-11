# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Check the import writer on hosts with and without copy_file_range."""

import errno
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from . import lay as laying

LBA = 8
START = LBA * laying.SECTOR
DATA = bytes(range(251)) * 9000
NEIGHBOR = b"following import"


class CopyTests(unittest.TestCase):
    def setUp(self):
        work = TemporaryDirectory()
        self.addCleanup(work.cleanup)
        root = Path(work.name)
        self.source = root / "model.gguf"
        self.image = root / "disk.img"
        self.expected = b"\xd1" * START + DATA + NEIGHBOR
        self.source.write_bytes(DATA)
        self.image.write_bytes(b"\xd1" * START + bytes(len(DATA)) + NEIGHBOR)

    def copy(self, size=len(DATA)):
        with self.image.open("r+b") as image:
            laying.lay(image, self.source, LBA, size)

    def test_import_on_a_platform_without_copy_file_range(self):
        with patch.object(laying, "os", SimpleNamespace()):
            self.copy()
        self.assertEqual(self.image.read_bytes(), self.expected)

    def test_the_fallback_copies_only_the_extent_in_the_plan(self):
        self.source.write_bytes(DATA + b"grew after planning")
        with patch.object(laying, "os", SimpleNamespace()):
            self.copy()
        self.assertEqual(self.image.read_bytes(), self.expected)

    def test_an_import_that_ends_before_its_extent_refuses(self):
        self.source.write_bytes(DATA[:-1])
        with patch.object(laying, "os", SimpleNamespace()):
            with self.assertRaisesRegex(OSError, "import ended before its planned size"):
                self.copy()
        self.assertEqual(self.image.read_bytes()[-len(NEIGHBOR):], NEIGHBOR)

    def test_an_incomplete_image_write_refuses(self):
        with self.image.open("r+b") as image, patch.object(laying, "os", SimpleNamespace()):
            writer = SimpleNamespace(flush=image.flush, seek=image.seek, name=image.name,
                                     write=lambda data: len(data) - 1)
            with self.assertRaisesRegex(OSError, "short write to the image"):
                laying.lay(writer, self.source, LBA, len(DATA))

    def test_the_fallback_resumes_after_partial_kernel_copy(self):
        first = 777
        for interrupted in (False, True):
            calls = []

            def copy_part(src, dst, size, source_offset, image_offset):
                calls.append((size, source_offset, image_offset))
                if source_offset == 0:
                    return os.pwrite(dst, os.pread(src, first, source_offset), image_offset)
                if interrupted:
                    raise OSError(errno.EXDEV, "cross-device copy")
                return 0

            with self.subTest(interrupted=interrupted):
                self.image.write_bytes(b"\xd1" * START + bytes(len(DATA)) + NEIGHBOR)
                with patch.object(laying, "os", SimpleNamespace(copy_file_range=copy_part)):
                    self.copy()
                self.assertEqual(calls, [(len(DATA), 0, START),
                                         (len(DATA) - first, first, START + first)])
                self.assertEqual(self.image.read_bytes(), self.expected)
