# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""What a row with two devices in one isolation group waits to hear,
against the features of the image it boots. The kernel shares such a group
only when built with the shared-group posture (broker/confine
group_share.rs) and refuses the second claim otherwise (join_group.rs). The
test image is its profile's development twin, so a row there expects what
that profile does: shared with the posture, refused without it."""

import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))

import nonos_test_image as ti  # noqa: E402
from nonos_test_image.rows import load  # noqa: E402

POSTURE = "nonos-shared-group-posture"
LANE = "hda-beside-nic"


def image_features(rows):
    dev = json.loads((ROOT / "tools/nix/profiles.json").read_text())[ti.PROFILE]["dev"]["enabled"]
    return set(dev) | set(ti.features(rows))


def wrong(row, features):
    """Why a row of the group lane expects what its image never says, or None."""
    if LANE not in row.machine:
        return None
    said, unsaid = ("shared", "refused") if POSTURE in features else ("refused", "shared")
    if f"line:[VT-D] {said}:" not in row.judge or f"none:[VT-D] {unsaid}:" not in row.judge:
        return f"{row.id}: the image says {said} and never {unsaid}, and the row does not ask for that"
    waits = [s.partition(":")[2] for s in row.prelude + row.body if s.split(":", 1)[0] in ("until", "then", "after")]
    if said == "refused" and ("line:[HDA] ready: " in row.judge or any(w.startswith("[HDA] ready") for w in waits)):
        return f"{row.id}: waits for both drivers of a group the image refuses"
    return None


class RowGroup(unittest.TestCase):
    def setUp(self):
        self.rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        self.features = image_features(self.rows)

    def test_some_row_boots_the_group_lane(self):
        self.assertTrue([r for r in self.rows if LANE in r.machine])

    def test_every_group_row_expects_what_its_image_says(self):
        self.assertEqual([w for w in (wrong(r, self.features) for r in self.rows) if w], [])

    def test_the_same_row_on_an_image_that_shares_is_named(self):
        row = next(r for r in self.rows if LANE in r.machine)
        self.assertIn(row.id, wrong(row, self.features | {POSTURE}) or "")

    def test_a_row_asking_for_both_drivers_beside_a_refusal_is_named(self):
        row = next(r for r in self.rows if LANE in r.machine)
        bad = type(row)(**{**row.__dict__, "judge": row.judge + ("line:[HDA] ready: ",)})
        self.assertIn("both drivers", wrong(bad, self.features - {POSTURE}) or "")
        steps = type(row)(**{**row.__dict__, "body": row.body + ("until:[HDA] ready: :600",)})
        self.assertIn("both drivers", wrong(steps, self.features - {POSTURE}) or "")


if __name__ == "__main__":
    unittest.main()
