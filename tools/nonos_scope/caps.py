# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Screen 1, caps: one row per program with the 13 hex digits of the rights
it requires, then one column per right some program holds, its name written
downwards above it: x required, o optional, · not held. On the right, the
program under the cursor."""

from . import bars

NAME, HEX, CELL, PANE = 22, 13, 2, 35
LETTERS = 15            # the most a name of a right is written with


def geometry(w, h, cols):
    """(x of the hex, x of the first column, columns shown, x of the pane or None, header rows)."""
    pane = w - PANE if w >= 100 else None
    hx = 2 + NAME + 1
    cx = hx + HEX + 2
    end = (pane - 2) if pane else w - 1        # a scrollbar stands in the last cell before it
    shown = max(1, (end - cx) // CELL)
    longest = max((len(n) for n, _ in cols), default=1)
    header = max(3, min(LETTERS, longest, (h - 2) // 2 - 1))
    return hx, cx, min(shown, len(cols)), pane, header


def window(first, at, shown, count):
    """The first of `shown` items so that `at` is among them."""
    first = min(first, at)
    first = max(first, at - shown + 1)
    return max(0, min(first, max(0, count - shown)))


def draw(cv, app):
    tree, cols, rows = app.tree, app.columns, app.rows()
    hx, cx, shown, pane, header = geometry(cv.w, cv.h, cols)
    app.row = min(app.row, len(rows) - 1)
    app.left = window(app.left, app.col, shown, len(cols))
    body = cv.h - 2 - header                     # rows of programs that fit
    app.top = window(app.top, app.row, body, len(rows))
    bars.top(cv, "caps" + (f"  ~{app.diff}" if app.diff else "") + ("  sorted" if app.sort else ""),
             [tree.version, app.name + ("*" if app.unsaved else ""), tree.arch])
    # the names of the rights, downwards, ending on the row above the first program
    for k, (name, _) in enumerate(cols[app.left:app.left + shown]):
        word = name.lower()[:header]
        role = "accent" if app.left + k == app.col else "dim"
        for i, ch in enumerate(word):
            cv.put(cx + k * CELL, 1 + header - len(word) + i, ch, role, app.left + k == app.col)
    cv.put(2, header, "program", "dim")
    cv.put(hx, header, "caps", "dim")
    y0 = 1 + header
    for i, p in enumerate(rows[app.top:app.top + body]):
        y, here = y0 + i, app.top + i == app.row
        if here:
            cv.tone("cursor", 0, y, (pane or cv.w), 1)
        cv.put(0, y, app.mark(p), "accent" if app.mark(p) in "+-" else "text")
        cv.put(2, y, p.name[:NAME], "white", here)
        cv.put(hx, y, f"{p.required:013x}"[-HEX:], "accent" if here else "dim")
        for k, (_, bit) in enumerate(cols[app.left:app.left + shown]):
            held = p.holds(bit)
            chosen = app.left + k == app.col
            cv.put(cx + k * CELL, y, held or "·", "accent" if chosen and held else "text" if held else "dim", chosen and bool(held))
    scrollbar(cv, (pane - 2) if pane else cv.w - 1, y0, body, app.top, len(rows))
    if pane:
        side(cv, app, pane, rows[app.row] if rows else None)
    end = min(app.top + body, len(rows))
    bars.bottom(cv, app, f"{app.top + 1}-{end}/{len(rows)}  {app.col + 1}/{len(cols)}")


def scrollbar(cv, x, y, h, top, count):
    if count <= h or h < 2:
        return
    size = max(1, h * h // count)
    at = (h - size) * top // max(1, count - h)
    for i in range(h):
        cv.put(x, y + i, "█" if at <= i < at + size else "│", "dim")


def shown(path, root):
    """A path under the tree from its root, any other whole."""
    return str(path.relative_to(root)) if path.is_relative_to(root) else str(path)


def side(cv, app, x, p):
    """The program under the cursor: what its Capsule.mk says, then every right with how many hold it."""
    if p is None:
        return
    tree, width, y = app.tree, PANE - 2, 1
    lines = [(p.name, "white"), ("", "")]
    built = tree.built(p)
    for key, value in (("dir", p.dir), ("handle", p.handle), ("caps", f"{p.required:013x}"),
                       ("optional", f"{p.optional:013x}" if p.optional else "-"), ("needs", " ".join(p.needs) or "-"),
                       ("built", shown(built, tree.root) if built else "not built  " + tree.build_command(p))):
        lines.append((f"{key:<9}{value}", "text"))
    lines += [("", ""), ("caps      held by", "dim")]
    for name, bit in tree.bits.items():
        if (p.required | p.optional) & bit:
            lines.append((f"{bit.bit_length() - 1:>2}  {name.lower():<22}{tree.count(bit):>4}", "text"))
    lines += [("", ""), (f"peers {len(p.peers)}", "text"), (f"held by none {len(tree.none())}", "text")]
    for text, role in lines[:cv.h - 3]:
        if text:
            cv.put(x, y, text if len(text) <= width else text[:width - 1] + "…", role or "text")
        y += 1
