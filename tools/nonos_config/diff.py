# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The difference of two choices, change by change."""

from dataclasses import dataclass

from . import boots
from .options import BY_FEATURE

# What make reads of a choice beside its components.
NAMES = {"rollback": "anti-rollback index", "loader": "loader", **{f.name: f.label for f in boots.FIELDS}, "name": "name"}
# Written in every file and read by no build: every image is attested.
UNREAD = {"attest": "NONOS_ATTEST", "kernel_attest": "NONOS_STARK_KERNEL_ATTEST"}
# The settings a change of which reaches no image, so the diff says so: the
# name is what a person calls the choice, and the two above stand for nothing.
READ_BY_NO_BUILD = frozenset({"name", *UNREAD})
MARKS = {"add": "+", "remove": "-", "set": "~"}


@dataclass(frozen=True)
class Change:
    change: str        # add, remove or set
    kind: str          # component, opt-in, option, feature, setting, or unread: a setting no build reads
    name: str
    was: str = ""
    now: str = ""

    @property
    def label(self):
        """The name a person reads: an option by what it does."""
        return BY_FEATURE[self.name].label if self.kind == "option" and self.name in BY_FEATURE else self.name

    def text(self):
        what = f"{self.name}: {self.was} -> {self.now}" if self.change == "set" else self.name
        return f"{MARKS[self.change]} {what}" + (" (no build reads it)" if self.kind == "unread" else "")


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
            out.append(Change("set", "unread" if field in READ_BY_NO_BUILD else "setting", name, a, b))
    return out
