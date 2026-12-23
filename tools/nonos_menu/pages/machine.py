# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The machine a boot starts: its CPUs, its IOMMU and its display, and which
boots take them."""

from nonos_config.choice import MAX_CPUS

from ..draw import MARGIN, heading, pairs, paragraph
from ..targets import ALL
from . import switches
from .switches import Row, columns

CPUS = (("", "default"), *((str(n), str(n)) for n in (1, 2, 4, 8, 16, 32, 64, 128, 256)))
ROWS = (
    Row("smp", "CPUs", CPUS, (f"How many processors the guest sees. The kernel starts up to {MAX_CPUS}; default leaves the count "
                              "to the boot itself.", "Enter types any number in between."), 1, MAX_CPUS),
    Row("iommu", "IOMMU", (("off", "off"), ("intel", "intel"), ("amd", "amd")),
        ("The unit that holds each device to the memory it was given. intel is VT-d, amd is AMD-Vi; QEMU emulates either, "
         "with interrupt remapping, whatever the CPU of this machine is.",)),
    Row("gpu", "Display", (("virtio-gpu", "virtio-gpu"), ("gop", "gop"), ("bga", "bga")),
        ("virtio-gpu is the paravirtual display. gop leaves the guest with the framebuffer of the firmware alone, as on a real "
         "machine with no driver for its card. bga is the Bochs display.",)),
)


def draw(cv, app):
    y = heading(cv, 3, MARGIN, "Machine", "what a boot in QEMU starts; an image is the same for each of them", cv.w - 2 * MARGIN)
    wide = cv.w >= 110
    width, x, top = columns(cv, y)
    end = switches.draw(cv, app, "machine", ROWS, y, width if switches.spelled(cv) else cv.w - 2 * MARGIN, 13)
    if not switches.spelled(cv):
        row = ROWS[app.row("machine", len(ROWS))]
        cv.put(end + 1, MARGIN + 1, row.label, "title")
        top = end + 1 if wide else switches.about(cv, row, end + 2, MARGIN + 1, width - 1) + 1
        if wide:
            switches.about(cv, row, end + 2, MARGIN + 1, width - 1)
    cv.put(top, x, "Taken by", "title")
    said = [(f"make {t.name}", t.about, "text") for t in ALL if t.boots]
    end = pairs(cv, top + 1, x, said, cv.w - x - MARGIN, 18) if wide else paragraph(
        cv, top + 1, x, ", ".join(name for name, _, _ in said) + ".", cv.w - x - MARGIN)
    if end < cv.h - 4:
        paragraph(cv, end + (cv.h >= 30), x, "The command line wins over these: make boot-image SMP=8 IOMMU=amd GPU=bga.", cv.w - x - MARGIN,
                  "dim")


def key(app, name):
    return switches.key(app, "machine", ROWS, name)


def hints(_app):
    return [("↑↓", "move"), ("←→", "change"), ("enter", "type a number"), ("s", "save"), ("u", "undo"), ("tab", "next page"),
            ("?", "keys"), ("q", "quit")]
