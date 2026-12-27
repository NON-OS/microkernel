# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The screen in front, by name; a terminal too small gets its size and the least."""

from . import caps, graph, listing

LEAST = (80, 24)


def draw(cv, app):
    if cv.w < LEAST[0] or cv.h < LEAST[1]:
        text = f"{cv.w}x{cv.h} < {LEAST[0]}x{LEAST[1]}"
        cv.put(0, 0, text[:cv.w], "text")
        return
    {"caps": caps.draw, "listing": listing.draw, "graph": graph.draw}[app.screen](cv, app)
