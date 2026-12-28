# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The route capture walk and its row: Tor asks its directory only once the
chosen route carries it (capsule_net_anon/src/manager/route_wait.rs), so on
Nym, the default the walk starts on, it says it waits, and it comes up only
after the walk makes Tor the default in Settings."""

import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STEPS = ROOT / "userland/capsule_net_core/test/route-capture.steps"
WAIT = ROOT / "userland/capsule_net_anon/src/manager/route_wait.rs"
WAITS = "[ANON] the chosen route is not Tor: the directory waits until it is"
WAKES = "[ANON] the chosen route carries net.anon again: asking the directory"


def steps():
    return [line for line in STEPS.read_text().splitlines() if line and not line.startswith("#")]


class RouteCapture(unittest.TestCase):
    def test_the_lines_waited_for_are_the_ones_tor_says(self):
        said = WAIT.read_text()
        for line in (WAITS, WAKES):
            self.assertIn(line.removeprefix("[ANON] "), said)

    # The row ran 15 minutes for [ANON] state Up while Nym was the route,
    # a line Tor no longer says before the route carries it.
    def test_tor_is_waited_for_only_after_the_walk_makes_it_the_default(self):
        s = steps()
        up = s.index("logged:[ANON] state Up:900")
        made = s.index("shot:route-tor")
        self.assertLess(made, s.index(f"logged:{WAKES}:60"))
        self.assertLess(s.index(f"logged:{WAKES}:60"), up)
        self.assertLess(s.index(f"logged:{WAITS}:900"), s.index("shot:route-nym"))
        self.assertEqual(sum("[ANON] state Up" in line for line in s), 1)

    def test_the_row_passes_on_the_wait_and_on_tor_up(self):
        rows = tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]
        row = next(r for r in rows if r["id"] == "route-capture")
        self.assertIn(f"line:{WAITS}", row["pass"])
        self.assertIn("line:[ANON] state Up", row["pass"])


if __name__ == "__main__":
    unittest.main()
