# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One choice: the components on, the two attestation values (kept for the
files that hold them: no build reads them, every image is attested), the
anti-rollback index and the machine a boot starts. It never changes; a new
one is made from it, so undo and difference are plain comparisons."""

import difflib
import re
from dataclasses import dataclass, replace

from . import boots, options
from .catalogue import BASE_FEATURES
from .jobs import broken

# The index of a signed image is 32 bits (footer.rs of the loader).
MAX_ROLLBACK = 2 ** 32 - 1
FEATURE = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_+.-]*\Z")
NAME = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9 ._-]{0,30}[A-Za-z0-9._-])?\Z")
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
    smp: str = ""              # these to `models` are the machine of a boot (boots.py)
    iommu: str = "intel"
    gpu: str = "virtio-gpu"
    dev: frozenset = frozenset()
    extra: tuple = ()          # kernel features written into the file by hand
    options: frozenset = options.DEFAULT
    loader: str = "standard-qemu"
    mem: str = ""
    tpm: str = "crb"
    net: str = "nat"
    capture: str = "off"
    data: str = "virtio"
    blank: str = ""
    screen: str = ""
    packages: str = ""
    models: str = ""
    name: str = ""             # what its owner calls it; no build reads it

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
    out += boots.faults(choice)
    if choice.name and not NAME.match(choice.name):
        out.append(f"the name must be 1 to 32 letters, digits, spaces, dots, - or _: {choice.name}")
    if choice.loader not in options.LOADERS:
        out.append(f"the loader must be {', '.join(options.LOADERS[:-1])} or {options.LOADERS[-1]}: {choice.loader}")
    out += [f"no kernel feature can have this name: {f}" for f in choice.extra if not FEATURE.match(f)]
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
    # An AgentProof kernel stops with no IOMMU whatever the boot menu says
    # (src/memory/iommu/no_iommu_refusal.rs), so the posture does nothing there.
    if {"nonos-agentproof", "nonos-dma-unconfined-posture"} <= choice.options:
        out.append("Start without an IOMMU does nothing beside Never start without an IOMMU: "
                   "turn one of them off to say which you mean")
    for value, what in ((choice.attest, "capsule attestation"), (choice.kernel_attest, "kernel self-attestation")):
        if not int(value):
            out.append(f"{what} is written as off, and stays on: every image is attested, no build reads this value")
    return out
