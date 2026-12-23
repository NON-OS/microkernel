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

"""An `unplug:ID` step pulls device ID out through QMP's device_del and fails
the run when QEMU refuses; the USB audio lane's device has an id to pull. A
`link:NAME:up|down` step sets a network device's link with the monitor's
set_link."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_qemu.lane_devices import PLAIN  # noqa: E402


class Machine:
    """Holds one device, lane-usb-audio, and refuses any other id."""

    def __init__(self):
        self.calls = []

    def cmd(self, name, **args):
        self.calls.append((name, args))
        if args.get("id") == "lane-usb-audio":
            return {"return": {}}
        desc = f"Device '{args.get('id')}' not found"
        return {"error": {"class": "DeviceNotFound", "desc": desc}}


class Unplug(unittest.TestCase):
    def test_a_device_the_machine_holds_is_pulled(self):
        q = Machine()
        self.assertTrue(step.run(q, "unplug:lane-usb-audio", Path("."), None))
        self.assertEqual(q.calls, [("device_del", {"id": "lane-usb-audio"})])

    def test_an_id_the_machine_does_not_hold_fails_the_run(self):
        self.assertFalse(step.run(Machine(), "unplug:lane-nothing", Path("."), None))

    def test_the_usb_audio_lane_names_its_device(self):
        self.assertIn("-device usb-audio,id=lane-usb-audio,", PLAIN["usb-audio"])


class Network:
    """A monitor that holds one netdev, net0: it answers set_link on it with
    nothing, and any other name with the text QEMU's monitor gives."""

    def __init__(self):
        self.calls = []

    def cmd(self, name, **args):
        self.calls.append((name, args))
        words = args["command-line"].split()
        if words[:2] == ["set_link", "net0"]:
            return {"return": ""}
        return {"return": f"Error: Device '{words[1]}' not found\r\n"}


class Link(unittest.TestCase):
    def test_the_link_goes_down_and_up_by_its_name(self):
        q = Network()
        self.assertTrue(step.run(q, "link:net0:down", Path("."), None))
        self.assertTrue(step.run(q, "link:net0:up", Path("."), None))
        self.assertEqual(q.calls, [("human-monitor-command", {"command-line": "set_link net0 off"}),
                                   ("human-monitor-command", {"command-line": "set_link net0 on"})])

    def test_a_name_the_machine_does_not_hold_fails_the_run(self):
        self.assertFalse(step.run(Network(), "link:net9:up", Path("."), None))

    def test_a_state_that_is_not_up_or_down_fails_without_asking_qemu(self):
        for arg in ("link:net0:sideways", "link:net0", "link::up", "link:"):
            q = Network()
            self.assertFalse(step.run(q, arg, Path("."), None), arg)
            self.assertEqual(q.calls, [], arg)

    def test_a_row_checks_the_step_before_any_boot(self):
        from nonos_drive.batch import RowsError, check_step
        check_step("link:net0:down")
        for bad in ("link:net0:off", "link:up"):
            with self.assertRaises(RowsError):
                check_step(bad)

    def test_the_card_nonos_qemu_gives_is_net0(self):
        from nonos_qemu import machine
        self.assertTrue(machine.netdev([]).startswith("user,id=net0"))


if __name__ == "__main__":
    unittest.main()
