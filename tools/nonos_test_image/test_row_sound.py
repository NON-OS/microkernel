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

"""What a row waits to hear from the audio service, against the machine
its lanes build and the features of the test image. Init spawns the USB
audio driver wherever a USB host is (init spawn_plan/services_audio.rs),
and with no fixed sink the service plays through it and says so
(capsule_audio sink/client.rs output_line); it finds no output device only
when neither is there. So a row on a machine with an xHCI, booted on an
image with that driver, waits for the USB output and never for none."""

import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))

import nonos_test_image as ti  # noqa: E402
from nonos_qemu import lanes, machine  # noqa: E402
from nonos_test_image.rows import load  # noqa: E402
from nonos_drive.test_steps_files import steps, steps_files  # noqa: E402

DRIVER = "nonos-capsule-driver-usb-audio"
NONE = "[AUDIO] no output device"
USB = "[AUDIO] output driver.usb_audio0"


def lane_names(args):
    return [args[i + 1] for i, a in enumerate(args[:-1]) if a == "--lane"]


def qemu_args(row):
    """The devices the machine of a row has, as nonos-qemu builds them."""
    p = lanes.plan(lane_names(list(row.machine)), "/lanes")
    return machine.devices("nat", None, None, p.swaps) + p.args


def image_features(rows):
    dev = json.loads((ROOT / "tools/nix/profiles.json").read_text())[ti.PROFILE]["dev"]["enabled"]
    return set(dev) | set(ti.features(rows))


def heard(row):
    """Every audio line a row waits for or must print."""
    waits = [s.partition(":")[2] for s in row.prelude + row.body if s.split(":", 1)[0] in ("until", "then", "logged", "after")]
    musts = [j.partition(":")[2] for j in row.judge if j.split(":", 1)[0] in ("line", "boot", "regex")]
    return [w for w in waits + musts if w.startswith("[AUDIO]") or w.startswith("\\[AUDIO\\]")]


def wrong(row, features):
    """Why a row waits for what its machine and image never say, or None."""
    args = qemu_args(row)
    usb_host = "qemu-xhci,id=xhci" in args
    fixed = any(a == "intel-hda" or a.startswith("AC97") for a in args)
    if usb_host and DRIVER in features and not fixed:
        if any(NONE in w for w in heard(row)):
            return f"{row.id}: waits for no output device on a machine whose USB host brings the USB audio driver"
    return None


class RowSound(unittest.TestCase):
    def setUp(self):
        self.rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        self.features = image_features(self.rows)

    def test_the_test_image_carries_the_usb_audio_driver(self):
        self.assertIn(DRIVER, self.features)

    def test_every_machine_has_a_usb_host_and_no_hda_lane_drops_it(self):
        row = next(r for r in self.rows if r.id == "usb-kbd-unplug")
        args = qemu_args(row)
        self.assertIn("qemu-xhci,id=xhci", args)
        self.assertNotIn("intel-hda", args)

    def test_no_row_waits_for_what_its_machine_never_says(self):
        self.assertEqual([w for w in (wrong(r, self.features) for r in self.rows) if w], [])

    def test_the_unplug_row_hears_the_usb_output_in_its_steps_and_its_lines(self):
        row = next(r for r in self.rows if r.id == "usb-kbd-unplug")
        steps = [s for s in row.prelude + row.body if s.startswith("logged:") and USB in s]
        self.assertTrue(steps, "the steps read the USB output from the log, wherever it came")
        self.assertIn(f"boot:{USB}", row.judge)

    def test_the_unplug_row_reads_the_screen_its_key_moved_to_from_the_log(self):
        # Setup takes the Enter as it goes down, before the driver hears the
        # keyboard leave: the second screen came a line before the unplug
        # line, and a wait for it after that line never ended.
        row = next(r for r in self.rows if r.id == "usb-kbd-unplug")
        steps = list(row.prelude + row.body)
        self.assertIn("logged:[SETUP] screen 2 of 14: time zone:120", steps)
        self.assertNotIn("then:[SETUP] screen 2 of 14: time zone:120", steps)

    def test_the_usb_output_is_judged_from_the_boot_it_is_said_in(self):
        # Said once as the machine starts, before a row on a shared boot
        # begins: a row reading it from its own span alone fails on it.
        judging = [r.id for r in self.rows if any(USB in j for j in r.judge)]
        self.assertIn("volume-key-no-sound", judging)
        self.assertEqual([r.id for r in self.rows if f"line:{USB}" in r.judge], [])

    def test_no_steps_file_waits_for_no_output_device(self):
        """A row or a steps file left out of the walk alike: every machine
        nonos-qemu builds has the xHCI, the hda=none lane included."""
        self.assertIn("qemu-xhci,id=xhci", machine.devices("nat", None, None, {"sound": "none"}))
        found = [str(p.relative_to(ROOT)) for p in steps_files()
                 if any(s.split(":", 1)[0] in ("until", "then", "logged", "after") and NONE in s for s in steps(p))]
        self.assertEqual(found, [])

    def test_a_row_waiting_for_none_beside_an_xhci_is_named(self):
        row = next(r for r in self.rows if r.id == "usb-kbd-unplug")
        bad = type(row)(**{**row.__dict__, "judge": row.judge + (f"line:{NONE}, playback refused",)})
        self.assertIn("usb-kbd-unplug", wrong(bad, self.features) or "")
        self.assertIsNone(wrong(bad, self.features - {DRIVER}), "an image without the driver has no output")


if __name__ == "__main__":
    unittest.main()
