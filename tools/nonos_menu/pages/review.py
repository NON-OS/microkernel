# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Before a build: what saving changes, what the kernel would refuse and why,
and the exact commands that do the same without the menu."""

from nonos_config.file import render
from nonos_config.flags import words

from ..draw import MARGIN, heading, paragraph, scroll_mark, wrap


def left(app, width):
    """[(text, role)] of what changes."""
    if app.problems:
        out = [(line, "danger") for p in app.problems for line in wrap(p, width)]
        return out + [("", "text")] + [(line, "text") for line in wrap(
            "What could be read is what you see in this menu. Saving writes the file anew.", width)]
    if app.saved is None:
        n = len(app.choice.on)
        return [(line, "text") for line in wrap(f"{app.file} is not there yet. Saving writes it, with {n} components.", width)] + [
            ("", "text")] + [("+ " + s, "accent") for s in sorted(app.choice.on)]
    found = app.changes()
    if not found:
        return [("Nothing. " + app.file + " holds this choice.", "text")]
    names = {"add": ("+", "accent"), "remove": ("−", "text"), "set": ("·", "text")}
    out = []
    for c in found:
        sign, role = names[c.change]
        out.append((f"{sign} {c.name}" + (f"  {c.was} → {c.now}" if c.change == "set" else ""), role))
    return out


def verdict(app, width):
    """[(text, role)] of whether make image can build the choice."""
    refused = app.refusals()
    if refused is None:
        out = [("Reading the rules of the kernel…", "dim")]
    elif refused:
        out = [("The kernel refuses this choice:", "danger")]
        for line in refused:
            out += [(piece, "text") for piece in wrap(line, width)]
    else:
        out = [(line, "accent") for line in wrap("The kernel takes this choice: make image can build it.", width)]
    for line in app.notes():
        out += [(piece, "dim") for piece in wrap("Note: " + line, width)]
    return out


def commands(app):
    return ["tools/nonos-config " + " ".join(words(app.choice, app.cat)), "make image"]


def shell_lines(text, width):
    """A command over several lines, as a shell takes it."""
    out, line = [], ""
    for p in text.split(" "):
        while len(p) > width - 4:           # a list of components: cut after a comma
            cut = p.rfind(",", 0, width - 6) + 1 or width - 6
            head, p = p[:cut], p[cut:]
            out += [line + " \\"] if line else []
            out.append(head + "\\")
            line = ""
        if line and len(line) + 1 + len(p) > width - 2:
            out.append(line + " \\")
            line = "  " + p
        else:
            line = f"{line} {p}" if line else p
    return out + [line]


def block(cv, y, x, title, lines, room, name=None, app=None):
    """A title and what fits of its lines; the row after them."""
    cv.put(y, x, title, "title")
    top = 0
    if name and len(lines) > room:
        top = app.top[name] = max(0, min(app.top.get(name, 0), len(lines) - room))
        scroll_mark(cv, y, x + len(title) + 3, top, room, len(lines))
    elif len(lines) > room:
        lines = lines[:room - 1] + [("…", "dim")]
    for i, (text, role) in enumerate(lines[top:top + room]):
        cv.put(y + 1 + i, x, text, role, cv.w - x - MARGIN)
    return y + 1 + min(len(lines), room)


def draw(cv, app):
    y = heading(cv, 3, MARGIN, "Review", f"what make image builds once this is in {app.file}", cv.w - 2 * MARGIN)
    wide, end = cv.w >= 110, cv.h - 3
    width = (cv.w - 2 * MARGIN - 4) // 2 if wide else cv.w - 2 * MARGIN
    shell = [(line, "text") for c in commands(app) for line in shell_lines(c, width)]
    title = "Changes" if app.saved and not app.problems else "The file"
    if wide:
        block(cv, y, MARGIN, title, left(app, width), end - y - 1, "review", app)
        x = MARGIN + width + 4
        y = block(cv, y, x, "Verdict", verdict(app, width), (end - y) // 2) + 1
        y = block(cv, y, x, "The same without the menu", shell, end - y - 1) + 1
        if end - y > 6:
            lines = [piece for line in render(app.choice, app.cat).splitlines() if not line.startswith("#")
                     and not line.startswith("NONOS_CUSTOM_FEATURES") for piece in wrap(line, width)]
            block(cv, y, x, f"In {app.file}, beside the kernel features of the components", [(line, "dim") for line in lines],
                  end - y - 1)
        return
    # Narrow: the verdict matters most, then the changes, then the commands.
    said = verdict(app, width)
    y = block(cv, y, MARGIN, "Verdict", said, 8) + 1
    keep = min(len(shell), 5) + 2
    y = block(cv, y, MARGIN, title, left(app, width), max(end - y - 1 - keep, 2), "review", app) + 1
    if end - y > 1:
        block(cv, y, MARGIN, "The same without the menu", shell, end - y - 1)


def key(app, name):
    steps = {"up": -1, "k": -1, "down": 1, "j": 1, "pgup": -10, "pgdn": 10, "home": -9999, "end": 9999}
    if name in steps:
        app.top["review"] = max(0, app.top.get("review", 0) + steps[name])
        return True
    if name == "enter":
        if app.refusals():
            app.say("the kernel refuses this choice, so there is nothing to build yet; s saves it as it is", bad=True)
        elif not app.unsaved or app.save():
            said = app.message
            app.open("Run")
            app.at["run"] = 0
            app.say(said)
        return True
    return False


def hints(app):
    on = [] if app.refusals() else [("enter", "save and go on" if app.unsaved else "go on to run it")]
    return on + [("s", "save"), ("↑↓", "scroll"), ("u", "undo"),
            ("w", "write under a name"), ("?", "keys"), ("q", "quit")]
