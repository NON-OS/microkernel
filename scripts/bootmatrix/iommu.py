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

"""What a serial log has to say about the IOMMU for its cell.

Every cell carries the [IOMMU] posture line its QEMU device calls for. A cell
with an intel-iommu or an amd-iommu must not hear that DMA is unrestricted,
must hear its unit block every requester id until claimed, and must never take
the no-IOMMU posture. A cell with no IOMMU must take that posture by its own
line and print it in the tail of the posture line, so a machine running with
its devices unconfined always says so.
"""

import re

UNRESTRICTED = "DMA is unrestricted"
# What each unit says once it blocks every requester id until a claim.
REMAPPED = {"intel-iommu": "[VT-D] enumerated devices blocked until claimed",
            "amd-iommu": "[AMD-VI] every other requester id blocked",
            "amd-iommu-noir": "[AMD-VI] every other requester id blocked"}
# The AMD units, with interrupt remapping and without it (intremap=off, whose
# IVRS names no I/O APIC: src/arch/x86_64/iommu/amd_vi/intr_usable.rs).
AMD = ("amd-iommu", "amd-iommu-noir")
REMAP_OFF = "[AMD-VI] interrupt remapping off: IVRS names no I/O APIC"
CAPABILITIES = re.compile(r"\[IOMMU\] capabilities aw=\d+ ir=(\d)")
# The first command xHCI completes: its rings read and its event written by
# DMA through the unit. A unit that let DMA pass untranslated failed here in
# every boot, though the census, taken on a clock, saw it only in some.
DMA_ANSWERED = "[driver_xhci] noop ok"
# A claim confined in its capsule domain, tagged with the unit that confines
# it (src/hardware/broker/confine/say_rule.rs). Under AMD-Vi no line names
# VT-d: the first run tagged every claim and release so.
CONFINED = "[AMD-VI] confined to its capsule's domain"
# With nothing remapped a claim goes ahead only where the unit stops every
# message of each id it carries (src/hardware/broker/confine/interrupts.rs);
# before that every claim was refused, and no screen, disk or USB came up.
STOPPED = "[AMD-VI] interrupts stopped at the unit: none remapped, the driver polls or takes its line"
CLAIM_REFUSED = "[AMD-VI] refused: interrupts"
VTD_TAG = "[VT-D] "
AMD_VI_NAMED = "[AMD-VI] IVRS present"
AMD_VI_UP = "[AMD-VI] IOMMU translation enabled, units="
# Every posture line carries the unconfined count beside enforcing=. The line
# is printed again each time the count changes, so the last one is current.
POSTURE = re.compile(r"\[IOMMU\] (\S+) present, enforcing=(\d), unconfined grants=(\d+)([^\n]*)")
# The posture each IOMMU QEMU can present must produce: (vendor, enforcing).
EXPECTED_POSTURE = {"": ("none", "0"), "intel-iommu": ("intel-vt-d", "1"), "amd-iommu": ("amd-vi", "1"),
                    "amd-iommu-noir": ("amd-vi", "1")}
# The own line of the no-IOMMU posture, said once when the boot takes it:
# dma-allowlist, only with DMA protection switched off (the boot menu, or a
# dev-qemu loader); without it the boot stops (NKA-2026-030).
TAKEN = re.compile(r"\[IOMMU\] posture=dma-allowlist reason=(\S+) profile=")
TAILS = (", posture=dma-allowlist",)


def judge(cell, text, reached):
    bad = []
    postures = POSTURE.findall(text)
    if reached and not postures:
        bad.append("no [IOMMU] posture line")
    vendor, enforcing = EXPECTED_POSTURE[cell.iommu]
    for seen_vendor, seen_enforcing, _, _ in postures:
        if (seen_vendor, seen_enforcing) != (vendor, enforcing):
            bad.append(f"posture {seen_vendor} enforcing={seen_enforcing}, "
                       f"expected {vendor} enforcing={enforcing}")
            break
    taken = TAKEN.search(text)
    if enforcing == "1":
        if taken or any(t in p[3] for p in postures for t in TAILS):
            bad.append("the no-IOMMU posture was taken with a unit in service")
        if UNRESTRICTED in text:
            bad.append("kernel reports DMA is unrestricted with an IOMMU present")
        if REMAPPED[cell.iommu] not in text:
            bad.append(f"{cell.iommu} never reported devices remapped")
    elif reached:
        if not taken:
            bad.append("no IOMMU in service and no no-IOMMU posture line")
        if postures and not any(t in postures[-1][3] for t in TAILS):
            bad.append("the last posture line does not name the no-IOMMU posture")
    if cell.iommu in AMD:
        bad += judge_amd(cell, text, reached)
    return bad


def judge_amd(cell, text, reached):
    """The unit in service, device DMA answered through it, and interrupt
    remapping on, or off and said so, as the cell asks."""
    bad = []
    if AMD_VI_UP not in text:
        bad.append("the kernel never put the AMD-Vi unit in service")
    if VTD_TAG in text:
        bad.append("a line under AMD-Vi names VT-d")
    if not reached:
        return bad
    if CONFINED not in text:
        bad.append("no claim was confined under the AMD-Vi tag")
    if DMA_ANSWERED not in text:
        bad.append("no device answered through the AMD-Vi unit: xHCI never completed a command")
    want = "0" if cell.iommu == "amd-iommu-noir" else "1"
    seen = CAPABILITIES.findall(text)
    if not seen:
        bad.append("no [IOMMU] capabilities line")
    elif seen[-1] != want:
        bad.append(f"interrupt remapping ir={seen[-1]}, expected ir={want}")
    if (REMAP_OFF in text) != (want == "0"):
        bad.append("interrupt remapping said off" if want == "1" else "interrupt remapping never said off")
    if want == "0" and STOPPED not in text:
        bad.append("no claim went ahead with its interrupts stopped at the AMD-Vi unit")
    if CLAIM_REFUSED in text:
        bad.append("a claim was refused for its interrupts")
    return bad


# The stop a boot with no unit in service and no consent must make: the
# posture refused with consent=0, then the line of the refusal card.
REFUSED = re.compile(r"\[IOMMU\] posture=refused reason=\S+ profile=\S+ built=\d consent=0")
STOP = "[FATAL] IOMMU: no IOMMU is confining device DMA"


def judge_stop(cell, text):
    """Every reason a cell that must stop on the refusal card failed to."""
    bad = []
    if not REFUSED.search(text):
        bad.append("no refused posture line with consent=0")
    if STOP not in text:
        bad.append("the boot did not stop on the DMA protection card")
    if "Capsules spawned" in text or TAKEN.search(text):
        bad.append("the boot went on with no IOMMU and no consent")
    if cell.iommu == "amd-iommu" and AMD_VI_NAMED not in text:
        bad.append("kernel never named the AMD-Vi hardware")
    return bad
