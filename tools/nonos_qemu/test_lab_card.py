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
"""A lab image's second card: at 00:10.0 on its own network, with the uplink
pinned beside it, before it or, with --lab-first, after it.

QEMU gives a PCI device with no addr the lowest free slot as it reads it, and
refuses a pinned one whose slot is taken; `slots` does the same over the
argv, so a lab card that collides with a device the machine places itself
fails here and not at boot."""

import unittest

from nonos_qemu import machine

# The devices on the -device list that are not PCI functions of the root bus.
NOT_PCI = ("tpm-crb", "tpm-tis", "hda-duplex", "hda-output", "usb-")
# What the launcher puts ahead of devices(): the data disk (machine.py).
DISK = ["-device", "virtio-blk-pci,drive=vd0"]


def nics(argv):
    return [a for a in argv if a.startswith("virtio-net-pci")]


def slots(argv):
    """{device: slot} as QEMU's q35 would place them (slot 0 is the host
    bridge), or AssertionError naming the pinned device that collides."""
    taken, placed = {0}, {}
    for i, a in enumerate(argv[:-1]):
        if a != "-device" or argv[i + 1].startswith(NOT_PCI):
            continue
        dev = argv[i + 1]
        pin = next((int(o[5:], 16) for o in dev.split(",") if o.startswith("addr=")), None)
        if pin is None:
            pin = min(s for s in range(32) if s not in taken)
        assert pin not in taken, f"{dev}: slot {pin:#x} is taken"
        taken.add(pin)
        placed[dev] = pin
    return placed


def machine_argv(net, lab, swaps=None):
    return DISK + machine.devices(net, "/tmp/sock", "/tmp/qmp", swaps, (), lab=lab)


class LabCard(unittest.TestCase):
    def test_no_lab_adds_nothing(self):
        argv = machine.devices("nat", None, None)
        self.assertEqual(nics(argv), ["virtio-net-pci,netdev=net0"])
        self.assertNotIn(machine.LAB_NET, argv)

    def test_the_uplink_is_found_before_the_lab_card(self):
        placed = slots(machine_argv("nat", "after"))
        self.assertEqual(placed["virtio-net-pci,netdev=lab0,addr=0x10"], 0x10)
        self.assertEqual(placed["virtio-net-pci,netdev=net0,addr=0xf"], 0x0F)

    def test_first_finds_the_lab_card_before_the_uplink(self):
        placed = slots(machine_argv("nat", "first"))
        self.assertEqual(placed["virtio-net-pci,netdev=lab0,addr=0x10"], 0x10)
        self.assertEqual(placed["virtio-net-pci,netdev=net0,addr=0x11"], 0x11)

    def test_no_device_the_machine_places_reaches_the_lab_slots(self):
        # The first boot of this card put it at 00:05.0, which QEMU had
        # already given the uplink; every lane's swaps must leave room too.
        for lab in ("after", "first"):
            for swaps in (None, {"nic": "e1000e"}, {"gpu": "VGA"}, {"tpm": "tpm-tis"}):
                with self.subTest(lab=lab, swaps=swaps):
                    slots(machine_argv("nat", lab, swaps))
                    slots(machine_argv("off", lab, swaps))

    def test_the_old_slot_collides(self):
        argv = [a.replace("addr=0x10", "addr=0x5").replace(",addr=0xf", "") for a in machine_argv("nat", "after")]
        with self.assertRaises(AssertionError):
            slots(argv)

    def test_the_lab_network_is_its_own(self):
        self.assertIn("id=lab0", machine.LAB_NET)
        self.assertIn("net=10.9.0.0/24", machine.LAB_NET)
        self.assertNotIn("hostfwd", machine.LAB_NET)

    def test_a_machine_with_no_uplink_still_has_the_lab_card(self):
        argv = machine.devices("off", None, None, lab="after")
        self.assertEqual(nics(argv), ["virtio-net-pci,netdev=lab0,addr=0x10"])


if __name__ == "__main__":
    unittest.main()
