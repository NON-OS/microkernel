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

"""The x86_64 rows. Each differs from the baseline on one axis, so a row
that fails names the axis that broke it. The device lines are the kernel
and the drivers' own, the ones scripts/bootmatrix/device_table.py reads."""

from .row import Row, vary
from .row_arch import ARCH_ROWS

CPUS = ("qemu64", "Skylake-Client", "Icelake-Server", "SapphireRapids", "EPYC")
MEMORY_GB = (2, 8, 16, 32)
SMP = (2, 4, 8)

VIRTIO_BLK = "[BLOCK] "
LEASE = "[NET-CORE] lease "

BASELINE = Row(
    "x86-baseline", "baseline",
    expect=("[NET-CORE] bind: interface up on driver.virtio_net0", LEASE, "[HDA] ready: "),
    covers=("virtio-blk", "virtio-net", "intel-hda", "qemu-xhci"),
)


def nic(model):
    return vary(BASELINE, f"x86-dev-{model}", "device", lanes=(f"nic={model}",),
                expect=(f"[NET-CORE] bind: interface up on driver.{model}_0", LEASE), covers=(model,),
                spawn=(f"driver.{model}_0",), image="selftest-nic")


DEVICE_ROWS = [
    vary(BASELINE, "x86-dev-nvme", "device", nvme=True,
         expect=("nvme: serving controller",), covers=("nvme",)),
    # The boot stick is the q35 AHCI port 0 in every row; this row adds a
    # second disk on port 1.
    vary(BASELINE, "x86-dev-ahci", "device", sata=True,
         expect=("[ahci] port 1: disk",), covers=("ahci",)),
    nic("e1000"),
    nic("e1000e"),
    nic("rtl8139"),
    # The data disk on a USB stick on xHCI. The selftest image is amnesic: it
    # runs from the loader copy of the store and its block layer never asks
    # driver.usb_msc0 for a disk, so this row shows xHCI and the USB stack up
    # (the kernel census) and the mass-storage driver started, not a disk
    # served over USB: x86-dev-usb-storage, after it, is the row for that.
    vary(BASELINE, "x86-dev-xhci-usb-storage", "device", usb_data=True,
         expect=("[CENSUS] usb up expected=1 up=1", "[DRIVER-USB-MSC] capsule spawned"),
         covers=("qemu-xhci",), spawn=("driver.xhci0", "driver.usb_msc0")),
    # The store on a USB disk: the desktop image, whose block layer keeps a
    # disk, with its data disk on the xHCI controller, so the kernel asks
    # driver.usb_msc0 for it (HW-T1-002). The USB cells of the bootmatrix have the
    # same shape and require the same lines (scripts/bootmatrix/verdict.py).
    vary(BASELINE, "x86-dev-usb-storage", "device", image="desktop", usb_data=True,
         expect=("[USB-MSC] port ", ": bound, ", "[BLOCK] NONOS disk on USB mass storage (driver.usb_msc0)"),
         covers=("usb-storage",), spawn=("driver.xhci0", "driver.usb_msc0")),
    vary(BASELINE, "x86-dev-tpm-crb", "device", tpm=True,
         expect=("[TPM] interface CRB at",), covers=("tpm-crb",)),
    vary(BASELINE, "x86-dev-tpm-tis", "device", tpm=True, lanes=("tpm-tis",),
         expect=("[TPM] interface FIFO (TIS) at",), covers=("tpm-tis",)),
]

X86_ROWS = [
    BASELINE,
    *[vary(BASELINE, f"x86-cpu-{c}", "cpu", cpu=c, covers=()) for c in CPUS],
    vary(BASELINE, "x86-fw-secboot-ms", "firmware", firmware="ovmf-secboot-ms", expect=(), covers=()),
    *DEVICE_ROWS,
    *[vary(BASELINE, f"x86-mem-{g}g", "memory", mem_gb=g, covers=()) for g in MEMORY_GB],
    *[vary(BASELINE, f"x86-smp-{n}", "smp", smp=n, covers=()) for n in SMP],
]

ROWS = [*X86_ROWS, *ARCH_ROWS]


def select(names):
    """The rows named, in table order, or every row; an unknown name is refused."""
    if not names:
        return list(ROWS)
    known = {r.name for r in ROWS}
    missing = [n for n in names if n not in known]
    if missing:
        raise SystemExit(f"hwmatrix: no such row {', '.join(missing)}")
    return [r for r in ROWS if r.name in names]
