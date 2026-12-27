# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The kernel features a person may choose that are no component, and the
policies of the loader; each with what it does in words."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Option:
    feature: str
    label: str
    about: str
    weaker: str = ""        # what the image loses with it on


OPTIONS = (
    Option("nonos-log-tail", "Kernel log in the Terminal", "The kernel keeps its last lines in memory, and `log` in the Terminal shows them. "
           "They name no program and hold no data of one."),
    Option("nonos-dma-unconfined-posture", "Start without an IOMMU",
           "On a machine with no IOMMU the start goes on when the person picks the red entry of the boot menu, with one disk and one "
           "screen reaching all of memory. Without this it stops."),
    Option("nonos-agentproof", "Never start without an IOMMU", "The start stops before any driver when no IOMMU holds the devices, "
           "whatever the boot menu says."),
    Option("capsule-serial-debug", "Programs write to the serial console", "Lines of programs go out on the serial port, for finding faults.",
           "whoever holds the serial cable reads what programs write"),
    Option("nonos-shared-group-posture", "Share a device group", "Two devices behind a port that cannot keep them apart may both be used.",
           "one of the two devices could reach the other past the IOMMU"),
)
NAMES = tuple(o.feature for o in OPTIONS)
BY_FEATURE = {o.feature: o for o in OPTIONS}
# Every tool of the registry at once: once an option, and now the programs of
# the choice, each on or off (catalogue.programs). A file that still names it
# takes every one of them (file.py).
ALL_TOOLS = "nonos-tool-capsules"     # catalogue.ALL_PROGRAMS, which imports this module
# On in every file from before the options could be chosen.
DEFAULT = frozenset({"capsule-serial-debug"})
LOADERS = ("standard-qemu", "standard", "production")
