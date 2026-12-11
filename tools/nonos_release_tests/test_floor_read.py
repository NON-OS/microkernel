# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The host seal reads at most the loader limit plus one byte."""

import os
import unittest
from unittest.mock import mock_open, patch

from nonos_policy import floor, floor_check
from nonos_seal import floor_gate

LIMIT = len(floor.MAGIC) + floor_check.ENTRY_LEN * floor_check.ENTRIES_MAX


class FloorReadTests(unittest.TestCase):
    def test_reads_only_the_format_limit_and_overflow_byte(self):
        esp = "/esp"
        paths = "/floor_paths.toml"
        key = "/device_policy.pub"
        approval = os.path.join(esp, floor_gate.ESP_APPROVAL)
        for excess in (0, 1):
            with self.subTest(excess=excess):
                data = floor.MAGIC + bytes(LIMIT - len(floor.MAGIC) + excess)
                readers = {
                    paths: mock_open(read_data=""),
                    key: mock_open(read_data=b""),
                    approval: mock_open(read_data=data),
                }
                with patch.object(floor_gate.os.path, "isfile", return_value=True), \
                     patch.object(floor_gate, "open", side_effect=lambda name, *args: readers[name](), create=True), \
                     patch.object(floor_check, "release_key") as release_key, \
                     patch.object(floor_check, "problems", return_value=[]) as verify:
                    self.assertEqual(floor_gate.problems(esp, paths, key), [])
                handle = readers[approval].return_value
                handle.read.assert_called_once_with(LIMIT + 1)
                handle.__exit__.assert_called_once()
                verify.assert_called_once_with(data, release_key.return_value, [])

    def test_overflow_is_refused_before_signature_verification(self):
        data = floor.MAGIC + bytes(LIMIT - len(floor.MAGIC) + 1)
        with patch.object(floor_check, "_verified") as verify:
            [reason] = floor_check.problems(data, None, [("pc", "stick", bytes(32))])
        self.assertIn("floor.approval holds", reason)
        verify.assert_not_called()
