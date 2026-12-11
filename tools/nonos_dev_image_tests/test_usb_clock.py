# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Check the clock passed to each FAT command in the USB image recipe."""

from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[2]
CLOCK = ["TZ=UTC", "SOURCE_DATE_EPOCH=1767225600"]


class UsbClockTests(unittest.TestCase):
    def test_each_fat_command_uses_the_pinned_utc_clock(self):
        result = subprocess.run(
            ["make", "-n", "-f", "mk/21-usb-image.mk", "-f", "-", "nonos-mk-usb-img",
             "ESP_DIR=esp", "USB_IMG=usb.img", "USB_IMG_MB=192", "NONOS_PYTHON=python3"],
            input="nonos-mk-esp:\n\t@true\n", cwd=ROOT, text=True, capture_output=True, check=True,
        )
        commands = [line.split() for line in result.stdout.splitlines()]
        for program in ("mformat", "tools/nonos-fat-fill", "mcopy"):
            with self.subTest(program=program):
                matching = [command for command in commands if program in command]
                self.assertEqual(len(matching), 1)
                self.assertEqual(matching[0][:2], CLOCK)
