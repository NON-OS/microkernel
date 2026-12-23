# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The components of a set by name, in columns under their groups, for a
window with room for them."""

from nonos_config.catalogue import GROUPS

from ..draw import MARGIN

SHORT = {"system": "System", "driver": "Drivers", "network": "Network", "app": "Applications"}
COLUMNS = {"system": 2, "driver": 2, "network": 1, "app": 2}


def carried(cv, app, title, on, y, end):
    """Rows y to end - 1: each component of `on`, with + where the choice of
    the moment has it off, and with − what the choice has on and `on` not."""
    have = app.choice.on
    end_x = cv.put(y, MARGIN, title, "title")
    if on != have:
        cv.put(y, end_x + 3, "+ turned on   − turned off", "dim")
    y, x, column = y + 2, MARGIN, (cv.w - 2 * MARGIN) // sum(COLUMNS.values())
    for group, _ in GROUPS:
        slugs, columns = app.cat.group(group), COLUMNS[group]
        rows = [(("  " if s in have else "+ ") if s in on else "− ", s) for s in slugs if s in on | have]
        if on == have:
            rows = [("", s) for _, s in rows]
        cv.line(y, x, [(SHORT[group], "accent"), (f"  {sum(1 for s in slugs if s in on)} of {len(slugs)}", "dim")],
                column * columns - 2)
        room = (end - y - 1) * columns
        if len(rows) > room:
            rows = rows[:room - 1] + [("", f"and {len(rows) - room + 1} more")]
        high = max((len(rows) + columns - 1) // columns, 1)
        for i, (sign, slug) in enumerate(rows):
            at, line = x + column * (i // high), y + 1 + i % high
            at = cv.put(line, at, sign, "key" if sign == "+ " else "dim")
            cv.put(line, at, slug[7:] if slug.startswith("driver-") else slug, "dim" if sign == "− " else "text",
                   column - 2 - len(sign))
        x += column * columns
