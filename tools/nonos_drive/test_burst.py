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

"""burst: the schedule is the same from the same seed, keeps the rates it is
asked for and ends in a settle; each event goes to QMP as one input event
(two for a move); the drop count reads every input driver's own lines, adds
the runs that ended and counts apart the runs that never did."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_drive import burst  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DRIVERS = [
    "userland/capsule_driver_i2c_hid/src/input/dropped.rs",
    "userland/capsule_driver_ps2_input/src/mouse/dropped.rs",
    "userland/capsule_driver_ps2_input/src/poll/key_dropped.rs",
    "userland/capsule_driver_usb_hid/src/hid/pointer_drops.rs",
    "userland/capsule_driver_virtio_input/src/dropped.rs",
    "userland/capsule_driver_vmmouse/src/say.rs",
]


def kinds(plan, kind, until=None):
    return [e for t, e in plan if e[0] == kind and (until is None or t < until)]


class Schedule(unittest.TestCase):
    def test_the_same_seed_makes_the_same_burst(self):
        self.assertEqual(burst.schedule(5, seed=3), burst.schedule(5, seed=3))
        self.assertNotEqual(burst.schedule(5, seed=3), burst.schedule(5, seed=4))

    def test_the_rates_are_the_ones_asked_for(self):
        plan = burst.schedule(20, keys_per_s=12, pointer_hz=125)
        presses = [e for e in kinds(plan, "key", 20) if e[2] and e[1] != "shift"]
        self.assertTrue(200 <= len(presses) <= 280, len(presses))
        self.assertEqual(len(kinds(plan, "rel", 20)), 20 * 125)
        self.assertEqual(len([e for e in kinds(plan, "btn") if e[1]]), 9)

    def test_it_is_in_time_order_and_every_key_and_click_comes_up(self):
        plan = burst.schedule(10)
        times = [t for t, _ in plan]
        self.assertEqual(times, sorted(times))
        for kind, key in (("key", lambda e: e[1]), ("btn", lambda e: "left")):
            held = {}
            for _, e in plan:
                if e[0] == kind:
                    down = e[2] if kind == "key" else e[1]
                    held[key(e)] = held.get(key(e), 0) + (1 if down else -1)
            self.assertTrue(all(v == 0 for v in held.values()), held)

    def test_it_ends_in_a_settle_long_enough_to_end_every_run(self):
        plan = burst.schedule(10)
        after = [e for t, e in plan if t > 10.4]
        self.assertGreaterEqual(len(kinds([(0, e) for e in after], "rel")), 32)
        self.assertGreaterEqual(len([e for e in after if e[0] == "key"]), 32)


class Prelude(unittest.TestCase):
    def test_the_walk_to_the_console_is_the_shared_prelude(self):
        text = (ROOT / burst.PRELUDE).read_text()
        steps = burst.prelude_steps(text)
        self.assertTrue(steps[0].startswith("until:[SETUP-WIZARD]"), steps[0])
        self.assertIn("until:name=desktop_shell:1800", steps, "setup is answered on the way")
        self.assertEqual(steps[-2], "key:ctrl+grave_accent", "it ends at the console")
        self.assertTrue(steps[-1].startswith("then:[WORLD] stepped: the shell in front:"), steps[-1])
        self.assertFalse([s for s in steps if "libc-test" in s], "no step of the row's own body")

    def test_it_is_the_prelude_the_walk_cuts(self):
        from nonos_test_image import rows
        text = (ROOT / burst.PRELUDE).read_text()
        self.assertEqual(tuple(burst.prelude_steps(text)), rows.split(rows.lines(text))[0])

    def test_the_runner_walks_it_on_a_fresh_disk_before_the_burst(self):
        src = (ROOT / "tools/nonos-input-burst").read_text()
        self.assertIn("from nonos_test_image.walk import prelude", src)
        self.assertIn("from nonos_drive.step import run", src)
        self.assertIn('["--fresh"]', src)
        walk_at = src.index("prelude(q, steps")
        self.assertLess(walk_at, src.index("burst.schedule("), "the walk comes first")
        self.assertIn('ap.add_argument("--until", default=None', src, "no wait on a line by default")


class Qmp(unittest.TestCase):
    def test_each_event_as_qemu_takes_it(self):
        self.assertEqual(burst.qmp_events(("key", "a", True)), [
            {"type": "key", "data": {"down": True, "key": {"type": "qcode", "data": "a"}}}])
        moved = burst.qmp_events(("rel", 3, -1))
        self.assertEqual([m["data"]["axis"] for m in moved], ["x", "y"])
        self.assertEqual(burst.qmp_events(("btn", False))[0]["data"],
                         {"down": False, "button": "left"})


LOG = """\
[i2chid] the system's input queue is full; touchpad input is being dropped
[i2chid] touchpad input gets through again; 7 reports were dropped (7 since start): the pointer may have jumped or a click gone missing
[driver_ps2] a queue on the way to the system is full; mouse input is being dropped
[driver_ps2] 1024 mouse events dropped so far; a queue is full
[driver_ps2] mouse input gets through again; 1100 events were dropped (1100 since start): the pointer may have jumped or a click gone missing
[driver_ps2] the system's input queue is full; key presses are being dropped
[usb-hid] the system's input queue is full; pointer input is being dropped
[usb-hid] pointer input gets through again; 2 reports were dropped (2 since start): the pointer may have jumped or a click gone missing
[usb-hid] the system's input queue is full; pointer input is being dropped
[usb-hid] pointer input gets through again; 3 reports were dropped (5 since start): the pointer may have jumped or a click gone missing
driver.spi_hid: touchpad input gets through again; 4 reports were dropped (4 since start): x
[    1.234] [driver_ps2] mouse input gets through again; 5 events were dropped (1105 since start): x
driver.virtio_input: the system's input queue is full; key and pointer input is being dropped
driver.virtio_input: key and pointer input gets through again; 9 events were dropped (9 since start): x
driver.vmmouse: the system's input queue is full; pointer input is being dropped
driver.vmmouse: pointer input gets through again; 6 events were dropped (6 since start): x
"""


class Dropped(unittest.TestCase):
    def test_every_driver_line_is_read_and_its_runs_added(self):
        d = burst.dropped(LOG.splitlines())
        self.assertEqual(d["[i2chid] touchpad input"], (7, 0))
        self.assertEqual(d["[usb-hid] pointer input"], (5, 0))
        self.assertEqual(d["driver.spi_hid: touchpad input"], (4, 0))
        # Both mouse runs ended, the second behind a timestamp; the key run
        # of the same driver began and never ended.
        self.assertEqual(d["[driver_ps2] mouse input"], (1105, 0))
        self.assertEqual(d["[driver_ps2] key presses"], (0, 1))
        self.assertEqual(d["driver.virtio_input: key and pointer input"], (9, 0))
        self.assertEqual(d["driver.vmmouse: pointer input"], (6, 0))
        self.assertEqual(len(d), 7)

    def test_a_log_with_no_drop_line_is_nothing_dropped(self):
        self.assertEqual(burst.dropped(["[i2chid] bound", "[usb-hid] port 1 up"]), {})

    def test_the_drivers_still_say_the_words_it_reads(self):
        for path in DRIVERS:
            # A string the source breaks over lines with a backslash, joined.
            text = re.sub(r"\\\n\s*", "", (ROOT / path).read_text())
            self.assertIn("being dropped", text, path)
            self.assertIn("were dropped (", text, path)
            self.assertRegex(text, r"gets? through again", path)


if __name__ == "__main__":
    unittest.main()
