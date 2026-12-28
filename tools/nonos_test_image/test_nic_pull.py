# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The card pull row and the hot plug that serves it: with native hot plug
off (capsule_acpi boot/osc_host.rs), q35 asks for the card through ACPI, and
the ACPI eject says ": ejected" alone, not the native path's count of
functions. The eject waits for the card's holder, so the row also waits for
e1000e's line that it gives the card back."""

import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STEPS = ROOT / "userland/e1000e_proofs/boot/nic-pull.steps"
OSC = ROOT / "userland/capsule_acpi/src/boot/osc_host.rs"
VERIFY = ROOT / "userland/capsule_acpi/src/hotplug/verify.rs"
NATIVE = ROOT / "userland/capsule_acpi/src/hotplug/native/act.rs"
EJECT = ROOT / "userland/capsule_driver_e1000e/src/server/eject.rs"
ASKED = "e1000e: firmware asks for the card back"


def steps():
    return [line for line in STEPS.read_text().splitlines() if line and not line.startswith("#")]


def native_on():
    return re.search(r"pub const NATIVE_HOT_PLUG_ON: bool = (true|false);", OSC.read_text()).group(1) == "true"


class NicPull(unittest.TestCase):
    def row(self):
        rows = tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]
        return next(r for r in rows if r["id"] == "e1000e-nic-pull")

    # The row waited for ": ejected, 1 functions", which only native hot plug
    # says, while native hot plug was off.
    def test_the_eject_waited_for_is_said_by_the_hot_plug_in_force(self):
        said = VERIFY.read_text() if not native_on() else NATIVE.read_text()
        self.assertIn('str(b": ejected")' if not native_on() else 'b": ejected, "', said)
        self.assertIn("then:: ejected:30", steps())
        self.assertIn("line:: ejected", self.row()["pass"])
        self.assertNotIn("1 functions", STEPS.read_text() + str(self.row()["pass"]))

    def test_the_row_waits_for_the_driver_to_give_the_card_back_first(self):
        self.assertIn(ASKED.removeprefix("e1000e: "), EJECT.read_text())
        s = steps()
        self.assertLess(s.index("unplug:lane-nic"), s.index(f"then:{ASKED}:60"))
        self.assertLess(s.index(f"then:{ASKED}:60"), s.index("then:: ejected:30"))
        self.assertIn(f"line:{ASKED}", self.row()["pass"])


if __name__ == "__main__":
    unittest.main()
