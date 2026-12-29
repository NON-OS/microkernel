# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The card pull row and the hot plug of the build that ships: with native
hot plug off (capsule_acpi boot/osc_host.rs), q35 asks for the card through
ACPI. Every image builds the ACPI service power-only (its Capsule.mk), which
leaves hot plug off and says so in plain words, so the row waits for those
words and for the card to stay, and never for an eject."""

import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STEPS = ROOT / "userland/e1000e_proofs/boot/nic-pull.steps"
MK = ROOT / "userland/capsule_acpi/Capsule.mk"
RULE = ROOT / "userland/capsule_acpi/src/release/rule.rs"
WORDS = ROOT / "userland/capsule_acpi/src/release/off_words.rs"
ASKED = "e1000e: firmware asks for the card back"
OFF = "Hot plug is off in this release: the firmware said a device under "
SILENT = "[NET-CORE] link down, or its driver silent"


def steps():
    return [line for line in STEPS.read_text().splitlines() if line and not line.startswith("#")]


def shipped_hotplug():
    """Whether the ACPI service of an image runs hot plug: its build is
    power-only, and hot plug is not among the parts that build keeps."""
    power_only = re.search(r"^CAPSULE_CARGO_FEATURES\s*:=.*\brelease-power-only\b", MK.read_text(), re.M)
    kept = re.search(r"pub const SHIPPED: \[Part; \d+\] = \[([^\]]*)\];", RULE.read_text()).group(1)
    return not power_only or "Part::Hotplug" in kept


class NicPull(unittest.TestCase):
    def row(self):
        rows = tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]
        return next(r for r in rows if r["id"] == "e1000e-nic-pull")

    # The row waited for an eject that the shipped build, with hot plug off,
    # never makes.
    def test_the_row_waits_for_what_the_shipped_build_says(self):
        self.assertFalse(shipped_hotplug(), "the row expects hot plug off, as images build it")
        self.assertIn(f"b\"{OFF}\"", WORDS.read_text())
        s = steps()
        self.assertLess(s.index("unplug:lane-nic"), s.index(f"then:{OFF}:60"))
        self.assertIn(f"line:{OFF}", self.row()["pass"])

    def test_no_eject_is_awaited_and_the_card_stays(self):
        text = "\n".join(steps())
        self.assertNotIn(ASKED, text)
        self.assertNotIn("ejected", text)
        self.assertLess(steps().index(f"then:{OFF}:60"), steps().index(f"none:{SILENT}:20"))
        for gone in (ASKED, ": ejected", SILENT):
            self.assertIn(f"none:{gone}", self.row()["pass"])


if __name__ == "__main__":
    unittest.main()
