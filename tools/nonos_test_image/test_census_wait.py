# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A row judged on the census line waits for it in its steps, for longer
than the census can take: it is said at the latest WAIT_MS after init's
spawns (src/hardware/boot_census/when.rs), and a walk that ends sooner
judges a boot the line was still to come on."""

import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WHEN = ROOT / "src/hardware/boot_census/when.rs"
CENSUS = "[CENSUS] taken"


def wait_secs():
    ms = re.search(r"pub const WAIT_MS: u64 = ([0-9_]+);", WHEN.read_text()).group(1)
    return int(ms.replace("_", "")) / 1000


class CensusWait(unittest.TestCase):
    def test_a_row_judged_on_the_census_waits_past_its_bound(self):
        rows = tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]
        judged = [r for r in rows if f"line:{CENSUS}" in r.get("pass", [])]
        self.assertTrue(judged)
        for r in judged:
            with self.subTest(row=r["id"]):
                steps = (ROOT / r["steps"]).read_text().splitlines()
                waits = [s for s in steps if s.split(":", 1)[0] in ("until", "then", "logged") and CENSUS in s]
                self.assertTrue(waits, "the steps never wait for the census")
                self.assertGreater(int(waits[-1].rsplit(":", 1)[1]), wait_secs())


if __name__ == "__main__":
    unittest.main()
