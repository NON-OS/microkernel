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
"""Run the self-tests for the ARM boot checker."""

import tempfile
from pathlib import Path

from .cells import CELLS
from .core import RUNS_HIGH, image_address
from .desktop_checks import desktop_args, desktop_cases
from .high_memory_args import DEVICES, HIGH_MACHINE, TERA_MACHINE
from .qemu_args import CONFINED_CELLS, QEMU_FLAGS, direct_flags, esp_args, uboot_args, with_gic
from .test_early_boot import early_boot_cases
from .test_firmware import firmware_cases
from .test_processor import processor_cases
from .test_stack import stack_cases
from .tool_checks import tool_cases


def self_test():
    """Check rejection cases, accepted logs and address/argument helpers."""
    cases = desktop_cases() + tool_cases() + early_boot_cases() + firmware_cases() + stack_cases() + processor_cases()
    wrong = [(cell, i) for i, (cell, log, ok) in enumerate(cases)
             if (not CELLS[cell][0](log, None)) != ok]
    # The TTBR1 alias is the image only once the log says the kernel runs
    # there; before it, or below the alias, the address is taken as it is.
    aliases = [
        ([RUNS_HIGH], 0xFFFF_8000_400D_134C, 0x400D_134C),
        ([], 0xFFFF_8000_400D_134C, 0xFFFF_8000_400D_134C),
        ([RUNS_HIGH], 0x400D_134C, 0x400D_134C),
        (["[MMU] the kernel stays one-to-one"], 0xFFFF_8000_400D_134C, 0xFFFF_8000_400D_134C),
    ]
    wrong += [("alias", i) for i, (log, addr, want) in enumerate(aliases)
              if image_address(log, addr) != want]
    gics = [(3, QEMU_FLAGS), (2, ["-M", "virt,gic-version=2"] + QEMU_FLAGS[2:]),
            (2, ["-M", "virt,gic-version=2,acpi=off"] + QEMU_FLAGS[2:])]
    flags_in = [QEMU_FLAGS, QEMU_FLAGS, ["-M", "virt,gic-version=3,acpi=off"] + QEMU_FLAGS[2:]]
    wrong += [("gic", i) for i, ((v, want), given) in enumerate(zip(gics, flags_in))
              if with_gic(given, v) != want]
    rng = "virtio-rng-pci,disable-legacy=on,iommu_platform=on"
    for cell in ("core", "proof-timer-fiq", "proof-sme", "proof-sme-nofa64", "trap-thread-stack"):
        flags = direct_flags(cell)
        if (cell not in CONFINED_CELLS or "virt,gic-version=3,iommu=smmuv3" not in flags
                or rng not in flags or flags[flags.index(rng) + 1:][:2] != ["-nic", "none"]):
            wrong.append((cell, "DMA transport"))
    # high-ram and tera-ram boot to Core ready on machines of their own.
    for cell, machine in (("high-ram", HIGH_MACHINE), ("tera-ram", TERA_MACHINE)):
        if "iommu=smmuv3" not in machine.split(",") or DEVICES != ["-device", rng, "-nic", "none"]:
            wrong.append((cell, "DMA transport"))
    if direct_flags("proof-timer-fiq")[-2:] != ["-smp", "4"]:
        wrong.append(("proof-timer-fiq", "CPU count"))
    for gic in (2, 3):
        if f"virt,gic-version={gic},iommu=smmuv3" not in with_gic(direct_flags("core"), gic):
            wrong.append(("core", gic))
    if direct_flags("trap-sp0") != QEMU_FLAGS:
        wrong.append(("trap-sp0", "DMA transport"))
    wrong += [("esp and uboot", "DMA transport")] if not esp_confined() else []
    if wrong:
        print(f"aarch64-boot: self-test failed on cases {wrong}")
        return 1
    print(f"aarch64-boot: self-test passed, {sum(not ok for *_, ok in cases)} bad logs rejected "
          f"and {sum(ok for *_, ok in cases)} good ones accepted, {len(aliases)} alias cases")
    return 0


def esp_confined():
    """Whether the edk2 and U-Boot cells boot behind an SMMUv3 with every
    virtio device on it: a kernel that refuses DMA it cannot confine stops
    otherwise. The desktop cell has a framebuffer and no virtio device but the
    disk of the firmware."""
    with tempfile.TemporaryDirectory() as d:
        store = Path(d) / "vars.fd"
        store.write_bytes(b"")
        machines = [esp_args(d, "edk2.fd", store), uboot_args(d, "u-boot.bin")]
        desktop = desktop_args(d, "edk2.fd", store, "qmp.sock")
    alone = [f for f in desktop if f.startswith("virtio")]
    # Less than the image needs, and the loader starts nothing.
    room = all(flags[flags.index("-m") + 1] == "2048" for flags in (*machines, desktop))
    return (all(confined(flags) for flags in machines) and room and "ramfb" in desktop
            and alone == ["virtio-scsi-pci,id=scsi,disable-legacy=on,iommu_platform=on"])


def confined(flags):
    devices = [flags[i + 1] for i, f in enumerate(flags[:-1]) if f == "-device"]
    virtio = [d for d in devices if d.startswith("virtio")]
    return ("virt,gic-version=3,acpi=off,iommu=smmuv3" in flags and len(virtio) == 2
            and all("iommu_platform=on" in d for d in virtio))
