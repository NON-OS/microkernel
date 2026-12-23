# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The difference of two choices, change by change."""

from dataclasses import dataclass

from .options import BY_FEATURE

# What make reads of a choice beside its components.
NAMES = {"rollback": "anti-rollback index",
         "smp": "CPUs of a boot", "iommu": "IOMMU of a boot", "gpu": "display of a boot", "loader": "loader"}
# Written in every file and read by no build: every image is attested.
UNREAD = {"attest": "NONOS_ATTEST", "kernel_attest": "NONOS_STARK_KERNEL_ATTEST"}
MARKS = {"add": "+", "remove": "-", "set": "~"}


@dataclass(frozen=True)
class Change:
    change: str        # add, remove or set
    kind: str          # component, opt-in, feature or setting
    name: str
    was: str = ""
    now: str = ""

    @property
    def label(self):
        """The name a person reads: an option by what it does."""
        return BY_FEATURE[self.name].label if self.kind == "option" and self.name in BY_FEATURE else self.name

    def text(self):
        what = f"{self.name}: {self.was} -> {self.now}" if self.change == "set" else self.name
        return f"{MARKS[self.change]} {what}"


def shown(field, value):
    """The value of a setting in words."""
    return str(value) or "default"


def changes(was, now):
    """[Change] that make `now` out of `was`, components first."""
    out = []
    for kind, a, b in (("component", was.on, now.on), ("opt-in", was.dev, now.dev),
                       ("option", was.options, now.options),
                       ("feature", frozenset(was.extra), frozenset(now.extra))):
        out += [Change("add", kind, s) for s in sorted(b - a)] + [Change("remove", kind, s) for s in sorted(a - b)]
    for field, name in {**NAMES, **UNREAD}.items():
        a, b = shown(field, getattr(was, field)), shown(field, getattr(now, field))
        if a != b:
            out.append(Change("set", "setting", name, a, b))
    return out
