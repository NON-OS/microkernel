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

"""The nic-pull lane: the machine's NIC on net0 behind a PCIe root port of
its own, with an id, so a row can pull it out of the running machine
(nonos-drive unplug:lane-nic). On the root bus QEMU cannot remove it. On
the port, QEMU presses the slot's attention button, and capsule_acpi's
native hot plug (hotplug/native/act.rs) ejects it once nothing holds it.
Like siblings.py it moves a device machine.py already makes, so it works
on the finished command line, before iommu.py, whose unit must come
before the root port."""

KINDS = ("pull",)
PORT = "pcie-root-port,id=lane-nic-port,chassis=2,slot=2"
NIC = ",bus=lane-nic-port,id=lane-nic"


def apply(cmd, swaps):
    """The command line with the NIC behind its own root port, where the
    lane swaps (lanes.py) ask for it; unchanged otherwise."""
    kind = swaps.get("nicport")
    if kind is None:
        return list(cmd)
    if kind not in KINDS:
        raise ValueError(f"no NIC port {kind!r}: the kinds are {', '.join(KINDS)}")
    out, moved = [], 0
    for i, word in enumerate(cmd):
        device = i > 0 and cmd[i - 1] == "-device"
        if device and word.endswith(",netdev=net0"):
            if word.startswith("usb-net"):
                raise ValueError("nic-pull needs a PCI NIC: usb-net is on the xHCI, not a root port")
            out[-1:] = ["-device", PORT, "-device"]
            out.append(word + NIC)
            moved += 1
        elif device and ",netdev=net0," in word:
            raise ValueError("nic-pull and a lab card: the uplink has a slot of its own")
        else:
            out.append(word)
    if moved != 1:
        raise ValueError("nic-pull needs the machine's one NIC on net0 (--net nat or isolated)")
    return out
