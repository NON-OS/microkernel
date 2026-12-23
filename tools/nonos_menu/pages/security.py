# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the image proves about itself, the floor under old images, and the two
opt-ins that loosen the IOMMU in a development image."""

from nonos_config.choice import MAX_ROLLBACK

from ..draw import MARGIN, heading, paragraph
from . import switches
from .switches import ALWAYS, ONOFF, Row, columns

ROWS = (
    Row("", "Capsule attestation", ALWAYS,
        ("A capsule starts only on a post-quantum STARK proof that it is enrolled under the policy root of the image.",
         "Every image is built this way. There is no switch for it.")),
    Row("", "Kernel self-attestation", ALWAYS,
        ("The loader checks the proof of the kernel itself before it jumps to it.",
         "Every image is built this way. There is no switch for it.")),
    Row("rollback", "Anti-rollback index", (),
        ("The floor a signed image must meet: the TPM counter refuses any image with a lower index.",
         "Raising it retires every older image for good, on each machine that boots the new one."), 0, MAX_ROLLBACK),
    Row("dev:unconfined-dma", "Unconfined DMA", ONOFF,
        ("A device that no IOMMU domain confines may still be claimed.",), danger="For make dev-image alone. The kernel refuses it "
        "in a production image, and make image leaves it out."),
    Row("dev:unremapped-interrupts", "Unremapped interrupts", ONOFF,
        ("A device may raise interrupts that no IOMMU remaps.",), danger="For make dev-image alone. The kernel refuses it in a "
        "production image, and make image leaves it out."),
)


def draw(cv, app):
    y = heading(cv, 3, MARGIN, "Security", "what the image proves, and what a development image may loosen", cv.w - 2 * MARGIN)
    width, x, top = columns(cv, y)
    end = switches.draw(cv, app, "security", ROWS, y, width if switches.spelled(cv) else cv.w - 2 * MARGIN, 28)
    if not switches.spelled(cv):
        row = ROWS[app.row("security", len(ROWS))]
        cv.put(end + 1, MARGIN + 1, row.label, "title")
        below = switches.about(cv, row, end + 2, MARGIN + 1, width - 1)
        top = end + 1 if cv.w >= 110 else below + 1
    if top < cv.h - 5:
        cv.put(top, x, "Keys", "title")
        paragraph(cv, top + 1, x, "make image signs with the local development key of this checkout, make dev-image with throwaway "
                  "keys. Only make seal needs the release keys, and this menu never asks for them.", cv.w - x - MARGIN, "text",
                  cv.h - 4 - top)


def key(app, name):
    return switches.key(app, "security", ROWS, name)


def hints(app):
    row = ROWS[app.row("security", len(ROWS))]
    does = [] if row.values == ALWAYS else [("space", "on or off") if row.values else ("enter", "type a number")]
    return [("↑↓", "move"), *does, ("s", "save"), ("u", "undo"), ("tab", "next page"), ("?", "keys"), ("q", "quit")]
