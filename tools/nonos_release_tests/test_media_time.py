# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Check the clock inputs passed to each release ISO packing command."""

from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock

from nonos_seal import media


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
