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
"""What a serial log has to say for the boot to count.

The markers are the lines of the kernel, the same ones nonos-verify reads. A cell with more
than one CPU must hear from every one of them. Every cell must carry the [IOMMU] lines its
QEMU device calls for (iommu.py). A cell with its store on a USB stick must hear
driver.usb_msc0 bind it at the block length the stick has and the block layer settle on it.
Every cell must see the ring-0 restrictions read back on: SMEP, SMAP, NX and WP, from the
kernel [CPU-PROT] line rather than from what the code asked the part for. A q35 cell
must hear the power button armed, PWRBTN_EN set (power.py). Every cell waits
for the boot census of the kernel and must find it green (census.py).
"""

import re

from . import census, devices, iommu, power, virtio

STORE_SERVING = "[VFS] serving, store status "
DESKTOP = ("[COMPOSITOR] capsule spawned", "[WM] capsule spawned", "[desktop_shell]", "[compositor]")
READY = ["Handoff OK", "Capsules spawned", STORE_SERVING, "[CENSUS] summary "]
FATAL = ("[FATAL]", "[PANIC]", "[TRAP GP]", "[TRAP UD]", "[ZK-ATTEST] FAIL", "[SMP-PROOF] FAIL",
         "[INIT] capsule spawn incomplete")
SMP_PROOF = re.compile(r"\[SMP-PROOF\] cpu_count=(\d+) (PASS|UP)")
STORE_STATUS = re.compile(r"\[VFS\] serving, store status ([0-9a-f]{2})")
CPU_PROT = re.compile(r"\[CPU-PROT\] smep=(\d) smap=(\d) umip=(\d) nx=(\d) wp=(\d)")
PROTECTED = {"smep": 0, "smap": 1, "nx": 3, "wp": 4}
USB_STORE = "[BLOCK] NONOS disk on USB mass storage (driver.usb_msc0)"
USB_BOUND = re.compile(r"\[USB-MSC\] port \d+: bound, \d+ blocks of (\d+) bytes")
# Every guard under a kernel stack armed, or a stack overflows into the next.
GUARDS = re.compile(r"\[STACK-GUARD\] bsp armed (\d+)/(\d+)")


def judge(cell, text, reached, ending):
    """Every reason the boot fails, in the order a reader would check them."""
    if cell.stops:
        return iommu.judge_stop(cell, text)
    bad = []
    if not reached:
        bad.append(f"did not reach readiness: {ending}")
    for word in FATAL:
        if word in text:
            bad.append(f"log carries {word}")
    if reached and not any(d in text for d in DESKTOP):
        bad.append("no desktop capsule reported itself")
    status = STORE_STATUS.search(text)
    if status and status.group(1) != "00":
        bad.append(f"store status {status.group(1)}, not 00")
    if cell.wants_smp_proof():
        proof = SMP_PROOF.search(text)
        if not proof:
            bad.append("no [SMP-PROOF] line at all")
        elif int(proof.group(1)) != cell.cpus:
            bad.append(f"cpu_count={proof.group(1)} {proof.group(2)}, {cell.cpus} given")
    prot = CPU_PROT.search(text)
    if reached and not prot:
        bad.append("no [CPU-PROT] line")
    if prot:
        bad.extend(f"{name} read back off" for name, i in PROTECTED.items() if prot.group(i + 1) != "1")
    guards = GUARDS.search(text)
    if reached and not guards:
        bad.append("no [STACK-GUARD] line")
    if guards and guards.group(1) != guards.group(2):
        bad.append(f"only {guards.group(1)} of {guards.group(2)} stack guards armed")
    bad += iommu.judge(cell, text, reached)
    bad += virtio.verdict(cell, text) + devices.verdict(cell, text)
    bad += power.verdict(cell, text) if reached else []
    bad += census.verdict(text) if reached else []
    if cell.usb_block:
        bound = USB_BOUND.search(text)
        if not bound:
            bad.append("driver.usb_msc0 never bound the stick")
        elif int(bound.group(1)) != cell.usb_block:
            bad.append(f"stick bound with {bound.group(1)}-byte blocks, {cell.usb_block} given")
        if USB_STORE not in text:
            bad.append("the block layer did not settle on the USB stick")
    return bad
