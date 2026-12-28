# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The row below the memory the system needs: the loader's refusal screen is
held while it counts down, before the [FATAL] line that ends it, so the walk
shoots the screen between its reason and that line. The row at the need is
the one-core desktop rows, on the least memory the loader asks for."""

import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STEPS = ROOT / "userland/capsule_acpi/test/memory-short-refused.steps"
ROOM = ROOT / "nonos-bootloader/src/entry/room.rs"
ERROR = ROOT / "nonos-bootloader/src/display/boot/error.rs"


def steps():
    return [line for line in STEPS.read_text().splitlines() if line and not line.startswith("#")]


def rows():
    return {r["id"]: r for r in tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]}


class MemoryShort(unittest.TestCase):
    # The row waited for the [FATAL] line alone, which comes after the screen
    # is gone, so no picture of the refusal was ever taken.
    def test_the_refusal_screen_is_shot_while_it_is_held(self):
        s = steps()
        reason, shot, fatal = (s.index("logged:Too little memory: :300"), s.index("shot:memory-short"),
                               s.index("logged:[FATAL] too little memory:60"))
        self.assertLess(reason, shot)
        self.assertLess(shot, fatal)
        room = ROOM.read_text()
        said = room.index('log_error("memory", &reason);')
        self.assertLess(said, room.index("show_error_screen(reason.as_bytes());"))
        self.assertLess(room.index("show_error_screen(reason.as_bytes());"), room.index("fatal_reset(st"))
        self.assertIn("hold(|left| {", ERROR.read_text())
        self.assertTrue(re.search(r'format!\("Too little memory: \{ram\} MiB here', room))

    def test_the_row_at_the_need_reaches_the_desktop(self):
        r = rows()["desktop-open-close-one-core-no-gpu"]
        self.assertEqual(r["machine"][:4], ["--smp", "1", "--mem", "least"])
        self.assertIn("line:[TERM-OPEN] Calculator opened", r["pass"])
        self.assertEqual(rows()["memory-short-refused"]["machine"][-2:], ["--mem", "short"])


if __name__ == "__main__":
    unittest.main()
