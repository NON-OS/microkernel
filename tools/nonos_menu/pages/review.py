# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Before a build: whether the kernel takes the choice, what of it would not
work, what saving changes, how it compares with the standard profile, and the
exact commands that do the same without the menu."""

from nonos_config.choice import of_seed
from nonos_config.diff import changes
from nonos_config.flags import words

from ..draw import MARGIN, heading, wrap


def changed(app, width):
    """[(text, role)] of what saving changes."""
    if app.problems:
        out = [(line, "danger") for p in app.problems for line in wrap(p, width)]
        return out + [("", "text")] + [(line, "text") for line in wrap(
            "What could be read is what you see in this menu. Saving writes the file anew.", width)]
    if app.saved is None:
        n = len(app.choice.on)
        return [(line, "text") for line in wrap(f"{app.file} is not there yet. Saving writes it, with {n} components.", width)]
    found = app.changes()
    return signs(found) if found else [("Nothing. " + app.file + " holds this choice.", "text")]


def signs(found):
    names = {"add": ("+", "accent"), "remove": ("−", "text"), "set": ("·", "text")}
    out = []
    for c in found:
        sign, role = names[c.change]
        out.append((f"{sign} {c.label}" + (f"  {c.was} → {c.now}" if c.change == "set" else ""), role))
    return out


def verdict(app, width):
    """[(text, role)] of whether make image can build the choice."""
    refused = app.refusals()
    if refused is None:
        out = [("Reading the rules of the kernel…", "dim")]
    elif refused:
        out = [("○ The kernel refuses this choice:", "danger")]
        for line in refused:
            out += [("  " + piece, "text") for piece in wrap(line, width - 2)]
    else:
        out = [("● " + line, "accent") for line in wrap("The kernel takes this choice: make image can build it.", width - 2)]
    for line in app.notes():
        out += [("  " + piece, "dim") for piece in wrap(line[:1].upper() + line[1:] + ".", width - 2)]
    return out


def jobs(app, width):
    """[(text, role)] of what the image holds and cannot use."""
    out = []
    for b in app.broken():
        lines = wrap(b.text[:1].upper() + b.text[1:] + ".", width - 2)
        out += [(("○ " if b.whole else "◇ ") if i == 0 else "  ", line, "danger" if b.whole else "text") for i, line in enumerate(lines)]
    return [(sign + line, role) for sign, line, role in out] or [("● Every component has what it needs, and a start in QEMU goes through.", "accent")]


def compared(app, width):
    """[(text, role)] of what is more and less than in the standard profile."""
    if "standard" not in dict(app.cat.seeds()):
        return []
    found = changes(of_seed(app.cat, "standard"), app.choice)
    out = []
    for change, word, role in (("add", "More", "accent"), ("remove", "Less", "text"), ("set", "Other", "text")):
        some = [c.label if c.change != "set" else f"{c.label} {c.now}" for c in found if c.change == change]
        if some:
            lines = wrap(", ".join(some), width - 11)
            out += [(f"{word + ' ' + str(len(some)) if i == 0 else '':<11}{line}", role) for i, line in enumerate(lines)]
    return out or [("It is the standard profile.", "text")]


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


def block(cv, y, x, title, lines, room, name=None, app=None, said=""):
    """A title and what fits of its lines; the row after them."""
    stop = cv.put(y, x, title, "title")
    cv.put(y, stop, said, "key")
    top = 0
    if name and len(lines) > room:
        top = app.top[name] = max(0, min(app.top.get(name, 0), len(lines) - room))
        more = f"↑ {top}  " * bool(top) + f"↓ {len(lines) - room - top}" * (len(lines) > room + top)
        cv.put(y, stop + len(said) + 3, more, "dim")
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
    said, broken = verdict(app, width), jobs(app, width)
    fix = "   f puts it right" if any(b.fix or b.values for b in app.broken()) else ""
    if wide:
        left = block(cv, y, MARGIN, "Verdict", said, (end - y) // 2) + 1
        left = block(cv, left, MARGIN, "What works", broken, end - left - 1, "jobs", app, fix) + 1
        x = MARGIN + width + 4
        y = block(cv, y, x, "Saving changes", changed(app, width), (end - y) // 3, "review", app) + 1
        against = compared(app, width)
        if against:
            y = block(cv, y, x, "Beside the standard profile", against, max(end - y - len(shell) - 3, 4), "beside", app) + 1
        if end - y > 2:
            block(cv, y, x, "The same without the menu", shell, end - y - 1)
        return
    # Narrow: what does not build or work matters most, then the changes.
    y = block(cv, y, MARGIN, "Verdict", said, 6 if app.refusals() else 3) + 1
    y = block(cv, y, MARGIN, "What works", broken, min(max(end - y - 5, 2), 7), "jobs", app, fix) + 1
    if end - y > 1:
        y = block(cv, y, MARGIN, "Saving changes", changed(app, width), end - y - 1, "review", app) + 1
    if end - y > 2:
        block(cv, y, MARGIN, "The same without the menu", shell, end - y - 1)


def key(app, name):
    steps = {"up": -1, "k": -1, "down": 1, "j": 1, "pgup": -10, "pgdn": 10, "home": -9999, "end": 9999}
    if name in steps:
        for part in ("review", "jobs", "beside"):
            app.top[part] = max(0, app.top.get(part, 0) + steps[name])
        return True
    if name == "f":
        app.mend()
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
    return on + [("s", "save"), ("f", "put it right"), ("↑↓", "scroll"), ("u", "undo"),
            ("w", "write under a name"), ("?", "keys"), ("q", "quit")]
