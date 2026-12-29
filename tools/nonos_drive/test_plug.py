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
`plug:DRIVER,P=V` step puts one in through device_add. `keydown:` and
`keyup:` hold a key across the steps between. A `link:NAME:up|down` step
sets a network device's link with the monitor's set_link. A `none:TEXT:SECS`
step fails when TEXT is printed within SECS."""

import sys
import tempfile
import threading
import time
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


class Plugs:
    """Takes any device_add of a driver it knows, and refuses the rest."""

    def __init__(self):
        self.calls = []

    def cmd(self, name, **args):
        self.calls.append((name, args))
        if args.get("driver") in ("usb-kbd", "usb-tablet"):
            return {"return": {}}
        return {"error": {"class": "GenericError", "desc": f"'{args.get('driver')}' is not a valid device model name"}}


class Plug(unittest.TestCase):
    def test_a_keyboard_goes_back_on_the_bus_by_its_id(self):
        q = Plugs()
        self.assertTrue(step.run(q, "plug:usb-kbd,bus=xhci.0,id=lane-usb-kbd", Path("."), None))
        self.assertEqual(q.calls, [("device_add", {"driver": "usb-kbd", "bus": "xhci.0", "id": "lane-usb-kbd"})])

    def test_a_driver_qemu_does_not_know_fails_the_run(self):
        self.assertFalse(step.run(Plugs(), "plug:usb-nothing,id=x", Path("."), None))

    def test_a_property_with_no_value_fails_and_adds_nothing(self):
        q = Plugs()
        self.assertFalse(step.run(q, "plug:usb-kbd,bus", Path("."), None))
        self.assertEqual(q.calls, [])

    def test_a_flag_goes_as_a_boolean_and_the_rest_as_text(self):
        """QMP refused removable=on as text: 'Invalid parameter type for
        removable, expected: boolean', and the stick never went back in."""
        calls = []

        class Typed:
            def cmd(self, name, **args):
                calls.append((name, args))
                bad = [k for k in ("removable",) if k in args and not isinstance(args[k], bool)]
                if bad:
                    return {"error": {"class": "GenericError",
                                      "desc": f"Invalid parameter type for '{bad[0]}', expected: boolean"}}
                return {"return": {}}

        spec = "plug:usb-storage,bus=xhci.0,drive=lane-xhci-stick-pull-disk,removable=on,id=lane-xhci-stick"
        self.assertTrue(step.run(Typed(), spec, Path("."), None))
        self.assertEqual(calls, [("device_add", {"driver": "usb-storage", "bus": "xhci.0",
                                                 "drive": "lane-xhci-stick-pull-disk", "removable": True,
                                                 "id": "lane-xhci-stick"})])

    def test_the_lanes_name_the_devices_a_row_puts_back(self):
        self.assertIn("-device usb-kbd,bus=xhci.0,id=lane-usb-kbd", PLAIN["usb-kbd"])
        self.assertIn("-device usb-tablet,bus=xhci.0,id=lane-usb-tablet", PLAIN["usb-tablet"])


class Keys:
    """Takes any key event but of the qcode nothing."""

    def __init__(self):
        self.calls = []

    def cmd(self, name, **args):
        self.calls.append((name, args))
        if args["events"][0]["data"]["key"]["data"] == "nothing":
            return {"error": {"class": "GenericError", "desc": "Parameter 'key' has an invalid value"}}
        return {"return": {}}


class KeyDownUp(unittest.TestCase):
    def test_a_key_goes_down_and_stays_until_keyup(self):
        q = Keys()
        self.assertTrue(step.run(q, "keydown:ret", Path("."), None))
        self.assertTrue(step.run(q, "keyup:ret", Path("."), None))
        downs = [c[1]["events"][0]["data"]["down"] for c in q.calls]
        self.assertEqual(downs, [True, False], "one down, one up, nothing between")
        self.assertEqual({c[0] for c in q.calls}, {"input-send-event"})

    def test_a_key_qemu_refuses_fails_the_run(self):
        self.assertFalse(step.run(Keys(), "keydown:nothing", Path("."), None))


class NoneCame(unittest.TestCase):
    def test_text_printed_within_the_time_fails_and_quiet_passes(self):
        with tempfile.TemporaryDirectory() as d:
            serial = Path(d) / "serial.log"
            serial.write_text("[SETUP] screen 2 of 14: time zone\n")
            ok = step.run(Machine(), "none:[SETUP] screen 2 of 14:0.5", Path(d), str(serial))
            self.assertTrue(ok, "a line printed before the step is not counted")
            late = threading.Timer(0.3, lambda: serial.open("a").write("[SETUP] screen 3 of 14: name\n"))
            late.start()
            began = time.monotonic()
            ok = step.run(Machine(), "none:[SETUP] screen 3 of 14:5", Path(d), str(serial))
            late.join()
            self.assertFalse(ok)
            self.assertLess(time.monotonic() - began, 4, "it fails as the text comes")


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


class Power(unittest.TestCase):
    def test_power_button_presses_the_acpi_button(self):
        q = Machine()
        q.cmd = lambda name, **args: (q.calls.append((name, args)), {"return": {}})[1]
        self.assertTrue(step.run(q, "power:button", Path("."), None))
        self.assertEqual(q.calls, [("system_powerdown", {})])

    def test_nothing_but_the_button_is_pressed(self):
        q = Machine()
        self.assertFalse(step.run(q, "power:sleep", Path("."), None))
        self.assertEqual(q.calls, [])
