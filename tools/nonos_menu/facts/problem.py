# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What of a choice would not work, one thing at a time: what is lost, why,
and what puts it right."""

from dataclasses import dataclass, field

from nonos_config.jobs import starts

from .parts import DEVICES, label, names

SECTIONS = {"display": "Screens", "keyboard": "Keyboards and mice", "pointer": "Keyboards and mice", "disk": "Disks and cards",
            "wifi": "Wi-Fi", "nic": "Wired network", "usb-host": "USB ports", "sound": "Sound"}


@dataclass
class Problem:
    title: str
    lead: str                   # what would happen, in one sentence
    why: str = ""
    names: list = field(default_factory=list)       # the parts it stops
    fixes: list = field(default_factory=list)       # [(words, what the menu does)], the first the best


def many(n, one="app", more="apps"):
    return f"{n} {one if n == 1 else more}"


def missing(app):
    """[(need, [slug])] of what is off, the need most parts wait for first."""
    who = {}
    for s in sorted(app.choice.on & set(app.cat.metas)):
        for need in app.cat.lacks(s, app.choice.on):
            who.setdefault(need, []).append(s)
    return sorted(who.items(), key=lambda kv: (-len(kv[1]), kv[0]))


def of_need(app, need, slugs):
    cat = app.cat
    first = (cat.first(need) or cat.meets(need) or [""])[0]
    kind = SECTIONS.get(need[0])
    if kind:
        what, lost = DEVICES[kind]
        why = f"No driver is on for: {what}."
    else:
        what = label(app, first) if first else need[0]
        lost = cat.metas[first].without if first and cat.metas[first].without else f"{many(len(slugs), 'part', 'parts')} would do nothing"
        was = any(first in c.on for c in app.history)
        why = f"You turned off {what}." if was else f"{what} is off."
    ordered = sorted(slugs, key=lambda s: (cat.metas[s].group != "app", label(app, s).lower()))
    n = len(slugs)
    why += f" {many(n, 'part needs', 'parts need')} it:"
    back = "Turn on a driver" if kind else "Turn it back on" if why.startswith("You") else "Turn it on"
    fixes = [(back, ("mend", need))] if first else []
    fixes.append((f"Turn off the {n} parts too" if n > 1 else f"Turn off {label(app, slugs[0])} too", ("drop", tuple(slugs))))
    return Problem("It will not work yet", f"It builds, but {lost}.", why, [names(app, ordered, 5)], fixes)


def problems(app):
    """What of the image itself does nothing, the worst first."""
    out = [of_need(app, need, slugs) for need, slugs in missing(app)]
    if not any(app.cat.metas[s].reach for s in app.choice.on & set(app.cat.metas)):
        out.append(Problem("It will not work yet", "It builds, but nobody could use it.",
                           "It has no app with a window and no remote login.", [], [("Choose apps", ("page", "apps"))]))
    if app.choice.loader == "production":
        out.append(Problem("It needs a signature first", "It builds, but no machine would start it.",
                           "The production loader wants Secure Boot. Sign it with a key your firmware trusts; nothing here does.", [],
                           [("Use the standard loader", ("fix", (), (("loader", "standard"),)))]))
    for p in out:
        p.fixes.append(("Build it anyway", ("anyway",)))
    return out


def refused(app):
    """The refusals of the kernel itself, as one problem, or none."""
    lines = app.refusals()
    if not lines:
        return []
    fixes = [("Undo the last change", ("undo",))] if app.history else []
    return [Problem("It cannot be built", "The kernel refuses this choice.", "It says:", lines[:3], fixes + [("Back to the apps", ("page", "apps"))])]


START = {"loader": ("Use the standard loader", "The production loader needs Secure Boot and a TPM, which a window does not have."),
         "iommu": ("Give the machine an IOMMU", "The machine of the start has no IOMMU, and this image does not go on without one."),
         "gpu": ("Use a card the image has a driver for", "No driver of the image is for the graphics card of the start.")}


def of_start(app):
    """What stops a start in a window; the image itself may be right."""
    out = []
    for b in starts(app.choice, app.cat):
        if b.whole:
            what = b.values[0][0] if b.values else "gpu"
            words, why = START[what]
            words = words if b.values else "Turn on its driver"
            out.append(Problem("It would not start here", "The image is right, but not for a window on this computer.", why, [],
                               [(words, ("fix", b.fix, b.values)), ("Leave it as it is", ("back",))]))
    return out


def found(app):
    """The problems of what is about to happen, the one in front first."""
    if app.trouble == "start":
        return of_start(app)
    return refused(app) or problems(app)


def less(app):
    """What works, but less: one sentence each."""
    from nonos_config.jobs import broken
    return [b.text for b in broken(app.choice, app.cat) if not b.whole]
