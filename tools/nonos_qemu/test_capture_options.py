# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A delayed capture must be bound to a timed serial boot gate."""

from contextlib import redirect_stderr
from io import StringIO
import sys
import unittest
from unittest.mock import patch

from nonos_qemu.options import parse


class CaptureOptions(unittest.TestCase):
    def test_delayed_capture_requires_boot_monitoring(self):
        base = ["qemu", "--capture", "egress.pcap", "--capture-seconds", "20"]
        for options in (["--headless", "--timeout", "-1", "--expect", "ready"],
                        ["--headless", "--timeout", "5"],
                        ["--timeout", "5", "--expect", "ready"]):
            with self.subTest(options=options), patch.object(sys, "argv", base + options), \
                    redirect_stderr(StringIO()), self.assertRaises(SystemExit) as refused:
                parse("boot", "target")
            self.assertEqual(refused.exception.code, 2)
