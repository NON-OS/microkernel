# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The setup-screens row waits for the picture setup starts the desktop with,
the one WALLPAPER_DEFAULT names, and reads it and the installer offer from
the start of the boot: each comes on its own clock, often before the lock
screen is unlocked, so a wait that begins after the unlock never meets it."""

import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LABELS = ROOT / "userland/policy_proto/src/wallpaper_labels.rs"
ROWS = ROOT / "tools/nonos_test_image/rows.toml"
SHOWN = re.compile(r"\[WALLPAPER\] wallpaper (\d+) shown")
OFFER = "[SHELL] live session: offering the installer"


def default():
    return int(re.search(r"pub const WALLPAPER_DEFAULT: u8 = (\d+);", LABELS.read_text()).group(1))


def row():
    rows = tomllib.loads(ROWS.read_text())["row"]
    return next(r for r in rows if r["id"] == "setup-screens")


class SetupWallpaper(unittest.TestCase):
    def test_the_row_passes_on_the_default_picture(self):
        shown = [int(m.group(1)) for p in row()["pass"] for m in [SHOWN.search(p)] if m]
        self.assertEqual(shown, [default()])

    def test_the_steps_wait_for_the_default_picture_and_the_offer_from_the_boots_start(self):
        steps = (ROOT / row()["steps"]).read_text().splitlines()
        waits = [s for s in steps if SHOWN.search(s) or OFFER in s]
        self.assertEqual(waits, [f"logged:{OFFER}:60",
                                 f"logged:[WALLPAPER] wallpaper {default()} shown:120"])


if __name__ == "__main__":
    unittest.main()
