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

"""--net off leaves the machine with no network device at all. Without
`-nic none` QEMU's q35 adds its default e1000e, and a boot meant to have no
network still spawned a NIC driver. Nothing here starts QEMU."""

import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import lanes, machine  # noqa: E402

NICS = ("virtio-net-pci", "e1000", "e1000e", "rtl8139", "pcnet", "vmxnet3", "tulip", "igb")


def nic_args(argv):
    return [a for a in argv if a.split(",")[0] in NICS or a.startswith(("user,id=net0", "netdev="))]


class NetOff(unittest.TestCase):
    def test_off_asks_for_no_nic_and_names_none(self):
        argv = machine.devices("off", None, None)
        self.assertEqual(nic_args(argv), [])
        self.assertNotIn("-netdev", argv)
        i = argv.index("-nic")
        self.assertEqual(argv[i + 1], "none", "q35's default NIC turned off")

    def test_off_with_a_nic_lane_still_has_none(self):
        argv = machine.devices("off", None, None, lanes.plan(["nic=e1000"], "/d").swaps)
        self.assertEqual(nic_args(argv), [])
        self.assertIn("none", argv)

    def test_make_off_names_none_too(self):
        mk = open(os.path.join(os.path.dirname(os.path.dirname(HERE)), "mk", "10-qemu.mk")).read()
        off = mk.split("ifeq ($(QEMU_NET_MODE),off)", 1)[1].split("else", 1)[0]
        self.assertIn("QEMU_NET := -nic none", off, "make's QEMU_NET_MODE=off")

    def test_nat_has_its_one_nic_and_no_none(self):
        argv = machine.devices("nat", None, None)
        self.assertIn("virtio-net-pci,netdev=net0", argv)
        self.assertNotIn("-nic", argv)


class NetIsolated(unittest.TestCase):
    """The same card and DHCP as nat, with nothing leaving the host: what a
    boot judged on its own behaviour wants, whatever the internet answers."""

    def test_isolated_has_the_nat_card_and_a_restricted_netdev(self):
        argv = machine.devices("isolated", None, None)
        self.assertIn("virtio-net-pci,netdev=net0", argv)
        dev = argv[argv.index("-netdev") + 1]
        self.assertTrue(dev.startswith("user,id=net0,restrict=on"), dev)
        self.assertNotIn("-nic", argv)

    def test_nat_is_not_restricted(self):
        argv = machine.devices("nat", None, None)
        self.assertNotIn("restrict", argv[argv.index("-netdev") + 1])

    def test_make_isolated_restricts_its_netdev_too(self):
        mk = open(os.path.join(os.path.dirname(os.path.dirname(HERE)), "mk", "10-qemu.mk")).read()
        iso = mk.split("ifeq ($(QEMU_NET_MODE),isolated)", 1)[1].split("else", 1)[0]
        self.assertIn("-netdev user,id=net0,restrict=on", iso, "make's QEMU_NET_MODE=isolated")

    def test_isolated_keeps_a_nic_lane_and_its_forwards(self):
        argv = machine.devices("isolated", None, None, lanes.plan(["nic=e1000"], "/d").swaps, [(8080, 80)])
        self.assertIn("e1000,netdev=net0", argv)
        dev = argv[argv.index("-netdev") + 1]
        self.assertIn("restrict=on", dev)
        self.assertIn("hostfwd=tcp:127.0.0.1:8080-:80", dev)


if __name__ == "__main__":
    unittest.main()
