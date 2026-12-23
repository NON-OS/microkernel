# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One choice: the components on, the two attestation values (kept for the
files that hold them: no build reads them, every image is attested), the
anti-rollback index and the machine a boot starts. It never changes; a new
one is made from it, so undo and difference are plain comparisons."""

import difflib
from dataclasses import dataclass, replace

from . import options
from .catalogue import BASE_FEATURES
from .jobs import broken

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
    options: frozenset = options.DEFAULT
    loader: str = "standard-qemu"

    def but(self, **fields):
        return replace(self, **fields)


def of_seed(cat, name):
    """The choice a seed makes: its components, its options and its loader."""
    with_it, loader = cat.seed_with(name)
    return Choice(cat.seed(name), options=with_it, loader=loader)


def features(choice, cat):
    """The kernel features make image builds, in a fixed order."""
    there = [s for s in sorted(choice.on) if s in cat.metas]
    mine = [cat.metas[s].feature for s in there] + sorted({m for s in there for m in cat.markers.get(s, ())})
    return list(BASE_FEATURES) + [f for f in options.NAMES if f in choice.options] + mine + [f for f in choice.extra if f not in mine]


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
    if not (choice.rollback.isascii() and choice.rollback.isdigit() and 1 <= int(choice.rollback) <= MAX_ROLLBACK):
        out.append(f"the anti-rollback index must be a number from 1 to {MAX_ROLLBACK}: {choice.rollback}")
    if choice.smp and not (choice.smp.isascii() and choice.smp.isdigit() and 1 <= int(choice.smp) <= MAX_CPUS):
        out.append(f"the CPUs of a boot must be a number from 1 to {MAX_CPUS}: {choice.smp}")
    if choice.iommu not in IOMMUS:
        out.append(f"the IOMMU of a boot must be off, intel or amd: {choice.iommu}")
    if choice.gpu not in GPUS:
        out.append(f"the display of a boot must be virtio-gpu, gop or bga: {choice.gpu}")
    if choice.loader not in options.LOADERS:
        out.append(f"the loader must be {', '.join(options.LOADERS[:-1])} or {options.LOADERS[-1]}: {choice.loader}")
    out += [f"no such option: {o}{near(o, options.NAMES)}" for o in sorted(choice.options - set(options.NAMES))]
    out += [f"no such development opt-in: {o}{near(o, DEV_OPTINS)}" for o in sorted(choice.dev - set(DEV_OPTINS))]
    return out


def notes(choice, cat):
    """What a build takes but its owner may not have meant."""
    out = [b.text for b in broken(choice, cat)]
    out += [f"{s} is in the image all the same: {by} brings it" for s, by in cat.brought(choice.on).items()]
    if choice.extra:
        out.append(f"kernel features written in by hand: {', '.join(choice.extra)}")
    if choice.dev:
        out.append("the development opt-ins go into make dev-image alone, never into make image")
    for value, what in ((choice.attest, "capsule attestation"), (choice.kernel_attest, "kernel self-attestation")):
        if not int(value):
            out.append(f"{what} is written as off, and stays on: every image is attested, no build reads this value")
    return out
