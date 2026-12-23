# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One choice: the components on, the two attestation values (kept for the
files that hold them: no build reads them, every image is attested), the
anti-rollback index and the machine a boot starts. It never changes; a new
one is made from it, so undo and difference are plain comparisons."""

import difflib
from dataclasses import dataclass, replace

from .catalogue import BASE_FEATURES

# The machine make boot starts (BOOT_HW, Makefile). 256 is MAX_CPUS of the
# kernel (src/smp/constants.rs); no count is the default of nonos-qemu.
MAX_CPUS = 256
# The index of a signed image is 32 bits (footer.rs of the loader).
MAX_ROLLBACK = 2 ** 32 - 1
IOMMUS = ("off", "intel", "amd")
GPUS = ("virtio-gpu", "gop", "bga")
# The development IOMMU opt-ins, for make dev-image alone: the kernel refuses
# both beside nonos-production (src/memory/iommu/dev_unconfined.rs and
# dev_unremapped.rs), which every make image carries.
DEV_OPTINS = ("unconfined-dma", "unremapped-interrupts")


@dataclass(frozen=True)
class Choice:
    on: frozenset
    attest: int = 1
    kernel_attest: int = 1
    rollback: str = "1"
    smp: str = ""
    iommu: str = "off"
    gpu: str = "virtio-gpu"
    dev: frozenset = frozenset()
    extra: tuple = ()          # kernel features written into the file by hand

    def but(self, **fields):
        return replace(self, **fields)


def features(choice, cat):
    """The kernel features make image builds, in a fixed order."""
    mine = [cat.metas[s].feature for s in sorted(choice.on) if s in cat.metas]
    return list(BASE_FEATURES) + mine + [f for f in choice.extra if f not in mine]


def near(word, words):
    """', did you mean X?' for the word closest to an unknown one."""
    close = difflib.get_close_matches(word, sorted(words), 1)
    return f", did you mean {close[0]}?" if close else ""


def faults(choice, cat):
    """What no file may hold: an unknown component, or a value out of range."""
    out = [f"no such component: {s}{near(s, cat.metas)}" for s in sorted(choice.on - set(cat.metas))]
    for name, value in (("capsule attestation", choice.attest), ("kernel self-attestation", choice.kernel_attest)):
        if str(value) not in ("0", "1"):
            out.append(f"{name} must be 0 or 1: {value}")
    if not (choice.rollback.isascii() and choice.rollback.isdigit() and int(choice.rollback) <= MAX_ROLLBACK):
        out.append(f"the anti-rollback index must be a number from 0 to {MAX_ROLLBACK}: {choice.rollback}")
    if choice.smp and not (choice.smp.isascii() and choice.smp.isdigit() and 1 <= int(choice.smp) <= MAX_CPUS):
        out.append(f"the CPUs of a boot must be a number from 1 to {MAX_CPUS}: {choice.smp}")
    if choice.iommu not in IOMMUS:
        out.append(f"the IOMMU of a boot must be off, intel or amd: {choice.iommu}")
    if choice.gpu not in GPUS:
        out.append(f"the display of a boot must be virtio-gpu, gop or bga: {choice.gpu}")
    out += [f"no such development opt-in: {o}{near(o, DEV_OPTINS)}" for o in sorted(choice.dev - set(DEV_OPTINS))]
    return out


def notes(choice, cat):
    """What a build takes but its owner may not have meant."""
    out = [f"{s} needs {', '.join(lacks)}, which is off" for s, lacks in cat.unmet(choice.on)]
    if choice.extra:
        out.append(f"kernel features written in by hand: {', '.join(choice.extra)}")
    if choice.dev:
        out.append("the development opt-ins go into make dev-image alone, never into make image")
    for value, what in ((choice.attest, "capsule attestation"), (choice.kernel_attest, "kernel self-attestation")):
        if not int(value):
            out.append(f"{what} is written as off, and stays on: every image is attested, no build reads this value")
    return out
