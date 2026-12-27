# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bar at the top, what is open and on what, and the bar at the bottom,
the ':' prompt or what the last key did, and the position."""


def top(cv, left, right):
    cv.tone("bar", 0, 0, cv.w, 1)
    words = "  ".join(r for r in right if r) + " "
    x = cv.w - len(words)
    room = x - 2
    cv.put(1, 0, left if len(left) <= room else left[:max(room - 1, 0)] + "…", "white")
    if x > 1:
        cv.put(x, 0, words, "dim")


def bottom(cv, app, position):
    y = cv.h - 1
    cv.tone("bar", 0, y, cv.w, 1)
    place = position + " "
    room = cv.w - len(place) - 2
    if app.prompt is not None:
        text, role = app.prompt + "█", "white"
    elif app.message:
        text, role = app.message, "amber" if app.bad and "needed" not in app.message else "text"
    else:
        text, role = ":", "dim"
    cv.put(1, y, text if len(text) <= room else text[:max(room - 1, 0)] + "…", role)
    if room > 0:
        cv.put(cv.w - len(place), y, place, "dim")
